package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.io.TempDir;

/**
 * The code the pages of the documentation show, run with its output checked, from the root of the
 * repository, as the pages run it. {@link DocsTest} checks that each block of Java of the pages is
 * lines of this file or of the example (examples/segment/Segment.java).
 */
class DocsExamplesTest {
  @TempDir Path temp;

  /** A block of code of a page. */
  @FunctionalInterface
  private interface Code {
    void run() throws Exception;
  }

  /** What the code printed to the standard output. */
  private static String printed(Code code) throws Exception {
    PrintStream original = System.out;
    ByteArrayOutputStream output = new ByteArrayOutputStream();
    System.setOut(new PrintStream(output, true, StandardCharsets.UTF_8));
    try {
      code.run();
    } finally {
      System.setOut(original);
    }
    return output.toString(StandardCharsets.UTF_8).replace("\r\n", "\n");
  }

  /** The example, compiled against the library and run with the arguments the page gives it. */
  @Test
  void theExample() throws Exception {
    Path source = TestSupport.repositoryFile("litsea-java", "examples", "segment", "Segment.java");
    Path classes = temp.resolve("classes");
    JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
    assertEquals(
        0,
        compiler.run(
            null,
            null,
            null,
            "-Xlint:all",
            "-Werror",
            "-classpath",
            System.getProperty("java.class.path"),
            "-d",
            classes.toString(),
            source.toString()),
        "javac");
    try (URLClassLoader loader =
        new URLClassLoader(new URL[] {classes.toUri().toURL()}, getClass().getClassLoader())) {
      Method main = loader.loadClass("Segment").getMethod("main", String[].class);
      String printed =
          printed(() ->
              main.invoke(
                  null,
                  (Object) new String[] {"japanese", "models/japanese_pos.model", "これはテストです。"}));
      assertEquals(
          "0-2\tこれ\tPRON\n2-3\tは\tADP\n3-6\tテスト\tNOUN\n6-8\tです\tAUX\n8-9\t。\tPUNCT\n", printed);
      // Without a text, the example segments that of its source.
      assertEquals(
          "0-2\tこれ\t-\n2-3\tは\t-\n3-6\tテスト\t-\n6-8\tです\t-\n8-9\t。\t-\n",
          printed(() ->
              main.invoke(null, (Object) new String[] {"japanese", "models/japanese.model"})));
    }
  }

  @Test
  void theUsageOfTheReadme() throws Exception {
    String printed =
        printed(() -> {
          try (Segmenter segmenter =
              Segmenter.open(Language.JAPANESE, Path.of("models/japanese.model"))) {
            System.out.println(String.join(" / ", segmenter.segment("これはテストです。")));
          }
        });
    assertEquals("これ / は / テスト / です / 。\n", printed);

    printed =
        printed(() -> {
          try (Segmenter tagger =
              Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"))) {
            for (Token token : tagger.segmentWithPos("これはテストです。")) {
              System.out.println(
                  token.start() + "-" + token.end() + "\t" + token.surface() + "\t" + token.pos());
            }
          }
        });
    assertEquals(
        "0-2\tこれ\tPRON\n2-3\tは\tADP\n3-6\tテスト\tNOUN\n6-8\tです\tAUX\n8-9\t。\tPUNCT\n", printed);
  }

  @Test
  void theOffsetsOfAToken() throws Exception {
    String printed =
        printed(() -> {
          try (Segmenter segmenter =
              Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"))) {
            for (Token token : segmenter.segmentTokens("𠮷野家で食べた")) {
              System.out.println(
                  token.surface()
                      + "\t"
                      + token.start()
                      + "-"
                      + token.end()
                      + "\t"
                      + token.byteStart()
                      + "-"
                      + token.byteEnd());
            }
          }
        });
    assertEquals(
        "𠮷\t0-2\t0-4\n野家\t2-4\t4-10\nで\t4-5\t10-13\n食べ\t5-7\t13-19\nた\t7-8\t19-22\n", printed);
  }

