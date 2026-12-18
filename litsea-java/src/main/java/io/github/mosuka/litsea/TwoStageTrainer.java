package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * Trains a two-stage model, which segments and tags, from the features of {@link
 * FeatureExtractor#extractTwoStage}: the model of {@code litsea train --pos}.
 *
 * <p>A trainer trains once: {@link #isAvailable()} is false after a training. The calls on one
 * trainer take turns. {@link #close} frees the trainer, now or when the call that is running
 * returns. A trainer that is not closed is freed when it is no longer reachable.
 */
public final class TwoStageTrainer implements AutoCloseable {
  /** The dominance of {@code litsea train --pos}. */
  public static final double DEFAULT_DOMINANCE = 0.99;

  private final TrainerHandle handle;

  /**
   * A trainer that reads the three features files of a prefix, with the default dominance.
   *
   * @param epochs the number of passes over the features of each stage
   * @param prefix the prefix of the features
   * @throws NullPointerException {@code prefix} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws LitseaException the features cannot be read, or {@code epochs} is negative ({@link
   *     LitseaException.Kind#INVALID_ARGUMENT})
   */
  public TwoStageTrainer(int epochs, Path prefix) {
    this(epochs, DEFAULT_DOMINANCE, prefix);
  }

  /**
   * A trainer that reads the three features files of a prefix.
   *
   * @param epochs the number of passes over the features of each stage
   * @param dominance the share of its tags at which a word of the lexicon always gets its most
   *     frequent tag, above 0.5 and at most 1
   * @param prefix the prefix of the features
   * @throws NullPointerException {@code prefix} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws LitseaException the features cannot be read, or {@code epochs} or {@code dominance} is
   *     out of range ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public TwoStageTrainer(int epochs, double dominance, Path prefix) {
    Objects.requireNonNull(prefix, "prefix");
    byte[] path = Utf8.encode(prefix.toString(), "The prefix of the features");
    this.handle =
        new TrainerHandle(this, Native.twoStageNew(epochs, dominance, path), Native::twoStageFree);
  }

  /**
   * Whether the trainer can train: it trains once.
   *
   * @return whether {@link #train} can be called
   * @throws IllegalStateException the trainer is closed
   */
  public boolean isAvailable() {
    return handle.call(Native::twoStageAvailable);
  }

  /**
   * Trains, and writes the model.
   *
   * @param model the path of the model to write
   * @return the metrics of both stages
   * @throws NullPointerException {@code model} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws IllegalStateException the trainer is closed
   * @throws LitseaException the trainer has trained already ({@link
   *     LitseaException.Kind#INVALID_ARGUMENT}), or the model cannot be written
   */
  public TwoStageMetrics train(Path model) {
    return train(model, null);
  }

  /**
   * Trains, and writes the model; {@code cancel} stops the training early.
   *
   * @param model the path of the model to write
   * @param cancel the token that stops the training, or null for none
   * @return the metrics of both stages
   * @throws NullPointerException {@code model} is null
   * @throws IllegalArgumentException the path has a lone surrogate
   * @throws IllegalStateException the trainer or the token is closed
   * @throws LitseaException as {@link #train(Path)}
   */
  public TwoStageMetrics train(Path model, @Nullable CancelToken cancel) {
    Objects.requireNonNull(model, "model");
    byte[] path = Utf8.encode(model.toString(), "The path of the model");
    return MetricsReader.twoStage(
        handle.train(cancel, (trainer, token) -> Native.twoStageTrain(trainer, token, path)));
  }

  /** Frees the trainer, now or when the call that is running returns. */
  @Override
  public void close() {
    handle.close();
  }
}
