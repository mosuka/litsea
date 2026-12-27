//! The training functions.
//!
//! # No cancellation in PHP
//!
//! The Python binding releases the GIL and the Node.js binding moves training
//! onto libuv's threadpool, so in both a token can stop a training that is
//! already going. **PHP has neither.** A request is single-threaded, and
//! `pcntl` signal handlers cannot interrupt a blocking native call, so no PHP
//! code runs while a training does. A token could only be cancelled before the
//! call, where the training has learned nothing and has no model to write:
//! this binding has none. That is a property of the host, not a gap in this
//! binding.

use std::path::Path;

use ext_php_rs::prelude::*;
use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea_binding_core::{
    CancelToken, CoreError, CoreResult, TrainingFiles, parse_corpus_format, parse_feature_set,
    parse_language,
};

use crate::error::map_err;
use crate::metrics::{PhpBinaryMetrics, PhpMulticlassMetrics, PhpTwoStageMetrics};

/// Registers the training functions: `wrap_function!` takes a function of the
/// module it is in.
///
/// # Arguments
/// * `module` - The builder of the extension.
///
/// # Returns
/// The builder with the functions registered.
pub(crate) fn register(module: ModuleBuilder) -> ModuleBuilder {
    module
        .function(wrap_function!(train_segmentation))
        .function(wrap_function!(train_pos))
        .function(wrap_function!(train_adaboost))
}

/// The corpora of a training: one path, or an array of them.
///
/// ext-php-rs has no union types for the arguments of a function, so PHP sees
/// a `mixed`, and anything else is refused by the call.
#[derive(ZvalConvert)]
pub enum Corpora {
    /// One corpus.
    One(String),
    /// Several corpora, trained on in this order.
    Many(Vec<String>),
}

/// Checks a count PHP gave, whose integers have a sign.
///
/// # Arguments
/// * `name` - The name of the option.
/// * `value` - The integer.
///
/// # Returns
/// The count.
///
/// # Errors
/// Returns an invalid-argument error for a negative number.
fn count(name: &str, value: i64) -> CoreResult<usize> {
    usize::try_from(value)
        .map_err(|_| CoreError::invalid_argument(format!("{name} must be 0 or more, not {value}")))
}