  @Test
  void userWords() throws Exception {
    String printed =
        printed(() -> {
          SegmenterOptions options =
              SegmenterOptions.builder().userWords(List.of("雪だるま", "新幹線")).build();
          try (Segmenter segmenter =
              Segmenter.open(Language.JAPANESE, Path.of("models/japanese.model"), options)) {
            System.out.println(String.join(" / ", segmenter.segment("雪だるまを作る")));
          }
        });
    assertEquals("雪だるま / を / 作る\n", printed);
    // Without the words.
    try (Segmenter plain = Segmenter.open(Language.JAPANESE, TestSupport.model("japanese.model"))) {
      assertEquals("雪 / だる / ま / を / 作る", String.join(" / ", plain.segment("雪だるまを作る")));
    }
  }

  @Test
  void userWordsWithTags() throws Exception {
    String printed =
        printed(() -> {
          SegmenterOptions options =
              SegmenterOptions.builder().userWordTags(Map.of("チャットGPT", Upos.PROPN)).build();
          try (Segmenter segmenter =
              Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"), options)) {
            for (Token token : segmenter.segmentWithPos("チャットGPTを使う")) {
              System.out.println(token.surface() + "\t" + token.pos());
            }
          }
        });
    assertTrue(printed.startsWith("チャットGPT\tPROPN\n"), printed);
  }

  @Test
  void aTraining() throws Exception {
    Path corpus = TestSupport.repositoryFile("litsea-c", "tests", "corpora", "corpus.txt");
    Path model = temp.resolve("japanese.model");
    String printed =
        printed(() -> {
          MulticlassMetrics metrics = Trainer.trainSegmentation(Language.JAPANESE, corpus, model);
          System.out.printf(Locale.ROOT, "Accuracy: %.2f%%%n", metrics.accuracy());
        });
    assertTrue(printed.matches("Accuracy: \\d+\\.\\d\\d%\n"), printed);
    assertTrue(Files.isRegularFile(model));
  }

  @Test
  void aTrainingWithOptions() throws Exception {
    Path corpus = TestSupport.repositoryFile("litsea-c", "tests", "corpora", "corpus_pos.txt");
    Path model = temp.resolve("japanese_pos.model");
    PosTrainingOptions options =
        PosTrainingOptions.builder().epochs(20).featureSet(FeatureSet.FULL).build();
    TwoStageMetrics metrics = Trainer.trainPos(Language.JAPANESE, corpus, model, options);
    assertTrue(metrics.tagging().accuracy() > 90, metrics.toString());
    assertTrue(Files.isRegularFile(model));
  }

  @Test
  @Timeout(value = 120, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
  void stoppingATraining() throws Exception {
    Path corpus = TestSupport.repositoryFile("litsea-c", "tests", "corpora", "corpus.txt");
    Path model = temp.resolve("japanese.model");
    SegmentationTrainingOptions options =
        SegmentationTrainingOptions.builder().epochs(1_000_000_000).build();
    ScheduledExecutorService timer = Executors.newSingleThreadScheduledExecutor();
    try (CancelToken cancel = new CancelToken()) {
      timer.schedule(cancel::cancel, 500, TimeUnit.MILLISECONDS);
      String printed =
          printed(() -> {
            // When another thread calls cancel.cancel(), the training stops,
            // and the model is written as far as it was trained.
            MulticlassMetrics metrics =
                Trainer.trainSegmentation(
                    Language.JAPANESE, List.of(corpus), model, options, cancel);
            if (cancel.isCancelled()) {
              System.out.println("The training was cut short.");
            }
            assertTrue(metrics.numInstances() > 0);
          });
      assertEquals("The training was cut short.\n", printed);
      assertTrue(Files.isRegularFile(model));
    } finally {
      timer.shutdownNow();
    }
  }

  @Test
  void anError() throws Exception {
    String printed =
        printed(() -> {
          try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, Path.of("no/such.model"))) {
            segmenter.segment("これはテストです。");
          } catch (LitseaException e) {
            System.out.println(e.kind());
          }
        });
    assertEquals("IO\n", printed);
  }
}
