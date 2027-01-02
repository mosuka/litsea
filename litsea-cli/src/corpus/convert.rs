//! The `corpus convert` command: CoNLL-U to a tagged corpus.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::Args;

use litsea::{CorpusFormat, Language};

use super::conllu::{self, Sentence, Word};
use super::{
    Line, Token, afrikaans, arabic, czech, hindi, italian, marathi, polish, romanian, turkish,
    write,
};

/// Arguments for the corpus convert command.
#[derive(Debug, Args)]
#[command(
    about = "Make a corpus from the CoNLL-U files of a treebank",
    long_about = "Make a corpus from the CoNLL-U files of a treebank, such as those of Universal \
        Dependencies.\n\n\
        Every word gets its UPOS tag (word/NOUN), and every space of the text is a word of its \
        own, so that the corpus trains both kinds of model. For a language written without \
        spaces, --format space gives the words separated by spaces instead.\n\n\
        The words are those of the treebank. With --language, they are cut in one way where the \
        treebanks of a language differ from each other and between their splits.\n\n\
        - turkish: a copula is a word after a noun (güzel, di) and an ending after the tense of \
        a verb (geliyordu).\n\
        - romanian: a percentage (35%), a range (20-40) and a number with a slash (275/2004) are \
        one word, and so is a compound (prim-ministru).\n\
        - czech: the words stay, and the spaces of UD Czech-CAC move to where Czech has them \
        (je-li for je- li).\n\
        - italian: a preposition with its article (ai, dagli), a compound (Emilia-Romagna) and a \
        number with a mark inside (2004-2006) are one word. The spaces of UD Italian-MarkIT move \
        to where Italian has them, and some words of UD Italian-PUD get the tags that they have \
        in the other treebanks (milioni/NOUN).\n\
        - hindi: an abbreviation keeps its period (डॉ.), and three periods are one word. An \
        amount ($, 100) is two words, and a range (2013, -, 2014) three.\n\
        - arabic: بما is two words (ب, ما), and so is a number with the article or an era \
        (الـ, 84). فيما, مما, an abbreviation with its period (د.) and three periods are one.\n\
        - afrikaans: a number with a space (3 000) is two words. Numbers, acronyms, \
        abbreviations and the first parts of compounds (winter-) get the tags that UD means for \
        them (1998/NUM, GCIS/PROPN), not SYM and X.\n\
        - marathi: the marks of UD Marathi-CMUPAN lose the spaces around them, and an \
        abbreviation keeps its period (श्री.). Conjunctions, demonstratives and the forms of `to \
        be` get the tags that UD means for them (आणि/CCONJ, आहे/AUX). A sentence with a word that \
        is tagged as a mark is left out.\n\
        - polish: a number in digits gets the tag NUM, also where it is read as an ordinal (w \
        1998 roku)."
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

    /// Language of the treebank, to cut its words in one way. Those of the
    /// languages that are not listed need no option
    #[arg(short, long, value_parser = parse_language,
        help = format!(
            "Language of the treebank, to cut its words in one way: {}. The treebanks of the \
             other languages need no option",
            languages()
        ))]
    language: Option<Language>,

    /// The CoNLL-U files, written in this order
    #[arg(required = true, value_name = "CONLLU")]
    conllu_files: Vec<PathBuf>,

    /// Where to write the corpus
    #[arg(value_name = "CORPUS")]
    corpus_file: PathBuf,
}

/// Cuts the words of a sentence in one way, or leaves the sentence out.
type Mend = fn(Sentence) -> Option<Sentence>;

/// Returns what cuts the words of the treebanks of a language in one way, or
/// `None` if they need nothing.
fn mend(language: Language) -> Option<Mend> {
    match language {
        Language::Turkish => Some(turkish::mend),
        Language::Romanian => Some(romanian::mend),
        Language::Czech => Some(czech::mend),
        Language::Italian => Some(italian::mend),
        Language::Hindi => Some(hindi::mend),
        Language::Arabic => Some(arabic::mend),
        Language::Afrikaans => Some(afrikaans::mend),
        Language::Marathi => Some(marathi::mend),
        Language::Polish => Some(polish::mend),
        _ => None,
    }
}

/// The names of the languages whose treebanks are cut in one way here.
fn languages() -> String {
    let languages = Language::ALL.iter().filter(|language| mend(**language).is_some());
    languages.map(Language::to_string).collect::<Vec<_>>().join(", ")
}

/// Parses a language whose treebanks are cut in one way here.
fn parse_language(text: &str) -> Result<Language, String> {
    let language = Language::from_str(text).map_err(|e| e.to_string())?;
    match mend(language) {
        Some(_) => Ok(language),
        None => Err(format!(
            "a treebank of {language} needs no language, only one of {}",
            languages()
        )),
    }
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
    let mend = args.language.and_then(mend);
    let mut lines = Vec::new();
    let mut num_sentences = 0;
    let mut left_out = 0;
    for path in &args.conllu_files {
        let file_error = |message: String| format!("{}, {}", path.display(), message);
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
        let mut sentences = conllu::sentences(&text).map_err(file_error)?;
        if sentences.is_empty() {
            return Err(format!("{} has no sentences", path.display()).into());
        }
        if args.format == CorpusFormat::Space {
            check_words(&sentences).map_err(file_error)?;
        }
        num_sentences += sentences.len();
        if let Some(mend) = mend {
            let read = sentences.len();
            let mut starts_paragraph = false;
            sentences = sentences
                .into_iter()
                .filter_map(|sentence| {
                    // The next sentence starts the paragraph if this one is left
                    // out.
                    starts_paragraph |= sentence.starts_paragraph;
                    let mut sentence = mend(sentence)?;
                    sentence.starts_paragraph = std::mem::take(&mut starts_paragraph);
                    Some(sentence)
                })
                .collect();
            left_out += read - sentences.len();
        }
        lines.extend(corpus_lines(&sentences, args.format, args.paragraphs));
    }
    write(&args.corpus_file, &lines, args.format)?;
    eprintln!("Sentences: {num_sentences}");
    if mend.is_some() {
        eprintln!("Left out: {left_out}");
    }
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
                    lemma: String::new(),
                    xpos: String::new(),
                    features: String::new(),
                    relation: String::new(),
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
