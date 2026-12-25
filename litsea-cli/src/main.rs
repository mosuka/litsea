//! Command-line interface for litsea.
//!
//! Provides four subcommands: `extract` (turn a corpus into training
//! features, or, with `--pos`, into the three feature files consumed
//! by two-stage POS training), `train` (train an AdaBoost segmentation
//! model, or, with `--pos`, a two-stage boundary+lexicon POS model, or,
//! with `--perceptron`, a generic Averaged Perceptron over opaque labels —
//! the training step of the bundled segmentation models' collapse recipe),
//! `segment` (segment sentences from standard input with a trained model),
//! and `evaluate` (measure held-out quality against a gold corpus).

use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use clap::{Args, Parser, Subcommand};

use litsea::version;
use litsea::{
    AdaBoost, Extractor, Language, LitseaError, PerceptronTrainer, SegmentBuffer, Segmenter,
    Trainer, TwoStageFeatureSet, TwoStageLearner, TwoStageTrainer, Upos, UserDictionary,
    evaluation,
};

/// The help text of a `--language` option: what the language is of, and the
/// names of all languages.
///
/// # Arguments
/// * `of` - What the language is of, such as `"Language of the corpus"`.
///
/// # Returns
/// The text, such as `"Language of the corpus (japanese, chinese, or korean)"`.
fn language_help(of: &str) -> String {
    let names: Vec<String> = Language::ALL.iter().map(Language::to_string).collect();
    match names.split_last() {
        Some((last, rest)) => format!("{of} ({}, or {last})", rest.join(", ")),
        None => of.to_string(),
    }
}

/// Arguments for the extract command.
#[derive(Debug, Args)]
#[command(about = "Extract features from a corpus")]
struct ExtractArgs {
    /// Language of the corpus
    #[arg(
        short,
        long,
        default_value = "japanese",
        value_parser = Language::from_str,
        help = language_help("Language of the corpus")
    )]
    language: Language,

    /// Corpus format: "space" (space-separated words) or "tsv" (tab-separated
    /// tokens; a token may be a literal space, preserving original spacing)
    #[arg(long, default_value = "space", value_parser = ["space", "tsv"])]
    format: String,

    /// Extract two-stage POS training features (issue #147) from a
    /// POS-tagged corpus (format: "word/POS word/POS ...") instead: writes
    /// {features_file}.stage1 (boundary features), .stage2 (word-level
    /// features), and .lexicon. With --format tsv the corpus is instead a
    /// space-preserving TSV of "word/POS" tokens (issue #198), so the model
    /// trains on the spacing its input actually has -- use this for
    /// languages whose text has spaces, such as Korean, English, Thai and
    /// Vietnamese.
    #[arg(long)]
    pos: bool,

    /// Stage-2 word-feature set for --pos: "full" (best quality),
    /// "balanced", or "fast" (best throughput; default)
    #[arg(long, default_value = "fast", value_parser = TwoStageFeatureSet::from_str)]
    stage2_features: TwoStageFeatureSet,

    /// Exclude the 16 tag-dependent feature templates (UP*/BP*/UQ*/BQ*/TQ*,
    /// which read the previous boundary decisions) so the trained model is
    /// pointwise and segment() skips its sequential scoring pass entirely
    /// (issue #183). Cannot be combined with --pos
    #[arg(long)]
    tag_free: bool,

    /// Path to the input corpus file (one pre-segmented sentence per line)
    corpus_file: PathBuf,
    /// Path to the output features file (with --pos, the prefix for
    /// the three output files)
    features_file: PathBuf,
}

/// Arguments for the train command.
#[derive(Debug, Args)]
#[command(about = "Train a segmenter")]
struct TrainArgs {
    /// Early-stopping threshold for AdaBoost training. Ignored with
    /// `--perceptron` or `--pos`
    #[arg(short, long, default_value = "0.01")]
    threshold: f64,

