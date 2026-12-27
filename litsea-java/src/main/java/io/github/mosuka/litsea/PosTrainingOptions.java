package io.github.mosuka.litsea;

import java.util.Objects;

/**
 * The options of {@link Trainer#trainPos}: how long to train, and the features of the tagger.
 * Immutable; {@link #builder()} makes one.
 *
 * <pre>{@code
 * PosTrainingOptions options = PosTrainingOptions.builder().featureSet(FeatureSet.FULL).build();
 * }</pre>
 *
 * <p>The library checks the values when the training starts.
 */
public final class PosTrainingOptions {
  private static final PosTrainingOptions DEFAULTS = builder().build();

  private final int epochs;
  private final FeatureSet featureSet;
  private final double dominance;
  private final CorpusFormat format;

  private PosTrainingOptions(Builder builder) {
    this.epochs = builder.epochs;
    this.featureSet = builder.featureSet;
    this.dominance = builder.dominance;
    this.format = builder.format;
  }

  /**
   * The defaults, which are those of {@code litsea train}.
   *
   * @return the options
   */
  public static PosTrainingOptions defaults() {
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
   * The features of the tagger.
   *
   * @return the features, {@link FeatureSet#FAST} by default
   */
  public FeatureSet featureSet() {
    return featureSet;
  }

  /**
   * The share of its occurrences that the most frequent tag of a word needs for the word to be
   * tagged without the classifier.
   *
   * @return the share, 0.99 by default
   */
  public double dominance() {
    return dominance;
  }

  /**
   * How the corpora are written.
   *
   * @return the format, {@link CorpusFormat#AUTO} by default
   */
  public CorpusFormat format() {
    return format;
  }

  /** A builder of {@link PosTrainingOptions}. */
  public static final class Builder {
    private int epochs = 10;
    private FeatureSet featureSet = FeatureSet.FAST;
    private double dominance = 0.99;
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
     * The features of the tagger.
     *
     * @param featureSet the features
     * @return this builder
     * @throws NullPointerException {@code featureSet} is null
     */
    public Builder featureSet(FeatureSet featureSet) {
      this.featureSet = Objects.requireNonNull(featureSet, "featureSet");
      return this;
    }

    /**
     * The share of its occurrences that the most frequent tag of a word needs for the word to be
     * tagged without the classifier.
     *
     * @param dominance the share, more than 0.5 and at most 1
     * @return this builder
     */
    public Builder dominance(double dominance) {
      this.dominance = dominance;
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
    public PosTrainingOptions build() {
      return new PosTrainingOptions(this);
    }
  }
}
