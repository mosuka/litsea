//! The `evaluate` command.

use std::error::Error;
use std::path::PathBuf;
use std::str::FromStr;

use clap::Args;

use litsea::{Corpus, CorpusFormat, Model, ModelKind, Segmenter, evaluation};

use crate::input::load_user_dictionary;

/// Arguments for the evaluate command.
#[derive(Debug, Args)]
#[command(
    about = "Evaluate a model against a held-out gold corpus",
    long_about = "Evaluate a model against a held-out gold corpus.\n\n\
        The gold corpus is read as `train` reads a corpus. A POS model is scored on its tags too \
        if every word of the gold corpus has one (word/NOUN)."
)]
pub(crate) struct EvaluateArgs {
    /// What separates the words of the gold corpus, "space" or "tsv" (tabs;
    /// a word may then be a literal space), instead of reading it from the
    /// file
    #[arg(long, value_parser = CorpusFormat::from_str)]
    format: Option<CorpusFormat>,

    /// User dictionary applied during evaluation (issues #263, #264); same
    /// file format and semantics as `segment --user-words`
    #[arg(long, value_name = "FILE")]
    user_words: Option<PathBuf>,

    /// Flip-ratio gate for --user-words, in 0.0..=1.0 (see `segment
    /// --user-words-gate`)
    #[arg(long, value_name = "RATIO", requires = "user_words")]
    user_words_gate: Option<f64>,

    /// URI of the model to evaluate (path, file://, or http(s):// with remote_model)
    model_uri: String,
    /// Path to the gold corpus file (one sentence per line)
    gold_file: PathBuf,
}

/// Evaluate a model against a held-out gold corpus and print quality
/// metrics.
///
/// Prints held-out precision/recall/F1 one metric per line: of the words and
/// their tags if both the model and the gold corpus have tags, and otherwise
/// of the words and their boundaries.
///
/// # Arguments
/// * `args` - The arguments for the evaluate command [`EvaluateArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) async fn evaluate(args: EvaluateArgs) -> Result<(), Box<dyn Error>> {
    let gold = Corpus::read(&[&args.gold_file], args.format)?;
    let dictionary = load_user_dictionary(args.user_words.as_deref(), args.user_words_gate)?;

    let mut segmenter = Segmenter::new(Model::load(&args.model_uri).await?);
    segmenter.set_user_dictionary(dictionary);

    if segmenter.kind() == ModelKind::Pos && gold.is_tagged() {
        let metrics = evaluation::evaluate_pos(&segmenter, &gold)?;
        let seg = &metrics.segmentation;
        eprintln!("Evaluation Metrics (POS):");
        eprintln!("  Sentences: {}", seg.sentences);
        eprintln!("  Word Precision: {:.2}%", seg.word_precision);
        eprintln!("  Word Recall: {:.2}%", seg.word_recall);
        eprintln!("  Word F1: {:.2}%", seg.word_f1);
        eprintln!("  Tagged Word Precision: {:.2}%", metrics.tagged_precision);
        eprintln!("  Tagged Word Recall: {:.2}%", metrics.tagged_recall);
        eprintln!("  Tagged Word F1: {:.2}%", metrics.tagged_f1);
    } else {
        let metrics = evaluation::evaluate_segmentation(&segmenter, &gold);
        eprintln!("Evaluation Metrics:");
        eprintln!("  Sentences: {}", metrics.sentences);
        eprintln!("  Word Precision: {:.2}%", metrics.word_precision);
        eprintln!("  Word Recall: {:.2}%", metrics.word_recall);
        eprintln!("  Word F1: {:.2}%", metrics.word_f1);
        eprintln!("  Boundary Precision: {:.2}%", metrics.boundary_precision);
        eprintln!("  Boundary Recall: {:.2}%", metrics.boundary_recall);
        eprintln!("  Boundary F1: {:.2}%", metrics.boundary_f1);
    }

    Ok(())
}
