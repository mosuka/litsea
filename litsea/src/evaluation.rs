//! Held-out evaluation of segmentation (and POS tagging) quality.
//!
//! Compares a [`Segmenter`]'s output against the words of a gold [`Corpus`]
//! using character-offset spans: the gold text is the concatenation of the
//! gold tokens, so predicted and gold tokens can be matched exactly by
//! their `(start, end)` offsets. Pure-whitespace tokens are excluded from
//! scoring (the Korean/English space-preserving protocol of issue
//! #152/#196; a no-op for languages written without spaces).

use std::collections::HashSet;

use crate::corpus::Corpus;
use crate::error::Result;
use crate::segmenter::Segmenter;

/// Held-out segmentation quality metrics over a gold corpus.
///
/// Word metrics score exact token span matches; boundary metrics score the
/// individual start-of-token decisions (excluding the sentence start).
/// Pure-whitespace tokens are excluded from both.
#[derive(Debug, Clone)]
pub struct SegmentationMetrics {
    /// Word precision in percentage (%)
    pub word_precision: f64,
    /// Word recall in percentage (%)
    pub word_recall: f64,
    /// Word F1 in percentage (%)
    pub word_f1: f64,
    /// Boundary precision in percentage (%)
    pub boundary_precision: f64,
    /// Boundary recall in percentage (%)
    pub boundary_recall: f64,
    /// Boundary F1 in percentage (%)
    pub boundary_f1: f64,
    /// Number of evaluated sentences
    pub sentences: usize,
    /// Number of gold (non-whitespace) words
    pub gold_words: usize,
    /// Number of predicted (non-whitespace) words
    pub predicted_words: usize,
}

/// Held-out segmentation + POS tagging quality metrics, evaluated through
/// [`Segmenter::segment_with_pos`].
///
/// The segmentation part is identical to [`SegmentationMetrics`]; the
/// tagged-word metrics additionally require the predicted POS tag to match
/// the gold tag on top of the exact token span.
#[derive(Debug, Clone)]
pub struct PosMetrics {
    /// Segmentation quality of the tagged output.
    pub segmentation: SegmentationMetrics,
    /// Tagged-word precision in percentage (%): span and tag both match.
    pub tagged_precision: f64,
    /// Tagged-word recall in percentage (%)
    pub tagged_recall: f64,
    /// Tagged-word F1 in percentage (%)
    pub tagged_f1: f64,
}

/// Percentage helper: `100 * a / b`, `0.0` when the denominator is zero.
fn pct(a: usize, b: usize) -> f64 {
    if b == 0 { 0.0 } else { 100.0 * a as f64 / b as f64 }
}

/// Harmonic mean of two percentages, `0.0` when both are zero.
fn f1(p: f64, r: f64) -> f64 {
    if p + r == 0.0 { 0.0 } else { 2.0 * p * r / (p + r) }
}

/// `(start, end, is_whitespace)` character-offset spans of `tokens` laid
/// end to end.
fn spans(tokens: &[&str]) -> Vec<(usize, usize, bool)> {
    let mut out = Vec::with_capacity(tokens.len());
    let mut pos = 0usize;
    for token in tokens {
        let len = token.chars().count();
        out.push((pos, pos + len, !token.is_empty() && token.chars().all(char::is_whitespace)));
        pos += len;
    }
    out
}

/// Accumulator shared by the segmentation and POS evaluations.
#[derive(Default)]
struct Counts {
    sentences: usize,
    word_tp: usize,
    word_pred: usize,
    word_gold: usize,
    boundary_tp: usize,
    boundary_pred: usize,
    boundary_gold: usize,
}

impl Counts {
    /// Scores one sentence: gold vs predicted token vectors over the same
    /// text. Returns the set of exactly matched non-whitespace gold spans
    /// so the POS evaluation can check tags on top.
    fn add_sentence(&mut self, gold: &[&str], predicted: &[&str]) -> HashSet<(usize, usize)> {
        self.sentences += 1;

        let gold_spans = spans(gold);
        let predicted_spans = spans(predicted);

        let gold_set: HashSet<(usize, usize)> =
            gold_spans.iter().filter(|s| !s.2).map(|s| (s.0, s.1)).collect();
        let predicted_set: HashSet<(usize, usize)> =
            predicted_spans.iter().filter(|s| !s.2).map(|s| (s.0, s.1)).collect();
        let matched: HashSet<(usize, usize)> =
            gold_set.intersection(&predicted_set).copied().collect();
        self.word_tp += matched.len();
        self.word_pred += predicted_set.len();
        self.word_gold += gold_set.len();

        let gold_bounds: HashSet<usize> =
            gold_spans.iter().filter(|s| !s.2 && s.0 != 0).map(|s| s.0).collect();
        let predicted_bounds: HashSet<usize> =
            predicted_spans.iter().filter(|s| !s.2 && s.0 != 0).map(|s| s.0).collect();
        self.boundary_tp += gold_bounds.intersection(&predicted_bounds).count();
        self.boundary_pred += predicted_bounds.len();
        self.boundary_gold += gold_bounds.len();

        matched
    }

