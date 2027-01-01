//! Corpora of segmented sentences, to train and to score models on.
//!
//! A [`Corpus`] is text with one sentence per line, its words separated by
//! one of two characters:
//!
//! - a space (`word word ...`), for languages written without spaces;
//! - a tab (`word\tword\t...`), where a word may be a literal space `" "`,
//!   which keeps the spaces of the sentence (issue #152).
//!
//! In a tagged corpus every word ends with its UPOS tag (`word/NOUN`), only
//! the space words have none. One tagged corpus trains both kinds of model:
//! the words without their tags are the corpus of a segmentation model.
//!
//! [`Corpus::read`] reads corpus files, and [`Corpus::parse`] text. Both find
//! out the separator and whether the corpus is tagged from the text itself
//! (issue #504).

use std::borrow::Cow;
use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::str::FromStr;

use crate::error::{LitseaError, Result};
use crate::language::Language;
use crate::normalize::normalize_words;
use crate::upos::Upos;

/// The byte order mark (U+FEFF) that editors saving "UTF-8 with BOM" put
/// at the start of a file.
const BOM: char = '\u{FEFF}';

/// What separates the words of a corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusFormat {
    /// A space: `word word ...`.
    Space,
    /// A tab: `word\tword\t...`; a word may be a literal space.
    Tsv,
}

impl CorpusFormat {
    /// The character between two words.
    fn separator(self) -> char {
        match self {
            CorpusFormat::Space => ' ',
            CorpusFormat::Tsv => '\t',
        }
    }
}

impl fmt::Display for CorpusFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CorpusFormat::Space => "space",
            CorpusFormat::Tsv => "tsv",
        })
    }
}

/// Error returned when parsing a [`CorpusFormat`] from a string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Unknown corpus format: '{input}' (expected 'space' or 'tsv')")]
pub struct ParseCorpusFormatError {
    input: String,
}

impl FromStr for CorpusFormat {
    type Err = ParseCorpusFormatError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "space" => Ok(CorpusFormat::Space),
            "tsv" => Ok(CorpusFormat::Tsv),
            _ => Err(ParseCorpusFormatError {
                input: s.to_string(),
            }),
        }
    }
}

/// A word of a corpus and its tag. A word has no tag in a corpus without
/// tags, and neither has a word of whitespace in a tagged corpus.
pub type CorpusWord<'a> = (&'a str, Option<Upos>);

/// The text of one file or of one [`Corpus::parse`] call.
#[derive(Debug, Clone)]
struct Part {
    /// The file, for messages.
    file: Option<String>,
    text: String,
    format: CorpusFormat,
    tagged: bool,
}

impl Part {
    /// Returns the words of a line of the text; see [`Corpus::sentences`].
    fn words<'a>(&self, line: &'a str) -> Vec<CorpusWord<'a>> {
        line.split(self.format.separator())
            .filter(|token| !token.is_empty())
            .map(|token| match split_tag(token) {
                Some((word, tag)) if self.tagged => (word, Some(tag)),
                _ => (token, None),
            })
            .collect()
    }

    /// Returns the part with its sentences as [`Corpus::normalized`] has them,
    /// or `None` if no sentence changes.
    fn normalized(&self, language: Language) -> Option<Part> {
        let mut changed = false;
        let mut text = String::with_capacity(self.text.len());
        for (_, line) in sentence_lines(&self.text) {
            let sentence = self.words(line);
            let words: Vec<&str> = sentence.iter().map(|&(word, _)| word).collect();
            if let Some(words) = normalize_words(&words, language.rewrite()) {
                changed = true;
                let words = words.into_iter().zip(&sentence).filter(|(word, _)| !word.is_empty());
                let tokens = words.map(|(word, (_, tag))| match tag {
                    Some(tag) => format!("{word}/{tag}"),
                    None => word,
                });
                let tokens: Vec<String> = tokens.collect();
                text.push_str(&tokens.join(&self.format.separator().to_string()));
            } else {
                text.push_str(line);
            }
            text.push('\n');
        }
        changed.then(|| Part {
            file: self.file.clone(),
            text,
            ..*self
        })
    }
}

/// A corpus of segmented sentences; see the module docs for its text form.
///
/// # Example
/// ```
/// use litsea::Corpus;
///
/// let corpus = Corpus::parse("これ/PRON は/ADP テスト/NOUN です/AUX\n", None)?;
/// assert!(corpus.is_tagged());
/// let words: Vec<&str> = corpus.sentences().flatten().map(|(word, _)| word).collect();
/// assert_eq!(words, ["これ", "は", "テスト", "です"]);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Corpus {
    /// One part per parsed text: each keeps its own form, so that corpora
    /// of different forms can be trained on together.
    parts: Vec<Part>,
}

