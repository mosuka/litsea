//! Training: from a [`Corpus`] to a [`Model`] in one call (issue #504).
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
//! All three read the corpus in the form in which the segmenter reads a
//! sentence (issue #548): in Unicode NFC, and with the letters and marks that it
//! replaces in some languages. A corpus written in another form gives the same
//! model; a Vietnamese one if it has the spaces of its text, which decide whether
//! a tone mark moves. A character that combines with the word before, as a vowel
//! sign on its own can, belongs to that word.
//!
//! # From the two weights of the perceptron to one
//!
//! A model holds one weight per feature to decide where words start. The
//! perceptron has two, one for each of its classes `B` (a word starts here)
//! and `O`. The two are collapsed into their difference (issue #165), which
//! loses nothing.
//!
//! The perceptron has no bias term, so for any feature set `f` its class
//! scores are `score_B = sum_{feat in f} w_B[feat]` and `score_O =
//! sum_{feat in f} w_O[feat]`, and therefore `score_B - score_O = sum_{feat
//! in f} (w_B[feat] - w_O[feat])`. With these differences as weights and a
//! bias of zero, the decision rule `score >= 0.0` of a model is `score_B >=
//! score_O`. This includes the tie case (an empty or entirely-unseen feature
//! set): the perceptron's first-wins argmax picks class index 0, which is `B`
//! because classes are always sorted, the same class as `0.0 >= 0.0` picks.

use std::fmt;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::adaboost::AdaBoost;
use crate::corpus::Corpus;
use crate::error::{LitseaError, Result};
use crate::features::{FeatureWriter, WriteFeatures};
use crate::known_words::KnownWords;
use crate::language::Language;
use crate::metrics::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
use crate::model::boundary::BoundaryModel;
use crate::model::tagger::{LexiconEntry, TaggerModel, check_dominance};
use crate::model::{Model, check_pruning};
use crate::perceptron::{AveragedPerceptron, Averages, Instances};
use crate::upos::Upos;
use crate::word_features::write_word_features;

/// The dominance threshold of [`PosOptions::default`]. The value comes from
/// the prototype of issue #147, where 0.99 saved about 20% of the calls of the
/// classifier at a cost of 0.02 points of tagged F1. It was not measured again
/// with the bundled models, which are trained for more epochs.
pub const DEFAULT_DOMINANCE: f64 = 0.99;

/// Error returned when a string is not a valid two-stage feature-set name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid two-stage feature set: '{input}' (expected full, balanced, or fast)")]
pub struct ParseTwoStageFeatureSetError {
    /// The rejected input string.
    input: String,
}

/// The features of the tagger that [`pos`] trains (issue #147).
///
/// Features that a model does not have cost nothing when it tags, so the set
/// decides how fast and how good the model is:
///
/// | set | ja tagged F1 | relative throughput |
/// |-----|--------------|---------------------|
/// | `Full` | 93.41 | 1.0x |
/// | `Balanced` | 92.92 | ~1.5x |
/// | `Fast` (default) | 92.71 | ~1.7x |
///
/// Caveat: this table reflects the original #167 prototype sweep (10
/// training epochs), not the bundled models (50 epochs) — for example the
/// bundled `japanese_pos.model` uses `Fast` and reaches 93.20%
/// tagged F1, not the 92.71% above. The rows are still useful for the
/// *relative* full/balanced/fast comparison; for current, per-model
/// figures see `docs/src/algorithm/two-stage-tagging.md`.
///
/// Segmentation quality is identical across sets (it is decided by
/// stage 1).
///
/// Marked `#[non_exhaustive]`: new feature sets may be added, so external
/// `match` expressions must carry a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TwoStageFeatureSet {
    /// Every word template (quality-leaning).
    Full,
    /// The `Fast` templates plus first/last char identity and the word
    /// type string.
    Balanced,
    /// The minimal measured set: surface, word length, first/last char
    /// type, adjacent context char + type, 2-char prefix/suffix.
    #[default]
    Fast,
}

impl fmt::Display for TwoStageFeatureSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TwoStageFeatureSet::Full => write!(f, "full"),
            TwoStageFeatureSet::Balanced => write!(f, "balanced"),
            TwoStageFeatureSet::Fast => write!(f, "fast"),
        }
    }
}

impl FromStr for TwoStageFeatureSet {
    type Err = ParseTwoStageFeatureSetError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "full" => Ok(TwoStageFeatureSet::Full),
            "balanced" => Ok(TwoStageFeatureSet::Balanced),
            "fast" => Ok(TwoStageFeatureSet::Fast),
            _ => Err(ParseTwoStageFeatureSetError {
                input: s.to_string(),
            }),
        }
    }
}

impl TwoStageFeatureSet {
    /// Returns whether the word template with this id is part of the set.
    pub(crate) fn includes(self, template_id: usize) -> bool {
        use crate::word_features::{
            T_CL1, T_CR1, T_FC, T_FT, T_L1, T_LC, T_LT, T_P2, T_R1, T_S2, T_TS, T_WL, T_WS,
        };
        match self {
            TwoStageFeatureSet::Full => true,
            TwoStageFeatureSet::Balanced => {
                TwoStageFeatureSet::Fast.includes(template_id)
                    || matches!(template_id, id if id == T_FC || id == T_LC || id == T_TS)
            }
            TwoStageFeatureSet::Fast => matches!(
                template_id,
                id if id == T_WS
                    || id == T_WL
                    || id == T_FT
                    || id == T_LT
                    || id == T_L1
                    || id == T_R1
                    || id == T_CL1
                    || id == T_CR1
                    || id == T_P2
                    || id == T_S2
            ),
        }
    }
}

