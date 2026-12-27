//! Training for the bindings: from corpus files to a model file in one call
//! (issue #504).
//!
//! There is one function for each kind of training of [`litsea::train`],
//! since each has its own options and gives its own metrics. All of them read
//! the corpora, train, and write the model; the arguments they share are a
//! [`TrainingFiles`]. A model of the CLI (`litsea train`) and one of a binding
//! are the same, byte for byte, when the options are.
//!
//! Not available on wasm32, which has no files.

use std::path::Path;
use std::str::FromStr;

use litsea::train::{self, AdaBoostOptions, PosOptions, SegmentationOptions};
use litsea::{
    AdaBoost, BinaryMetrics, Corpus, CorpusFormat, Language, MulticlassMetrics, TwoStageFeatureSet,
    TwoStageMetrics, model_file,
};

use crate::cancel::CancelToken;
use crate::error::{CoreError, CoreResult};

/// What to train on, and where the model goes.
#[derive(Debug, Clone, Copy)]
pub struct TrainingFiles<'a, P> {
    /// The language of the corpora.
    pub language: Language,
    /// The corpus files, trained on in this order.
    pub corpora: &'a [P],
    /// What separates the words of the corpora, or `None` to read it from
    /// each file.
    pub format: Option<CorpusFormat>,
    /// The model file to write. A model that is there is replaced, once the
    /// new one is complete.
    pub model: &'a Path,
}

impl<P: AsRef<Path>> TrainingFiles<'_, P> {
    /// Checks that the model can be written, and reads the corpora.
    ///
    /// # Errors
    /// The errors of [`model_file::check`] and of [`Corpus::read`].
    fn open(&self) -> CoreResult<Corpus> {
        model_file::check(self.model)?;
        Ok(Corpus::read(self.corpora, self.format)?)
    }
}

/// Trains a word-segmentation model with an averaged perceptron, as
/// `litsea train` does.
///
/// Cancelling `cancel` ends the training early; it is not an error, and the
/// model is written as it is by then. Only when it has learned nothing yet
/// is there no model to write, which is an error.
///
/// # Arguments
/// * `files` - What to train on, and where the model goes.
/// * `options` - How to train.
/// * `cancel` - Checked at every position of the corpora.
///
/// # Returns
/// The metrics of the model on the corpora, with the classes `B` (a word
/// starts here) and `O`.
///
/// # Errors
/// Returns an [`crate::ErrorKind::InvalidArgument`] error if an option is
/// out of range, there is no corpus, or the model would take the place of a
/// file that is not a model; an [`crate::ErrorKind::Io`] error if a corpus
/// cannot be read or the model not be written; an
/// [`crate::ErrorKind::Parse`] error if a file is not a corpus to learn from;
/// and an [`crate::ErrorKind::Runtime`] error if the model learned nothing.
pub fn train_segmentation<P: AsRef<Path>>(
    files: &TrainingFiles<'_, P>,
    options: &SegmentationOptions,
    cancel: &CancelToken,
) -> CoreResult<MulticlassMetrics> {
    let corpus = files.open()?;
    let (model, metrics) =
        train::segmentation(files.language, &corpus, options, cancel.running_flag(), None)?;
    write(files.model, |text| model.save_model_to_writer(text))?;
    Ok(metrics)
}

/// Trains a model for words and their UPOS tags, as `litsea train --pos`
/// does.
///
/// # Arguments
/// * `files` - As for [`train_segmentation`]; the corpora must be tagged.
/// * `options` - How to train.
/// * `cancel` - As for [`train_segmentation`].
///
/// # Returns
/// The metrics of the two stages on the corpora: of the boundaries, with the
/// classes `B` and `O`, and of the tags.
///
/// # Errors
/// As [`train_segmentation`], and an [`crate::ErrorKind::InvalidArgument`]
/// error if a corpus has no tags.
pub fn train_pos<P: AsRef<Path>>(
    files: &TrainingFiles<'_, P>,
    options: &PosOptions,
    cancel: &CancelToken,
) -> CoreResult<TwoStageMetrics> {
    let corpus = files.open()?;
    let (model, metrics) =
        train::pos(files.language, &corpus, options, cancel.running_flag(), None)?;
    write(files.model, |text| model.save_model_to_writer(text))?;
    Ok(metrics)
}

