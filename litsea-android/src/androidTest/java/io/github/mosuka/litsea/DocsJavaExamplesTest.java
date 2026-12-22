package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;

import android.content.Context;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import org.junit.Test;
import org.junit.runner.RunWith;

/** The Java code of the documentation (docs/src/bindings/android.md), as DocsExamplesTest.kt. */
@RunWith(AndroidJUnit4.class)
public class DocsJavaExamplesTest {
  private final Context context = InstrumentationRegistry.getInstrumentation().getContext();

  private void segment() throws IOException {
    ByteArrayOutputStream model = new ByteArrayOutputStream();
    try (InputStream in = context.getAssets().open("japanese.model")) {
      byte[] buffer = new byte[8192];
      for (int read; (read = in.read(buffer)) >= 0; ) {
        model.write(buffer, 0, read);
      }
    }
    try (Segmenter segmenter = Segmenter.fromBytes(Language.JAPANESE, model.toByteArray())) {
      System.out.println(String.join(" / ", segmenter.segment("東京都に住んでいます。")));
    }
  }

  @Test
  public void aModelOfTheAssets() {
    String printed =
        TestFiles.printed(() -> {
          try {
            segment();
          } catch (IOException e) {
            throw new UncheckedIOException(e);
          }
        });
    assertEquals("東京 / 都 / に / 住ん / で / い / ます / 。\n", printed);
  }
}
