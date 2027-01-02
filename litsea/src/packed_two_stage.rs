//! Packed scoring tables for the two-stage POS tagger (issue #147).
//!
//! [`PackedTwoStageModel`] compiles the [`TaggerModel`] of a POS model (the
//! string-keyed weights of the word-level templates of
//! [`crate::word_features`], and the candidate-tag lexicon) into the
//! structures the tagging hot loop needs:
//!
//! - a **surface map**: one hash probe per word covering the lexicon
//!   (candidate restriction, dominance-fixed tags) *and* the `WS`
//!   surface-feature weight row. Surfaces of up to three characters are
//!   keyed by their packed char codes, so the probe of a short word hashes
//!   one integer; longer surfaces are keyed by the string (#318);
//! - **dense class rows** in one arena, keyed by packed integers for the
//!   char-valued templates, with per-template gating (a template with no
//!   weights costs nothing at runtime, so feature-subset models are
//!   automatically cheaper);
//! - **dense tables** for the type-valued and word-length templates
//!   (direct indexing, no hashing).
//!
//! Words whose surface has a single observed tag — or one that covers at
//! least the `dominance` fraction of its training occurrences — are tagged
//! without touching the classifier at all; this skip is the main cost
//! lever of the two-stage design (see #147). Ambiguous known words get a
//! candidate-masked argmax that accumulates only the candidates' scores;
//! unknown words fall back to the full argmax over all classes.
//!
//! A word that is whitespace alone is none of these: it is `X`, whatever the
//! lexicon and the weights say (issue #597). The lexicon of a model has only the
//! spaces that its training data had, and the scores took the others for
//! punctuation or even names.
//!
//! Every packed key belongs to one feature string (`hash_key` puts the
//! template id above an injective payload), so a row holds at most one
//! weight per class. Its dense form adds exactly that weight, and 0.0 to
//! the other classes, which leaves each class's sum and the order of its
//! additions unchanged: the tags equal those of the string-keyed
//! perceptron's scores, which the differential test in this module pins.

use rustc_hash::FxHashMap;

use crate::language::{Language, is_space};
use crate::model::tagger::TaggerModel;
use crate::upos::Upos;
use crate::word_features::{
    BOS_CODE, CONTEXT_WINDOW, EOS_CODE, F_CL1, F_CR1, F_FT, F_LT, N_TYPE_FAMILIES,
    N_WORD_TEMPLATES, T_FC, T_L1, T_LB, T_LC, T_P2, T_R1, T_RB, T_S2, T_TS, TS_CAP, WL_CAP,
    WordFeature, hash_key, parse_word_feature, ts_payload,
};

/// Build-time accumulator for one surface: fixed tag, candidate class
/// indices, and the `WS` weight row (frozen into a [`WordEntry`]).
type WordEntryBuild = (Option<Upos>, Vec<u16>, Vec<(u16, f64)>);

/// Per-surface entry of the packed surface map.
#[derive(Debug)]
struct WordEntry {
    /// Tag assigned without scoring: present when the surface has a single
    /// observed tag or a dominant one (see `dominance`). May be a tag the
    /// classifier does not know (a tag observed only on unambiguous
    /// words).
    fixed: Option<Upos>,
    /// Candidate class indices for the masked argmax, sorted ascending
    /// (the perceptron's first-wins tie-break order). Lexicon tags the
    /// classifier does not know are dropped; if none remain the word is
    /// scored as unknown.
    candidates: Box<[u16]>,
    /// Index in [`PackedTwoStageModel::rows`] of the `WS` surface
    /// feature's row, if the feature has weights.
    ws_row: Option<u32>,
}

/// Longest surface, in characters, keyed by [`short_surface_key`].
const SHORT_SURFACE_MAX: usize = 3;

/// Packs the char codes of a surface of 1..=[`SHORT_SURFACE_MAX`]
/// characters into one key: `(code + 1) << (21 * i)` for the i-th
/// character. A code is at most U+10FFFF, so `code + 1` fills 1..2^21 and
/// each surface gets its own key; the zero fields above the last
/// character encode the length.
///
/// # Arguments
/// * `codes` - The surface's char codes.
///
/// # Returns
/// The packed key.
#[inline]
fn short_surface_key(codes: &[u32]) -> u64 {
    codes
        .iter()
        .enumerate()
        .fold(0, |key, (i, &code)| key | ((u64::from(code) + 1) << (21 * i)))
}

