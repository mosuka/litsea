//! The training functions, and the class that cancels a training.

use std::path::{Path, PathBuf};

use litsea::Language;
use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea_binding_core::{
    CancelToken, CoreResult, TrainingFiles, parse_corpus_format, parse_feature_set,
};
use pyo3::prelude::*;

use crate::error::map_err;
use crate::language::LanguageArg;
use crate::metrics::{PyBinaryMetrics, PyMulticlassMetrics, PyTwoStageMetrics};

/// A flag that asks a running training job to stop.
///
/// Cancelling is cooperative and is **not** an error: the training stops at
/// its next check point, still writes the partially trained model, and
/// returns its metrics normally. Only a training that has learned nothing yet
/// has no model to write, and fails. Training releases the GIL, so another
/// Python thread can cancel a run in progress.
///
/// The binding never installs a signal handler - handling Ctrl-C is the
/// application's decision, and Python already owns SIGINT.
#[pyclass(name = "CancelToken", frozen, module = "litsea")]
#[derive(Debug, Clone, Default)]
pub struct PyCancelToken {
    /// The wrapped token.
    inner: CancelToken,
}

#[pymethods]
impl PyCancelToken {
    /// Creates a token in the "keep running" state.
    ///
    /// # Returns
    /// The new `CancelToken`.
    #[new]
    fn new() -> Self {
        Self::default()
    }

    /// Requests cancellation.
    fn cancel(&self) {
        self.inner.cancel();
    }

    /// Returns the token to the "keep running" state.
    fn reset(&self) {
        self.inner.reset();
    }

    /// Whether cancellation has been requested.
    #[getter]
    fn cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    /// Returns a readable representation.
    ///
    /// # Returns
    /// For example `CancelToken(cancelled=False)`.
    fn __repr__(&self) -> String {
        format!(
            "CancelToken(cancelled={})",
            if self.inner.is_cancelled() { "True" } else { "False" }
        )
    }
}

impl PyCancelToken {
    /// Returns the wrapped token, or a fresh one when no token was given.
    ///
    /// # Arguments
    /// * `token` - The caller-supplied token, if any.
    ///
    /// # Returns
    /// The token training should observe.
    fn resolve(token: Option<&PyCancelToken>) -> CancelToken {
        token.map_or_else(CancelToken::new, |token| token.inner.clone())
    }
}

/// The corpora of a training: one path, or a sequence of them.
#[derive(FromPyObject)]
pub enum Corpora {
    /// One corpus.
    #[pyo3(transparent, annotation = "str | os.PathLike[str]")]
    One(PathBuf),
    /// Several corpora, trained on in this order.
    #[pyo3(transparent, annotation = "Sequence[str | os.PathLike[str]]")]
    Many(Vec<PathBuf>),
}

impl Corpora {
    /// The paths.
    fn paths(&self) -> &[PathBuf] {
        match self {
            Self::One(path) => std::slice::from_ref(path),
            Self::Many(paths) => paths,
        }
    }
}

