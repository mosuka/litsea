//! Training.

use std::ffi::c_char;

use litsea::train::{AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea::{CorpusFormat, TwoStageFeatureSet};
use litsea_binding_core::{CoreError, CoreResult, TrainingFiles, parse_feature_set};

use crate::LitseaStr;
use crate::cancel::{LitseaCancelToken, cancel_arg};
use crate::error::{LitseaError, LitseaStatus};
use crate::handle::Out;
use crate::language::{LitseaLanguage, language_arg};
use crate::metrics::{LitseaBinaryMetrics, LitseaMulticlassMetrics};
use crate::string::{path_arg, strs_arg, text_arg};

/// What separates the words of a corpus, which has one sentence per line: one
/// of the `LITSEA_CORPUS_FORMAT_*` constants.
pub type LitseaCorpusFormat = u32;

/// Read it from each file: a corpus with a tab is separated by tabs.
pub const LITSEA_CORPUS_FORMAT_AUTO: LitseaCorpusFormat = 0;
/// A space.
pub const LITSEA_CORPUS_FORMAT_SPACE: LitseaCorpusFormat = 1;
/// A tab. A word can be or hold a space.
pub const LITSEA_CORPUS_FORMAT_TSV: LitseaCorpusFormat = 2;

/// The features of the tagger of a POS model: one of the
/// `LITSEA_FEATURE_SET_*` constants.
pub type LitseaFeatureSet = u32;

/// Every feature: the best quality.
pub const LITSEA_FEATURE_SET_FULL: LitseaFeatureSet = 1;
/// The features of `LITSEA_FEATURE_SET_FAST` and some more.
pub const LITSEA_FEATURE_SET_BALANCED: LitseaFeatureSet = 2;
/// The fewest features: the best throughput.
pub const LITSEA_FEATURE_SET_FAST: LitseaFeatureSet = 3;

/// How `litsea_train_segmentation` trains. Take the defaults from
/// `litsea_segmentation_options_default`, and change what you need.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LitseaSegmentationOptions {
    /// How many times to go through the corpora.
    pub epochs: usize,
    /// How many features to keep, those with the largest weights. The model
    /// is then trained a second time, with these alone. 0 keeps all of them.
    pub prune: usize,
    /// How the corpora are written.
    pub format: LitseaCorpusFormat,
    /// Whether to leave out the features that read the boundaries decided
    /// before. The model is then faster, and for a language written with
    /// spaces about as good.
    pub tag_free: bool,
}

/// How `litsea_train_pos` trains. Take the defaults from
/// `litsea_pos_options_default`, and change what you need.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LitseaPosOptions {
    /// How many times to go through the corpora.
    pub epochs: usize,
    /// The share of its occurrences, more than 0.5 and at most 1.0, that the
    /// most frequent tag of a word needs for the word to be tagged without
    /// the classifier.
    pub dominance: f64,
    /// The features of the tagger.
    pub feature_set: LitseaFeatureSet,
    /// How the corpora are written.
    pub format: LitseaCorpusFormat,
}

/// How `litsea_train_adaboost` trains. Take the defaults from
/// `litsea_adaboost_options_default`, and change what you need.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LitseaAdaBoostOptions {
    /// The largest number of rounds.
    pub iterations: usize,
    /// The training stops when no feature is better than chance by this much.
    pub threshold: f64,
    /// How the corpora are written.
    pub format: LitseaCorpusFormat,
    /// As in `LitseaSegmentationOptions`.
    pub tag_free: bool,
}

// The layout is part of the binary interface: a change here goes with a new
// LITSEA_ABI_VERSION. The C tests assert the same sizes and offsets.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    size_of::<LitseaSegmentationOptions>() == 24
        && size_of::<LitseaPosOptions>() == 24
        && size_of::<LitseaAdaBoostOptions>() == 24
);

impl LitseaSegmentationOptions {
    /// The value that stands for no options, which no training accepts.
    const NONE: Self = Self {
        epochs: 0,
        prune: 0,
        format: LITSEA_CORPUS_FORMAT_AUTO,
        tag_free: false,
    };
}

