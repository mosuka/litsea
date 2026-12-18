package io.github.mosuka.litsea;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.OptionalDouble;
import org.jspecify.annotations.Nullable;

/**
 * What a segmenter is made with besides its model: a user dictionary of words to keep as one token,
 * with their tags, and the gate of the dictionary. Immutable; {@link #builder()} makes one.
 *
 * <pre>{@code
 * SegmenterOptions options = SegmenterOptions.builder()
 *     .userWords(List.of("ももも"))
 *     .userWordTags(Map.of("すもも", Upos.NOUN))
 *     .build();
 * }</pre>
 *
 * <p>A word of one character or less in {@link Builder#userWords} is ignored. A word of {@link
 * Builder#userWordTags} is kept as one token and tagged; a word of one character there changes no
 * boundary and retags only the tokens that are exactly that character. The gate is a flip ratio
 * from 0 to 1, which applies a word only where the model's margin against it is small enough;
 * without a gate every occurrence is applied. The library checks the gate when the segmenter is
 * made.
 */
public final class SegmenterOptions {
  private static final SegmenterOptions NONE = new SegmenterOptions(List.of(), Map.of(), null);

  private final List<String> userWords;
  private final Map<String, Upos> userWordTags;
  private final OptionalDouble userWordsGate;

  private SegmenterOptions(
      List<String> userWords, Map<String, Upos> userWordTags, @Nullable Double userWordsGate) {
    this.userWords = userWords;
    this.userWordTags = userWordTags;
    this.userWordsGate =
        userWordsGate == null ? OptionalDouble.empty() : OptionalDouble.of(userWordsGate);
  }

  /**
   * The options of a segmenter without a user dictionary.
   *
   * @return the options
   */
  public static SegmenterOptions none() {
    return NONE;
  }

  /**
   * A builder of options, with no word and no gate.
   *
   * @return the builder
   */
  public static Builder builder() {
    return new Builder();
  }

  /**
   * The words to keep as one token.
   *
   * @return the words, unmodifiable
   */
  public List<String> userWords() {
    return userWords;
  }

  /**
   * The words to keep as one token and to tag, with their tags.
   *
   * @return the words and their tags, unmodifiable
   */
  public Map<String, Upos> userWordTags() {
    return userWordTags;
  }

  /**
   * The gate of the user dictionary, if it has one.
   *
   * @return the gate, or empty
   */
  public OptionalDouble userWordsGate() {
    return userWordsGate;
  }

  /**
   * The user dictionary as the native library takes it: the words, then the tagged words, and a tag
   * number for each (0 for a word of {@link #userWords}).
   */
  Utf8.Texts words() {
    List<String> words = new ArrayList<>(userWords.size() + userWordTags.size());
    words.addAll(userWords);
    words.addAll(userWordTags.keySet());
    return Utf8.encodeAll(words, "the user words");
  }

  /** The tag number of each word of {@link #words()}. */
  int[] tags() {
    int[] tags = new int[userWords.size() + userWordTags.size()];
    int index = userWords.size();
    for (Upos tag : userWordTags.values()) {
      tags[index++] = tag.number();
    }
    return tags;
  }

  /** A builder of {@link SegmenterOptions}. */
  public static final class Builder {
    private List<String> userWords = List.of();
    private Map<String, Upos> userWordTags = Map.of();
    private @Nullable Double userWordsGate;

    private Builder() {}

    /**
     * The words to keep as one token.
     *
     * @param words the words, copied
     * @return this builder
     * @throws NullPointerException {@code words} or one of them is null
     */
    public Builder userWords(List<String> words) {
      this.userWords = List.copyOf(Objects.requireNonNull(words, "words"));
      return this;
    }

    /**
     * The words to keep as one token and to tag, with their tags.
     *
     * @param words the words and their tags, copied
     * @return this builder
     * @throws NullPointerException {@code words}, a word or a tag is null
     */
    public Builder userWordTags(Map<String, Upos> words) {
      Objects.requireNonNull(words, "words");
      Map<String, Upos> copy = new LinkedHashMap<>();
      words.forEach((word, tag) ->
          copy.put(
              Objects.requireNonNull(word, "a word"),
              Objects.requireNonNull(tag, "the tag of " + word)));
      this.userWordTags = Collections.unmodifiableMap(copy);
      return this;
    }

    /**
     * The gate of the user dictionary, from 0 to 1, which the library checks.
     *
     * @param gate the gate
     * @return this builder
     */
    public Builder userWordsGate(double gate) {
      this.userWordsGate = gate;
      return this;
    }

    /**
     * Removes the gate: every occurrence of a word is kept.
     *
     * @return this builder
     */
    public Builder noUserWordsGate() {
      this.userWordsGate = null;
      return this;
    }

    /**
     * The options.
     *
     * @return the options
     */
    public SegmenterOptions build() {
      return new SegmenterOptions(userWords, userWordTags, userWordsGate);
    }
  }
}
