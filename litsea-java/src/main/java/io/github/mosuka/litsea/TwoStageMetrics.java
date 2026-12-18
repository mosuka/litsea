package io.github.mosuka.litsea;

import java.util.Objects;

/**
 * The metrics of a training of {@link TwoStageTrainer}: those of each stage.
 *
 * @param segmentation the metrics of the first stage, which finds the boundaries of the words
 * @param tagging the metrics of the second stage, which tags the words
 */
public record TwoStageMetrics(MulticlassMetrics segmentation, MulticlassMetrics tagging) {
  /** Metrics of the two stages. */
  public TwoStageMetrics {
    Objects.requireNonNull(segmentation, "segmentation");
    Objects.requireNonNull(tagging, "tagging");
  }
}
