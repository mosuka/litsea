package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.IOException;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import java.util.Collections;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Training on a device, in the files of the app. */
@RunWith(AndroidJUnit4.class)
public class TrainingTest {
  private static final String TEXT = "これはテストです。";

  /**
   * Asserts that the file is, byte for byte, the model the CLI trains under a name of models.tsv
   * (litsea-c/tests/corpora): a training on a device gives the model of a desktop.
   */
  private static void assertModelOfTheCli(Path model, String name)
      throws IOException, GeneralSecurityException {
    for (String line : TestFiles.text("models.tsv").split("\\R")) {
      String[] columns = line.split("\t", -1);
      if (columns[0].equals(name)) {
        byte[] hash = MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(model));
        assertEquals(columns[3], String.format("%064x", new BigInteger(1, hash)));
        return;
      }
    }
    throw new AssertionError("models.tsv has no " + name);
  }

  @Test
  public void trainingASegmentationModel() throws Exception {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus.txt");
    Path model = directory.resolve("japanese.model");
    MulticlassMetrics metrics = Trainer.trainSegmentation(Language.JAPANESE, corpus, model);
    assertTrue(metrics.toString(), metrics.accuracy() > 90 && metrics.numInstances() > 0);
    assertModelOfTheCli(model, "segmentation");
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model)) {
      assertEquals(TEXT, String.join("", segmenter.segment(TEXT)));
    }
  }

  @Test
  public void trainingAPosModel() throws Exception {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus_pos.txt");
    Path model = directory.resolve("japanese_pos.model");
    TwoStageMetrics metrics =
        Trainer.trainPos(
            Language.JAPANESE,
            corpus,
            model,
            PosTrainingOptions.builder()
                .epochs(3)
                .featureSet(FeatureSet.FULL)
                .dominance(0.8)
                .build());
    assertTrue(metrics.toString(), metrics.tagging().goldPerClass().containsKey("NOUN"));
    assertModelOfTheCli(model, "pos_options");
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model)) {
      assertTrue(segmenter.hasPos());
      assertEquals(TEXT, String.join("", segmenter.segment(TEXT)));
    }
  }

  @Test
  public void trainingABoostedModel() throws IOException {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus.txt");
    Path base = directory.resolve("base.model");
    Path model = directory.resolve("japanese.model");
    AdaBoostTrainingOptions.Builder options = AdaBoostTrainingOptions.builder().iterations(3);
    Trainer.trainAdaBoost(Language.JAPANESE, corpus, base, options.build());
    Trainer.trainAdaBoost(
        Language.JAPANESE, corpus, model, options.baseModel(base.toString()).build());
    assertTrue("the training does not go on from the model", Files.size(model) > Files.size(base));

    // The library of Android fetches no model.
    LitseaException error =
        assertThrows(
            LitseaException.class,
            () ->
                Trainer.trainAdaBoost(
                    Language.JAPANESE,
                    corpus,
                    model,
                    options.baseModel("https://example.com/japanese.model").build()));
    assertEquals(LitseaException.Kind.UNSUPPORTED, error.kind());
  }

  @Test
  public void aCancelledTrainingThatLearnedNothing() throws IOException {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus.txt");
    Path model = directory.resolve("japanese.model");
    try (CancelToken cancel = new CancelToken()) {
      cancel.cancel();
      LitseaException error =
          assertThrows(
              LitseaException.class,
              () ->
                  Trainer.trainSegmentation(
                      Language.JAPANESE,
                      Collections.singletonList(corpus),
                      model,
                      SegmentationTrainingOptions.defaults(),
                      cancel));
      assertEquals(LitseaException.Kind.RUNTIME, error.kind());
    }
    assertFalse(Files.exists(model));
  }
}