    /// Maximum number of AdaBoost boosting iterations. Ignored with
    /// `--perceptron` or `--pos`
    #[arg(short = 'i', long, default_value = "100")]
    num_iterations: usize,

    /// URI of an existing model to load before training (incremental training)
    #[arg(short = 'm', long)]
    load_model_uri: Option<String>,

    /// Train a generic Averaged Perceptron model (labels are opaque
    /// strings). This is the training step of the bundled segmentation
    /// models' collapse recipe (see scripts/collapse_binary_perceptron.py)
    #[arg(long)]
    perceptron: bool,

    /// Number of training epochs (applies to both `--perceptron` and
    /// `--pos` training; for `--pos`, both stage 1 and stage 2
    /// train for this many epochs)
    #[arg(long, default_value = "10")]
    num_epochs: usize,

    /// Train a two-stage POS model (issue #147) instead: reads
    /// {features_file}.stage1/.stage2/.lexicon (from extract --pos)
    /// and writes a litsea-two-stage model. Cannot be combined with
    /// --perceptron or -m/--load-model-uri (incremental training is not
    /// supported)
    #[arg(long)]
    pos: bool,

    /// Classifier-skip dominance threshold for --pos: a known word
    /// whose most frequent tag covers at least this fraction of its
    /// training occurrences is tagged without invoking the classifier.
    /// Must be in (0.5, 1.0]
    #[arg(long, default_value = "0.99")]
    dominance: f64,

    /// Path to the features file produced by the extract command (with
    /// --pos, the prefix passed to extract --pos)
    features_file: PathBuf,
    /// Path to write the trained model to
    model_file: PathBuf,
}

/// Arguments for the segment command.
#[derive(Debug, Args)]
#[command(about = "Segment a sentence")]
struct SegmentArgs {
    /// Language of the input text
    #[arg(
        short,
        long,
        default_value = "japanese",
        value_parser = Language::from_str,
        help = language_help("Language of the input text")
    )]
    language: Language,

    /// Segment with POS tagging (requires a two-stage model, from
    /// `train --pos`)
    #[arg(long)]
    pos: bool,

    /// Output format (issue #358): "space" (tokens separated by single
    /// spaces) or "tsv" (tokens separated by tabs, the format that
    /// `evaluate --format tsv` and `extract --format tsv` read; a token may
    /// be a literal space). With --pos, every token is "word/POS" in both
    /// formats. With "tsv", an input line that still contains a tab once
    /// trimmed is an error, since no token can hold a tab
    #[arg(long, default_value = "space", value_parser = ["space", "tsv"])]
    format: String,

    /// Number of worker threads for batch segmentation (issue #185). The
    /// default (1) keeps the current single-threaded behavior; with N > 1,
    /// lines are processed in parallel and written in input order, so the
    /// output is byte-identical either way
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..))]
    threads: u16,

    /// User dictionary (issues #263, #264, #276): a UTF-8 file with one
    /// word per line, optionally followed by a TAB and a UPOS tag. Every
    /// occurrence of a registered word is emitted as one token (a boundary
    /// at each edge, none inside; overlapping occurrences are resolved
    /// leftmost-longest). With --pos, a token that is a tagged word gets
    /// the registered tag; a tagged word of one character changes no
    /// boundary and retags only the tokens that are exactly that
    /// character. Untagged words of one character and empty lines are
    /// ignored
    #[arg(long, value_name = "FILE")]
    user_words: Option<PathBuf>,

    /// Flip-ratio gate for --user-words, in 0.0..=1.0: an occurrence is
    /// applied only if the share of the model's margin it overturns is at
    /// most this value (0.0: only where the model already agrees; 1.0:
    /// always). Without it every occurrence is applied
    #[arg(long, value_name = "RATIO", requires = "user_words")]
    user_words_gate: Option<f64>,

    /// Model URI: a plain path, file:// path, or http(s):// URL
    model_uri: String,
}

