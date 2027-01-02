//! The `corpus` command: making training corpora (issue #504).
//!
//! - `convert` makes a corpus from the CoNLL-U files of a treebank;
//! - `augment` rewrites and adds sentences, so that the corpus also shows
//!   what the text of the language has and a treebank does not;
//! - `join` puts several sentences into one line, as running text does.

mod abbreviations;
mod afrikaans;
mod arabic;
mod attached;
mod augment;
mod conllu;
mod convert;
mod czech;
mod diacritics;
mod dotted;
mod hindi;
mod italian;
mod join;
mod marathi;
mod mend;
mod numbers;
mod open_ends;
mod other_scripts;
mod polish;
mod punctuation;
mod random;
mod romanian;
mod short_names;
mod turkish;
mod typeset;

use std::borrow::Cow;
use std::error::Error;
use std::fs;
use std::path::Path;

use clap::{Args, Subcommand};

use litsea::{Corpus, CorpusFormat, Upos};

/// Arguments for the corpus command.
#[derive(Debug, Args)]
#[command(about = "Make a training corpus from a treebank")]
pub(crate) struct CorpusArgs {
    #[command(subcommand)]
    command: CorpusCommands,
}

/// Subcommands of the corpus command.
//
// The arguments of each have its help. A doc comment here would replace it.
#[derive(Debug, Subcommand)]
enum CorpusCommands {
    Convert(convert::ConvertArgs),
    Augment(augment::AugmentArgs),
    Join(join::JoinArgs),
}

/// Runs a subcommand of the corpus command.
///
/// # Arguments
/// * `args` - The arguments for the corpus command [`CorpusArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) fn corpus(args: CorpusArgs) -> Result<(), Box<dyn Error>> {
    match args.command {
        CorpusCommands::Convert(args) => convert::convert(args),
        CorpusCommands::Augment(args) => augment::augment(args),
        CorpusCommands::Join(args) => join::join(args),
    }
}

/// The word that stands for a space between two words.
const SPACE: &str = " ";

/// A word of a corpus and its tag. Its text is borrowed from the corpus until
/// a command rewrites it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Token<'a> {
    word: Cow<'a, str>,
    /// `None` for a word of whitespace, and in a corpus without tags.
    tag: Option<Upos>,
}

impl<'a> Token<'a> {
    fn new(word: impl Into<Cow<'a, str>>, tag: Option<Upos>) -> Self {
        Token {
            word: word.into(),
            tag,
        }
    }

    /// A space between two words.
    fn space() -> Self {
        Token::new(SPACE, None)
    }

    /// Whether the word is exactly one plain space.
    fn is_space(&self) -> bool {
        self.word == SPACE
    }

    /// Whether the word is whitespace of any kind, such as a no-break space.
    fn is_whitespace(&self) -> bool {
        !self.word.is_empty() && self.word.chars().all(char::is_whitespace)
    }
}

/// The words of one line of a corpus.
type Line<'a> = Vec<Token<'a>>;

/// Reads a corpus whose words are separated by tabs, for a command that
/// changes the spaces between them.
///
/// # Errors
/// Returns the errors of [`Corpus::read`], and an error for a corpus without
/// spaces between its words: one separated by spaces, or of a language
/// written without them.
fn read_spaced(path: &Path) -> Result<Corpus, Box<dyn Error>> {
    read_tsv(path, |corpus| corpus.sentences().flatten().any(|(word, _)| word == SPACE))
}

/// Reads a corpus whose words are separated by tabs, of a language that may be
/// written without spaces.
///
/// # Errors
/// Returns the errors of [`Corpus::read`], and an error for a corpus separated by
/// spaces, which has words with a space inside and none that is a space.
fn read_unspaced(path: &Path) -> Result<Corpus, Box<dyn Error>> {
    read_tsv(path, |corpus| {
        let any = |is: fn(&str) -> bool| corpus.sentences().flatten().any(|(word, _)| is(word));
        any(|word| word == SPACE) || !any(|word| word.contains(SPACE))
    })
}

/// Reads a corpus whose words are separated by tabs.
///
/// # Arguments
/// * `path` - The corpus.
/// * `has_spaces` - Whether a corpus has the spaces of its text, as far as its
///   language has any.
///
/// # Errors
/// Returns the errors of [`Corpus::read`], and an error if `has_spaces` is false.
fn read_tsv(path: &Path, has_spaces: impl Fn(&Corpus) -> bool) -> Result<Corpus, Box<dyn Error>> {
    let corpus = Corpus::read(&[path], Some(CorpusFormat::Tsv))?;
    if !has_spaces(&corpus) {
        return Err(format!(
            "corpus {} has no spaces between its words: this command needs a corpus separated by \
             tabs, with a word ' ' for every space of the text, as `litsea corpus convert` \
             writes it",
            path.display()
        )
        .into());
    }
    Ok(corpus)
}

