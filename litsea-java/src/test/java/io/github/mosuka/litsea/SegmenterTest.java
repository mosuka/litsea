package io.github.mosuka.litsea;

import static io.github.mosuka.litsea.TestSupport.model;
import static io.github.mosuka.litsea.TestSupport.repositoryFile;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.EnumSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/** Segmenting and tagging, compared with the CLI. */
class SegmenterTest {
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
  void theTokensAreThoseOfTheCli() throws IOException {
    List<String> lines =
        Files.readAllLines(
            repositoryFile("litsea-wasm", "tests", "fixtures.tsv"), StandardCharsets.UTF_8);
    Set<Language> languages = EnumSet.noneOf(Language.class);
    int cases = 0;
    for (String line : lines) {
      if (line.isEmpty() || line.startsWith("#")) {
        continue;
      }
      String[] columns = line.split("\t", -1);
      assertEquals(6, columns.length, line);
      Language language = Language.parse(columns[0]);
      String text = columns[4];
      try (Segmenter segmenter =
          Segmenter.open(language, model(columns[1]), userWords(columns[3]))) {
        List<String> got =
            switch (columns[2]) {
              case "seg" -> segmenter.segment(text);
              case "pos" ->
                  segmenter.segmentWithPos(text).stream()
                      .map(t -> t.surface() + "/" + t.pos())
                      .toList();
              default -> throw new IllegalStateException("A fixture has the mode " + columns[2]);
            };
        assertEquals(columns[5], String.join(" ", got), columns[1] + ", " + columns[3]);
      }
      languages.add(language);
      cases++;
    }
    assertEquals(Language.all().size(), languages.size());
    assertTrue(cases >= 19, cases + " fixtures were read");
  }