/// Adds a dense class row to the scores being accumulated: every class
/// when `gather` is empty (`scores` has one entry per class), otherwise
/// only the classes listed in `gather` (`scores[i]` is the score of class
/// `gather[i]`). Each class gets the same additions in the same order
/// either way.
///
/// # Arguments
/// * `scores` - The scores being accumulated.
/// * `row` - The row, one weight per class.
/// * `gather` - The classes to accumulate, or empty for all of them.
#[inline]
fn add_row(scores: &mut [f64], row: &[f64], gather: &[u16]) {
    if gather.is_empty() {
        for (s, w) in scores.iter_mut().zip(row) {
            *s += w;
        }
    } else {
        for (s, &c) in scores.iter_mut().zip(gather) {
            *s += row[c as usize];
        }
    }
}

/// A segmented sentence as stage 1 leaves it in its
/// [`SegmentBuffer`](crate::segmenter::SegmentBuffer): the per-character
/// context arrays and the token ranges, which
/// [`PackedTwoStageModel::tag_into`] reads instead of rebuilding them from
/// the words (issue #318).
#[derive(Debug, Clone, Copy)]
pub(crate) struct SegmentedSentence<'a> {
    /// The sentence the ranges index into.
    pub(crate) text: &'a str,
    /// Code point of each real character, in order (no sentinels).
    pub(crate) char_codes: &'a [u32],
    /// Language type id of each real character, parallel to `char_codes`.
    pub(crate) type_ids: &'a [u8],
    /// Byte offset of each real character, followed by `text.len()`. When
    /// `rewritten` is set, the later characters of a run that NFC changed
    /// share the run's end offset with the character after the run (see
    /// `crate::normalize::nfc_with_starts`).
    pub(crate) char_starts: &'a [usize],
    /// Byte ranges of the words, in order, tiling `text`.
    pub(crate) ranges: &'a [(usize, usize)],
    /// Whether `char_codes` differ from the characters of `text` (#359):
    /// the text of a word is then read from `char_codes`.
    pub(crate) rewritten: bool,
}

/// The compiled two-stage tagging tables. Built once per segmenter by
/// [`build`](Self::build); consulted by
/// [`crate::segmenter::Segmenter::segment_with_pos_into`].
#[derive(Debug)]
pub(crate) struct PackedTwoStageModel {
    /// Class index -> UPOS tag (the stage-2 class order); not empty.
    classes: Box<[Upos]>,
    /// Number of stage-2 classes.
    n_classes: usize,
    /// `language.type_codes().len() + 2` (the two extra slots are the
    /// BOS/EOS sentinel type indices).
    type_stride: usize,
    /// Dense class rows of the char-valued templates and of the `WS`
    /// surface feature, `n_classes` weights each, in one arena.
    rows: Box<[f64]>,
    /// Packed integer key -> index in `rows`, for the char-valued
    /// templates.
    hash: FxHashMap<u64, u32>,
    /// Lexicon and `WS` data of every surface that has any.
    entries: Box<[WordEntry]>,
    /// Surfaces of up to [`SHORT_SURFACE_MAX`] characters, by
    /// [`short_surface_key`] -> index in `entries`.
    short_words: FxHashMap<u64, u32>,
    /// Longer surfaces -> index in `entries`.
    long_words: FxHashMap<Box<str>, u32>,
    /// Per-template gating for the hash-keyed templates.
    has: [bool; N_WORD_TEMPLATES],
    /// Dense word-length rows: `(WL_CAP + 1) * n_classes`.
    dense_wl: Box<[f64]>,
    /// Whether any `WL` weight exists.
    wl_used: bool,
    /// Dense type rows: `N_TYPE_FAMILIES * type_stride * n_classes`.
    dense_t: Box<[f64]>,
    /// Per-family gating for the dense type families.
    t_used: [bool; N_TYPE_FAMILIES],
}

