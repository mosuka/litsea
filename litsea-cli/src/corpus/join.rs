//! The `corpus join` command: several sentences in one line.

use std::error::Error;
use std::path::PathBuf;

use clap::Args;

use litsea::CorpusFormat;

use super::random::Random;
use super::{Line, Token, lines, parse_fraction, read_spaced, write};

/// Marks that end a sentence.
const FINAL: [char; 9] = ['.', '?', '!', '…', '。', '！', '？', '؟', '।'];
/// Closing marks that may follow them.
const CLOSING: [&str; 10] = ["\"", "'", "”", "’", "»", ")", "]", "」", "』", "）"];

/// Arguments for the corpus join command.
#[derive(Debug, Args)]
#[command(
    about = "Put some of the sentences into one line with the one before",
    long_about = "Put some of the sentences into one line with the one before.\n\n\
        A treebank has one sentence per line, so a model trained on it never sees a period that \
        ends a sentence in the middle of a line, and leaves it in the word before (\"home.\" in \
        \"I went home. She stayed.\"). Run this after the other corpus commands, on the corpus of \
        a language that puts a space between two sentences.\n\n\
        A sentence is only put after one that ends with a mark such as a period. The corpus must \
        be separated by tabs, as `litsea corpus convert` writes it."
)]
pub(super) struct JoinArgs {
    /// Share of the sentences to put after the one before, in 0.0..=1.0
    #[arg(long, value_name = "SHARE", default_value_t = 0.25, value_parser = parse_fraction)]
    fraction: f64,

    /// The most sentences of the corpus in one line [default: no limit]
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    max_sentences: Option<u32>,

    /// Seed of the random choices: the same seed gives the same corpus
    #[arg(long, value_name = "N", default_value_t = 0)]
    seed: u64,

    /// The corpus
    #[arg(value_name = "CORPUS")]
    corpus_file: PathBuf,

    /// Where to write the new corpus
    #[arg(value_name = "OUTPUT")]
    output_file: PathBuf,
}

/// Joins sentences of a corpus.
///
/// # Arguments
/// * `args` - The arguments for the corpus join command [`JoinArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(super) fn join(args: JoinArgs) -> Result<(), Box<dyn Error>> {
    let corpus = read_spaced(&args.corpus_file)?;
    let sentences = lines(&corpus);
    eprintln!("Sentences: {}", sentences.len());
    let mut random = Random::new(args.seed, "join");
    let lines = joined(sentences, args.max_sentences.map(|n| n as usize), || {
        random.chance(args.fraction)
    });
    eprintln!("Lines: {}", lines.len());
    write(&args.output_file, &lines, CorpusFormat::Tsv)
}

/// Puts sentences after the one before them, with a space in between.
///
/// # Arguments
/// * `sentences` - The lines of a corpus.
/// * `max_sentences` - The most of them in one line, or `None` for any
///   number.
/// * `selects` - Whether to join the next sentence. Asked for every one, so
///   that the choices do not depend on the sentences.
fn joined<'a>(
    sentences: Vec<Line<'a>>,
    max_sentences: Option<usize>,
    mut selects: impl FnMut() -> bool,
) -> Vec<Line<'a>> {
    let mut lines: Vec<Line<'a>> = Vec::new();
    // How many sentences the last line has.
    let mut count = 0;
    for sentence in sentences {
        let selected = selects();
        match lines.last_mut() {
            Some(line)
                if selected && max_sentences.is_none_or(|max| count < max) && is_ended(line) =>
            {
                line.push(Token::space());
                line.extend(sentence);
                count += 1;
            }
            _ => {
                lines.push(sentence);
                count = 1;
            }
        }
    }
    lines
}

/// Whether a line ends with a mark that ends a sentence, maybe before closing
/// quotation marks and brackets.
fn is_ended(line: &Line<'_>) -> bool {
    line.iter()
        .rev()
        .find(|token| !CLOSING.contains(&&*token.word))
        .is_some_and(|token| token.word.ends_with(FINAL))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    fn join_all(sentences: &[&str], max_sentences: Option<usize>) -> Vec<String> {
        let sentences = sentences.iter().map(|text| line(text)).collect();
        joined(sentences, max_sentences, || true).iter().map(text).collect()
    }

    #[test]
    fn test_joined() {
        let sentences = ["a/X\t./PUNCT", "b/X\t./PUNCT", "c/X\t./PUNCT", "d/X"];
        assert_eq!(
            join_all(&sentences, None),
            ["a/X\t./PUNCT\t \tb/X\t./PUNCT\t \tc/X\t./PUNCT\t \td/X"]
        );
        assert_eq!(
            join_all(&sentences, Some(3)),
            ["a/X\t./PUNCT\t \tb/X\t./PUNCT\t \tc/X\t./PUNCT", "d/X"]
        );
        assert_eq!(join_all(&sentences, Some(1)), sentences);
        // Only after the end of a sentence.
        assert_eq!(join_all(&["a", "b.", "c"], None), ["a", "b.\t \tc"]);
    }

    /// Only the sentences chosen are joined, to the line before them.
    #[test]
    fn test_joined_chooses() {
        let sentences: Vec<Line> = ["a.", "b.", "c.", "d."].map(line).into();
        let mut choices = [true, false, true, false].into_iter();
        let lines = joined(sentences, None, || choices.next().expect("one choice per sentence"));
        assert_eq!(lines.iter().map(text).collect::<Vec<_>>(), ["a.", "b.\t \tc.", "d."]);
        assert_eq!(choices.next(), None);
    }

    #[test]
    fn test_is_ended() {
        let mut failures = Vec::new();
        for (sentence, expected) in [
            ("a\t.", true),
            ("a\t?!", true),
            ("a\t؟\t»", true),
            ("a\t।", true),
            ("etc.", true),
            ("a\t…\t»", true),
            ("a\t。\t」\t）", true),
            ("a\t.\t\"\t)", true),
            ("a", false),
            ("a\t,", false),
            ("a\t:\t\"", false),
            ("\"\t)", false),
            // A no-break space before the closing mark, as in typeset French.
            ("a\t.\t\u{A0}\t»", false),
        ] {
            if is_ended(&line(sentence)) != expected {
                failures.push(format!("{sentence}: not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
