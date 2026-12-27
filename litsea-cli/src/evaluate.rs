//! The `evaluate` command.

use std::error::Error;
use std::path::PathBuf;
use std::str::FromStr;

use clap::Args;

use litsea::{AdaBoost, Corpus, CorpusFormat, Language, Segmenter, TwoStageLearner, evaluation};

use crate::input::{gold_tagged_words, gold_words, language_help, load_user_dictionary};

/// Arguments for the evaluate command.
#[derive(Debug, Args)]
#[command(about = "Evaluate a model against a held-out gold corpus")]
pub(crate) struct EvaluateArgs {
    /// Language of the model and gold corpus
    #[arg(
        short,
        long,
        default_value = "japanese",
        value_parser = Language::from_str,
        help = language_help("Language of the model and gold corpus")
    )]
    language: Language,

    /// Evaluate segmentation + POS tagging; requires a two-stage model
    /// (from `train --pos`) and a gold corpus with a UPOS tag on every word
    /// (word/NOUN)
    #[arg(long)]
    pos: bool,

    /// What separates the words of the gold corpus, "space" or "tsv" (tabs;
    /// a word may then be a literal space), instead of reading it from the
    /// file
    #[arg(long, value_parser = CorpusFormat::from_str)]
    format: Option<CorpusFormat>,

    /// User dictionary applied during evaluation (issues #263, #264); same
    /// file format and semantics as `segment --user-words`, including the
    /// tags with --pos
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
/// Loads an AdaBoost model, or, with `--pos`, a two-stage model (#147),
/// from the model URI, reads the gold corpus as `train` reads a corpus, and
/// prints held-out precision/recall/F1 one metric per line. Without `--pos`,
/// the tags of a tagged gold corpus are not used.
///
/// # Arguments
/// * `args` - The arguments for the evaluate command [`EvaluateArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) async fn evaluate(args: EvaluateArgs) -> Result<(), Box<dyn Error>> {
    let gold = Corpus::read(&[&args.gold_file], args.format)?;
    if args.pos {
        gold.require_tags()?;
    }
    let dictionary = load_user_dictionary(args.user_words.as_deref(), args.user_words_gate)?;

    if args.pos {
        // Two-stage model (#147). The loader rejects non-two-stage files
        // with a precise error message.
        let mut learner = TwoStageLearner::new();
        learner.load_model(args.model_uri.as_str()).await?;
        let mut segmenter = Segmenter::with_two_stage_learner(args.language, learner);
        segmenter.set_user_dictionary(dictionary);

        let metrics = evaluation::evaluate_pos(&segmenter, gold_tagged_words(&gold))?;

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
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model(args.model_uri.as_str()).await?;
        let mut segmenter = Segmenter::with_learner(args.language, learner);
        segmenter.set_user_dictionary(dictionary);

        let metrics = evaluation::evaluate_segmentation(&segmenter, gold_words(&gold));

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
