//! What a training measures.

use std::collections::BTreeSet;

use litsea::{BinaryMetrics, MulticlassMetrics};

use crate::LitseaStr;
use crate::handle::free;

/// How well a segmentation model fits its training data: each instance is a
/// place in the corpus, and a positive is a boundary.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaBinaryMetrics {
    /// The share of right predictions, in percent.
    pub accuracy: f64,
    /// The share of right ones among the predicted boundaries, in percent.
    pub precision: f64,
    /// The share of the boundaries that were predicted, in percent.
    pub recall: f64,
    /// The number of instances.
    pub num_instances: usize,
    /// The number of boundaries that were predicted.
    pub true_positives: usize,
    /// The number of predicted boundaries that are none.
    pub false_positives: usize,
    /// The number of boundaries that were not predicted.
    pub false_negatives: usize,
    /// The number of places without a boundary that were predicted so.
    pub true_negatives: usize,
}

impl From<BinaryMetrics> for LitseaBinaryMetrics {
    /// Copies the metrics of a training.
    ///
    /// # Arguments
    ///
    /// * `metrics` - The metrics.
    ///
    /// # Returns
    ///
    /// The same numbers.
    fn from(metrics: BinaryMetrics) -> Self {
        Self {
            accuracy: metrics.accuracy,
            precision: metrics.precision,
            recall: metrics.recall,
            num_instances: metrics.num_instances,
            true_positives: metrics.true_positives,
            false_positives: metrics.false_positives,
            false_negatives: metrics.false_negatives,
            true_negatives: metrics.true_negatives,
        }
    }
}

/// The numbers of a training with several classes as a whole.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaMulticlassScores {
    /// The share of right predictions, in percent.
    pub accuracy: f64,
    /// The mean of the precisions of the classes, in percent.
    pub macro_precision: f64,
    /// The mean of the recalls of the classes, in percent.
    pub macro_recall: f64,
    /// The number of instances.
    pub num_instances: usize,
}

impl LitseaMulticlassScores {
    /// The value that stands for no metrics.
    const NONE: Self = Self {
        accuracy: 0.0,
        macro_precision: 0.0,
        macro_recall: 0.0,
        num_instances: 0,
    };
}

/// The numbers of one class.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaClassCount {
    /// The label of the class. It is valid until the metrics are freed.
    pub label: LitseaStr,
    /// The number of instances of the class that were predicted as it.
    pub correct: usize,
    /// The number of instances that were predicted as the class.
    pub predicted: usize,
    /// The number of instances of the class.
    pub gold: usize,
}

/// The numbers of the classes: `len` of them at `ptr`, in the order of their
/// labels. They are valid until the metrics are freed. `ptr` is null, with a
/// `len` of 0, when there is none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaClassCounts {
    /// The first class, or null when there is none.
    pub ptr: *const LitseaClassCount,
    /// The number of classes.
    pub len: usize,
}

impl LitseaClassCounts {
    /// The value that stands for no classes.
    const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
    };
}

// The layout is part of the binary interface: a change here goes with a new
// LITSEA_ABI_VERSION. The C tests assert the same sizes and offsets.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    size_of::<LitseaBinaryMetrics>() == 64
        && size_of::<LitseaMulticlassScores>() == 32
        && size_of::<LitseaClassCount>() == 40
        && size_of::<LitseaClassCounts>() == 16
);

/// How well a model with several classes fits its training data. Freed with
/// `litsea_multiclass_metrics_free`.
#[derive(Debug)]
pub struct LitseaMulticlassMetrics {
    /// The numbers as a whole.
    scores: LitseaMulticlassScores,
    /// The labels, which those of `classes` point into. Nothing changes them
    /// once the classes are made.
    _labels: Vec<String>,
    /// The numbers of each class, in the order of the labels.
    classes: Vec<LitseaClassCount>,
}

// SAFETY: the pointers in `classes` point into `_labels`, which the metrics
// own and nothing writes, so they can move between threads and be read by
// several.
unsafe impl Send for LitseaMulticlassMetrics {}
// SAFETY: as above.
unsafe impl Sync for LitseaMulticlassMetrics {}