/// Returns the lines of a corpus that hold a sentence, trimmed, with their
/// numbers counted from 1.
fn sentence_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty())
}

/// Splits a tagged word at its last `/`. Returns `None` for a word without
/// a UPOS tag, and for a tag without a word.
fn split_tag(token: &str) -> Option<(&str, Upos)> {
    let (word, tag) = token.rsplit_once('/')?;
    if word.is_empty() {
        return None;
    }
    Some((word, tag.parse().ok()?))
}

/// Finds out what separates the words of a corpus: tabs if it has any.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] if some lines have tabs but more
/// lines have spaces alone. One stray tab would otherwise make a word of
/// every line of a space-separated corpus.
fn detect_format(text: &str) -> Result<CorpusFormat> {
    let (mut tabbed, mut spaced) = (0usize, 0usize);
    let mut first_tab = 0;
    for (number, line) in sentence_lines(text) {
        if line.contains('\t') {
            tabbed += 1;
            if first_tab == 0 {
                first_tab = number;
            }
        } else if line.contains(' ') {
            spaced += 1;
        }
    }
    if tabbed == 0 {
        return Ok(CorpusFormat::Space);
    }
    if spaced > tabbed {
        return Err(LitseaError::InvalidData(format!(
            "line {first_tab} has a tab, but most lines separate their words with spaces; \
             remove the tab, or state the format of the corpus"
        )));
    }
    Ok(CorpusFormat::Tsv)
}

/// Finds out whether the words of a corpus have tags.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] if at least half of the words have
/// a tag, but not all. One broken word would otherwise make words such as
/// `word/NOUN` of all the others.
fn detect_tags(text: &str, format: CorpusFormat) -> Result<bool> {
    let (mut words, mut tagged) = (0usize, 0usize);
    let mut first_untagged = None;
    for (number, line) in sentence_lines(text) {
        for token in line.split(format.separator()) {
            // Also skips an empty token, of two separators in a row.
            if token.chars().all(char::is_whitespace) {
                continue;
            }
            words += 1;
            if split_tag(token).is_some() {
                tagged += 1;
            } else if first_untagged.is_none() {
                first_untagged = Some((number, token));
            }
        }
    }
    match first_untagged {
        Some((number, token)) if tagged * 2 >= words => Err(LitseaError::InvalidData(format!(
            "line {number}: '{token}' has no UPOS tag, but {tagged} of the {words} words of the \
             corpus have one ('word/NOUN')"
        ))),
        Some(_) => Ok(false),
        None => Ok(true),
    }
}

