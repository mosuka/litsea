//! The training functions, and the class that cancels a training.
//!
//! Training is blocking CPU work, so it runs through [`AsyncTask`] on libuv's
//! threadpool rather than on the event loop. That is also what makes
//! [`JsCancelToken`] useful: JavaScript keeps running while a training is in
//! flight, so it can cancel one.

use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
use litsea_binding_core::{
    CancelToken, CoreResult, TrainingFiles, parse_corpus_format, parse_feature_set, parse_language,
};
use napi::bindgen_prelude::{AsyncTask, Either, ToNapiValue, TypeName};
use napi::{Env, Task};

use crate::error::{KindError, error_with_code, invalid_argument, map_err, task_call};
use crate::metrics::{JsBinaryMetrics, JsMulticlassMetrics, JsTwoStageMetrics};

/// A flag that asks a running training to stop.
///
/// Cancelling is cooperative and is **not** an error: training stops at its
/// next check point, still writes the partially trained model, and resolves
/// with its metrics. Only a training that has learned nothing yet has no model
/// to write, and rejects. The binding never installs a signal handler.
#[napi(js_name = "CancelToken")]
#[derive(Default)]
pub struct JsCancelToken {
    /// The wrapped token; clones share one flag.
    inner: CancelToken,
}

#[napi]
impl JsCancelToken {
    /// Creates a token in the "keep running" state.
    ///
    /// # Returns
    /// The new `CancelToken`.
    #[napi(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests cancellation.
    #[napi]
    pub fn cancel(&self) {
        self.inner.cancel();
    }

    /// Returns the token to the "keep running" state.
    #[napi]
    pub fn reset(&self) {
        self.inner.reset();
    }

    /// Whether cancellation has been requested.
    #[napi(getter)]
    pub fn cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }
}

impl JsCancelToken {
    /// Returns the token a job should observe.
    ///
    /// # Arguments
    /// * `token` - The caller-supplied token, if any.
    ///
    /// # Returns
    /// A clone of the supplied token, or a fresh one.
    fn resolve(token: Option<&JsCancelToken>) -> CancelToken {
        token.map_or_else(CancelToken::new, |token| token.inner.clone())
    }
}

/// The options of `trainSegmentation`, each of which can be left out.
#[napi(object, js_name = "SegmentationOptions")]
#[derive(Default)]
pub struct JsSegmentationOptions {
    /// How many times to go through the corpora. Defaults to 10.
    pub epochs: Option<f64>,
    /// Leave out the features that read the boundaries decided before. The
    /// model is then faster, and for a language written with spaces about as
    /// good. Defaults to `false`.
    pub tag_free: Option<bool>,
    /// How many features to keep, those with the largest weights. The model is
    /// then trained a second time, with these alone. Without it, all of them.
    pub prune: Option<f64>,
    /// What separates the words of the corpora: `"space"` or `"tsv"`. Without
    /// it, that is read from each corpus.
    pub format: Option<String>,
}

/// The options of `trainPos`, each of which can be left out.
#[napi(object, js_name = "PosOptions")]
#[derive(Default)]
pub struct JsPosOptions {
    /// How many times to go through the corpora. Defaults to 10.
    pub epochs: Option<f64>,
    /// The features of the tagger: `"fast"` (the default), `"balanced"`, or
    /// `"full"`.
    pub feature_set: Option<String>,
    /// The share of its occurrences, more than 0.5 and at most 1.0, that the
    /// most frequent tag of a word needs for the word to be tagged without the
    /// classifier. Defaults to 0.99.
    pub dominance: Option<f64>,
    /// What separates the words of the corpora: `"space"` or `"tsv"`. Without
    /// it, that is read from each corpus.
    pub format: Option<String>,
}

/// The options of `trainAdaBoost`, each of which can be left out.
#[napi(object, js_name = "AdaBoostOptions")]
#[derive(Default)]
pub struct JsAdaBoostOptions {
    /// The largest number of rounds, each of which adds a feature. Defaults to
    /// 100.
    pub iterations: Option<f64>,
    /// Stop when no feature is better than chance by this much. Defaults to
    /// 0.01.
    pub threshold: Option<f64>,
    /// Leave out the features that read the boundaries decided before. The
    /// model is then faster, and for a language written with spaces about as
    /// good. Defaults to `false`.
    pub tag_free: Option<bool>,
    /// The path or URL of a model to go on from. It must come from
    /// `trainAdaBoost`: any other, as the bundled ones, gets worse.
    pub base_model: Option<String>,
    /// What separates the words of the corpora: `"space"` or `"tsv"`. Without
    /// it, that is read from each corpus.
    pub format: Option<String>,
}

