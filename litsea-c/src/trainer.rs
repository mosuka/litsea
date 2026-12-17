//! The extraction of features and the training of models.

use std::ffi::c_char;

use litsea::TwoStageFeatureSet;
use litsea_binding_core::{
    CoreError, CoreExtractor, CorePerceptronTrainer, CoreResult, CoreTrainer, CoreTwoStageTrainer,
    CorpusFormat, parse_feature_set,
};

use crate::cancel::{LitseaCancelToken, cancel_arg};
use crate::error::{LitseaError, LitseaStatus};
use crate::handle::{Out, free, handle_mut, handle_ref};
use crate::language::{LitseaLanguage, language_arg};
use crate::metrics::{LitseaBinaryMetrics, LitseaMulticlassMetrics};
use crate::string::{path_arg, text_arg};

/// How a corpus is written: one of the `LITSEA_CORPUS_FORMAT_*` constants.
pub type LitseaCorpusFormat = u32;

/// One sentence per line, with a space between the words.
pub const LITSEA_CORPUS_FORMAT_PLAIN_TEXT: LitseaCorpusFormat = 0;
/// One sentence per line, with a tab between the words, which can be or hold
/// spaces.
pub const LITSEA_CORPUS_FORMAT_TSV: LitseaCorpusFormat = 1;

/// The features the second stage of a two-stage model uses: one of the
/// `LITSEA_FEATURE_SET_*` constants.
pub type LitseaFeatureSet = u32;

/// Every feature.
pub const LITSEA_FEATURE_SET_FULL: LitseaFeatureSet = 1;
/// The features of `LITSEA_FEATURE_SET_FAST` and some more.
pub const LITSEA_FEATURE_SET_BALANCED: LitseaFeatureSet = 2;
/// The fewest features.
pub const LITSEA_FEATURE_SET_FAST: LitseaFeatureSet = 3;
/// The set the other bindings use when none is given.
pub const LITSEA_DEFAULT_FEATURE_SET: LitseaFeatureSet = LITSEA_FEATURE_SET_FAST;

/// The `dominance` of a two-stage trainer that the other bindings use when
/// none is given.
pub const LITSEA_DEFAULT_DOMINANCE: f64 = 0.99;
const _: () = assert!(LITSEA_DEFAULT_DOMINANCE == litsea::two_stage::DEFAULT_DOMINANCE);

/// Reads the format a caller passed.
///
/// # Arguments
///
/// * `format` - The number.
///
/// # Returns
///
/// The format, or an invalid-argument error when the number is that of none.
fn format_arg(format: LitseaCorpusFormat) -> CoreResult<CorpusFormat> {
    match format {
        LITSEA_CORPUS_FORMAT_PLAIN_TEXT => Ok(CorpusFormat::PlainText),
        LITSEA_CORPUS_FORMAT_TSV => Ok(CorpusFormat::Tsv),
        _ => Err(CoreError::invalid_argument(format!("{format} is not a corpus format"))),
    }
}

/// Reads the feature set a caller passed.
///
/// # Arguments
///
/// * `feature_set` - The number.
///
/// # Returns
///
/// The set, or an invalid-argument error when the number is that of none.
fn feature_set_arg(feature_set: LitseaFeatureSet) -> CoreResult<TwoStageFeatureSet> {
    match feature_set {
        LITSEA_FEATURE_SET_FULL => Ok(TwoStageFeatureSet::Full),
        LITSEA_FEATURE_SET_BALANCED => Ok(TwoStageFeatureSet::Balanced),
        LITSEA_FEATURE_SET_FAST => Ok(TwoStageFeatureSet::Fast),
        _ => Err(CoreError::invalid_argument(format!("{feature_set} is not a feature set"))),
    }
}

