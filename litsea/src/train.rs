//! Training: from a [`Corpus`] to a finished model in one call (issue #504).
//!
//! - [`segmentation`] trains a word-segmentation model, with an averaged
//!   perceptron. The bundled segmentation models are trained this way.
//! - [`pos`] trains a model for words and their UPOS tags, from a tagged
//!   corpus.
//! - [`adaboost`] trains a word-segmentation model by boosting, which picks
//!   one feature per round. In a few kilobytes it is better than a pruned
//!   perceptron.
//!
//! A run is a function of its input: the same corpus and options give the
//! same model.
//!
//! # The lossless boundary-perceptron-to-AdaBoost collapse
//!
//! A segmentation model holds one weight per feature, in the [`AdaBoost`]
//! text format, and so does the boundary part of a POS model. The perceptron
//! has two, one for each of its classes `B` (a word starts here) and `O`.
//! The two are collapsed into their difference (issue #165), which loses
//! nothing.
//!
//! A 2-class perceptron has no bias term, so for any feature set `f` its
//! class scores are `score_B = sum_{feat in f} w_B[feat]` and `score_O =
//! sum_{feat in f} w_O[feat]`, and therefore `score_B - score_O = sum_{feat
//! in f} (w_B[feat] - w_O[feat])`. With these differences as weights and a
//! bias of zero, the decision rule `score >= 0.0` of the AdaBoost format is
//! `score_B >= score_O`. This includes the tie case (an empty or
//! entirely-unseen feature set): the perceptron's first-wins argmax picks
//! class index 0, which is `B` because classes are always sorted, the same
//! class as `0.0 >= 0.0` picks.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

use rustc_hash::FxHashMap;

use crate::adaboost::AdaBoost;
use crate::corpus::Corpus;
use crate::error::{LitseaError, Result};
use crate::language::Language;
use crate::metrics::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
use crate::packed_model::is_tag_dependent_feature;
use crate::perceptron::AveragedPerceptron;
use crate::segmenter::Segmenter;
use crate::two_stage::{
    DEFAULT_DOMINANCE, TwoStageFeatureSet, TwoStageLearner, check_dominance, sort_lexicon_entry,
};
use crate::upos::Upos;
use crate::word_features::write_word_features;

/// How to train with [`segmentation`].
#[derive(Debug, Clone, PartialEq)]
pub struct SegmentationOptions {
    /// How many times to go through the corpus. Default: 10.
    pub epochs: usize,
    /// Whether to leave out the 16 feature templates that read the
    /// boundaries decided before (issue #183). The model is then faster.
    /// Default: `false`.
    pub tag_free: bool,
    /// How many features to keep, those of the largest absolute weight
    /// ([`AdaBoost::pruned`]). Default: `None`, all of them.
    pub prune: Option<usize>,
}

impl Default for SegmentationOptions {
    fn default() -> Self {
        SegmentationOptions {
            epochs: 10,
            tag_free: false,
            prune: None,
        }
    }
}

/// How to train with [`pos`].
#[derive(Debug, Clone, PartialEq)]
pub struct PosOptions {
    /// How many times to go through the corpus. Default: 10.
    pub epochs: usize,
    /// The features of the tagger. Default: [`TwoStageFeatureSet::Fast`].
    pub feature_set: TwoStageFeatureSet,
    /// The share of its occurrences, in `(0.5, 1.0]`, that the most frequent
    /// tag of a word needs for the word to be tagged without the
    /// classifier. Default: [`DEFAULT_DOMINANCE`].
    pub dominance: f64,
}

impl Default for PosOptions {
    fn default() -> Self {
        PosOptions {
            epochs: 10,
            feature_set: TwoStageFeatureSet::default(),
            dominance: DEFAULT_DOMINANCE,
        }
    }
}

/// How to train with [`adaboost`].
#[derive(Debug, Clone, PartialEq)]
pub struct AdaBoostOptions {
    /// The largest number of boosting rounds. Default: 100.
    pub iterations: usize,
    /// Training stops when no feature is better than chance by this much.
    /// Default: 0.01.
    pub threshold: f64,
    /// As [`SegmentationOptions::tag_free`].
    pub tag_free: bool,
}

impl Default for AdaBoostOptions {
    fn default() -> Self {
        AdaBoostOptions {
            iterations: 100,
            threshold: 0.01,
            tag_free: false,
        }
    }
}

/// What [`segmentation`] and [`pos`] call after every epoch: with its
/// number, counted from 1, and the model that training would give if it
/// ended there. An error ends the training.
pub type AfterEpoch<'a, M> = &'a mut dyn FnMut(usize, M) -> Result<()>;