/// Arguments for the evaluate command.
#[derive(Debug, Args)]
#[command(about = "Evaluate a model against a held-out gold corpus")]
struct EvaluateArgs {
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
    /// (from `train --pos`). Gold format is "word/POS word/POS ..." (or,
    /// with --format tsv, tab-separated "word/POS" tokens where a token
    /// may also be a literal space -- for measuring real-world quality on
    /// languages whose text has spaces (Korean, English, Thai, Vietnamese),
    /// whose two-stage training corpus otherwise has no space-preserving
    /// variant)
    #[arg(long)]
    pos: bool,

    /// Gold corpus format: "space" (space-separated tokens) or "tsv"
    /// (tab-separated tokens; a token may be a literal space). With --pos,
    /// selects between the "word/POS word/POS ..." and tab-separated
    /// "word/POS" gold formats (see --pos)
    #[arg(long, default_value = "space", value_parser = ["space", "tsv"])]
    format: String,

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

/// Subcommands for litsea CLI.
#[derive(Debug, Subcommand)]
enum Commands {
    /// Extract features from a corpus
    Extract(ExtractArgs),
    /// Train a segmenter
    Train(TrainArgs),
    /// Segment a sentence
    Segment(SegmentArgs),
    /// Evaluate a model against a held-out gold corpus
    Evaluate(EvaluateArgs),
}

/// Arguments for the litsea command.
#[derive(Debug, Parser)]
#[command(
    name = "litsea",
    author,
    about = "A morphological analysis command line interface",
    version = version(),
    propagate_version = true,
)]
struct CommandArgs {
    #[command(subcommand)]
    command: Commands,
}

/// Extract features from a corpus file and write them to a specified output file.
/// This function reads pre-segmented sentences from the corpus file (the
/// word boundaries come from the corpus itself) and writes the extracted
/// features to the output file. With `--pos` the corpus is
/// POS-tagged and three files (boundary, word-level, and lexicon) are
/// written via `extract_two_stage` (issue #147), or via
/// `extract_two_stage_tsv` when combined with `--format tsv` (issue #198);
/// otherwise each line is space-separated words, or tab-separated tokens
/// with `--format tsv` (a token may be a literal space, preserving the
/// original spacing). `--tag-free` (boundary pipeline only, composable with
/// `--format tsv`) drops the 16 tag-dependent templates so the trained model
/// is pointwise (issue #183).
///
/// # Arguments
/// * `args` - The arguments for the extract command [`ExtractArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
fn extract(args: ExtractArgs) -> Result<(), Box<dyn Error>> {
    let extractor = Extractor::new(args.language);

    if args.tag_free && args.pos {
        // Tag-free extraction is a boundary-pipeline concept (#183); the
        // two-stage POS pipeline uses its own label/feature scheme.
        return Err("--tag-free cannot be combined with --pos".into());
    }
    if args.pos && args.format == "tsv" {
        // Space-preserving two-stage POS corpus (issue #198).
        extractor.extract_two_stage_tsv(
            args.corpus_file.as_path(),
            args.features_file.as_path(),
            args.stage2_features,
        )?;
    } else if args.pos {
        extractor.extract_two_stage(
            args.corpus_file.as_path(),
            args.features_file.as_path(),
            args.stage2_features,
        )?;
    } else if args.format == "tsv" && args.tag_free {
        extractor.extract_tsv_tag_free(args.corpus_file.as_path(), args.features_file.as_path())?;
    } else if args.format == "tsv" {
        extractor.extract_tsv(args.corpus_file.as_path(), args.features_file.as_path())?;
    } else if args.tag_free {
        extractor.extract_tag_free(args.corpus_file.as_path(), args.features_file.as_path())?;
    } else {
        extractor.extract(args.corpus_file.as_path(), args.features_file.as_path())?;
    }

    eprintln!("Feature extraction completed successfully.");
    Ok(())
}

