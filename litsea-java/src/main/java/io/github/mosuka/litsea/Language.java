package io.github.mosuka.litsea;

import java.util.List;
import java.util.Objects;

/**
 * A language Litsea segments. A model is trained for one language, and a segmenter is made with the
 * language of its model.
 */
public enum Language {
  /** Japanese. */
  JAPANESE(1, "japanese"),
  /** Chinese, Simplified and Traditional. */
  CHINESE(2, "chinese"),
  /** Korean. */
  KOREAN(3, "korean"),
  /** English. */
  ENGLISH(4, "english"),
  /** Thai. */
  THAI(5, "thai"),
  /** Classical Chinese. */
  CLASSICAL_CHINESE(6, "classical_chinese"),
  /** Vietnamese. */
  VIETNAMESE(7, "vietnamese"),
  /** Cantonese. */
  CANTONESE(8, "cantonese"),
  /** Lao. */
  LAO(9, "lao"),
  /** French. */
  FRENCH(10, "french"),
  /** Classical Tibetan. */
  CLASSICAL_TIBETAN(11, "classical_tibetan"),
  /** Spanish. */
  SPANISH(12, "spanish"),
  /** Portuguese. */
  PORTUGUESE(13, "portuguese"),
  /** Russian. */
  RUSSIAN(14, "russian"),
  /** German. */
  GERMAN(15, "german"),
  /** Persian. */
  PERSIAN(16, "persian"),
  /** Indonesian. */
  INDONESIAN(17, "indonesian"),
  /** Hebrew. */
  HEBREW(18, "hebrew"),
  /** Turkish. */
  TURKISH(19, "turkish"),
  /** Romanian. */
  ROMANIAN(20, "romanian"),
  /** Dutch. */
  DUTCH(21, "dutch"),
  /** Czech. */
  CZECH(22, "czech"),
  /** Italian. */
  ITALIAN(23, "italian"),
  /** Hindi. */
  HINDI(24, "hindi"),
  /** Arabic. */
  ARABIC(25, "arabic"),
  /** Afrikaans. */
  AFRIKAANS(26, "afrikaans"),
  /** Marathi. */
  MARATHI(27, "marathi"),
  /** Polish. */
  POLISH(28, "polish");

  private static final List<Language> ALL = List.of(values());

  /** The number of the language in the native library, which is that of the C API. */
  private final int number;

  private final String canonicalName;

  Language(int number, String canonicalName) {
    this.number = number;
    this.canonicalName = canonicalName;
  }

  /**
   * The language of a name or a code, as the library reads it: the name ({@code "japanese"}) or the
   * code ({@code "ja"}; {@code "lzh"} for Classical Chinese), in any case.
   *
   * @param name the name or the code
   * @return the language
   * @throws NullPointerException {@code name} is null
   * @throws IllegalArgumentException {@code name} has a lone surrogate
   * @throws LitseaException of the kind {@link LitseaException.Kind#INVALID_ARGUMENT}: no language
   *     has that name
   */
  public static Language parse(String name) {
    Objects.requireNonNull(name, "name");
    return ofNumber(Native.languageParse(Utf8.encode(name, "The name")));
  }

  /**
   * Every language, in the order of the library.
   *
   * @return the languages
   */
  public static List<Language> all() {
    return ALL;
  }

  /**
   * The canonical name of the language, in lowercase, such as {@code "japanese"}.
   *
   * @return the name
   */
  public String canonicalName() {
    return canonicalName;
  }

  /** The canonical name of the language, as {@link #canonicalName()}. */
  @Override
  public String toString() {
    return canonicalName;
  }

  int number() {
    return number;
  }

  /** The language of a number of the native library. */
  static Language ofNumber(int number) {
    for (Language language : ALL) {
      if (language.number == number) {
        return language;
      }
    }
    throw new LitseaException(
        LitseaException.Kind.RUNTIME, "The native library gave the unknown language " + number);
  }
}