/// Checks a count JavaScript gave, whose numbers are all floating point.
///
/// # Arguments
/// * `name` - The name of the option.
/// * `value` - The number, if any was given.
///
/// # Returns
/// The count, if any was given.
///
/// # Errors
/// Returns an error with the `invalid_argument` code for a number that is not
/// a count.
fn count(name: &str, value: Option<f64>) -> Result<Option<usize>, KindError> {
    match value {
        Some(value) if value.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&value) => {
            Err(invalid_argument(format!(
                "{name} must be a whole number of 0 or more, not {value}"
            )))
        }
        // A whole number in the range of u32, so the conversion is exact.
        value => Ok(value.map(|value| value as usize)),
    }
}

/// A training on a worker thread, which resolves to its metrics.
///
/// `M` are the metrics of `litsea`, and `J` those of JavaScript.
pub struct TrainTask<M, J> {
    /// The training, taken when it runs.
    train: Option<Box<dyn FnOnce() -> CoreResult<M> + Send>>,
    /// The failing error kind, recorded for `reject`.
    kind: Option<String>,
    /// The JavaScript metrics are made on the main thread, by `resolve`.
    metrics: PhantomData<fn() -> J>,
}

impl<M, J> TrainTask<M, J> {
    /// Prepares a training.
    ///
    /// # Arguments
    /// * `language` - A language name or code.
    /// * `corpus` - The path of a corpus, or several.
    /// * `model` - Path of the model file to write.
    /// * `format` - The name of the format of the corpora, if any was given.
    /// * `cancel` - The token of the caller, if any.
    /// * `train` - The training.
    ///
    /// # Returns
    /// The task, for the event loop to run.
    ///
    /// # Errors
    /// Returns an error with the `invalid_argument` code for an unknown
    /// language or format.
    fn new(
        language: &str,
        corpus: Either<String, Vec<String>>,
        model: String,
        format: Option<&str>,
        cancel: Option<&JsCancelToken>,
        train: impl FnOnce(&TrainingFiles<'_, String>, &CancelToken) -> CoreResult<M> + Send + 'static,
    ) -> Result<AsyncTask<Self>, KindError>
    where
        Self: Task,
    {
        let language = map_err(parse_language(language))?;
        let format = map_err(format.map(parse_corpus_format).transpose())?;
        let corpora = match corpus {
            Either::A(path) => vec![path],
            Either::B(paths) => paths,
        };
        let model = PathBuf::from(model);
        let cancel = JsCancelToken::resolve(cancel);
        Ok(AsyncTask::new(Self {
            train: Some(Box::new(move || {
                let files = TrainingFiles {
                    language,
                    corpora: &corpora,
                    format,
                    model: Path::new(&model),
                };
                train(&files, &cancel)
            })),
            kind: None,
            metrics: PhantomData,
        }))
    }
}

impl<M, J> Task for TrainTask<M, J>
where
    M: Send + 'static,
    J: From<M> + ToNapiValue + TypeName,
{
    type Output = M;
    type JsValue = J;

    /// Runs the training.
    ///
    /// # Returns
    /// The training metrics.
    ///
    /// # Errors
    /// Returns the mapped core error if the training fails.
    fn compute(&mut self) -> napi::Result<Self::Output> {
        let train = self.train.take().expect("a task runs once");
        task_call(&mut self.kind, train())
    }

    /// Resolves the promise with the metrics.
    ///
    /// # Arguments
    /// * `_env` - The N-API environment.
    /// * `output` - The metrics from `compute`.
    ///
    /// # Returns
    /// The JavaScript metrics object.
    fn resolve(&mut self, _env: Env, output: Self::Output) -> napi::Result<Self::JsValue> {
        Ok(J::from(output))
    }

    /// Rethrows the failure with its kind as the JavaScript `code`.
    ///
    /// # Arguments
    /// * `env` - The N-API environment.
    /// * `error` - The error `compute` returned.
    ///
    /// # Returns
    /// Always an error; the promise rejects.
    fn reject(&mut self, env: Env, error: napi::Error) -> napi::Result<Self::JsValue> {
        Err(error_with_code(env, self.kind.as_deref(), error))
    }
}

/// Trains a segmentation model from corpora, off the event loop.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Where to write the model.
/// * `options` - How to train.
/// * `cancel` - Ends the training early.
///
/// # Returns
/// A promise resolving to how well the model fits the corpora. The classes are
/// `B`, a place where a word begins, and `O`, any other place.
///
/// # Errors
/// Throws synchronously with the `invalid_argument` code for an unknown
/// language or format, or a count that is none; otherwise rejects with an
/// error whose `code` is `invalid_argument`, `io`, `parse`, or, when the
/// training learned nothing, `runtime`.
#[napi(ts_return_type = "Promise<MulticlassMetrics>")]
pub fn train_segmentation(
    language: String,
    corpus: Either<String, Vec<String>>,
    model: String,
    options: Option<JsSegmentationOptions>,
    cancel: Option<&JsCancelToken>,
) -> Result<AsyncTask<TrainTask<MulticlassMetrics, JsMulticlassMetrics>>, KindError> {
    let given = options.unwrap_or_default();
    let default = SegmentationOptions::default();
    let options = SegmentationOptions {
        epochs: count("epochs", given.epochs)?.unwrap_or(default.epochs),
        tag_free: given.tag_free.unwrap_or(default.tag_free),
        prune: count("prune", given.prune)?.or(default.prune),
    };
    TrainTask::new(
        &language,
        corpus,
        model,
        given.format.as_deref(),
        cancel,
        move |files, cancel| litsea_binding_core::train_segmentation(files, &options, cancel),
    )
}

/// Trains a model that segments and tags, off the event loop.
///
/// Every word of the corpora must have a UPOS tag (`word/NOUN`).
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Where to write the model.
/// * `options` - How to train.
/// * `cancel` - Ends the training early.
///
/// # Returns
/// A promise resolving to how well the boundaries (`stage1`) and the tags
/// (`stage2`) of the model fit the corpora.
///
/// # Errors
/// As `trainSegmentation`; an unknown `featureSet` throws synchronously too.
#[napi(ts_return_type = "Promise<TwoStageMetrics>")]
pub fn train_pos(
    language: String,
    corpus: Either<String, Vec<String>>,
    model: String,
    options: Option<JsPosOptions>,
    cancel: Option<&JsCancelToken>,
) -> Result<AsyncTask<TrainTask<TwoStageMetrics, JsTwoStageMetrics>>, KindError> {
    let given = options.unwrap_or_default();
    let default = PosOptions::default();
    let feature_set = given.feature_set.as_deref().map(parse_feature_set).transpose();
    let options = PosOptions {
        epochs: count("epochs", given.epochs)?.unwrap_or(default.epochs),
        feature_set: map_err(feature_set)?.unwrap_or(default.feature_set),
        dominance: given.dominance.unwrap_or(default.dominance),
    };
    TrainTask::new(
        &language,
        corpus,
        model,
        given.format.as_deref(),
        cancel,
        move |files, cancel| litsea_binding_core::train_pos(files, &options, cancel),
    )
}

/// Trains a segmentation model by boosting (AdaBoost), off the event loop.
///
/// Better than `trainSegmentation` for a model of a few kilobytes.
///
/// # Arguments
/// * `language` - A language name or code.
/// * `corpus` - The path of a corpus, or an array of them.
/// * `model` - Where to write the model.
/// * `options` - How to train.
/// * `cancel` - Ends the training early.
///
/// # Returns
/// A promise resolving to how well the model fits the corpora.
///
/// # Errors
/// As `trainSegmentation`; rejects too, with the `model`, `io`, or `parse`
/// code, if the base model cannot be fetched or parsed.
#[napi(js_name = "trainAdaBoost", ts_return_type = "Promise<BinaryMetrics>")]
pub fn train_adaboost(
    language: String,
    corpus: Either<String, Vec<String>>,
    model: String,
    options: Option<JsAdaBoostOptions>,
    cancel: Option<&JsCancelToken>,
) -> Result<AsyncTask<TrainTask<BinaryMetrics, JsBinaryMetrics>>, KindError> {
    let given = options.unwrap_or_default();
    let default = AdaBoostOptions::default();
    let options = AdaBoostOptions {
        iterations: count("iterations", given.iterations)?.unwrap_or(default.iterations),
        threshold: given.threshold.unwrap_or(default.threshold),
        tag_free: given.tag_free.unwrap_or(default.tag_free),
    };
    let base_model = given.base_model;
    TrainTask::new(
        &language,
        corpus,
        model,
        given.format.as_deref(),
        cancel,
        move |files, cancel| {
            litsea_binding_core::train_adaboost(files, &options, base_model.as_deref(), cancel)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count() {
        assert_eq!(count("epochs", None).unwrap(), None);
        assert_eq!(count("epochs", Some(0.0)).unwrap(), Some(0));
        assert_eq!(count("epochs", Some(4_294_967_295.0)).unwrap(), Some(4_294_967_295));
        for value in [-1.0, 0.5, 4_294_967_296.0, f64::NAN, f64::INFINITY] {
            let error = count("epochs", Some(value)).unwrap_err();
            assert_eq!(error.status, "invalid_argument", "{value}");
            assert!(error.reason.contains("epochs"), "{}", error.reason);
        }
    }
}
