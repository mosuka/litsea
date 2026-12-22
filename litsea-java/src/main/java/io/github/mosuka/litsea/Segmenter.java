package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;

/**
 * A segmenter: a model of one language, which splits texts into words and, when the model has a
 * tagger, tags them.
 *
 * <pre>{@code
 * try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, Path.of("japanese.model"))) {
 *   List<String> words = segmenter.segment("すもももももももものうち");
 * }
 * }</pre>
 *
 * <p>Threads may use one segmenter at the same time: a call never waits for another. {@link #close}
 * frees the model; a call that is running keeps it until it returns, and a call after {@code close}
 * throws {@link IllegalStateException}. A segmenter that is not closed is freed when it is no
 * longer reachable.
 */
public final class Segmenter implements AutoCloseable {
  /** The numbers of a token in the arrays of the native library. */
  private static final int INTS_PER_TOKEN = 5;

  private final NativeHandle handle;
  private final Cleanable cleanable;
  private final Language language;
  private final boolean hasPos;

  private Segmenter(long address) {
    this.handle = new NativeHandle(address, Native::segmenterFree, "segmenter");
    this.cleanable = handle.register(this);
    this.language = handle.apply(a -> Language.ofNumber(Native.segmenterLanguage(a)));
    this.hasPos = handle.apply(Native::segmenterHasPos);
  }

  /**
   * A segmenter from a model file.
   *
   * @param language the language the model was trained for
   * @param model the path of the model
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws LitseaException the model cannot be read ({@link LitseaException.Kind#IO}) or is not a
   *     model of a kind Litsea loads ({@link LitseaException.Kind#PARSE}, {@link
   *     LitseaException.Kind#MODEL})
   */
  public static Segmenter open(Language language, Path model) {
    return open(language, model, SegmenterOptions.none());
  }

  /**
   * A segmenter from a model file, with options.
   *
   * @param language the language the model was trained for
   * @param model the path of the model
   * @param options the user dictionary
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path or a word has a lone surrogate
   * @throws LitseaException as {@link #open(Language, Path)}, and of the kind {@link
   *     LitseaException.Kind#INVALID_ARGUMENT} for a gate the library refuses
   */
  public static Segmenter open(Language language, Path model, SegmenterOptions options) {
    Objects.requireNonNull(language, "language");
    Objects.requireNonNull(model, "model");
    Objects.requireNonNull(options, "options");
    byte[] path = Utf8.encode(model.toString(), "The path of the model");
    Utf8.Texts words = options.words();
    return new Segmenter(
        Native.segmenterOpen(
            language.number(),
            path,
            words.bytes(),
            words.ends(),
            options.tags(),
            options.userWordsGate().isPresent(),
            options.userWordsGate().orElse(0)));
  }

  /**
   * A segmenter from the bytes of a model.
   *
   * @param language the language the model was trained for
   * @param model the bytes of the model
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws LitseaException the bytes are not a model of a kind Litsea loads
   */
  public static Segmenter fromBytes(Language language, byte[] model) {
    return fromBytes(language, model, SegmenterOptions.none());
  }

  /**
   * A segmenter from the bytes of a model, with options.
   *
   * @param language the language the model was trained for
   * @param model the bytes of the model
   * @param options the user dictionary
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a word has a lone surrogate
   * @throws LitseaException as {@link #fromBytes(Language, byte[])}, and for a gate the library
   *     refuses
   */
  public static Segmenter fromBytes(Language language, byte[] model, SegmenterOptions options) {
    Objects.requireNonNull(language, "language");
    Objects.requireNonNull(model, "model");
    Objects.requireNonNull(options, "options");
    Utf8.Texts words = options.words();
    return new Segmenter(
        Native.segmenterOpenBytes(
            language.number(),
            model,
            words.bytes(),
            words.ends(),
            options.tags(),
            options.userWordsGate().isPresent(),
            options.userWordsGate().orElse(0)));
  }

  /**
   * A segmenter from a model URI: a path, {@code file://} followed by a path, or an {@code
   * http(s)://} URL. A URL is fetched before this method returns, on the calling thread. The
   * Android library fetches no URL, and throws a {@link LitseaException} of the kind {@link
   * LitseaException.Kind#UNSUPPORTED}.
   *
   * @param language the language the model was trained for
   * @param uri the URI of the model
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws LitseaException the model cannot be fetched or read, or is not a model of a kind Litsea
   *     loads
   */
  public static Segmenter fromUri(Language language, String uri) {
    return fromUri(language, uri, SegmenterOptions.none());
  }

  /**
   * A segmenter from a model URI, with options.
   *
   * @param language the language the model was trained for
   * @param uri the URI of the model
   * @param options the user dictionary
   * @return the segmenter
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException the URI or a word has a lone surrogate
   * @throws LitseaException as {@link #fromUri(Language, String)}, and for a gate the library
   *     refuses
   */
  public static Segmenter fromUri(Language language, String uri, SegmenterOptions options) {
    Objects.requireNonNull(language, "language");
    Objects.requireNonNull(uri, "uri");
    Objects.requireNonNull(options, "options");
    byte[] bytes = Utf8.encode(uri, "The URI of the model");
    Utf8.Texts words = options.words();
    return new Segmenter(
        Native.segmenterOpenUri(
            language.number(),
            bytes,
            words.bytes(),
            words.ends(),
            options.tags(),
            options.userWordsGate().isPresent(),
            options.userWordsGate().orElse(0)));
  }