/// How to train with [`segmentation`].
#[derive(Debug, Clone, PartialEq)]
pub struct SegmentationOptions {
    /// How many times to go through the corpus. Default: 10.
    pub epochs: usize,
    /// Whether to leave out the 16 feature templates that read the
    /// boundaries decided before (issue #183). The model is then faster.
    /// Default: `false`.
    pub tag_free: bool,
    /// How many features to keep, those of the largest absolute weight. The
    /// model is then trained a second time, for as many epochs, with these
    /// alone, so that its weights make up for the features that are gone.
    /// [`Model::pruned`] keeps the weights of the first training. Default:
    /// `None`, all of them.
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
///
/// With [`SegmentationOptions::prune`], these are the epochs of the second
/// training; it is not called during the first.
pub type AfterEpoch<'a> = &'a mut dyn FnMut(usize, Model) -> Result<()>;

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
/// The model, and its metrics on the corpus. If the training was stopped
/// before the second one with [`SegmentationOptions::prune`] had been through
/// the corpus once, the model is the pruned one of the first training, and the
/// metrics are those before it was pruned.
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
/// let segmenter = Segmenter::new(model);
/// assert_eq!(segmenter.segment("これはペンです"), ["これ", "は", "ペン", "です"]);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
pub fn segmentation(
    language: Language,
    corpus: &Corpus,
    options: &SegmentationOptions,
    running: &AtomicBool,
    mut after_epoch: Option<AfterEpoch<'_>>,
) -> Result<(Model, MulticlassMetrics)> {
    check_epochs(options.epochs)?;
    if let Some(count) = options.prune {
        check_pruning(count)?;
    }

    let corpus = &*corpus.normalized(language);
    let known = known_words(language, corpus, None);
    let writer = FeatureWriter::new(language).tag_free(options.tag_free);
    let mut perceptron = boundary_perceptron(&writer, corpus, &known, false, |_| true)?;
    // With pruning, the epochs to follow are those of the second training.
    let followed = if options.prune.is_none() { after_epoch.take() } else { None };
    train_boundary(language, &mut perceptron, &known, options.epochs, running, followed)?;
    let averages = perceptron.averages();
    let metrics = averages.metrics();
    let model = learned(boundary_model(language, &averages, &known)?)?;
    drop(perceptron);
    let Some(count) = options.prune else {
        return Ok((model, metrics));
    };
    let pruned = model.pruned(count)?;
    let retrained = retrained(&pruned, corpus, &known, options.epochs, running, after_epoch)?;
    Ok(retrained.unwrap_or((pruned, metrics)))
}

/// Trains a segmentation model anew with the features that it has: the
/// weights that fitted the features now pruned do not fit without them.
///
/// # Arguments
/// * `model` - The pruned model.
/// * `corpus`, `epochs`, `running`, `after_epoch` - As for [`segmentation`].
/// * `known` - The [`known_words`] of the corpus.
///
/// # Returns
/// The new model and its metrics on the corpus. `None` if the training was
/// stopped before it had been through the corpus once, or found no weights:
/// `model` is the better one then.
///
/// # Errors
/// The error of `after_epoch`.
fn retrained(
    model: &Model,
    corpus: &Corpus,
    known: &KnownWords,
    epochs: usize,
    running: &AtomicBool,
    after_epoch: Option<AfterEpoch<'_>>,
) -> Result<Option<(Model, MulticlassMetrics)>> {
    let language = model.language();
    let kept: FxHashSet<&str> = model.boundary().weights().map(|(feature, _)| feature).collect();
    let writer = FeatureWriter::new(language).tag_free(model.is_tag_free());
    let mut perceptron =
        boundary_perceptron(&writer, corpus, known, false, |feature| kept.contains(feature))?;
    if train_boundary(language, &mut perceptron, known, epochs, running, after_epoch)? == 0 {
        return Ok(None);
    }
    let averages = perceptron.averages();
    let metrics = averages.metrics();
    let model = boundary_model(language, &averages, known)?;
    Ok((model.num_features() > 0).then_some((model, metrics)))
}

/// Trains a boundary perceptron.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `perceptron` - The perceptron, with its instances.
/// * `known` - The [`known_words`] of the corpus.
/// * `epochs`, `running`, `after_epoch` - As for [`segmentation`].
///
/// # Returns
/// How many times it went through all instances.
///
/// # Errors
/// The error of `after_epoch`.
fn train_boundary(
    language: Language,
    perceptron: &mut AveragedPerceptron,
    known: &KnownWords,
    epochs: usize,
    running: &AtomicBool,
    mut after_epoch: Option<AfterEpoch<'_>>,
) -> Result<usize> {
    let mut whole_epochs = 0;
    for epoch in 1..=epochs {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        perceptron.train_epoch(running);
        whole_epochs += usize::from(running.load(Ordering::SeqCst));
        if let Some(after_epoch) = &mut after_epoch {
            after_epoch(epoch, boundary_model(language, &perceptron.averages(), known)?)?;
        }
    }
    Ok(whole_epochs)
}

/// Makes a segmentation model of the weights of a boundary perceptron and of
/// the [`known_words`] of its corpus.
fn boundary_model(
    language: Language,
    averages: &Averages<'_>,
    known: &KnownWords,
) -> Result<Model> {
    let boundary = collapse_boundary_perceptron(averages)?.with_words(known.words());
    Ok(Model::new(language, boundary, None))
}

/// Returns the words of a corpus for the features `KW1` and `KW2`, none for a
/// language without them.
///
/// A sentence that the corpus has more than once counts once: a copy, as in a
/// corpus that is named twice for more weight, does not show that a string is a
/// word anywhere else.
///
/// The words of `base`, a model to go on from, are added, as its features read
/// them. One that the corpus has too counts as often as there: `base` may be a
/// model of the same corpus, and then nothing else shows that it is a word.
fn known_words(language: Language, corpus: &Corpus, base: Option<&Model>) -> KnownWords {
    if !language.templates().kw {
        return KnownWords::default();
    }
    let mut seen = FxHashSet::default();
    let mut known: KnownWords = corpus
        .sentences()
        .map(|sentence| sentence.into_iter().map(|(word, _)| word).collect::<Vec<_>>())
        .filter(|words| seen.insert(words.clone()))
        .flatten()
        .collect();
    for word in base.iter().flat_map(|base| base.boundary().words()) {
        if known.count(word) == 0 {
            known.add(word);
        }
    }
    known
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
    mut after_epoch: Option<AfterEpoch<'_>>,
) -> Result<(Model, TwoStageMetrics)> {
    check_epochs(options.epochs)?;
    check_dominance(options.dominance)?;
    corpus.require_tags()?;
    let corpus = &*corpus.normalized(language);

    // The first position of a sentence is an instance here, and is not for
    // `segmentation`; see `FeatureWriter::rows`.
    let known = known_words(language, corpus, None);
    let writer = FeatureWriter::new(language);
    let mut stage1 = boundary_perceptron(&writer, corpus, &known, true, |_| true)?;
    let mut tagged = Instances::default();
    let mut lexicon = LexiconCounts::default();
    for sentence in corpus.sentences() {
        // Only the words of whitespace have no tag.
        let words = sentence.into_iter().map(|(word, tag)| (word, tag.unwrap_or(Upos::X)));
        word_rows(language, words, options.feature_set, &mut lexicon, |tag, features| {
            tagged.add(&tag.to_string(), |push| features.iter().for_each(|f| push(f)));
        });
    }
    let mut stage2 = AveragedPerceptron::new(tagged);
    let lexicon = lexicon.finish();
    for epoch in 1..=options.epochs {
        if !running.load(Ordering::SeqCst) {
            break;
        }
        stage1.train_epoch(running);
        stage2.train_epoch(running);
        if let Some(after_epoch) = &mut after_epoch {
            let (stage1, stage2) = (stage1.averages(), stage2.averages());
            let lexicon = lexicon.clone();
            let dominance = options.dominance;
            after_epoch(epoch, pos_model(language, &stage1, &stage2, lexicon, dominance)?)?;
        }
    }
    finished_pos(language, &stage1, &stage2, lexicon, options.dominance)
}

/// Makes a POS model of the weights of its two stages, and of its lexicon.
fn pos_model(
    language: Language,
    stage1: &Averages<'_>,
    stage2: &Averages<'_>,
    lexicon: Vec<(String, LexiconEntry)>,
    dominance: f64,
) -> Result<Model> {
    let boundary = collapse_boundary_perceptron(stage1)?;
    let tags = stage2.class_names().iter().map(|name| {
        name.parse()
            .map_err(|e| LitseaError::InvalidData(format!("a class of the tagger: {e}")))
    });
    let tags: Vec<Upos> = tags.collect::<Result<_>>()?;
    let tagger = TaggerModel::new(tags, stage2.feature_class_weights(), lexicon, dominance);
    // The words of the lexicon are those of the corpus.
    let boundary = if language.templates().kw {
        boundary.with_words(tagger.words())
    } else {
        boundary
    };
    Ok(Model::new(language, boundary, Some(tagger)))
}

/// Makes a POS model of its two stages after their training.
///
/// # Errors
/// Returns [`LitseaError::NothingLearned`] if one of the stages has not been
/// trained: the second one starts after the first epoch of the first.
fn finished_pos(
    language: Language,
    stage1: &AveragedPerceptron,
    stage2: &AveragedPerceptron,
    lexicon: Vec<(String, LexiconEntry)>,
    dominance: f64,
) -> Result<(Model, TwoStageMetrics)> {
    if !stage2.has_trained() {
        return Err(LitseaError::NothingLearned);
    }
    let (stage1, stage2) = (stage1.averages(), stage2.averages());
    let metrics = TwoStageMetrics {
        stage1: stage1.metrics(),
        stage2: stage2.metrics(),
    };
    Ok((learned(pos_model(language, &stage1, &stage2, lexicon, dominance)?)?, metrics))
}

/// Trains a word-segmentation model by boosting: each round adds weight to
/// the one feature that best corrects the model so far.
///
/// # Arguments
/// * `language` - The language of the corpus.
/// * `corpus` - The corpus. Its tags are not used.
/// * `options` - How to train.
/// * `base` - A segmentation model of the language to go on from, or `None`
///   to start anew. It should be one that boosting gave. A model of
///   [`segmentation`], as the bundled ones are, gets worse: its scores are
///   so large that the few positions it gets wrong outweigh all others.
/// * `running` - As for [`segmentation`].
///
/// # Returns
/// The model, and its metrics on the corpus.
///
/// # Errors
/// As [`segmentation`], and [`LitseaError::InvalidInput`] if `base` is a POS
/// model or one of another language. [`LitseaError::NothingLearned`] can also
/// mean that the threshold is too high.
pub fn adaboost(
    language: Language,
    corpus: &Corpus,
    options: &AdaBoostOptions,
    base: Option<&Model>,
    running: &AtomicBool,
) -> Result<(Model, BinaryMetrics)> {
    if let Some(base) = base {
        if base.language() != language {
            return Err(LitseaError::InvalidInput(format!(
                "the model to go on from is one for {}, not for {language}",
                base.language()
            )));
        }
        if base.tagger().is_some() {
            return Err(LitseaError::InvalidInput(
                "the model to go on from is a POS model, and boosting trains a segmentation model"
                    .to_string(),
            ));
        }
    }
    let corpus = &*corpus.normalized(language);
    check_boundaries(corpus, false)?;
    let known = known_words(language, corpus, base);
    let writer = FeatureWriter::new(language).tag_free(options.tag_free);
    let mut learner = AdaBoost::from_rows(base.map(Model::boundary), |sink| {
        boundary_rows(&writer, corpus, &known, false, sink);
    });
    learner.train(options.iterations, options.threshold, running);
    let metrics = learner.metrics();
    let boundary = learner.model().with_words(known.words());
    Ok((learned(Model::new(language, boundary, None))?, metrics))
}

/// Returns a model that has a feature to find words with.
///
/// # Errors
/// Returns [`LitseaError::NothingLearned`] for one without.
fn learned(model: Model) -> Result<Model> {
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

/// Calls `sink` for every position of a corpus with what writes its features
/// and whether a word starts there.
///
/// # Arguments
/// * `writer` - The writer for the language of the corpus.
/// * `corpus` - The corpus.
/// * `known` - The [`known_words`] of the corpus.
/// * `include_first` - Whether to include the first position of a sentence,
///   which always starts a word.
/// * `sink` - Receives the rows, in the order of the corpus.
fn boundary_rows(
    writer: &FeatureWriter,
    corpus: &Corpus,
    known: &KnownWords,
    include_first: bool,
    mut sink: impl FnMut(WriteFeatures<'_>, bool),
) {
    for sentence in corpus.sentences() {
        let words = sentence.into_iter().map(|(word, _)| word);
        writer.rows(words, include_first, known, &mut sink);
    }
}

/// Makes a perceptron with the positions of a corpus as its instances, of
/// the classes `B` (a word starts here) and `O`.
///
/// # Arguments
/// * `writer`, `corpus`, `known`, `include_first` - As for [`boundary_rows`].
/// * `keep` - Whether to have a feature in the instances.
///
/// # Errors
/// As [`check_boundaries`].
fn boundary_perceptron(
    writer: &FeatureWriter,
    corpus: &Corpus,
    known: &KnownWords,
    include_first: bool,
    keep: impl Fn(&str) -> bool,
) -> Result<AveragedPerceptron> {
    check_boundaries(corpus, include_first)?;
    let mut instances = Instances::default();
    boundary_rows(writer, corpus, known, include_first, |write, starts| {
        instances.add(if starts { "B" } else { "O" }, |push| {
            write(&mut |feature| {
                if keep(feature) {
                    push(feature);
                }
            });
        });
    });
    Ok(AveragedPerceptron::new(instances))
}

/// Collapses a 2-class boundary perceptron (classes `B` and `O`) into one
/// weight per feature and a bias of zero; see the module docs.
///
/// # Arguments
/// * `averages` - The weights of the perceptron.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] if a class is missing.
fn collapse_boundary_perceptron(averages: &Averages<'_>) -> Result<BoundaryModel> {
    let classes = averages.class_names();
    let index = |class: &str| {
        classes.iter().position(|c| c == class).ok_or_else(|| {
            LitseaError::InvalidData(format!("the boundary model has no '{class}' class"))
        })
    };
    let (b, o) = (index("B")?, index("O")?);
    let weights = averages
        .feature_class_weights()
        .map(|(feature, weights)| (feature.to_string(), weights[b] - weights[o]))
        .collect();
    Ok(BoundaryModel::new(weights, 0.0))
}

/// How often each word of a corpus has each tag.
#[derive(Default)]
struct LexiconCounts {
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

    /// Returns the words with their tags and counts, in any order.
    fn finish(self) -> Vec<(String, LexiconEntry)> {
        self.counts
            .into_iter()
            .map(|(surface, counts)| (surface, counts.into_iter().collect()))
            .collect()
    }
}

/// Counts the words of a sentence for the lexicon, and calls `sink` for
/// every word with its tag and the features of the tagger.
///
/// A word of whitespace is no instance (such words would form one
/// degenerate class and distort the metrics on the corpus), but it is in the
/// lexicon and in the context of its neighbours. Its entry has no effect on
/// the tags (#597): a word of whitespace is `X` without the lexicon.
///
/// # Arguments
/// * `language` - The language of the sentence.
/// * `words` - The words and their tags, in order.
/// * `feature_set` - Which word templates to render.
/// * `lexicon` - Receives the counts.
/// * `sink` - Receives the rows, in the order of the words.
fn word_rows<'a>(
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
    use unicode_normalization::UnicodeNormalization;

    use super::*;
    use crate::perceptron::perceptron;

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

    fn text(model: &Model) -> String {
        let mut text = Vec::new();
        model.write_to(&mut text).expect("write");
        String::from_utf8(text).expect("UTF-8")
    }

    /// The lines of a section of a model file.
    fn section<'a>(model: &'a str, name: &str) -> Vec<&'a str> {
        let lines = model.lines().skip_while(|line| *line != name).skip(1);
        lines.take_while(|line| !line.starts_with('[')).collect()
    }

