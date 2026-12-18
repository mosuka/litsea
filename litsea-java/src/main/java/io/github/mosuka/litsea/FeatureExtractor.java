package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.Objects;

/**
 * Extracts the features of a training corpus, which a trainer reads: {@link #extract} for {@link
 * Trainer} and {@link PerceptronTrainer}, {@link #extractTwoStage} for {@link TwoStageTrainer}.
 *
 * <p>A corpus has the formats of {@code litsea extract}: the words separated by spaces, or, with
 * {@code tsv}, the space-preserving TSV format, which keeps the spaces of the text as tokens (as
 * the corpora of Korean, English, Thai and Vietnamese do). The training guide of the documentation
 * describes both.
 */
public final class FeatureExtractor {
  private final Language language;

  /**
   * An extractor for a language.
   *
   * @param language the language of the corpus
   * @throws NullPointerException {@code language} is null
   */
  public FeatureExtractor(Language language) {
    this.language = Objects.requireNonNull(language, "language");
  }

  /**
   * The language of the corpus.
   *
   * @return the language
   */
  public Language language() {
    return language;
  }

  /**
   * Extracts the features of the boundaries of the words.
   *
   * @param corpus the path of the corpus
   * @param features the path of the features file to write
   * @param tsv whether the corpus is in the TSV layout
   * @param tagFree whether to leave out the templates that read tags, which makes a smaller and
   *     faster model
   * @throws NullPointerException a path is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException the corpus cannot be read or the features cannot be written
   */
  public void extract(Path corpus, Path features, boolean tsv, boolean tagFree) {
    Objects.requireNonNull(corpus, "corpus");
    Objects.requireNonNull(features, "features");
    Native.extract(
        language.number(),
        Utf8.encode(corpus.toString(), "The path of the corpus"),
        Utf8.encode(features.toString(), "The path of the features"),
        tsv,
        tagFree);
  }

  /**
   * Extracts the features of the boundaries of the words from a corpus in plain text, with every
   * template.
   *
   * @param corpus the path of the corpus
   * @param features the path of the features file to write
   * @throws NullPointerException a path is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException the corpus cannot be read or the features cannot be written
   */
  public void extract(Path corpus, Path features) {
    extract(corpus, features, false, false);
  }

  /**
   * Extracts the features of a two-stage model (segmentation and tagging) from a tagged corpus,
   * into three files: {@code <prefix>.stage1}, {@code <prefix>.stage2} and {@code
   * <prefix>.lexicon}.
   *
   * @param corpus the path of the tagged corpus
   * @param prefix the prefix of the three files
   * @param featureSet the templates of the tagger
   * @param tsv whether the corpus is in the TSV layout
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException the corpus cannot be read or the files cannot be written
   */
  public void extractTwoStage(Path corpus, Path prefix, FeatureSet featureSet, boolean tsv) {
    Objects.requireNonNull(corpus, "corpus");
    Objects.requireNonNull(prefix, "prefix");
    Objects.requireNonNull(featureSet, "featureSet");
    Native.extractTwoStage(
        language.number(),
        Utf8.encode(corpus.toString(), "The path of the corpus"),
        Utf8.encode(prefix.toString(), "The prefix of the features"),
        featureSet.number(),
        tsv);
  }

  /**
   * Extracts the features of a two-stage model from a tagged corpus in plain text, with the {@link
   * FeatureSet#FAST} templates.
   *
   * @param corpus the path of the tagged corpus
   * @param prefix the prefix of the three files
   * @throws NullPointerException a path is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException the corpus cannot be read or the files cannot be written
   */
  public void extractTwoStage(Path corpus, Path prefix) {
    extractTwoStage(corpus, prefix, FeatureSet.FAST, false);
  }
}
