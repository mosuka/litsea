//! The three trainings, the token that cancels a training, and the metrics of
//! a training.
//!
//! The metrics come back as one `byte[]`, which `MetricsReader` of the Java
//! library reads, in little-endian order:
//!
//! - binary metrics: accuracy, precision and recall (`f64` each), then the
//!   number of instances, the true positives, the false positives, the false
//!   negatives and the true negatives (`u64` each);
//! - multiclass metrics: accuracy, macro precision and macro recall (`f64`
//!   each), the number of instances (`u64`), the number of classes (`u32`),
//!   then for each class, in the order of its label: the length of the label
//!   (`u32`), its UTF-8, and its correct, predicted and gold counts (`u64`
//!   each; 0 for a class a map does not have);
//! - two-stage metrics: the multiclass metrics of the segmentation, then
//!   those of the tagging.

use std::collections::BTreeSet;

use jni::Env;
use jni::objects::{JByteArray, JClass, JIntArray};
use jni::sys::{jboolean, jdouble, jint, jlong};
use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea::{BinaryMetrics, CorpusFormat, MulticlassMetrics, TwoStageFeatureSet, TwoStageMetrics};
use litsea_binding_core::{
    CancelToken, CoreResult, TrainingFiles, train_adaboost, train_pos, train_segmentation,
};

use crate::error::{NativeError, NativeResult};
use crate::handle::{borrow, free, into_handle};
use crate::text::{path, split, texts, utf8};
use crate::values::language_arg;

/// The feature set of a number, as in the C API (`LITSEA_FEATURE_SET_*`).
///
/// # Arguments
///
/// * `number` - 1 for full, 2 for balanced, 3 for fast.
///
/// # Returns
///
/// The feature set.
///
/// # Errors
///
/// An invalid-argument error for a number of none.
fn feature_set_arg(number: jint) -> NativeResult<TwoStageFeatureSet> {
    match number {
        1 => Ok(TwoStageFeatureSet::Full),
        2 => Ok(TwoStageFeatureSet::Balanced),
        3 => Ok(TwoStageFeatureSet::Fast),
        _ => Err(NativeError::invalid_argument(format!("{number} is not a feature set"))),
    }
}

/// The format of the corpora of a number, as in the C API
/// (`LITSEA_CORPUS_FORMAT_*`).
///
/// # Arguments
///
/// * `number` - 0 for the one each corpus is in, 1 for spaces, 2 for tabs.
///
/// # Returns
///
/// The format, or `None` for 0.
///
/// # Errors
///
/// An invalid-argument error for a number of none.
fn corpus_format_arg(number: jint) -> NativeResult<Option<CorpusFormat>> {
    match number {
        0 => Ok(None),
        1 => Ok(Some(CorpusFormat::Space)),
        2 => Ok(Some(CorpusFormat::Tsv)),
        _ => Err(NativeError::invalid_argument(format!("{number} is not a format of a corpus"))),
    }
}

/// A number of things Java passed.
///
/// # Arguments
///
/// * `number` - The number.
/// * `what` - What is counted, for the message.
///
/// # Returns
///
/// The number.
///
/// # Errors
///
/// An invalid-argument error for a negative number.
fn count_arg(number: jint, what: &str) -> NativeResult<usize> {
    usize::try_from(number).map_err(|_| {
        NativeError::invalid_argument(format!("the number of {what} is negative: {number}"))
    })
}

/// A count, which Java reads as a `long`.
fn count(value: usize) -> u64 {
    value as u64
}

/// Writes binary metrics ([the format](self)).
fn put_binary(out: &mut Vec<u8>, metrics: &BinaryMetrics) {
    for value in [metrics.accuracy, metrics.precision, metrics.recall] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    for value in [
        metrics.num_instances,
        metrics.true_positives,
        metrics.false_positives,
        metrics.false_negatives,
        metrics.true_negatives,
    ] {
        out.extend_from_slice(&count(value).to_le_bytes());
    }
}