impl From<MulticlassMetrics> for LitseaMulticlassMetrics {
    /// Copies the metrics of a training.
    ///
    /// # Arguments
    ///
    /// * `metrics` - The metrics.
    ///
    /// # Returns
    ///
    /// The same numbers, with 0 for a class a map does not have.
    fn from(metrics: MulticlassMetrics) -> Self {
        let maps = [
            &metrics.correct_per_class,
            &metrics.predicted_per_class,
            &metrics.gold_per_class,
        ];
        let labels: BTreeSet<&String> = maps.iter().flat_map(|map| map.keys()).collect();
        let labels: Vec<String> = labels.into_iter().cloned().collect();
        let classes = labels
            .iter()
            .map(|label| {
                let [correct, predicted, gold] =
                    maps.map(|map| map.get(label).copied().unwrap_or(0));
                LitseaClassCount {
                    label: LitseaStr::borrow(label),
                    correct,
                    predicted,
                    gold,
                }
            })
            .collect();
        Self {
            scores: LitseaMulticlassScores {
                accuracy: metrics.accuracy,
                macro_precision: metrics.macro_precision,
                macro_recall: metrics.macro_recall,
                num_instances: metrics.num_instances,
            },
            _labels: labels,
            classes,
        }
    }
}

/// Frees metrics, and with them their classes and labels. Null does nothing.
///
/// # Safety
///
/// `metrics` is null or metrics that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_multiclass_metrics_free(metrics: *mut LitseaMulticlassMetrics) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(metrics) };
    })
}

/// The numbers of the training as a whole. Zeros for null.
///
/// # Safety
///
/// `metrics` is null or metrics that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_multiclass_metrics_scores(
    metrics: *const LitseaMulticlassMetrics,
) -> LitseaMulticlassScores {
    guard_or!(LitseaMulticlassScores::NONE, {
        // SAFETY: by the contract of this function.
        unsafe { metrics.as_ref() }.map_or(LitseaMulticlassScores::NONE, |metrics| metrics.scores)
    })
}

/// The numbers of each class. They are valid until the metrics are freed. None
/// for null.
///
/// # Safety
///
/// `metrics` is null or metrics that were not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_multiclass_metrics_classes(
    metrics: *const LitseaMulticlassMetrics,
) -> LitseaClassCounts {
    guard_or!(LitseaClassCounts::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { metrics.as_ref() } {
            Some(metrics) if !metrics.classes.is_empty() => LitseaClassCounts {
                ptr: metrics.classes.as_ptr(),
                len: metrics.classes.len(),
            },
            _ => LitseaClassCounts::NONE,
        }
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::test_support::text_of;

    #[test]
    fn the_classes_are_those_of_the_three_maps_in_the_order_of_their_labels() {
        let map = |pairs: &[(&str, usize)]| -> HashMap<String, usize> {
            pairs.iter().map(|(label, count)| (label.to_string(), *count)).collect()
        };
        let metrics = Box::into_raw(Box::new(LitseaMulticlassMetrics::from(MulticlassMetrics {
            accuracy: 50.0,
            macro_precision: 40.0,
            macro_recall: 30.0,
            num_instances: 6,
            correct_per_class: map(&[("NOUN", 3)]),
            predicted_per_class: map(&[("NOUN", 4), ("ADP", 2)]),
            gold_per_class: map(&[("NOUN", 5), ("VERB", 1)]),
        })));
        // SAFETY: `metrics` is live, and freed once at the end.
        unsafe {
            let scores = litsea_multiclass_metrics_scores(metrics);
            assert_eq!(
                (scores.accuracy, scores.macro_precision, scores.macro_recall),
                (50.0, 40.0, 30.0)
            );
            assert_eq!(scores.num_instances, 6);
            let classes = litsea_multiclass_metrics_classes(metrics);
            let read: Vec<_> = (0..classes.len)
                .map(|index| {
                    let class = *classes.ptr.add(index);
                    (text_of(class.label), class.correct, class.predicted, class.gold)
                })
                .collect();
            assert_eq!(
                read,
                [
                    ("ADP".to_string(), 0, 2, 0),
                    ("NOUN".to_string(), 3, 4, 5),
                    ("VERB".to_string(), 0, 0, 1),
                ]
            );
            litsea_multiclass_metrics_free(metrics);
        }
    }

    #[test]
    fn null_is_no_metrics() {
        // SAFETY: null is allowed by each function.
        unsafe {
            assert_eq!(litsea_multiclass_metrics_scores(std::ptr::null()).num_instances, 0);
            assert!(litsea_multiclass_metrics_classes(std::ptr::null()).ptr.is_null());
            litsea_multiclass_metrics_free(std::ptr::null_mut());
        }
    }
}