/// Trains a word-segmentation model with an averaged perceptron.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `corpus` - The corpus. Its tags are not used.
/// * `options` - How to train.
/// * `running` - Training stops soon after this becomes `false`; the model
///   is then what training gave so far.
/// * `after_epoch` - Called after every epoch, to follow the training; see
///   [`AfterEpoch`].
///
/// # Returns
/// The model, and the metrics of the perceptron on the corpus, taken before
/// the model is pruned.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] if an option is out of range,
/// [`LitseaError::InvalidData`] if the corpus has no two words in a
/// sentence or no word of two characters, [`LitseaError::NothingLearned`] if
/// the training was stopped too early, or the error of `after_epoch`.
///
/// # Example
/// ```
/// use std::sync::atomic::AtomicBool;
///
/// use litsea::train::{self, SegmentationOptions};
/// use litsea::{Corpus, Language, Segmenter};
///
/// let corpus = Corpus::parse("これ は テスト です\nそれ は ペン です\n", None)?;
/// let (model, metrics) = train::segmentation(
///     Language::Japanese,
///     &corpus,
///     &SegmentationOptions::default(),
///     &AtomicBool::new(true),
///     None,
/// )?;
/// assert_eq!(metrics.accuracy, 100.0);
/// let segmenter = Segmenter::with_learner(Language::Japanese, model);
/// assert_eq!(segmenter.segment("これはペンです"), ["これ", "は", "ペン", "です"]);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
pub fn segmentation(
    language: Language,
    corpus: &Corpus,
    options: &SegmentationOptions,
    running: &AtomicBool,
    mut after_epoch: Option<AfterEpoch<'_, AdaBoost>>,
) -> Result<(AdaBoost, MulticlassMetrics)> {
    check_epochs(options.epochs)?;
    if options.prune == Some(0) {
        return Err(LitseaError::InvalidInput(
            "a model needs at least one feature, got 0 to keep".to_string(),
        ));
    }

    let finished = |perceptron: &AveragedPerceptron| -> Result<AdaBoost> {
        let model = collapse_boundary_perceptron(perceptron)?;
        Ok(match options.prune {
            Some(count) => model.pruned(count),
            None => model,
        })
    };

    let mut perceptron = boundary_perceptron(language, corpus, false, options.tag_free)?;
    for epoch in 1..=options.epochs {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        perceptron.train_epoch(running);
        if let Some(after_epoch) = &mut after_epoch {
            after_epoch(epoch, finished(&perceptron.averaged())?)?;
        }
    }
    let metrics = perceptron.finish();
    Ok((learned(finished(&perceptron)?)?, metrics))
}

/// Trains a model for words and their UPOS tags: a boundary classifier and
/// a tagger, both averaged perceptrons, with the lexicon of the corpus.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `corpus` - The tagged corpus.
/// * `options` - How to train.
/// * `running` - As for [`segmentation`].
/// * `after_epoch` - As for [`segmentation`].
///
/// # Returns
/// The model, and the metrics of its two stages on the corpus.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] if the corpus has no tags or an
/// option is out of range, [`LitseaError::InvalidData`] if the corpus has no
/// word of two characters, [`LitseaError::NothingLearned`] if the training
/// was stopped before both stages learned something, or the error of
/// `after_epoch`.
pub fn pos(
    language: Language,
    corpus: &Corpus,
    options: &PosOptions,
    running: &AtomicBool,
    mut after_epoch: Option<AfterEpoch<'_, TwoStageLearner>>,
) -> Result<(TwoStageLearner, TwoStageMetrics)> {
    check_epochs(options.epochs)?;
    check_dominance(options.dominance)?;
    corpus.require_tags()?;

    // The first position of a sentence is an instance here, and is not for
    // `segmentation`; see `Segmenter::process_tokens`.
    let mut stage1 = boundary_perceptron(language, corpus, true, false)?;
    let mut stage2 = AveragedPerceptron::new();
    let mut lexicon = LexiconCounts::default();
    for sentence in corpus.sentences() {
        // Only the words of whitespace have no tag.
        let words = sentence.into_iter().map(|(word, tag)| (word, tag.unwrap_or(Upos::X)));
        word_rows(language, words, options.feature_set, &mut lexicon, |tag, features| {
            stage2.add_row(features, tag.to_string());
        });
    }
    let lexicon = lexicon.finish();
    for epoch in 1..=options.epochs {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        stage1.train_epoch(running);
        stage2.train_epoch(running);
        if let Some(after_epoch) = &mut after_epoch {
            let stage1 = collapse_boundary_perceptron(&stage1.averaged())?;
            let stage2 = stage2.averaged();
            after_epoch(
                epoch,
                TwoStageLearner::from_parts(stage1, stage2, lexicon.clone(), options.dominance)?,
            )?;
        }
    }
    finished_pos(stage1, stage2, lexicon, options.dominance)
}