impl Corpus {
    /// Reads corpus files as one corpus, in the order given. They may have
    /// different forms.
    ///
    /// # Arguments
    /// * `paths` - The files, in UTF-8.
    /// * `format` - As for [`parse`](Self::parse), for all files.
    ///
    /// # Returns
    /// The corpus.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] without a file, an I/O error
    /// for one that cannot be read or is not UTF-8, and the errors of
    /// [`parse`](Self::parse). The message names the file.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read<P: AsRef<Path>>(paths: &[P], format: Option<CorpusFormat>) -> Result<Self> {
        let mut parts = Vec::with_capacity(paths.len());
        for path in paths {
            let file = path.as_ref().display().to_string();
            let text = std::fs::read_to_string(path).map_err(|e| {
                std::io::Error::new(e.kind(), format!("cannot read corpus {file}: {e}"))
            })?;
            let corpus = Self::parse(text, format).map_err(|e| match e {
                LitseaError::InvalidData(message) => {
                    LitseaError::InvalidData(format!("corpus {file}: {message}"))
                }
                other => other,
            })?;
            parts.extend(corpus.parts.into_iter().map(|part| Part {
                file: Some(file.clone()),
                ..part
            }));
        }
        if parts.is_empty() {
            return Err(LitseaError::InvalidInput("no corpus is given".to_string()));
        }
        Ok(Corpus { parts })
    }

    /// Reads a corpus from its text.
    ///
    /// Each line is trimmed, and lines without words are skipped. A byte
    /// order mark at the start of the text is dropped (issue #281); a
    /// U+FEFF anywhere else is part of its word.
    ///
    /// # Arguments
    /// * `text` - The text, one sentence per line.
    /// * `format` - What separates the words, or `None` to find out: a
    ///   corpus with a tab is separated by tabs.
    ///
    /// # Returns
    /// The corpus. It is tagged if every word that is not whitespace ends
    /// with `/` and a UPOS tag.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if the text has no words, if
    /// its form is not clear (tabs in a few lines of a corpus separated by
    /// spaces, or tags on at least half of the words but not on all), or if
    /// a corpus stated to be separated by spaces has a tab, which no model
    /// can hold in a word.
    pub fn parse(text: impl Into<String>, format: Option<CorpusFormat>) -> Result<Self> {
        let mut text = text.into();
        if text.starts_with(BOM) {
            text.drain(..BOM.len_utf8());
        }
        if sentence_lines(&text).next().is_none() {
            return Err(LitseaError::InvalidData("the corpus has no sentences".to_string()));
        }
        let format = match format {
            Some(format) => format,
            None => detect_format(&text)?,
        };
        if format == CorpusFormat::Space
            && let Some((number, _)) = sentence_lines(&text).find(|(_, line)| line.contains('\t'))
        {
            return Err(LitseaError::InvalidData(format!(
                "line {number} has a tab, but the words of the corpus are separated by spaces"
            )));
        }
        let tagged = detect_tags(&text, format)?;
        Ok(Corpus {
            parts: vec![Part {
                file: None,
                text,
                format,
                tagged,
            }],
        })
    }

    /// Adds the sentences of another corpus after those of this one. The
    /// two may have different forms.
    ///
    /// # Arguments
    /// * `other` - The corpus to add.
    pub fn append(&mut self, other: Corpus) {
        self.parts.extend(other.parts);
    }

    /// Returns whether the words have tags. A corpus of several texts
    /// ([`append`](Self::append)) is tagged if all of them are.
    #[must_use]
    pub fn is_tagged(&self) -> bool {
        self.parts.iter().all(|part| part.tagged)
    }

    /// Checks that the words have tags, as a POS model needs them.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`], which names the first file
    /// without tags, if [`is_tagged`](Self::is_tagged) is `false`.
    pub fn require_tags(&self) -> Result<()> {
        match self.parts.iter().find(|part| !part.tagged) {
            None => Ok(()),
            Some(part) => {
                let file = part.file.as_ref().map(|file| format!(" {file}")).unwrap_or_default();
                Err(LitseaError::InvalidInput(format!(
                    "a POS model needs a UPOS tag on every word ('word/NOUN'), and corpus{file} \
                     has none"
                )))
            }
        }
    }

    /// Returns the sentences, each as its words in order.
    ///
    /// The words of a tagged corpus come without their tags in the text.
    pub fn sentences(&self) -> impl Iterator<Item = Vec<CorpusWord<'_>>> {
        self.parts
            .iter()
            .flat_map(|part| sentence_lines(&part.text).map(|(_, line)| part.words(line)))
    }

    /// Returns the corpus in the form in which the segmenter of a language
    /// reads its sentences (issue #548). A model trained on another form looks
    /// for characters that it has not seen in training.
    ///
    /// See [`normalize_words`] for a character that combines with the word
    /// before. A word that has no character left is not in the result.
    ///
    /// # Arguments
    /// * `language` - The language of the corpus.
    ///
    /// # Returns
    /// A new corpus, or this one if no sentence changes.
    pub(crate) fn normalized(&self, language: Language) -> Cow<'_, Corpus> {
        let parts: Vec<_> = self.parts.iter().map(|part| part.normalized(language)).collect();
        if parts.iter().all(Option::is_none) {
            return Cow::Borrowed(self);
        }
        let parts = parts.into_iter().zip(&self.parts);
        Cow::Owned(Corpus {
            parts: parts.map(|(new, old)| new.unwrap_or_else(|| old.clone())).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentences of a corpus, with `-` for a word without a tag.
    fn words(corpus: &Corpus) -> Vec<Vec<String>> {
        corpus
            .sentences()
            .map(|sentence| {
                sentence
                    .iter()
                    .map(|(word, tag)| {
                        format!("{word}|{}", tag.map_or("-".to_string(), |tag| tag.to_string()))
                    })
                    .collect()
            })
            .collect()
    }

    fn parse(text: &str) -> Corpus {
        Corpus::parse(text, None).expect("a corpus")
    }

    fn error(text: &str, format: Option<CorpusFormat>) -> String {
        Corpus::parse(text, format).expect_err("an error").to_string()
    }

    #[test]
    fn test_parse_reads_the_form_from_the_text() {
        let plain = parse("これ は テスト\n\n です 。 \n");
        assert!(!plain.is_tagged());
        assert_eq!(words(&plain), [vec!["これ|-", "は|-", "テスト|-"], vec!["です|-", "。|-"]]);

        let tagged = parse("これ/PRON は/ADP\n");
        assert!(tagged.is_tagged());
        assert_eq!(words(&tagged), [["これ|PRON", "は|ADP"]]);

        // A tab makes a word of a space, and keeps a space inside a word.
        let tsv = parse("나는\t \t고양이\n");
        assert!(!tsv.is_tagged());
        assert_eq!(words(&tsv), [["나는|-", " |-", "고양이|-"]]);

        // The space words of a tagged corpus have no tag.
        let tagged_tsv = parse("Hà Nội/PROPN\t \tđẹp/ADJ\t./PUNCT\n");
        assert!(tagged_tsv.is_tagged());
        assert_eq!(words(&tagged_tsv), [["Hà Nội|PROPN", " |-", "đẹp|ADJ", ".|PUNCT"]]);
    }

    #[test]
    fn test_parse_splits_a_tag_at_the_last_slash() {
        let corpus = parse("//PUNCT 1/2/NUM\n");
        assert_eq!(words(&corpus), [["/|PUNCT", "1/2|NUM"]]);
    }

    #[test]
    fn test_parse_keeps_slashes_of_a_corpus_without_tags() {
        // "TCP/X" ends with a UPOS tag, but the other words have none.
        let corpus = parse("the TCP/X and / or\n");
        assert!(!corpus.is_tagged());
        assert_eq!(words(&corpus), [["the|-", "TCP/X|-", "and|-", "/|-", "or|-"]]);
    }

    #[test]
    fn test_parse_rejects_a_word_without_a_tag_among_tagged_words() {
        let message = error("a/DET b/NOUN\n\nc/VERB d\n", None);
        assert!(message.contains("line 3: 'd' has no UPOS tag"), "{message}");
        assert!(message.contains("3 of the 4 words"), "{message}");
        // An unknown tag, and a tag without a word, are no tags.
        for text in ["a/DET b/NOUM", "a/DET /NOUN"] {
            assert!(error(text, None).contains("has no UPOS tag"), "{text}");
        }
    }

    #[test]
    fn test_parse_rejects_a_stray_tab() {
        let message = error("a b\nc\td\ne f\n", None);
        assert!(message.contains("line 2 has a tab, but most lines"), "{message}");
        let message = error("a b\nc\td\ne f\n", Some(CorpusFormat::Space));
        assert!(message.contains("line 2 has a tab, but the words"), "{message}");

        // Lines of one word with a space are fine in a corpus with tabs.
        let corpus = parse("Hà Nội\nđẹp\t.\n");
        assert_eq!(words(&corpus), [vec!["Hà Nội|-"], vec!["đẹp|-", ".|-"]]);
    }

    #[test]
    fn test_parse_takes_the_stated_format() {
        // Without a tab anywhere, only the caller can know.
        let corpus = Corpus::parse("Hà Nội\n", Some(CorpusFormat::Tsv)).unwrap();
        assert_eq!(words(&corpus), [["Hà Nội|-"]]);
        assert_eq!(words(&parse("Hà Nội\n")), [["Hà|-", "Nội|-"]]);
    }

    #[test]
    fn test_parse_rejects_a_corpus_without_sentences() {
        for text in ["", "\n \n\t\n", "\u{FEFF}\n"] {
            assert!(error(text, None).contains("no sentences"), "{text:?}");
        }
    }

    #[test]
    fn test_parse_drops_one_byte_order_mark_at_the_start() {
        assert_eq!(words(&parse("\u{FEFF}a b\r\n")), [["a|-", "b|-"]]);
        assert_eq!(words(&parse("\u{FEFF}\u{FEFF}a b")), [["\u{FEFF}a|-", "b|-"]]);
        assert_eq!(words(&parse("a\n\u{FEFF}b")), [["a|-"], ["\u{FEFF}b|-"]]);
    }

    #[test]
    fn test_append_keeps_the_form_of_each_corpus() {
        let mut corpus = parse("a/DET b/NOUN\n");
        corpus.append(parse("c/VERB\t \td/NOUN\n"));
        assert!(corpus.is_tagged());
        assert_eq!(words(&corpus), [vec!["a|DET", "b|NOUN"], vec!["c|VERB", " |-", "d|NOUN"]]);

        corpus.append(parse("e f\n"));
        assert!(!corpus.is_tagged());
        assert_eq!(corpus.sentences().count(), 3);
    }

    #[test]
    fn test_normalized() {
        // Tags, spaces and separators stay, and lines without words are left
        // out. Only the part that changes is made anew.
        let mut corpus = parse("e\u{301}te\u{301}/NOUN\t \t1/2/NUM\n\n./PUNCT\n");
        corpus.append(parse("a b\n"));
        let normalized = corpus.normalized(Language::French);
        assert!(matches!(normalized, Cow::Owned(_)));
        assert_eq!(
            words(&normalized),
            [vec!["été|NOUN", " |-", "1/2|NUM"], vec![".|PUNCT"], vec!["a|-", "b|-"]]
        );
        let tagged: Vec<bool> = normalized.parts.iter().map(|part| part.tagged).collect();
        assert_eq!(tagged, [true, false]);

        // A word whose characters all combine with the word before is gone,
        // with its tag.
        let corpus = parse("e/NOUN \u{301}/X t/VERB\ne/NOUN \u{301}/X\n");
        let normalized = corpus.normalized(Language::French);
        assert_eq!(words(&normalized), [vec!["é|NOUN", "t|VERB"], vec!["é|NOUN"]]);

        // A space stays a word without a tag, and the marks after it, which
        // change their order, keep theirs.
        let corpus = parse("a/NOUN\t \t\u{651}\u{64E}/SYM\n");
        let normalized = corpus.normalized(Language::Persian);
        assert_eq!(words(&normalized), [["a|NOUN", " |-", "\u{64E}\u{651}|SYM"]]);

        // A word of a corpus without tags keeps what looks like one.
        let corpus = parse("the TCP/X cafe\u{301}\n");
        let normalized = corpus.normalized(Language::French);
        assert_eq!(words(&normalized), [["the|-", "TCP/X|-", "café|-"]]);

        // The letters that a language replaces, for that language alone.
        let corpus = parse("oraşul/NOUN\n");
        assert_eq!(words(&corpus.normalized(Language::Romanian)), [["orașul|NOUN"]]);
        for (corpus, language) in [
            (corpus, Language::French),
            (parse("été/NOUN\t \t./PUNCT\n"), Language::French),
            (parse("orașul/NOUN\n"), Language::Romanian),
        ] {
            assert!(matches!(corpus.normalized(language), Cow::Borrowed(_)), "{corpus:?}");
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_read_names_the_file_in_its_errors() {
        let dir = tempfile::TempDir::new().expect("a directory");
        let write = |name: &str, text: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, text).expect("write");
            path
        };
        let tagged = write("tagged.txt", "\u{FEFF}これ/PRON は/ADP\n".as_bytes());
        let plain = write("plain.tsv", "나는\t \t고양이\n".as_bytes());

        let corpus = Corpus::read(&[&tagged, &plain], None).expect("a corpus");
        assert_eq!(words(&corpus), [&["これ|PRON", "は|ADP"][..], &["나는|-", " |-", "고양이|-"]]);
        assert!(!corpus.is_tagged());
        let error = corpus.require_tags().expect_err("no tags").to_string();
        assert!(error.contains("corpus ") && error.contains("plain.tsv has none"), "{error}");
        let corpus = Corpus::read(&[&tagged], None).expect("a corpus");
        corpus.require_tags().expect("tags");

        let read = |path: &Path, format| Corpus::read(&[&tagged, path], format).expect_err("error");
        let error = read(&dir.path().join("none.txt"), None);
        assert!(matches!(&error, LitseaError::Io(e) if e.kind() == std::io::ErrorKind::NotFound));
        assert!(error.to_string().starts_with("cannot read corpus "), "{error}");
        assert!(error.to_string().contains("none.txt: "), "{error}");
        let error = read(&write("latin1.txt", b"caf\xe9\n"), None).to_string();
        assert!(error.contains("latin1.txt: "), "{error}");
        let error = read(&write("empty.txt", b"\n"), None);
        assert!(matches!(error, LitseaError::InvalidData(_)), "{error:?}");
        assert!(error.to_string().contains("empty.txt: the corpus has no sentences"), "{error}");
        // The format is that of every file.
        let error = read(&plain, Some(CorpusFormat::Space)).to_string();
        assert!(error.contains("plain.tsv: line 1 has a tab"), "{error}");

        let error = Corpus::read::<&Path>(&[], None).expect_err("no file");
        assert!(matches!(error, LitseaError::InvalidInput(_)), "{error:?}");
    }

    #[test]
    fn test_format_from_str_and_display() {
        for format in [CorpusFormat::Space, CorpusFormat::Tsv] {
            assert_eq!(format.to_string().parse(), Ok(format));
        }
        let error = "csv".parse::<CorpusFormat>().unwrap_err();
        assert_eq!(error.to_string(), "Unknown corpus format: 'csv' (expected 'space' or 'tsv')");
    }
}