  @Test
  void theWaysToLoadAModelGiveOneSegmenter() throws IOException {
    Path path = model("japanese.model");
    String text = "すもももももももものうち";
    List<String> expected;
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, path)) {
      expected = segmenter.segment(text);
      assertSame(Language.JAPANESE, segmenter.language());
      assertFalse(segmenter.hasPos());
    }
    try (Segmenter segmenter = Segmenter.fromBytes(Language.JAPANESE, Files.readAllBytes(path))) {
      assertEquals(expected, segmenter.segment(text));
    }
    try (Segmenter segmenter = Segmenter.fromUri(Language.JAPANESE, path.toString())) {
      assertEquals(expected, segmenter.segment(text));
    }
    // `file://` and the path, as Litsea reads it: not the URI of Path.toUri, whose file:///C:/...
    // is no path on Windows.
    String uri = "file://" + path.toAbsolutePath().toString().replace('\\', '/');
    try (Segmenter segmenter = Segmenter.fromUri(Language.JAPANESE, uri)) {
      assertEquals(expected, segmenter.segment(text));
    }
  }

  @Test
  void aTaggingModelTags() {
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model("japanese_pos.model"))) {
      assertTrue(segmenter.hasPos());
      List<Token> tokens = segmenter.segmentWithPos("これはテストです。");
      assertFalse(tokens.isEmpty());
      for (Token token : tokens) {
        assertTrue(token.pos() != null, token.toString());
      }
      for (Token token : segmenter.segmentTokens("これはテストです。")) {
        assertNull(token.pos(), token.toString());
      }
    }
  }

  @Test
  void aSegmentingModelDoesNotTag() {
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model("japanese.model"))) {
      LitseaException error =
          assertThrows(LitseaException.class, () -> segmenter.segmentWithPos("テスト"));
      assertEquals(LitseaException.Kind.POS_UNAVAILABLE, error.kind());
      error =
          assertThrows(LitseaException.class, () -> segmenter.segmentWithPosBatch(List.of("テスト")));
      assertEquals(LitseaException.Kind.POS_UNAVAILABLE, error.kind());
    }
  }

  /**
   * The ranges of a text with a character outside the BMP (two UTF-16 code units, four bytes), a
   * combining mark and spaces: each surface is the text over its UTF-16 range, and the UTF-8 of the
   * text over its byte range.
   */
  @Test
  void theRangesAreInUtf16AndInBytes() {
    String text = "I 😀 café\u0301 and ナイーブ  tests.";
    byte[] utf8 = text.getBytes(StandardCharsets.UTF_8);
    try (Segmenter segmenter = Segmenter.open(Language.ENGLISH, model("english_pos.model"))) {
      for (List<Token> tokens :
          List.of(segmenter.segmentTokens(text), segmenter.segmentWithPos(text))) {
        int start = 0;
        int byteStart = 0;
        for (Token token : tokens) {
          assertEquals(start, token.start(), token.toString());
          assertEquals(byteStart, token.byteStart(), token.toString());
          assertEquals(text.substring(token.start(), token.end()), token.surface());
          assertEquals(
              token.surface(),
              new String(
                  utf8,
                  token.byteStart(),
                  token.byteEnd() - token.byteStart(),
                  StandardCharsets.UTF_8));
          start = token.end();
          byteStart = token.byteEnd();
        }
        assertEquals(text.length(), start);
        assertEquals(utf8.length, byteStart);
      }
    }
  }

  @Test
  void aBatchGivesWhatEachTextGives() {
    List<String> texts = List.of("これはテストです。", "", "すもももももももものうち", "東京都に住む");
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model("japanese_pos.model"))) {
      List<List<String>> words = segmenter.segmentBatch(texts);
      List<List<Token>> tokens = segmenter.segmentWithPosBatch(texts);
      assertEquals(texts.size(), words.size());
      assertEquals(texts.size(), tokens.size());
      for (int i = 0; i < texts.size(); i++) {
        assertEquals(segmenter.segment(texts.get(i)), words.get(i));
        assertEquals(segmenter.segmentWithPos(texts.get(i)), tokens.get(i));
      }
      assertEquals(List.of(), segmenter.segmentBatch(List.of()));
    }
  }

  @Test
  void anEmptyTextHasNoToken() {
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model("japanese.model"))) {
      assertEquals(List.of(), segmenter.segment(""));
      assertEquals(List.of(), segmenter.segmentTokens(""));
    }
  }

  @Test
  void aUserWordIsOneToken() {
    String text = "雪だるまを作った";
    try (Segmenter plain = Segmenter.open(Language.JAPANESE, model("japanese.model"));
        Segmenter withWords =
            Segmenter.open(
                Language.JAPANESE,
                model("japanese.model"),
                SegmenterOptions.builder().userWords(List.of("雪だるま")).build())) {
      assertFalse(plain.segment(text).contains("雪だるま"), plain.segment(text).toString());
      assertTrue(withWords.segment(text).contains("雪だるま"), withWords.segment(text).toString());
    }
  }

  @Test
  void aTaggedUserWordHasItsTag() {
    try (Segmenter segmenter =
        Segmenter.open(
            Language.JAPANESE,
            model("japanese_pos.model"),
            SegmenterOptions.builder().userWordTags(Map.of("雪だるま", Upos.PROPN)).build())) {
      Token token = segmenter.segmentWithPos("雪だるまを作った").get(0);
      assertEquals("雪だるま", token.surface());
      assertSame(Upos.PROPN, token.pos());
    }
  }

  @Test
  void aGateOutOfRangeIsRefusedByTheLibrary() {
    for (double gate : new double[] {-0.1, 1.5, Double.NaN}) {
      SegmenterOptions options =
          SegmenterOptions.builder().userWords(List.of("雪だるま")).userWordsGate(gate).build();
      LitseaException error =
          assertThrows(
              LitseaException.class,
              () -> Segmenter.open(Language.JAPANESE, model("japanese.model"), options));
      assertEquals(LitseaException.Kind.INVALID_ARGUMENT, error.kind(), Double.toString(gate));
    }
    // Also without a word: a bad gate is never ignored.
    SegmenterOptions options = SegmenterOptions.builder().userWordsGate(2).build();
    assertThrows(
        LitseaException.class,
        () -> Segmenter.open(Language.JAPANESE, model("japanese.model"), options));
    try (Segmenter segmenter =
        Segmenter.open(
            Language.JAPANESE,
            model("japanese.model"),
            SegmenterOptions.builder().userWords(List.of("雪だるま")).userWordsGate(0.5).build())) {
      assertFalse(segmenter.segment("雪だるま").isEmpty());
    }
  }

  @Test
  void aModelThatCannotBeReadIsRefused(@TempDir Path directory) throws IOException {
    LitseaException missing =
        assertThrows(
            LitseaException.class,
            () -> Segmenter.open(Language.JAPANESE, directory.resolve("none.model")));
    assertEquals(LitseaException.Kind.IO, missing.kind());

    Path text = directory.resolve("text.model");
    Files.writeString(text, "this is not a model\n");
    assertThrows(LitseaException.class, () -> Segmenter.open(Language.JAPANESE, text));
    assertThrows(
        LitseaException.class,
        () -> Segmenter.fromBytes(Language.JAPANESE, new byte[] {(byte) 0xff, 0x00}));
  }

  @Test
  void theArgumentsAreCheckedByJava() {
    Path path = model("japanese.model");
    assertThrows(NullPointerException.class, () -> Segmenter.open(null, path));
    assertThrows(NullPointerException.class, () -> Segmenter.open(Language.JAPANESE, null));
    assertThrows(NullPointerException.class, () -> Segmenter.open(Language.JAPANESE, path, null));
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, path)) {
      assertThrows(NullPointerException.class, () -> segmenter.segment(null));
      assertThrows(IllegalArgumentException.class, () -> segmenter.segment("a\ud800b"));
      List<String> withNull = new ArrayList<>();
      withNull.add("テスト");
      withNull.add(null);
      assertThrows(NullPointerException.class, () -> segmenter.segmentBatch(withNull));
    }
    assertThrows(
        NullPointerException.class,
        () -> SegmenterOptions.builder().userWordTags(Map.of("雪", Upos.NOUN)).userWords(null));
  }

  @Test
  void aClosedSegmenterRefusesCalls() {
    Segmenter segmenter = Segmenter.open(Language.JAPANESE, model("japanese.model"));
    segmenter.close();
    segmenter.close();
    assertThrows(IllegalStateException.class, () -> segmenter.segment("テスト"));
    assertThrows(IllegalStateException.class, () -> segmenter.segmentBatch(List.of("テスト")));
  }
}
