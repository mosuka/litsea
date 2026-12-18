package io.github.mosuka.litsea;

/**
 * The native methods of the library, which the native library registers when it is loaded ({@code
 * JNI_OnLoad} in {@code litsea-java/src/lib.rs}): a method the library registers that is not
 * declared here, with its signature, fails the load, and a method declared here that the library
 * does not register fails a test ({@code LibraryTest}). Package-private: the handles they take are
 * addresses of the native library, which a caller outside this package must not be able to pass.
 *
 * <p>Texts are passed as UTF-8 ({@link Utf8}); several texts as their bytes and the end of each.
 * Languages and tags are the numbers of {@link Language} and {@link Upos}. The methods whose name
 * starts with {@code test} are for the tests, and throw {@link LitseaException} in a library built
 * without them.
 */
final class Native {
  static {
    NativeLibrary.load();
  }

  private Native() {}

  /** The version of the native library. */
  static native String version();

  /** The number of native methods the library registers. */
  static native int registeredCount();

  /** The number of a language by its name or code. */
  static native int languageParse(byte[] name);

  /** The name of a language. */
  static native String languageName(int number);

  /** The number of languages. */
  static native int languageCount();

  /** The number of a tag by its name. */
  static native int tagParse(byte[] name);

  /** The name of a tag. */
  static native String tagName(int number);

  /** The number of tags. */
  static native int tagCount();

  /** A segmenter from a model file, with a user dictionary. */
  static native long segmenterOpen(
      int language,
      byte[] model,
      byte[] words,
      int[] ends,
      int[] tags,
      boolean hasGate,
      double gate);

  /** A segmenter from the bytes of a model, with a user dictionary. */
  static native long segmenterOpenBytes(
      int language,
      byte[] model,
      byte[] words,
      int[] ends,
      int[] tags,
      boolean hasGate,
      double gate);

  /** A segmenter from a model URI, with a user dictionary. */
  static native long segmenterOpenUri(
      int language, byte[] uri, byte[] words, int[] ends, int[] tags, boolean hasGate, double gate);

  /** Frees a segmenter. */
  static native void segmenterFree(long handle);

  /** The number of the language of a segmenter. */
  static native int segmenterLanguage(long handle);

  /** Whether a segmenter tags. */
  static native boolean segmenterHasPos(long handle);

  /** The tokens of a text: five numbers per token ({@link Segmenter}). */
  static native int[] segmenterSegment(long handle, byte[] text, boolean withPos);

  /** The tokens of several texts, one array each. */
  static native int[][] segmenterSegmentBatch(
      long handle, byte[] texts, int[] ends, boolean withPos);

  /** Extracts the features of a corpus. */
  static native void extract(
      int language, byte[] corpus, byte[] features, boolean tsv, boolean tagFree);

  /** Extracts the two-stage features of a corpus. */
  static native void extractTwoStage(
      int language, byte[] corpus, byte[] prefix, int featureSet, boolean tsv);

  /** A token that cancels a training. */
  static native long cancelNew();

  /** Frees a token. */
  static native void cancelFree(long handle);

  /** Cancels the training that uses a token. */
  static native void cancelCancel(long handle);

  /** Makes a token keep running again. */
  static native void cancelReset(long handle);

  /** Whether a token is cancelled. */
  static native boolean cancelIsCancelled(long handle);

  /** An AdaBoost trainer. */
  static native long trainerNew(double threshold, int iterations, byte[] features);

  /** Frees an AdaBoost trainer. */
  static native void trainerFree(long handle);

  /** Starts an AdaBoost trainer from a model. */
  static native void trainerLoadModel(long handle, byte[] uri);

  /** Trains an AdaBoost model, and gives its metrics ({@link MetricsReader}). */
  static native byte[] trainerTrain(long handle, long cancel, byte[] model);

  /** A perceptron trainer. */
  static native long perceptronNew(int epochs, byte[] features);

  /** Frees a perceptron trainer. */
  static native void perceptronFree(long handle);

  /** Starts a perceptron trainer from a model. */
  static native void perceptronLoadModel(long handle, byte[] uri);

  /** Trains a perceptron model, and gives its metrics. */
  static native byte[] perceptronTrain(long handle, long cancel, byte[] model);

  /** A two-stage trainer. */
  static native long twoStageNew(int epochs, double dominance, byte[] prefix);

  /** Frees a two-stage trainer. */
  static native void twoStageFree(long handle);

  /** Whether a two-stage trainer can still train. */
  static native boolean twoStageAvailable(long handle);

  /** Trains a two-stage model, and gives its metrics. */
  static native byte[] twoStageTrain(long handle, long cancel, byte[] model);

  /** Panics with a message. */
  static native void testPanic(byte[] message);

  /** Fails with a code of a kind and a message. */
  static native void testFail(int code, byte[] message);

  /** Makes an object whose frees are counted. */
  static native long testObjectNew();

  /** Frees an object of {@link #testObjectNew}. */
  static native void testObjectFree(long handle);

  /** Waits, then reads an object: fails if it was freed during the wait. */
  static native long testObjectHold(long handle, int millis);

  /** The number of objects of {@link #testObjectNew} freed. */
  static native long testFreedCount();
}
