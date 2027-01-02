package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import java.util.List;
import org.junit.jupiter.api.Test;

/** The library as a whole: its version, its native methods, its languages and tags. */
class LibraryTest {
  @Test
  void theVersionIsThatOfTheJavaLibrary() {
    assertEquals(Version.VERSION, Litsea.version());
    assertEquals(Version.VERSION, Native.version());
  }

  /**
   * A method the library registers that Java does not declare fails the load; this test fails for a
   * native method Java declares that the library does not register, which would fail only when it
   * is called.
   */
  @Test
  void everyNativeMethodOfJavaIsRegistered() {
    long declared =
        Arrays.stream(Native.class.getDeclaredMethods())
            .map(Method::getModifiers)
            .filter(Modifier::isNative)
            .count();
    assertEquals(declared, Native.registeredCount());
  }

  @Test
  void theLanguagesAreThoseOfTheLibrary() {
    assertEquals(Native.languageCount(), Language.all().size());
    for (Language language : Language.all()) {
      assertEquals(Native.languageName(language.number()), language.canonicalName());
      assertSame(language, Language.parse(language.canonicalName()));
      assertSame(language, Language.ofNumber(language.number()));
      assertEquals(language.canonicalName(), language.toString());
    }
  }

  @Test
  void aLanguageIsReadFromItsNameOrItsCodeInAnyCase() {
    assertSame(Language.JAPANESE, Language.parse("ja"));
    assertSame(Language.JAPANESE, Language.parse("Japanese"));
    assertSame(Language.CLASSICAL_CHINESE, Language.parse("lzh"));
    assertSame(Language.VIETNAMESE, Language.parse("VI"));
    assertSame(Language.CANTONESE, Language.parse("yue"));
    assertSame(Language.LAO, Language.parse("lo"));
    assertSame(Language.FRENCH, Language.parse("FR"));
    assertSame(Language.CLASSICAL_TIBETAN, Language.parse("xct"));
    assertSame(Language.SPANISH, Language.parse("ES"));
    assertSame(Language.PORTUGUESE, Language.parse("PT"));
    assertSame(Language.RUSSIAN, Language.parse("RU"));
    assertSame(Language.GERMAN, Language.parse("DE"));
    assertSame(Language.PERSIAN, Language.parse("FA"));
    assertSame(Language.INDONESIAN, Language.parse("ID"));
    assertSame(Language.HEBREW, Language.parse("HE"));
    assertSame(Language.TURKISH, Language.parse("TR"));
    assertSame(Language.ROMANIAN, Language.parse("RO"));
    assertSame(Language.DUTCH, Language.parse("NL"));
    assertSame(Language.CZECH, Language.parse("CS"));
    assertSame(Language.ITALIAN, Language.parse("IT"));
    assertSame(Language.HINDI, Language.parse("HI"));
    assertSame(Language.ARABIC, Language.parse("AR"));
    assertSame(Language.AFRIKAANS, Language.parse("AF"));
    assertSame(Language.MARATHI, Language.parse("MR"));
    assertSame(Language.POLISH, Language.parse("PL"));
  }

  @Test
  void anUnknownLanguageIsAnInvalidArgument() {
    LitseaException error = assertThrows(LitseaException.class, () -> Language.parse("klingon"));
    assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind());
    assertThrows(NullPointerException.class, () -> Language.parse(null));
    assertThrows(IllegalArgumentException.class, () -> Language.parse("\ud800"));
  }

  @Test
  void theTagsAreThoseOfTheLibrary() {
    assertEquals(Native.tagCount(), Upos.all().size());
    for (Upos tag : Upos.all()) {
      assertEquals(Native.tagName(tag.number()), tag.name());
      assertSame(tag, Upos.parse(tag.name()));
      assertSame(tag, Upos.ofNumber(tag.number()));
    }
    assertEquals(null, Upos.ofNumber(0));
  }

  @Test
  void anUnknownTagIsAnInvalidArgument() {
    for (String name : List.of("noun", "NOUNS", "")) {
      LitseaException error = assertThrows(LitseaException.class, () -> Upos.parse(name));
      assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind(), name);
    }
  }

  @Test
  void aNumberOfNoLanguageOrTagIsRefused() {
    for (int number : new int[] {0, Native.languageCount() + 1, -1}) {
      LitseaException error =
          assertThrows(LitseaException.class, () -> Native.languageName(number));
      assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind());
    }
    for (int number : new int[] {0, 18, -1}) {
      LitseaException error = assertThrows(LitseaException.class, () -> Native.tagName(number));
      assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind());
    }
  }

  @Test
  void aFailureOfTheLibraryIsAnExceptionOfItsKind() {
    for (LitseaException.Kind kind : LitseaException.Kind.values()) {
      LitseaException error =
          assertThrows(
              LitseaException.class,
              () -> Native.testFail(kind.code(), Utf8.encode("failed", "the message")));
      assertEquals(kind, error.kind());
      assertEquals("failed", error.getMessage());
    }
    LitseaException unknown =
        assertThrows(
            LitseaException.class, () -> Native.testFail(99, Utf8.encode("odd", "the message")));
    assertEquals(LitseaException.Kind.RUNTIME, unknown.kind());
  }

  @Test
  void aPanicOfTheLibraryIsAnExceptionOfTheKindPanic() {
    LitseaException error =
        assertThrows(
            LitseaException.class, () -> Native.testPanic(Utf8.encode("boom", "the message")));
    assertEquals(LitseaException.Kind.PANIC, error.kind());
    assertEquals("Rust panic: boom", error.getMessage());
    // The library is still usable.
    assertEquals(Version.VERSION, Native.version());
  }

  @Test
  void aTextThatIsNotUtf8IsRefusedByTheLibrary() {
    LitseaException error =
        assertThrows(
            LitseaException.class, () -> Native.languageParse(new byte[] {(byte) 0xff, 'a'}));
    assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind());
    // Not the error of an unknown language, which a lossy decoding would give.
    assertTrue(error.getMessage().contains("not UTF-8"), error.getMessage());
  }
}