impl PackedTwoStageModel {
    /// Compiles the stage-2 tagger and lexicon into packed tables for
    /// `language`. Called once per segmenter, not on the hot path.
    ///
    /// # Arguments
    /// * `language` - The language whose type codes to compile for.
    /// * `tagger` - The tagger.
    ///
    /// # Returns
    /// The compiled model.
    pub(crate) fn build(language: Language, tagger: &TaggerModel) -> Self {
        let classes: Box<[Upos]> = tagger.tags().into();
        let n = classes.len();
        let type_stride = language.type_codes().len() + 2;

        let mut words: FxHashMap<String, WordEntryBuild> = FxHashMap::default();
        let mut hash: FxHashMap<u64, Vec<(u16, f64)>> = FxHashMap::default();
        let mut has = [false; N_WORD_TEMPLATES];
        let mut dense_wl = vec![0.0f64; (WL_CAP + 1) * n].into_boxed_slice();
        let mut wl_used = false;
        let mut dense_t = vec![0.0f64; N_TYPE_FAMILIES * type_stride * n].into_boxed_slice();
        let mut t_used = [false; N_TYPE_FAMILIES];

        for (feature, class_weights) in tagger.weights() {
            let sparse = || {
                class_weights
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| **w != 0.0)
                    .map(|(c, &w)| (c as u16, w))
            };
            match parse_word_feature(language, feature) {
                Some(WordFeature::Surface(surface)) => {
                    words.entry(surface.to_string()).or_default().2.extend(sparse());
                }
                Some(WordFeature::WordLen(len)) => {
                    dense_wl[len * n..][..n].copy_from_slice(class_weights);
                    wl_used = true;
                }
                Some(WordFeature::TypeDense { family, type_idx }) => {
                    dense_t[(family * type_stride + type_idx) * n..][..n]
                        .copy_from_slice(class_weights);
                    t_used[family] = true;
                }
                Some(WordFeature::Hash(key)) => {
                    let row = hash.entry(key).or_default();
                    row.extend(sparse());
                    if !row.is_empty() {
                        has[(key >> 56) as usize] = true;
                    }
                }
                // Features no word template of this language can render
                // are unreachable at inference and skipped, mirroring the
                // other packed builders.
                None => {}
            }
        }

        for (surface, entry) in tagger.lexicon() {
            let slot = words.entry(surface.clone()).or_default();
            // The entry is sorted most-frequent-first with a deterministic
            // tie-break, so entry[0] is the dominant candidate.
            let total: u32 = entry.iter().map(|(_, count)| count).sum();
            if entry.len() == 1 || f64::from(entry[0].1) / f64::from(total) >= tagger.dominance() {
                slot.0 = Some(entry[0].0);
            }
            let mut candidates: Vec<u16> = entry
                .iter()
                .filter_map(|(tag, _)| classes.iter().position(|c| c == tag).map(|i| i as u16))
                .collect();
            candidates.sort_unstable();
            slot.1 = candidates;
        }

        // Densify the sparse rows into one arena, allocated at its final
        // size. A key or surface holds at most one weight per class (see
        // the module docs), so each dense row adds what its sparse row
        // did, plus 0.0 elsewhere.
        hash.retain(|_, row| !row.is_empty());
        let has_data = |(fixed, candidates, ws_row): &WordEntryBuild| {
            fixed.is_some() || !candidates.is_empty() || !ws_row.is_empty()
        };
        let n_entries = words.values().filter(|entry| has_data(entry)).count();
        let n_ws_rows = words.values().filter(|(_, _, ws_row)| !ws_row.is_empty()).count();
        let mut rows: Vec<f64> = Vec::with_capacity((hash.len() + n_ws_rows) * n);
        let mut n_rows: u32 = 0;
        let mut push_row = |sparse: &[(u16, f64)]| {
            let start = rows.len();
            rows.resize(start + n, 0.0);
            for &(c, w) in sparse {
                rows[start + c as usize] += w;
            }
            n_rows += 1;
            n_rows - 1
        };
        let hash = hash.into_iter().map(|(key, row)| (key, push_row(&row))).collect();
        let mut entries = Vec::with_capacity(n_entries);
        let mut short_words = FxHashMap::default();
        let mut long_words = FxHashMap::default();
        for (surface, entry) in words {
            if !has_data(&entry) {
                continue;
            }
            let (fixed, candidates, ws_row) = entry;
            let index = entries.len() as u32;
            entries.push(WordEntry {
                fixed,
                candidates: candidates.into_boxed_slice(),
                ws_row: (!ws_row.is_empty()).then(|| push_row(&ws_row)),
            });
            let codes: Vec<u32> = surface.chars().map(u32::from).collect();
            if (1..=SHORT_SURFACE_MAX).contains(&codes.len()) {
                short_words.insert(short_surface_key(&codes), index);
            } else {
                long_words.insert(surface.into_boxed_str(), index);
            }
        }

