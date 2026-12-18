package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;

/** Extracting features and training, with the three trainers, and stopping a training. */
class TrainingTest {
  /** A text of the corpus that a model trained on it segments. */
  private static final String JAPANESE_TEXT = "これはテストです。";

  /** The corpora of the tests of the C API, which every binding reads. */
  private static final Path CORPUS =
      TestSupport.repositoryFile("litsea-c/tests/corpora/corpus.txt");

  private static final Path CORPUS_POS =
      TestSupport.repositoryFile("litsea-c/tests/corpora/corpus_pos.txt");

  @TempDir Path temp;

  /** The features of the corpus, written with the options. */
  private Path extracted(String name, boolean tsv, boolean tagFree) {
    Path features = temp.resolve(name);
    new FeatureExtractor(Language.JAPANESE).extract(CORPUS, features, tsv, tagFree);
    return features;
  }

  private Path extracted() {
    return extracted("features.txt", false, false);
  }

  /** Asserts that the file is a model that segments and, when {@code withPos} is set, tags. */
  private static void assertModel(Path path, boolean withPos) {
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, path)) {
      assertEquals(JAPANESE_TEXT, String.join("", segmenter.segment(JAPANESE_TEXT)));
      assertEquals(withPos, segmenter.hasPos());
    }
  }

  /** Asserts that the call fails with a {@link LitseaException} of the kind. */
  private static void assertKind(LitseaException.Kind kind, Executable call) {
    LitseaException error = assertThrows(LitseaException.class, call);
    assertEquals(kind, error.kind(), error.getMessage());
  }

  private static long sum(MulticlassMetrics metrics) {
    return metrics.goldPerClass().values().stream().mapToLong(Long::longValue).sum();
  }

  @Test
  void trainingASegmentationModel() {
    try (Trainer trainer = new Trainer(0.01, 50, extracted())) {
      Path model = temp.resolve("japanese.model");
      BinaryMetrics metrics = trainer.train(model);
      assertTrue(
          metrics.numInstances() > 0
              && metrics.truePositives()
                      + metrics.falsePositives()
                      + metrics.falseNegatives()
                      + metrics.trueNegatives()
                  == metrics.numInstances(),
          "the metrics do not add up: " + metrics);
      for (double percent :
          new double[] {metrics.accuracy(), metrics.precision(), metrics.recall()}) {
        assertTrue(
            percent > 50 && percent <= 100,
            "a share is not a percentage of a model that learned: " + metrics);
      }
      assertModel(model, false);

      // On from the model.
      trainer.loadModel(model.toString());
      Path again = temp.resolve("again.model");
      trainer.train(again);
      assertModel(again, false);

      assertKind(LitseaException.Kind.IO, () -> trainer.loadModel("no/such.model"));
      assertKind(
          LitseaException.Kind.IO,
          () -> trainer.train(temp.resolve("no/such/directory/japanese.model")));
    }
  }

  @Test
  void trainingAPerceptronModel() throws IOException {
    try (PerceptronTrainer trainer = new PerceptronTrainer(3, extracted())) {
      Path model = temp.resolve("perceptron.model");
      MulticlassMetrics metrics = trainer.train(model);
      assertTrue(
          metrics.numInstances() > 0 && sum(metrics) == metrics.numInstances(),
          "the metrics do not add up: " + metrics);
      // A perceptron model is no model a segmenter reads; the trainer reads it back.
      assertTrue(Files.size(model) > 0, "the model is empty");
      trainer.loadModel(model.toString());
      Path again = temp.resolve("again.model");
      trainer.train(again);
      assertTrue(Files.isRegularFile(again), "the training from the model wrote no model");
      assertKind(LitseaException.Kind.IO, () -> trainer.loadModel("no/such.model"));
    }
  }

  @Test
  void trainingATwoStageModel() {
    Path prefix = temp.resolve("features");
    new FeatureExtractor(Language.JAPANESE).extractTwoStage(CORPUS_POS, prefix);
    try (TwoStageTrainer trainer = new TwoStageTrainer(5, prefix)) {
      assertTrue(trainer.isAvailable(), "a new trainer cannot train");
      Path model = temp.resolve("japanese_pos.model");
      TwoStageMetrics metrics = trainer.train(model);
      assertEquals(Set.of("B", "O"), metrics.segmentation().goldPerClass().keySet());
      assertTrue(
          metrics.tagging().goldPerClass().size() >= 3,
          "the classes of the tagging are " + metrics.tagging().goldPerClass().keySet());
      for (MulticlassMetrics stage : List.of(metrics.segmentation(), metrics.tagging())) {
        for (String label : stage.goldPerClass().keySet()) {
          long correct = stage.correctPerClass().get(label);
          assertTrue(
              correct <= stage.predictedPerClass().get(label)
                  && correct <= stage.goldPerClass().get(label),
              "the numbers of the class " + label + " do not fit: " + stage);
        }
        assertTrue(
            sum(stage) == stage.numInstances()
                && stage.accuracy() > 50
                && stage.macroPrecision() > 0
                && stage.macroRecall() > 0,
            "the metrics of a stage do not fit: " + stage);
      }
      assertModel(model, true);

      assertFalse(trainer.isAvailable(), "a trainer that has trained can train again");
      assertKind(LitseaException.Kind.INVALID_ARGUMENT, () -> trainer.train(model));
    }
  }

  /** Each option reaches the library: it changes the features, or fails the call. */
  @Test
  void theOptionsOfATraining() throws IOException {
    String plain = Files.readString(extracted());
    String tagFree = Files.readString(extracted("tag-free.txt", false, true));
    assertTrue(!tagFree.isEmpty(), "tagFree writes no features");
    assertNotEquals(plain, tagFree, "tagFree does not change the features");

    // The corpus with tabs between its words has the same features.
    Path tabs = temp.resolve("corpus.tsv");
    Files.writeString(tabs, Files.readString(CORPUS).replace(' ', '\t'));
    Path features = temp.resolve("tsv.txt");
    new FeatureExtractor(Language.JAPANESE).extract(tabs, features, true, false);
    assertEquals(
        plain,
        Files.readString(features),
        "the features of a corpus with tabs are not those of the one with spaces");

    FeatureExtractor extractor = new FeatureExtractor(Language.JAPANESE);
    Path defaults = temp.resolve("defaults");
    extractor.extractTwoStage(CORPUS_POS, defaults);
    Path fast = temp.resolve("fast");
    extractor.extractTwoStage(CORPUS_POS, fast, FeatureSet.FAST, false);
    Path full = temp.resolve("full");
    extractor.extractTwoStage(CORPUS_POS, full, FeatureSet.FULL, false);
    String stage2 = Files.readString(Path.of(defaults + ".stage2"));
    assertEquals(
        Files.readString(Path.of(fast + ".stage2")),
        stage2,
        "the default feature set is not FeatureSet.FAST");
    assertTrue(
        Files.readString(Path.of(full + ".stage2")).length() > stage2.length(),
        "FeatureSet.FULL does not write more features than FeatureSet.FAST");

    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT, () -> new TwoStageTrainer(1, 0.4, defaults).close());
    new TwoStageTrainer(1, 1.0, defaults).close();
  }

  @Test
  void trainingsThatCannotStart() {
    Path features = temp.resolve("features.txt");
    Path missing = Path.of("no/such.txt");
    FeatureExtractor extractor = new FeatureExtractor(Language.JAPANESE);
    assertKind(LitseaException.Kind.IO, () -> extractor.extract(missing, features));
    assertKind(LitseaException.Kind.IO, () -> extractor.extractTwoStage(missing, features));
    assertThrows(NullPointerException.class, () -> new FeatureExtractor(null));
    assertThrows(NullPointerException.class, () -> extractor.extract(null, features));
    assertThrows(
        NullPointerException.class,
        () -> extractor.extractTwoStage(CORPUS_POS, features, null, false));

    assertKind(LitseaException.Kind.IO, () -> new Trainer(0.01, 1, missing).close());
    assertKind(LitseaException.Kind.IO, () -> new PerceptronTrainer(1, missing).close());
    assertKind(LitseaException.Kind.IO, () -> new TwoStageTrainer(1, Path.of("no/such")).close());
    assertThrows(NullPointerException.class, () -> new Trainer(0.01, 1, null).close());
    Path extracted = extracted();
    // Path.of refuses a lone surrogate on Linux, before Litsea sees it: a URI is a string, which
    // Litsea checks itself.
    try (PerceptronTrainer trainer = new PerceptronTrainer(1, extracted)) {
      assertThrows(IllegalArgumentException.class, () -> trainer.loadModel("\ud800"));
    }
    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT, () -> new Trainer(0.01, -1, extracted).close());
    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT, () -> new PerceptronTrainer(-1, extracted).close());
  }

  /**
   * Cancelling is no failure: the training stops, and writes its model.
   *
   * <p>A training that does not stop keeps its thread in the native library, where a timeout of
   * JUnit on that thread cannot reach it: the timeouts of the trainings run the test on a thread of
   * its own, and fail it while that thread is stuck.
   */
  @Test
  @Timeout(value = 120, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
  void aCancelTokenStopsATraining() throws Exception {
    Path features = extracted();
    try (PerceptronTrainer trainer = new PerceptronTrainer(1_000_000_000, features);
        CancelToken cancel = new CancelToken()) {
      // Before the training.
      cancel.cancel();
      assertTrue(cancel.isCancelled());
      Path first = temp.resolve("first.model");
      assertTrue(trainer.train(first, cancel).numInstances() > 0);
      assertTrue(Files.isRegularFile(first), "a cancelled training wrote no model");

      // While it trains.
      cancel.reset();
      assertFalse(cancel.isCancelled());
      Path model = temp.resolve("perceptron.model");
      CompletableFuture<MulticlassMetrics> training =
          CompletableFuture.supplyAsync(() -> trainer.train(model, cancel));
      Thread.sleep(500);
      assertFalse(training.isDone(), "a training of a billion epochs ended");
      cancel.cancel();
      MulticlassMetrics metrics = training.get(1, TimeUnit.MINUTES);
      assertTrue(metrics.numInstances() > 0);
      assertTrue(Files.isRegularFile(model), "the model was not written");
    }
  }

  /**
   * The calls on a trainer take turns, and a {@link PerceptronTrainer#close} does not wait for the
   * one that trains, which goes on to its end.
   */
  @Test
  @Timeout(value = 180, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
  void theCallsOnATrainerTakeTurns() throws Exception {
    Path model = temp.resolve("perceptron.model");
    PerceptronTrainer trainer = new PerceptronTrainer(1_000_000_000, extracted());
    ExecutorService executor = Executors.newFixedThreadPool(2);
    try (CancelToken cancel = new CancelToken()) {
      Future<MulticlassMetrics> training = executor.submit(() -> trainer.train(model, cancel));
      long deadline = System.nanoTime() + TimeUnit.MINUTES.toNanos(1);
      while (!trainer.handle().isCalled()) {
        assertTrue(System.nanoTime() < deadline, "the training did not start in a minute");
        assertFalse(training.isDone(), "the training ended at once");
        Thread.sleep(1);
      }

      Future<?> loading = executor.submit(() -> trainer.loadModel("no/such.model"));
      Thread.sleep(200);
      assertFalse(loading.isDone(), "a call did not wait for the one that trains");
      trainer.close();
      assertTrue(trainer.handle().isCalled(), "a close ended the training");
      cancel.cancel();
      MulticlassMetrics metrics = training.get(1, TimeUnit.MINUTES);
      assertTrue(metrics.numInstances() > 0);
      // The call that waited runs after the close.
      Throwable error =
          assertThrows(
                  java.util.concurrent.ExecutionException.class,
                  () -> loading.get(1, TimeUnit.MINUTES))
              .getCause();
      assertTrue(error instanceof IllegalStateException, String.valueOf(error));
      assertTrue(Files.isRegularFile(model), "the model was not written");
    } finally {
      executor.shutdownNow();
    }
  }

  /** The trainers and the token refuse calls after {@code close}. */
  @Test
  void closedTrainersRefuseCalls() {
    Path features = extracted();
    Path prefix = temp.resolve("features");
    new FeatureExtractor(Language.JAPANESE).extractTwoStage(CORPUS_POS, prefix);
    Path model = temp.resolve("model");

    Trainer trainer = new Trainer(0.01, 1, features);
    trainer.close();
    trainer.close();
    assertThrows(IllegalStateException.class, () -> trainer.loadModel(model.toString()));
    assertThrows(IllegalStateException.class, () -> trainer.train(model));

    PerceptronTrainer perceptron = new PerceptronTrainer(1, features);
    perceptron.close();
    assertThrows(IllegalStateException.class, () -> perceptron.loadModel(model.toString()));
    assertThrows(IllegalStateException.class, () -> perceptron.train(model));

    TwoStageTrainer twoStage = new TwoStageTrainer(1, prefix);
    twoStage.close();
    assertThrows(IllegalStateException.class, twoStage::isAvailable);
    assertThrows(IllegalStateException.class, () -> twoStage.train(model));

    CancelToken cancel = new CancelToken();
    cancel.close();
    assertThrows(IllegalStateException.class, cancel::cancel);
    try (PerceptronTrainer open = new PerceptronTrainer(1, features)) {
      assertThrows(IllegalStateException.class, () -> open.train(model, cancel));
    }
    assertFalse(Files.exists(model));
  }
}