/// Train a segmenter using the provided arguments.
/// This function initializes a Trainer with the specified parameters,
/// loads a model if specified, and trains the model using the features file.
///
/// # Arguments
/// * `args` - The arguments for the train command [`TrainArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
async fn train(args: TrainArgs) -> Result<(), Box<dyn Error>> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        if r.load(Ordering::SeqCst) {
            r.store(false, Ordering::SeqCst);
        } else {
            std::process::exit(0);
        }
    })?;

    if args.pos {
        if args.perceptron {
            return Err("--pos cannot be combined with --perceptron".into());
        }
        if args.load_model_uri.is_some() {
            return Err("--pos does not support -m/--load-model-uri (incremental training)".into());
        }
        // Train the two-stage model (issue #147): a binary boundary
        // classifier plus a word-level tagger, assembled with the lexicon.
        let trainer =
            TwoStageTrainer::new(args.num_epochs, args.dominance, args.features_file.as_path())?;
        let metrics = trainer.train(&running, args.model_file.as_path())?;

        eprintln!("Result Metrics (Two-Stage):");
        eprintln!(
            "  Stage 1 (boundary) Accuracy: {:.2}% ( {} )",
            metrics.stage1.accuracy, metrics.stage1.num_instances
        );
        eprintln!("  Stage 1 Macro Precision: {:.2}%", metrics.stage1.macro_precision);
        eprintln!("  Stage 1 Macro Recall: {:.2}%", metrics.stage1.macro_recall);
        eprintln!(
            "  Stage 2 (tagging) Accuracy: {:.2}% ( {} )",
            metrics.stage2.accuracy, metrics.stage2.num_instances
        );
        eprintln!("  Stage 2 Macro Precision: {:.2}%", metrics.stage2.macro_precision);
        eprintln!("  Stage 2 Macro Recall: {:.2}%", metrics.stage2.macro_recall);
    } else if args.perceptron {
        // Train a generic Averaged Perceptron model (opaque string labels)
        let mut trainer = PerceptronTrainer::new(args.num_epochs, args.features_file.as_path())?;

        if let Some(model_uri) = &args.load_model_uri {
            trainer.load_model(model_uri).await?;
        }

        let metrics = trainer.train(&running, args.model_file.as_path())?;

        eprintln!("Result Metrics (Perceptron):");
        eprintln!("  Accuracy: {:.2}% ( {} )", metrics.accuracy, metrics.num_instances);
        eprintln!("  Macro Precision: {:.2}%", metrics.macro_precision);
        eprintln!("  Macro Recall: {:.2}%", metrics.macro_recall);
    } else {
        // Train the word segmentation model with AdaBoost
        let mut trainer =
            Trainer::new(args.threshold, args.num_iterations, args.features_file.as_path())?;

        if let Some(model_uri) = &args.load_model_uri {
            trainer.load_model(model_uri).await?;
        }

        let metrics = trainer.train(&running, args.model_file.as_path())?;

        eprintln!("Result Metrics:");
        eprintln!(
            "  Accuracy: {:.2}% ( {} / {} )",
            metrics.accuracy,
            metrics.true_positives + metrics.true_negatives,
            metrics.num_instances
        );
        eprintln!(
            "  Precision: {:.2}% ( {} / {} )",
            metrics.precision,
            metrics.true_positives,
            metrics.true_positives + metrics.false_positives
        );
        eprintln!(
            "  Recall: {:.2}% ( {} / {} )",
            metrics.recall,
            metrics.true_positives,
            metrics.true_positives + metrics.false_negatives
        );
        eprintln!(
            "  Confusion Matrix:\n    True Positives: {}\n    False Positives: {}\n    False Negatives: {}\n    True Negatives: {}",
            metrics.true_positives,
            metrics.false_positives,
            metrics.false_negatives,
            metrics.true_negatives
        );
    }

    Ok(())
}

