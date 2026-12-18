package io.github.mosuka.litsea;

import java.util.List;
import java.util.Objects;
import org.jspecify.annotations.Nullable;

/**
 * A part-of-speech tag: one of the 17 tags of Universal Dependencies (UPOS), whose names are those
 * of the constants.
 */
public enum Upos {
  /** Adjective. */
  ADJ,
  /** Adposition. */
  ADP,
  /** Adverb. */
  ADV,
  /** Auxiliary. */
  AUX,
  /** Coordinating conjunction. */
  CCONJ,
  /** Determiner. */
  DET,
  /** Interjection. */
  INTJ,
  /** Noun. */
  NOUN,
  /** Numeral. */
  NUM,
  /** Particle. */
  PART,
  /** Pronoun. */
  PRON,
  /** Proper noun. */
  PROPN,
  /** Punctuation. */
  PUNCT,
  /** Subordinating conjunction. */
  SCONJ,
  /** Symbol. */
  SYM,
  /** Verb. */
  VERB,
  /** Other. */
  X;

  private static final List<Upos> ALL = List.of(values());

  /**
   * The tag of a name, as the library reads it: the uppercase name, such as {@code "NOUN"}.
   *
   * @param name the name
   * @return the tag
   * @throws NullPointerException {@code name} is null
   * @throws IllegalArgumentException {@code name} has a lone surrogate
   * @throws LitseaException of the kind {@link LitseaException.Kind#INVALID_ARGUMENT}: no tag has
   *     that name
   */
  public static Upos parse(String name) {
    Objects.requireNonNull(name, "name");
    Upos tag = ofNumber(Native.tagParse(Utf8.encode(name, "The name")));
    if (tag == null) {
      throw new LitseaException(
          LitseaException.Kind.RUNTIME, "The native library gave no tag for " + name);
    }
    return tag;
  }

  /**
   * Every tag, in the order of the library.
   *
   * @return the tags
   */
  public static List<Upos> all() {
    return ALL;
  }

  /** The number of the tag in the native library, which is that of the C API: from 1. */
  int number() {
    return ordinal() + 1;
  }

  /**
   * The tag of a number of the native library, or null for 0 (no tag).
   *
   * @throws LitseaException the number is that of no tag
   */
  static @Nullable Upos ofNumber(int number) {
    if (number == 0) {
      return null;
    }
    if (number < 0 || number > ALL.size()) {
      throw new LitseaException(
          LitseaException.Kind.RUNTIME, "The native library gave the unknown tag " + number);
    }
    return ALL.get(number - 1);
  }
}