/// Makes a model for words and their tags of its two trained stages.
///
/// # Errors
/// Returns [`LitseaError::NothingLearned`] if one of the stages has not been
/// trained: the second one starts after the first epoch of the first.
fn finished_pos(
    mut stage1: AveragedPerceptron,
    mut stage2: AveragedPerceptron,
    lexicon: FxHashMap<String, Vec<(Upos, u32)>>,
    dominance: f64,
) -> Result<(TwoStageLearner, TwoStageMetrics)> {
    if !stage2.has_trained() {
        return Err(LitseaError::NothingLearned);
    }
    let metrics = TwoStageMetrics {
        stage1: stage1.finish(),
        stage2: stage2.finish(),
    };
    let stage1 = learned(collapse_boundary_perceptron(&stage1)?)?;
    Ok((TwoStageLearner::from_parts(stage1, stage2, lexicon, dominance)?, metrics))
}

/// Trains a word-segmentation model by boosting: each round adds weight to
/// the one feature that best corrects the model so far.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `corpus` - The corpus. Its tags are not used.
/// * `options` - How to train.
/// * `base` - A model to go on from, or `None` to start anew. It must be a
///   model of the same language that boosting gave. A model of
///   [`segmentation`], as the bundled ones are, gets worse: its scores are
///   so large that the few positions it gets wrong outweigh all others.
/// * `running` - As for [`segmentation`].
///
/// # Returns
/// The model, and its metrics on the corpus.
///
/// # Errors
/// As [`segmentation`]. [`LitseaError::NothingLearned`] can also mean that
/// the threshold is too high.
pub fn adaboost(
    language: Language,
    corpus: &Corpus,
    options: &AdaBoostOptions,
    base: Option<&AdaBoost>,
    running: &AtomicBool,
) -> Result<(AdaBoost, BinaryMetrics)> {
    let mut learner = AdaBoost::new(options.threshold, options.iterations);
    check_boundaries(corpus, false)?;
    learner.initialize_from_rows(base, |sink| {
        boundary_rows(language, corpus, false, options.tag_free, |features, starts| {
            sink(features, if starts { 1 } else { -1 });
        });
    })?;
    learner.train(running);
    let metrics = learner.metrics();
    // Without the training data, and without the features that no round took.
    Ok((learned(learner.pruned(usize::MAX))?, metrics))
}

/// Returns a boundary model that has a feature.
///
/// # Errors
/// Returns [`LitseaError::NothingLearned`] for one without.
fn learned(model: AdaBoost) -> Result<AdaBoost> {
    if model.num_features() == 0 {
        return Err(LitseaError::NothingLearned);
    }
    Ok(model)
}

/// Checks a number of epochs.
fn check_epochs(epochs: usize) -> Result<()> {
    if epochs == 0 {
        return Err(LitseaError::InvalidInput("training needs at least one epoch".to_string()));
    }
    Ok(())
}

/// Checks that a corpus shows both where words start and where they do not.
///
/// # Arguments
/// * `corpus` - The corpus.
/// * `include_first` - Whether the start of a sentence counts as the start
///   of a word.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] if one of the two is missing.
fn check_boundaries(corpus: &Corpus, include_first: bool) -> Result<()> {
    if !include_first && !corpus.sentences().any(|sentence| sentence.len() > 1) {
        return Err(LitseaError::InvalidData(
            "no sentence of the corpus has two words, so it has no word boundary to learn from"
                .to_string(),
        ));
    }
    if !corpus.sentences().flatten().any(|(word, _)| word.chars().nth(1).is_some()) {
        return Err(LitseaError::InvalidData(
            "no word of the corpus has two characters, so every position is a word boundary"
                .to_string(),
        ));
    }
    Ok(())
}

/// Calls `sink` for every position of a corpus with its features and
/// whether a word starts there.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `corpus` - The corpus.
/// * `include_first` - Whether to include the first position of a sentence,
///   which always starts a word.
/// * `tag_free` - Whether to leave out the features that read the previous
///   boundaries.
/// * `sink` - Receives the rows, in the order of the corpus.
fn boundary_rows(
    language: Language,
    corpus: &Corpus,
    include_first: bool,
    tag_free: bool,
    mut sink: impl FnMut(HashSet<String>, bool),
) {
    let segmenter = Segmenter::new(language);
    for sentence in corpus.sentences() {
        let words = sentence.into_iter().map(|(word, _)| (word, true));
        segmenter.process_tokens(words, false, include_first, |mut features, starts| {
            if tag_free {
                features.retain(|feature| !is_tag_dependent_feature(feature));
            }
            sink(features, starts);
        });
    }
}

/// Makes a perceptron with the positions of a corpus as its instances, of
/// the classes `B` (a word starts here) and `O`. The arguments are those of
/// [`boundary_rows`].
///
/// # Errors
/// As [`check_boundaries`].
fn boundary_perceptron(
    language: Language,
    corpus: &Corpus,
    include_first: bool,
    tag_free: bool,
) -> Result<AveragedPerceptron> {
    check_boundaries(corpus, include_first)?;
    let mut perceptron = AveragedPerceptron::new();
    boundary_rows(language, corpus, include_first, tag_free, |features, starts| {
        perceptron.add_instance(features, if starts { "B" } else { "O" }.to_string());
    });
    Ok(perceptron)
}

