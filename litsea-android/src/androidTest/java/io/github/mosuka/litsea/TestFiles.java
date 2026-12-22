package io.github.mosuka.litsea;

import android.content.Context;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.PrintStream;
import java.io.UnsupportedEncodingException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/**
 * What the tests share: the models, the fixtures and the corpora of the repository, which are
 * assets of the app of the tests (build.gradle.kts), and a directory they can write to.
 */
final class TestFiles {
  private TestFiles() {}

  /** The bytes of an asset, such as {@code japanese.model}. */
  static byte[] bytes(String name) {
    Context context = InstrumentationRegistry.getInstrumentation().getContext();
    try (InputStream in = context.getAssets().open(name)) {
      ByteArrayOutputStream out = new ByteArrayOutputStream();
      byte[] buffer = new byte[1 << 16];
      int read;
      while ((read = in.read(buffer)) >= 0) {
        out.write(buffer, 0, read);
      }
      return out.toByteArray();
    } catch (IOException e) {
      throw new IllegalStateException("The app of the tests has no asset " + name, e);
    }
  }

  /** The text of an asset, such as {@code fixtures.tsv}. */
  static String text(String name) {
    return new String(bytes(name), StandardCharsets.UTF_8);
  }

  /** A new directory in the files of the app. */
  static Path directory() throws IOException {
    Context context = InstrumentationRegistry.getInstrumentation().getTargetContext();
    return Files.createTempDirectory(context.getCacheDir().toPath(), "test");
  }

  /** What an action prints to the standard output. */
  static String printed(Runnable action) {
    PrintStream before = System.out;
    ByteArrayOutputStream out = new ByteArrayOutputStream();
    try {
      System.setOut(new PrintStream(out, true, StandardCharsets.UTF_8.name()));
      action.run();
    } catch (UnsupportedEncodingException e) {
      throw new IllegalStateException(e);
    } finally {
      System.setOut(before);
    }
    return new String(out.toByteArray(), StandardCharsets.UTF_8);
  }

  /** An asset, copied to a file of a directory. */
  static Path file(Path directory, String name) throws IOException {
    return Files.write(directory.resolve(name), bytes(name));
  }
}
