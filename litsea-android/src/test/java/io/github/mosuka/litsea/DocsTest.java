package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.junit.Test;

/**
 * The code of the documentation is code that runs on a device: each block of Kotlin and Java of the
 * pages of the Android library, in English and in Japanese, and of the READMEs is lines of the
 * example (example/) or of the tests of the examples (DocsExamplesTest.kt and
 * DocsJavaExamplesTest.java), but for the block that adds the dependency. (As DocsTest of
 * litsea-java.)
 */
public class DocsTest {
  private static final Pattern BLOCK =
      Pattern.compile("```(?:kotlin|java)\n(.*?)\n```", Pattern.DOTALL);

  private static final Path REPOSITORY = Paths.get(System.getProperty("litsea.repository"));

  private static String read(String path) throws IOException {
    byte[] bytes = Files.readAllBytes(REPOSITORY.resolve(path));
    return new String(bytes, StandardCharsets.UTF_8).replace("\r\n", "\n");
  }

  /**
   * The lines of a text, each without the space around it: how a page indents code is not what the
   * test compares.
   */
  private static List<String> trimmedLines(String text) {
    List<String> lines = new ArrayList<>();
    for (String line : text.split("\n", -1)) {
      lines.add(line.trim());
    }
    return lines;
  }

  /** Whether the lines of a block follow each other somewhere in the lines of a source. */
  private static boolean hasLines(List<String> source, List<String> block) {
    for (int start = 0; start + block.size() <= source.size(); start++) {
      if (source.subList(start, start + block.size()).equals(block)) {
        return true;
      }
    }
    return false;
  }

  @Test
  public void theDocumentationQuotesCodeThatRuns() throws IOException {
    String tests = "litsea-android/src/androidTest/";
    String classes = "io/github/mosuka/litsea/";
    List<List<String>> sources = new ArrayList<>();
    for (String source :
        new String[] {
          tests + "kotlin/" + classes + "DocsExamplesTest.kt",
          tests + "java/" + classes + "DocsJavaExamplesTest.java",
          "litsea-android/example/src/main/kotlin/" + classes + "example/DemoViewModel.kt",
        }) {
      sources.add(trimmedLines(read(source)));
    }

    int blocks = 0;
    int dependencies = 0;
    for (String page :
        new String[] {
          "docs/src/bindings/android.md",
          "docs/ja/src/bindings/android.md",
          "litsea-android/README.md",
          "litsea-android/README_ja.md",
        }) {
      Matcher matcher = BLOCK.matcher(read(page));
      while (matcher.find()) {
        String code = matcher.group(1);
        if (code.startsWith("dependencies {\n")) {
          dependencies++;
          continue;
        }
        blocks++;
        boolean found = false;
        for (List<String> source : sources) {
          found |= hasLines(source, trimmedLines(code));
        }
        assertTrue(
            page + " has code that is neither of the example nor of its tests:\n" + code, found);
      }
    }
    assertEquals("blocks that add the dependency", 4, dependencies);
    assertTrue(
        "the pages have " + blocks + " blocks: the test did not find the pages it expects",
        blocks >= 14);
  }
}
