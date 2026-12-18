package io.github.mosuka.litsea;

/** The feature templates the tagger of a two-stage model is trained with. */
public enum FeatureSet {
  /** Every template: the most accurate, and the slowest. */
  FULL(1),
  /** Fewer templates, between {@link #FULL} and {@link #FAST}. */
  BALANCED(2),
  /** The fewest templates, and the default. */
  FAST(3);

  /** The number of the feature set in the native library, which is that of the C API. */
  private final int number;

  FeatureSet(int number) {
    this.number = number;
  }

  int number() {
    return number;
  }
}