/// Writes multiclass metrics ([the format](self)).
fn put_multiclass(out: &mut Vec<u8>, metrics: &MulticlassMetrics) {
    for value in [metrics.accuracy, metrics.macro_precision, metrics.macro_recall] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&count(metrics.num_instances).to_le_bytes());
    let labels: BTreeSet<&String> = metrics
        .correct_per_class
        .keys()
        .chain(metrics.predicted_per_class.keys())
        .chain(metrics.gold_per_class.keys())
        .collect();
    out.extend_from_slice(&(labels.len() as u32).to_le_bytes());
    for label in labels {
        out.extend_from_slice(&(label.len() as u32).to_le_bytes());
        out.extend_from_slice(label.as_bytes());
        for map in [
            &metrics.correct_per_class,
            &metrics.predicted_per_class,
            &metrics.gold_per_class,
        ] {
            let value = map.get(label).copied().unwrap_or(0);
            out.extend_from_slice(&count(value).to_le_bytes());
        }
    }
}

/// Writes two-stage metrics ([the format](self)).
fn put_two_stage(out: &mut Vec<u8>, metrics: &TwoStageMetrics) {
    put_multiclass(out, &metrics.stage1);
    put_multiclass(out, &metrics.stage2);
}

/// A Java `byte[]` of bytes.
fn byte_array<'local>(env: &mut Env<'local>, bytes: &[u8]) -> NativeResult<JByteArray<'local>> {
    Ok(env.byte_array_from_slice(bytes)?)
}

/// What every training takes, as Java passes it.
struct Files<'a, 'local> {
    /// The number of the language.
    language: jint,
    /// The paths of the corpora, one after the other, and the end of each.
    corpora: &'a JByteArray<'local>,
    /// See `corpora`.
    ends: &'a JIntArray<'local>,
    /// The number of the format of the corpora ([`corpus_format_arg`]).
    format: jint,
    /// The path of the model.
    model: &'a JByteArray<'local>,
    /// The address of a token, or 0 for none.
    cancel: jlong,
}

impl Files<'_, '_> {
    /// Reads the arguments and trains.
    ///
    /// # Arguments
    ///
    /// * `env` - The JNI environment of the call.
    /// * `train` - The training.
    ///
    /// # Returns
    ///
    /// What `train` returned.
    ///
    /// # Errors
    ///
    /// An invalid-argument error for an argument that cannot be read, and the
    /// error of `train`.
    ///
    /// # Safety
    ///
    /// `cancel` is 0 or the address of a live token.
    unsafe fn train<T>(
        &self,
        env: &Env<'_>,
        train: impl FnOnce(&TrainingFiles<'_, &str>, &CancelToken) -> CoreResult<T>,
    ) -> NativeResult<T> {
        let language = language_arg(self.language)?;
        let (corpora, ends) = texts(env, self.corpora, self.ends, "the paths of the corpora")?;
        let format = corpus_format_arg(self.format)?;
        let model = path(env, self.model, "the path of the model")?;
        let cancel = if self.cancel == 0 {
            CancelToken::new()
        } else {
            // SAFETY: by the contract of this function. The clone has the
            // flag of the token.
            unsafe { borrow::<CancelToken>(self.cancel, "cancel token") }?.clone()
        };
        let files = TrainingFiles {
            language,
            corpora: &split(&corpora, &ends),
            format,
            model: &model,
        };
        Ok(train(&files, &cancel)?)
    }
}

/// `Native.trainSegmentationModel(int, byte[], int[], int, byte[], int, int,
/// boolean, long)`: trains a segmentation model, and gives the multiclass
/// metrics.
#[allow(clippy::too_many_arguments)]
pub(crate) fn train_segmentation_model<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    corpora: JByteArray<'local>,
    ends: JIntArray<'local>,
    format: jint,
    model: JByteArray<'local>,
    epochs: jint,
    prune: jint,
    tag_free: jboolean,
    cancel: jlong,
) -> NativeResult<JByteArray<'local>> {
    let prune = count_arg(prune, "features to keep")?;
    let options = SegmentationOptions {
        epochs: count_arg(epochs, "epochs")?,
        tag_free,
        prune: (prune > 0).then_some(prune),
    };
    let files = Files {
        language,
        corpora: &corpora,
        ends: &ends,
        format,
        model: &model,
        cancel,
    };
    // SAFETY: the Java library passes 0 or the address of a live token.
    let metrics =
        unsafe { files.train(env, |files, cancel| train_segmentation(files, &options, cancel)) }?;
    let mut out = Vec::new();
    put_multiclass(&mut out, &metrics);
    byte_array(env, &out)
}