/// The name of a feature set (`"fast"`), as text that ends with a NUL and is
/// static. `NULL` for a number that is no set.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_feature_set_name(feature_set: LitseaFeatureSet) -> *const c_char {
    guard_or!(std::ptr::null(), {
        match feature_set {
            LITSEA_FEATURE_SET_FULL => c"full".as_ptr(),
            LITSEA_FEATURE_SET_BALANCED => c"balanced".as_ptr(),
            LITSEA_FEATURE_SET_FAST => c"fast".as_ptr(),
            _ => std::ptr::null(),
        }
    })
}

/// Reads a feature set from its name (`"full"`, `"balanced"`, `"fast"`), in
/// any case, and stores it in `out`.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes. `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_feature_set_parse(
    name: *const u8,
    name_len: usize,
    out: *mut LitseaFeatureSet,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        let number = match parse_feature_set(name)? {
            TwoStageFeatureSet::Full => LITSEA_FEATURE_SET_FULL,
            TwoStageFeatureSet::Balanced => LITSEA_FEATURE_SET_BALANCED,
            TwoStageFeatureSet::Fast => LITSEA_FEATURE_SET_FAST,
            other => {
                return Err(CoreError::runtime(format!("the C API has no number for {other}")));
            }
        };
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store(number);
        Ok(())
    })
}

/// Writes the features of a corpus, which a trainer reads.
#[derive(Debug)]
pub struct LitseaExtractor {
    /// The extractor.
    extractor: CoreExtractor,
}

/// Makes an extractor for a language, and stores it in `out`.
///
/// # Safety
///
/// `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_extractor_new(
    language: LitseaLanguage,
    out: *mut *mut LitseaExtractor,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        let extractor = CoreExtractor::new(language_arg(language)?);
        out.store_object(LitseaExtractor { extractor });
        Ok(())
    })
}

/// Frees an extractor. Null does nothing.
///
/// # Safety
///
/// `extractor` is null or an extractor that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_extractor_free(extractor: *mut LitseaExtractor) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(extractor) };
    })
}

/// Reads the corpus at `corpus_path` and writes the features of a segmentation
/// model to the file `features_path`.
///
/// With `tag_free`, the features that depend on the boundaries found before a
/// place are left out, which makes a smaller and faster model.
///
/// # Safety
///
/// `extractor` is null or an extractor that was not freed. Each path is null
/// with a length of 0, or points to that many readable bytes. `error` is null
/// or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_extractor_extract(
    extractor: *const LitseaExtractor,
    corpus_path: *const u8,
    corpus_path_len: usize,
    features_path: *const u8,
    features_path_len: usize,
    format: LitseaCorpusFormat,
    tag_free: bool,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let extractor = unsafe { handle_ref("extractor", extractor) }?;
        // SAFETY: by the contract of this function.
        let corpus = unsafe { path_arg("corpus_path", corpus_path, corpus_path_len) }?;
        // SAFETY: by the contract of this function.
        let features = unsafe { path_arg("features_path", features_path, features_path_len) }?;
        extractor.extractor.extract(corpus, features, format_arg(format)?, tag_free)
    })
}

/// Reads the tagged corpus at `corpus_path` and writes the features of a
/// two-stage model, which segments and tags, to the files
/// `<output_prefix>.stage1`, `<output_prefix>.stage2` and
/// `<output_prefix>.lexicon`.
///
/// # Safety
///
/// As for `litsea_extractor_extract`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_extractor_extract_two_stage(
    extractor: *const LitseaExtractor,
    corpus_path: *const u8,
    corpus_path_len: usize,
    output_prefix: *const u8,
    output_prefix_len: usize,
    feature_set: LitseaFeatureSet,
    format: LitseaCorpusFormat,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let extractor = unsafe { handle_ref("extractor", extractor) }?;
        // SAFETY: by the contract of this function.
        let corpus = unsafe { path_arg("corpus_path", corpus_path, corpus_path_len) }?;
        // SAFETY: by the contract of this function.
        let prefix = unsafe { path_arg("output_prefix", output_prefix, output_prefix_len) }?;
        extractor.extractor.extract_two_stage(
            corpus,
            prefix,
            feature_set_arg(feature_set)?,
            format_arg(format)?,
        )
    })
}