impl From<SegmentationOptions> for LitseaSegmentationOptions {
    /// Copies options, which name no format.
    ///
    /// # Arguments
    ///
    /// * `options` - The options.
    ///
    /// # Returns
    ///
    /// The same options.
    fn from(options: SegmentationOptions) -> Self {
        Self {
            epochs: options.epochs,
            prune: options.prune.unwrap_or(0),
            format: LITSEA_CORPUS_FORMAT_AUTO,
            tag_free: options.tag_free,
        }
    }
}

/// The options `litsea_train_segmentation` uses for `NULL`.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_segmentation_options_default() -> LitseaSegmentationOptions {
    guard_or!(LitseaSegmentationOptions::NONE, { SegmentationOptions::default().into() })
}

impl LitseaPosOptions {
    /// The value that stands for no options, which no training accepts.
    const NONE: Self = Self {
        epochs: 0,
        dominance: 0.0,
        feature_set: 0,
        format: LITSEA_CORPUS_FORMAT_AUTO,
    };
}

impl From<PosOptions> for LitseaPosOptions {
    /// Copies options, which name no format.
    ///
    /// # Arguments
    ///
    /// * `options` - The options.
    ///
    /// # Returns
    ///
    /// The same options.
    fn from(options: PosOptions) -> Self {
        Self {
            epochs: options.epochs,
            dominance: options.dominance,
            feature_set: feature_set_number(options.feature_set).unwrap_or(0),
            format: LITSEA_CORPUS_FORMAT_AUTO,
        }
    }
}

/// The options `litsea_train_pos` uses for `NULL`.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_pos_options_default() -> LitseaPosOptions {
    guard_or!(LitseaPosOptions::NONE, { PosOptions::default().into() })
}

impl LitseaAdaBoostOptions {
    /// The value that stands for no options, which no training accepts.
    const NONE: Self = Self {
        iterations: 0,
        threshold: 0.0,
        format: LITSEA_CORPUS_FORMAT_AUTO,
        tag_free: false,
    };
}

impl From<AdaBoostOptions> for LitseaAdaBoostOptions {
    /// Copies options, which name no format.
    ///
    /// # Arguments
    ///
    /// * `options` - The options.
    ///
    /// # Returns
    ///
    /// The same options.
    fn from(options: AdaBoostOptions) -> Self {
        Self {
            iterations: options.iterations,
            threshold: options.threshold,
            format: LITSEA_CORPUS_FORMAT_AUTO,
            tag_free: options.tag_free,
        }
    }
}

/// The options `litsea_train_adaboost` uses for `NULL`.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_adaboost_options_default() -> LitseaAdaBoostOptions {
    guard_or!(LitseaAdaBoostOptions::NONE, { AdaBoostOptions::default().into() })
}

