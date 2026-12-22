package io.github.mosuka.litsea;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.IOException;
import java.nio.file.Path;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Extracting features and training on a device, in the files of the app. */
@RunWith(AndroidJUnit4.class)
public class TrainingTest {
  private static final String TEXT = "これはテストです。";

  @Test
  public void trainingASegmentationModel() throws IOException {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus.txt");
    Path features = directory.resolve("features.txt");
    Path model = directory.resolve("japanese.model");
    new FeatureExtractor(Language.JAPANESE).extract(corpus, features);
    try (Trainer trainer = new Trainer(0.01, 50, features)) {
      BinaryMetrics metrics = trainer.train(model);
      assertTrue(metrics.toString(), metrics.accuracy() > 50 && metrics.numInstances() > 0);
    }
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model)) {
      assertEquals(TEXT, String.join("", segmenter.segment(TEXT)));
    }
  }

  @Test
  public void trainingATwoStageModel() throws IOException {
    Path directory = TestFiles.directory();
    Path corpus = TestFiles.file(directory, "corpus_pos.txt");
    Path features = directory.resolve("features");
    Path model = directory.resolve("japanese_pos.model");
    new FeatureExtractor(Language.JAPANESE).extractTwoStage(corpus, features);
    try (TwoStageTrainer trainer = new TwoStageTrainer(5, features);
        CancelToken cancel = new CancelToken()) {
      TwoStageMetrics metrics = trainer.train(model, cancel);
      assertTrue(metrics.toString(), metrics.tagging().goldPerClass().size() >= 3);
    }
    try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, model)) {
      assertTrue(segmenter.hasPos());
      assertEquals(TEXT, String.join("", segmenter.segment(TEXT)));
    }
  }
}