    fn finish(&self) -> SegmentationMetrics {
        let wp = pct(self.word_tp, self.word_pred);
        let wr = pct(self.word_tp, self.word_gold);
        let bp = pct(self.boundary_tp, self.boundary_pred);
        let br = pct(self.boundary_tp, self.boundary_gold);
        SegmentationMetrics {
            word_precision: wp,
            word_recall: wr,
            word_f1: f1(wp, wr),
            boundary_precision: bp,
            boundary_recall: br,
            boundary_f1: f1(bp, br),
            sentences: self.sentences,
            gold_words: self.word_gold,
            predicted_words: self.word_pred,
        }
    }
}

/// Evaluates word segmentation quality against a gold corpus.
///
/// The segmenter gets each sentence as the concatenation of its words. A word
/// that is a literal space, as in a tab-separated corpus, gives the sentence
/// its spaces back.
///
/// # Arguments
/// * `segmenter` - The segmenter to evaluate.
/// * `gold` - The gold corpus. Its tags are not used.
///
/// # Returns
/// The metrics over all sentences.
///
/// # Example
/// ```
/// use std::path::Path;
///
/// use litsea::evaluation::evaluate_segmentation;
/// use litsea::{Corpus, Model, Segmenter};
///
/// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
/// let segmenter = Segmenter::new(Model::open(&models.join("japanese.model"))?);
/// let gold = Corpus::parse("これ は テスト です 。\n", None)?;
/// assert_eq!(evaluate_segmentation(&segmenter, &gold).word_f1, 100.0);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
pub fn evaluate_segmentation(segmenter: &Segmenter, gold: &Corpus) -> SegmentationMetrics {
    let mut counts = Counts::default();
    for sentence in gold.sentences() {
        let words: Vec<&str> = sentence.iter().map(|&(word, _)| word).collect();
        let predicted = segmenter.segment(&words.concat());
        let predicted: Vec<&str> = predicted.iter().map(String::as_str).collect();
        counts.add_sentence(&words, &predicted);
    }
    counts.finish()
}

