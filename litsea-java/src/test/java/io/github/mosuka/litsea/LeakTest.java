package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledOnOs;
import org.junit.jupiter.api.condition.OS;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.api.parallel.Isolated;

/**
 * The memory of the native library is not seen by the garbage collector: an object the Java library
 * forgets to free stays for good. These tests call what makes such objects many times, and fail
 * when the resident memory of the process has grown by what the objects would take if none were
 * freed. They read it from /proc, so they run on Linux (as the tests of .NET and Go).
 *
 * <p>The heap of Java is of a fixed size, touched when the JVM starts (the {@code argLine} of the
 * pom), and collected before each reading. Isolated, so that the other tests do not grow the memory
 * meanwhile.
 */
@Isolated
@EnabledOnOs(OS.LINUX)
class LeakTest {
  private static final long MEBIBYTE = 1 << 20;

  private static final String TEXT = "東京都に住んでいます。すもももももももものうち。".repeat(10);

  @TempDir Path temp;

  private static long residentMemory() throws IOException {
    String[] fields = Files.readString(Path.of("/proc/self/statm")).trim().split("\\s+");
    return Long.parseLong(fields[1]) * 4096;
  }

  private static void collect() throws InterruptedException {
    for (int i = 0; i < 3; i++) {
      System.gc();
      Thread.sleep(50);
    }
  }

  /** A call that may throw. */
  @FunctionalInterface
  private interface Call {
    void run() throws Exception;
  }

  /**
   * Asserts that the resident memory grows by less than {@code limit} over the calls. A tenth as
   * many calls run first, which make what is made once (the buffers of the library).
   */
  private static void assertFreed(String what, int calls, long limit, Call call) throws Exception {
    assertFreed(what, calls / 10, calls, limit, call);
  }

  /**
   * Asserts that the resident memory grows by less than {@code limit} over the calls, after {@code
   * warmUp} calls that make what is made once: the buffers of the library, and the code the JVM
   * compiles for a call that runs many times, which grows the memory by some MiB once.
   */
  private static void assertFreed(String what, int warmUp, int calls, long limit, Call call)
      throws Exception {
    for (int i = 0; i < warmUp; i++) {
      call.run();
    }
    collect();
    long before = residentMemory();
    for (int i = 0; i < calls; i++) {
      call.run();
    }
    collect();
    long grown = residentMemory() - before;
    assertTrue(
        grown < limit,
        "the memory grew by "
            + grown / MEBIBYTE
            + " MiB over "
            + calls
            + " calls: "
            + what
            + " are not freed");
  }

  /** Runs a call that fails with a failure of the library. */
  private static void failing(Call call) throws Exception {
    try {
      call.run();
    } catch (LitseaException expected) {
      // The failure is what is measured.
    }
  }

  @Test
  void theResultsAreFreed() throws Exception {
    try (Segmenter segmenter =
        Segmenter.open(Language.JAPANESE, TestSupport.model("japanese_pos.model"))) {
      // Enough calls that a leak of the numbers of each result passes the limit.
      assertFreed("the results", 20000, 16 * MEBIBYTE, () -> segmenter.segmentWithPos(TEXT));
    }
  }

  @Test
  void theResultsOfBatchesAreFreed() throws Exception {
    try (Segmenter segmenter =
        Segmenter.open(Language.JAPANESE, TestSupport.model("japanese_pos.model"))) {
      List<String> texts = List.of(TEXT, TEXT, TEXT, TEXT);
      assertFreed(
          "the results of batches",
          1500,
          16 * MEBIBYTE,
          () -> {
            segmenter.segmentBatch(texts);
            segmenter.segmentWithPosBatch(texts);
          });
    }
  }

  @Test
  void theErrorsAreFreed() throws Exception {
    // An error that is not freed takes some tens of bytes: 200000 of them grow the memory by more
    // than the limit.
    FeatureExtractor extractor = new FeatureExtractor(Language.JAPANESE);
    Path missing = Path.of("");
    assertFreed(
        "the errors",
        200_000,
        8 * MEBIBYTE,
        () -> failing(() -> extractor.extract(missing, missing)));
  }

  @Test
  void theUserDictionariesAreFreed() throws Exception {
    // Each its own from the first character: words that share a beginning share memory.
    List<String> words = new ArrayList<>();
    for (int i = 0; i < 200; i++) {
      words.add(i + "語".repeat(300));
    }
    SegmenterOptions options = SegmenterOptions.builder().userWords(words).build();
    SegmenterOptions refused = SegmenterOptions.builder().userWords(words).userWordsGate(2).build();
    // The model is refused after the dictionary is made, and the gate after the words are added.
    assertFreed(
        "the user dictionaries",
        500,
        64 * MEBIBYTE,
        () -> {
          failing(() -> Segmenter.fromBytes(Language.JAPANESE, new byte[0], options));
          failing(() -> Segmenter.fromBytes(Language.JAPANESE, new byte[0], refused));
        });
  }

  @Test
  void closedSegmentersAreFreed() throws Exception {
    byte[] model = Files.readAllBytes(TestSupport.model("japanese.model"));
    assertFreed(
        "the segmenters",
        60,
        64 * MEBIBYTE,
        () -> {
          try (Segmenter segmenter = Segmenter.fromBytes(Language.JAPANESE, model)) {
            segmenter.segment("東京");
          }
        });
  }

  @Test
  void segmentersThatAreNotClosedAreFreedByTheCleaner() throws Exception {
    // The garbage collector does not see the memory of the library, so it would let many
    // segmenters wait for the cleaner, and their peak would be measured: a collection after each
    // call leaves one at a time, as close does. A segmenter that is not freed takes some MiB, so 60
    // of them grow the memory far past the limit.
    byte[] model = Files.readAllBytes(TestSupport.model("japanese.model"));
    assertFreed(
        "the segmenters left to the cleaner",
        60,
        64 * MEBIBYTE,
        () -> {
          Segmenter.fromBytes(Language.JAPANESE, model).segment("東京");
          collect();
        });
  }

  @Test
  void theTrainersAndTheTokensAreFreed() throws Exception {
    Path prefix = temp.resolve("features");
    new FeatureExtractor(Language.JAPANESE)
        .extractTwoStage(
            TestSupport.repositoryFile("litsea-c/tests/corpora/corpus_pos.txt"), prefix);
    assertFreed(
        "the trainers",
        400,
        8 * MEBIBYTE,
        () -> {
          try (TwoStageTrainer trainer = new TwoStageTrainer(1, prefix);
              CancelToken cancel = new CancelToken()) {
            cancel.cancel();
            assertTrue(trainer.isAvailable());
          }
        });
  }

  @Test
  void theMetricsAreFreed() throws Exception {
    Path features = temp.resolve("features.txt");
    new FeatureExtractor(Language.JAPANESE)
        .extract(TestSupport.repositoryFile("litsea-c/tests/corpora/corpus.txt"), features);
    Path model = temp.resolve("model");
    try (PerceptronTrainer trainer = new PerceptronTrainer(0, features)) {
      // The metrics of a training take about a KiB: 10000 of them grow the memory by some MiB
      // past the limit when they are not freed. A training is a short call that the JVM compiles
      // after some thousands of calls: the first 20000 calls take that growth.
      assertFreed("the metrics", 20_000, 10_000, 4 * MEBIBYTE, () -> trainer.train(model));
    }
  }
}
