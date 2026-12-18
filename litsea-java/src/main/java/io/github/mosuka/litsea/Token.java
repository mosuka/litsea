package io.github.mosuka.litsea;

import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * A token of a text: its surface, its range in the text in UTF-16 code units (the indexes of a Java
 * {@link String}) and in bytes of UTF-8, and its tag. The tokens of a text tile it: each starts
 * where the one before it ends, and the surface of each is the text over its range.
 *
 * @param surface the text of the token
 * @param start where the token starts in the text, in UTF-16 code units
 * @param end where the token ends in the text (exclusive), in UTF-16 code units
 * @param byteStart where the token starts in the UTF-8 of the text, in bytes
 * @param byteEnd where the token ends in the UTF-8 of the text (exclusive), in bytes
 * @param pos the tag of the token, or null when the segmenter was not asked to tag
 */
public record Token(
    String surface, int start, int end, int byteStart, int byteEnd, @Nullable Upos pos) {
  /**
   * A token.
   *
   * @throws NullPointerException {@code surface} is null
   */
  public Token {
    Objects.requireNonNull(surface, "surface");
  }
}