/// Appends the tokens of one segmented line to `out`, separated by `SEP`
/// (the `segment` output: a space with `--format space`, a tab with
/// `--format tsv`).
///
/// The separator is a const parameter so that each token pushes a constant
/// byte, as the output loop did before `--format`; a separator passed at
/// run time goes through UTF-8 encoding on every token, which cost the
/// default output up to 1.5% more instructions on the bench corpora of the
/// bundled models (issue #358).
///
/// # Arguments
/// * `out` - The output line being built.
/// * `line` - The segmented line the ranges index into.
/// * `ranges` - The token byte ranges, in order.
fn push_tokens<const SEP: char>(out: &mut String, line: &str, ranges: &[(usize, usize)]) {
    for (k, &(start, end)) in ranges.iter().enumerate() {
        if k > 0 {
            out.push(SEP);
        }
        out.push_str(&line[start..end]);
    }
}

/// [`push_tokens`] with its separator chosen: `(out, line, ranges)`.
type PushTokens = fn(&mut String, &str, &[(usize, usize)]);

/// [`push_tagged_tokens`] with its separator chosen:
/// `(out, line, ranges, tags)`.
type PushTaggedTokens = fn(&mut String, &str, &[(usize, usize)], &[Upos]);

/// Appends the `word/TAG` rendering of one tagged line to `out`, tokens
/// separated by `SEP` (the `segment --pos` output: a space with
/// `--format space`, a tab with `--format tsv`). The separator is a const
/// parameter for the reason given on [`push_tokens`].
///
/// # Arguments
/// * `out` - The output line being built.
/// * `line` - The segmented line the ranges index into.
/// * `ranges` - The token byte ranges, in order.
/// * `tags` - One tag per range.
fn push_tagged_tokens<const SEP: char>(
    out: &mut String,
    line: &str,
    ranges: &[(usize, usize)],
    tags: &[Upos],
) {
    use std::fmt::Write as _;
    for (k, (&(start, end), tag)) in ranges.iter().zip(tags).enumerate() {
        if k > 0 {
            out.push(SEP);
        }
        // Writing into a String cannot fail.
        let _ = write!(out, "{}/{}", &line[start..end], tag);
    }
}

/// Writes one output line, treating a closed downstream pipe as normal
/// termination.
///
/// # Arguments
/// * `writer` - The output writer.
/// * `line` - The line to write (a newline is appended).
///
/// # Returns
/// `Ok(true)` to continue writing, `Ok(false)` when the downstream consumer
/// closed the pipe (e.g. `litsea segment model | head -1`), or the original
/// error for any other I/O failure.
fn write_output_line<W: Write>(writer: &mut W, line: &str) -> io::Result<bool> {
    match writeln!(writer, "{}", line) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(false),
        Err(e) => Err(e),
    }
}

/// Flushes the output writer, treating a closed downstream pipe as normal
/// termination.
///
/// # Arguments
/// * `writer` - The output writer to flush.
///
/// # Returns
/// `Ok(())` on success or broken pipe; any other I/O error is returned so it
/// is surfaced instead of being lost in the writer's drop.
fn flush_output<W: Write>(writer: &mut W) -> io::Result<()> {
    match writer.flush() {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e),
    }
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
/// * `reader` - The input: stdin, the gold corpus or the user dictionary.
///
/// # Returns
/// The lines without their terminators, or the read error of a line.
fn lines_without_bom<R: BufRead>(reader: R) -> impl Iterator<Item = io::Result<String>> {
    reader.lines().enumerate().map(|(index, line)| {
        let mut line = line?;
        if index == 0 && line.starts_with('\u{FEFF}') {
            line.drain(..'\u{FEFF}'.len_utf8());
        }
        Ok(line)
    })
}

