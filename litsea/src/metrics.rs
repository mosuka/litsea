//! Metrics of a training: how well what was learned fits its corpus.

use std::collections::HashMap;

/// How well AdaBoost separates the boundaries of its corpus
/// ([`train::adaboost`](crate::train::adaboost)).
#[derive(Debug, Clone)]
pub struct BinaryMetrics {
    /// Accuracy in percentage (%)
    pub accuracy: f64,
    /// Precision in percentage (%)
    pub precision: f64,
    /// Recall in percentage (%)
    pub recall: f64,
    /// Number of instances in the dataset
    pub num_instances: usize,
    /// True Positives count
    pub true_positives: usize,
    /// False Positives count
    pub false_positives: usize,
    /// False Negatives count
    pub false_negatives: usize,
    /// True Negatives count
    pub true_negatives: usize,
}

/// How well an averaged perceptron classifies the instances of its corpus
/// ([`train::segmentation`](crate::train::segmentation) and
/// [`train::pos`](crate::train::pos)), using macro averages.
///
/// Also used for the two-class boundary case: [`TwoStageMetrics`]'s
/// `stage1`/`stage2` fields are both `MulticlassMetrics`, including stage 1
/// (the `B`/`O` boundary classifier), which is binary classification
/// measured with this nominally-multiclass type.
#[derive(Debug, Clone)]
pub struct MulticlassMetrics {
    /// Accuracy in percentage (%)
    pub accuracy: f64,
    /// Macro-averaged precision in percentage (%)
    pub macro_precision: f64,
    /// Macro-averaged recall in percentage (%)
    pub macro_recall: f64,
    /// Number of instances in the dataset
    pub num_instances: usize,
    /// Correct predictions per class
    pub correct_per_class: HashMap<String, usize>,
    /// Predicted count per class
    pub predicted_per_class: HashMap<String, usize>,
    /// Gold (true) label count per class
    pub gold_per_class: HashMap<String, usize>,
}

/// Metrics of a two-stage model on its training data: one
/// [`MulticlassMetrics`] per stage (stage 1 measured over its 2 boundary
/// classes, stage 2 over the UPOS tags).
#[derive(Debug, Clone)]
pub struct TwoStageMetrics {
    /// Metrics of the stage-1 boundary classifier.
    pub stage1: MulticlassMetrics,
    /// Metrics of the stage-2 word-level tagger.
    pub stage2: MulticlassMetrics,
}
