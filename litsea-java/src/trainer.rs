//! Training: the extraction of features, the three trainers, the token that
//! cancels a training, and the metrics of a training.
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
use jni::objects::{JByteArray, JClass};
use jni::sys::{jboolean, jdouble, jint, jlong};
use litsea::{BinaryMetrics, MulticlassMetrics, TwoStageFeatureSet, TwoStageMetrics};
use litsea_binding_core::{
    CancelToken, CoreExtractor, CorePerceptronTrainer, CoreTrainer, CoreTwoStageTrainer,
    CorpusFormat,
};

use crate::error::{NativeError, NativeResult};
use crate::handle::{borrow, borrow_mut, free, into_handle};
use crate::text::{path, utf8};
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

/// `Native.extract(int, byte[], byte[], boolean, boolean)`: the features of
/// a corpus, for the AdaBoost and the perceptron trainers.
pub(crate) fn extract<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    corpus: JByteArray<'local>,
    features: JByteArray<'local>,
    tsv: jboolean,
    tag_free: jboolean,
) -> NativeResult<()> {
    let language = language_arg(language)?;
    let corpus = path(env, &corpus, "the path of the corpus")?;
    let features = path(env, &features, "the path of the features")?;
    CoreExtractor::new(language).extract(
        &corpus,
        &features,
        CorpusFormat::from_tsv_flag(tsv),
        tag_free,
    )?;
    Ok(())
}

/// `Native.extractTwoStage(int, byte[], byte[], int, boolean)`: the features
/// of a corpus for the two-stage trainer, in three files of a prefix.
pub(crate) fn extract_two_stage<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    corpus: JByteArray<'local>,
    prefix: JByteArray<'local>,
    feature_set: jint,
    tsv: jboolean,
) -> NativeResult<()> {
    let language = language_arg(language)?;
    let corpus = path(env, &corpus, "the path of the corpus")?;
    let prefix = path(env, &prefix, "the prefix of the features")?;
    let feature_set = feature_set_arg(feature_set)?;
    CoreExtractor::new(language).extract_two_stage(
        &corpus,
        &prefix,
        feature_set,
        CorpusFormat::from_tsv_flag(tsv),
    )?;
    Ok(())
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

/// `Native.trainerNew(double, int, byte[])`: an AdaBoost trainer.
pub(crate) fn trainer_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    threshold: jdouble,
    iterations: jint,
    features: JByteArray<'local>,
) -> NativeResult<jlong> {
    let iterations = usize::try_from(iterations).map_err(|_| {
        NativeError::invalid_argument(format!("the number of iterations is negative: {iterations}"))
    })?;
    let features = path(env, &features, "the path of the features")?;
    Ok(into_handle(CoreTrainer::new(threshold, iterations, &features)?))
}

/// `Native.trainerFree(long)`.
pub(crate) fn trainer_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a trainer once, after
    // its last call.
    unsafe { free::<CoreTrainer>(handle) };
    Ok(())
}

/// `Native.trainerLoadModel(long, byte[])`: starts from a model (a path,
/// `file://` or `http(s)://`).
pub(crate) fn trainer_load_model<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uri: JByteArray<'local>,
) -> NativeResult<()> {
    let uri = utf8(env, &uri, "the URI of the model")?;
    // SAFETY: the Java library passes the address of a live trainer, and
    // takes the lock of the trainer around the call.
    unsafe { borrow_mut::<CoreTrainer>(handle, "trainer") }?.load_model_blocking(&uri)?;
    Ok(())
}

/// `Native.trainerTrain(long, long, byte[])`: trains, writes the model, and
/// gives the binary metrics.
pub(crate) fn trainer_train<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    cancel: jlong,
    model: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let model = path(env, &model, "the path of the model")?;
    // SAFETY: the Java library passes the addresses of a live trainer, whose
    // lock it holds, and of a live token.
    let (trainer, cancel) = unsafe {
        (
            borrow_mut::<CoreTrainer>(handle, "trainer")?,
            borrow::<CancelToken>(cancel, "cancel token")?,
        )
    };
    let metrics = trainer.train(cancel, &model)?;
    let mut out = Vec::new();
    put_binary(&mut out, &metrics);
    byte_array(env, &out)
}