/// Reads the input lines of `segment`, as [`lines_without_bom`] does, and
/// with `--format tsv` (`reject_tabs`) fails at the first line that still
/// contains a tab once trimmed (issue #358).
///
/// A tab cannot be written inside a token of the tab-separated output, and
/// no litsea corpus format can hold one. Both the sequential and the
/// parallel paths read through this iterator, so both segment and write
/// every line before the failing one, then stop.
///
/// # Arguments
/// * `reader` - The input (stdin).
/// * `reject_tabs` - Whether a line with a tab is an error.
///
/// # Returns
/// The lines without their terminators; an `InvalidData` error naming the
/// line (counted from 1, empty lines included) for a line with a tab; or
/// the read error of a line.
fn segment_input_lines<R: BufRead>(
    reader: R,
    reject_tabs: bool,
) -> impl Iterator<Item = io::Result<String>> {
    lines_without_bom(reader).enumerate().map(move |(index, line)| {
        let line = line?;
        if reject_tabs && line.trim().contains('\t') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "input line {} contains a tab, which --format tsv cannot write inside a \
                     token; replace the tabs first (for example with tr '\\t' ' ')",
                    index + 1
                ),
            ));
        }
        Ok(line)
    })
}

/// Lines read per parallel chunk (issue #185): large enough to amortize the
/// per-chunk thread spawns and per-worker state reuse, small enough to
/// bound memory on unbounded streams.
const PARALLEL_CHUNK_LINES: usize = 4096;

/// Processes input lines through `process` across `threads` worker threads,
/// writing outputs to `writer` in input order (issue #185).
///
/// Lines are read in chunks of [`PARALLEL_CHUNK_LINES`]; each chunk is
/// split into `threads` contiguous slices, and each worker appends one
/// newline-terminated output line per non-empty trimmed input line to a
/// per-worker output buffer, using its own entry of `states` (worker-local
/// scratch, reused across chunks). The main thread then writes the worker
/// buffers in slice order, so the overall output is byte-identical to the
/// sequential loop: same byte order mark, trim and empty-line-skip
/// behavior (lines come from [`segment_input_lines`], as on the sequential
/// path), same order. A downstream broken pipe terminates successfully,
/// matching [`write_output_line`].
///
/// An error from `lines` ends the input: the lines of the chunk read before
/// it are processed and written first, so the output stops at the same line
/// as on the sequential path (issue #358), and then the error is returned.
///
/// # Arguments
/// * `threads` - Number of worker threads (`states.len()` must match).
/// * `states` - One reusable worker-local state per thread.
/// * `process` - Renders one trimmed, non-empty input line into the output
///   buffer (no trailing newline; the driver adds it).
/// * `lines` - The input lines ([`segment_input_lines`] over stdin).
/// * `writer` - The output sink (stdout).
///
/// # Returns
/// `Ok(())` when the input is exhausted or the downstream pipe closes.
///
/// # Errors
/// Propagates the first error from `lines` (after writing the lines before
/// it), write I/O errors, and any error returned by `process`.
fn process_lines_parallel<S, F, I, W>(
    threads: usize,
    states: &mut [S],
    process: F,
    mut lines: I,
    writer: &mut W,
) -> Result<(), Box<dyn Error>>
where
    S: Send,
    F: Fn(&str, &mut S, &mut String) -> Result<(), LitseaError> + Sync,
    I: Iterator<Item = io::Result<String>>,
    W: Write,
{
    debug_assert_eq!(states.len(), threads);
    let mut chunk: Vec<String> = Vec::with_capacity(PARALLEL_CHUNK_LINES);
    loop {
        chunk.clear();
        let mut read_error = None;
        for line in lines.by_ref().take(PARALLEL_CHUNK_LINES) {
            match line {
                Ok(line) => chunk.push(line),
                Err(e) => {
                    read_error = Some(e);
                    break;
                }
            }
        }
        if chunk.is_empty() {
            return match read_error {
                Some(e) => Err(e.into()),
                None => Ok(()),
            };
        }
        let slice_len = chunk.len().div_ceil(threads);
        let outputs: Result<Vec<String>, LitseaError> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .chunks(slice_len)
                .zip(states.iter_mut())
                .map(|(slice, state)| {
                    let process = &process;
                    scope.spawn(move || {
                        let mut out = String::new();
                        for raw in slice {
                            let line = raw.trim();
                            if line.is_empty() {
                                continue;
                            }
                            process(line, state, &mut out)?;
                            out.push('\n');
                        }
                        Ok(out)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("segmentation worker panicked"))
                .collect()
        });
        for out in outputs? {
            match writer.write_all(out.as_bytes()) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
                Err(e) => return Err(e.into()),
            }
        }
        if let Some(e) = read_error {
            return Err(e.into());
        }
    }
}