  /**
   * The language of the model.
   *
   * @return the language
   */
  public Language language() {
    return language;
  }

  /**
   * Whether the model tags: a two-stage model does, an AdaBoost model only segments.
   *
   * @return whether {@link #segmentWithPos} can be called
   */
  public boolean hasPos() {
    return hasPos;
  }

  /**
   * The words of a text.
   *
   * @param text the text
   * @return the words, which make up the text in order
   * @throws NullPointerException {@code text} is null
   * @throws IllegalArgumentException {@code text} has a lone surrogate
   * @throws IllegalStateException the segmenter is closed
   */
  public List<String> segment(String text) {
    return surfaces(segmentTokens(text));
  }

  /**
   * The tokens of a text, with their offsets and without tags.
   *
   * @param text the text
   * @return the tokens, which tile the text in order
   * @throws NullPointerException {@code text} is null
   * @throws IllegalArgumentException {@code text} has a lone surrogate
   * @throws IllegalStateException the segmenter is closed
   */
  public List<Token> segmentTokens(String text) {
    return segmentText(text, false);
  }

  /**
   * The tokens of a text, with their offsets and tags.
   *
   * @param text the text
   * @return the tagged tokens, which tile the text in order
   * @throws NullPointerException {@code text} is null
   * @throws IllegalArgumentException {@code text} has a lone surrogate
   * @throws IllegalStateException the segmenter is closed
   * @throws LitseaException of the kind {@link LitseaException.Kind#POS_UNAVAILABLE}: the model
   *     does not tag ({@link #hasPos()})
   */
  public List<Token> segmentWithPos(String text) {
    return segmentText(text, true);
  }

  /**
   * The words of several texts, in one call.
   *
   * @param texts the texts
   * @return the words of each text, in the order of the texts
   * @throws NullPointerException {@code texts} or one of them is null
   * @throws IllegalArgumentException a text has a lone surrogate
   * @throws IllegalStateException the segmenter is closed
   */
  public List<List<String>> segmentBatch(List<String> texts) {
    List<List<Token>> tokens = segmentTexts(texts, false);
    List<List<String>> words = new ArrayList<>(tokens.size());
    for (List<Token> each : tokens) {
      words.add(surfaces(each));
    }
    return Collections.unmodifiableList(words);
  }

  /**
   * The tagged tokens of several texts, in one call.
   *
   * @param texts the texts
   * @return the tokens of each text, in the order of the texts
   * @throws NullPointerException {@code texts} or one of them is null
   * @throws IllegalArgumentException a text has a lone surrogate
   * @throws IllegalStateException the segmenter is closed
   * @throws LitseaException of the kind {@link LitseaException.Kind#POS_UNAVAILABLE}: the model
   *     does not tag
   */
  public List<List<Token>> segmentWithPosBatch(List<String> texts) {
    return segmentTexts(texts, true);
  }

  /**
   * Frees the model, now or when the last call that is running returns. Closing twice does nothing.
   */
  @Override
  public void close() {
    cleanable.clean();
  }

  @Override
  public String toString() {
    return "Segmenter(language=" + language + ", hasPos=" + hasPos + ")";
  }

  private List<Token> segmentText(String text, boolean withPos) {
    Objects.requireNonNull(text, "text");
    byte[] bytes = Utf8.encode(text, "The text");
    int[] ints = handle.apply(a -> Native.segmenterSegment(a, bytes, withPos));
    return tokens(text, ints);
  }

  private List<List<Token>> segmentTexts(List<String> texts, boolean withPos) {
    Objects.requireNonNull(texts, "texts");
    Utf8.Texts all = Utf8.encodeAll(texts, "the texts");
    int[][] arrays =
        handle.apply(a -> Native.segmenterSegmentBatch(a, all.bytes(), all.ends(), withPos));
    if (arrays.length != texts.size()) {
      throw new LitseaException(
          LitseaException.Kind.RUNTIME,
          "The native library gave the tokens of " + arrays.length + " texts of " + texts.size());
    }
    List<List<Token>> tokens = new ArrayList<>(arrays.length);
    for (int i = 0; i < arrays.length; i++) {
      tokens.add(tokens(texts.get(i), arrays[i]));
    }
    return Collections.unmodifiableList(tokens);
  }

  /** The tokens of a text, from the numbers of the native library. */
  private static List<Token> tokens(String text, int[] ints) {
    if (ints.length % INTS_PER_TOKEN != 0) {
      throw new LitseaException(
          LitseaException.Kind.RUNTIME, "The native library gave " + ints.length + " numbers");
    }
    List<Token> tokens = new ArrayList<>(ints.length / INTS_PER_TOKEN);
    for (int i = 0; i < ints.length; i += INTS_PER_TOKEN) {
      int start = ints[i];
      int end = ints[i + 1];
      if (start < 0 || start > end || end > text.length()) {
        throw new LitseaException(
            LitseaException.Kind.RUNTIME,
            "The native library gave the range " + start + ".." + end + " of a text");
      }
      tokens.add(
          new Token(
              text.substring(start, end),
              start,
              end,
              ints[i + 2],
              ints[i + 3],
              Upos.ofNumber(ints[i + 4])));
    }
    return Collections.unmodifiableList(tokens);
  }

  private static List<String> surfaces(List<Token> tokens) {
    List<String> surfaces = new ArrayList<>(tokens.size());
    for (Token token : tokens) {
      surfaces.add(token.surface());
    }
    return Collections.unmodifiableList(surfaces);
  }
}