/// Reads the format a caller passed.
///
/// # Arguments
///
/// * `format` - The number.
///
/// # Returns
///
/// The format, `None` to read it from the files, or an invalid-argument error
/// when the number is that of none.
fn format_arg(format: LitseaCorpusFormat) -> CoreResult<Option<CorpusFormat>> {
    match format {
        LITSEA_CORPUS_FORMAT_AUTO => Ok(None),
        LITSEA_CORPUS_FORMAT_SPACE => Ok(Some(CorpusFormat::Space)),
        LITSEA_CORPUS_FORMAT_TSV => Ok(Some(CorpusFormat::Tsv)),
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

/// The number of a feature set.
///
/// # Arguments
///
/// * `feature_set` - The set.
///
/// # Returns
///
/// The number, or a runtime error for a set the C API does not know.
fn feature_set_number(feature_set: TwoStageFeatureSet) -> CoreResult<LitseaFeatureSet> {
    match feature_set {
        TwoStageFeatureSet::Full => Ok(LITSEA_FEATURE_SET_FULL),
        TwoStageFeatureSet::Balanced => Ok(LITSEA_FEATURE_SET_BALANCED),
        TwoStageFeatureSet::Fast => Ok(LITSEA_FEATURE_SET_FAST),
        other => Err(CoreError::runtime(format!("the C API has no number for {other}"))),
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
        let number = feature_set_number(parse_feature_set(name)?)?;
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store(number);
        Ok(())
    })
}

/// Trains a segmentation model with an averaged perceptron, and writes it to
/// the file `model_path`. The bundled segmentation models are trained this
/// way.
///
/// `corpora` is an array of `corpora_len` paths of corpus files, trained on in
/// this order. `options` can be `NULL`, for the defaults. New metrics of the
/// model on the corpora, with the classes `B` (a word starts here) and `O`,
/// are stored in `out_metrics`, which can be `NULL`.
///
/// `cancel` can be `NULL`. When the token is cancelled, the training stops
/// soon, and the model is written as far as it was trained, which is no error.
/// When it has learned nothing by then, no model is written, and the function
/// returns `LITSEA_STATUS_RUNTIME`.
///
/// A model that is in the place of the new one stays until that is complete. A
/// file that is no model is not replaced: `LITSEA_STATUS_INVALID_ARGUMENT`.
///
/// # Safety
///
/// `corpora` is null with a `corpora_len` of 0, or points to `corpora_len`
/// strings, each of which is null with a length of 0 or points to that many
/// readable bytes. `model_path` is null with a `model_path_len` of 0, or
/// points to `model_path_len` readable bytes. `options` is null or points to
/// options. `cancel` is null or a token that was not freed before the call.
/// `out_metrics` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_train_segmentation(
    language: LitseaLanguage,
    corpora: *const LitseaStr,
    corpora_len: usize,
    model_path: *const u8,
    model_path_len: usize,
    options: *const LitseaSegmentationOptions,
    cancel: *const LitseaCancelToken,
    out_metrics: *mut *mut LitseaMulticlassMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let options = unsafe { options.as_ref() }
            .copied()
            .unwrap_or_else(litsea_segmentation_options_default);
        // SAFETY: by the contract of this function.
        let corpora = unsafe { strs_arg("corpora", corpora, corpora_len) }?;
        let files = TrainingFiles {
            language: language_arg(language)?,
            corpora: &corpora,
            format: format_arg(options.format)?,
            // SAFETY: by the contract of this function.
            model: unsafe { path_arg("model_path", model_path, model_path_len) }?,
        };
        let options = SegmentationOptions {
            epochs: options.epochs,
            tag_free: options.tag_free,
            prune: (options.prune != 0).then_some(options.prune),
        };
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        let metrics = litsea_binding_core::train_segmentation(&files, &options, &cancel)?;
        // SAFETY: by the contract of this function.
        if let Some(out) = unsafe { Out::optional(out_metrics) } {
            out.store_object(metrics.into());
        }
        Ok(())
    })
}

/// Trains a model that segments and tags, and writes it to the file
/// `model_path`. Every word of the corpora must have a UPOS tag (`word/NOUN`).
///
/// New metrics of the boundaries are stored in `out_stage1`, and of the tags
/// in `out_stage2`, each of which can be `NULL`. The rest is as for
/// `litsea_train_segmentation`.
///
/// # Safety
///
/// As for `litsea_train_segmentation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_train_pos(
    language: LitseaLanguage,
    corpora: *const LitseaStr,
    corpora_len: usize,
    model_path: *const u8,
    model_path_len: usize,
    options: *const LitseaPosOptions,
    cancel: *const LitseaCancelToken,
    out_stage1: *mut *mut LitseaMulticlassMetrics,
    out_stage2: *mut *mut LitseaMulticlassMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let options =
            unsafe { options.as_ref() }.copied().unwrap_or_else(litsea_pos_options_default);
        // SAFETY: by the contract of this function.
        let corpora = unsafe { strs_arg("corpora", corpora, corpora_len) }?;
        let files = TrainingFiles {
            language: language_arg(language)?,
            corpora: &corpora,
            format: format_arg(options.format)?,
            // SAFETY: by the contract of this function.
            model: unsafe { path_arg("model_path", model_path, model_path_len) }?,
        };
        let options = PosOptions {
            epochs: options.epochs,
            feature_set: feature_set_arg(options.feature_set)?,
            dominance: options.dominance,
        };
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        let metrics = litsea_binding_core::train_pos(&files, &options, &cancel)?;
        for (out, metrics) in [(out_stage1, metrics.stage1), (out_stage2, metrics.stage2)] {
            // SAFETY: by the contract of this function.
            if let Some(out) = unsafe { Out::optional(out) } {
                out.store_object(metrics.into());
            }
        }
        Ok(())
    })
}