/// `Native.trainPosModel(int, byte[], int[], int, byte[], int, int, double,
/// long)`: trains a model that segments and tags, and gives the metrics of
/// both stages.
#[allow(clippy::too_many_arguments)]
pub(crate) fn train_pos_model<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    corpora: JByteArray<'local>,
    ends: JIntArray<'local>,
    format: jint,
    model: JByteArray<'local>,
    epochs: jint,
    feature_set: jint,
    dominance: jdouble,
    cancel: jlong,
) -> NativeResult<JByteArray<'local>> {
    let options = PosOptions {
        epochs: count_arg(epochs, "epochs")?,
        feature_set: feature_set_arg(feature_set)?,
        dominance,
    };
    let files = Files {
        language,
        corpora: &corpora,
        ends: &ends,
        format,
        model: &model,
        cancel,
    };
    // SAFETY: the Java library passes 0 or the address of a live token.
    let metrics = unsafe { files.train(env, |files, cancel| train_pos(files, &options, cancel)) }?;
    let mut out = Vec::new();
    put_two_stage(&mut out, &metrics);
    byte_array(env, &out)
}

/// `Native.trainAdaBoostModel(int, byte[], int[], int, byte[], int, double,
/// boolean, byte[], long)`: trains a segmentation model by boosting, from
/// nothing or from the model of a URI, and gives the binary metrics.
#[allow(clippy::too_many_arguments)]
pub(crate) fn train_ada_boost_model<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    corpora: JByteArray<'local>,
    ends: JIntArray<'local>,
    format: jint,
    model: JByteArray<'local>,
    iterations: jint,
    threshold: jdouble,
    tag_free: jboolean,
    base_model: JByteArray<'local>,
    cancel: jlong,
) -> NativeResult<JByteArray<'local>> {
    let options = AdaBoostOptions {
        iterations: count_arg(iterations, "iterations")?,
        threshold,
        tag_free,
    };
    let base_model = if base_model.is_null() {
        None
    } else {
        Some(utf8(env, &base_model, "the URI of the base model")?)
    };
    let files = Files {
        language,
        corpora: &corpora,
        ends: &ends,
        format,
        model: &model,
        cancel,
    };
    // SAFETY: the Java library passes 0 or the address of a live token.
    let metrics = unsafe {
        files.train(env, |files, cancel| {
            train_adaboost(files, &options, base_model.as_deref(), cancel)
        })
    }?;
    let mut out = Vec::new();
    put_binary(&mut out, &metrics);
    byte_array(env, &out)
}

/// `Native.cancelNew()`: a token in the "keep running" state.
pub(crate) fn cancel_new<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jlong> {
    Ok(into_handle(CancelToken::new()))
}

/// `Native.cancelFree(long)`.
pub(crate) fn cancel_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a token once, after its
    // last call.
    unsafe { free::<CancelToken>(handle) };
    Ok(())
}

/// `Native.cancelCancel(long)`: asks the training that uses the token to
/// stop.
pub(crate) fn cancel_cancel<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live token.
    unsafe { borrow::<CancelToken>(handle, "cancel token") }?.cancel();
    Ok(())
}