/// Segment sentences read from standard input using a trained model.
/// This function loads the model from the given model URI (a plain path, a
/// `file://` path, or an `http(s)://` URL with the `remote_model` feature):
/// with `--pos`, a two-stage POS model (issue #147); otherwise an AdaBoost
/// model (word segmentation only). The segmented sentences are written to
/// standard output, their tokens separated by a space, or with
/// `--format tsv` by a tab (issue #358). A byte order mark at the start of
/// the input is ignored (issue #281).
///
/// A downstream consumer closing stdout early (broken pipe) terminates the
/// command successfully instead of reporting an error. With `--format tsv`,
/// an input line that still contains a tab once trimmed ends the command
/// with an error after the lines before it are written (see
/// [`segment_input_lines`]).
///
/// # Arguments
/// * `args` - The arguments for the segment command [`SegmentArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
async fn segment(args: SegmentArgs) -> Result<(), Box<dyn Error>> {
    let language = args.language;

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = io::BufWriter::new(stdout.lock());

    let threads = usize::from(args.threads);
    let dictionary = load_user_dictionary(args.user_words.as_deref(), args.user_words_gate)?;
    let tsv = args.format == "tsv";
    // Pick the separator once: one call per line through these pointers,
    // and a constant separator per token (see `push_tokens`).
    let push_plain: PushTokens = if tsv { push_tokens::<'\t'> } else { push_tokens::<' '> };
    let push_tagged: PushTaggedTokens =
        if tsv { push_tagged_tokens::<'\t'> } else { push_tagged_tokens::<' '> };

    if args.pos {
        // Two-stage segmentation + POS tagging (issue #147). The loader
        // rejects non-two-stage files with a precise error message.
        let mut learner = TwoStageLearner::new();
        learner.load_model(args.model_uri.as_str()).await?;
        let mut segmenter = Segmenter::with_two_stage_learner(language, learner);
        segmenter.set_user_dictionary(dictionary);

        if threads > 1 {
            // Parallel path (#185): one reusable SegmentBuffer per worker
            // (issue #318), as on the segmentation-only path below.
            let mut states: Vec<SegmentBuffer> =
                (0..threads).map(|_| SegmentBuffer::new()).collect();
            process_lines_parallel(
                threads,
                &mut states,
                |line, buf, out| {
                    let (ranges, tags) = segmenter.segment_with_pos_into(line, buf)?;
                    push_tagged(out, line, ranges, tags);
                    Ok(())
                },
                segment_input_lines(stdin.lock(), tsv),
                &mut writer,
            )?;
            return flush_output(&mut writer).map_err(Into::into);
        }

        // Reuse one buffer and one output line across the whole stream
        // (issue #318): output is identical to the previous
        // `segment_with_pos(line)` rendering, since the ranges and tags
        // are the same tokens.
        let mut buf = SegmentBuffer::new();
        let mut out = String::new();
        for line in segment_input_lines(stdin.lock(), tsv) {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            out.clear();
            let (ranges, tags) = segmenter.segment_with_pos_into(line, &mut buf)?;
            push_tagged(&mut out, line, ranges, tags);
            if !write_output_line(&mut writer, &out)? {
                return Ok(());
            }
        }
    } else {
        // Word segmentation only, with an AdaBoost model
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model(args.model_uri.as_str()).await?;

        let mut segmenter = Segmenter::with_learner(language, learner);
        segmenter.set_user_dictionary(dictionary);

        if threads > 1 {
            // Parallel path (#185): one reusable SegmentBuffer per worker
            // (issue #184), so the steady state allocates nothing per line
            // in any worker.
            let mut states: Vec<SegmentBuffer> =
                (0..threads).map(|_| SegmentBuffer::new()).collect();
            process_lines_parallel(
                threads,
                &mut states,
                |line, buf, out| {
                    push_plain(out, line, segmenter.segment_into(line, buf));
                    Ok(())
                },
                segment_input_lines(stdin.lock(), tsv),
                &mut writer,
            )?;
            return flush_output(&mut writer).map_err(Into::into);
        }

        // Reuse one segmentation buffer and one output line across the
        // whole stream (issue #184): after the first few lines the loop
        // allocates nothing per line. Output is identical to the previous
        // `segment(line).join(" ")` (with a tab for " " under `--format tsv`) — the ranges are
        // the same tokens.
        let mut buf = SegmentBuffer::new();
        let mut out = String::new();
        for line in segment_input_lines(stdin.lock(), tsv) {
            let line = line?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            out.clear();
            push_plain(&mut out, line, segmenter.segment_into(line, &mut buf));
            if !write_output_line(&mut writer, &out)? {
                return Ok(());
            }
        }
    }

    flush_output(&mut writer)?;
    Ok(())
}

