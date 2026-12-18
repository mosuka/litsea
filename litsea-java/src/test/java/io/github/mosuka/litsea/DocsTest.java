package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;

/**
 * The Java code of the documentation is code that is compiled and run: each {@code java} block of
 * the pages of the binding, in English and in Japanese, and of the READMEs is the example
 * (examples/segment/Segment.java) or lines of {@link DocsExamplesTest}, whose output the tests
 * check. A page that shows code of its own would show code nothing checks. (As the tests of the
 * documentation of Go and .NET.)
 */
class DocsTest {
  private static final Pattern JAVA_BLOCK = Pattern.compile("```java\n(.*?)\n```", Pattern.DOTALL);

  /**
   * The lines of a text, each without the space around it: how a page indents code is not what the
   * test compares.
   */
  private static List<String> trimmedLines(String text) {
    return Arrays.stream(text.replace("\r\n", "\n").split("\n", -1)).map(String::strip).toList();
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

  private static String read(Path path) throws IOException {
    return Files.readString(path).replace("\r\n", "\n");
  }

  @Test
  void theDocumentationQuotesCodeThatRuns() throws IOException {
    String example =
        read(TestSupport.repositoryFile("litsea-java", "examples", "segment", "Segment.java"));
    String examples =
        read(
            TestSupport.repositoryFile(
                "litsea-java",
                "src",
                "test",
                "java",
                "io",
                "github",
                "mosuka",
                "litsea",
                "DocsExamplesTest.java"));
    List<List<String>> sources = List.of(trimmedLines(example), trimmedLines(examples));

    List<Path> pages =
        List.of(
            TestSupport.repositoryFile("docs", "src", "bindings", "java.md"),
            TestSupport.repositoryFile("docs", "ja", "src", "bindings", "java.md"),
            TestSupport.repositoryFile("litsea-java", "README.md"),
            TestSupport.repositoryFile("litsea-java", "README_ja.md"));
    int blocks = 0;
    int whole = 0;
    for (Path page : pages) {
      Matcher matcher = JAVA_BLOCK.matcher(read(page));
      while (matcher.find()) {
        blocks++;
        String code = matcher.group(1);
        assertTrue(
            sources.stream().anyMatch(source -> hasLines(source, trimmedLines(code))),
            page
                + " has Java code that is neither of examples/segment/Segment.java nor of"
                + " DocsExamplesTest.java:\n"
                + code);
        if (code.strip().equals(example.strip())) {
          whole++;
        }
      }
    }
    // The page of each language shows the whole program.
    assertEquals(
        2,
        whole,
        "pages that show the whole of examples/segment/Segment.java (the page in English and in"
            + " Japanese)");
    assertTrue(
        blocks >= 14,
        "the pages have " + blocks + " blocks of Java: the test did not find the pages it expects");
  }
}