/// Trains a segmentation model (AdaBoost).
#[derive(Debug)]
pub struct LitseaTrainer {
    /// The trainer.
    trainer: CoreTrainer,
}

/// Reads the features at `features_path`, and stores a trainer in `out`. The
/// training stops after `num_iterations` rounds, or when the best feature that
/// is left is not better than `threshold`.
///
/// # Safety
///
/// `features_path` is null with a `features_path_len` of 0, or points to
/// `features_path_len` readable bytes. `out` and `error` are each null or a
/// pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_trainer_new(
    threshold: f64,
    num_iterations: usize,
    features_path: *const u8,
    features_path_len: usize,
    out: *mut *mut LitseaTrainer,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        // SAFETY: by the contract of this function.
        let features = unsafe { path_arg("features_path", features_path, features_path_len) }?;
        let trainer = CoreTrainer::new(threshold, num_iterations, features)?;
        out.store_object(LitseaTrainer { trainer });
        Ok(())
    })
}

/// Frees a trainer. Null does nothing.
///
/// # Safety
///
/// `trainer` is null or a trainer that was not freed and that no other thread
/// uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_trainer_free(trainer: *mut LitseaTrainer) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(trainer) };
    })
}

/// Loads a model, from a path or a URI, for the training to go on from.
///
/// # Safety
///
/// `trainer` is null or a trainer that was not freed and that nothing else
/// uses during the call. `model_uri` is null with a `model_uri_len` of 0, or
/// points to `model_uri_len` readable bytes. `error` is null or a pointer the
/// function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_trainer_load_model(
    trainer: *mut LitseaTrainer,
    model_uri: *const u8,
    model_uri_len: usize,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let trainer = unsafe { handle_mut("trainer", trainer) }?;
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("model_uri", model_uri, model_uri_len) }?;
        trainer.trainer.load_model_blocking(uri)
    })
}

/// Trains the model, writes it to the file `model_path`, and stores the
/// metrics in `out_metrics`, which can be `NULL`.
///
/// `cancel` can be `NULL`. When the token is cancelled, the training stops at
/// its next round, and the model is written as far as it was trained, which is
/// no error.
///
/// # Safety
///
/// `trainer` is null or a trainer that was not freed and that nothing else
/// uses during the call. `cancel` is null or a token that was not freed before
/// the call. `model_path` is null with a `model_path_len` of 0, or points to
/// `model_path_len` readable bytes. `out_metrics` and `error` are each null or
/// a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_trainer_train(
    trainer: *mut LitseaTrainer,
    cancel: *const LitseaCancelToken,
    model_path: *const u8,
    model_path_len: usize,
    out_metrics: *mut LitseaBinaryMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let trainer = unsafe { handle_mut("trainer", trainer) }?;
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        // SAFETY: by the contract of this function.
        let model = unsafe { path_arg("model_path", model_path, model_path_len) }?;
        let metrics = trainer.trainer.train(&cancel, model)?;
        // SAFETY: by the contract of this function.
        if let Some(out) = unsafe { Out::optional(out_metrics) } {
            out.store(metrics.into());
        }
        Ok(())
    })
}

/// Trains a model with any labels (averaged perceptron).
#[derive(Debug)]
pub struct LitseaPerceptronTrainer {
    /// The trainer.
    trainer: CorePerceptronTrainer,
}

/// Reads the features at `features_path`, and stores a trainer in `out`. The
/// training goes over them `num_epochs` times.
///
/// # Safety
///
/// As for `litsea_trainer_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_perceptron_trainer_new(
    num_epochs: usize,
    features_path: *const u8,
    features_path_len: usize,
    out: *mut *mut LitseaPerceptronTrainer,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        // SAFETY: by the contract of this function.
        let features = unsafe { path_arg("features_path", features_path, features_path_len) }?;
        let trainer = CorePerceptronTrainer::new(num_epochs, features)?;
        out.store_object(LitseaPerceptronTrainer { trainer });
        Ok(())
    })
}