        PackedTwoStageModel {
            classes,
            n_classes: n,
            type_stride,
            rows: rows.into_boxed_slice(),
            hash,
            entries: entries.into_boxed_slice(),
            short_words,
            long_words,
            has,
            dense_wl,
            wl_used,
            dense_t,
            t_used,
        }
    }

    /// Returns the dense row at `index` in the arena.
    #[inline]
    fn row(&self, index: u32) -> &[f64] {
        &self.rows[index as usize * self.n_classes..][..self.n_classes]
    }

    /// Adds the row of a packed key, if it has one, to the scores (see
    /// [`add_row`] for `gather`).
    #[inline]
    fn add_hash(&self, scores: &mut [f64], gather: &[u16], key: u64) {
        if let Some(&index) = self.hash.get(&key) {
            add_row(scores, self.row(index), gather);
        }
    }

    /// Adds a dense type row to the scores (see [`add_row`] for `gather`).
    #[inline]
    fn add_type(&self, scores: &mut [f64], gather: &[u16], family: usize, type_idx: usize) {
        if self.t_used[family] {
            let n = self.n_classes;
            add_row(
                scores,
                &self.dense_t[(family * self.type_stride + type_idx) * n..][..n],
                gather,
            );
        }
    }

    /// Tags every word of a segmented sentence.
    ///
    /// The words tile the sentence (the shape
    /// [`crate::segmenter::Segmenter::segment_into`] produces); context
    /// features read the neighboring characters across word boundaries.
    /// The character codes and type ids are stage 1's own, so nothing is
    /// classified twice (issue #318).
    ///
    /// # Arguments
    /// * `sentence` - The segmented sentence.
    /// * `scores` - Scratch for the per-class scores; cleared and resized.
    /// * `out` - Receives one UPOS tag per word, in order; cleared first.
    ///   A word that is whitespace alone receives [`Upos::X`] (#597), as do
    ///   words the classifier cannot decide (an empty stage-2 model and no
    ///   lexicon answer) and zero-length ranges (not producible by
    ///   `segment_into`, kept for defensive totality).
    pub(crate) fn tag_into(
        &self,
        sentence: &SegmentedSentence<'_>,
        scores: &mut Vec<f64>,
        out: &mut Vec<Upos>,
    ) {
        let SegmentedSentence {
            text,
            char_codes: sent,
            type_ids,
            char_starts,
            ranges,
            rewritten,
        } = *sentence;
        let radix = self.type_stride - 2;
        let n = self.n_classes;
        let m = sent.len();
        scores.clear();
        scores.resize(n, 0.0);
        out.clear();
        out.reserve(ranges.len());
        // Real-character cursor: the words tile the sentence, so each
        // word's first character is the previous word's end. A character
        // whose offset equals the next one's is a later character of a run
        // that NFC changed (#359); it belongs to the word that ends at the
        // run's end, like the bytes of the run.
        let mut end = 0usize;
        let mut word = String::new();

        for &(byte_start, byte_end) in ranges {
            let start = end;
            while char_starts[end] < byte_end
                || (end < m && char_starts[end] == byte_end && char_starts[end + 1] == byte_end)
            {
                end += 1;
            }
            // True for an empty range, too.
            if sent[start..end].iter().all(|&code| is_space(code)) {
                out.push(Upos::X);
                continue;
            }
            let wlen = end - start;
            let index = if wlen <= SHORT_SURFACE_MAX {
                self.short_words.get(&short_surface_key(&sent[start..end]))
            } else if rewritten {
                word.clear();
                word.extend(sent[start..end].iter().filter_map(|&c| char::from_u32(c)));
                self.long_words.get(word.as_str())
            } else {
                self.long_words.get(&text[byte_start..byte_end])
            };
            let entry = index.map(|&i| &self.entries[i as usize]);
            if let Some(tag) = entry.and_then(|e| e.fixed) {
                out.push(tag);
                continue;
            }

            // A word with candidates accumulates only their scores, in
            // candidate order; any other word accumulates every class.
            let gather: &[u16] = entry.map_or(&[], |e| &e.candidates);
            let scores = &mut scores[..if gather.is_empty() { n } else { gather.len() }];
            scores.fill(0.0);
            if let Some(index) = entry.and_then(|e| e.ws_row) {
                add_row(scores, self.row(index), gather);
            }
            if self.wl_used {
                add_row(scores, &self.dense_wl[wlen.min(WL_CAP) * n..][..n], gather);
            }
            self.add_type(scores, gather, F_FT, type_ids[start] as usize);
            self.add_type(scores, gather, F_LT, type_ids[end - 1] as usize);
            if self.has[T_FC] {
                self.add_hash(scores, gather, hash_key(T_FC, sent[start] as u64));
            }
            if self.has[T_LC] {
                self.add_hash(scores, gather, hash_key(T_LC, sent[end - 1] as u64));
            }
            if self.has[T_TS] {
                let payload = ts_payload(&type_ids[start..end.min(start + TS_CAP)]);
                self.add_hash(scores, gather, hash_key(T_TS, payload));
            }
            // Context characters at distance k, as packed codes and dense
            // type indices (BOS/EOS sentinels beyond the sentence).
            let lc = |k: usize| if start >= k { sent[start - k] as u64 } else { BOS_CODE };
            let rc = |k: usize| sent.get(end + k - 1).map_or(EOS_CODE, |&c| c as u64);
            let lt = |k: usize| if start >= k { type_ids[start - k] as usize } else { radix };
            let rt = |k: usize| type_ids.get(end + k - 1).map_or(radix + 1, |&t| t as usize);
            for k in 1..=CONTEXT_WINDOW {
                if self.has[T_L1 + k - 1] {
                    self.add_hash(scores, gather, hash_key(T_L1 + k - 1, lc(k)));
                }
                if self.has[T_R1 + k - 1] {
                    self.add_hash(scores, gather, hash_key(T_R1 + k - 1, rc(k)));
                }
                self.add_type(scores, gather, F_CL1 + k - 1, lt(k));
                self.add_type(scores, gather, F_CR1 + k - 1, rt(k));
            }
            if self.has[T_LB] {
                self.add_hash(scores, gather, hash_key(T_LB, (lc(2) << 24) | lc(1)));
            }
            if self.has[T_RB] {
                self.add_hash(scores, gather, hash_key(T_RB, (rc(1) << 24) | rc(2)));
            }
            if wlen >= 2 {
                if self.has[T_P2] {
                    let payload = ((sent[start] as u64) << 24) | sent[start + 1] as u64;
                    self.add_hash(scores, gather, hash_key(T_P2, payload));
                }
                if self.has[T_S2] {
                    let payload = ((sent[end - 2] as u64) << 24) | sent[end - 1] as u64;
                    self.add_hash(scores, gather, hash_key(T_S2, payload));
                }
            }

            // Argmax with the perceptron's first-wins tie-break (lowest
            // class index): the candidates are sorted ascending, so the
            // first best among the gathered scores is the masked argmax.
            let mut best = 0usize;
            let mut best_score = scores[0];
            for (i, &s) in scores.iter().enumerate().skip(1) {
                if s > best_score {
                    best = i;
                    best_score = s;
                }
            }
            let class = if gather.is_empty() { best } else { gather[best] as usize };
            out.push(self.classes[class]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bundled;
    use crate::model::Model;
    use crate::model::boundary::BoundaryModel;
    use crate::model::tagger::LexiconEntry;
    use crate::segmenter::Segmenter;
    use crate::word_features::{T_CL1, T_CR1, T_FT, T_LT, T_WL, T_WS, write_word_features};

    /// Makes a tagger for nouns and verbs of the weights of its features, one
    /// per tag, and of the words of its lexicon.
    fn tagger(weights: &[(&str, [f64; 2])], lexicon: &[(&str, &[(Upos, u32)])]) -> TaggerModel {
        let lexicon: Vec<(String, LexiconEntry)> = lexicon
            .iter()
            .map(|(word, entry)| ((*word).to_string(), entry.to_vec()))
            .collect();
        let rows = weights.iter().map(|(feature, weights)| (*feature, &weights[..]));
        TaggerModel::new(vec![Upos::NOUN, Upos::VERB], rows, lexicon, 0.99)
    }

    const WEIGHTS: [(&str, [f64; 2]); 2] = [("L1:あ", [0.0, 1.0]), ("WS:x", [0.6, 0.5])];

    /// Tags `words` as one Japanese sentence, building the context arrays
    /// stage 1 would leave in its buffer from the concatenated words.
    fn tag(model: &PackedTwoStageModel, words: &[&str]) -> Vec<Upos> {
        let text = words.concat();
        let (mut char_codes, mut type_ids, mut char_starts) = (Vec::new(), Vec::new(), Vec::new());
        for (i, c) in text.char_indices() {
            char_starts.push(i);
            char_codes.push(u32::from(c));
            type_ids.push(Language::Japanese.char_type_id(c));
        }
        char_starts.push(text.len());
        let mut ranges = Vec::with_capacity(words.len());
        let mut offset = 0;
        for word in words {
            ranges.push((offset, offset + word.len()));
            offset += word.len();
        }
        let sentence = SegmentedSentence {
            text: &text,
            char_codes: &char_codes,
            type_ids: &type_ids,
            char_starts: &char_starts,
            ranges: &ranges,
            rewritten: false,
        };
        let (mut scores, mut out) = (Vec::new(), Vec::new());
        model.tag_into(&sentence, &mut scores, &mut out);
        out
    }

    #[test]
    fn test_fixed_tags_skip_scoring() {
        let tagger = tagger(
            &WEIGHTS,
            &[
                // Single candidate: always fixed.
                ("y", &[(Upos::NOUN, 1)]),
                // Dominant candidate: 100/101 >= 0.99.
                ("w", &[(Upos::NOUN, 1), (Upos::VERB, 100)]),
                // Non-dominant: 3/5 < 0.99, classifier decides.
                ("x", &[(Upos::NOUN, 3), (Upos::VERB, 2)]),
            ],
        );
        let model = PackedTwoStageModel::build(Language::Japanese, &tagger);
        // "y" and "w" are fixed; "x" is scored: WS gives NOUN 0.6 > VERB 0.5.
        assert_eq!(tag(&model, &["y", "w", "x"]), [Upos::NOUN, Upos::VERB, Upos::NOUN]);
    }

    #[test]
    fn test_context_feature_flips_masked_argmax() {
        let tagger = tagger(&WEIGHTS, &[("x", &[(Upos::NOUN, 3), (Upos::VERB, 2)])]);
        let model = PackedTwoStageModel::build(Language::Japanese, &tagger);
        // Preceded by 'あ', the L1 context feature adds VERB +1:
        // VERB 1.5 > NOUN 0.6. ('あ' itself is unknown: all-zero scores,
        // first-wins tie-break picks class 0 = NOUN.)
        assert_eq!(tag(&model, &["あ", "x"]), [Upos::NOUN, Upos::VERB]);
        // Without that context the WS row decides: NOUN 0.6 > VERB 0.5.
        assert_eq!(tag(&model, &["x"]), [Upos::NOUN]);
    }

    #[test]
    fn test_lexicon_tags_unknown_to_classifier() {
        // Candidates outside the classifier's classes are unusable for
        // masking: with none left the word falls back to the full argmax,
        // but a *dominant* out-of-class tag is still assigned via `fixed`.
        let lexicon: [(&str, &[(Upos, u32)]); 2] =
            [("z", &[(Upos::ADP, 5), (Upos::PART, 4)]), ("q", &[(Upos::SYM, 1)])];
        let model = PackedTwoStageModel::build(Language::Japanese, &tagger(&WEIGHTS, &lexicon));
        // "z": both candidates unknown to the classifier, not dominant ->
        // full argmax over all-zero scores -> class 0 (NOUN).
        // "q": single candidate -> fixed SYM even though the classifier
        // does not know it.
        assert_eq!(tag(&model, &["z", "q"]), [Upos::NOUN, Upos::SYM]);
    }

    #[test]
    fn test_whitespace_is_x() {
        // #597: neither the lexicon nor the weights decide it. A word with a space
        // inside is as any other.
        let weights = [("WS:\u{3000}", [0.0, 9.0]), ("L1:x", [0.0, 9.0])];
        let lexicon: [(&str, &[(Upos, u32)]); 3] = [
            (" ", &[(Upos::NOUN, 1)]),
            ("\u{3000}", &[(Upos::NOUN, 1), (Upos::VERB, 1)]),
            ("a b", &[(Upos::PROPN, 1)]),
        ];
        let model = PackedTwoStageModel::build(Language::Japanese, &tagger(&weights, &lexicon));
        for space in [" ", "\u{3000}", "\t", "\u{A0}", "  ", "\u{3000} \u{A0}", "    \u{2003}", ""]
        {
            assert_eq!(tag(&model, &["x", space, "y"])[1], Upos::X, "{space:?}");
        }
        assert_eq!(
            tag(&model, &["a b", "x", " a", "b "])[..3],
            [Upos::PROPN, Upos::NOUN, Upos::VERB]
        );
    }

    #[test]
    fn test_whitespace_is_x_with_every_bundled_model() {
        // #597: every whitespace character, and runs of them, between the two
        // halves of lines of the bench corpora. In a language whose words can have
        // a space, some join a word.
        let mut spaces: Vec<String> = (0..=0x3000)
            .filter(|&c| is_space(c))
            .filter_map(char::from_u32)
            .map(String::from)
            .collect();
        assert!(spaces.len() >= 25, "{spaces:?}");
        spaces.extend(["  ", "\u{3000}\u{3000}", " \u{A0}"].map(String::from));
        let mut counts = vec![0; spaces.len()];
        for bundled in bundled::models().iter().filter(|m| m.pos) {
            let segmenter = Segmenter::new(Model::open(&bundled.path()).unwrap());
            let text = bundled::corpus_text(bundled.language);
            let mut of_model = 0;
            for line in text.lines().filter(|line| line.chars().count() >= 10).take(5) {
                let words = segmenter.segment(line);
                let (left, right) = words.split_at(words.len() / 2);
                for (space, count) in spaces.iter().zip(&mut counts) {
                    let line = [left.concat(), space.clone(), right.concat()].concat();
                    for (word, tag) in segmenter.segment_with_pos(&line).unwrap() {
                        if word.chars().all(char::is_whitespace) {
                            assert_eq!(tag, Upos::X, "{}: {word:?} in {line:?}", bundled.name);
                            *count += usize::from(word.contains(space.as_str()));
                            of_model += 1;
                        }
                    }
                }
            }
            assert!(of_model >= spaces.len(), "{}: {of_model} words of whitespace", bundled.name);
        }
        let unseen: Vec<_> = spaces.iter().zip(&counts).filter(|(_, count)| **count == 0).collect();
        assert!(unseen.is_empty(), "never a word of its own: {unseen:?}");
    }

    #[test]
    fn test_segmenter_two_stage_integration() {
        // Without a feature every character is a word.
        let tagger = tagger(&[("L1:こ", [0.0, 1.0])], &[("こ", &[(Upos::NOUN, 1)])]);
        let boundary = BoundaryModel::new(Vec::new(), 0.0);
        let segmenter = Segmenter::new(Model::new(Language::Japanese, boundary, Some(tagger)));

        // segment() runs stage-1 only.
        assert_eq!(segmenter.segment("これ"), ["こ", "れ"]);
        // segment_with_pos(): "こ" is lexicon-fixed NOUN; "れ" is unknown
        // and the L1 context feature ('こ') pushes it to VERB.
        let tagged = segmenter.segment_with_pos("これ").unwrap();
        assert_eq!(tagged, [("こ".to_string(), Upos::NOUN), ("れ".to_string(), Upos::VERB)]);
        // Empty input stays empty.
        assert!(segmenter.segment_with_pos("").unwrap().is_empty());
    }

    // --- Differential test against the string-keyed features (#318) ---

    /// The order in which `tag_into` adds the word templates' weights:
    /// `WS`, `WL`, `ft`, `lt`, `FC`, `LC`, `TS`, then `L_k`, `R_k`, `cl_k`,
    /// `cr_k` for each context distance k, then `LB`, `RB`, `P2`, `S2`.
    const PACKED_ORDER: [usize; N_WORD_TEMPLATES] = [
        T_WS,
        T_WL,
        T_FT,
        T_LT,
        T_FC,
        T_LC,
        T_TS,
        T_L1,
        T_R1,
        T_CL1,
        T_CR1,
        T_L1 + 1,
        T_R1 + 1,
        T_CL1 + 1,
        T_CR1 + 1,
        T_L1 + 2,
        T_R1 + 2,
        T_CL1 + 2,
        T_CR1 + 2,
        T_LB,
        T_RB,
        T_P2,
        T_S2,
    ];

    /// Stress sentences for the packed stage-2 keys: mixed scripts, digits
    /// and ASCII, spaces, a one-character sentence, and characters outside
    /// the BMP, including U+10FFFF, the largest code point (it bounds the
    /// packed char keys).
    const STAGE2_STRESS: [&str; 8] = [
        "B1テスト",
        "漢字とtestと123。",
        "SNSF가나한글",
        "あ",
        "𠮷野家で🍣を食べた。",
        "\u{10FFFF}あ\u{10FFFF}い\u{10FFFF}",
        "Hello, world! It's 2026.",
        "東京 都の　全角スペースと  二つの空白",
    ];

    /// String-keyed reference of the stage-2 tagger: renders each word's
    /// features with `write_word_features` (the training-side twin of the
    /// packed keys), looks up the tagger's weight rows by feature
    /// string, and adds each row over every class in the order `tag_into`
    /// adds the templates. A full row adds 0.0 where the packed tables
    /// store nothing, which leaves every sum unchanged, so the tags must
    /// agree exactly. The lexicon rules (fixed tag, candidate mask) are
    /// derived again from the lexicon, and a word of whitespace is `X` (#597).
    ///
    /// # Returns
    /// The tags, and how many words were scored (not lexicon-fixed).
    fn reference_tags(
        language: Language,
        tagger: &TaggerModel,
        words: &[String],
    ) -> (Vec<Upos>, usize) {
        let weights: FxHashMap<&str, &[f64]> = tagger.weights().collect();
        let known: FxHashMap<&str, &LexiconEntry> =
            tagger.lexicon().iter().map(|(word, entry)| (word.as_str(), entry)).collect();
        let classes = tagger.tags();
        let sent: Vec<char> = words.iter().flat_map(|w| w.chars()).collect();
        let type_ids: Vec<u8> = sent.iter().map(|&c| language.char_type_id(c)).collect();
        let mut tags = Vec::with_capacity(words.len());
        let mut scored = 0;
        let mut start = 0;
        for word in words {
            let end = start + word.chars().count();
            if word.chars().all(char::is_whitespace) {
                tags.push(Upos::X);
                start = end;
                continue;
            }
            let lexicon = known.get(word.as_str()).map_or(&[][..], |entry| entry.as_slice());
            let total: u32 = lexicon.iter().map(|&(_, count)| count).sum();
            if let Some(&(top, count)) = lexicon.first()
                && (lexicon.len() == 1 || f64::from(count) / f64::from(total) >= tagger.dominance())
            {
                tags.push(top);
                start = end;
                continue;
            }
            // `select` runs right before `push` for the same template, so
            // `last` names the template of each pushed string.
            let mut by_template: Vec<Option<String>> = vec![None; N_WORD_TEMPLATES];
            let last = std::cell::Cell::new(0);
            write_word_features(
                language,
                &sent,
                &type_ids,
                start,
                end,
                |t| {
                    last.set(t);
                    true
                },
                &mut |feature| by_template[last.get()] = Some(feature),
            );
            let mut scores = vec![0.0f64; classes.len()];
            for &t in &PACKED_ORDER {
                if let Some(row) = by_template[t].as_deref().and_then(|f| weights.get(f)) {
                    for (s, w) in scores.iter_mut().zip(row.iter()) {
                        *s += w;
                    }
                }
            }
            let mut candidates: Vec<usize> = lexicon
                .iter()
                .filter_map(|(tag, _)| classes.iter().position(|c| c == tag))
                .collect();
            candidates.sort_unstable();
            if candidates.is_empty() {
                candidates = (0..classes.len()).collect();
            }
            // First-wins argmax, as in the perceptron.
            let mut best = candidates[0];
            for &c in &candidates[1..] {
                if scores[c] > scores[best] {
                    best = c;
                }
            }
            tags.push(classes[best]);
            scored += 1;
            start = end;
        }
        (tags, scored)
    }

    #[test]
    fn test_tag_differential_bundled_models() {
        // On every bundled two-stage model, the packed tagger gives the
        // string-keyed reference's tags on the first 100 lines of the
        // language's bench corpus, or more where the lines are short, and on
        // the stress sentences. This pins the packed keys, rows and candidate
        // masks to the training-side feature strings, whatever their layout
        // (#318).
        for bundled in bundled::models().iter().filter(|m| m.pos) {
            let (language, model) = (bundled.language, &bundled.name);
            let loaded = Model::open(&bundled.path()).unwrap();
            let segmenter = Segmenter::new(loaded.clone());
            let tagger = loaded.tagger().unwrap();
            let text = bundled::corpus_text(language);
            let lines = text.lines().filter(|line| !line.is_empty());
            let mut scored = 0;
            for (i, sentence) in STAGE2_STRESS.into_iter().chain(lines).enumerate() {
                if i >= STAGE2_STRESS.len() + 100 && scored >= 1000 {
                    break;
                }
                let (words, tags): (Vec<String>, Vec<Upos>) =
                    segmenter.segment_with_pos(sentence).unwrap().into_iter().unzip();
                let (want, n) = reference_tags(language, tagger, &words);
                assert_eq!(tags, want, "{model}: {sentence:?} segmented as {words:?}");
                scored += n;
            }
            // Most words are lexicon-fixed; enough must reach the
            // classifier for the comparison to pin the scoring.
            assert!(scored >= 1000, "{model}: only {scored} words were scored");
        }
    }
}
