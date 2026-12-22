package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotEquals;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.IOException;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Segmenting and tagging on a device, compared with the CLI. */
@RunWith(AndroidJUnit4.class)
public class SegmenterTest {
  /** The options of the fourth column of the fixtures: words, words with a tag, or - for none. */
  private static SegmenterOptions userWords(String column) {
    if (column.equals("-")) {
      return SegmenterOptions.none();
    }
    List<String> words = new ArrayList<>();
    Map<String, Upos> tags = new LinkedHashMap<>();
    for (String word : column.split(",")) {
      int equals = word.indexOf('=');
      if (equals < 0) {
        words.add(word);
      } else {
        tags.put(word.substring(0, equals), Upos.parse(word.substring(equals + 1)));
      }
    }
    return SegmenterOptions.builder().userWords(words).userWordTags(tags).build();
  }

  /** The fixtures are the output of the CLI: in every language, the library gives the same. */
  @Test
  public void theTokensAreThoseOfTheCli() {
    Set<Language> languages = EnumSet.noneOf(Language.class);
    int cases = 0;
    for (String line : TestFiles.text("fixtures.tsv").split("\n")) {
      if (line.isEmpty() || line.startsWith("#")) {
        continue;
      }
      String[] columns = line.split("\t", -1);
      assertEquals(line, 6, columns.length);
      Language language = Language.parse(columns[0]);
      List<String> got = new ArrayList<>();
      try (Segmenter segmenter =
          Segmenter.fromBytes(language, TestFiles.bytes(columns[1]), userWords(columns[3]))) {
        if (columns[2].equals("pos")) {
          for (Token token : segmenter.segmentWithPos(columns[4])) {
            got.add(token.surface() + "/" + token.pos());
          }
        } else {
          assertEquals(line, "seg", columns[2]);
          got.addAll(segmenter.segment(columns[4]));
        }
      }
      assertEquals(columns[1] + ", " + columns[3], columns[5], String.join(" ", got));
      languages.add(language);
      cases++;
    }
    assertEquals(Language.all().size(), languages.size());
    assertTrue(cases + " fixtures were read", cases >= 19);
  }

  @Test
  public void theWaysToLoadAModelGiveOneSegmenter() throws IOException {
    String text = "すもももももももものうち";
    Path path = TestFiles.file(TestFiles.directory(), "japanese.model");
    List<String> expected;
    try (Segmenter segmenter =
        Segmenter.fromBytes(Language.JAPANESE, TestFiles.bytes("japanese.model"))) {
      assertFalse(segmenter.hasPos());
      expected = segmenter.segment(text);
    }
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, path)) {
      assertEquals(expected, segmenter.segment(text));
    }
    try (Segmenter segmenter = Segmenter.fromUri(Language.JAPANESE, "file://" + path)) {
      assertEquals(expected, segmenter.segment(text));
    }
  }

  /** The Android library is built without the download of models. */
  @Test
  public void aUrlIsUnsupported() {
    for (String uri : new String[] {"https://example.com/a.model", "http://example.com/a.model"}) {
      LitseaException error =
          assertThrows(LitseaException.class, () -> Segmenter.fromUri(Language.JAPANESE, uri));
      assertEquals(LitseaException.Kind.UNSUPPORTED, error.kind());
    }
  }

  /** The tokens are records, which Android has only from API level 34. */
  @Test
  public void theTokensAreValues() {
    try (Segmenter segmenter =
        Segmenter.fromBytes(Language.JAPANESE, TestFiles.bytes("japanese_pos.model"))) {
      List<Token> tokens = segmenter.segmentWithPos("これはテストです。");
      List<Token> again = segmenter.segmentWithPos("これはテストです。");
      assertEquals(tokens, again);
      assertEquals(tokens.hashCode(), again.hashCode());
      assertNotEquals(tokens.get(0), tokens.get(1));
      assertEquals(
          "Token[surface=これ, start=0, end=2, byteStart=0, byteEnd=6, pos=PRON]",
          tokens.get(0).toString());
      assertNull(segmenter.segmentTokens("これはテストです。").get(0).pos());
      assertThrows(UnsupportedOperationException.class, () -> tokens.remove(0));
    }
  }

  @Test
  public void theErrorsAreThoseOfTheDesktop() throws IOException {
    Path missing = TestFiles.directory().resolve("none.model");
    LitseaException error =
        assertThrows(LitseaException.class, () -> Segmenter.open(Language.JAPANESE, missing));
    assertEquals(LitseaException.Kind.IO, error.kind());
    assertThrows(
        LitseaException.class,
        () -> Segmenter.fromBytes(Language.JAPANESE, new byte[] {(byte) 0xff, 0x00}));
    assertThrows(
        NullPointerException.class,
        () -> SegmenterOptions.builder().userWords(Arrays.asList("雪", null)));

    Segmenter segmenter = Segmenter.fromBytes(Language.JAPANESE, TestFiles.bytes("japanese.model"));
    error = assertThrows(LitseaException.class, () -> segmenter.segmentWithPos("テスト"));
    assertEquals(LitseaException.Kind.POS_UNAVAILABLE, error.kind());
    assertThrows(IllegalArgumentException.class, () -> segmenter.segment("a\ud800b"));
    segmenter.close();
    segmenter.close();
    assertThrows(IllegalStateException.class, () -> segmenter.segment("テスト"));
  }

  /** Threads use one segmenter at once, and a close lets their calls end. */
  @Test(timeout = 120_000)
  public void threadsShareASegmenter() throws Exception {
    Segmenter segmenter =
        Segmenter.fromBytes(Language.JAPANESE, TestFiles.bytes("japanese_pos.model"));
    String text = "東京都に住んでいます。";
    List<Token> expected = segmenter.segmentWithPos(text);
    int threads = 4;
    ExecutorService executor = Executors.newFixedThreadPool(threads);
    try {
      CountDownLatch running = new CountDownLatch(threads);
      List<Future<Integer>> calls = new ArrayList<>();
      for (int i = 0; i < threads; i++) {
        calls.add(
            executor.submit(() -> {
              int ended = 0;
              while (true) {
                try {
                  assertEquals(expected, segmenter.segmentWithPos(text));
                } catch (IllegalStateException closed) {
                  return ended;
                }
                if (ended++ == 0) {
                  running.countDown();
                }
              }
            }));
      }
      running.await();
      segmenter.close();
      for (Future<Integer> call : calls) {
        assertTrue(call.get(1, TimeUnit.MINUTES) > 0);
      }
    } finally {
      executor.shutdownNow();
    }
  }
}
