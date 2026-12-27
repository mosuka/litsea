package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.List;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.function.Executable;
import org.junit.jupiter.api.io.TempDir;

/** The three trainings of {@link Trainer}, their options, and stopping them. */
class TrainingTest {
  /** A text of the corpus that a model trained on it segments. */
  private static final String JAPANESE_TEXT = "これはテストです。";

  /** The corpora of the tests of the C API, which every binding reads. */
  private static final Path CORPUS =
      TestSupport.repositoryFile("litsea-c/tests/corpora/corpus.txt");

  private static final Path CORPUS_POS =
      TestSupport.repositoryFile("litsea-c/tests/corpora/corpus_pos.txt");

  @TempDir Path temp;

  /** A training with the default options. */
  @FunctionalInterface
  private interface Training {
    Object train(Language language, List<Path> corpora, Path model, CancelToken cancel);
  }

  /** The three trainings. */
  private static final List<Training> TRAININGS =
      List.of(
          (language, corpora, model, cancel) ->
              Trainer.trainSegmentation(
                  language, corpora, model, SegmentationTrainingOptions.defaults(), cancel),
          (language, corpora, model, cancel) ->
              Trainer.trainPos(language, corpora, model, PosTrainingOptions.defaults(), cancel),
          (language, corpora, model, cancel) ->
              Trainer.trainAdaBoost(
                  language, corpora, model, AdaBoostTrainingOptions.defaults(), cancel));

