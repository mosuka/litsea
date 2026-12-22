package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * Trains a model with an averaged perceptron, from the features of {@link
 * FeatureExtractor#extract}.
 *
 * <p>The calls on one trainer take turns. {@link #close} frees the trainer, now or when the call
 * that is running returns. A trainer that is not closed is freed when it is no longer reachable.
 */
public final class PerceptronTrainer implements AutoCloseable {
  private final TrainerHandle handle;

  /**
   * A trainer that reads a features file.
   *
   * @param epochs the number of passes over the features
   * @param features the path of the features
   * @throws NullPointerException {@code features} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws LitseaException the features cannot be read, or {@code epochs} is negative ({@link
   *     LitseaException.Kind#INVALID_ARGUMENT})
   */
  public PerceptronTrainer(int epochs, Path features) {
    Objects.requireNonNull(features, "features");
    byte[] path = Utf8.encode(features.toString(), "The path of the features");
    this.handle =
        new TrainerHandle(this, Native.perceptronNew(epochs, path), Native::perceptronFree);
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
      Native.perceptronLoadModel(address, bytes);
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
  public MulticlassMetrics train(Path model) {
    return train(model, null);
  }

  /**
   * Trains, and writes the model; {@code cancel} stops the training early.
   *
   * @param model the path of the model to write
   * @param cancel the token that stops the training, or null for none
   * @return the metrics of the training
   * @throws NullPointerException {@code model} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws IllegalStateException the trainer or the token is closed
   * @throws LitseaException the model cannot be written
   */
  public MulticlassMetrics train(Path model, @Nullable CancelToken cancel) {
    Objects.requireNonNull(model, "model");
    byte[] path = Utf8.encode(model.toString(), "The path of the model");
    return MetricsReader.multiclass(
        handle.train(cancel, (trainer, token) -> Native.perceptronTrain(trainer, token, path)));
  }

  /** Frees the trainer, now or when the call that is running returns. */
  @Override
  public void close() {
    handle.close();
  }

  /** The handle, for the tests. */
  TrainerHandle handle() {
    return handle;
  }
}