/// Collapses a 2-class boundary perceptron (classes `B` and `O`) into one
/// weight per feature and a bias of zero; see the module docs.
///
/// # Arguments
/// * `perceptron` - The perceptron, with its averaged weights.
///
/// # Returns
/// The model, without training data.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] if a class is missing.
pub(crate) fn collapse_boundary_perceptron(perceptron: &AveragedPerceptron) -> Result<AdaBoost> {
    let classes = perceptron.class_names();
    let index = |class: &str| {
        classes.iter().position(|c| c == class).ok_or_else(|| {
            LitseaError::InvalidData(format!("the boundary model has no '{class}' class"))
        })
    };
    let (b, o) = (index("B")?, index("O")?);
    let weights = perceptron
        .feature_class_weights()
        .map(|(feature, weights)| (feature, weights[b] - weights[o]))
        .filter(|&(_, weight)| weight != 0.0)
        .map(|(feature, weight)| (feature.to_string(), weight))
        .collect();
    Ok(AdaBoost::from_weights(weights, 0.0))
}

/// How often each word of a corpus has each tag.
#[derive(Default)]
pub(crate) struct LexiconCounts {
    /// Surface form to per-tag occurrence counts.
    counts: FxHashMap<String, FxHashMap<Upos, u32>>,
}

impl LexiconCounts {
    /// Records one occurrence of a surface with a tag.
    ///
    /// # Arguments
    /// * `surface` - The word's surface form.
    /// * `tag` - Its UPOS tag.
    fn observe(&mut self, surface: &str, tag: Upos) {
        *self.counts.entry(surface.to_string()).or_default().entry(tag).or_insert(0) += 1;
    }

    /// Converts the counts into the sorted form the lexicon stores.
    ///
    /// # Returns
    /// Each surface's tags, most frequent first (ties by tag name).
    pub(crate) fn finish(self) -> FxHashMap<String, Vec<(Upos, u32)>> {
        self.counts
            .into_iter()
            .map(|(surface, counts)| {
                let mut entry: Vec<(Upos, u32)> = counts.into_iter().collect();
                sort_lexicon_entry(&mut entry);
                (surface, entry)
            })
            .collect()
    }
}

