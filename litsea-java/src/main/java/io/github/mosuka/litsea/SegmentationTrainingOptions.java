package io.github.mosuka.litsea;

import java.util.Objects;

/**
 * The options of {@link Trainer#trainSegmentation}: how long to train, and what to leave out of the
 * model. Immutable; {@link #builder()} makes one.
 *
 * <pre>{@code
 * SegmentationTrainingOptions options = SegmentationTrainingOptions.builder().epochs(20).build();
 * }</pre>
 *
 * <p>The library checks the values when the training starts.
 */
public final class SegmentationTrainingOptions {
  private static final SegmentationTrainingOptions DEFAULTS = builder().build();

  private final int epochs;
  private final boolean tagFree;
  private final int prune;
  private final CorpusFormat format;

  private SegmentationTrainingOptions(Builder builder) {
    this.epochs = builder.epochs;
    this.tagFree = builder.tagFree;
    this.prune = builder.prune;
    this.format = builder.format;
  }

  /**
   * The defaults, which are those of {@code litsea train}.
   *
   * @return the options
   */
  public static SegmentationTrainingOptions defaults() {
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
   * How many times the training goes through the corpora.
   *
   * @return the number of epochs, 10 by default
   */
  public int epochs() {
    return epochs;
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
   * How many features the model keeps, those with the largest weights. It is then trained a second
   * time, with these alone.
   *
   * @return the number of features, or 0, the default, for all of them
   */
  public int prune() {
    return prune;
  }

  /**
   * How the corpora are written.
   *
   * @return the format, {@link CorpusFormat#AUTO} by default
   */
  public CorpusFormat format() {
    return format;
  }

  /** A builder of {@link SegmentationTrainingOptions}. */
  public static final class Builder {
    private int epochs = 10;
    private boolean tagFree = false;
    private int prune = 0;
    private CorpusFormat format = CorpusFormat.AUTO;

    private Builder() {}

    /**
     * How many times to go through the corpora.
     *
     * @param epochs the number of epochs, at least 1
     * @return this builder
     */
    public Builder epochs(int epochs) {
      this.epochs = epochs;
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
     * How many features to keep, those with the largest weights. The model is then trained a second
     * time, with these alone.
     *
     * @param prune the number of features, or 0 for all of them
     * @return this builder
     */
    public Builder prune(int prune) {
      this.prune = prune;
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
    public SegmentationTrainingOptions build() {
      return new SegmentationTrainingOptions(this);
    }
  }
}