  /** Asserts that the file is a model that segments and, when {@code withPos} is set, tags. */
  private static void assertModel(Path path, boolean withPos) {
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, path)) {
      assertEquals(JAPANESE_TEXT, String.join("", segmenter.segment(JAPANESE_TEXT)));
      assertEquals(withPos, segmenter.hasPos());
    }
  }

  /**
   * Asserts that the file is, byte for byte, the model the CLI trains under a name of
   * litsea-c/tests/corpora/models.tsv.
   */
  private static void assertModelOfTheCli(Path path, String name) throws Exception {
    String[] columns =
        Files.readAllLines(TestSupport.repositoryFile("litsea-c/tests/corpora/models.tsv")).stream()
            .map(line -> line.split("\t", -1))
            .filter(line -> line[0].equals(name))
            .findFirst()
            .orElseThrow();
    byte[] hash = MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(path));
    assertEquals(
        columns[3],
        HexFormat.of().formatHex(hash),
        "the model is not that of `litsea train " + columns[2] + "`");
  }

  private static void assertStage(MulticlassMetrics stage) {
    for (String label : stage.goldPerClass().keySet()) {
      long correct = stage.correctPerClass().get(label);
      assertTrue(
          correct <= stage.predictedPerClass().get(label)
              && correct <= stage.goldPerClass().get(label),
          "the numbers of the class " + label + " do not fit: " + stage);
    }
    assertTrue(
        stage.numInstances() > 0
            && stage.goldPerClass().values().stream().mapToLong(Long::longValue).sum()
                == stage.numInstances()
            && stage.accuracy() > 90
            && stage.macroPrecision() > 0
            && stage.macroRecall() > 0,
        "the metrics do not fit: " + stage);
  }

  /** Asserts that the call fails with a {@link LitseaException} of the kind. */
  private static void assertKind(LitseaException.Kind kind, Executable call) {
    LitseaException error = assertThrows(LitseaException.class, call);
    assertEquals(kind, error.kind(), error.getMessage());
  }

  @Test
  void trainingASegmentationModel() throws Exception {
    Path model = temp.resolve("japanese.model");
    MulticlassMetrics metrics = Trainer.trainSegmentation(Language.JAPANESE, CORPUS, model);
    assertModelOfTheCli(model, "segmentation");
    assertModel(model, false);
    assertEquals(Set.of("B", "O"), metrics.goldPerClass().keySet());
    assertStage(metrics);

    Trainer.trainSegmentation(
        Language.JAPANESE,
        CORPUS,
        model,
        SegmentationTrainingOptions.builder()
            .epochs(3)
            .prune(40)
            .tagFree(true)
            .format(CorpusFormat.SPACE)
            .build());
    assertModelOfTheCli(model, "segmentation_options");
    assertModel(model, false);
  }

  /** The corpora are trained on together, in their order, and each can have a format of its own. */
  @Test
  void trainingOnSeveralCorpora() throws Exception {
    List<String> lines = Files.readAllLines(CORPUS);
    Path spaces = Files.write(temp.resolve("1.txt"), lines.subList(0, 7));
    Path tabs =
        Files.write(
            temp.resolve("2.tsv"),
            lines.subList(7, lines.size()).stream().map(line -> line.replace(' ', '\t')).toList());
    Path model = temp.resolve("japanese.model");
    Trainer.trainSegmentation(
        Language.JAPANESE,
        List.of(spaces, tabs),
        model,
        SegmentationTrainingOptions.defaults(),
        null);
    assertModelOfTheCli(model, "segmentation");
    String read = Files.readString(model);

    // With tabs, a line that has none is one word.
    Trainer.trainSegmentation(
        Language.JAPANESE,
        List.of(spaces, tabs),
        model,
        SegmentationTrainingOptions.builder().format(CorpusFormat.TSV).build(),
        null);
    assertNotEquals(read, Files.readString(model), "the format does not change how they are read");
  }

  @Test
  void trainingAPosModel() throws Exception {
    Path model = temp.resolve("japanese_pos.model");
    TwoStageMetrics metrics = Trainer.trainPos(Language.JAPANESE, CORPUS_POS, model);
    assertModelOfTheCli(model, "pos");
    assertModel(model, true);
    assertEquals(Set.of("B", "O"), metrics.segmentation().goldPerClass().keySet());
    assertStage(metrics.segmentation());
    assertTrue(metrics.tagging().goldPerClass().containsKey("NOUN"), metrics.toString());
    assertStage(metrics.tagging());

    Trainer.trainPos(
        Language.JAPANESE,
        CORPUS_POS,
        model,
        PosTrainingOptions.builder()
            .epochs(3)
            .featureSet(FeatureSet.FULL)
            .dominance(0.8)
            .format(CorpusFormat.SPACE)
            .build());
    assertModelOfTheCli(model, "pos_options");
    assertModel(model, true);
  }

  /** Trains by boosting, and gives the lines of the model. */
  private List<String> boosted(AdaBoostTrainingOptions.Builder options) throws IOException {
    Path model = temp.resolve("boosted.model");
    Trainer.trainAdaBoost(Language.JAPANESE, CORPUS, model, options.build());
    return Files.readAllLines(model);
  }

  @Test
  void trainingABoostedModel() throws IOException {
    Path model = temp.resolve("japanese.model");
    BinaryMetrics metrics = Trainer.trainAdaBoost(Language.JAPANESE, CORPUS, model);
    assertModel(model, false);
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

    // Each option changes the model.
    List<String> all = Files.readAllLines(model);
    assertTrue(
        boosted(AdaBoostTrainingOptions.builder().threshold(0.1)).size() < all.size(),
        "a high threshold does not make a smaller model");
    assertNotEquals(all, boosted(AdaBoostTrainingOptions.builder().tagFree(true)));
    // With tabs, the corpus has one word on each line.
    assertKind(
        LitseaException.Kind.PARSE,
        () -> boosted(AdaBoostTrainingOptions.builder().format(CorpusFormat.TSV)));
    List<String> three = boosted(AdaBoostTrainingOptions.builder().iterations(3));
    assertTrue(three.size() < all.size(), "three rounds do not make a smaller model");
    Path base = Files.write(temp.resolve("base.model"), three);
    assertTrue(
        boosted(AdaBoostTrainingOptions.builder().iterations(3).baseModel(base.toString())).size()
            > three.size(),
        "the training does not go on from the base model");
    assertKind(
        LitseaException.Kind.IO,
        () -> boosted(AdaBoostTrainingOptions.builder().baseModel("no/such.model")));
    assertThrows(
        IllegalArgumentException.class,
        () -> boosted(AdaBoostTrainingOptions.builder().baseModel("\ud800")));
  }

  /** The options are what the builder was given, and the defaults those of the CLI. */
  @Test
  void theOptionsOfATraining() {
    SegmentationTrainingOptions segmentation = SegmentationTrainingOptions.defaults();
    assertEquals(10, segmentation.epochs());
    assertFalse(segmentation.tagFree());
    assertEquals(0, segmentation.prune());
    assertEquals(CorpusFormat.AUTO, segmentation.format());
    PosTrainingOptions pos = PosTrainingOptions.defaults();
    assertEquals(10, pos.epochs());
    assertEquals(FeatureSet.FAST, pos.featureSet());
    assertEquals(0.99, pos.dominance());
    assertEquals(CorpusFormat.AUTO, pos.format());
    AdaBoostTrainingOptions boosting = AdaBoostTrainingOptions.defaults();
    assertEquals(100, boosting.iterations());
    assertEquals(0.01, boosting.threshold());
    assertFalse(boosting.tagFree());
    assertTrue(boosting.baseModel().isEmpty());
    assertEquals(CorpusFormat.AUTO, boosting.format());

    // A builder that goes on does not change the options it has built.
    SegmentationTrainingOptions.Builder builder = SegmentationTrainingOptions.builder().epochs(3);
    SegmentationTrainingOptions built = builder.build();
    builder.epochs(4).prune(5);
    assertArrayEquals(new int[] {3, 0}, new int[] {built.epochs(), built.prune()});
    assertThrows(
        NullPointerException.class, () -> SegmentationTrainingOptions.builder().format(null));
    assertThrows(NullPointerException.class, () -> PosTrainingOptions.builder().featureSet(null));
    assertThrows(NullPointerException.class, () -> PosTrainingOptions.builder().format(null));
    assertThrows(
        NullPointerException.class, () -> AdaBoostTrainingOptions.builder().baseModel(null));
    assertThrows(NullPointerException.class, () -> AdaBoostTrainingOptions.builder().format(null));
  }

  @Test
  void trainingsThatCannotStart() throws IOException {
    Path model = temp.resolve("japanese.model");
    Path missing = Path.of("no/such.txt");
    Path nowhere = temp.resolve("no/such/directory/japanese.model");
    String text = "これ/PRON は/ADP\nテスト です/AUX\n";
    Path mixed = Files.writeString(temp.resolve("mixed.txt"), text);
    Language ja = Language.JAPANESE;
    List<Path> corpora = List.of(CORPUS_POS);
    for (Training training : TRAININGS) {
      assertKind(
          LitseaException.Kind.IO,
          () -> training.train(ja, List.of(CORPUS_POS, missing), model, null));
      assertKind(LitseaException.Kind.IO, () -> training.train(ja, corpora, nowhere, null));
      assertKind(LitseaException.Kind.PARSE, () -> training.train(ja, List.of(mixed), model, null));
      assertKind(
          LitseaException.Kind.INVALID_ARGUMENT, () -> training.train(ja, List.of(), model, null));
      // A file that is no model is not replaced.
      assertKind(
          LitseaException.Kind.INVALID_ARGUMENT, () -> training.train(ja, corpora, mixed, null));
      assertEquals(text, Files.readString(mixed));
      assertThrows(NullPointerException.class, () -> training.train(null, corpora, model, null));
      assertThrows(NullPointerException.class, () -> training.train(ja, null, model, null));
      assertThrows(
          NullPointerException.class,
          () -> training.train(ja, java.util.Collections.singletonList(null), model, null));
      assertThrows(NullPointerException.class, () -> training.train(ja, corpora, null, null));
    }
    assertThrows(
        NullPointerException.class, () -> Trainer.trainSegmentation(ja, CORPUS, model, null));
    assertThrows(NullPointerException.class, () -> Trainer.trainPos(ja, CORPUS_POS, model, null));
    assertThrows(NullPointerException.class, () -> Trainer.trainAdaBoost(ja, CORPUS, model, null));
    // The corpus has no tags.
    assertKind(LitseaException.Kind.INVALID_ARGUMENT, () -> Trainer.trainPos(ja, CORPUS, model));
    for (int epochs : new int[] {0, -1}) {
      assertKind(
          LitseaException.Kind.INVALID_ARGUMENT,
          () ->
              Trainer.trainSegmentation(
                  ja, CORPUS, model, SegmentationTrainingOptions.builder().epochs(epochs).build()));
      assertKind(
          LitseaException.Kind.INVALID_ARGUMENT,
          () ->
              Trainer.trainPos(
                  ja, CORPUS_POS, model, PosTrainingOptions.builder().epochs(epochs).build()));
    }
    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT,
        () ->
            Trainer.trainSegmentation(
                ja, CORPUS, model, SegmentationTrainingOptions.builder().prune(-1).build()));
    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT,
        () ->
            Trainer.trainPos(
                ja, CORPUS_POS, model, PosTrainingOptions.builder().dominance(0.4).build()));
    assertKind(
        LitseaException.Kind.INVALID_ARGUMENT,
        () ->
            Trainer.trainAdaBoost(
                ja, CORPUS, model, AdaBoostTrainingOptions.builder().iterations(-1).build()));
    assertFalse(Files.exists(model), "a training that did not start wrote a model");
  }

  /**
   * Cancelling is no failure: the training stops, and writes its model as far as it was trained.
   *
   * <p>A training that does not stop keeps its thread in the native library, where a timeout of
   * JUnit on that thread cannot reach it: the timeout runs the test on a thread of its own, and
   * fails it while that thread is stuck.
   */
  @Test
  @Timeout(value = 120, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
  void aCancelTokenStopsATraining() throws Exception {
    Path model = temp.resolve("japanese.model");
    Path posModel = temp.resolve("japanese_pos.model");
    try (CancelToken cancel = new CancelToken()) {
      // Before the training, which then has no model to write.
      cancel.cancel();
      assertTrue(cancel.isCancelled());
      for (Training training : TRAININGS) {
        assertKind(
            LitseaException.Kind.RUNTIME,
            () -> training.train(Language.JAPANESE, List.of(CORPUS_POS), model, cancel));
      }
      assertFalse(Files.exists(model), "a training that learned nothing wrote a model");

      // While they train.
      cancel.reset();
      assertFalse(cancel.isCancelled());
      CompletableFuture<MulticlassMetrics> segmentation =
          CompletableFuture.supplyAsync(() ->
              Trainer.trainSegmentation(
                  Language.JAPANESE,
                  List.of(CORPUS),
                  model,
                  SegmentationTrainingOptions.builder().epochs(1_000_000_000).build(),
                  cancel));
      CompletableFuture<TwoStageMetrics> pos =
          CompletableFuture.supplyAsync(() ->
              Trainer.trainPos(
                  Language.JAPANESE,
                  List.of(CORPUS_POS),
                  posModel,
                  PosTrainingOptions.builder().epochs(1_000_000_000).build(),
                  cancel));
      Thread.sleep(500);
      assertFalse(segmentation.isDone(), "a training of a billion epochs ended");
      assertFalse(pos.isDone(), "a training of a billion epochs ended");
      cancel.cancel();
      assertStage(segmentation.get(1, TimeUnit.MINUTES));
      assertStage(pos.get(1, TimeUnit.MINUTES).segmentation());
      assertModel(model, false);
      assertModel(posModel, true);
    }
  }

  /** A token that is closed is refused, and one that is closed during a training still stops it. */
  @Test
  @Timeout(value = 120, threadMode = Timeout.ThreadMode.SEPARATE_THREAD)
  void aClosedTokenIsRefused() throws Exception {
    Path model = temp.resolve("japanese.model");
    CancelToken closed = new CancelToken();
    closed.close();
    closed.close();
    assertThrows(IllegalStateException.class, closed::cancel);
    for (Training training : TRAININGS) {
      assertThrows(
          IllegalStateException.class,
          () -> training.train(Language.JAPANESE, List.of(CORPUS_POS), model, closed));
    }
    assertFalse(Files.exists(model));

    CancelToken cancel = new CancelToken();
    CompletableFuture<MulticlassMetrics> training =
        CompletableFuture.supplyAsync(() ->
            Trainer.trainSegmentation(
                Language.JAPANESE,
                List.of(CORPUS),
                model,
                SegmentationTrainingOptions.builder().epochs(1_000_000_000).build(),
                cancel));
    Thread.sleep(500);
    cancel.cancel();
    cancel.close();
    assertStage(training.get(1, TimeUnit.MINUTES));
    assertModel(model, false);
  }
}