/// `Native.perceptronNew(int, byte[])`: an averaged-perceptron trainer.
pub(crate) fn perceptron_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    epochs: jint,
    features: JByteArray<'local>,
) -> NativeResult<jlong> {
    let epochs = epochs_arg(epochs)?;
    let features = path(env, &features, "the path of the features")?;
    Ok(into_handle(CorePerceptronTrainer::new(epochs, &features)?))
}

/// `Native.perceptronFree(long)`.
pub(crate) fn perceptron_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a trainer once, after
    // its last call.
    unsafe { free::<CorePerceptronTrainer>(handle) };
    Ok(())
}

/// `Native.perceptronLoadModel(long, byte[])`: starts from a model.
pub(crate) fn perceptron_load_model<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    uri: JByteArray<'local>,
) -> NativeResult<()> {
    let uri = utf8(env, &uri, "the URI of the model")?;
    // SAFETY: the Java library passes the address of a live trainer, and
    // takes the lock of the trainer around the call.
    unsafe { borrow_mut::<CorePerceptronTrainer>(handle, "trainer") }?.load_model_blocking(&uri)?;
    Ok(())
}

/// `Native.perceptronTrain(long, long, byte[])`: trains, writes the model,
/// and gives the multiclass metrics.
pub(crate) fn perceptron_train<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    cancel: jlong,
    model: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let model = path(env, &model, "the path of the model")?;
    // SAFETY: as in `trainer_train`.
    let (trainer, cancel) = unsafe {
        (
            borrow_mut::<CorePerceptronTrainer>(handle, "trainer")?,
            borrow::<CancelToken>(cancel, "cancel token")?,
        )
    };
    let metrics = trainer.train(cancel, &model)?;
    let mut out = Vec::new();
    put_multiclass(&mut out, &metrics);
    byte_array(env, &out)
}

/// `Native.twoStageNew(int, double, byte[])`: a two-stage trainer.
pub(crate) fn two_stage_new<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    epochs: jint,
    dominance: jdouble,
    prefix: JByteArray<'local>,
) -> NativeResult<jlong> {
    let epochs = epochs_arg(epochs)?;
    let prefix = path(env, &prefix, "the prefix of the features")?;
    Ok(into_handle(CoreTwoStageTrainer::new(epochs, dominance, &prefix)?))
}

/// `Native.twoStageFree(long)`.
pub(crate) fn two_stage_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a trainer once, after
    // its last call.
    unsafe { free::<CoreTwoStageTrainer>(handle) };
    Ok(())
}

/// `Native.twoStageAvailable(long)`: whether the trainer can still train
/// (a training consumes it).
pub(crate) fn two_stage_available<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jboolean> {
    // SAFETY: the Java library passes the address of a live trainer, and
    // takes the lock of the trainer around the call.
    Ok(unsafe { borrow::<CoreTwoStageTrainer>(handle, "trainer") }?.is_available())
}

/// `Native.twoStageTrain(long, long, byte[])`: trains, writes the model, and
/// gives the metrics of both stages.
pub(crate) fn two_stage_train<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    cancel: jlong,
    model: JByteArray<'local>,
) -> NativeResult<JByteArray<'local>> {
    let model = path(env, &model, "the path of the model")?;
    // SAFETY: as in `trainer_train`.
    let (trainer, cancel) = unsafe {
        (
            borrow_mut::<CoreTwoStageTrainer>(handle, "trainer")?,
            borrow::<CancelToken>(cancel, "cancel token")?,
        )
    };
    let metrics = trainer.train(cancel, &model)?;
    let mut out = Vec::new();
    put_two_stage(&mut out, &metrics);
    byte_array(env, &out)
}

/// A number of epochs Java passed.
fn epochs_arg(epochs: jint) -> NativeResult<usize> {
    usize::try_from(epochs).map_err(|_| {
        NativeError::invalid_argument(format!("the number of epochs is negative: {epochs}"))
    })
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