    fn train_segmentation(corpus: &Corpus, options: &SegmentationOptions) -> Model {
        let running = AtomicBool::new(true);
        segmentation(Language::Japanese, corpus, options, &running, None)
            .expect("train")
            .0
    }

    fn train_pos(options: &PosOptions) -> Model {
        let running = AtomicBool::new(true);
        pos(Language::Japanese, &corpus(TAGGED), options, &running, None)
            .expect("train")
            .0
    }

    fn train_adaboost(iterations: usize, base: Option<&Model>) -> Model {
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
            ..SegmentationOptions::default()
        };
        let whole = train_segmentation(&corpus(&untagged()), &options);
        let model = text(&whole.pruned(12).expect("prune"));
        // The bias, the last of these lines, is zero as it is, not the rest of a sum.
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
        assert_eq!(section(&model, "[boundary]"), expected);
        // The tags of a tagged corpus change nothing.
        assert_eq!(train_segmentation(&corpus(TAGGED), &options), whole);
    }

    /// With pruning, the features are those of the pruned model, and the
    /// weights those of a second training.
    #[test]
    fn test_pruning_trains_again() -> Result<()> {
        let corpus = corpus(TAGGED);
        let japanese = Language::Japanese;
        let options = |prune| SegmentationOptions {
            epochs: 4,
            tag_free: true,
            prune,
        };
        let train = |stop_after: usize| {
            let running = AtomicBool::new(true);
            let mut models = Vec::new();
            let mut after_epoch = |epoch, model: Model| {
                models.push(model);
                assert_eq!(epoch, models.len());
                running.store(epoch < stop_after, Ordering::SeqCst);
                Ok(())
            };
            segmentation(japanese, &corpus, &options(Some(7)), &running, Some(&mut after_epoch))
                .map(|(model, metrics)| (model, metrics, models))
        };
        let (model, metrics, models) = train(5)?;
        let pruned = train_segmentation(&corpus, &options(None)).pruned(7)?;
        let features = |model: &Model| -> Vec<String> {
            model.boundary().weights().map(|(feature, _)| feature.to_string()).collect()
        };
        assert_eq!(features(&model), features(&pruned));
        assert_ne!(model, pruned);
        let expected = [
            "BC1:II\t0.14516129032258066",
            "BW3:です\t1.8225806451612903",
            "UW2:は\t-1.435483870967742",
            "UW4:で\t1.8225806451612903",
            "UW4:は\t1.4838709677419355",
            "UW5:す\t1.8225806451612903",
            "WC4:はI\t1.4838709677419355",
            "0",
        ];
        assert_eq!(section(&text(&model), "[boundary]"), expected);
        // The metrics are those of the model, not of the first training.
        let weights: FxHashMap<&str, f64> = model.boundary().weights().collect();
        let mut right = 0;
        let writer = FeatureWriter::new(japanese);
        boundary_rows(&writer, &corpus, &KnownWords::default(), false, |write, starts| {
            let mut score = 0.0;
            write(&mut |feature| score += weights.get(feature).unwrap_or(&0.0));
            right += u32::from((score >= 0.0) == starts);
        });
        assert_eq!((metrics.num_instances, right), (31, 20));
        assert_eq!(metrics.accuracy, 20.0 / 31.0 * 100.0);

        // The epochs that are followed are those of the second training.
        assert_eq!(models.len(), 4);
        assert_eq!(models[3], model);
        assert_ne!(models[1], model);
        let (stopped, _, _) = train(2)?;
        assert_eq!(stopped, models[1]);
        Ok(())
    }

    /// The pruned model stays if the second training gives nothing better.
    #[test]
    fn test_pruning_keeps_the_first_weights() -> Result<()> {
        let corpus = corpus(TAGGED);
        let model = train_segmentation(&corpus, &SegmentationOptions::default()).pruned(7)?;
        let retrained = |model: &Model, running: bool| {
            let known = KnownWords::default();
            retrained(model, &corpus, &known, 3, &AtomicBool::new(running), None)
        };
        assert!(retrained(&model, true)?.is_some());
        // Stopped before the end of its first epoch.
        assert!(retrained(&model, false)?.is_none());
        // Its features teach it nothing.
        let weights = vec![("UW4:犬".to_string(), 1.0)];
        let other = Model::new(Language::Japanese, BoundaryModel::new(weights, 0.0), None);
        assert!(retrained(&other, true)?.is_none());
        Ok(())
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

        let stage1 = text(&Model::new(Language::English, model.boundary().pruned(12), None));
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
        assert_eq!(section(&stage1, "[boundary]"), expected);

        let model = text(&model);
        assert!(model.contains("\ndominance\t0.9\ntags\tDET NOUN PRON PUNCT VERB\n"), "{model}");
        // Space words are in the lexicon.
        let expected = [
            " \tX:6",
            ".\tPUNCT:1",
            "I\tPRON:1",
            "me\tPRON:1",
            "saw\tNOUN:2,VERB:2",
            "the\tDET:2",
        ];
        assert_eq!(section(&model, "[lexicon]"), expected);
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
        let stage2 = section(&model, "[tagger]").into_iter();
        let beside = stage2.filter(|line| line.starts_with("L1:") || line.starts_with("R1:"));
        assert_eq!(beside.collect::<Vec<_>>(), expected);
        Ok(())
    }

    #[test]
    fn test_after_epoch_gets_the_model_of_that_many_epochs() -> Result<()> {
        let running = AtomicBool::new(true);
        let corpus = corpus(TAGGED);
        let japanese = Language::Japanese;
        let options = |epochs| SegmentationOptions {
            epochs,
            tag_free: true,
            prune: None,
        };
        let mut models = Vec::new();
        let mut after_epoch = |epoch, model: Model| {
            assert_eq!(epoch, models.len() + 1);
            models.push(text(&model));
            Ok(())
        };
        let (model, _) =
            segmentation(japanese, &corpus, &options(4), &running, Some(&mut after_epoch))?;
        assert_eq!(models.len(), 4);
        assert_eq!(models[3], text(&model));
        for (epoch, found) in (1..).zip(&models) {
            assert_eq!(*found, text(&train_segmentation(&corpus, &options(epoch))), "{epoch}");
        }
        assert_ne!(models[0], models[3]);

        let options = |epochs| PosOptions {
            epochs,
            ..PosOptions::default()
        };
        let mut models = Vec::new();
        let mut after_epoch = |_, model: Model| {
            models.push(text(&model));
            Ok(())
        };
        pos(japanese, &corpus, &options(3), &running, Some(&mut after_epoch))?;
        let expected: Vec<String> =
            (1..=3).map(|epochs| text(&train_pos(&options(epochs)))).collect();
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
        let rows = || {
            let writer = FeatureWriter::new(Language::Japanese);
            let known = KnownWords::default();
            boundary_perceptron(&writer, &corpus(TAGGED), &known, true, |_| true).expect("rows")
        };
        let untrained = rows();
        let mut stage1 = rows();
        stage1.train_epoch(&running);
        let mut stage2 = perceptron(&[("WS:犬", "NOUN")]);
        let finished = |stage1: &AveragedPerceptron, stage2: &AveragedPerceptron| {
            let mut lexicon = LexiconCounts::default();
            lexicon.observe("犬", Upos::NOUN);
            finished_pos(Language::Japanese, stage1, stage2, lexicon.finish(), 0.99)
        };
        // As when the training is stopped in its first epoch, before the
        // second stage.
        let error = finished(&stage1, &stage2).expect_err("no tagger");
        assert!(matches!(error, LitseaError::NothingLearned), "{error:?}");
        // One tag is learned without a weight.
        stage2.train_epoch(&running);
        let (model, _) = finished(&stage1, &stage2).expect("a tagger of one tag");
        assert_eq!((model.tags(), model.num_tagger_features()), (&[Upos::NOUN][..], 0));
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
        assert!(!pruned.is_tag_free());
    }

    #[test]
    fn test_adaboost_tag_free() {
        let train = |tag_free| {
            let options = AdaBoostOptions {
                iterations: 30,
                tag_free,
                ..AdaBoostOptions::default()
            };
            let running = AtomicBool::new(true);
            let model = adaboost(Language::Japanese, &corpus(TAGGED), &options, None, &running);
            model.expect("train").0
        };
        assert!(!train(false).is_tag_free());
        assert!(train(true).is_tag_free());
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
        assert_eq!(whole.num_features(), resumed.num_features());
        for ((f, w), (g, v)) in whole.boundary().weights().zip(resumed.boundary().weights()) {
            assert_eq!(f, g);
            assert!((w - v).abs() < 1e-9, "{f}: {w} and {v}");
        }
        assert!((whole.bias() - resumed.bias()).abs() < 1e-9);
    }

    #[test]
    fn test_adaboost_goes_on_from_a_model_with_large_scores() {
        // exp(2 * 1000) is infinite, which would end the training at once.
        let base = BoundaryModel::from_text("UW4:は\t-1000\n0\n");
        let base = Model::new(Language::Japanese, base, None);
        assert_ne!(text(&train_adaboost(3, Some(&base))), text(&base));
    }

    #[test]
    fn test_adaboost_keeps_the_features_of_the_base_that_the_corpus_has_not() {
        let base = BoundaryModel::from_text("UW4:猿\t0.5\n-0.25\n");
        let base = Model::new(Language::Japanese, base, None);
        let model = train_adaboost(3, Some(&base));
        assert_eq!(model.boundary().weight("UW4:猿"), 0.5);
    }

    /// A corpus of Hebrew: after `ל`, a string is a word if the corpus has it
    /// elsewhere.
    const HEBREW: &str = "ל/ADP עיר/NOUN ./PUNCT\nעיר/NOUN ./PUNCT\nלשון/NOUN ./PUNCT\n\
                          ל/ADP בית/NOUN ./PUNCT\nבית/NOUN ./PUNCT\nלבן/ADJ ./PUNCT\n";

    /// The words of a corpus go into a model of a language whose features look
    /// them up, and the features read the corpus without the unit (issue #442).
    #[test]
    fn test_known_words() -> Result<()> {
        let running = AtomicBool::new(true);
        let (hebrew, corpus) = (Language::Hebrew, corpus(HEBREW));
        let words = ["בית", "ל", "לבן", "לשון", "עיר"];
        let options = SegmentationOptions {
            epochs: 3,
            tag_free: true,
            prune: None,
        };
        let (model, _) = segmentation(hebrew, &corpus, &options, &running, None)?;
        assert_eq!(model.boundary().words(), words);
        assert_eq!(model.num_known_words(), words.len());
        assert_eq!(section(&text(&model), "[words]"), words);
        // `עיר` is a word of another line too, and `שון` of none.
        let known = |model: &Model| -> Vec<(String, f64)> {
            let weights = model.boundary().weights();
            let known = weights.filter(|(feature, _)| feature.starts_with("KW1:ל "));
            known.map(|(feature, weight)| (feature.to_string(), weight)).collect()
        };
        let weights = known(&model);
        assert!(weights.iter().any(|(f, w)| f == "KW1:ל 0-" && *w > 0.0), "{weights:?}");
        assert!(weights.iter().any(|(f, w)| f == "KW1:ל --" && *w < 0.0), "{weights:?}");
        assert_eq!(weights.len(), 2, "{weights:?}");

        // Whatever the training, also with a second one after pruning.
        let pruned = SegmentationOptions {
            prune: Some(5),
            ..options
        };
        let (model, _) = segmentation(hebrew, &corpus, &pruned, &running, None)?;
        assert_eq!((model.num_features(), model.boundary().words().len()), (5, words.len()));
        let (model, _) = pos(hebrew, &corpus, &PosOptions::default(), &running, None)?;
        assert_eq!(model.boundary().words(), words);
        assert_eq!(known(&model).len(), 2);

        // AdaBoost: the features of the model that it goes on from read its
        // words, so they stay.
        let options = AdaBoostOptions::default();
        let (base, _) = adaboost(hebrew, &corpus, &options, None, &running)?;
        assert_eq!(base.boundary().words(), words);
        let other = Corpus::parse("ל/ADP עיר/NOUN\nעיר/NOUN\nארץ/NOUN\n", None)?;
        let (model, _) = adaboost(hebrew, &other, &options, Some(&base), &running)?;
        assert_eq!(model.boundary().words(), ["ארץ", "בית", "ל", "לבן", "לשון", "עיר"]);

        // No other language has any.
        let model = train_segmentation(&corpus, &SegmentationOptions::default());
        assert_eq!(model.num_known_words(), 0);
        assert!(!text(&model).contains("[words]"));
        Ok(())
    }

    /// A word is known in its own unit if another sentence has it, not if a copy
    /// of the sentence or a model of the same corpus has it (issue #442).
    #[test]
    fn test_known_words_of_a_repeated_corpus() -> Result<()> {
        let hebrew = Language::Hebrew;
        let known = |texts: &[&str], base: Option<&Model>| -> Result<Vec<(String, usize)>> {
            let corpus = Corpus::parse(texts.concat(), None)?;
            let known = known_words(hebrew, &corpus, base);
            let words = known.words().map(|word| (word.to_string(), known.count(word)));
            let mut words: Vec<_> = words.collect();
            words.sort();
            Ok(words)
        };
        let once = known(&[HEBREW], None)?;
        let counts: Vec<_> = once.iter().map(|(word, count)| (word.as_str(), *count)).collect();
        assert_eq!(counts, [("בית", 2), ("ל", 2), ("לבן", 1), ("לשון", 1), ("עיר", 2)]);
        assert_eq!(known(&[HEBREW, HEBREW], None)?, once);
        let more = known(&[HEBREW, "לבן/ADJ ,/PUNCT\n"], None)?;
        assert!(more.contains(&("לבן".to_string(), 2)), "{more:?}");

        let options = AdaBoostOptions::default();
        let running = AtomicBool::new(true);
        let (base, _) = adaboost(hebrew, &corpus(HEBREW), &options, None, &running)?;
        assert_eq!(known(&[HEBREW], Some(&base))?, once);
        let other = known(&["ארץ/NOUN\n"], Some(&base))?;
        assert_eq!(other.len(), once.len() + 1, "{other:?}");
        Ok(())
    }

    /// A corpus written in another form than the one that the segmenter scores
    /// gives the model of the corpus in that form (issue #548).
    #[test]
    fn test_a_corpus_in_another_form_gives_the_same_model() -> Result<()> {
        // The language, a corpus as the segmenter reads it, and what the other
        // one has instead; nothing for the corpus in NFD.
        type Replaced<'a> = &'a [(&'a str, &'a str)];
        let cases: [(Language, &str, Replaced); 8] = [
            (
                Language::Persian,
                "کتاب/NOUN\t \tبازی/NOUN\t./PUNCT\nبازی/PROPN\t \tرفت/VERB\t./PUNCT\n",
                &[("ی", "ي"), ("ک", "ك")],
            ),
            (
                Language::Romanian,
                "orașul/NOUN\t \ts/PRON\t-/PUNCT\ta/AUX\nIași/PROPN\t \tși/CCONJ\t \tțara/NOUN\n",
                &[("ș", "ş"), ("ț", "ţ"), ("-", "\u{2011}")],
            ),
            (
                Language::Hebrew,
                "ל/ADP\tצה\"ל/PROPN\t \tג'ון/PROPN\nצה\"ל/PROPN\t \tל/ADP\tעיר/NOUN\n",
                &[("\"", "״"), ("'", "׳")],
            ),
            (
                Language::Turkish,
                "Ankara'da/PROPN\t \tkaldı/VERB\n\"/PUNCT\tata'nın/NOUN\t\"/PUNCT\t \tev/NOUN\n",
                &[("\"", "”"), ("'", "’")],
            ),
            (
                Language::Vietnamese,
                "văn hóa/NOUN\t \tkhỏe/ADJ\t./PUNCT\nhóa/VERB\t \tthủy/NOUN\t./PUNCT\n",
                &[("óa", "oá"), ("ỏe", "oẻ"), ("ủy", "uỷ")],
            ),
            (Language::French, "été/NOUN\t \tpassé/ADJ\npassé/NOUN\t \tà/ADP\n", &[]),
            (Language::Korean, "각하/NOUN\t가/ADP\t \t온다/VERB\n각/DET\t \t나라/NOUN\n", &[]),
            // A character of a word that combines with the word before.
            (
                Language::Korean,
                "각/NOUN\t다/PART\t \t온다/VERB\n각/DET\t \t나라/NOUN\n",
                &[("각/NOUN\t다", "가/NOUN\t\u{11A8}다")],
            ),
        ];
        let running = AtomicBool::new(true);
        let mut failures = Vec::new();
        for (language, standard, replaced) in cases {
            let other = if replaced.is_empty() {
                standard.nfd().collect()
            } else {
                replaced.iter().fold(standard.to_string(), |text, (from, to)| {
                    assert!(text.contains(from), "{language}: {from}");
                    text.replace(from, to)
                })
            };
            let (standard, other) = (corpus(standard), corpus(&other));
            let options = SegmentationOptions::default();
            let train = |corpus| -> Result<_> {
                let pruned = SegmentationOptions {
                    prune: Some(5),
                    ..options
                };
                Ok([
                    segmentation(language, corpus, &options, &running, None)?.0,
                    segmentation(language, corpus, &pruned, &running, None)?.0,
                    pos(language, corpus, &PosOptions::default(), &running, None)?.0,
                    adaboost(language, corpus, &AdaBoostOptions::default(), None, &running)?.0,
                ])
            };
            let (expected, got) = (train(&standard)?, train(&other)?);
            for (i, way) in ["segmentation", "pruned", "pos", "adaboost"].iter().enumerate() {
                if text(&got[i]) != text(&expected[i]) {
                    failures.push(format!("{language}: {way}"));
                }
                // The known words of KW1 and KW2 are among what is compared.
                let knows = matches!(language, Language::Hebrew | Language::Turkish);
                assert_eq!(!expected[i].boundary().words().is_empty(), knows, "{language}: {way}");
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
        Ok(())
    }

    #[test]
    fn test_errors() {
        let running = AtomicBool::new(true);
        let japanese = Language::Japanese;
        let default_segmentation = SegmentationOptions::default();
        let error = |text: &str, options: &SegmentationOptions| {
            segmentation(japanese, &corpus(text), options, &running, None)
                .expect_err("an error")
                .to_string()
        };
        assert!(
            error("これ\nそれ\n", &default_segmentation)
                .contains("no sentence of the corpus has two words")
        );
        assert!(
            error("猫 は\n", &default_segmentation)
                .contains("no word of the corpus has two characters")
        );
        let options = SegmentationOptions {
            epochs: 0,
            ..SegmentationOptions::default()
        };
        assert!(error(TAGGED, &options).contains("at least one epoch"));
        let options = SegmentationOptions {
            prune: Some(0),
            ..SegmentationOptions::default()
        };
        // Refused before the training, which would find no word to learn from.
        assert!(error("猫 は\n", &options).contains("at least one feature"));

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
        // A base that does not fit is refused before anything else.
        let segmentation = train_segmentation(&corpus(TAGGED), &default_segmentation);
        let tagged = train_pos(&PosOptions::default());
        for (language, base, message) in [
            (Language::Chinese, &segmentation, "is one for japanese, not for chinese"),
            (Language::Japanese, &tagged, "is a POS model"),
        ] {
            let error = adaboost(language, &corpus("これ\n"), &options, Some(base), &running)
                .expect_err("an error");
            assert!(matches!(error, LitseaError::InvalidInput(_)), "{error:?}");
            assert!(error.to_string().contains(message), "{error}");
        }
    }

    #[test]
    fn test_the_collapsed_perceptron_decides_alike() -> Result<()> {
        // Overlapping feature sets, so that the weights are not trivial for
        // either class, and one feature of both classes.
        let mut perceptron =
            perceptron(&[("f1 shared", "B"), ("f2 shared", "O"), ("f3", "B"), ("f4", "O")]);
        for _ in 0..5 {
            perceptron.train_epoch(&AtomicBool::new(true));
        }
        let averages = perceptron.averages();
        let model = collapse_boundary_perceptron(&averages)?;
        assert_eq!(model.bias(), 0.0);
        // Without any known feature the two classes tie, which is a "B".
        for features in ["f1", "f2", "f3", "f4", "f1 f2", "shared", "", "unseen"] {
            let score: f64 = features.split(' ').map(|feature| model.weight(feature)).sum();
            let expected = if score >= 0.0 { "B" } else { "O" };
            assert_eq!(averages.predict(features), expected, "{features}");
        }
        Ok(())
    }

    #[test]
    fn test_feature_set_from_str_and_display() {
        for (s, set) in [
            ("full", TwoStageFeatureSet::Full),
            ("Full", TwoStageFeatureSet::Full),
            ("BALANCED", TwoStageFeatureSet::Balanced),
            ("fast", TwoStageFeatureSet::Fast),
        ] {
            assert_eq!(s.parse::<TwoStageFeatureSet>().unwrap(), set);
        }
        assert_eq!(TwoStageFeatureSet::Full.to_string(), "full");
        assert_eq!(TwoStageFeatureSet::Balanced.to_string(), "balanced");
        assert_eq!(TwoStageFeatureSet::Fast.to_string(), "fast");
        assert_eq!(TwoStageFeatureSet::default(), TwoStageFeatureSet::Fast);
        assert!(matches!(
            "bogus".parse::<TwoStageFeatureSet>(),
            Err(ParseTwoStageFeatureSetError { .. })
        ));
    }

    #[test]
    fn test_feature_set_includes_is_nested_and_spot_checked() {
        use crate::word_features::{N_WORD_TEMPLATES, T_FC, T_L1, T_LB, T_LC, T_TS, T_WS};

        // Fast subset of Balanced subset of Full, for every template id.
        for tid in 0..N_WORD_TEMPLATES {
            if TwoStageFeatureSet::Fast.includes(tid) {
                assert!(TwoStageFeatureSet::Balanced.includes(tid), "tid {}", tid);
            }
            if TwoStageFeatureSet::Balanced.includes(tid) {
                assert!(TwoStageFeatureSet::Full.includes(tid), "tid {}", tid);
            }
        }
        assert!(TwoStageFeatureSet::Fast.includes(T_WS));
        assert!(!TwoStageFeatureSet::Fast.includes(T_FC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_FC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_LC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_TS));
        assert!(!TwoStageFeatureSet::Balanced.includes(T_L1 + 1)); // L2
        assert!(TwoStageFeatureSet::Full.includes(T_L1 + 1));
        assert!(TwoStageFeatureSet::Full.includes(T_LB));
    }
}
