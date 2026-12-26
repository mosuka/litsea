//! The `train` command.

use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use clap::Args;

use litsea::train::{self, AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea::{
    AdaBoost, Corpus, CorpusFormat, Language, Segmenter, TwoStageFeatureSet, TwoStageLearner,
    evaluation,
};

use crate::input::{gold_tagged_words, gold_words, language_help, read_corpus};
use crate::output::{check_model_file, write_model_file};

/// Arguments for the train command.
#[derive(Debug, Args)]
#[command(
    about = "Train a model from a corpus",
    long_about = "Train a model from a corpus.\n\n\
        A corpus has one sentence per line, its words separated by spaces, or by tabs for a \
        language written with spaces, where a word may be a literal space. In a tagged corpus \
        every word ends with its UPOS tag (word/NOUN). Which of these a corpus is, is read from \
        the file. A tagged corpus trains both kinds of model.\n\n\
        Ctrl-C ends the training early and writes the model as it is by then; a second Ctrl-C \
        ends the command without a model."
)]
pub(crate) struct TrainArgs {
    /// Language of the corpus
    #[arg(
        short,
        long,
        value_parser = Language::from_str,
        help = language_help("Language of the corpus")
    )]
    language: Language,

    /// Train a model that also gives the UPOS tags of the words; needs a
    /// tagged corpus
    #[arg(long)]
    pos: bool,

    /// How many times to go through the corpus
    #[arg(long, value_name = "N", default_value_t = 10,
        value_parser = clap::value_parser!(u32).range(1..))]
    epochs: u32,

    /// Leave out the features that read the boundaries decided before. The
    /// model is then faster, and for a language written with spaces about as
    /// good
    #[arg(long, conflicts_with = "pos")]
    tag_free: bool,

    /// Keep only the N features with the largest weights
    #[arg(long, value_name = "N", conflicts_with_all = ["pos", "adaboost"],
        value_parser = clap::value_parser!(u32).range(1..))]
    prune: Option<u32>,

    /// Features of the tagger: "full" (best quality), "balanced", or "fast"
    /// (best throughput)
    #[arg(long, requires = "pos", default_value = "fast",
        value_parser = TwoStageFeatureSet::from_str)]
    stage2_features: TwoStageFeatureSet,

    /// Tag a word without the classifier if its most frequent tag has at
    /// least this share of its occurrences in the corpus, in (0.5, 1.0]
    #[arg(long, value_name = "SHARE", requires = "pos",
        default_value_t = PosOptions::default().dominance)]
    dominance: f64,

    /// Score the model on this corpus after every epoch, to choose the
    /// number of epochs. The model does not depend on it
    #[arg(long, value_name = "GOLD", conflicts_with = "adaboost")]
    dev: Option<PathBuf>,

    /// Train by boosting, one feature per round, instead of with an averaged
    /// perceptron. Better for a model of a few kilobytes
    #[arg(long, conflicts_with_all = ["pos", "epochs"])]
    adaboost: bool,

    /// The largest number of boosting rounds
    #[arg(short, long, value_name = "N", requires = "adaboost",
        default_value_t = AdaBoostOptions::default().iterations)]
    iterations: usize,

    /// Stop boosting when no feature is better than chance by this much
    #[arg(short, long, requires = "adaboost",
        default_value_t = AdaBoostOptions::default().threshold)]
    threshold: f64,

    /// Go on boosting from this model (path or URL), itself trained with
    /// --adaboost: any other, such as the bundled ones, gets worse
    #[arg(short = 'm', long, value_name = "MODEL", requires = "adaboost")]
    load_model: Option<String>,

    /// What separates the words of the corpora, that of --dev included:
    /// "space" or "tsv" (tabs), instead of reading it from the files
    #[arg(long, value_parser = CorpusFormat::from_str)]
    format: Option<CorpusFormat>,

    /// The corpus files, trained on in this order
    #[arg(required = true, value_name = "CORPUS")]
    corpus_files: Vec<PathBuf>,

    /// Where to write the model
    #[arg(value_name = "MODEL")]
    model_file: PathBuf,
}