/// Frees a trainer. Null does nothing.
///
/// # Safety
///
/// As for `litsea_trainer_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_perceptron_trainer_free(trainer: *mut LitseaPerceptronTrainer) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(trainer) };
    })
}

/// Loads a model, from a path or a URI, for the training to go on from.
///
/// # Safety
///
/// As for `litsea_trainer_load_model`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_perceptron_trainer_load_model(
    trainer: *mut LitseaPerceptronTrainer,
    model_uri: *const u8,
    model_uri_len: usize,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let trainer = unsafe { handle_mut("trainer", trainer) }?;
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("model_uri", model_uri, model_uri_len) }?;
        trainer.trainer.load_model_blocking(uri)
    })
}

/// Trains the model, writes it to the file `model_path`, and stores new
/// metrics in `out_metrics`, which can be `NULL`.
///
/// `cancel` is as for `litsea_trainer_train`; it is looked at for each
/// instance.
///
/// # Safety
///
/// As for `litsea_trainer_train`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_perceptron_trainer_train(
    trainer: *mut LitseaPerceptronTrainer,
    cancel: *const LitseaCancelToken,
    model_path: *const u8,
    model_path_len: usize,
    out_metrics: *mut *mut LitseaMulticlassMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let trainer = unsafe { handle_mut("trainer", trainer) }?;
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        // SAFETY: by the contract of this function.
        let model = unsafe { path_arg("model_path", model_path, model_path_len) }?;
        let metrics = trainer.trainer.train(&cancel, model)?;
        // SAFETY: by the contract of this function.
        if let Some(out) = unsafe { Out::optional(out_metrics) } {
            out.store_object(metrics.into());
        }
        Ok(())
    })
}

/// Trains a two-stage model, which segments and tags. It trains once.
#[derive(Debug)]
pub struct LitseaTwoStageTrainer {
    /// The trainer.
    trainer: CoreTwoStageTrainer,
}

/// Reads the features `litsea_extractor_extract_two_stage` wrote with the
/// prefix `features_prefix`, and stores a trainer in `out`.
///
/// `dominance` is more than 0.5 and at most 1.0: a word that has one tag in at
/// least this share of its places in the corpus always gets that tag
/// (`LITSEA_DEFAULT_DOMINANCE`).
///
/// # Safety
///
/// As for `litsea_trainer_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_two_stage_trainer_new(
    num_epochs: usize,
    dominance: f64,
    features_prefix: *const u8,
    features_prefix_len: usize,
    out: *mut *mut LitseaTwoStageTrainer,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        // SAFETY: by the contract of this function.
        let prefix = unsafe { path_arg("features_prefix", features_prefix, features_prefix_len) }?;
        let trainer = CoreTwoStageTrainer::new(num_epochs, dominance, prefix)?;
        out.store_object(LitseaTwoStageTrainer { trainer });
        Ok(())
    })
}

/// Frees a trainer. Null does nothing.
///
/// # Safety
///
/// As for `litsea_trainer_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_two_stage_trainer_free(trainer: *mut LitseaTwoStageTrainer) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(trainer) };
    })
}

/// Tells whether a trainer can still train: `false` once it has, and for null.
///
/// # Safety
///
/// `trainer` is null or a trainer that was not freed and that does not train
/// during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_two_stage_trainer_is_available(
    trainer: *const LitseaTwoStageTrainer,
) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        unsafe { trainer.as_ref() }.is_some_and(|trainer| trainer.trainer.is_available())
    })
}

