package io.github.mosuka.litsea;

/**
 * How well a model of {@link Trainer#trainAdaBoost} fits its corpora, whose instances are the
 * positions of the characters, each a word boundary or not.
 *
 * @param accuracy the accuracy, as a percentage
 * @param precision the precision, as a percentage
 * @param recall the recall, as a percentage
 * @param numInstances the number of instances
 * @param truePositives the number of true positives
 * @param falsePositives the number of false positives
 * @param falseNegatives the number of false negatives
 * @param trueNegatives the number of true negatives
 */
public record BinaryMetrics(
    double accuracy,
    double precision,
    double recall,
    long numInstances,
    long truePositives,
    long falsePositives,
    long falseNegatives,
    long trueNegatives) {}