/// Runs a training.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The corpora.
/// * `model` - Path of the model file to write.
/// * `format` - The name of the format of the corpora, if any was given.
/// * `train` - The training.
///
/// # Returns
/// What `train` returned.
///
/// # Errors
/// Returns an invalid-argument error for an unknown language or format, and
/// the error of `train`.
fn run<T>(
    language: &str,
    corpus: Corpora,
    model: &str,
    format: Option<&str>,
    train: impl FnOnce(&TrainingFiles<'_, String>, &CancelToken) -> CoreResult<T>,
) -> CoreResult<T> {
    let corpora = match corpus {
        Corpora::One(path) => vec![path],
        Corpora::Many(paths) => paths,
    };
    let files = TrainingFiles {
        language: parse_language(language)?,
        corpora: &corpora,
        format: format.map(parse_corpus_format).transpose()?,
        model: Path::new(model),
    };
    // Nothing cancels it: see the documentation of the module.
    train(&files, &CancelToken::new())
}

/// Trains a segmentation model from corpora.
///
/// Blocks the request until the training has finished.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Path of the model file to write.
/// * `epochs` - How many times to go through the corpora.
/// * `tag_free` - Leave out the features that read the boundaries decided
///   before: faster.
/// * `prune` - How many features to keep, for a second training with these
///   alone; `null` keeps all of them.
/// * `format` - `"space"` or `"tsv"`; `null` reads it from each corpus.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// Throws `Litsea\InvalidArgumentException` for an argument a training cannot
/// use, `Litsea\IoException` if a file cannot be read or written, and
/// `Litsea\ParseException` for a malformed corpus.
#[php_function]
#[php(name = "Litsea\\train_segmentation")]
#[php(defaults(epochs = 10, tag_free = false, prune = None, format = None))]
pub fn train_segmentation(
    language: String,
    corpus: Corpora,
    model: String,
    epochs: i64,
    tag_free: bool,
    prune: Option<i64>,
    format: Option<String>,
) -> PhpResult<PhpMulticlassMetrics> {
    let options = SegmentationOptions {
        epochs: map_err(count("epochs", epochs))?,
        tag_free,
        prune: map_err(prune.map(|prune| count("prune", prune)).transpose())?,
    };
    map_err(run(&language, corpus, &model, format.as_deref(), |files, cancel| {
        litsea_binding_core::train_segmentation(files, &options, cancel)
    }))
    .map(PhpMulticlassMetrics::from)
}

/// Trains a model that segments and tags from corpora whose words all have a
/// UPOS tag.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Path of the model file to write.
/// * `epochs` - How many times to go through the corpora.
/// * `feature_set` - The features of the tagger: `"fast"`, `"balanced"`, or
///   `"full"`; `null` selects `"fast"`.
/// * `dominance` - The share of its occurrences, in `(0.5, 1.0]`, that the
///   most frequent tag of a word needs for the word to be tagged without the
///   classifier.
/// * `format` - `"space"` or `"tsv"`; `null` reads it from each corpus.
///
/// # Returns
/// How well the boundaries and the tags of the model fit the corpora.
///
/// # Errors
/// As `train_segmentation`.
// `defaults` only accepts const-evaluable literals, and a `String` default is
// not one, so the feature set falls back in the body.
#[php_function]
#[php(name = "Litsea\\train_pos")]
#[php(defaults(epochs = 10, feature_set = None, dominance = 0.99, format = None))]
pub fn train_pos(
    language: String,
    corpus: Corpora,
    model: String,
    epochs: i64,
    feature_set: Option<String>,
    dominance: f64,
    format: Option<String>,
) -> PhpResult<PhpTwoStageMetrics> {
    let feature_set = map_err(feature_set.as_deref().map(parse_feature_set).transpose())?;
    let options = PosOptions {
        epochs: map_err(count("epochs", epochs))?,
        feature_set: feature_set.unwrap_or(PosOptions::default().feature_set),
        dominance,
    };
    map_err(run(&language, corpus, &model, format.as_deref(), |files, cancel| {
        litsea_binding_core::train_pos(files, &options, cancel)
    }))
    .map(PhpTwoStageMetrics::from)
}

/// Trains a segmentation model from corpora by boosting (AdaBoost).
///
/// Better than `train_segmentation` for a model of a few kilobytes.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Path of the model file to write.
/// * `iterations` - The largest number of rounds.
/// * `threshold` - Stop when no feature is better than chance by this much.
/// * `tag_free` - As for `train_segmentation`.
/// * `base_model` - Path, `file://` path, or `http(s)://` URL of a model of
///   this function to go on from, or `null`.
/// * `format` - `"space"` or `"tsv"`; `null` reads it from each corpus.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// As `train_segmentation`, and `Litsea\ModelException` if the base model
/// cannot be downloaded.
#[php_function]
#[php(name = "Litsea\\train_adaboost")]
#[php(defaults(iterations = 100, threshold = 0.01, tag_free = false, base_model = None, format = None))]
#[allow(clippy::too_many_arguments)]
pub fn train_adaboost(
    language: String,
    corpus: Corpora,
    model: String,
    iterations: i64,
    threshold: f64,
    tag_free: bool,
    base_model: Option<String>,
    format: Option<String>,
) -> PhpResult<PhpBinaryMetrics> {
    let options = AdaBoostOptions {
        iterations: map_err(count("iterations", iterations))?,
        threshold,
        tag_free,
    };
    map_err(run(&language, corpus, &model, format.as_deref(), |files, cancel| {
        litsea_binding_core::train_adaboost(files, &options, base_model.as_deref(), cancel)
    }))
    .map(PhpBinaryMetrics::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count() {
        assert_eq!(count("epochs", 0).unwrap(), 0);
        assert_eq!(count("epochs", 7).unwrap(), 7);
        let error = count("epochs", -1).unwrap_err();
        assert_eq!(error.kind(), litsea_binding_core::ErrorKind::InvalidArgument);
        assert!(error.message().contains("epochs"), "{}", error.message());
    }
}
