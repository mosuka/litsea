//! The training functions, and the class that cancels a training.
//!
//! Training releases the GVL (see [`crate::gvl`]), so other Ruby threads keep
//! running while it works - which is what makes [`CancelToken`] usable while
//! a training is already going, as in the Python and Node.js bindings.

use std::path::PathBuf;

use litsea::Language;
use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea_binding_core::{
    CancelToken as CoreCancelToken, CoreResult, TrainingFiles, parse_corpus_format,
    parse_feature_set,
};
use magnus::scan_args::{get_kwargs, scan_args};
use magnus::{
    Module, Object, RArray, RHash, RModule, Ruby, TryConvert, Value, error::Error, function, method,
};

use crate::error::map_err;
use crate::gvl::without_gvl;
use crate::language::{language_from_value, name_from_value};
use crate::metrics::{RbBinaryMetrics, RbMulticlassMetrics, RbTwoStageMetrics};

/// A flag that asks a running training to stop.
///
/// Cancelling is cooperative and is **not** an error: training stops at its
/// next check point, still writes the partially trained model, and returns
/// its metrics. Only a training that has learned nothing yet has no model to
/// write, and raises. Because training releases the GVL, another Ruby thread
/// can cancel one that is already going.
#[magnus::wrap(class = "Litsea::CancelToken", free_immediately, size)]
pub struct CancelToken {
    /// The wrapped token; clones share one flag.
    inner: CoreCancelToken,
}

impl CancelToken {
    /// Creates a token in the "keep running" state.
    ///
    /// # Returns
    /// The new token.
    fn new() -> Self {
        Self {
            inner: CoreCancelToken::new(),
        }
    }

    /// Requests cancellation.
    fn cancel(&self) {
        self.inner.cancel();
    }

    /// Returns the token to the "keep running" state.
    fn reset(&self) {
        self.inner.reset();
    }

    /// Returns whether cancellation has been requested.
    ///
    /// # Returns
    /// `true` once `cancel` has been called.
    fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    /// Returns the flag a training run should observe.
    ///
    /// # Arguments
    /// * `token` - The caller-supplied token, if any.
    ///
    /// # Returns
    /// A clone of the supplied token, or a fresh one.
    fn resolve(token: Option<&CancelToken>) -> CoreCancelToken {
        token.map_or_else(CoreCancelToken::new, |token| token.inner.clone())
    }
}

/// The arguments every training takes, before its keywords.
struct Positional {
    /// The language of the corpora.
    language: Language,
    /// The corpora, trained on in this order.
    corpora: Vec<String>,
    /// The model file to write.
    model: PathBuf,
}

/// Splits the arguments of a training: the language, the corpora and the model
/// as required positionals, then the keywords.
///
/// magnus cannot express optional keyword arguments in a `function!` arity, so
/// the trainings take their arguments through `scan_args`.
///
/// # Arguments
/// * `args` - The raw Ruby arguments.
///
/// # Returns
/// The positional arguments, and the keywords, not read yet.
///
/// # Errors
/// Raises an `ArgumentError` for a wrong number of arguments, a `TypeError`
/// for one of the wrong type, and `Litsea::InvalidArgumentError` for an
/// unknown language.
fn scan_training_args(args: &[Value]) -> Result<(Positional, RHash), Error> {
    let args = scan_args::<(Value, Value, String), (), (), (), RHash, ()>(args)?;
    let (language, corpus, model) = args.required;
    let corpora = match RArray::from_value(corpus) {
        Some(paths) => paths.to_vec()?,
        None => vec![String::try_convert(corpus)?],
    };
    let positional = Positional {
        language: language_from_value(language)?,
        corpora,
        model: PathBuf::from(model),
    };
    Ok((positional, args.keywords))
}

/// Runs a training with the GVL released.
///
/// # Arguments
/// * `positional` - The corpora and the model.
/// * `format` - The name of the format of the corpora, if any was given.
/// * `cancel` - The token of the caller, if any.
/// * `train` - The training.
///
/// # Returns
/// What `train` returned.
///
/// # Errors
/// Raises `Litsea::InvalidArgumentError` for an unknown format, and the error
/// of `train`.
fn run<T>(
    positional: &Positional,
    format: Option<Value>,
    cancel: Option<&CancelToken>,
    train: impl FnOnce(&TrainingFiles<'_, String>, &CoreCancelToken) -> CoreResult<T>,
) -> Result<T, Error> {
    let format = match format {
        Some(name) => Some(map_err(parse_corpus_format(&name_from_value(name)?))?),
        None => None,
    };
    let files = TrainingFiles {
        language: positional.language,
        corpora: &positional.corpora,
        format,
        model: &positional.model,
    };
    let cancel = CancelToken::resolve(cancel);
    map_err(without_gvl(|| train(&files, &cancel)))
}

/// Trains a segmentation model from corpora.
///
/// The GVL is released while it runs, so another Ruby thread can cancel it
/// through the `cancel:` token.
///
/// # Arguments
/// * `args` - `language`, `corpus` (a path, or an Array of them), `model` (the
///   file to write), and the optional `epochs:`, `tag_free:`, `prune:`,
///   `format:` and `cancel:` keywords.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// Raises `Litsea::InvalidArgumentError` for an argument a training cannot
/// use, `Litsea::IoError` if a file cannot be read or written,
/// `Litsea::ParseError` for a malformed corpus, and `Litsea::Error` if the
/// training learned nothing.
fn train_segmentation(args: &[Value]) -> Result<RbMulticlassMetrics, Error> {
    let (positional, keywords) = scan_training_args(args)?;
    type Keywords<'a> = (
        Option<Option<usize>>,
        Option<Option<bool>>,
        Option<Option<usize>>,
        Option<Option<Value>>,
        Option<Option<&'a CancelToken>>,
    );
    let keywords = get_kwargs::<_, (), Keywords<'_>, ()>(
        keywords,
        &[],
        &["epochs", "tag_free", "prune", "format", "cancel"],
    )?;
    let (epochs, tag_free, prune, format, cancel) = keywords.optional;
    let default = SegmentationOptions::default();
    let options = SegmentationOptions {
        epochs: epochs.flatten().unwrap_or(default.epochs),
        tag_free: tag_free.flatten().unwrap_or(default.tag_free),
        prune: prune.flatten().or(default.prune),
    };
    run(&positional, format.flatten(), cancel.flatten(), |files, cancel| {
        litsea_binding_core::train_segmentation(files, &options, cancel)
    })
    .map(RbMulticlassMetrics::from)
}

