//! What several commands read: corpora, text without its byte order mark,
//! and the user dictionary.

use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

use litsea::{Corpus, CorpusFormat, Language, Upos, UserDictionary};

/// The help text of a `--language` option: what the language is of, and the
/// names of all languages.
///
/// # Arguments
/// * `of` - What the language is of, such as `"Language of the corpus"`.
///
/// # Returns
/// The text, such as `"Language of the corpus (japanese, chinese, or korean)"`.
pub(crate) fn language_help(of: &str) -> String {
    let names: Vec<String> = Language::ALL.iter().map(Language::to_string).collect();
    match names.split_last() {
        Some((last, rest)) => format!("{of} ({}, or {last})", rest.join(", ")),
        None => of.to_string(),
    }
}

/// Reads a corpus file.
///
/// # Arguments
/// * `path` - The file.
/// * `format` - What separates its words, or `None` to read it from the
///   file.
/// * `pos` - Whether its words must have tags.
///
/// # Returns
/// The corpus.
///
/// # Errors
/// Returns an error that names the file if it cannot be read, is not a
/// corpus, or has no tags and needs them.
pub(crate) fn read_corpus(
    path: &Path,
    format: Option<CorpusFormat>,
    pos: bool,
) -> Result<Corpus, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read corpus {}: {}", path.display(), e))?;
    let corpus =
        Corpus::parse(text, format).map_err(|e| format!("corpus {}: {}", path.display(), e))?;
    if pos && !corpus.is_tagged() {
        return Err(format!(
            "corpus {}: --pos needs a UPOS tag on every word (word/NOUN)",
            path.display()
        )
        .into());
    }
    Ok(corpus)
}

/// Returns the sentences of a corpus as their words, to score a
/// segmentation model on.
pub(crate) fn gold_words(corpus: &Corpus) -> impl Iterator<Item = Vec<&str>> {
    corpus
        .sentences()
        .map(|sentence| sentence.into_iter().map(|(word, _)| word).collect())
}

/// Returns the sentences of a tagged corpus as their words and tags, to
/// score a POS model on. A word of whitespace, the only one without a tag,
/// gets [`Upos::X`]; it is not scored.
pub(crate) fn gold_tagged_words(corpus: &Corpus) -> impl Iterator<Item = Vec<(&str, Upos)>> {
    corpus.sentences().map(|sentence| {
        sentence.into_iter().map(|(word, tag)| (word, tag.unwrap_or(Upos::X))).collect()
    })
}

/// Reads the lines of a text input, as [`BufRead::lines`] does, but drops a
/// byte order mark (U+FEFF) from the start of the first line (issues #275,
/// #281).
///
/// Editors that save "UTF-8 with BOM" put it there, where it would become
/// part of the first word. Dropping it before anything else lets a
/// BOM-only first line count as empty. A U+FEFF anywhere else, including a
/// second one at the start, is kept.
///
/// # Arguments
/// * `reader` - The input: stdin or the user dictionary.
///
/// # Returns
/// The lines without their terminators, or the read error of a line.
pub(crate) fn lines_without_bom<R: BufRead>(reader: R) -> impl Iterator<Item = io::Result<String>> {
    reader.lines().enumerate().map(|(index, line)| {
        let mut line = line?;
        if index == 0 && line.starts_with('\u{FEFF}') {
            line.drain(..'\u{FEFF}'.len_utf8());
        }
        Ok(line)
    })
}

/// Loads the user dictionary named by `--user-words` (issues #263, #264,
/// #276).
///
/// The file is UTF-8 with one entry per line: a word, optionally followed
/// by a TAB and a UPOS tag (`word<TAB>UPOS`). A byte order mark (U+FEFF)
/// at the start of the file is dropped (issue #275); anywhere else it is
/// part of its word. Otherwise only the line terminator (`\n` or `\r\n`)
/// is stripped — a word is matched exactly as written, so leading or
/// trailing spaces are part of it — empty lines are skipped,
/// and there is no comment syntax. A line is split at its first TAB; the
/// tag is trimmed of surrounding whitespace and must be one of the 17
/// UPOS tags. An untagged word of one character is dropped by
/// [`UserDictionary::add`]; a tagged one becomes a tag-only entry through
/// [`UserDictionary::add_with_pos`], which changes no boundary and retags
/// only the tokens that are exactly that character. A word may appear on
/// several lines; giving it two different tags is an error, while an
/// untagged repetition of a tagged word keeps the tag.
///
/// # Arguments
/// * `path` - The dictionary file, or `None` when `--user-words` was not
///   given.
/// * `gate` - The `--user-words-gate` value, validated by
///   [`UserDictionary::set_gate`].
///
/// # Returns
/// `Ok(None)` without a path; otherwise the loaded dictionary (possibly
/// empty, which leaves segmentation unchanged).
///
/// # Errors
/// Returns an error naming the file if it cannot be opened; an error naming
/// the file and the line for a line that cannot be read (for example
/// invalid UTF-8), an empty word before a TAB, more than two columns, an
/// empty or unknown tag, or a word tagged differently on two lines; or the
/// [`LitseaError::InvalidInput`] from `set_gate` if the gate is outside
/// `0.0..=1.0`.
pub(crate) fn load_user_dictionary(
    path: Option<&Path>,
    gate: Option<f64>,
) -> Result<Option<UserDictionary>, Box<dyn Error>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let file = File::open(path)
        .map_err(|e| format!("cannot read user dictionary {}: {}", path.display(), e))?;
    let mut dictionary = UserDictionary::new();
    // The tag and line number of each tagged word, to report a word that
    // is tagged differently on two lines.
    let mut tagged: HashMap<String, (Upos, usize)> = HashMap::new();
    for (index, line) in lines_without_bom(io::BufReader::new(file)).enumerate() {
        let line = line.map_err(|e| {
            format!("cannot read user dictionary {}, line {}: {}", path.display(), index + 1, e)
        })?;
        if line.is_empty() {
            continue;
        }
        let line_number = index + 1;
        let invalid = |message: String| -> Box<dyn Error> {
            format!("user dictionary {}, line {}: {}", path.display(), line_number, message).into()
        };
        let Some((word, tag)) = line.split_once('\t') else {
            dictionary.add(&line);
            continue;
        };
        if word.is_empty() {
            return Err(invalid("empty word before the TAB".to_string()));
        }
        if tag.contains('\t') {
            return Err(invalid(
                "too many columns (expected a word, optionally followed by a TAB and a UPOS tag)"
                    .to_string(),
            ));
        }
        let tag = tag.trim();
        if tag.is_empty() {
            return Err(invalid(format!("empty UPOS tag after {word:?}")));
        }
        let pos: Upos = tag.parse().map_err(|_| {
            let expected: Vec<String> = Upos::ALL.iter().map(Upos::to_string).collect();
            invalid(format!("unknown UPOS tag {tag:?} (expected one of {})", expected.join(", ")))
        })?;
        match tagged.get(word) {
            Some(&(first, first_line)) if first != pos => {
                return Err(invalid(format!(
                    "{word:?} is tagged {pos} here but {first} on line {first_line}"
                )));
            }
            Some(_) => {}
            None => {
                tagged.insert(word.to_string(), (pos, line_number));
                dictionary.add_with_pos(word, pos);
            }
        }
    }
    dictionary.set_gate(gate)?;
    Ok(Some(dictionary))
}