/// Trains the two stages, writes the model to the file `model_path`, and
/// stores new metrics of the segmentation in `out_stage1` and of the tagging
/// in `out_stage2`, each of which can be `NULL`.
///
/// A second call returns `LITSEA_STATUS_INVALID_ARGUMENT`: make a new trainer
/// to train again. `cancel` is as for `litsea_perceptron_trainer_train`.
///
/// # Safety
///
/// As for `litsea_trainer_train`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_two_stage_trainer_train(
    trainer: *mut LitseaTwoStageTrainer,
    cancel: *const LitseaCancelToken,
    model_path: *const u8,
    model_path_len: usize,
    out_stage1: *mut *mut LitseaMulticlassMetrics,
    out_stage2: *mut *mut LitseaMulticlassMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let trainer = unsafe { handle_mut("trainer", trainer) }?;
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        // SAFETY: by the contract of this function.
        let model = unsafe { path_arg("model_path", model_path, model_path_len) }?;
        let metrics = trainer.trainer.train(&cancel, model)?;
        for (out, metrics) in [(out_stage1, metrics.stage1), (out_stage2, metrics.stage2)] {
            // SAFETY: by the contract of this function.
            if let Some(out) = unsafe { Out::optional(out) } {
                out.store_object(metrics.into());
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;
    use std::path::Path;

    use super::*;
    use crate::cancel::{
        litsea_cancel_token_cancel, litsea_cancel_token_free, litsea_cancel_token_new,
    };
    use crate::error::{LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_IO, LITSEA_STATUS_OK};
    use crate::language::LITSEA_LANGUAGE_JAPANESE;
    use crate::metrics::{
        litsea_multiclass_metrics_classes, litsea_multiclass_metrics_free,
        litsea_multiclass_metrics_scores,
    };
    use crate::test_support::{fails, succeeds, text_of};

    /// Writes a small corpus, its sentences repeated, and returns its path.
    fn corpus(dir: &Path, sentences: &[&str]) -> String {
        let path = dir.join("corpus.txt");
        std::fs::write(&path, format!("{}\n", sentences.join("\n")).repeat(20)).unwrap();
        path.to_str().unwrap().to_string()
    }

    /// A path in `dir`, as text.
    fn file(dir: &Path, name: &str) -> String {
        dir.join(name).to_str().unwrap().to_string()
    }

    /// Makes an extractor for Japanese.
    fn extractor() -> *mut LitseaExtractor {
        let mut extractor = std::ptr::null_mut();
        // SAFETY: the pointers are those of this function.
        succeeds(|error| unsafe {
            litsea_extractor_new(LITSEA_LANGUAGE_JAPANESE, &mut extractor, error)
        });
        extractor
    }

    /// Writes the features of a small segmentation corpus, and returns their
    /// path.
    fn features(dir: &Path, tag_free: bool) -> String {
        let corpus = corpus(dir, &["これ は テスト です 。", "隣 の 客 は よく 柿 食う 客 だ"]);
        let features = file(dir, if tag_free { "lean.txt" } else { "features.txt" });
        // SAFETY: the pointers are those of this function, and the extractor
        // is freed once.
        unsafe {
            let extractor = extractor();
            succeeds(|error| {
                litsea_extractor_extract(
                    extractor,
                    corpus.as_ptr(),
                    corpus.len(),
                    features.as_ptr(),
                    features.len(),
                    LITSEA_CORPUS_FORMAT_PLAIN_TEXT,
                    tag_free,
                    error,
                )
            });
            litsea_extractor_free(extractor);
        }
        features
    }

    #[test]
    fn feature_sets_have_names() {
        for (set, name) in [
            (LITSEA_FEATURE_SET_FULL, "full"),
            (LITSEA_FEATURE_SET_BALANCED, "balanced"),
            (LITSEA_FEATURE_SET_FAST, "fast"),
        ] {
            // SAFETY: the name is static text with a NUL, and the pointers
            // are those of this test.
            unsafe {
                assert_eq!(CStr::from_ptr(litsea_feature_set_name(set)).to_str().unwrap(), name);
                let mut parsed = 0;
                succeeds(|error| {
                    litsea_feature_set_parse(name.as_ptr(), name.len(), &mut parsed, error)
                });
                assert_eq!(parsed, set);
            }
            assert_eq!(feature_set_arg(set).unwrap().to_string(), name);
        }
        assert!(litsea_feature_set_name(0).is_null());
        assert!(feature_set_arg(0).is_err());
        assert!(format_arg(2).is_err());
        assert_eq!(
            feature_set_arg(LITSEA_DEFAULT_FEATURE_SET).unwrap(),
            TwoStageFeatureSet::default()
        );
    }

    #[test]
    fn a_segmentation_model_is_trained_and_trained_further() {
        let dir = tempfile::tempdir().unwrap();
        let features = features(dir.path(), false);
        let model = file(dir.path(), "trained.model");
        // SAFETY: the pointers are those of this test, and the trainer is
        // freed once.
        unsafe {
            let mut trainer = std::ptr::null_mut();
            succeeds(|error| {
                litsea_trainer_new(0.01, 20, features.as_ptr(), features.len(), &mut trainer, error)
            });
            let mut metrics = std::mem::MaybeUninit::<LitseaBinaryMetrics>::uninit();
            succeeds(|error| {
                litsea_trainer_train(
                    trainer,
                    std::ptr::null(),
                    model.as_ptr(),
                    model.len(),
                    metrics.as_mut_ptr(),
                    error,
                )
            });
            let metrics = metrics.assume_init();
            assert!(metrics.accuracy > 50.0, "{metrics:?}");
            assert_eq!(
                metrics.num_instances,
                metrics.true_positives
                    + metrics.false_positives
                    + metrics.false_negatives
                    + metrics.true_negatives
            );
            assert!(std::fs::metadata(&model).unwrap().len() > 0);
            succeeds(|error| {
                litsea_trainer_load_model(trainer, model.as_ptr(), model.len(), error)
            });
            // The metrics are not wanted.
            let status = litsea_trainer_train(
                trainer,
                std::ptr::null(),
                model.as_ptr(),
                model.len(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert_eq!(status, LITSEA_STATUS_OK);
            let message = fails(LITSEA_STATUS_IO, |error| {
                litsea_trainer_load_model(trainer, b"no/such".as_ptr(), 7, error)
            });
            assert!(!message.is_empty());
            litsea_trainer_free(trainer);
        }
    }

    #[test]
    fn tag_free_features_are_fewer() {
        let dir = tempfile::tempdir().unwrap();
        let size = |tag_free| std::fs::metadata(features(dir.path(), tag_free)).unwrap().len();
        assert!(size(true) < size(false));
    }

    #[test]
    fn a_perceptron_stops_when_it_is_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let features = features(dir.path(), false);
        let model = file(dir.path(), "perceptron.model");
        // SAFETY: the pointers are those of this test, and each object is
        // freed once.
        unsafe {
            let mut trainer = std::ptr::null_mut();
            // So many epochs that the test would not end without the token.
            succeeds(|error| {
                litsea_perceptron_trainer_new(
                    1_000_000_000,
                    features.as_ptr(),
                    features.len(),
                    &mut trainer,
                    error,
                )
            });
            let mut token = std::ptr::null_mut();
            succeeds(|error| litsea_cancel_token_new(&mut token, error));
            let shared = token as usize;
            let canceller = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(50));
                litsea_cancel_token_cancel(shared as *const LitseaCancelToken);
            });
            let mut metrics = std::ptr::null_mut();
            succeeds(|error| {
                litsea_perceptron_trainer_train(
                    trainer,
                    token,
                    model.as_ptr(),
                    model.len(),
                    &mut metrics,
                    error,
                )
            });
            canceller.join().unwrap();
            assert!(litsea_multiclass_metrics_scores(metrics).num_instances > 0);
            assert!(Path::new(&model).exists());
            litsea_multiclass_metrics_free(metrics);
            succeeds(|error| {
                litsea_perceptron_trainer_load_model(trainer, model.as_ptr(), model.len(), error)
            });
            litsea_cancel_token_free(token);
            litsea_perceptron_trainer_free(trainer);
        }
    }

    #[test]
    fn a_two_stage_model_is_trained_once() {
        let dir = tempfile::tempdir().unwrap();
        let corpus = corpus(
            dir.path(),
            &[
                "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT",
                "隣/NOUN の/ADP 客/NOUN は/ADP よく/ADV 柿/NOUN 食う/VERB 客/NOUN だ/AUX",
            ],
        );
        let prefix = file(dir.path(), "features");
        let model = file(dir.path(), "two_stage.model");
        // SAFETY: the pointers are those of this test, and each object is
        // freed once.
        unsafe {
            let extractor = extractor();
            succeeds(|error| {
                litsea_extractor_extract_two_stage(
                    extractor,
                    corpus.as_ptr(),
                    corpus.len(),
                    prefix.as_ptr(),
                    prefix.len(),
                    LITSEA_DEFAULT_FEATURE_SET,
                    LITSEA_CORPUS_FORMAT_PLAIN_TEXT,
                    error,
                )
            });
            litsea_extractor_free(extractor);

            let mut trainer = std::ptr::null_mut();
            let mut new = |dominance, error| {
                litsea_two_stage_trainer_new(
                    5,
                    dominance,
                    prefix.as_ptr(),
                    prefix.len(),
                    &mut trainer,
                    error,
                )
            };
            fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| new(0.1, error));
            succeeds(|error| new(LITSEA_DEFAULT_DOMINANCE, error));
            assert!(litsea_two_stage_trainer_is_available(trainer));
            let (mut stage1, mut stage2) = (std::ptr::null_mut(), std::ptr::null_mut());
            let mut train = |error| {
                litsea_two_stage_trainer_train(
                    trainer,
                    std::ptr::null(),
                    model.as_ptr(),
                    model.len(),
                    &mut stage1,
                    &mut stage2,
                    error,
                )
            };
            succeeds(&mut train);
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, &mut train);
            assert!(message.contains("already been used"), "{message}");
            assert!(!litsea_two_stage_trainer_is_available(trainer));
            litsea_two_stage_trainer_free(trainer);

            let labels = |metrics| -> Vec<String> {
                let classes = litsea_multiclass_metrics_classes(metrics);
                (0..classes.len).map(|at| text_of((*classes.ptr.add(at)).label)).collect()
            };
            assert_eq!(labels(stage1), ["B", "O"]);
            assert!(labels(stage2).contains(&"NOUN".to_string()), "{:?}", labels(stage2));
            litsea_multiclass_metrics_free(stage1);
            litsea_multiclass_metrics_free(stage2);

            let mut segmenter = std::ptr::null_mut();
            succeeds(|error| {
                crate::segmenter::litsea_segmenter_from_path(
                    LITSEA_LANGUAGE_JAPANESE,
                    model.as_ptr(),
                    model.len(),
                    std::ptr::null(),
                    &mut segmenter,
                    error,
                )
            });
            assert!(crate::segmenter::litsea_segmenter_has_pos(segmenter));
            crate::segmenter::litsea_segmenter_free(segmenter);
        }
    }

    #[test]
    fn null_is_no_trainer() {
        // SAFETY: null is allowed, or refused, by each function.
        unsafe {
            litsea_extractor_free(std::ptr::null_mut());
            litsea_trainer_free(std::ptr::null_mut());
            litsea_perceptron_trainer_free(std::ptr::null_mut());
            litsea_two_stage_trainer_free(std::ptr::null_mut());
            assert!(!litsea_two_stage_trainer_is_available(std::ptr::null()));
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_trainer_train(
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                    std::ptr::null_mut(),
                    error,
                )
            });
            assert_eq!(message, "trainer is null");
        }
    }
}
