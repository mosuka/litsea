package io.github.mosuka.litsea;

import java.util.Map;

/**
 * The metrics of a training of {@link PerceptronTrainer}, or of one stage of {@link
 * TwoStageTrainer}, on its training data, with the counts of each class (a label of the model).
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
