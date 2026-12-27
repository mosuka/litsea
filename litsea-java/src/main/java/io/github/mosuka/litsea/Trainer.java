package io.github.mosuka.litsea;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.function.LongFunction;
import org.jspecify.annotations.Nullable;

/**
 * Trains models from corpora, and writes them to files. Each method reads the corpora, trains and
 * writes a finished model, and returns when it is done. Trainings can run at the same time, each
 * with a model file of its own.
 *
 * <pre>{@code
 * MulticlassMetrics metrics =
 *     Trainer.trainSegmentation(Language.JAPANESE, Path.of("corpus.txt"), Path.of("japanese.model"));
 * }</pre>
 *
 * <p>A file that is already in the place of the model stays until the new model is complete, and
 * one that is no model is not replaced.
 *
 * <p>When a {@link CancelToken} is cancelled, the training that uses it stops soon, and the model
 * is written as far as it was trained: the method returns its metrics, and the token tells that the
 * training was cut short. A training that is cancelled before it has learned anything has no model
 * to write, and throws a {@link LitseaException} of the kind {@link LitseaException.Kind#RUNTIME}.
 */
public final class Trainer {
  private Trainer() {}

  /**
   * Trains a segmentation model from a corpus with an averaged perceptron, as the bundled
   * segmentation models are, with the default options.
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @return how well the model fits the corpora, with the classes {@code B}, a place where a word
   *     begins, and {@code O}, any other place
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static MulticlassMetrics trainSegmentation(Language language, Path corpus, Path model) {
    return trainSegmentation(language, corpus, model, SegmentationTrainingOptions.defaults());
  }

  /**
   * Trains a segmentation model from a corpus with an averaged perceptron, as the bundled
   * segmentation models are.
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @param options the options of the training
   * @return how well the model fits the corpora, with the classes {@code B}, a place where a word
   *     begins, and {@code O}, any other place
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static MulticlassMetrics trainSegmentation(
      Language language, Path corpus, Path model, SegmentationTrainingOptions options) {
    return trainSegmentation(
        language, List.of(Objects.requireNonNull(corpus, "corpus")), model, options, null);
  }

  /**
   * Trains a segmentation model from corpora, until it is done or {@code cancel} stops it.
   *
   * @param language the language of the corpora
   * @param corpora the paths of the corpora, trained on in this order
   * @param model the path of the model to write
   * @param options the options of the training
   * @param cancel the token that stops the training, or null for none
   * @return how well the model fits the corpora, with the classes {@code B}, a place where a word
   *     begins, and {@code O}, any other place
   * @throws NullPointerException an argument other than {@code cancel}, or a corpus, is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws IllegalStateException the token is closed
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static MulticlassMetrics trainSegmentation(
      Language language,
      List<Path> corpora,
      Path model,
      SegmentationTrainingOptions options,
      @Nullable CancelToken cancel) {
    Objects.requireNonNull(language, "language");
    Utf8.Texts paths = paths(corpora);
    byte[] path = path(model);
    Objects.requireNonNull(options, "options");
    return MetricsReader.multiclass(
        run(
            cancel,
            token ->
                Native.trainSegmentationModel(
                    language.number(),
                    paths.bytes(),
                    paths.ends(),
                    options.format().number(),
                    path,
                    options.epochs(),
                    options.prune(),
                    options.tagFree(),
                    token)));
  }

  /**
   * Trains a model that segments and tags from a corpus whose words all have a UPOS tag ({@code
   * word/NOUN}), with the default options.
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @return how well the boundaries and the tags of the model fit the corpora
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static TwoStageMetrics trainPos(Language language, Path corpus, Path model) {
    return trainPos(language, corpus, model, PosTrainingOptions.defaults());
  }

  /**
   * Trains a model that segments and tags from a corpus whose words all have a UPOS tag ({@code
   * word/NOUN}).
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @param options the options of the training
   * @return how well the boundaries and the tags of the model fit the corpora
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static TwoStageMetrics trainPos(
      Language language, Path corpus, Path model, PosTrainingOptions options) {
    return trainPos(
        language, List.of(Objects.requireNonNull(corpus, "corpus")), model, options, null);
  }

  /**
   * Trains a model that segments and tags from corpora whose words all have a UPOS tag, until it is
   * done or {@code cancel} stops it.
   *
   * @param language the language of the corpora
   * @param corpora the paths of the corpora, trained on in this order
   * @param model the path of the model to write
   * @param options the options of the training
   * @param cancel the token that stops the training, or null for none
   * @return how well the boundaries and the tags of the model fit the corpora
   * @throws NullPointerException an argument other than {@code cancel}, or a corpus, is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws IllegalStateException the token is closed
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static TwoStageMetrics trainPos(
      Language language,
      List<Path> corpora,
      Path model,
      PosTrainingOptions options,
      @Nullable CancelToken cancel) {
    Objects.requireNonNull(language, "language");
    Utf8.Texts paths = paths(corpora);
    byte[] path = path(model);
    Objects.requireNonNull(options, "options");
    return MetricsReader.twoStage(
        run(
            cancel,
            token ->
                Native.trainPosModel(
                    language.number(),
                    paths.bytes(),
                    paths.ends(),
                    options.format().number(),
                    path,
                    options.epochs(),
                    options.featureSet().number(),
                    options.dominance(),
                    token)));
  }

  /**
   * Trains a segmentation model from a corpus by boosting (AdaBoost), which is better than {@link
   * #trainSegmentation(Language, Path, Path)} for a model of a few kilobytes, with the default
   * options.
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @return how well the model fits the corpora
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static BinaryMetrics trainAdaBoost(Language language, Path corpus, Path model) {
    return trainAdaBoost(language, corpus, model, AdaBoostTrainingOptions.defaults());
  }

  /**
   * Trains a segmentation model from a corpus by boosting (AdaBoost), which is better than {@link
   * #trainSegmentation(Language, Path, Path)} for a model of a few kilobytes.
   *
   * @param language the language of the corpus
   * @param corpus the path of the corpus
   * @param model the path of the model to write
   * @param options the options of the training
   * @return how well the model fits the corpora
   * @throws NullPointerException an argument is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static BinaryMetrics trainAdaBoost(
      Language language, Path corpus, Path model, AdaBoostTrainingOptions options) {
    return trainAdaBoost(
        language, List.of(Objects.requireNonNull(corpus, "corpus")), model, options, null);
  }

  /**
   * Trains a segmentation model from corpora by boosting (AdaBoost), until it is done or {@code
   * cancel} stops it.
   *
   * @param language the language of the corpora
   * @param corpora the paths of the corpora, trained on in this order
   * @param model the path of the model to write
   * @param options the options of the training
   * @param cancel the token that stops the training, or null for none
   * @return how well the model fits the corpora
   * @throws NullPointerException an argument other than {@code cancel}, or a corpus, is null
   * @throws IllegalArgumentException a path has a lone surrogate
   * @throws IllegalStateException the token is closed
   * @throws LitseaException a corpus cannot be read or the model cannot be written ({@link
   *     LitseaException.Kind#IO}), a corpus is malformed ({@link LitseaException.Kind#PARSE}), or a
   *     corpus or an option cannot be used ({@link LitseaException.Kind#INVALID_ARGUMENT})
   */
  public static BinaryMetrics trainAdaBoost(
      Language language,
      List<Path> corpora,
      Path model,
      AdaBoostTrainingOptions options,
      @Nullable CancelToken cancel) {
    Objects.requireNonNull(language, "language");
    Utf8.Texts paths = paths(corpora);
    byte[] path = path(model);
    Objects.requireNonNull(options, "options");
    byte[] baseModel =
        options.baseModel().map(uri -> Utf8.encode(uri, "The base model")).orElse(null);
    return MetricsReader.binary(
        run(
            cancel,
            token ->
                Native.trainAdaBoostModel(
                    language.number(),
                    paths.bytes(),
                    paths.ends(),
                    options.format().number(),
                    path,
                    options.iterations(),
                    options.threshold(),
                    options.tagFree(),
                    baseModel,
                    token)));
  }

  /** The paths of the corpora, as the native library takes them. */
  private static Utf8.Texts paths(List<Path> corpora) {
    Objects.requireNonNull(corpora, "corpora");
    List<String> paths = new ArrayList<>(corpora.size());
    for (Path corpus : corpora) {
      paths.add(Objects.requireNonNull(corpus, "a corpus").toString());
    }
    return Utf8.encodeAll(paths, "the paths of the corpora");
  }

  /** The path of the model, as the native library takes it. */
  private static byte[] path(Path model) {
    return Utf8.encode(Objects.requireNonNull(model, "model").toString(), "The path of the model");
  }

  /** Runs a training with the address of the token, which stays until it returns, or with 0. */
  private static byte[] run(@Nullable CancelToken cancel, LongFunction<byte[]> training) {
    return cancel == null ? training.apply(0) : cancel.handle().apply(training);
  }
}