/// Runs a training with the GIL released.
///
/// # Arguments
/// * `py` - The interpreter.
/// * `language` - The language of the corpora.
/// * `corpus` - The corpora.
/// * `model` - The model file to write.
/// * `format` - The name of the format of the corpora, if any was given.
/// * `cancel` - The token of the caller, if any.
/// * `train` - The training.
///
/// # Returns
/// What `train` returned.
///
/// # Errors
/// Raises `InvalidArgumentError` for an unknown language or format, and the
/// error of `train`.
fn run<T: Send>(
    py: Python<'_>,
    language: LanguageArg,
    corpus: &Corpora,
    model: &Path,
    format: Option<&str>,
    cancel: Option<&PyCancelToken>,
    train: impl FnOnce(&TrainingFiles<'_, PathBuf>, &CancelToken) -> CoreResult<T> + Send,
) -> PyResult<T> {
    let language: Language = language.resolve()?;
    let format = map_err(format.map(parse_corpus_format).transpose())?;
    let files = TrainingFiles {
        language,
        corpora: corpus.paths(),
        format,
        model,
    };
    let cancel = PyCancelToken::resolve(cancel);
    py.detach(|| map_err(train(&files, &cancel)))
}

/// Trains a segmentation model from corpora, releasing the GIL.
///
/// # Arguments
/// * `language` - A `Language` member or its name.
/// * `corpus` - The path of a corpus, or a sequence of them.
/// * `model` - Path of the model file to write.
/// * `epochs` - How many times to go through the corpora.
/// * `tag_free` - Leave out the features that read the boundaries decided
///   before: faster.
/// * `prune` - How many features to keep, for a second training with these
///   alone, or `None` for all of them.
/// * `format` - `"space"` or `"tsv"`, or `None` to read it from each corpus.
/// * `cancel` - A `CancelToken` that ends the training early.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// Raises `InvalidArgumentError` for an argument a training cannot use,
/// `IoError` if a file cannot be read or written, `ParseError` for a malformed
/// corpus, and `LitseaError` if the training learned nothing.
#[pyfunction]
#[pyo3(signature = (language, corpus, model, *, epochs=10, tag_free=false, prune=None, format=None, cancel=None))]
#[allow(clippy::too_many_arguments)]
pub fn train_segmentation(
    py: Python<'_>,
    language: LanguageArg,
    corpus: Corpora,
    model: PathBuf,
    epochs: usize,
    tag_free: bool,
    prune: Option<usize>,
    format: Option<&str>,
    cancel: Option<&PyCancelToken>,
) -> PyResult<PyMulticlassMetrics> {
    let options = SegmentationOptions {
        epochs,
        tag_free,
        prune,
    };
    run(py, language, &corpus, &model, format, cancel, |files, cancel| {
        litsea_binding_core::train_segmentation(files, &options, cancel)
    })
    .map(PyMulticlassMetrics::from)
}

/// Trains a model that segments and tags from corpora whose words all have a
/// UPOS tag, releasing the GIL.
///
/// # Arguments
/// * `language` - A `Language` member or its name.
/// * `corpus` - The path of a corpus, or a sequence of them.
/// * `model` - Path of the model file to write.
/// * `epochs` - How many times to go through the corpora.
/// * `feature_set` - The features of the tagger: `"fast"`, `"balanced"`, or
///   `"full"`.
/// * `dominance` - The share of its occurrences, in `(0.5, 1.0]`, that the
///   most frequent tag of a word needs for the word to be tagged without the
///   classifier.
/// * `format` - `"space"` or `"tsv"`, or `None` to read it from each corpus.
/// * `cancel` - A `CancelToken` that ends the training early.
///
/// # Returns
/// How well the boundaries and the tags of the model fit the corpora.
///
/// # Errors
/// As `train_segmentation`.
#[pyfunction]
#[pyo3(signature = (language, corpus, model, *, epochs=10, feature_set="fast", dominance=0.99, format=None, cancel=None))]
#[allow(clippy::too_many_arguments)]
pub fn train_pos(
    py: Python<'_>,
    language: LanguageArg,
    corpus: Corpora,
    model: PathBuf,
    epochs: usize,
    feature_set: &str,
    dominance: f64,
    format: Option<&str>,
    cancel: Option<&PyCancelToken>,
) -> PyResult<PyTwoStageMetrics> {
    let options = PosOptions {
        epochs,
        feature_set: map_err(parse_feature_set(feature_set))?,
        dominance,
    };
    run(py, language, &corpus, &model, format, cancel, |files, cancel| {
        litsea_binding_core::train_pos(files, &options, cancel)
    })
    .map(PyTwoStageMetrics::from)
}

/// Trains a segmentation model from corpora by boosting (AdaBoost), releasing
/// the GIL.
///
/// # Arguments
/// * `language` - A `Language` member or its name.
/// * `corpus` - The path of a corpus, or a sequence of them.
/// * `model` - Path of the model file to write.
/// * `iterations` - The largest number of rounds.
/// * `threshold` - Stop when no feature is better than chance by this much.
/// * `tag_free` - As for `train_segmentation`.
/// * `base_model` - Path, `file://` path, or `http(s)://` URL of a model of
///   this function to go on from.
/// * `format` - `"space"` or `"tsv"`, or `None` to read it from each corpus.
/// * `cancel` - A `CancelToken` that ends the training early.
///
/// # Returns
/// How well the model fits the corpora.
///
/// # Errors
/// As `train_segmentation`, and `ModelError`, `IoError`, or `ParseError` if
/// the base model cannot be fetched or parsed.
#[pyfunction]
#[pyo3(signature = (language, corpus, model, *, iterations=100, threshold=0.01, tag_free=false, base_model=None, format=None, cancel=None))]
#[allow(clippy::too_many_arguments)]
pub fn train_adaboost(
    py: Python<'_>,
    language: LanguageArg,
    corpus: Corpora,
    model: PathBuf,
    iterations: usize,
    threshold: f64,
    tag_free: bool,
    base_model: Option<&str>,
    format: Option<&str>,
    cancel: Option<&PyCancelToken>,
) -> PyResult<PyBinaryMetrics> {
    let options = AdaBoostOptions {
        iterations,
        threshold,
        tag_free,
    };
    run(py, language, &corpus, &model, format, cancel, |files, cancel| {
        litsea_binding_core::train_adaboost(files, &options, base_model, cancel)
    })
    .map(PyBinaryMetrics::from)
}
