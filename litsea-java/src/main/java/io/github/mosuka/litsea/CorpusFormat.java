package io.github.mosuka.litsea;

/** What separates the words of a corpus, which has one sentence per line. */
public enum CorpusFormat {
  /** It is read from each file: a corpus with a tab is {@link #TSV}. The default. */
  AUTO(0),
  /** A space. */
  SPACE(1),
  /** A tab. A word can be or hold a space. */
  TSV(2);

  /** The number of the format in the native library, which is that of the C API. */
  private final int number;

  CorpusFormat(int number) {
    this.number = number;
  }

  int number() {
    return number;
  }
}
