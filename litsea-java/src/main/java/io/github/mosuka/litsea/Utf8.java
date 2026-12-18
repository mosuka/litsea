package io.github.mosuka.litsea;

import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.List;

/**
 * Strings to UTF-8, for the native library. A string with a lone surrogate has no UTF-8, and is
 * refused rather than replaced: the library would read another text than the one it was given.
 */
final class Utf8 {
  private Utf8() {}

  /** Several texts as the native library takes them: their bytes, and the end of each. */
  record Texts(byte[] bytes, int[] ends) {}

  /**
   * The UTF-8 of a string.
   *
   * @throws IllegalArgumentException the string has a lone surrogate
   */
  static byte[] encode(String text, String what) {
    try {
      ByteBuffer bytes =
          StandardCharsets.UTF_8
              .newEncoder()
              .onMalformedInput(CodingErrorAction.REPORT)
              .onUnmappableCharacter(CodingErrorAction.REPORT)
              .encode(CharBuffer.wrap(text));
      return Arrays.copyOfRange(
          bytes.array(), bytes.arrayOffset(), bytes.arrayOffset() + bytes.limit());
    } catch (CharacterCodingException e) {
      throw new IllegalArgumentException(what + " has a lone surrogate, which has no UTF-8", e);
    }
  }

  /**
   * The UTF-8 of several strings, one after the other, and the end of each.
   *
   * @throws NullPointerException one of the strings is null
   * @throws IllegalArgumentException a string has a lone surrogate, or all of them have more than
   *     {@link Integer#MAX_VALUE} bytes
   */
  static Texts encodeAll(List<String> texts, String what) {
    byte[][] encoded = new byte[texts.size()][];
    int[] ends = new int[texts.size()];
    long total = 0;
    for (int i = 0; i < encoded.length; i++) {
      String text = texts.get(i);
      if (text == null) {
        throw new NullPointerException("One of " + what + " is null");
      }
      encoded[i] = encode(text, "One of " + what);
      total += encoded[i].length;
      if (total > Integer.MAX_VALUE) {
        throw new IllegalArgumentException(what + " have more than 2 GiB of UTF-8");
      }
      ends[i] = (int) total;
    }
    byte[] bytes = new byte[(int) total];
    int offset = 0;
    for (byte[] text : encoded) {
      System.arraycopy(text, 0, bytes, offset, text.length);
      offset += text.length;
    }
    return new Texts(bytes, ends);
  }
}
