package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * Trains a segmentation model with AdaBoost, from the features of {@link FeatureExtractor#extract}:
 * the model of {@code litsea train --adaboost}.
 *
 * <p>The calls on one trainer take turns. {@link #close} frees the trainer, now or when the call
 * that is running returns. A trainer that is not closed is freed when it is no longer reachable.
 */
public final class Trainer implements AutoCloseable {
  private final TrainerHandle handle;

  /**
   * A trainer that reads a features file.
   *
   * @param threshold the training stops when the error rate of the best weak classifier of a round
   *     is within this of 0.5 ({@code litsea train --adaboost} uses 0.01)
   * @param iterations the most rounds of boosting ({@code litsea train --adaboost} uses 100)
   * @param features the path of the features
   * @throws NullPointerException {@code features} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws LitseaException the features cannot be read, or {@code iterations} is negative ({@link
   *     LitseaException.Kind#INVALID_ARGUMENT})
   */
  public Trainer(double threshold, int iterations, Path features) {
    Objects.requireNonNull(features, "features");
    byte[] path = Utf8.encode(features.toString(), "The path of the features");
    this.handle =
        new TrainerHandle(
            this, Native.trainerNew(threshold, iterations, path), Native::trainerFree);
  }

  /**
   * Starts from a model instead of from nothing: a path, {@code file://} followed by a path, or an
   * {@code http(s)://} URL, which is fetched before this method returns. The Android library
   * fetches no URL, and throws a {@link LitseaException} of the kind {@link
   * LitseaException.Kind#UNSUPPORTED}.
   *
   * @param uri the URI of the model
   * @throws NullPointerException {@code uri} is null
   * @throws IllegalArgumentException {@code uri} has a lone surrogate
   * @throws IllegalStateException the trainer is closed
   * @throws LitseaException the model cannot be fetched or read
   */
  public void loadModel(String uri) {
    Objects.requireNonNull(uri, "uri");
    byte[] bytes = Utf8.encode(uri, "The URI of the model");
    handle.call(address -> {
      Native.trainerLoadModel(address, bytes);
      return null;
    });
  }

  /**
   * Trains, and writes the model.
   *
   * @param model the path of the model to write
   * @return the metrics of the training
   * @throws NullPointerException {@code model} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws IllegalStateException the trainer is closed
   * @throws LitseaException the model cannot be written
   */
  public BinaryMetrics train(Path model) {
    return train(model, null);
  }

  /**
   * Trains, and writes the model; {@code cancel} stops the training early, and the model learned so
   * far is written.
   *
   * @param model the path of the model to write
   * @param cancel the token that stops the training, or null for none
   * @return the metrics of the training
   * @throws NullPointerException {@code model} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws IllegalStateException the trainer or the token is closed
   * @throws LitseaException the model cannot be written
   */
  public BinaryMetrics train(Path model, @Nullable CancelToken cancel) {
    Objects.requireNonNull(model, "model");
    byte[] path = Utf8.encode(model.toString(), "The path of the model");
    return MetricsReader.binary(
        handle.train(cancel, (trainer, token) -> Native.trainerTrain(trainer, token, path)));
  }

  /** Frees the trainer, now or when the call that is running returns. */
  @Override
  public void close() {
    handle.close();
  }
}