/// Trains a model that segments and tags from corpora whose words all have a
/// UPOS tag.
///
/// # Arguments
/// * `args` - As for `train_segmentation`, with the optional `epochs:`,
///   `feature_set:`, `dominance:`, `format:` and `cancel:` keywords.
///
/// # Returns
/// How well the boundaries and the tags of the model fit the corpora.
///
/// # Errors
/// As `train_segmentation`.
fn train_pos(args: &[Value]) -> Result<RbTwoStageMetrics, Error> {
    let (positional, keywords) = scan_training_args(args)?;
    type Keywords<'a> = (
        Option<Option<usize>>,
        Option<Option<Value>>,
        Option<Option<f64>>,
        Option<Option<Value>>,
        Option<Option<&'a CancelToken>>,
    );
    let keywords = get_kwargs::<_, (), Keywords<'_>, ()>(
        keywords,
        &[],
        &["epochs", "feature_set", "dominance", "format", "cancel"],
    )?;
    let (epochs, feature_set, dominance, format, cancel) = keywords.optional;
    let default = PosOptions::default();
    let options = PosOptions {
        epochs: epochs.flatten().unwrap_or(default.epochs),
        feature_set: match feature_set.flatten() {
            Some(name) => map_err(parse_feature_set(&name_from_value(name)?))?,
            None => default.feature_set,
        },
        dominance: dominance.flatten().unwrap_or(default.dominance),
    };
    run(&positional, format.flatten(), cancel.flatten(), |files, cancel| {
        litsea_binding_core::train_pos(files, &options, cancel)
    })
    .map(RbTwoStageMetrics::from)
}

/// Trains a segmentation model from corpora by boosting (AdaBoost).
///
/// Better than `train_segmentation` for a model of a few kilobytes.
///
/// # Arguments
/// * `args` - As for `train_segmentation`, with the optional `iterations:`,
///   `threshold:`, `tag_free:`, `base_model:`, `format:` and `cancel:`
///   keywords.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// As `train_segmentation`, and `Litsea::ModelError` if the base model cannot
/// be downloaded.
fn train_adaboost(args: &[Value]) -> Result<RbBinaryMetrics, Error> {
    let (positional, keywords) = scan_training_args(args)?;
    type Keywords<'a> = (
        Option<Option<usize>>,
        Option<Option<f64>>,
        Option<Option<bool>>,
        Option<Option<String>>,
        Option<Option<Value>>,
        Option<Option<&'a CancelToken>>,
    );
    let keywords = get_kwargs::<_, (), Keywords<'_>, ()>(
        keywords,
        &[],
        &["iterations", "threshold", "tag_free", "base_model", "format", "cancel"],
    )?;
    let (iterations, threshold, tag_free, base_model, format, cancel) = keywords.optional;
    let default = AdaBoostOptions::default();
    let options = AdaBoostOptions {
        iterations: iterations.flatten().unwrap_or(default.iterations),
        threshold: threshold.flatten().unwrap_or(default.threshold),
        tag_free: tag_free.flatten().unwrap_or(default.tag_free),
    };
    let base_model = base_model.flatten();
    run(&positional, format.flatten(), cancel.flatten(), |files, cancel| {
        litsea_binding_core::train_adaboost(files, &options, base_model.as_deref(), cancel)
    })
    .map(RbBinaryMetrics::from)
}

/// Defines the training functions and the class of the cancel tokens.
///
/// # Arguments
/// * `ruby` - The Ruby handle for the current thread.
/// * `module` - The `Litsea` module to define them on.
///
/// # Returns
/// `()` on success.
///
/// # Errors
/// Returns a Ruby exception if one of them cannot be defined.
pub fn define(ruby: &Ruby, module: &RModule) -> Result<(), Error> {
    let cancel = module.define_class("CancelToken", ruby.class_object())?;
    cancel.define_singleton_method("new", function!(CancelToken::new, 0))?;
    cancel.define_method("cancel", method!(CancelToken::cancel, 0))?;
    cancel.define_method("reset", method!(CancelToken::reset, 0))?;
    cancel.define_method("cancelled?", method!(CancelToken::is_cancelled, 0))?;

    module.define_module_function("train_segmentation", function!(train_segmentation, -1))?;
    module.define_module_function("train_pos", function!(train_pos, -1))?;
    module.define_module_function("train_adaboost", function!(train_adaboost, -1))?;

    Ok(())
}