/// Returns the lines of a corpus.
fn lines(corpus: &Corpus) -> Vec<Line<'_>> {
    corpus
        .sentences()
        .map(|sentence| sentence.into_iter().map(|(word, tag)| Token::new(word, tag)).collect())
        .collect()
}

/// Writes a corpus.
///
/// # Arguments
/// * `path` - Where to write it.
/// * `lines` - Its lines.
/// * `format` - What separates the words.
///
/// # Errors
/// Returns an error that names the file if it cannot be written.
fn write<'l, 'a: 'l>(
    path: &Path,
    lines: impl IntoIterator<Item = &'l Line<'a>>,
    format: CorpusFormat,
) -> Result<(), Box<dyn Error>> {
    let separator = match format {
        CorpusFormat::Space => ' ',
        CorpusFormat::Tsv => '\t',
    };
    let mut text = String::new();
    for line in lines {
        for (index, token) in line.iter().enumerate() {
            if index > 0 {
                text.push(separator);
            }
            text.push_str(&token.word);
            if let Some(tag) = token.tag {
                text.push('/');
                text.push_str(&tag.to_string());
            }
        }
        text.push('\n');
    }
    fs::write(path, text)
        .map_err(|e| format!("cannot write corpus {}: {}", path.display(), e).into())
}

/// Parses a share of the lines, in `0.0..=1.0`.
fn parse_fraction(text: &str) -> Result<f64, String> {
    match text.parse() {
        Ok(fraction) if (0.0..=1.0).contains(&fraction) => Ok(fraction),
        _ => Err("expected a number in 0.0..=1.0".to_string()),
    }
}

/// Lines to test on.
#[cfg(test)]
mod testing {
    use litsea::Upos;

    use super::conllu::{Sentence, sentences};
    use super::{Line, Token};

    /// Reads a line as it stands in a corpus file, with tags if every word
    /// that is not whitespace has one.
    pub(super) fn line(text: &str) -> Line<'_> {
        let tagged = |token: &str| {
            let (word, tag) = token.rsplit_once('/')?;
            Some(Token::new(word.to_string(), Some(tag.parse().ok()?)))
        };
        let tokens: Vec<&str> = text.split('\t').collect();
        let has_tags = tokens.iter().all(|t| t.trim().is_empty() || tagged(t).is_some());
        tokens
            .into_iter()
            .map(|token| match tagged(token) {
                Some(token) if has_tags => token,
                _ => Token::new(token, None),
            })
            .collect()
    }

    /// Writes a line as it stands in a corpus file.
    pub(super) fn text(line: &Line<'_>) -> String {
        let tokens: Vec<String> = line
            .iter()
            .map(|token| match token.tag {
                Some(tag) => format!("{}/{}", token.word, tag),
                None => token.word.to_string(),
            })
            .collect();
        tokens.join("\t")
    }

    /// The words of a sentence after they are cut in one way, with `|` between
    /// two that no space separates.
    ///
    /// # Arguments
    /// * `mend` - What cuts the words.
    /// * `text` - The words of the treebank in the same form. Those that a tag
    ///   follows (`है/AUX`) have that tag, and the others `X`.
    pub(super) fn mended(mend: fn(Sentence) -> Option<Sentence>, text: &str) -> String {
        let mut rows = String::new();
        for run in text.split(' ') {
            let words: Vec<&str> = run.split('|').collect();
            for (n, word) in words.iter().enumerate() {
                let tagged = word.rsplit_once('/').filter(|(_, tag)| tag.len() > 2);
                let (form, tag) = tagged.unwrap_or((word, "X"));
                let misc = if n + 1 < words.len() { "SpaceAfter=No" } else { "_" };
                let id = rows.lines().count() + 1;
                rows += &format!("{id}\t{form}\t_\t{tag}\t_\t_\t_\t_\t_\t{misc}\n");
            }
        }
        let words = mend(sentences(&rows).expect("CoNLL-U").remove(0)).expect("a sentence").words;
        let mut result = String::new();
        for (n, word) in words.iter().enumerate() {
            result += &word.text;
            if word.tag != Upos::X {
                result += &format!("/{}", word.tag);
            }
            if n + 1 < words.len() {
                result += if word.space_after { " " } else { "|" };
            }
        }
        result
    }

    /// Checks what sentences become, in the form of [`mended`].
    pub(super) fn check_mend(mend: fn(Sentence) -> Option<Sentence>, cases: &[(&str, &str)]) {
        let mut failures = Vec::new();
        for (text, expected) in cases {
            let got = mended(mend, text);
            if got != *expected {
                failures.push(format!("{text}: {got}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
