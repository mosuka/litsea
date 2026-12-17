package litsea

// #include "litsea.h"
import "C"

import "unsafe"

// BinaryMetrics is how well a segmentation model fits its training data: each
// instance is a place in the corpus, and a positive is a boundary.
type BinaryMetrics struct {
	// Accuracy is the share of right predictions, in percent.
	Accuracy float64
	// Precision is the share of right ones among the predicted
	// boundaries, in percent.
	Precision float64
	// Recall is the share of the boundaries that were predicted, in
	// percent.
	Recall float64
	// NumInstances is the number of instances: the sum of the four counts
	// below.
	NumInstances   int
	TruePositives  int
	FalsePositives int
	FalseNegatives int
	TrueNegatives  int
}

// MulticlassMetrics is how well a model with several classes fits its
// training data.
type MulticlassMetrics struct {
	// Accuracy is the share of right predictions, in percent.
	Accuracy float64
	// MacroPrecision is the mean of the precisions of the classes, in
	// percent.
	MacroPrecision float64
	// MacroRecall is the mean of the recalls of the classes, in percent.
	MacroRecall float64
	// NumInstances is the number of instances.
	NumInstances int
	// Classes are the numbers of each class, in the order of their labels.
	Classes []ClassCount
}

// ClassCount is the numbers of one class.
type ClassCount struct {
	// Label is the label of the class.
	Label string
	// Correct is the number of instances of the class that were predicted
	// as it.
	Correct int
	// Predicted is the number of instances that were predicted as the
	// class.
	Predicted int
	// Gold is the number of instances of the class.
	Gold int
}

// TwoStageMetrics is how well the two stages of a model fit their training
// data.
type TwoStageMetrics struct {
	// Segmentation is the metrics of the first stage, whose classes are
	// "B", a place where a word begins, and "O", any other place.
	Segmentation MulticlassMetrics
	// Tagging is the metrics of the second stage, whose classes are the
	// tags.
	Tagging MulticlassMetrics
}

// binaryMetricsOf makes the metrics the library stored into a Go value.
func binaryMetricsOf(m C.LitseaBinaryMetrics) *BinaryMetrics {
	return &BinaryMetrics{
		Accuracy:       float64(m.accuracy),
		Precision:      float64(m.precision),
		Recall:         float64(m.recall),
		NumInstances:   int(m.num_instances),
		TruePositives:  int(m.true_positives),
		FalsePositives: int(m.false_positives),
		FalseNegatives: int(m.false_negatives),
		TrueNegatives:  int(m.true_negatives),
	}
}

// takeMulticlassMetrics makes metrics of the library into a Go value, and
// frees them.
func takeMulticlassMetrics(metrics *C.LitseaMulticlassMetrics) MulticlassMetrics {
	defer C.litsea_multiclass_metrics_free(metrics)
	scores := C.litsea_multiclass_metrics_scores(metrics)
	counts := C.litsea_multiclass_metrics_classes(metrics)
	out := MulticlassMetrics{
		Accuracy:       float64(scores.accuracy),
		MacroPrecision: float64(scores.macro_precision),
		MacroRecall:    float64(scores.macro_recall),
		NumInstances:   int(scores.num_instances),
		Classes:        make([]ClassCount, int(counts.len)),
	}
	for i, count := range unsafe.Slice(counts.ptr, len(out.Classes)) {
		out.Classes[i] = ClassCount{
			Label:     goString(count.label),
			Correct:   int(count.correct),
			Predicted: int(count.predicted),
			Gold:      int(count.gold),
		}
	}
	return out
}