/// Trains a word-segmentation model by boosting, as `litsea train
/// --adaboost` does.
///
/// # Arguments
/// * `files` - As for [`train_segmentation`].
/// * `options` - How to train.
/// * `base_model` - A path, a `file://` path, or an `http(s)://` URL of a
///   model to go on from, or `None` to start anew. It must be a model that
///   boosting gave: any other, as the bundled ones, gets worse.
/// * `cancel` - Checked at every round.
///
/// # Returns
/// The metrics of the model on the corpora.
///
/// # Errors
/// As [`train_segmentation`], and those of loading `base_model`. Returns an
/// error if there is a `base_model` and the caller is in an async runtime.
pub fn train_adaboost<P: AsRef<Path>>(
    files: &TrainingFiles<'_, P>,
    options: &AdaBoostOptions,
    base_model: Option<&str>,
    cancel: &CancelToken,
) -> CoreResult<BinaryMetrics> {
    let corpus = files.open()?;
    let base = match base_model {
        Some(uri) => {
            let mut base = AdaBoost::default();
            crate::runtime::block_on(base.load_model(uri))??;
            Some(base)
        }
        None => None,
    };
    let (model, metrics) =
        train::adaboost(files.language, &corpus, options, base.as_ref(), cancel.running_flag())?;
    write(files.model, |text| model.save_model_to_writer(text))?;
    Ok(metrics)
}

/// Writes a model file.
///
/// # Arguments
/// * `path` - The file.
/// * `save` - Writes the model to its argument.
///
/// # Errors
/// Returns the error of `save`, or an I/O error of the file.
fn write(path: &Path, save: impl FnOnce(&mut Vec<u8>) -> litsea::Result<()>) -> CoreResult<()> {
    let mut text = Vec::new();
    save(&mut text)?;
    Ok(model_file::write(path, &text)?)
}

/// Parses the name of a corpus format.
///
/// # Arguments
/// * `name` - `"space"` or `"tsv"`.
///
/// # Returns
/// The parsed [`CorpusFormat`].
///
/// # Errors
/// Returns an [`crate::ErrorKind::InvalidArgument`] error naming the valid
/// values if `name` is not one of them.
pub fn parse_corpus_format(name: &str) -> CoreResult<CorpusFormat> {
    CorpusFormat::from_str(name).map_err(|e| CoreError::invalid_argument(e.to_string()))
}

