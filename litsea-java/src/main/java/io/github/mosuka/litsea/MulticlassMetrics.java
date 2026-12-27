package io.github.mosuka.litsea;

import java.util.Map;

/**
 * How well a model of {@link Trainer#trainSegmentation}, or one stage of a model of {@link
 * Trainer#trainPos}, fits its corpora, with the counts of each class (a label of the model).
 *
 * @param accuracy the accuracy, as a percentage
 * @param macroPrecision the precision averaged over the classes, as a percentage
 * @param macroRecall the recall averaged over the classes, as a percentage
 * @param numInstances the number of instances
 * @param correctPerClass the right predictions of each class
 * @param predictedPerClass the predictions of each class
 * @param goldPerClass the instances of each class in the data
 */
public record MulticlassMetrics(
    double accuracy,
    double macroPrecision,
    double macroRecall,
    long numInstances,
    Map<String, Long> correctPerClass,
    Map<String, Long> predictedPerClass,
    Map<String, Long> goldPerClass) {
  /** Metrics, with unmodifiable copies of the maps. */
  public MulticlassMetrics {
    correctPerClass = Map.copyOf(correctPerClass);
    predictedPerClass = Map.copyOf(predictedPerClass);
    goldPerClass = Map.copyOf(goldPerClass);
  }
}
