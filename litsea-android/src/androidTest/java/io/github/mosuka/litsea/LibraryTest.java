package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertSame;
import static org.junit.Assert.assertThrows;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.charset.StandardCharsets;
import org.junit.Test;
import org.junit.runner.RunWith;

/**
 * The library as a whole on a device: it loads, with every native method, and its failures are
 * Java's. (What does not depend on the platform is tested by litsea-java.)
 */
@RunWith(AndroidJUnit4.class)
public class LibraryTest {
  @Test
  public void theLibraryLoadsWithTheVersionOfTheJavaLibrary() {
    assertEquals(Version.VERSION, Litsea.version());
    assertEquals(Version.VERSION, Native.version());
  }

  @Test
  public void everyNativeMethodOfJavaIsRegistered() {
    int declared = 0;
    for (Method method : Native.class.getDeclaredMethods()) {
      if (Modifier.isNative(method.getModifiers())) {
        declared++;
      }
    }
    assertEquals(declared, Native.registeredCount());
  }

  @Test
  public void theLanguagesAndTheTagsAreThoseOfTheLibrary() {
    assertEquals(Native.languageCount(), Language.all().size());
    for (Language language : Language.all()) {
      assertSame(language, Language.parse(Native.languageName(language.number())));
    }
    assertEquals(Native.tagCount(), Upos.all().size());
    for (Upos tag : Upos.all()) {
      assertSame(tag, Upos.parse(Native.tagName(tag.number())));
    }
  }

  @Test
  public void aFailureOfTheLibraryIsAnExceptionOfItsKind() {
    for (LitseaException.Kind kind : LitseaException.Kind.values()) {
      LitseaException error =
          assertThrows(
              LitseaException.class,
              () -> Native.testFail(kind.code(), "failed".getBytes(StandardCharsets.UTF_8)));
      assertEquals(kind, error.kind());
      assertEquals("failed", error.getMessage());
    }
  }

  @Test
  public void aPanicOfTheLibraryIsAnExceptionOfTheKindPanic() {
    LitseaException error =
        assertThrows(
            LitseaException.class, () -> Native.testPanic("boom".getBytes(StandardCharsets.UTF_8)));
    assertEquals(LitseaException.Kind.PANIC, error.kind());
    assertEquals("Rust panic: boom", error.getMessage());
    // The library is still usable.
    assertEquals(Version.VERSION, Native.version());
  }
}