/// Evaluate a model against a held-out gold corpus and print quality
/// metrics.
///
/// Loads an AdaBoost model, or, with `--pos`, a two-stage model (#147),
/// from the model URI, parses the gold corpus in the selected format
/// (space-separated tokens, tab-separated `tsv` tokens, or `word/POS` with
/// `--pos`), and prints held-out precision/recall/F1 one metric per line.
/// A byte order mark at the start of the gold corpus is ignored (issue
/// #281).
///
/// # Arguments
/// * `args` - The arguments for the evaluate command [`EvaluateArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
async fn evaluate(args: EvaluateArgs) -> Result<(), Box<dyn Error>> {
    let gold_file = File::open(args.gold_file.as_path())?;
    let reader = io::BufReader::new(gold_file);
    let dictionary = load_user_dictionary(args.user_words.as_deref(), args.user_words_gate)?;

    if args.pos {
        // Two-stage model (#147). The loader rejects non-two-stage files
        // with a precise error message.
        let mut learner = TwoStageLearner::new();
        learner.load_model(args.model_uri.as_str()).await?;
        let mut segmenter = Segmenter::with_two_stage_learner(args.language, learner);
        segmenter.set_user_dictionary(dictionary);

        let tsv = args.format == "tsv";
        let gold = lines_without_bom(reader)
            .collect::<Result<Vec<String>, _>>()?
            .into_iter()
            .map(move |line| evaluation::parse_gold_pos_line(&line, tsv));
        let metrics = evaluation::evaluate_pos(&segmenter, gold)?;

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

        let tsv = args.format == "tsv";
        let gold = lines_without_bom(reader)
            .collect::<Result<Vec<String>, _>>()?
            .into_iter()
            .map(|line| evaluation::parse_gold_line(&line, tsv));
        let metrics = evaluation::evaluate_segmentation(&segmenter, gold);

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
fn load_user_dictionary(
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

/// Parses the command-line arguments and dispatches to the selected
/// subcommand.
///
/// # Returns
/// Returns a Result carrying the outcome of the executed subcommand.
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = CommandArgs::parse();

    match args.command {
        Commands::Extract(args) => extract(args),
        Commands::Train(args) => train(args).await,
        Commands::Segment(args) => segment(args).await,
        Commands::Evaluate(args) => evaluate(args).await,
    }
}

/// Entry point: runs the CLI and exits with status 1 after printing the
/// error message if a subcommand fails.
#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
