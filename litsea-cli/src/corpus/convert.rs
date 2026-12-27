//! The `corpus convert` command: CoNLL-U to a tagged corpus.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::Args;

use litsea::CorpusFormat;

use super::conllu::{self, Sentence, Word};
use super::{Line, Token, write};

/// Arguments for the corpus convert command.
#[derive(Debug, Args)]
#[command(
    about = "Make a corpus from the CoNLL-U files of a treebank",
    long_about = "Make a corpus from the CoNLL-U files of a treebank, such as those of Universal \
        Dependencies.\n\n\
        Every word gets its UPOS tag (word/NOUN), and every space of the text is a word of its \
        own, so that the corpus trains both kinds of model. For a language written without \
        spaces, --format space gives the words separated by spaces instead."
)]
pub(super) struct ConvertArgs {
    /// What separates the words: "tsv" (tabs, with a word ' ' for every space
    /// of the text), or "space" (the spaces of the text are lost)
    #[arg(long, default_value_t = CorpusFormat::Tsv, value_parser = CorpusFormat::from_str)]
    format: CorpusFormat,

    /// Write one paragraph per line instead of one sentence. For a treebank
    /// whose sentences are much shorter than the text a model will see
    #[arg(long)]
    paragraphs: bool,

    /// The CoNLL-U files, written in this order
    #[arg(required = true, value_name = "CONLLU")]
    conllu_files: Vec<PathBuf>,

    /// Where to write the corpus
    #[arg(value_name = "CORPUS")]
    corpus_file: PathBuf,
}

/// Makes a corpus from CoNLL-U files.
///
/// # Arguments
/// * `args` - The arguments for the corpus convert command [`ConvertArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(super) fn convert(args: ConvertArgs) -> Result<(), Box<dyn Error>> {
    check_destination(&args.corpus_file)?;
    let mut lines = Vec::new();
    let mut num_sentences = 0;
    for path in &args.conllu_files {
        let file_error = |message: String| format!("{}, {}", path.display(), message);
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
        let sentences = conllu::sentences(&text).map_err(file_error)?;
        if sentences.is_empty() {
            return Err(format!("{} has no sentences", path.display()).into());
        }
        if args.format == CorpusFormat::Space {
            check_words(&sentences).map_err(file_error)?;
        }
        num_sentences += sentences.len();
        lines.extend(corpus_lines(&sentences, args.format, args.paragraphs));
    }
    write(&args.corpus_file, &lines, args.format)?;
    eprintln!("Sentences: {num_sentences}");
    if args.paragraphs {
        eprintln!("Paragraphs: {}", lines.len());
    }
    Ok(())
}

/// Checks that the corpus does not replace a treebank: with the corpus
/// forgotten, the last CoNLL-U file is where it would go.
fn check_destination(path: &Path) -> Result<(), Box<dyn Error>> {
    // Reading a pipe such as /dev/stdout would wait for what is written to it.
    if !path.is_file() {
        return Ok(());
    }
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    // A treebank in another encoding is still one.
    if conllu::is_conllu(&String::from_utf8_lossy(&bytes)) {
        return Err(format!("{} is a CoNLL-U file, and stays as it is", path.display()).into());
    }
    Ok(())
}

/// Checks that no word has a space, where spaces separate the words.
fn check_words(sentences: &[Sentence]) -> Result<(), String> {
    match sentences.iter().flat_map(|s| &s.words).find(|word| word.text.contains(' ')) {
        Some(word) => Err(format!(
            "line {}: {:?} has a space, which separates the words of the corpus; leave out \
             `--format space`",
            word.line, word.text
        )),
        None => Ok(()),
    }
}

/// Returns the lines of the corpus: one per sentence, or one per paragraph.
///
/// The space between two words, and that between two sentences of a
/// paragraph, becomes a word if tabs separate the words.
fn corpus_lines(
    sentences: &[Sentence],
    format: CorpusFormat,
    paragraphs: bool,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    // Whether the text has a space after the last word written.
    let mut space = false;
    for sentence in sentences {
        if lines.is_empty() || !paragraphs || sentence.starts_paragraph {
            lines.push(Line::new());
            space = false;
        }
        let line = lines.last_mut().expect("a line was added");
        for Word {
            text,
            tag,
            space_after,
            ..
        } in &sentence.words
        {
            if space && format == CorpusFormat::Tsv {
                line.push(Token::space());
            }
            line.push(Token::new(text.clone(), Some(*tag)));
            space = *space_after;
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::text;
    use litsea::Upos;

    /// Two paragraphs, of two sentences and of one: "a b." "c" / "d".
    fn sentences() -> Vec<Sentence> {
        let sentence = |words: &[(&str, bool)], starts_paragraph| Sentence {
            words: words
                .iter()
                .map(|(text, space_after)| Word {
                    text: text.to_string(),
                    tag: Upos::X,
                    space_after: *space_after,
                    line: 1,
                })
                .collect(),
            starts_paragraph,
        };
        vec![
            sentence(&[("a", true), ("b", false), (".", true)], true),
            sentence(&[("c", false)], false),
            sentence(&[("d", true)], false),
            sentence(&[("e", true)], true),
        ]
    }

    fn converted(format: CorpusFormat, paragraphs: bool) -> Vec<String> {
        corpus_lines(&sentences(), format, paragraphs).iter().map(text).collect()
    }

    /// The space after a sentence is not written at the end of its line, but
    /// before the next sentence of its paragraph.
    #[test]
    fn test_tsv() {
        assert_eq!(converted(CorpusFormat::Tsv, false), ["a/X\t \tb/X\t./X", "c/X", "d/X", "e/X"]);
        assert_eq!(converted(CorpusFormat::Tsv, true), ["a/X\t \tb/X\t./X\t \tc/X\td/X", "e/X"]);
    }

    #[test]
    fn test_space() {
        assert_eq!(converted(CorpusFormat::Space, false), ["a/X\tb/X\t./X", "c/X", "d/X", "e/X"]);
        assert_eq!(converted(CorpusFormat::Space, true), ["a/X\tb/X\t./X\tc/X\td/X", "e/X"]);
    }
}
