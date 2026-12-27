package io.github.mosuka.litsea;

import java.util.Objects;
import java.util.Optional;
import org.jspecify.annotations.Nullable;

/**
 * The options of {@link Trainer#trainAdaBoost}: when to stop, and the model to go on from.
 * Immutable; {@link #builder()} makes one.
 *
 * <pre>{@code
 * AdaBoostTrainingOptions options = AdaBoostTrainingOptions.builder().iterations(1000).build();
 * }</pre>
 *
 * <p>The library checks the values when the training starts.
 */
public final class AdaBoostTrainingOptions {
  private static final AdaBoostTrainingOptions DEFAULTS = builder().build();

  private final int iterations;
  private final double threshold;
  private final boolean tagFree;
  private final @Nullable String baseModel;
  private final CorpusFormat format;

  private AdaBoostTrainingOptions(Builder builder) {
    this.iterations = builder.iterations;
    this.threshold = builder.threshold;
    this.tagFree = builder.tagFree;
    this.baseModel = builder.baseModel;
    this.format = builder.format;
  }

  /**
   * The defaults, which are those of {@code litsea train}.
   *
   * @return the options
   */
  public static AdaBoostTrainingOptions defaults() {
    return DEFAULTS;
  }

  /**
   * A builder of options, with the defaults.
   *
   * @return the builder
   */
  public static Builder builder() {
    return new Builder();
  }

  /**
   * The largest number of rounds, each of which adds a feature.
   *
   * @return the number of rounds, 100 by default
   */
  public int iterations() {
    return iterations;
  }

  /**
   * How much better than chance a feature has to be for the training to go on.
   *
   * @return the threshold, 0.01 by default
   */
  public double threshold() {
    return threshold;
  }

  /**
   * Whether the features that read the boundaries decided before are left out.
   *
   * @return whether they are left out, false by default
   */
  public boolean tagFree() {
    return tagFree;
  }

  /**
   * The model the training goes on from.
   *
   * @return its path or URL, or empty, the default, for a training that starts from nothing
   */
  public Optional<String> baseModel() {
    return Optional.ofNullable(baseModel);
  }

  /**
   * How the corpora are written.
   *
   * @return the format, {@link CorpusFormat#AUTO} by default
   */
  public CorpusFormat format() {
    return format;
  }

  /** A builder of {@link AdaBoostTrainingOptions}. */
  public static final class Builder {
    private int iterations = 100;
    private double threshold = 0.01;
    private boolean tagFree = false;
    private @Nullable String baseModel;
    private CorpusFormat format = CorpusFormat.AUTO;

    private Builder() {}

    /**
     * The largest number of rounds, each of which adds a feature.
     *
     * @param iterations the number of rounds
     * @return this builder
     */
    public Builder iterations(int iterations) {
      this.iterations = iterations;
      return this;
    }

    /**
     * How much better than chance a feature has to be for the training to go on.
     *
     * @param threshold the threshold
     * @return this builder
     */
    public Builder threshold(double threshold) {
      this.threshold = threshold;
      return this;
    }

    /**
     * Whether to leave out the features that read the boundaries decided before. The model is then
     * faster, and for a language written with spaces about as good.
     *
     * @param tagFree whether to leave them out
     * @return this builder
     */
    public Builder tagFree(boolean tagFree) {
      this.tagFree = tagFree;
      return this;
    }

    /**
     * The model to go on from: a path, {@code file://} followed by a path, or an {@code http(s)://}
     * URL, which is fetched when the training starts. The Android library fetches no URL.
     *
     * @param baseModel the path or the URL of the model
     * @return this builder
     * @throws NullPointerException {@code baseModel} is null
     */
    public Builder baseModel(String baseModel) {
      this.baseModel = Objects.requireNonNull(baseModel, "baseModel");
      return this;
    }

    /**
     * How the corpora are written.
     *
     * @param format the format
     * @return this builder
     * @throws NullPointerException {@code format} is null
     */
    public Builder format(CorpusFormat format) {
      this.format = Objects.requireNonNull(format, "format");
      return this;
    }

    /**
     * The options.
     *
     * @return the options
     */
    public AdaBoostTrainingOptions build() {
      return new AdaBoostTrainingOptions(this);
    }
  }
}