/// Counts the words of a sentence for the lexicon, and calls `sink` for
/// every word with its tag and the features of the tagger.
///
/// A word of whitespace is no instance (such words would form one
/// degenerate class and distort the metrics on the corpus), but it is in the
/// lexicon and in the context of its neighbours.
///
/// # Arguments
/// * `language` - The language of the sentence.
/// * `words` - The words and their tags, in order.
/// * `feature_set` - Which word templates to render.
/// * `lexicon` - Receives the counts.
/// * `sink` - Receives the rows, in the order of the words.
pub(crate) fn word_rows<'a>(
    language: Language,
    words: impl Iterator<Item = (&'a str, Upos)> + Clone,
    feature_set: TwoStageFeatureSet,
    lexicon: &mut LexiconCounts,
    mut sink: impl FnMut(Upos, Vec<String>),
) {
    let chars: Vec<char> = words.clone().flat_map(|(word, _)| word.chars()).collect();
    let type_ids: Vec<u8> = chars.iter().map(|&c| language.char_type_id(c)).collect();
    let mut start = 0;
    for (word, tag) in words {
        let end = start + word.chars().count();
        if start == end {
            continue;
        }
        if !word.chars().all(char::is_whitespace) {
            let mut features = Vec::new();
            write_word_features(
                language,
                &chars,
                &type_ids,
                start,
                end,
                |template| feature_set.includes(template),
                &mut |feature| features.push(feature),
            );
            sink(tag, features);
        }
        lexicon.observe(word, tag);
        start = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tagged corpus with ambiguous characters, so that training makes
    /// mistakes for several epochs.
    const TAGGED: &str = "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n\
                          それ/PRON は/ADP 猫/NOUN です/AUX 。/PUNCT\n\
                          はし/NOUN を/ADP 渡る/VERB 。/PUNCT\n\
                          はし/PROPN は/ADP はしる/VERB\n\
                          この/DET 橋/NOUN は/ADP 長い/ADJ です/AUX\n";

    fn corpus(text: &str) -> Corpus {
        Corpus::parse(text, None).expect("a corpus")
    }

    /// The text of [`TAGGED`] without the tags.
    fn untagged() -> String {
        let corpus = corpus(TAGGED);
        let lines: Vec<String> = corpus
            .sentences()
            .map(|sentence| sentence.iter().map(|(word, _)| *word).collect::<Vec<_>>().join(" "))
            .collect();
        lines.join("\n") + "\n"
    }

    fn text(model: &AdaBoost) -> String {
        let mut text = Vec::new();
        model.save_model_to_writer(&mut text).expect("save");
        String::from_utf8(text).expect("UTF-8")
    }

    fn pos_text(model: &TwoStageLearner) -> String {
        let mut text = Vec::new();
        model.save_model_to_writer(&mut text).expect("save");
        String::from_utf8(text).expect("UTF-8")
    }

    fn train_segmentation(corpus: &Corpus, options: &SegmentationOptions) -> AdaBoost {
        let running = AtomicBool::new(true);
        segmentation(Language::Japanese, corpus, options, &running, None)
            .expect("train")
            .0
    }

    fn train_pos(options: &PosOptions) -> TwoStageLearner {
        let running = AtomicBool::new(true);
        pos(Language::Japanese, &corpus(TAGGED), options, &running, None)
            .expect("train")
            .0
    }

    fn train_adaboost(iterations: usize, base: Option<&AdaBoost>) -> AdaBoost {
        let options = AdaBoostOptions {
            iterations,
            ..AdaBoostOptions::default()
        };
        let running = AtomicBool::new(true);
        adaboost(Language::Japanese, &corpus(TAGGED), &options, base, &running)
            .expect("train")
            .0
    }

    /// Pins the weights: the features of every position, the updates of the
    /// perceptron and their average all have a part in them.
    #[test]
    fn test_segmentation_weights() {
        let options = SegmentationOptions {
            epochs: 3,
            prune: Some(12),
            ..SegmentationOptions::default()
        };
        let model = text(&train_segmentation(&corpus(&untagged()), &options));
        // The bias, in the last line, is zero as it is, not the rest of a sum.
        let expected = [
            "BC2:IH\t3.204301075268817",
            "BC2:II\t-3.5483870967741935",
            "BC3:HI\t3.204301075268817",
            "BQ4:BIH\t3.204301075268817",
            "BQ4:BII\t-3.3978494623655915",
            "BW3:です\t3.2688172043010755",
            "UP3:O\t4.344086021505376",
            "UQ3:OI\t3.6989247311827955",
            "UW2:は\t-4.967741935483871",
            "UW4:で\t3.2688172043010755",
            "UW5:す\t3.2688172043010755",
            "WC4:でI\t3.2688172043010755",
            "0",
        ];
        assert_eq!(model.lines().collect::<Vec<_>>(), expected);
        // The tags of a tagged corpus change nothing.
        assert_eq!(text(&train_segmentation(&corpus(TAGGED), &options)), model);
    }

    /// Pins the weights of both stages, and the lexicon.
    #[test]
    fn test_pos_weights() -> Result<()> {
        // A space between words is a word without a tag.
        let corpus = corpus(
            "I/PRON\t \tsaw/VERB\t \tthe/DET\t \tsaw/NOUN\t./PUNCT\n\
             the/DET\t \tsaw/NOUN\t \tsaw/VERB\t \tme/PRON\n",
        );
        let options = PosOptions {
            epochs: 3,
            dominance: 0.9,
            ..PosOptions::default()
        };
        let running = AtomicBool::new(true);
        let (model, metrics) = pos(Language::English, &corpus, &options, &running, None)?;
        // Space words are positions of stage 1, but no words of stage 2.
        assert_eq!(metrics.stage1.num_instances, 28);
        assert_eq!(metrics.stage2.num_instances, 9);

        let stage1 = text(&model.stage1().pruned(12));
        let expected = [
            "BC2:AA\t-4.714285714285714",
            "BQ2:BAA\t-3.738095238095238",
            "TC3:AAA\t-2.9047619047619047",
            "TC4:AAW\t-2.9047619047619047",
            "UC1:A\t3.642857142857143",
            "UC4:A\t-2.9523809523809526",
            "UC6:A\t3.1666666666666665",
            "UC6:W\t-2.9047619047619047",
            "UP2:B\t-3.738095238095238",
            "UP2:O\t3.642857142857143",
            "UQ2:OA\t3.642857142857143",
            "UW6: \t-2.9047619047619047",
            "0",
        ];
        assert_eq!(stage1.lines().collect::<Vec<_>>(), expected);

        let model = pos_text(&model);
        assert!(model.contains("\n[params]\ndominance\t0.9\n"), "{model}");
        let section = |name: &str| -> Vec<&str> {
            let lines = model.lines().skip_while(|line| *line != name).skip(1);
            lines.take_while(|line| !line.starts_with('[')).collect()
        };
        // Space words are in the lexicon.
        let expected = [
            " \tX:6",
            ".\tPUNCT:1",
            "I\tPRON:1",
            "me\tPRON:1",
            "saw\tNOUN:2,VERB:2",
            "the\tDET:2",
        ];
        assert_eq!(section("[lexicon]"), expected);
        // The features of the characters beside a word.
        let expected = [
            "L1:\tDET\t-0.18518518518518517",
            "L1:\tNOUN\t-0.8148148148148148",
            "L1:\tPRON\t1",
            "L1: \tDET\t-0.4074074074074074",
            "L1: \tNOUN\t0.7777777777777778",
            "L1: \tPRON\t-0.25925925925925924",
            "L1: \tVERB\t-0.1111111111111111",
            "L1:w\tPRON\t-0.8518518518518519",
            "L1:w\tPUNCT\t0.8518518518518519",
            "R1:\tPRON\t-0.14814814814814814",
            "R1:\tPUNCT\t0.8518518518518519",
            "R1:\tVERB\t-0.7037037037037037",
            "R1: \tDET\t0.2962962962962963",
            "R1: \tNOUN\t-1.4814814814814814",
            "R1: \tPRON\t0.037037037037037035",
            "R1: \tVERB\t1.1481481481481481",
            "R1:.\tDET\t-0.8888888888888888",
            "R1:.\tNOUN\t1.4444444444444444",
            "R1:.\tVERB\t-0.5555555555555556",
        ];
        let stage2 = section("[stage2]").into_iter();
        let beside = stage2.filter(|line| line.starts_with("L1:") || line.starts_with("R1:"));
        assert_eq!(beside.collect::<Vec<_>>(), expected);
        Ok(())
    }

    #[test]
    fn test_after_epoch_gets_the_model_of_that_many_epochs() -> Result<()> {
        let running = AtomicBool::new(true);
        let corpus = corpus(TAGGED);
        for prune in [None, Some(7)] {
            let options = |epochs| SegmentationOptions {
                epochs,
                tag_free: true,
                prune,
            };
            let mut models = Vec::new();
            let mut after_epoch = |epoch, model: AdaBoost| {
                assert_eq!(epoch, models.len() + 1);
                models.push(text(&model));
                Ok(())
            };
            let (model, _) = segmentation(
                Language::Japanese,
                &corpus,
                &options(4),
                &running,
                Some(&mut after_epoch),
            )?;
            assert_eq!(models.len(), 4);
            assert_eq!(models[3], text(&model));
            for (epoch, found) in (1..).zip(&models) {
                assert_eq!(*found, text(&train_segmentation(&corpus, &options(epoch))), "{epoch}");
            }
            assert_ne!(models[0], models[3]);
        }

        let options = |epochs| PosOptions {
            epochs,
            ..PosOptions::default()
        };
        let mut models = Vec::new();
        let mut after_epoch = |_, model: TwoStageLearner| {
            models.push(pos_text(&model));
            Ok(())
        };
        let japanese = Language::Japanese;
        pos(japanese, &corpus, &options(3), &running, Some(&mut after_epoch))?;
        let expected: Vec<String> =
            (1..=3).map(|epochs| pos_text(&train_pos(&options(epochs)))).collect();
        assert_eq!(models, expected);
        Ok(())
    }

    #[test]
    fn test_an_error_after_an_epoch_ends_the_training() {
        let mut calls = 0;
        let mut after_epoch = |_, _| {
            calls += 1;
            Err(LitseaError::Unsupported("enough"))
        };
        let error = segmentation(
            Language::Japanese,
            &corpus(TAGGED),
            &SegmentationOptions::default(),
            &AtomicBool::new(true),
            Some(&mut after_epoch),
        )
        .expect_err("the error");
        assert_eq!(error.to_string(), "unsupported: enough");
        assert_eq!(calls, 1);
    }

    #[test]
    fn test_training_stops_when_it_is_told_to() -> Result<()> {
        // Told to stop after the second epoch, it gives the model of two.
        let running = AtomicBool::new(true);
        let corpus = corpus(TAGGED);
        let mut after_epoch = |epoch, _| {
            running.store(epoch < 2, Ordering::SeqCst);
            Ok(())
        };
        let options = SegmentationOptions::default();
        let japanese = Language::Japanese;
        let (model, _) =
            segmentation(japanese, &corpus, &options, &running, Some(&mut after_epoch))?;
        let two = SegmentationOptions {
            epochs: 2,
            ..SegmentationOptions::default()
        };
        assert_eq!(text(&model), text(&train_segmentation(&corpus, &two)));
        Ok(())
    }

    #[test]
    fn test_a_model_that_learned_nothing_is_an_error() {
        let corpus = corpus(TAGGED);
        let japanese = Language::Japanese;
        let stopped = AtomicBool::new(false);
        let running = AtomicBool::new(true);
        let adaboost_with = |threshold, running: &AtomicBool| {
            let options = AdaBoostOptions {
                threshold,
                ..AdaBoostOptions::default()
            };
            adaboost(japanese, &corpus, &options, None, running).err()
        };
        let default = SegmentationOptions::default();
        let errors = [
            segmentation(japanese, &corpus, &default, &stopped, None).err(),
            pos(japanese, &corpus, &PosOptions::default(), &stopped, None).err(),
            adaboost_with(0.01, &stopped),
            // No feature is better than chance by a half.
            adaboost_with(0.5, &running),
        ];
        for (index, error) in errors.iter().enumerate() {
            assert!(matches!(error, Some(LitseaError::NothingLearned)), "{index}: {error:?}");
        }
    }

    #[test]
    fn test_a_stage_that_was_not_trained_is_an_error() {
        let running = AtomicBool::new(true);
        let untrained =
            boundary_perceptron(Language::Japanese, &corpus(TAGGED), true, false).expect("rows");
        let mut stage1 =
            boundary_perceptron(Language::Japanese, &corpus(TAGGED), true, false).expect("rows");
        stage1.train_epoch(&running);
        let mut stage2 = AveragedPerceptron::new();
        stage2.add_row(vec!["WF:犬".to_string()], "NOUN".to_string());
        let finished = |stage1: &AveragedPerceptron, stage2: &AveragedPerceptron| {
            let mut lexicon = LexiconCounts::default();
            lexicon.observe("犬", Upos::NOUN);
            finished_pos(stage1.averaged(), stage2.averaged(), lexicon.finish(), 0.99)
        };
        // As when the training is stopped in its first epoch, before the
        // second stage.
        let error = finished(&stage1, &stage2).expect_err("no tagger");
        assert!(matches!(error, LitseaError::NothingLearned), "{error:?}");
        // One tag is learned without a weight.
        stage2.train_epoch(&running);
        assert_eq!(stage2.num_features(), 0);
        finished(&stage1, &stage2).expect("a tagger of one tag");
        let error = finished(&untrained, &stage2).expect_err("no boundary model");
        assert!(matches!(error, LitseaError::NothingLearned), "{error:?}");
    }

    #[test]
    fn test_segmentation_options() {
        let corpus = corpus(TAGGED);
        let whole = train_segmentation(&corpus, &SegmentationOptions::default());
        assert!(!whole.is_tag_free());

        let tag_free = SegmentationOptions {
            tag_free: true,
            ..SegmentationOptions::default()
        };
        assert!(train_segmentation(&corpus, &tag_free).is_tag_free());

        let pruned = SegmentationOptions {
            prune: Some(5),
            ..SegmentationOptions::default()
        };
        let pruned = train_segmentation(&corpus, &pruned);
        assert_eq!(pruned.num_features(), 5);
        assert_eq!(text(&pruned), text(&whole.pruned(5)));
    }

    #[test]
    fn test_adaboost_goes_on_from_a_model() {
        // Going on from the model of five rounds for five more gives the
        // model of ten: the instances have the weights that five rounds
        // left them with.
        let whole = train_adaboost(10, None);
        let half = train_adaboost(5, None);
        assert_ne!(text(&half), text(&whole));
        let resumed = train_adaboost(5, Some(&half));
        let weights = |model: &AdaBoost| {
            let weights: Vec<(String, f64)> =
                model.feature_weights().map(|(f, w)| (f.to_string(), w)).collect();
            weights
        };
        let (whole_weights, resumed_weights) = (weights(&whole), weights(&resumed));
        assert_eq!(whole_weights.len(), resumed_weights.len());
        for ((f, w), (g, v)) in whole_weights.iter().zip(&resumed_weights) {
            assert_eq!(f, g);
            assert!((w - v).abs() < 1e-9, "{f}: {w} and {v}");
        }
        assert!((whole.bias() - resumed.bias()).abs() < 1e-9);
    }

    #[test]
    fn test_adaboost_goes_on_from_a_model_with_large_scores() {
        // exp(2 * 1000) is infinite, which would end the training at once.
        let mut base = AdaBoost::default();
        base.load_model_from_reader("UW4:は\t-1000\n0\n".as_bytes()).expect("load");
        assert_ne!(text(&train_adaboost(3, Some(&base))), text(&base));
    }

    #[test]
    fn test_adaboost_keeps_the_features_of_the_base_that_the_corpus_has_not() {
        let mut base = AdaBoost::default();
        base.load_model_from_reader("UW4:猿\t0.5\n-0.25\n".as_bytes()).expect("load");
        let model = train_adaboost(3, Some(&base));
        assert!(model.feature_weights().any(|(f, w)| f == "UW4:猿" && w == 0.5));
    }

    #[test]
    fn test_errors() {
        let running = AtomicBool::new(true);
        let japanese = Language::Japanese;
        let default = SegmentationOptions::default();
        let error = |text: &str, options: &SegmentationOptions| {
            segmentation(japanese, &corpus(text), options, &running, None)
                .expect_err("an error")
                .to_string()
        };
        assert!(
            error("これ\nそれ\n", &default).contains("no sentence of the corpus has two words")
        );
        assert!(error("猫 は\n", &default).contains("no word of the corpus has two characters"));
        let options = SegmentationOptions {
            epochs: 0,
            ..SegmentationOptions::default()
        };
        assert!(error(TAGGED, &options).contains("at least one epoch"));
        let options = SegmentationOptions {
            prune: Some(0),
            ..SegmentationOptions::default()
        };
        assert!(error(TAGGED, &options).contains("at least one feature"));

        let error = |text: &str, options: &PosOptions| {
            pos(japanese, &corpus(text), options, &running, None)
                .expect_err("an error")
                .to_string()
        };
        let default = PosOptions::default();
        assert!(error("これ は\n", &default).contains("a UPOS tag on every word"));
        assert!(error("猫/NOUN は/ADP\n", &default).contains("two characters"));
        let options = PosOptions {
            dominance: 0.5,
            ..PosOptions::default()
        };
        // Refused before the training, which would find no word to learn from.
        assert!(error("猫/NOUN は/ADP\n", &options).contains("dominance must be in"));
        // One word per sentence is enough: its first position counts.
        assert!(pos(japanese, &corpus("これ/PRON\n"), &default, &running, None).is_ok());

        let options = AdaBoostOptions::default();
        let error = adaboost(japanese, &corpus("これ\n"), &options, None, &running)
            .expect_err("an error")
            .to_string();
        assert!(error.contains("no sentence of the corpus has two words"), "{error}");
    }

    #[test]
    fn test_collapse_boundary_perceptron_matches_perceptron_argmax() -> Result<()> {
        let mut learner = AveragedPerceptron::new();
        // Overlapping feature sets so weights end up non-trivial for both
        // classes, including a feature shared by both.
        learner.add_instance(
            ["f1".to_string(), "shared".to_string()].into_iter().collect(),
            "B".to_string(),
        );
        learner.add_instance(
            ["f2".to_string(), "shared".to_string()].into_iter().collect(),
            "O".to_string(),
        );
        learner.add_instance(["f3".to_string()].into_iter().collect(), "B".to_string());
        learner.add_instance(["f4".to_string()].into_iter().collect(), "O".to_string());
        let running = AtomicBool::new(true);
        learner.train(5, &running);

        let adaboost = collapse_boundary_perceptron(&learner)?;

        let check = |feats: &[&str]| {
            let set: HashSet<String> = feats.iter().map(|s| s.to_string()).collect();
            let perceptron_b = learner.predict(&set) == "B";
            let adaboost_b = adaboost.predict(&set) == 1;
            assert_eq!(
                perceptron_b, adaboost_b,
                "mismatch for {:?}: perceptron_b={} adaboost_b={}",
                feats, perceptron_b, adaboost_b
            );
        };

        check(&["f1"]);
        check(&["f2"]);
        check(&["f3"]);
        check(&["f4"]);
        check(&["f1", "f2"]);
        check(&["shared"]);
        check(&[]); // tie on unseen features: both must favor "B"
        check(&["unseen_feature"]);

        Ok(())
    }

    #[test]
    fn test_collapse_boundary_perceptron_keeps_tw_features() -> Result<()> {
        // #336. A tie predicts B, so the O instance is the one that updates
        // the TW weight.
        let mut learner = AveragedPerceptron::new();
        learner.add_instance(
            ["TW1:abc".to_string(), "UW1:a".to_string()].into_iter().collect(),
            "O".to_string(),
        );
        learner.add_instance(["UW1:b".to_string()].into_iter().collect(), "B".to_string());
        let running = AtomicBool::new(true);
        learner.train(5, &running);

        let adaboost = collapse_boundary_perceptron(&learner)?;
        assert!(adaboost.feature_weights().any(|(f, w)| f == "TW1:abc" && w != 0.0));
        assert_eq!(adaboost.required_format_version(), 2);
        Ok(())
    }

    #[test]
    fn test_collapse_boundary_perceptron_keeps_qw_features() -> Result<()> {
        // #343: a QW* feature needs format v3, a TW* feature beside it less.
        let mut learner = AveragedPerceptron::new();
        learner.add_instance(
            ["QW2:abcd".to_string(), "TW1:abc".to_string(), "UW1:a".to_string()]
                .into_iter()
                .collect(),
            "O".to_string(),
        );
        learner.add_instance(["UW1:b".to_string()].into_iter().collect(), "B".to_string());
        let running = AtomicBool::new(true);
        learner.train(5, &running);

        let adaboost = collapse_boundary_perceptron(&learner)?;
        assert!(adaboost.feature_weights().any(|(f, w)| f == "QW2:abcd" && w != 0.0));
        assert!(adaboost.feature_weights().any(|(f, w)| f == "TW1:abc" && w != 0.0));
        assert_eq!(adaboost.required_format_version(), 3);
        Ok(())
    }
}