/// Parses the name of the features of the tagger.
///
/// # Arguments
/// * `name` - `"full"`, `"balanced"`, or `"fast"` (case-insensitive).
///
/// # Returns
/// The parsed [`TwoStageFeatureSet`].
///
/// # Errors
/// Returns an [`crate::ErrorKind::InvalidArgument`] error naming the valid
/// values if `name` is not one of them.
pub fn parse_feature_set(name: &str) -> CoreResult<TwoStageFeatureSet> {
    TwoStageFeatureSet::from_str(name).map_err(|e| CoreError::invalid_argument(e.to_string()))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;
    use crate::error::ErrorKind;
    use crate::segmenter::CoreSegmenter;

    const TAGGED: &str = "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n\
                          隣/NOUN の/ADP 客/NOUN は/ADP よく/ADV 柿/NOUN 食う/VERB 客/NOUN だ/AUX\n\
                          東京/PROPN 都/NOUN から/ADP 神奈川/PROPN 県/NOUN へ/ADP 引っ越し/VERB た/AUX\n";

    /// A directory with corpora, and the models trained on them.
    struct Dir(TempDir);

    impl Dir {
        fn new() -> Self {
            Dir(TempDir::new().unwrap())
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.path().join(name)
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.path(name);
            fs::write(&path, text).unwrap();
            path
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.path(name)).unwrap()
        }
    }

    /// The files of a training on Japanese corpora.
    fn files<'a>(corpora: &'a [PathBuf], model: &'a Path) -> TrainingFiles<'a, PathBuf> {
        TrainingFiles {
            language: Language::Japanese,
            corpora,
            format: None,
            model,
        }
    }

    #[test]
    fn test_train_segmentation() {
        let dir = Dir::new();
        let (first, rest) = TAGGED.split_once('\n').unwrap();
        // The corpora are read in their order, and a byte order mark is no
        // part of a word.
        let corpora = [dir.write("1.txt", &format!("\u{FEFF}{first}\n")), dir.write("2.txt", rest)];
        let options = SegmentationOptions::default();
        let model = dir.path("out.model");
        let metrics =
            train_segmentation(&files(&corpora, &model), &options, &CancelToken::new()).unwrap();
        assert_eq!(metrics.accuracy, 100.0);
        let mut classes: Vec<_> = metrics.gold_per_class.keys().collect();
        classes.sort();
        assert_eq!(classes, ["B", "O"]);

        let corpus = Corpus::parse(TAGGED, None).unwrap();
        let running = CancelToken::new();
        let (expected, _) = train::segmentation(
            Language::Japanese,
            &corpus,
            &options,
            running.running_flag(),
            None,
        )
        .unwrap();
        let mut text = Vec::new();
        expected.save_model_to_writer(&mut text).unwrap();
        assert_eq!(dir.read("out.model").into_bytes(), text);

        let segmenter = CoreSegmenter::from_path(Language::Japanese, &model).unwrap();
        assert!(!segmenter.has_pos());
        assert_eq!(segmenter.segment("これは柿です。"), ["これ", "は", "柿", "です", "。"]);
    }

    #[test]
    fn test_train_pos() {
        let dir = Dir::new();
        let corpora = [dir.write("corpus.txt", TAGGED)];
        let model = dir.path("out.model");
        let metrics =
            train_pos(&files(&corpora, &model), &PosOptions::default(), &CancelToken::new())
                .unwrap();
        assert_eq!(metrics.stage1.accuracy, 100.0);
        assert_eq!(metrics.stage2.num_instances, 22);
        assert!(metrics.stage2.gold_per_class.contains_key("PROPN"));

        let segmenter = CoreSegmenter::from_path(Language::Japanese, &model).unwrap();
        assert!(segmenter.has_pos());
        let tokens = segmenter.segment_with_pos("これはテストです。").unwrap();
        let tags: Vec<_> = tokens.iter().map(|token| token.pos.unwrap().to_string()).collect();
        assert_eq!(tags, ["PRON", "ADP", "NOUN", "AUX", "PUNCT"]);
    }

    #[test]
    fn test_train_adaboost() {
        let dir = Dir::new();
        let corpora = [dir.write("corpus.txt", TAGGED)];
        let train = |iterations, base: Option<&str>, name: &str| {
            let options = AdaBoostOptions {
                iterations,
                ..AdaBoostOptions::default()
            };
            let model = dir.path(name);
            train_adaboost(&files(&corpora, &model), &options, base, &CancelToken::new()).unwrap();
            dir.read(name)
        };
        let half = train(3, None, "half.model");
        let whole = train(6, None, "whole.model");
        // Three rounds, and three more from there, find the same features.
        let base = dir.path("half.model");
        let resumed = train(3, base.to_str(), "resumed.model");
        let names = |model: &str| -> Vec<String> {
            model
                .lines()
                .filter_map(|line| Some(line.split_once('\t')?.0.to_string()))
                .collect()
        };
        assert_eq!(names(&resumed), names(&whole));
        assert_ne!(names(&resumed), names(&half));
    }

    /// Cancelling is no error: the model is written as it is by then.
    #[test]
    fn test_a_cancelled_training_writes_a_model() {
        let dir = Dir::new();
        let corpora = [dir.write("corpus.txt", TAGGED)];
        let model = dir.path("out.model");
        // The training starts at once, and would take minutes.
        let options = SegmentationOptions {
            epochs: 10_000_000,
            ..SegmentationOptions::default()
        };
        let cancel = CancelToken::new();
        let canceller = cancel.clone();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(1));
            canceller.cancel();
        });
        let metrics = train_segmentation(&files(&corpora, &model), &options, &cancel).unwrap();
        thread.join().unwrap();
        assert_eq!(metrics.accuracy, 100.0);
        let segmenter = CoreSegmenter::from_path(Language::Japanese, &model).unwrap();
        assert_eq!(segmenter.segment("これは柿です。"), ["これ", "は", "柿", "です", "。"]);
    }

    /// Before the first position there is no model yet, and the one that is
    /// there stays.
    #[test]
    fn test_a_training_cancelled_at_once_writes_no_model() {
        let dir = Dir::new();
        let corpora = [dir.write("corpus.txt", TAGGED)];
        let model = dir.write("out.model", "UW4:a\t0.5\n0\n");
        let files = files(&corpora, &model);
        let cancel = CancelToken::new();
        cancel.cancel();
        let errors = [
            train_segmentation(&files, &SegmentationOptions::default(), &cancel).err(),
            train_pos(&files, &PosOptions::default(), &cancel).err(),
            train_adaboost(&files, &AdaBoostOptions::default(), None, &cancel).err(),
        ];
        for error in errors {
            assert_eq!(error.map(|error| error.kind()), Some(ErrorKind::Runtime));
        }
        assert_eq!(dir.read("out.model"), "UW4:a\t0.5\n0\n");
    }

    #[test]
    fn test_errors() {
        let dir = Dir::new();
        let tagged = dir.write("tagged.txt", TAGGED);
        let one = std::slice::from_ref(&tagged);
        let plain = dir.write("plain.txt", "これ は\n");
        let model = dir.path("out.model");
        let default = SegmentationOptions::default();
        let error = |corpora: &[PathBuf], model: &Path, options: &SegmentationOptions| {
            train_segmentation(&files(corpora, model), options, &CancelToken::new()).unwrap_err()
        };

        let missing = error(&[dir.path("none.txt")], &model, &default);
        assert_eq!(missing.kind(), ErrorKind::Io);
        assert!(missing.message().contains("none.txt"), "{missing}");
        assert_eq!(error(&[], &model, &default).kind(), ErrorKind::InvalidArgument);
        let one_word = dir.write("one_word.txt", "これ\n");
        assert_eq!(error(&[one_word], &model, &default).kind(), ErrorKind::Parse);
        let none = SegmentationOptions {
            epochs: 0,
            ..SegmentationOptions::default()
        };
        assert_eq!(error(one, &model, &none).kind(), ErrorKind::InvalidArgument);
        // The model is no place for a corpus, and a corpus none for a model.
        assert_eq!(error(one, &tagged, &default).kind(), ErrorKind::InvalidArgument);
        assert_eq!(dir.read("tagged.txt"), TAGGED);
        assert_eq!(error(one, dir.0.path(), &default).kind(), ErrorKind::Io);

        // The stated format is that of the corpora.
        let stated = TrainingFiles {
            format: Some(CorpusFormat::Tsv),
            ..files(one, &model)
        };
        let error = train_segmentation(&stated, &default, &CancelToken::new()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Parse);

        let corpora = [tagged.clone(), plain];
        let untagged = files(&corpora, &model);
        let error = train_pos(&untagged, &PosOptions::default(), &CancelToken::new()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidArgument);
        assert!(error.message().contains("plain.txt has none"), "{error}");

        let corpora = [tagged];
        let files = files(&corpora, &model);
        let options = AdaBoostOptions::default();
        let base = dir.path("none.model");
        let error =
            train_adaboost(&files, &options, base.to_str(), &CancelToken::new()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Io);
        assert!(!model.exists());
    }

    #[test]
    fn test_parse_names() {
        assert_eq!(parse_feature_set("FAST").unwrap(), TwoStageFeatureSet::Fast);
        assert_eq!(parse_feature_set("full").unwrap(), TwoStageFeatureSet::Full);
        assert_eq!(parse_corpus_format("space").unwrap(), CorpusFormat::Space);
        assert_eq!(parse_corpus_format("tsv").unwrap(), CorpusFormat::Tsv);
        for error in [
            parse_feature_set("turbo").unwrap_err(),
            parse_corpus_format("turbo").unwrap_err(),
        ] {
            assert_eq!(error.kind(), ErrorKind::InvalidArgument);
            assert!(error.message().contains("turbo"), "{error}");
        }
    }
}