/// Trains a model from a corpus and writes it.
///
/// # Arguments
/// * `args` - The arguments for the train command [`TrainArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) async fn train(args: TrainArgs) -> Result<(), Box<dyn Error>> {
    check_model_file(&args.model_file)?;
    let (first, others) = args.corpus_files.split_first().ok_or("no corpus")?;
    let mut corpus = read_corpus(first, args.format, args.pos)?;
    for path in others {
        corpus.append(read_corpus(path, args.format, args.pos)?);
    }
    let dev = args
        .dev
        .as_deref()
        .map(|path| read_corpus(path, args.format, args.pos))
        .transpose()?;

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        if !r.swap(false, Ordering::SeqCst) {
            // The second Ctrl-C.
            std::process::exit(130);
        }
    })?;

    let mut model = Vec::new();
    if args.pos {
        train_pos(&args, &corpus, dev.as_ref(), &running, &mut model)?;
    } else if args.adaboost {
        train_adaboost(&args, &corpus, &running, &mut model).await?;
    } else {
        train_segmentation(&args, &corpus, dev.as_ref(), &running, &mut model)?;
    }
    write_model_file(&args.model_file, &model)
}

/// Trains a segmentation model and writes it to `out`.
fn train_segmentation(
    args: &TrainArgs,
    corpus: &Corpus,
    dev: Option<&Corpus>,
    running: &AtomicBool,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let options = SegmentationOptions {
        epochs: args.epochs as usize,
        tag_free: args.tag_free,
        prune: args.prune.map(|n| n as usize),
    };
    let mut score = |epoch: usize, model: AdaBoost| {
        if let Some(dev) = dev {
            let segmenter = Segmenter::with_learner(args.language, model);
            let metrics = evaluation::evaluate_segmentation(&segmenter, gold_words(dev));
            eprintln!("Epoch {}/{}: Word F1 {:.2}%", epoch, args.epochs, metrics.word_f1);
        }
        Ok(())
    };
    let (model, metrics) = train::segmentation(
        args.language,
        corpus,
        &options,
        running,
        dev.is_some().then_some(&mut score),
    )?;
    model.save_model_to_writer(out)?;

    eprintln!("Result Metrics (on the corpus):");
    eprintln!("  Accuracy: {:.2}% ( {} )", metrics.accuracy, metrics.num_instances);
    eprintln!("  Macro Precision: {:.2}%", metrics.macro_precision);
    eprintln!("  Macro Recall: {:.2}%", metrics.macro_recall);
    eprintln!("  Features: {}", model.num_features());
    Ok(())
}

/// Trains a POS model and writes it to `out`.
fn train_pos(
    args: &TrainArgs,
    corpus: &Corpus,
    dev: Option<&Corpus>,
    running: &AtomicBool,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let options = PosOptions {
        epochs: args.epochs as usize,
        feature_set: args.stage2_features,
        dominance: args.dominance,
    };
    let mut score = |epoch: usize, model: TwoStageLearner| {
        if let Some(dev) = dev {
            let segmenter = Segmenter::with_two_stage_learner(args.language, model);
            let metrics = evaluation::evaluate_pos(&segmenter, gold_tagged_words(dev))?;
            eprintln!(
                "Epoch {}/{}: Word F1 {:.2}%, Tagged Word F1 {:.2}%",
                epoch, args.epochs, metrics.segmentation.word_f1, metrics.tagged_f1
            );
        }
        Ok(())
    };
    let (model, metrics) =
        train::pos(args.language, corpus, &options, running, dev.is_some().then_some(&mut score))?;
    model.save_model_to_writer(out)?;

    eprintln!("Result Metrics (on the corpus):");
    for (stage, metrics) in
        [("Stage 1 (boundary)", &metrics.stage1), ("Stage 2 (tagging)", &metrics.stage2)]
    {
        eprintln!("  {} Accuracy: {:.2}% ( {} )", stage, metrics.accuracy, metrics.num_instances);
        eprintln!("  {} Macro Precision: {:.2}%", stage, metrics.macro_precision);
        eprintln!("  {} Macro Recall: {:.2}%", stage, metrics.macro_recall);
    }
    Ok(())
}

/// Trains a segmentation model by boosting and writes it to `out`.
async fn train_adaboost(
    args: &TrainArgs,
    corpus: &Corpus,
    running: &AtomicBool,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let options = AdaBoostOptions {
        iterations: args.iterations,
        threshold: args.threshold,
        tag_free: args.tag_free,
    };
    let base = match &args.load_model {
        Some(uri) => {
            let mut base = AdaBoost::default();
            base.load_model(uri).await?;
            Some(base)
        }
        None => None,
    };
    let (model, metrics) =
        train::adaboost(args.language, corpus, &options, base.as_ref(), running)?;
    model.save_model_to_writer(out)?;

    eprintln!("Result Metrics (on the corpus):");
    eprintln!("  Accuracy: {:.2}% ( {} )", metrics.accuracy, metrics.num_instances);
    eprintln!("  Precision: {:.2}%", metrics.precision);
    eprintln!("  Recall: {:.2}%", metrics.recall);
    eprintln!("  Features: {}", model.num_features());
    Ok(())
}