/// `Native.cancelReset(long)`: makes the token "keep running" again.
pub(crate) fn cancel_reset<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a live token.
    unsafe { borrow::<CancelToken>(handle, "cancel token") }?.reset();
    Ok(())
}

/// `Native.cancelIsCancelled(long)`.
pub(crate) fn cancel_is_cancelled<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jboolean> {
    // SAFETY: the Java library passes the address of a live token.
    Ok(unsafe { borrow::<CancelToken>(handle, "cancel token") }?.is_cancelled())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn the_feature_sets_have_the_numbers_of_the_c_api() {
        assert_eq!(feature_set_arg(1).unwrap(), TwoStageFeatureSet::Full);
        assert_eq!(feature_set_arg(2).unwrap(), TwoStageFeatureSet::Balanced);
        assert_eq!(feature_set_arg(3).unwrap(), TwoStageFeatureSet::Fast);
        for number in [0, 4, -1] {
            assert!(feature_set_arg(number).is_err(), "{number}");
        }
    }

    #[test]
    fn the_formats_have_the_numbers_of_the_c_api() {
        assert_eq!(corpus_format_arg(0).unwrap(), None);
        assert_eq!(corpus_format_arg(1).unwrap(), Some(CorpusFormat::Space));
        assert_eq!(corpus_format_arg(2).unwrap(), Some(CorpusFormat::Tsv));
        for number in [3, -1] {
            assert!(corpus_format_arg(number).is_err(), "{number}");
        }
    }

    #[test]
    fn a_negative_count_is_refused() {
        assert_eq!(count_arg(0, "epochs").unwrap(), 0);
        assert_eq!(count_arg(3, "epochs").unwrap(), 3);
        let error = count_arg(-1, "epochs").unwrap_err();
        assert_eq!(error.to_string(), "the number of epochs is negative: -1");
    }

    #[test]
    fn binary_metrics_are_three_doubles_and_five_longs() {
        let metrics = BinaryMetrics {
            accuracy: 1.5,
            precision: 2.5,
            recall: 3.5,
            num_instances: 4,
            true_positives: 5,
            false_positives: 6,
            false_negatives: 7,
            true_negatives: 8,
        };
        let mut out = Vec::new();
        put_binary(&mut out, &metrics);
        assert_eq!(out.len(), 3 * 8 + 5 * 8);
        assert_eq!(f64::from_le_bytes(out[0..8].try_into().unwrap()), 1.5);
        assert_eq!(u64::from_le_bytes(out[56..64].try_into().unwrap()), 8);
    }

    #[test]
    fn multiclass_metrics_have_every_label_once_in_order() {
        let map = |pairs: &[(&str, usize)]| -> HashMap<String, usize> {
            pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
        };
        let metrics = MulticlassMetrics {
            accuracy: 50.0,
            macro_precision: 40.0,
            macro_recall: 30.0,
            num_instances: 10,
            correct_per_class: map(&[("B", 3)]),
            predicted_per_class: map(&[("B", 4), ("O", 2)]),
            gold_per_class: map(&[("O", 5), ("B", 5)]),
        };
        let mut out = Vec::new();
        put_multiclass(&mut out, &metrics);
        let mut expected = Vec::new();
        for value in [50.0f64, 40.0, 30.0] {
            expected.extend_from_slice(&value.to_le_bytes());
        }
        expected.extend_from_slice(&10u64.to_le_bytes());
        expected.extend_from_slice(&2u32.to_le_bytes());
        for (label, counts) in [("B", [3u64, 4, 5]), ("O", [0, 2, 5])] {
            expected.extend_from_slice(&1u32.to_le_bytes());
            expected.extend_from_slice(label.as_bytes());
            for value in counts {
                expected.extend_from_slice(&value.to_le_bytes());
            }
        }
        assert_eq!(out, expected);
    }
}