/// Evaluates segmentation and POS tagging quality against a tagged gold
/// corpus.
///
/// Segmentation is scored exactly like [`evaluate_segmentation`]; the
/// tagged-word metrics additionally require the predicted [`Upos`](crate::Upos) to
/// match the gold tag on exactly matched spans.
///
/// # Arguments
/// * `segmenter` - The segmenter to evaluate, of a POS model.
/// * `gold` - The tagged gold corpus.
///
/// # Returns
/// The metrics over all sentences.
///
/// # Errors
/// Returns [`LitseaError::PosUnavailable`](crate::LitseaError::PosUnavailable)
/// if the model of the segmenter is not a POS model, and
/// [`LitseaError::InvalidInput`](crate::LitseaError::InvalidInput) if the
/// corpus has no tags.
pub fn evaluate_pos(segmenter: &Segmenter, gold: &Corpus) -> Result<PosMetrics> {
    gold.require_tags()?;
    let mut counts = Counts::default();
    let (mut tagged_tp, mut tagged_pred, mut tagged_gold) = (0usize, 0usize, 0usize);

    for sentence in gold.sentences() {
        let tokens: Vec<&str> = sentence.iter().map(|&(word, _)| word).collect();
        let predicted = segmenter.segment_with_pos(&tokens.concat())?;
        let predicted_tokens: Vec<&str> = predicted.iter().map(|(w, _)| w.as_str()).collect();

        let matched = counts.add_sentence(&tokens, &predicted_tokens);

        // Tag lookup by span for both sides, whitespace tokens excluded.
        let gold_spans = spans(&tokens);
        let predicted_spans = spans(&predicted_tokens);
        tagged_gold += gold_spans.iter().filter(|s| !s.2).count();
        tagged_pred += predicted_spans.iter().filter(|s| !s.2).count();
        for (i, span) in predicted_spans.iter().enumerate() {
            if span.2 || !matched.contains(&(span.0, span.1)) {
                continue;
            }
            let gold_idx = gold_spans.iter().position(|g| (g.0, g.1) == (span.0, span.1));
            if let Some(g) = gold_idx {
                if sentence[g].1 == Some(predicted[i].1) {
                    tagged_tp += 1;
                }
            }
        }
    }

    let tp = pct(tagged_tp, tagged_pred);
    let tr = pct(tagged_tp, tagged_gold);
    Ok(PosMetrics {
        segmentation: counts.finish(),
        tagged_precision: tp,
        tagged_recall: tr,
        tagged_f1: f1(tp, tr),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::error::LitseaError;
    use crate::language::Language;
    use crate::model::Model;
    use crate::model::boundary::BoundaryModel;
    use crate::model::tagger::TaggerModel;
    use crate::upos::Upos;

    /// Makes a segmenter that makes a word of every character, and with a
    /// tagger tags all of them as nouns.
    fn splitter(tagging: bool) -> Segmenter {
        let boundary = BoundaryModel::new(Vec::new(), 0.0);
        let tagger = tagging
            .then(|| TaggerModel::new(vec![Upos::NOUN], std::iter::empty(), Vec::new(), 0.99));
        Segmenter::new(Model::new(Language::Japanese, boundary, tagger))
    }

    fn corpus(text: &str) -> Corpus {
        Corpus::parse(text, None).expect("a corpus")
    }

    /// The metrics of one sentence.
    fn counts(gold: &[&str], predicted: &[&str]) -> SegmentationMetrics {
        let mut counts = Counts::default();
        counts.add_sentence(gold, predicted);
        counts.finish()
    }

    #[test]
    fn test_counts_exact_match() {
        let gold = ["これ", "は"];
        let m = counts(&gold, &gold);
        assert_eq!(m.word_f1, 100.0);
        assert_eq!(m.boundary_f1, 100.0);
        assert_eq!(m.gold_words, 2);
        assert_eq!(m.predicted_words, 2);
    }

    #[test]
    fn test_counts_no_match() {
        // No word matches, and no boundary: the gold one is at 2, the
        // predicted one at 1.
        let m = counts(&["これ", "は"], &["こ", "れは"]);
        assert_eq!(m.word_f1, 0.0);
        assert_eq!(m.boundary_f1, 0.0);
    }

    #[test]
    fn test_counts_whitespace_tokens_excluded() {
        // The space is no word, but the boundaries beside it count.
        let gold = ["나는", " ", "봄"];
        let m = counts(&gold, &gold);
        assert_eq!(m.gold_words, 2);
        assert_eq!(m.word_f1, 100.0);
        assert_eq!(m.boundary_f1, 100.0);
    }

    #[test]
    fn test_evaluate_segmentation() {
        // Of the seven characters one is a word of the gold corpus, and so
        // are two of the five boundaries inside the sentences.
        let gold = corpus("これ は\n猫 です か\n");
        let m = evaluate_segmentation(&splitter(false), &gold);
        assert_eq!((m.sentences, m.gold_words, m.predicted_words), (2, 5, 7));
        assert!((m.word_precision - 300.0 / 7.0).abs() < 1e-9, "{m:?}");
        assert!((m.word_recall - 60.0).abs() < 1e-9, "{m:?}");
        assert!((m.boundary_precision - 60.0).abs() < 1e-9, "{m:?}");
        assert_eq!(m.boundary_recall, 100.0);
        // The words of a tagged corpus are those without the tags.
        let tagged = corpus("これ/PRON は/ADP\n猫/NOUN です/AUX か/PART\n");
        let same = evaluate_segmentation(&splitter(false), &tagged);
        assert_eq!(format!("{same:?}"), format!("{m:?}"));
    }

    #[test]
    fn test_evaluate_pos() -> Result<()> {
        // Three of the seven words have the right span, one of them the right
        // tag. The space of a tab-separated corpus is no word.
        let gold = corpus("これ/PRON\t \tは/ADP\n猫/NOUN\tです/AUX\tか/PART\n");
        let m = evaluate_pos(&splitter(true), &gold)?;
        assert_eq!((m.segmentation.gold_words, m.segmentation.predicted_words), (5, 7));
        assert!((m.segmentation.word_recall - 60.0).abs() < 1e-9, "{m:?}");
        assert!((m.tagged_precision - 100.0 / 7.0).abs() < 1e-9, "{m:?}");
        assert!((m.tagged_recall - 20.0).abs() < 1e-9, "{m:?}");
        Ok(())
    }

    #[test]
    fn test_evaluate_pos_errors() {
        let error = evaluate_pos(&splitter(true), &corpus("これ は\n")).expect_err("no tags");
        assert!(matches!(error, LitseaError::InvalidInput(_)), "{error:?}");
        let error = evaluate_pos(&splitter(false), &corpus("これ/PRON は/ADP\n"))
            .expect_err("no POS model");
        assert!(matches!(error, LitseaError::PosUnavailable), "{error:?}");
    }
}
