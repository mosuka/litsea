package io.github.mosuka.litsea;

/** The features of the tagger of a model that {@link Trainer#trainPos} trains. */
public enum FeatureSet {
  /** Every feature: the best quality. */
  FULL(1),
  /** The features of {@link #FAST} and some more. */
  BALANCED(2),
  /** The fewest features: the best throughput, and the default. */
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