/// Trains a segmentation model by boosting (AdaBoost), one feature per round,
/// and writes it to the file `model_path`. It is better than the other
/// training for a model of a few kilobytes.
///
/// `base_model` is a model to go on from, a path or a URI as for
/// `litsea_segmenter_from_uri`, or `NULL` with a `base_model_len` of 0. It must
/// come from this function: any other model, as the bundled ones, gets worse.
///
/// The metrics of the model on the corpora are stored in `out_metrics`, which
/// can be `NULL`. `cancel` is looked at once per round. The rest is as for
/// `litsea_train_segmentation`.
///
/// # Safety
///
/// `base_model` is null with a `base_model_len` of 0, or points to
/// `base_model_len` readable bytes. The rest is as for
/// `litsea_train_segmentation`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_train_adaboost(
    language: LitseaLanguage,
    corpora: *const LitseaStr,
    corpora_len: usize,
    model_path: *const u8,
    model_path_len: usize,
    options: *const LitseaAdaBoostOptions,
    base_model: *const u8,
    base_model_len: usize,
    cancel: *const LitseaCancelToken,
    out_metrics: *mut LitseaBinaryMetrics,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let options = unsafe { options.as_ref() }
            .copied()
            .unwrap_or_else(litsea_adaboost_options_default);
        // SAFETY: by the contract of this function.
        let corpora = unsafe { strs_arg("corpora", corpora, corpora_len) }?;
        let files = TrainingFiles {
            language: language_arg(language)?,
            corpora: &corpora,
            format: format_arg(options.format)?,
            // SAFETY: by the contract of this function.
            model: unsafe { path_arg("model_path", model_path, model_path_len) }?,
        };
        let options = AdaBoostOptions {
            iterations: options.iterations,
            threshold: options.threshold,
            tag_free: options.tag_free,
        };
        let base_model = if base_model.is_null() && base_model_len == 0 {
            None
        } else {
            // SAFETY: by the contract of this function.
            Some(unsafe { text_arg("base_model", base_model, base_model_len) }?)
        };
        // SAFETY: by the contract of this function.
        let cancel = unsafe { cancel_arg(cancel) };
        let metrics = litsea_binding_core::train_adaboost(&files, &options, base_model, &cancel)?;
        // SAFETY: by the contract of this function.
        if let Some(out) = unsafe { Out::optional(out_metrics) } {
            out.store(metrics.into());
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;
    use std::path::Path;

    use tempfile::TempDir;

    use super::*;
    use crate::cancel::{
        litsea_cancel_token_cancel, litsea_cancel_token_free, litsea_cancel_token_new,
    };
    use crate::error::{LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_IO, LITSEA_STATUS_RUNTIME};
    use crate::language::{LITSEA_LANGUAGE_JAPANESE, LITSEA_LANGUAGE_KOREAN};
    use crate::metrics::{
        litsea_multiclass_metrics_classes, litsea_multiclass_metrics_free,
        litsea_multiclass_metrics_scores,
    };
    use crate::test_support::{fails, succeeds, text_of};

    const TAGGED: &str = "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n\
                          隣/NOUN の/ADP 客/NOUN は/ADP よく/ADV 柿/NOUN 食う/VERB 客/NOUN だ/AUX\n";

    /// A directory with a corpus in two files.
    struct Dir {
        dir: TempDir,
        corpora: [String; 2],
    }

    impl Dir {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let (first, second) = TAGGED.split_at(TAGGED.find('\n').unwrap() + 1);
            let corpora = [("1.txt", first), ("2.txt", second)].map(|(name, text)| {
                let path = dir.path().join(name);
                std::fs::write(&path, text).unwrap();
                path.to_str().unwrap().to_string()
            });
            Dir { dir, corpora }
        }

        /// A path in the directory, as text.
        fn file(&self, name: &str) -> String {
            self.dir.path().join(name).to_str().unwrap().to_string()
        }

        /// The model that the library trains on the corpora, as its text.
        fn expected(&self, train: impl FnOnce(&TrainingFiles<'_, String>)) -> String {
            let path = self.file("expected.model");
            train(&TrainingFiles {
                language: litsea::Language::Japanese,
                corpora: &self.corpora,
                format: None,
                model: Path::new(&path),
            });
            std::fs::read_to_string(path).unwrap()
        }
    }

    /// The strings of the paths, which borrow from them.
    fn strs(paths: &[String]) -> Vec<LitseaStr> {
        let str_of = |path: &String| LitseaStr {
            ptr: path.as_ptr(),
            len: path.len(),
        };
        paths.iter().map(str_of).collect()
    }

    /// Calls `litsea_train_segmentation` for Japanese.
    fn segmentation(
        corpora: &[String],
        model: &str,
        options: Option<&LitseaSegmentationOptions>,
        cancel: *const LitseaCancelToken,
        out: *mut *mut LitseaMulticlassMetrics,
        error: *mut *mut LitseaError,
    ) -> LitseaStatus {
        let corpora = strs(corpora);
        // SAFETY: the pointers are those of this function or of the test.
        unsafe {
            litsea_train_segmentation(
                LITSEA_LANGUAGE_JAPANESE,
                corpora.as_ptr(),
                corpora.len(),
                model.as_ptr(),
                model.len(),
                options.map_or(std::ptr::null(), std::ptr::from_ref),
                cancel,
                out,
                error,
            )
        }
    }

    /// The labels of the classes of metrics, which it frees.
    fn labels(metrics: *mut LitseaMulticlassMetrics) -> Vec<String> {
        // SAFETY: the metrics came from a training, and are freed once.
        unsafe {
            assert!(litsea_multiclass_metrics_scores(metrics).num_instances > 0);
            let classes = litsea_multiclass_metrics_classes(metrics);
            let labels = (0..classes.len).map(|at| text_of((*classes.ptr.add(at)).label)).collect();
            litsea_multiclass_metrics_free(metrics);
            labels
        }
    }

    #[test]
    fn numbers_stand_for_feature_sets_and_formats() {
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

        assert_eq!(format_arg(LITSEA_CORPUS_FORMAT_AUTO).unwrap(), None);
        assert_eq!(format_arg(LITSEA_CORPUS_FORMAT_SPACE).unwrap(), Some(CorpusFormat::Space));
        assert_eq!(format_arg(LITSEA_CORPUS_FORMAT_TSV).unwrap(), Some(CorpusFormat::Tsv));
        assert!(format_arg(3).is_err());
    }

    #[test]
    fn a_segmentation_model_is_that_of_the_library() {
        let dir = Dir::new();
        let model = dir.file("out.model");
        let run = |options: Option<&LitseaSegmentationOptions>| {
            let mut metrics = std::ptr::null_mut();
            succeeds(|error| {
                segmentation(&dir.corpora, &model, options, std::ptr::null(), &mut metrics, error)
            });
            assert_eq!(labels(metrics), ["B", "O"]);
            std::fs::read_to_string(&model).unwrap()
        };
        let expected = |options: SegmentationOptions| {
            dir.expected(|files| {
                litsea_binding_core::train_segmentation(files, &options, &Default::default())
                    .unwrap();
            })
        };
        let default = run(None);
        assert_eq!(default, expected(SegmentationOptions::default()));
        assert_eq!(run(Some(&litsea_segmentation_options_default())), default);
        let options = LitseaSegmentationOptions {
            epochs: 3,
            prune: 20,
            tag_free: true,
            format: LITSEA_CORPUS_FORMAT_SPACE,
        };
        let changed = SegmentationOptions {
            epochs: 3,
            prune: Some(20),
            tag_free: true,
        };
        assert_eq!(run(Some(&options)), expected(changed));
    }

    #[test]
    fn a_pos_model_is_that_of_the_library() {
        let dir = Dir::new();
        let model = dir.file("out.model");
        let corpora = strs(&dir.corpora);
        let run = |options: *const LitseaPosOptions| {
            let (mut stage1, mut stage2) = (std::ptr::null_mut(), std::ptr::null_mut());
            // SAFETY: the pointers are those of this test.
            succeeds(|error| unsafe {
                litsea_train_pos(
                    LITSEA_LANGUAGE_JAPANESE,
                    corpora.as_ptr(),
                    corpora.len(),
                    model.as_ptr(),
                    model.len(),
                    options,
                    std::ptr::null(),
                    &mut stage1,
                    &mut stage2,
                    error,
                )
            });
            assert_eq!(labels(stage1), ["B", "O"]);
            assert!(labels(stage2).contains(&"NOUN".to_string()));
            std::fs::read_to_string(&model).unwrap()
        };
        let expected = |options: PosOptions| {
            dir.expected(|files| {
                litsea_binding_core::train_pos(files, &options, &Default::default()).unwrap();
            })
        };
        let default = run(std::ptr::null());
        assert_eq!(default, expected(PosOptions::default()));
        assert_eq!(run(&litsea_pos_options_default()), default);
        let options = LitseaPosOptions {
            epochs: 3,
            dominance: 0.8,
            feature_set: LITSEA_FEATURE_SET_FULL,
            format: LITSEA_CORPUS_FORMAT_AUTO,
        };
        let changed = PosOptions {
            epochs: 3,
            dominance: 0.8,
            feature_set: TwoStageFeatureSet::Full,
        };
        assert_eq!(run(&options), expected(changed));
    }

    #[test]
    fn a_boosted_model_is_that_of_the_library() {
        let dir = Dir::new();
        let model = dir.file("out.model");
        let corpora = strs(&dir.corpora);
        let run = |options: *const LitseaAdaBoostOptions, base: Option<&str>| {
            let (base, base_len) = base.map_or((std::ptr::null(), 0), |b| (b.as_ptr(), b.len()));
            let mut metrics = std::mem::MaybeUninit::<LitseaBinaryMetrics>::uninit();
            // SAFETY: the pointers are those of this test, and a training
            // that succeeds stores its metrics.
            let metrics = unsafe {
                succeeds(|error| {
                    litsea_train_adaboost(
                        LITSEA_LANGUAGE_JAPANESE,
                        corpora.as_ptr(),
                        corpora.len(),
                        model.as_ptr(),
                        model.len(),
                        options,
                        base,
                        base_len,
                        std::ptr::null(),
                        metrics.as_mut_ptr(),
                        error,
                    )
                });
                metrics.assume_init()
            };
            assert!(metrics.accuracy > 50.0, "{metrics:?}");
            std::fs::read_to_string(&model).unwrap()
        };
        let expected = |options: AdaBoostOptions, base: Option<&str>| {
            dir.expected(|files| {
                let cancel = Default::default();
                litsea_binding_core::train_adaboost(files, &options, base, &cancel).unwrap();
            })
        };
        let default = run(std::ptr::null(), None);
        assert_eq!(default, expected(AdaBoostOptions::default(), None));
        assert_eq!(run(&litsea_adaboost_options_default(), None), default);
        // A higher threshold ends the training before the last iteration.
        let sooner = LitseaAdaBoostOptions {
            threshold: 0.2,
            ..litsea_adaboost_options_default()
        };
        let changed = AdaBoostOptions {
            threshold: 0.2,
            ..Default::default()
        };
        let sooner = run(&sooner, None);
        assert_ne!(sooner, default);
        assert_eq!(sooner, expected(changed, None));
        let options = LitseaAdaBoostOptions {
            iterations: 3,
            threshold: 0.1,
            format: LITSEA_CORPUS_FORMAT_AUTO,
            tag_free: true,
        };
        let changed = AdaBoostOptions {
            iterations: 3,
            threshold: 0.1,
            tag_free: true,
        };
        let three = run(&options, None);
        assert_eq!(three, expected(changed.clone(), None));
        let base = dir.file("base.model");
        std::fs::write(&base, &three).unwrap();
        let further = run(&options, Some(&base));
        assert_ne!(further, three);
        assert_eq!(further, expected(changed, Some(&base)));

        // Only null is no model: an empty name is one that is not there.
        // SAFETY: the pointers are those of this test.
        fails(LITSEA_STATUS_IO, |error| unsafe {
            litsea_train_adaboost(
                LITSEA_LANGUAGE_JAPANESE,
                corpora.as_ptr(),
                corpora.len(),
                model.as_ptr(),
                model.len(),
                &options,
                "".as_ptr(),
                0,
                std::ptr::null(),
                std::ptr::null_mut(),
                error,
            )
        });
        assert_eq!(std::fs::read_to_string(&model).unwrap(), further);
    }

    #[test]
    fn a_training_stops_when_it_is_cancelled() {
        let dir = Dir::new();
        let model = dir.file("out.model");
        // So many epochs that the test would not end without the token.
        let options = LitseaSegmentationOptions {
            epochs: 1_000_000_000,
            ..litsea_segmentation_options_default()
        };
        // SAFETY: the pointers are those of this test, and the token is freed
        // once.
        unsafe {
            let mut token = std::ptr::null_mut();
            succeeds(|error| litsea_cancel_token_new(&mut token, error));
            let shared = token as usize;
            let canceller = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(1));
                litsea_cancel_token_cancel(shared as *const LitseaCancelToken);
            });
            let none = std::ptr::null_mut();
            succeeds(|error| {
                segmentation(&dir.corpora, &model, Some(&options), token, none, error)
            });
            canceller.join().unwrap();
            let written = std::fs::read_to_string(&model).unwrap();
            // Cancelled before it starts, it learns nothing.
            fails(LITSEA_STATUS_RUNTIME, |error| {
                segmentation(&dir.corpora, &model, None, token, none, error)
            });
            assert_eq!(std::fs::read_to_string(&model).unwrap(), written);
            litsea_cancel_token_free(token);
        }
    }

    #[test]
    fn arguments_are_checked() {
        let dir = Dir::new();
        let model = dir.file("out.model");
        let run = |corpora: &[String], model: &str, options: LitseaSegmentationOptions, error| {
            let none = std::ptr::null_mut();
            segmentation(corpora, model, Some(&options), std::ptr::null(), none, error)
        };
        let default = litsea_segmentation_options_default();
        let missing = [dir.file("none.txt")];
        let message = fails(LITSEA_STATUS_IO, |error| run(&missing, &model, default, error));
        assert!(message.contains("none.txt"), "{message}");
        let bad_format = LitseaSegmentationOptions {
            format: 9,
            ..default
        };
        let no_epoch = LitseaSegmentationOptions {
            epochs: 0,
            ..default
        };
        for (corpora, model, options) in [
            (&[][..], &model, default),
            (&dir.corpora, &dir.corpora[0], default),
            (&dir.corpora, &model, bad_format),
            (&dir.corpora, &model, no_epoch),
        ] {
            let invalid = LITSEA_STATUS_INVALID_ARGUMENT;
            fails(invalid, |error| run(corpora, model, options, error));
        }
        let corpora = strs(&dir.corpora);
        // SAFETY: the pointers are those of this test, or null.
        let message = unsafe {
            fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_train_segmentation(
                    LITSEA_LANGUAGE_KOREAN,
                    std::ptr::null(),
                    2,
                    model.as_ptr(),
                    model.len(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    error,
                )
            });
            fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_train_segmentation(
                    0,
                    corpora.as_ptr(),
                    corpora.len(),
                    model.as_ptr(),
                    model.len(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    error,
                )
            })
        };
        assert!(message.contains("language"), "{message}");
        assert!(!Path::new(&model).exists());
    }
}
