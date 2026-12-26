//! Text segmentation engine.
//!
//! Defines [`Segmenter`], which performs word segmentation (AdaBoost) and
//! two-stage segmentation + POS tagging (boundary classifier + lexicon +
//! word-level tagger, issue #147), scoring through the packed tables of
//! `crate::packed_model` / `crate::packed_two_stage`.
//! Also hosts the corpus-processing pipeline used to build training features.

use std::collections::HashSet;
use std::sync::{PoisonError, RwLock};

use crate::adaboost::AdaBoost;
use crate::error::{LitseaError, Result};
use crate::language::{Language, OTHER_TYPE_ID, STABLE_BIT};
use crate::normalize::{is_nfc_marked, move_vietnamese_tones, nfc_with_starts};
use crate::packed_model::{
    PackedModel, SENTINEL_BASE, Slot, TAG_B, TAG_O, TAG_U, TemplateSet, qw_key, tw_key,
};
use crate::packed_two_stage::{PackedTwoStageModel, SegmentedSentence};
use crate::syllable::{
    SentenceUnits, SyllableSeparator, Tie, UnitClass, for_each_tie, is_unit_boundary,
    push_unit_text, units_around_gap, write_syllable_features,
};
use crate::two_stage::TwoStageLearner;
use crate::upos::{SegmentLabel, Upos};
use crate::user_dictionary::UserDictionary;

/// `SegmentBuffer::forced` value: the model decides this position.
const FORCE_NONE: u8 = 0;
/// `SegmentBuffer::forced` value: a user-dictionary occurrence forces a
/// boundary here (its first character, or the character after it).
const FORCE_B: u8 = 1;
/// `SegmentBuffer::forced` value: a user-dictionary occurrence forbids a
/// boundary here (a character inside the word).
const FORCE_O: u8 = 2;

/// Reusable scratch and output storage for
/// [`Segmenter::segment_into`] and [`Segmenter::segment_with_pos_into`], the
/// allocation-free variants of [`Segmenter::segment`] (issue #184) and
/// [`Segmenter::segment_with_pos`] (issue #318).
///
/// A `SegmentBuffer` owns every per-call allocation the segmentation hot
/// path needs — the packed context arrays, the static score buffer, the
/// boundary-tag scratch, the user-dictionary scratch (#263), and the output
/// token ranges — plus the stage-2 score scratch and the output tags of
/// the two-stage path. Each call clears and refills it, so a buffer reused
/// across a batch of sentences reaches a steady state where segmentation
/// (and tagging) allocates nothing: every vector keeps the capacity of the
/// longest sentence seen so far.
///
/// The buffer holds plain data (no borrows), so one buffer can be reused
/// across sentences, models, and languages; for parallel batch processing
/// use one buffer per thread. Construct with [`SegmentBuffer::new`] (or
/// `Default`); the fields are internal.
#[derive(Debug, Default)]
pub struct SegmentBuffer {
    /// Packed char codes with sentinels (see `Segmenter::packed_context`).
    char_codes: Vec<u32>,
    /// Char type ids with sentinels.
    type_ids: Vec<u8>,
    /// Byte offset of each real character, plus the sentence length as the
    /// final entry — the source for the output ranges.
    char_starts: Vec<usize>,
    /// Whether `char_codes` differ from the sentence's own characters:
    /// normalized to NFC or with Vietnamese tone marks moved (#359). When
    /// set, `char_starts` may repeat an offset (see
    /// `crate::normalize::nfc_with_starts`) and the text of a word must be
    /// read from `char_codes`.
    rewritten: bool,
    /// Per-position static-pass score accumulator.
    static_scores: Vec<f64>,
    /// Boundary-tag scratch for the sequential pass (unused on the
    /// pointwise fast path, #183).
    tags: Vec<u8>,
    /// User-dictionary occurrences `(start, end)` in real-character
    /// indices, in start order (#263). Untouched without a dictionary.
    candidates: Vec<(usize, usize)>,
    /// Forced decision per context index (`FORCE_NONE` / `FORCE_B` /
    /// `FORCE_O`) from the user dictionary (#263). Only filled when a
    /// sentence contains a dictionary occurrence.
    forced: Vec<u8>,
    /// Unconstrained sequential-pass scores, scratch for the user
    /// dictionary's gate on tag-dependent models (#263).
    free_scores: Vec<f64>,
    /// The syllable units and runs of spaces of the sentence, and scratch
    /// for their `SY*` feature strings (#333). Untouched unless the model
    /// has syllable features.
    syllable_units: SentenceUnits,
    /// Output: byte ranges of the segmented tokens, in order.
    ranges: Vec<(usize, usize)>,
    /// Per-class score scratch of the stage-2 tagger (#318). Untouched by
    /// `segment_into`.
    pos_scores: Vec<f64>,
    /// Output of `segment_with_pos_into`: one tag per entry of `ranges`
    /// (#318). Untouched by `segment_into`.
    pos_tags: Vec<Upos>,
}

impl SegmentBuffer {
    /// Creates an empty buffer.
    ///
    /// # Returns
    /// A new [`SegmentBuffer`] with no allocated capacity; capacity grows
    /// on first use and is retained across [`Segmenter::segment_into`]
    /// calls.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// Writes a forced decision into a `SegmentBuffer::forced` slot.
///
/// Leftmost-longest selection never lets two occurrences overlap, and two
/// adjacent occurrences agree on the shared edge (both force `B`), so a
/// slot is only ever written with one value; the assertion guards that
/// invariant in debug builds.
///
/// # Arguments
/// * `slot` - The `forced` entry of a decision position.
/// * `value` - `FORCE_B` or `FORCE_O`.
fn force(slot: &mut u8, value: u8) {
    debug_assert!(
        *slot == FORCE_NONE || *slot == value,
        "conflicting forced decisions from the user dictionary"
    );
    *slot = value;
}

/// Adds a sentence's `QW*` (character 4-gram, #343) weights to its static
/// scores: one merged probe of the model's `qw` table per 4-gram. The
/// window `(q..=q+3)` feeds `QW(k+1)` at decision position `i = q + 3 - k`
/// (its slots read context indices `i-3+k..=i+k`), the positions `TC` and
/// `TW` use; positions outside `lo..=hi` decide nothing and are skipped.
///
/// The static pass calls this only for a model with `QW*` weights. It is
/// kept out of line because with the loop inlined into the static pass,
/// models without `QW*` weights (then every bundled model) segmented with
/// about 1% more instructions, though the loop never ran.
///
/// # Arguments
/// * `packed` - The model, whose `qw` table is non-empty.
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `lo` - The first decision position.
/// * `hi` - The last decision position.
/// * `static_scores` - The per-position static scores to add to.
#[inline(never)]
fn add_qw_scores(
    packed: &PackedModel,
    char_codes: &[u32],
    lo: usize,
    hi: usize,
    static_scores: &mut [f64],
) {
    for q in 0..char_codes.len() - 3 {
        let key = qw_key(char_codes[q], char_codes[q + 1], char_codes[q + 2], char_codes[q + 3]);
        if let Some(v) = packed.qw.get(&key) {
            for (k, w) in v.iter().enumerate() {
                let i = q + 3 - k;
                if (lo..=hi).contains(&i) {
                    static_scores[i] += w;
                }
            }
        }
    }
}

/// Adds a sentence's `SY*` (syllables around a space, #333, or after a
/// mark that separates syllables, #416) weights to its static scores. The
/// syllable units and the gaps with syllable features are found in one pass;
/// each run of spaces renders its features once and probes the model's `sy`
/// table by string, and a weight goes to the gap before the run and the gap
/// after it; a mark's go to the gap after it.
///
/// The static pass calls this only for a model with `SY*` weights, and
/// keeps it out of line for the reason given at [`add_qw_scores`].
///
/// # Arguments
/// * `packed` - The model, whose `sy` table is non-empty.
/// * `separator` - What separates the language's syllables.
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `type_ids` - The sentence's type ids, sentinels included.
/// * `sentence` - The sentence.
/// * `char_starts` - Byte offset of each character, and the length.
/// * `rewritten` - Whether `char_codes` differ from the sentence's own
///   characters (#359); the units' text is then read from `char_codes`.
/// * `units` - Scratch for the sentence's units.
/// * `static_scores` - The per-position static scores to add to.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn add_sy_scores(
    packed: &PackedModel,
    separator: SyllableSeparator,
    char_codes: &[u32],
    type_ids: &[u8],
    sentence: &str,
    char_starts: &[usize],
    rewritten: bool,
    units: &mut SentenceUnits,
    static_scores: &mut [f64],
) {
    let n = char_codes.len();
    let class = |q: usize| separator.class(type_ids[q], char::from_u32(char_codes[q]));
    units.fill(n, class, |buf, start, end| {
        if rewritten {
            // The characters scored are not the sentence's own (#359).
            buf.extend(
                char_codes[start..end]
                    .iter()
                    .filter_map(|&c| char::from_u32(c))
                    .flat_map(char::to_lowercase),
            );
        } else {
            push_unit_text(buf, &sentence[char_starts[start - 3]..char_starts[end - 3]]);
        }
    });
    units.for_each_feature(packed.sy_wide, 4, n - 4, &mut |gaps, feature| {
        if let Some(w) = packed.sy.get(feature) {
            for &i in gaps {
                static_scores[i] += w;
            }
        }
    });
}

/// Decides the two gaps around each space together (#333), on a pointwise
/// model's static scores. The segmenter puts a boundary at a gap whose
/// margin `bias + static` is non-negative; for a single space between two
/// other characters, at context index `a`, both gaps get the static score
/// `static[a] + static[a + 1] + bias`, so both margins become the sum of
/// the two margins and the two gaps are decided together. Every gap of a
/// space at the edge of the sentence, or of a run of two or more spaces,
/// has its margin raised to at least zero: a boundary.
///
/// Out of line for the reason given at [`add_qw_scores`].
///
/// # Arguments
/// * `space` - The type id of the language's spaces.
/// * `type_ids` - The sentence's type ids, sentinels included.
/// * `bias` - The model's bias.
/// * `static_scores` - The per-position static scores to rewrite.
#[inline(never)]
fn tie_spaces(space: u8, type_ids: &[u8], bias: f64, static_scores: &mut [f64]) {
    for_each_tie(
        type_ids.len(),
        |q| type_ids[q] == space,
        |tie| match tie {
            Tie::Pair(a) => {
                let joint = static_scores[a] + static_scores[a + 1] + bias;
                static_scores[a] = joint;
                static_scores[a + 1] = joint;
            }
            Tie::Boundary(g) => {
                static_scores[g] = (bias + static_scores[g]).max(0.0) - bias;
            }
        },
    );
}

/// Copies a user-dictionary decision forced on one gap of a tied space
/// (see [`tie_spaces`]) to its other gap, so the two gaps stay one
/// decision (#333). A pair whose two gaps are both forced keeps both.
///
/// # Arguments
/// * `space` - The type id of the language's spaces.
/// * `type_ids` - The sentence's type ids, sentinels included.
/// * `forced` - The forced decision of each position.
#[inline(never)]
fn tie_forced(space: u8, type_ids: &[u8], forced: &mut [u8]) {
    for_each_tie(
        type_ids.len(),
        |q| type_ids[q] == space,
        |tie| {
            if let Tie::Pair(a) = tie {
                match (forced[a], forced[a + 1]) {
                    (x, FORCE_NONE) if x != FORCE_NONE => forced[a + 1] = x,
                    (FORCE_NONE, y) if y != FORCE_NONE => forced[a] = y,
                    _ => {}
                }
            }
        },
    );
}

/// Forces a boundary at every gap of a space at the edge of the sentence
/// or of a run of two or more spaces (#333), on a tag-dependent model,
/// where [`tie_spaces`] does not apply: the boundaries it puts there on a
/// pointwise model, as forced decisions. A gap the user dictionary already
/// forced keeps its decision. The two gaps of a single space between two
/// other characters stay decided one by one.
///
/// Kept out of line and cold, with the reset of `forced`: inlined into
/// `segment_into`, this code made the bundled models of the other
/// languages segment with 0.3 to 0.7% more instructions, though it never
/// runs for them, and out of line but not cold, with up to 0.4% more.
///
/// # Arguments
/// * `space` - The type id of the language's spaces.
/// * `type_ids` - The sentence's type ids, sentinels included.
/// * `forced` - The forced decision of each position; reset to no
///   decision first unless `has_forced`.
/// * `has_forced` - Whether `forced` already holds the sentence's
///   user-dictionary decisions.
///
/// # Returns
/// `true` if a gap is forced, by the user dictionary or here.
#[cold]
#[inline(never)]
fn force_space_boundaries(
    space: u8,
    type_ids: &[u8],
    forced: &mut Vec<u8>,
    has_forced: bool,
) -> bool {
    if !has_forced {
        forced.clear();
        forced.resize(type_ids.len(), FORCE_NONE);
    }
    let mut any = has_forced;
    for_each_tie(
        type_ids.len(),
        |q| type_ids[q] == space,
        |tie| {
            if let Tie::Boundary(g) = tie
                && forced[g] == FORCE_NONE
            {
                forced[g] = FORCE_B;
                any = true;
            }
        },
    );
    any
}

/// Computes the flip ratio of a user-dictionary occurrence (#263).
///
/// The occurrence `[s, e)` (real-character indices, `e - s >= 2`)
/// constrains the decision positions at its edges (`s` if `s >= 1`, `e` if
/// `e < m`) to be boundaries and the positions inside it (`s + 1..e`) not
/// to be. The ratio is the sum of the absolute unconstrained scores at the
/// constrained positions whose decision the occurrence would flip, divided
/// by the sum over all constrained positions; `0.0` when every score is
/// zero (nothing to overturn).
///
/// # Arguments
/// * `s` - Index of the occurrence's first character.
/// * `e` - Index one past its last character.
/// * `m` - Number of real characters in the sentence.
/// * `free_score` - The unconstrained score at a context index (real
///   character `r` is at context index `r + 3`); a boundary is
///   `score >= 0.0`.
///
/// # Returns
/// The flip ratio in `0.0..=1.0`.
fn flip_ratio(s: usize, e: usize, m: usize, free_score: &impl Fn(usize) -> f64) -> f64 {
    let mut flipped = 0.0f64;
    let mut total = 0.0f64;
    let mut consider = |i: usize, boundary: bool| {
        let score = free_score(i);
        let magnitude = score.abs();
        total += magnitude;
        if (score >= 0.0) != boundary {
            flipped += magnitude;
        }
    };
    if s >= 1 {
        consider(s + 3, true);
    }
    if e < m {
        consider(e + 3, true);
    }
    for r in s + 1..e {
        consider(r + 3, false);
    }
    if total > 0.0 { flipped / total } else { 0.0 }
}

/// Resolves user-dictionary occurrences leftmost-longest and writes the
/// forced decisions they imply (#263).
///
/// Scanning the candidates in start order, the longest candidate starting
/// at a position not covered by the previously selected occurrence wins.
/// For a selected `[s, e)`, the decision at `s` (if `s >= 1`) and at `e`
/// (if `e < m`) is forced to a boundary and the decisions at `s + 1..e`
/// are forced to no boundary. Real character `r` is decided at context
/// index `r + 3`; the first character has no decision, and the final word
/// is closed by the caller.
///
/// # Arguments
/// * `forced` - The per-context-index slots; cleared and resized to `n`.
/// * `candidates` - Occurrences `(start, end)` sorted by start.
/// * `n` - Length of the context (real characters plus six sentinels).
/// * `m` - Number of real characters.
///
/// # Returns
/// `true` if at least one occurrence was selected.
fn fill_forced(forced: &mut Vec<u8>, candidates: &[(usize, usize)], n: usize, m: usize) -> bool {
    forced.clear();
    forced.resize(n, FORCE_NONE);
    let mut selected = false;
    let mut last_end = 0usize;
    let mut k = 0usize;
    while k < candidates.len() {
        let s = candidates[k].0;
        let mut e = candidates[k].1;
        k += 1;
        while k < candidates.len() && candidates[k].0 == s {
            e = e.max(candidates[k].1);
            k += 1;
        }
        if s < last_end {
            continue;
        }
        if s >= 1 {
            force(&mut forced[s + 3], FORCE_B);
        }
        if e < m {
            force(&mut forced[e + 3], FORCE_B);
        }
        for r in s + 1..e {
            force(&mut forced[r + 3], FORCE_O);
        }
        last_end = e;
        selected = true;
    }
    selected
}

/// Text segmenter supporting two modes: word segmentation via AdaBoost
/// binary classification, and two-stage word segmentation + POS tagging via
/// a boundary classifier, lexicon, and word-level tagger (see
/// [`with_two_stage_learner`](Self::with_two_stage_learner)). Word
/// segmentation and POS tagging are dispatched through
/// [`segment`](Self::segment) and
/// [`segment_with_pos`](Self::segment_with_pos) respectively. Characters are
/// classified into language-specific type codes with direct `match`-based
/// rules ([`Language::char_type`]).
#[derive(Debug)]
pub struct Segmenter {
    language: Language,
    /// The feature templates the language uses ([`Language::templates`]): what
    /// [`write_attributes`](Self::write_attributes) renders for training
    /// and what [`PackedModel::build`] compiles for scoring, so the two
    /// agree by construction. Fixed at construction.
    templates: TemplateSet,
    /// The AdaBoost learner (for a two-stage segmenter, this is the stage-1
    /// boundary classifier — a collapsed perceptron stored in AdaBoost
    /// format, not a boosted model). All mutation must flow through
    /// [`learner_mut`](Self::learner_mut) (as [`add_corpus`](Self::add_corpus)
    /// does) so that `packed` is invalidated alongside.
    learner: AdaBoost,
    /// The learner's weights compiled to packed integer keys for
    /// [`segment`](Self::segment)'s hot loop. `None` after a learner
    /// mutation; lazily rebuilt on the next `segment` call.
    packed: RwLock<Option<PackedModel>>,
    /// The stage-2 half of a two-stage model, compiled into packed tagging
    /// tables by [`with_two_stage_learner`](Self::with_two_stage_learner)
    /// (the stage-1 half lives in `learner`). When present,
    /// [`segment_with_pos`](Self::segment_with_pos) runs the two-stage
    /// tagging path.
    ///
    /// Unlike `packed` this is not a lazily-rebuilt cache of some other
    /// field — it *is* the stage-2 model; the raw [`TwoStageLearner`] parts
    /// are dropped after compilation, and there is no mutable accessor for
    /// it. If in-place two-stage mutation is ever added, follow the
    /// [`learner_mut`](Self::learner_mut) shape (keep the learner, cache the
    /// compilation, invalidate on mutation) rather than mutating this field
    /// directly.
    two_stage: Option<PackedTwoStageModel>,
    /// Optional user dictionary (#263): registered words that
    /// [`segment_into`](Self::segment_into) emits as single tokens by
    /// forcing the boundary decisions at their edges and inside them.
    /// `None` (or an empty dictionary) leaves the hot path untouched. It
    /// is independent of `packed`, so setting it invalidates nothing.
    user_dictionary: Option<UserDictionary>,
}

// Compile-time assertion: parallel batch callers (e.g. the CLI's
// `segment --threads`, issue #185) share one `Segmenter` across worker
// threads and move per-worker `SegmentBuffer`s into them. A future field
// whose type is not `Send + Sync` (an `Rc`, a `RefCell`, a raw pointer)
// must fail to compile here, at the definition, rather than at a caller.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Segmenter>();
    assert_send_sync::<SegmentBuffer>();
};

impl Segmenter {
    /// Creates a new instance of [`Segmenter`] with a default (untrained)
    /// AdaBoost learner.
    ///
    /// The default learner has no trained weights, so [`segment`](Self::segment)
    /// returns one word per character until a model is loaded (via
    /// [`learner_mut`](Self::learner_mut)) or training data is added with
    /// [`add_corpus`](Self::add_corpus). To start from a trained learner, use
    /// [`with_learner`](Self::with_learner).
    ///
    /// # Arguments
    /// * `language` - The language to use for character type classification.
    ///
    /// # Returns
    /// A new Segmenter instance with the specified language.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let segmenter = Segmenter::new(Language::Japanese);
    /// ```
    pub fn new(language: Language) -> Self {
        Self::with_learner(language, AdaBoost::default())
    }

    /// Creates a new instance of [`Segmenter`] with the given AdaBoost
    /// learner (typically one that has loaded a trained model).
    ///
    /// # Arguments
    /// * `language` - The language to use for character type classification.
    /// * `learner` - The AdaBoost learner to segment with.
    ///
    /// # Returns
    /// A new Segmenter instance with the specified language and learner.
    pub fn with_learner(language: Language, learner: AdaBoost) -> Self {
        Self::with_learner_and_templates(language, language.templates(), learner)
    }

    /// [`with_learner`](Self::with_learner) with an explicit template set,
    /// so tests can score template groups whatever the languages use.
    fn with_learner_and_templates(
        language: Language,
        templates: TemplateSet,
        learner: AdaBoost,
    ) -> Self {
        // Compile the packed scoring table eagerly so the common
        // load-then-segment path never rebuilds mid-stream.
        let packed = RwLock::new(Some(PackedModel::build(language, templates, &learner)));
        Segmenter {
            language,
            templates,
            learner,
            packed,
            two_stage: None,
            user_dictionary: None,
        }
    }

    /// Creates a new instance of [`Segmenter`] with a two-stage model
    /// (issue #147): the learner's stage-1 boundary classifier becomes the
    /// segmenter's AdaBoost-path learner (so [`segment`](Self::segment)
    /// works naturally), and [`segment_with_pos`](Self::segment_with_pos)
    /// tags each segmented word through the lexicon (candidate
    /// restriction, dominance skip) and the stage-2 word-level tagger.
    ///
    /// # Arguments
    /// * `language` - The language to use for character type classification.
    /// * `learner` - The two-stage learner (typically one that has loaded
    ///   a `litsea-two-stage v1` model).
    ///
    /// # Returns
    /// A new Segmenter instance configured for two-stage segmentation +
    /// POS tagging.
    pub fn with_two_stage_learner(language: Language, learner: TwoStageLearner) -> Self {
        let (stage1, stage2, lexicon, dominance) = learner.into_parts();
        // Compile both packed tables eagerly so the common
        // load-then-segment path never rebuilds mid-stream. The raw stage-2
        // parts are dropped after compilation: the packed model contains
        // everything the tagging path needs, and there is no mutation path
        // that would require rebuilding it (see the `two_stage` field doc).
        let templates = language.templates();
        let packed = RwLock::new(Some(PackedModel::build(language, templates, &stage1)));
        let two_stage = PackedTwoStageModel::build(language, &stage2, &lexicon, dominance);
        Segmenter {
            language,
            templates,
            learner: stage1,
            packed,
            two_stage: Some(two_stage),
            user_dictionary: None,
        }
    }

    /// Returns the language this segmenter was created for.
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// Returns a reference to the AdaBoost learner used for segmentation
    /// (for a two-stage segmenter, this is the stage-1 boundary classifier).
    #[must_use]
    pub fn learner(&self) -> &AdaBoost {
        &self.learner
    }

    /// Returns a mutable reference to the AdaBoost learner used for
    /// segmentation (for a two-stage segmenter, this is the stage-1
    /// boundary classifier).
    ///
    /// The caller may mutate the learner (load a model, add instances,
    /// train), so the compiled packed scoring table is dropped here; the
    /// next [`segment`](Self::segment) call rebuilds it from the learner's
    /// then-current weights.
    pub fn learner_mut(&mut self) -> &mut AdaBoost {
        *self.packed.get_mut().unwrap_or_else(PoisonError::into_inner) = None;
        &mut self.learner
    }

    /// Attaches a user dictionary (issue #263) and returns the segmenter,
    /// for builder-style construction.
    ///
    /// # Arguments
    /// * `dictionary` - The words to emit as single tokens; see
    ///   [`UserDictionary`] for the matching semantics and the gate.
    ///
    /// # Returns
    /// The same segmenter with the dictionary attached.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    /// use litsea::user_dictionary::UserDictionary;
    ///
    /// // The untrained default learner splits after every character; the
    /// // registered word is still emitted whole.
    /// let segmenter = Segmenter::new(Language::Japanese)
    ///     .with_user_dictionary(UserDictionary::from_words(["雪だるま"]));
    /// assert_eq!(segmenter.segment("雪だるまを作る"), vec!["雪だるま", "を", "作", "る"]);
    /// ```
    #[must_use]
    pub fn with_user_dictionary(mut self, dictionary: UserDictionary) -> Self {
        self.set_user_dictionary(Some(dictionary));
        self
    }

    /// Sets or clears the user dictionary (issue #263).
    ///
    /// The dictionary constrains the boundary decisions of
    /// [`segment`](Self::segment) / [`segment_into`](Self::segment_into)
    /// (and therefore of [`segment_with_pos`](Self::segment_with_pos)), and
    /// its tagged words (issue #264) fix the tags `segment_with_pos`
    /// returns for them; the compiled scoring tables are not involved, so
    /// this is cheap to change at any time.
    ///
    /// A Vietnamese segmenter brings the dictionary's words to the tone-mark
    /// placement it gives its input (#359; see [`UserDictionary`]), which
    /// rebuilds the dictionary once.
    ///
    /// # Arguments
    /// * `dictionary` - `Some(dictionary)` to apply it, `None` to segment
    ///   with the model alone.
    pub fn set_user_dictionary(&mut self, dictionary: Option<UserDictionary>) {
        self.user_dictionary = dictionary.map(|dictionary| {
            if self.language == Language::Vietnamese {
                dictionary.with_vietnamese_tones()
            } else {
                dictionary
            }
        });
    }

    /// Returns the user dictionary, if one is set.
    ///
    /// # Returns
    /// `Some(&dictionary)` after
    /// [`with_user_dictionary`](Self::with_user_dictionary) or
    /// [`set_user_dictionary`](Self::set_user_dictionary), `None`
    /// otherwise.
    #[must_use]
    pub fn user_dictionary(&self) -> Option<&UserDictionary> {
        self.user_dictionary.as_ref()
    }

    /// Gets the type of a character based on language-specific rules
    /// (delegates to [`Language::char_type`]).
    ///
    /// # Arguments
    /// * `c` - The character to classify.
    ///
    /// # Returns
    /// The language-specific type code of the character. Returns "O"
    /// (Other) if no rule matches.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let segmenter = Segmenter::new(Language::Japanese);
    /// let char_type = segmenter.char_type('あ');
    /// assert_eq!(char_type, "I"); // Hiragana
    /// ```
    #[must_use]
    pub fn char_type(&self, c: char) -> &'static str {
        self.language.char_type(c)
    }

    /// Builds the padded character and character-type arrays for a text.
    ///
    /// Returns `(chars, types)` where the first three entries are the B3/B2/B1
    /// head sentinels and the last three are the E1/E2/E3 tail sentinels, so
    /// real characters occupy indices `3..chars.len() - 3`. Characters borrow
    /// directly from `text` (no per-character allocation); the byte length is
    /// used as a capacity upper bound.
    fn sentence_context<'a>(&self, text: &'a str) -> (Vec<&'a str>, Vec<&'static str>) {
        let mut chars: Vec<&str> = Vec::with_capacity(text.len() + 6);
        let mut types: Vec<&'static str> = Vec::with_capacity(text.len() + 6);
        chars.extend_from_slice(&["B3", "B2", "B1"]);
        types.extend_from_slice(&["O"; 3]);
        for (i, ch) in text.char_indices() {
            types.push(self.language.char_type(ch));
            chars.push(&text[i..i + ch.len_utf8()]);
        }
        chars.extend_from_slice(&["E1", "E2", "E3"]);
        types.extend_from_slice(&["O", "O", "O"]);
        (chars, types)
    }

    /// Fills `buf`'s context arrays for [`segment_into`](Self::segment_into):
    /// the same sentinel layout as [`packed_context`](Self::packed_context)
    /// for `char_codes` / `type_ids`, plus `char_starts` holding the byte
    /// offset of every real character followed by `text.len()` (so the word
    /// covering real characters `r..s` spans bytes
    /// `char_starts[r]..char_starts[s]`). No string slices are stored, which
    /// is what lets the buffer be reused across sentences.
    ///
    /// The characters are those the models were trained on (#359): a
    /// sentence that is not NFC is normalized (see
    /// [`nfc_with_starts`] for the offsets of characters that composition
    /// merged), and in Vietnamese the tone mark of an open syllable ending in
    /// `oa`, `oe` or `uy` moves to the first vowel
    /// ([`move_vietnamese_tones`]). `buf.rewritten` records whether either
    /// changed anything.
    fn packed_context_into(&self, text: &str, buf: &mut SegmentBuffer) {
        buf.char_codes.clear();
        buf.type_ids.clear();
        buf.char_starts.clear();
        buf.rewritten = false;
        buf.char_codes
            .extend_from_slice(&[SENTINEL_BASE, SENTINEL_BASE + 1, SENTINEL_BASE + 2]);
        buf.type_ids.extend_from_slice(&[OTHER_TYPE_ID; 3]);
        for (i, ch) in text.char_indices() {
            buf.char_starts.push(i);
            buf.char_codes.push(u32::from(ch));
            buf.type_ids.push(self.language.char_type_entry(ch));
        }
        // The entries carry STABLE_BIT for stable BMP characters; testing and
        // clearing it over the whole sentence keeps the loop above as cheap
        // as a plain type lookup.
        let real = &mut buf.type_ids[3..];
        let nfc = real.iter().fold(STABLE_BIT, |all, &entry| all & entry) != 0
            || is_nfc_marked(buf.char_codes[3..].iter().zip(real.iter()).map(|(&code, &entry)| {
                let ch = char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER);
                (ch, entry & STABLE_BIT != 0)
            }));
        real.iter_mut().for_each(|entry| *entry &= !STABLE_BIT);
        if !nfc {
            buf.char_codes.truncate(3);
            buf.type_ids.truncate(3);
            buf.char_starts.clear();
            let (codes, types, starts) =
                (&mut buf.char_codes, &mut buf.type_ids, &mut buf.char_starts);
            buf.rewritten = nfc_with_starts(text, |ch, start| {
                starts.push(start);
                codes.push(u32::from(ch));
                types.push(self.language.char_type_id(ch));
            });
        }
        buf.char_starts.push(text.len());
        if self.language == Language::Vietnamese && move_vietnamese_tones(&mut buf.char_codes[3..])
        {
            buf.rewritten = true;
            for (id, &code) in buf.type_ids[3..].iter_mut().zip(&buf.char_codes[3..]) {
                if let Some(ch) = char::from_u32(code) {
                    *id = self.language.char_type_id(ch);
                }
            }
        }
        buf.char_codes.extend_from_slice(&[
            SENTINEL_BASE + 3,
            SENTINEL_BASE + 4,
            SENTINEL_BASE + 5,
        ]);
        buf.type_ids.extend_from_slice(&[OTHER_TYPE_ID; 3]);
    }

    /// Runs `f` with the packed scoring table, rebuilding it first if a
    /// learner mutation invalidated it. The fast path takes only an
    /// uncontended read lock (one per sentence).
    fn with_packed<R>(&self, f: impl FnOnce(&PackedModel) -> R) -> R {
        {
            let guard = self.packed.read().unwrap_or_else(PoisonError::into_inner);
            if let Some(packed) = guard.as_ref() {
                return f(packed);
            }
        }
        let mut guard = self.packed.write().unwrap_or_else(PoisonError::into_inner);
        // get_or_insert_with covers the race where another thread rebuilt
        // the table between the two lock acquisitions.
        let packed = guard.get_or_insert_with(|| {
            PackedModel::build(self.language, self.templates, &self.learner)
        });
        f(packed)
    }

    /// Shared corpus-processing pipeline behind `process_corpus` and
    /// `process_corpus_with_pos`.
    ///
    /// `tokens` yields `(word, label)` pairs where `label` is assigned to the
    /// first character of the word; continuation characters receive
    /// `cont_label`. Builds the padded context arrays and invokes `callback`
    /// with the feature set and label for each character position.
    ///
    /// When `include_first` is false the first character position is skipped:
    /// for the boundary (AdaBoost) pipeline its label is degenerate (always a
    /// word start). The POS pipeline passes true, a leftover of the removed
    /// joint POS model, which predicted the first word's POS at that position
    /// (issue #100). Its only caller now, stage 1 of the two-stage extractor,
    /// collapses the labels to `B`/`O`, so the first-position row it gets is
    /// the same always-`B` row that the boundary pipeline skips. It is kept on
    /// purpose: retraining the four bundled two-stage models without it
    /// (issue #306) made Japanese and Chinese slightly worse on the UD dev
    /// splits at their bundled epoch counts and left Korean and English
    /// unchanged.
    pub(crate) fn process_tokens<'a, L, I, F>(
        &self,
        tokens: I,
        cont_label: L,
        include_first: bool,
        mut callback: F,
    ) where
        L: Clone,
        I: Iterator<Item = (&'a str, L)>,
        F: FnMut(HashSet<String>, L),
    {
        // Padding for lookback: tags[i-3], tags[i-2], tags[i-1] are referenced by
        // the attribute builder. The real characters' tags follow the padding.
        let mut tags: Vec<&'static str> = vec!["U"; 3];
        let mut labels: Vec<L> = Vec::new();
        let mut text = String::new();

        for (word, label) in tokens {
            let char_count = word.chars().count();
            if char_count == 0 {
                continue;
            }
            tags.push("B");
            labels.push(label);
            for _ in 1..char_count {
                tags.push("O");
                labels.push(cont_label.clone());
            }
            text.push_str(word);
        }

        if tags.len() < 4 {
            return;
        }
        // Override the first real character's tag to "U" (Unknown) instead of "B",
        // because there is no preceding word boundary decision to reference at position 0.
        tags[3] = "U";

        let (chars, types) = self.sentence_context(&text);

        let first = if include_first { 3 } else { 4 };
        for i in first..(chars.len() - 3) {
            let attrs = self.get_attributes(i, &tags, &chars, &types);
            callback(attrs, labels[i - 3].clone());
        }
    }

    /// Processes a corpus string ("word word ..."), calling the callback for
    /// each character position except the first with its attributes and
    /// boundary label (1 = word start, -1 = continuation).
    fn process_corpus<F>(&self, corpus: &str, callback: F)
    where
        F: FnMut(HashSet<String>, i8),
    {
        self.process_tokens(corpus.split(' ').map(|word| (word, 1i8)), -1i8, false, callback);
    }

    /// Processes a tab-separated corpus line ("word\tword\t..."), calling the
    /// callback for each character position except the first with its
    /// attributes and boundary label (1 = word start, -1 = continuation).
    ///
    /// Unlike [`process_corpus`](Self::process_corpus), a token may be a
    /// literal space `" "` (e.g. the inter-eojeol space in Korean), so the
    /// training text preserves the original spacing of the sentence. Empty
    /// tokens are ignored by the shared pipeline.
    fn process_corpus_tsv<F>(&self, corpus: &str, callback: F)
    where
        F: FnMut(HashSet<String>, i8),
    {
        self.process_tokens(corpus.split('\t').map(|word| (word, 1i8)), -1i8, false, callback);
    }

    /// Processes a POS-tagged corpus, yielding the attributes and
    /// SegmentLabel for every character position, including the first one,
    /// whose label carries the first word's POS (see `process_tokens` for
    /// why the first position is included).
    ///
    /// `sep` selects the token separator: `' '` for the classic
    /// "word/POS word/POS ..." corpus, `'\t'` for the space-preserving TSV
    /// corpus (issue #198), where a token may be a literal space `" "` and
    /// therefore carries no `/POS` suffix (it gets [`Upos::X`], which the
    /// two-stage extractor discards along with every other POS when it
    /// collapses stage-1 labels to `B`/`O`).
    ///
    /// Example (`sep = ' '`): "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT"
    fn process_corpus_with_pos<F>(&self, corpus: &str, sep: char, callback: F)
    where
        F: FnMut(HashSet<String>, SegmentLabel),
    {
        let tokens = corpus.split(sep).map(|token| {
            // Parse "word/POS" (no slash means the POS defaults to X)
            let (word, pos) = match token.rfind('/') {
                Some(idx) => (&token[..idx], token[idx + 1..].parse().unwrap_or(Upos::X)),
                None => (token, Upos::X),
            };
            (word, SegmentLabel::B(pos))
        });
        self.process_tokens(tokens, SegmentLabel::O, true, callback);
    }

    /// Adds a corpus to the segmenter with a custom writer function.
    ///
    /// # Arguments
    /// * `corpus` - A string slice representing the corpus to be added.
    /// * `writer` - A closure that takes a HashSet of attributes and a label (i8) and writes them.
    ///
    /// # Note
    /// The writer function is called once for each character position in the
    /// corpus except the first (whose boundary label is degenerate: it always
    /// starts a word), receiving the position's attribute set and boundary
    /// label (1 = word start, -1 = continuation). For example, "テスト です"
    /// has five characters, so the writer is invoked four times.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let segmenter = Segmenter::new(Language::Japanese);
    /// segmenter.add_corpus_with_writer("テスト です", |attrs, label| {
    ///    println!("Attributes: {:?}, Label: {}", attrs, label);
    /// });
    /// ```
    ///
    /// This will process the corpus and call the writer function for each
    /// character position except the first, passing the attributes and label.
    pub fn add_corpus_with_writer<F>(&self, corpus: &str, writer: F)
    where
        F: FnMut(HashSet<String>, i8),
    {
        self.process_corpus(corpus, writer);
    }

    /// Adds a corpus to the segmenter.
    ///
    /// # Arguments
    /// * `corpus` - A string slice representing the corpus to be added.
    ///
    /// This method processes the corpus, extracts features, and adds instances to the AdaBoost learner.
    /// If the corpus is empty, it does nothing.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let mut segmenter = Segmenter::new(Language::Japanese);
    /// segmenter.add_corpus("テスト です");
    /// ```
    /// This will process the corpus and add instances to the segmenter.
    pub fn add_corpus(&mut self, corpus: &str) {
        let mut instances = Vec::new();
        self.process_corpus(corpus, |attrs, label| {
            instances.push((attrs, label));
        });
        // Mutate through learner_mut() so the packed scoring table is
        // invalidated alongside the learner change.
        let learner = self.learner_mut();
        for (attrs, label) in instances {
            learner.add_instance(attrs, label);
        }
    }

    /// Adds a tab-separated corpus line to the segmenter with a custom
    /// writer function.
    ///
    /// Corpus format: tokens separated by tab characters. A token may be a
    /// literal space `" "` (e.g. the inter-eojeol space in Korean), which
    /// lets the training text preserve the original spacing so the model can
    /// learn from space characters as boundary context (issue #152).
    ///
    /// # Arguments
    /// * `corpus` - A tab-separated corpus line ("word\tword\t...").
    /// * `writer` - A closure that receives each character position's
    ///   attribute set and boundary label (1 = word start, -1 = continuation).
    ///
    /// # Note
    /// Like [`add_corpus_with_writer`](Self::add_corpus_with_writer), the
    /// writer is called once for each character position except the first.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let segmenter = Segmenter::new(Language::Korean);
    /// segmenter.add_corpus_tsv_with_writer("나는\t \t고양이", |attrs, label| {
    ///    println!("Attributes: {:?}, Label: {}", attrs, label);
    /// });
    /// ```
    pub fn add_corpus_tsv_with_writer<F>(&self, corpus: &str, writer: F)
    where
        F: FnMut(HashSet<String>, i8),
    {
        self.process_corpus_tsv(corpus, writer);
    }

    /// Adds a tab-separated corpus line to the segmenter.
    ///
    /// Corpus format: tokens separated by tab characters; a token may be a
    /// literal space `" "` (see
    /// [`add_corpus_tsv_with_writer`](Self::add_corpus_tsv_with_writer)).
    ///
    /// # Arguments
    /// * `corpus` - A tab-separated corpus line ("word\tword\t...").
    ///
    /// This method processes the corpus, extracts features, and adds
    /// instances to the AdaBoost learner. If the corpus is empty, it does
    /// nothing.
    ///
    /// # Example
    /// ```
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let mut segmenter = Segmenter::new(Language::Korean);
    /// segmenter.add_corpus_tsv("나는\t \t고양이");
    /// ```
    pub fn add_corpus_tsv(&mut self, corpus: &str) {
        let mut instances = Vec::new();
        self.process_corpus_tsv(corpus, |attrs, label| {
            instances.push((attrs, label));
        });
        // Mutate through learner_mut() so the packed scoring table is
        // invalidated alongside the learner change.
        let learner = self.learner_mut();
        for (attrs, label) in instances {
            learner.add_instance(attrs, label);
        }
    }

    /// Processes a POS-tagged corpus's features with a custom writer.
    ///
    /// # Arguments
    /// * `corpus` - A POS-tagged corpus ("word/POS word/POS ..." format)
    /// * `writer` - A closure receiving the attribute set and SegmentLabel for each character position
    pub fn add_corpus_with_pos_writer<F>(&self, corpus: &str, writer: F)
    where
        F: FnMut(HashSet<String>, SegmentLabel),
    {
        self.process_corpus_with_pos(corpus, ' ', writer);
    }

    /// Tab-separated variant of
    /// [`add_corpus_with_pos_writer`](Self::add_corpus_with_pos_writer)
    /// (issue #198).
    ///
    /// Tokens are separated by tabs and a token may be a literal space
    /// `" "`, so the training text preserves the original spacing of the
    /// sentence — the POS-pipeline counterpart of
    /// [`add_corpus_tsv_with_writer`](Self::add_corpus_tsv_with_writer).
    /// For space-delimited languages (Korean, English) this is what lets a
    /// two-stage model learn from the space characters its input actually
    /// contains, instead of from an unspaced concatenation it never sees at
    /// inference.
    ///
    /// A literal-space token has no `/POS` suffix and is therefore labeled
    /// `B(`[`Upos::X`]`)`; the two-stage extractor collapses every stage-1
    /// label to `B`/`O`, so the tag on a space is inert there.
    ///
    /// # Arguments
    /// * `corpus` - A tab-separated POS-tagged corpus ("word/POS\tword/POS\t..." format)
    /// * `writer` - A closure receiving the attribute set and SegmentLabel for each character position
    pub fn add_corpus_tsv_with_pos_writer<F>(&self, corpus: &str, writer: F)
    where
        F: FnMut(HashSet<String>, SegmentLabel),
    {
        self.process_corpus_with_pos(corpus, '\t', writer);
    }

    /// Segments a sentence into words.
    ///
    /// # Arguments
    /// * `sentence` - A string slice representing the sentence to be parsed.
    ///
    /// # Returns
    /// A vector of strings, where each string is a segmented word from the sentence.
    ///
    /// # Note
    /// The method scores each character position through the compiled
    /// `crate::packed_model::PackedModel` in two passes — a scatter-add
    /// static pass over the tag-independent features and a sequential pass
    /// over the 16 tag-dependent dense templates — deciding at each position
    /// whether it starts a new word. For a pointwise model (no tag-dependent
    /// features, e.g. one trained with those templates filtered out) the
    /// sequential pass is skipped entirely (issue #183); output is
    /// unaffected, since the skipped loads would all contribute `0.0`.
    /// With a user dictionary set
    /// ([`set_user_dictionary`](Self::set_user_dictionary), issue #263),
    /// occurrences of registered words override the decisions at their
    /// edges and inside them (see [`UserDictionary`]); without one, or
    /// when no registered word occurs, the decisions are the model's alone.
    /// No attribute strings are constructed:
    /// the AdaBoost learner (for a two-stage segmenter, a collapsed
    /// perceptron stored in AdaBoost format) is only consulted for its bias
    /// term and to (re)build the packed table after a learner mutation.
    /// If the sentence is empty, it returns an empty vector.
    ///
    /// # Example
    /// ```
    /// use std::path::PathBuf;
    ///
    /// use litsea::adaboost::AdaBoost;
    /// use litsea::language::Language;
    /// use litsea::segmenter::Segmenter;
    ///
    /// let model_file =
    ///     PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join("japanese.model");
    /// let mut learner = AdaBoost::new(0.01, 100);
    /// learner.load_model_from_path(&model_file).unwrap();
    ///
    /// let segmenter = Segmenter::with_learner(Language::Japanese, learner);
    /// let result = segmenter.segment("これはテストです。");
    /// assert_eq!(result, vec!["これ", "は", "テスト", "です", "。"]);
    /// ```
    /// This will segment the sentence into words and return them as a vector of strings.
    #[must_use]
    pub fn segment(&self, sentence: &str) -> Vec<String> {
        // Thin wrapper over segment_into (issue #184): a fresh buffer per
        // call, with each output range materialized as an owned String.
        // Keeping a single scoring implementation means every differential
        // and golden test of this method also pins segment_into's core.
        let mut buf = SegmentBuffer::new();
        self.segment_into(sentence, &mut buf)
            .iter()
            .map(|&(start, end)| sentence[start..end].to_string())
            .collect()
    }

    /// Segments a sentence into byte ranges of `sentence`, reusing `buf`'s
    /// allocations — the allocation-free variant of
    /// [`segment`](Self::segment) (issue #184).
    ///
    /// Each returned `(start, end)` pair is a byte range into `sentence`
    /// (`&sentence[start..end]` is the token), in order; the ranges tile
    /// the sentence exactly. Reusing the same [`SegmentBuffer`] across a
    /// batch of sentences amortizes every per-call allocation away: after
    /// the first few sentences the buffer's vectors have the capacity they
    /// need and segmentation allocates nothing.
    ///
    /// The sentence is scored in the form the bundled models were trained
    /// on (issue #359): in Unicode NFC, and in Vietnamese with the tone mark
    /// of an open syllable ending in `oa`, `oe` or `uy` on the first vowel.
    /// The sentence itself is not rewritten: the ranges index it as given,
    /// and a boundary inside a group of characters that NFC composes moves
    /// to the group's end.
    ///
    /// # Arguments
    /// * `sentence` - The sentence to segment.
    /// * `buf` - The scratch/output buffer to (re)use; cleared and refilled
    ///   by this call.
    ///
    /// # Returns
    /// The segmented tokens as byte ranges into `sentence`, borrowed from
    /// `buf` (valid until the next use of `buf`). Empty for an empty
    /// sentence.
    ///
    /// # Example
    /// ```
    /// use std::path::PathBuf;
    ///
    /// use litsea::adaboost::AdaBoost;
    /// use litsea::language::Language;
    /// use litsea::segmenter::{SegmentBuffer, Segmenter};
    ///
    /// let model_file =
    ///     PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join("japanese.model");
    /// let mut learner = AdaBoost::new(0.01, 100);
    /// learner.load_model_from_path(&model_file).unwrap();
    /// let segmenter = Segmenter::with_learner(Language::Japanese, learner);
    ///
    /// let sentence = "これはテストです。";
    /// let mut buf = SegmentBuffer::new();
    /// let tokens: Vec<&str> = segmenter
    ///     .segment_into(sentence, &mut buf)
    ///     .iter()
    ///     .map(|&(start, end)| &sentence[start..end])
    ///     .collect();
    /// assert_eq!(tokens, vec!["これ", "は", "テスト", "です", "。"]);
    /// ```
    pub fn segment_into<'b>(
        &self,
        sentence: &str,
        buf: &'b mut SegmentBuffer,
    ) -> &'b [(usize, usize)] {
        buf.ranges.clear();
        if sentence.is_empty() {
            return &buf.ranges;
        }
        self.packed_context_into(sentence, buf);

        // The bias is a sum over all model weights; compute it once per
        // sentence instead of once per character.
        let bias = self.learner.bias();

        self.with_packed(|packed| {
            let char_codes = &buf.char_codes;
            let type_ids = &buf.type_ids;
            let char_starts = &buf.char_starts;
            let type_radix = self.language.type_codes().len();
            let n = char_codes.len();
            // Decision positions: lo..=hi (position 3 is the first real
            // character and always starts the first word).
            let lo = 4usize;
            let hi = n - 4;

            // ---- Static pass: everything that does not depend on boundary
            // tags is accumulated into a per-position buffer in one sweep.
            // The f64 accumulation order differs from the string-keyed
            // reference here (see the module docs of packed_model); output
            // equality is pinned empirically by the differential tests.
            buf.static_scores.clear();
            buf.static_scores.resize(n, 0.0);
            let static_scores = &mut buf.static_scores;
            // Unigram families: the char/type at context position q feeds
            // template UW(k+1)/UC(k+1) at decision position i = q + 3 - k
            // (their slot delta k reads context index i - 3 + k). UW is one
            // merged probe; UC is a direct index into its scatter vector.
            for (q, code) in char_codes.iter().enumerate() {
                if let Some(v) = packed.uw.get(code) {
                    for (k, w) in v.iter().enumerate() {
                        let i = (q + 3).wrapping_sub(k);
                        if (lo..=hi).contains(&i) {
                            static_scores[i] += w;
                        }
                    }
                }
                for (k, w) in packed.uc[type_ids[q] as usize].iter().enumerate() {
                    let i = (q + 3).wrapping_sub(k);
                    if (lo..=hi).contains(&i) {
                        static_scores[i] += w;
                    }
                }
            }
            // Bigram families: the adjacent pair (q, q+1) feeds BW(k+1)/
            // BC(k+1) at i = q + 2 - k; the triple (q, q+1, q+2) feeds
            // TC(k+1) at i = q + 3 - k.
            for q in 0..n - 1 {
                let key = (u64::from(char_codes[q]) << 24) | u64::from(char_codes[q + 1]);
                if let Some(v) = packed.bw.get(&key) {
                    for (k, w) in v.iter().enumerate() {
                        let i = q + 2 - k;
                        if (lo..=hi).contains(&i) {
                            static_scores[i] += w;
                        }
                    }
                }
                let pair = type_ids[q] as usize * type_radix + type_ids[q + 1] as usize;
                for (k, w) in packed.bc[pair].iter().enumerate() {
                    let i = q + 2 - k;
                    if (lo..=hi).contains(&i) {
                        static_scores[i] += w;
                    }
                }
                if q + 2 < n {
                    let triple = pair * type_radix + type_ids[q + 2] as usize;
                    for (k, w) in packed.tc[triple].iter().enumerate() {
                        let i = (q + 3).wrapping_sub(k);
                        if (lo..=hi).contains(&i) {
                            static_scores[i] += w;
                        }
                    }
                }
            }
            // WC templates (Japanese/Chinese only): one merged-row probe per
            // character instead of four keyed probes per position (#157).
            // Char q feeds position q+1 as c[i-1] (WC1 with t[i], WC3 with
            // t[i-1] = t[q]) and position q as c[i] (WC2 with t[i-1], WC4
            // with t[i] = t[q]); rows are laid out [slot][type_id], with the
            // slot order pinned against TEMPLATES by a unit test. The table
            // is empty unless the language uses WC (see PackedModel).
            if !packed.wc.is_empty() {
                let t = type_radix;
                for (q, code) in char_codes.iter().enumerate() {
                    let Some(row) = packed.wc.get(code) else { continue };
                    let i = q + 1;
                    if (lo..=hi).contains(&i) {
                        static_scores[i] +=
                            row[type_ids[i] as usize] + row[2 * t + type_ids[i - 1] as usize];
                    }
                    if (lo..=hi).contains(&q) {
                        static_scores[q] +=
                            row[t + type_ids[q - 1] as usize] + row[3 * t + type_ids[q] as usize];
                    }
                }
            }
            // TW templates (character trigrams, #336): one merged probe per
            // character triple. The triple (q, q+1, q+2) feeds TW(k+1) at
            // i = q + 3 - k (its slots read context indices i-3+k..i-1+k),
            // the positions TC uses. The table is empty unless the language
            // uses TW, so other models pay one check per sentence.
            if !packed.tw.is_empty() {
                for q in 0..n - 2 {
                    let key = tw_key(char_codes[q], char_codes[q + 1], char_codes[q + 2]);
                    if let Some(v) = packed.tw.get(&key) {
                        for (k, w) in v.iter().enumerate() {
                            let i = q + 3 - k;
                            if (lo..=hi).contains(&i) {
                                static_scores[i] += w;
                            }
                        }
                    }
                }
            }
            // QW templates (character 4-grams, #343), out of line (see
            // add_qw_scores). The table is empty unless the language uses
            // QW, so other models pay one check per sentence.
            if !packed.qw.is_empty() {
                add_qw_scores(packed, char_codes, lo, hi, static_scores);
            }
            // SY templates (syllables around a space or after a mark, #333
            // and #416), out of line (see add_sy_scores). The table is empty
            // unless the language uses SY, so other models pay one check per
            // sentence.
            if !packed.sy.is_empty() {
                add_sy_scores(
                    packed,
                    self.language.syllable_separator(),
                    char_codes,
                    type_ids,
                    sentence,
                    char_starts,
                    buf.rewritten,
                    &mut buf.syllable_units,
                    static_scores,
                );
            }
            let space_type = self.language.space_type_id();
            // Joint decision of the two gaps around a space (#333), on
            // pointwise models (see tie_spaces).
            let joint = self.language.joint_spaces() && !packed.has_tag_features;
            if joint && let Some(space) = space_type {
                tie_spaces(space, type_ids, bias, static_scores);
            }

            // ---- Sequential pass: only the 16 tag-dependent templates,
            // folded at build time into four dense tables (#318, see
            // SequentialFold), plus the boundary decision remain.
            // Padding for lookback: tags[0..3] are fixed U (unknown), and
            // tags[3] is also U since there is no boundary decision before
            // the first character.
            // A boundary at decision position i means real character i - 3
            // starts a new word, closing the current word at byte offset
            // char_starts[i - 3]; the final word always ends at the last
            // char_starts entry (the sentence length).
            let static_scores = &buf.static_scores;
            let t = type_radix;
            let t4 = t * t * t * t;
            let fold = &packed.fold;
            // Tag-dependent score at decision position i given the three
            // previous boundary tags. Shared by the unconstrained loop, the
            // user-dictionary loop, and the gate's free pass below, so the
            // three always agree. The terms of p3 (the tag decided at the
            // previous position) come last, which keeps the chain from one
            // decision to the next short. The summation order is part of
            // the pinned behavior (f64); the differential tests against
            // segment_reference pin it. Only called when
            // `packed.has_tag_features`.
            let tag_score = |i: usize, p1: usize, p2: usize, p3: usize| -> f64 {
                let types = ((type_ids[i - 3] as usize * t + type_ids[i - 2] as usize) * t
                    + type_ids[i - 1] as usize)
                    * t
                    + type_ids[i] as usize;
                let base = bias
                    + static_scores[i]
                    + fold.p1_type[p1 * t + type_ids[i - 3] as usize]
                    + fold.p2_types[p2 * t4 + types];
                base + fold.tags[p1 * 9 + p2 * 3 + p3] + fold.p3_types[p3 * t4 + types]
            };

            // ---- User dictionary (#263): occurrences of registered words
            // become forced decisions — B at both edges, O inside —
            // resolved leftmost-longest and, with a gate, applied only
            // where the model's margin against them is small enough. On
            // the no-dictionary path `has_forced` stays false after a
            // single Option check and the loops below are the plain ones.
            // A dictionary of one-character tag-only entries (#276)
            // constrains nothing and takes the same path.
            let m = n - 6; // real-character count
            let mut has_forced = false;
            if let Some(dictionary) =
                self.user_dictionary.as_ref().filter(|d| d.forces_boundaries())
            {
                let real_codes = &char_codes[3..n - 3];
                let candidates = &mut buf.candidates;
                candidates.clear();
                // In languages whose words are made of whole units (#357),
                // an occurrence that starts or ends inside a run of letters
                // (`York` in `Yorkshire`) is not a candidate at all, so it
                // takes no part in the gate or in leftmost-longest. A start
                // inside a unit skips the trie walk; the check is cheap
                // because `is_syllable_char` answers the Latin and Hangul
                // letters without the Unicode tables.
                if self.language.user_words_at_unit_boundaries() {
                    for s in (0..m).filter(|&s| is_unit_boundary(real_codes, s)) {
                        dictionary.matches_from(real_codes, s, |e| {
                            if is_unit_boundary(real_codes, e) {
                                candidates.push((s, e));
                            }
                        });
                    }
                } else {
                    for s in 0..m {
                        dictionary.matches_from(real_codes, s, |e| candidates.push((s, e)));
                    }
                }
                if !candidates.is_empty() {
                    if let Some(gate) = dictionary.gate() {
                        // Free pass: the unconstrained decisions the gate
                        // compares against. Pointwise models read them off
                        // the static scores; tag-dependent models need one
                        // sequential pass (its history ignores the words
                        // an earlier position may force — a documented
                        // approximation). The static pass is not repeated.
                        if packed.has_tag_features {
                            let free_scores = &mut buf.free_scores;
                            free_scores.clear();
                            free_scores.resize(n, 0.0);
                            let tags = &mut buf.tags;
                            tags.clear();
                            tags.extend_from_slice(&[TAG_U; 4]);
                            for i in 4..=hi {
                                let (p1, p2, p3) = (
                                    tags[i - 3] as usize,
                                    tags[i - 2] as usize,
                                    tags[i - 1] as usize,
                                );
                                let score = tag_score(i, p1, p2, p3);
                                free_scores[i] = score;
                                tags.push(if score >= 0.0 { TAG_B } else { TAG_O });
                            }
                        }
                        let free_scores = &buf.free_scores;
                        let free_score = |i: usize| -> f64 {
                            if packed.has_tag_features {
                                free_scores[i]
                            } else {
                                bias + static_scores[i]
                            }
                        };
                        candidates.retain(|&(s, e)| flip_ratio(s, e, m, &free_score) <= gate);
                    }
                    has_forced = fill_forced(&mut buf.forced, candidates, n, m);
                    // A forced decision on one gap of a tied space is
                    // copied to the other gap (#333).
                    if has_forced
                        && joint
                        && let Some(space) = space_type
                    {
                        tie_forced(space, type_ids, &mut buf.forced);
                    }
                }
            }
            // A tag-dependent model decides each gap alone, but a space at
            // the edge of the sentence or in a run is still a token of its
            // own (#333): forced, after the user dictionary.
            if packed.has_tag_features
                && self.language.joint_spaces()
                && let Some(space) = space_type
            {
                has_forced = force_space_boundaries(space, type_ids, &mut buf.forced, has_forced);
            }

            let ranges = &mut buf.ranges;
            let mut word_start = 0usize; // real-character index
            if packed.has_tag_features {
                buf.tags.clear();
                let tags = &mut buf.tags;
                tags.extend_from_slice(&[TAG_U; 4]);
                if has_forced {
                    let forced = &buf.forced;
                    for i in 4..=hi {
                        let (p1, p2, p3) =
                            (tags[i - 3] as usize, tags[i - 2] as usize, tags[i - 1] as usize);
                        // A forced decision enters the tag history like a
                        // model decision, so later positions see it.
                        let boundary = match forced[i] {
                            FORCE_B => true,
                            FORCE_O => false,
                            _ => tag_score(i, p1, p2, p3) >= 0.0,
                        };
                        if boundary {
                            ranges.push((char_starts[word_start], char_starts[i - 3]));
                            word_start = i - 3;
                            tags.push(TAG_B);
                        } else {
                            tags.push(TAG_O);
                        }
                    }
                } else {
                    for i in 4..=hi {
                        let (p1, p2, p3) =
                            (tags[i - 3] as usize, tags[i - 2] as usize, tags[i - 1] as usize);
                        if tag_score(i, p1, p2, p3) >= 0.0 {
                            ranges.push((char_starts[word_start], char_starts[i - 3]));
                            word_start = i - 3;
                            tags.push(TAG_B);
                        } else {
                            tags.push(TAG_O);
                        }
                    }
                }
            } else if has_forced {
                // Pointwise fast path with forced decisions: no tag
                // bookkeeping, since no later position would read it.
                let forced = &buf.forced;
                for i in 4..=hi {
                    let boundary = match forced[i] {
                        FORCE_B => true,
                        FORCE_O => false,
                        _ => bias + static_scores[i] >= 0.0,
                    };
                    if boundary {
                        ranges.push((char_starts[word_start], char_starts[i - 3]));
                        word_start = i - 3;
                    }
                }
            } else {
                // Pointwise fast path (#183): every tag-dependent table is
                // all-zero, so the 16 loads above would each add 0.0 and
                // the tag bookkeeping would feed nothing — the decision
                // reduces exactly to the static score plus the bias. This
                // branch is equivalence-pinned against segment_reference
                // by the tag-free differential test.
                for i in 4..=hi {
                    if bias + static_scores[i] >= 0.0 {
                        ranges.push((char_starts[word_start], char_starts[i - 3]));
                        word_start = i - 3;
                    }
                }
            }
            ranges.push((char_starts[word_start], char_starts[n - 6]));
        });
        if buf.rewritten {
            // A boundary inside a run that NFC changed maps to the run's end
            // (#359), so a word made only of the run's later characters spans
            // no bytes; it is dropped, and its characters stay with the word
            // before it.
            buf.ranges.retain(|&(start, end)| start < end);
        }
        &buf.ranges
    }

    /// Reference implementation of [`segment`](Self::segment) using the
    /// string-keyed lookup path (the pre-#136 hot loop, without the user
    /// dictionary). Kept test-only as
    /// the oracle for differential tests: `segment` must produce identical
    /// output for any model and input.
    #[cfg(test)]
    fn segment_reference(&self, sentence: &str) -> Vec<String> {
        if sentence.is_empty() {
            return Vec::new();
        }
        let learner = &self.learner;
        let (chars, types) = self.sentence_context(sentence);
        let bias = learner.bias();
        // Joint decision of the two gaps around a space (#333), on
        // pointwise models: every margin first, then the ties.
        let joint = self.language.joint_spaces() && !self.with_packed(|p| p.has_tag_features);
        if joint && let Some(space) = self.language.space_type_id() {
            let n = chars.len();
            let space_code = self.language.type_codes()[usize::from(space)];
            let tags = vec!["U"; n];
            let mut margins = vec![0.0f64; n];
            for (i, margin) in margins.iter_mut().enumerate().take(n - 3).skip(4) {
                let mut score = bias;
                self.write_attributes(i, &tags, &chars, &types, &mut |attr| {
                    score += learner.weight(attr);
                });
                *margin = score;
            }
            for_each_tie(
                n,
                |q| types[q] == space_code,
                |tie| match tie {
                    Tie::Pair(a) => {
                        let sum = margins[a] + margins[a + 1];
                        margins[a] = sum;
                        margins[a + 1] = sum;
                    }
                    Tie::Boundary(g) => margins[g] = margins[g].max(0.0),
                },
            );
            let mut result = Vec::new();
            let mut word = chars[3].to_string();
            for (i, ch) in chars.iter().enumerate().take(n - 3).skip(4) {
                if margins[i] >= 0.0 {
                    result.push(std::mem::take(&mut word));
                }
                word.push_str(ch);
            }
            result.push(word);
            return result;
        }
        // On a tag-dependent model, a space at the edge of the sentence or
        // in a run of spaces is still a boundary (#333).
        let mut forced_boundary = vec![false; chars.len()];
        if self.language.joint_spaces()
            && let Some(space) = self.language.space_type_id()
        {
            let space_code = self.language.type_codes()[usize::from(space)];
            for_each_tie(
                chars.len(),
                |q| types[q] == space_code,
                |tie| {
                    if let Tie::Boundary(g) = tie {
                        forced_boundary[g] = true;
                    }
                },
            );
        }
        let mut tags: Vec<&'static str> = Vec::with_capacity(chars.len());
        tags.extend_from_slice(&["U"; 4]);

        let mut result = Vec::new();
        let mut word = chars[3].to_string();
        for (i, ch) in chars.iter().enumerate().take(chars.len() - 3).skip(4) {
            let mut score = bias;
            self.write_attributes(i, &tags, &chars, &types, &mut |attr| {
                score += learner.weight(attr);
            });
            if forced_boundary[i] || score >= 0.0 {
                result.push(std::mem::take(&mut word));
                tags.push("B");
            } else {
                tags.push("O");
            }
            word.push_str(ch);
        }
        result.push(word);
        result
    }

    /// Segments the sentence and tags each word with its POS through the
    /// two-stage pipeline (issue #147): the sentence is segmented by the
    /// stage-1 boundary classifier (exactly as [`segment`](Self::segment)),
    /// then each word is tagged through the candidate-tag lexicon —
    /// single-candidate and dominant surfaces skip the classifier entirely —
    /// with the stage-2 word-level tagger deciding ambiguous surfaces
    /// (candidate-masked argmax) and unknown surfaces (full argmax).
    ///
    /// With a user dictionary whose words carry UPOS tags
    /// ([`UserDictionary::add_with_pos`], issue #264), every word whose
    /// surface is a tagged dictionary word gets the registered tag instead,
    /// ahead of the lexicon and the tagger; every other word keeps the
    /// tagger's tag. A one-character entry (issue #276) retags only the
    /// words that are exactly that character.
    ///
    /// # Arguments
    /// * `sentence` - The sentence to segment
    ///
    /// # Returns
    /// `Result<Vec<(String, Upos)>>` - Pairs of words and their POS tags.
    /// An empty sentence yields `Ok` with an empty vector.
    ///
    /// # Errors
    /// Returns [`LitseaError::PosLearnerNotSet`] if no two-stage learner is
    /// set. Build the segmenter with
    /// [`with_two_stage_learner`](Self::with_two_stage_learner) beforehand.
    pub fn segment_with_pos(&self, sentence: &str) -> Result<Vec<(String, Upos)>> {
        // Thin wrapper over segment_with_pos_into (issue #318), as segment
        // is over segment_into: a fresh buffer per call, with each range
        // materialized as an owned String. Every test of this method also
        // pins segment_with_pos_into's core.
        let mut buf = SegmentBuffer::new();
        let (ranges, tags) = self.segment_with_pos_into(sentence, &mut buf)?;
        Ok(ranges
            .iter()
            .zip(tags)
            .map(|(&(start, end), &tag)| (sentence[start..end].to_string(), tag))
            .collect())
    }

    /// Segments and tags a sentence like
    /// [`segment_with_pos`](Self::segment_with_pos), returning byte ranges
    /// of `sentence` and their tags while reusing `buf`'s allocations — the
    /// allocation-free variant of `segment_with_pos` (issue #318), as
    /// [`segment_into`](Self::segment_into) is of [`segment`](Self::segment).
    ///
    /// The ranges are exactly those of `segment_into` (they tile the
    /// sentence), and the tags are those `segment_with_pos` gives, one per
    /// range: stage 2 reads the character codes and types that stage 1 left
    /// in `buf` instead of rebuilding them from owned words. Reusing the
    /// same [`SegmentBuffer`] across a batch of sentences amortizes every
    /// per-call allocation away.
    ///
    /// # Arguments
    /// * `sentence` - The sentence to segment and tag.
    /// * `buf` - The scratch/output buffer to (re)use; cleared and refilled
    ///   by this call.
    ///
    /// # Returns
    /// The token byte ranges and one tag per range, both borrowed from
    /// `buf` (valid until the next use of `buf`). Both are empty for an
    /// empty sentence, whether or not a two-stage learner is set.
    ///
    /// # Errors
    /// Returns [`LitseaError::PosLearnerNotSet`] if no two-stage learner is
    /// set and the sentence is not empty.
    ///
    /// # Example
    /// ```
    /// use std::path::PathBuf;
    ///
    /// use litsea::language::Language;
    /// use litsea::segmenter::{SegmentBuffer, Segmenter};
    /// use litsea::two_stage::TwoStageLearner;
    ///
    /// let model_file =
    ///     PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join("japanese_pos.model");
    /// let mut learner = TwoStageLearner::new();
    /// learner.load_model_from_path(&model_file).unwrap();
    /// let segmenter = Segmenter::with_two_stage_learner(Language::Japanese, learner);
    ///
    /// let sentence = "これはテストです。";
    /// let mut buf = SegmentBuffer::new();
    /// let (ranges, tags) = segmenter.segment_with_pos_into(sentence, &mut buf).unwrap();
    /// let tagged: Vec<String> = ranges
    ///     .iter()
    ///     .zip(tags)
    ///     .map(|(&(start, end), tag)| format!("{}/{}", &sentence[start..end], tag))
    ///     .collect();
    /// assert_eq!(tagged, ["これ/PRON", "は/ADP", "テスト/NOUN", "です/AUX", "。/PUNCT"]);
    /// ```
    // The plain pair of borrowed slices reads better in the signature than
    // a public alias would.
    #[expect(clippy::type_complexity)]
    pub fn segment_with_pos_into<'b>(
        &self,
        sentence: &str,
        buf: &'b mut SegmentBuffer,
    ) -> Result<(&'b [(usize, usize)], &'b [Upos])> {
        if sentence.is_empty() {
            buf.ranges.clear();
            buf.pos_tags.clear();
            return Ok((&buf.ranges, &buf.pos_tags));
        }
        let packed = self.two_stage.as_ref().ok_or(LitseaError::PosLearnerNotSet)?;
        self.segment_into(sentence, buf);
        // Real characters sit between the three head and three tail
        // sentinels of the context arrays.
        let n = buf.char_codes.len();
        let segmented = SegmentedSentence {
            text: sentence,
            char_codes: &buf.char_codes[3..n - 3],
            type_ids: &buf.type_ids[3..n - 3],
            char_starts: &buf.char_starts,
            ranges: &buf.ranges,
            rewritten: buf.rewritten,
        };
        packed.tag_into(&segmented, &mut buf.pos_scores, &mut buf.pos_tags);
        // User-dictionary tags (#264): a word whose surface is a tagged
        // dictionary word takes the registered tag. Stage 2 scores each
        // word from its own surface and the neighboring characters, never
        // from another word's tag, so replacing a tag after tagging is the
        // same as fixing it before: the other words' tags do not change.
        if let Some(dictionary) = self.user_dictionary.as_ref().filter(|d| d.has_tags()) {
            for (&(start, end), tag) in buf.ranges.iter().zip(buf.pos_tags.iter_mut()) {
                if let Some(pos) = dictionary.pos(&sentence[start..end]) {
                    *tag = pos;
                }
            }
        }
        Ok((&buf.ranges, &buf.pos_tags))
    }

    /// Builds the attribute set for a specific index (used by the corpus
    /// processing pipeline, where the public callbacks expect a `HashSet`).
    fn get_attributes(
        &self,
        i: usize,
        tags: &[&'static str],
        chars: &[&str],
        types: &[&'static str],
    ) -> HashSet<String> {
        let mut attrs = HashSet::with_capacity(48);
        self.write_attributes(i, tags, chars, types, &mut |attr| {
            attrs.insert(attr.to_string());
        });
        attrs
    }

    /// Collects the attributes for a position into a reusable `Vec<String>`,
    /// reusing the existing string allocations where possible.
    ///
    /// Test-only since the packed POS scorer (issue #143): kept as part of
    /// the string-keyed reference path
    /// ([`segment_with_pos_reference`](Self::segment_with_pos_reference)).
    #[cfg(test)]
    fn collect_attributes(
        &self,
        i: usize,
        tags: &[&'static str],
        chars: &[&str],
        types: &[&'static str],
        out: &mut Vec<String>,
    ) {
        let mut idx = 0;
        self.write_attributes(i, tags, chars, types, &mut |attr| {
            if idx < out.len() {
                out[idx].clear();
                out[idx].push_str(attr);
            } else {
                out.push(attr.to_string());
            }
            idx += 1;
        });
        out.truncate(idx);
    }

    /// Writes each attribute for position `i` into a reusable buffer and
    /// passes it to `sink`. The feature template itself is defined once in
    /// [`crate::packed_model::TEMPLATES`]; this renders each template of the
    /// segmenter's [`TemplateSet`] (the language's, from
    /// [`Language::templates`]) as `{prefix}:{slot values}`
    /// via plain `push_str` (no `core::fmt`), in table order.
    ///
    /// # Panics
    /// Panics if `i` is less than 3 or if `i + 2` exceeds the length of
    /// `chars` or `types`. Callers must ensure that `i` is within the valid
    /// range `[3, chars.len() - 3)`.
    fn write_attributes(
        &self,
        i: usize,
        tags: &[&'static str],
        chars: &[&str],
        types: &[&'static str],
        sink: &mut dyn FnMut(&str),
    ) {
        let mut buf = String::with_capacity(32);
        for template in self.templates.templates() {
            buf.clear();
            buf.push_str(template.prefix);
            buf.push(':');
            for slot in template.slots {
                buf.push_str(match *slot {
                    Slot::Tag(d) => tags[i - 3 + d as usize],
                    Slot::Chr(d) => chars[i - 3 + d as usize],
                    Slot::Typ(d) => types[i - 3 + d as usize],
                });
            }
            sink(&buf);
        }
        // SY templates: the syllables around a run of spaces, at the gaps on
        // both of its sides (#333), or around the gap after a mark that
        // separates syllables (#416).
        if self.templates.sy {
            let separator = self.language.syllable_separator();
            let codes = self.language.type_codes();
            let n = chars.len();
            let class = |q: usize| {
                if q < 3 || q >= n - 3 {
                    return UnitClass::Edge;
                }
                // The writer has type codes; only the two ids matter here.
                let is = |id: &u8| codes[usize::from(*id)] == types[q];
                let type_id = [separator.space, separator.mark].into_iter().flatten().find(is);
                separator.class(type_id.unwrap_or(u8::MAX), chars[q].chars().next())
            };
            if let Some(units) = units_around_gap(i, class) {
                write_syllable_features(
                    &units,
                    self.templates.sy_wide,
                    &mut |b, a, e| chars[a..e].iter().for_each(|c| push_unit_text(b, c)),
                    &mut buf,
                    sink,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;

    use unicode_normalization::UnicodeNormalization;

    use crate::bundled;
    use crate::packed_model::TEMPLATES;
    use crate::perceptron::AveragedPerceptron;

    #[test]
    fn test_char_type_japanese() {
        let segmenter = Segmenter::new(Language::Japanese);

        assert_eq!(segmenter.char_type('あ'), "I"); // Hiragana
        assert_eq!(segmenter.char_type('漢'), "H"); // Kanji
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('A'), "A"); // Latin
        assert_eq!(segmenter.char_type('1'), "N"); // Digit
        assert_eq!(segmenter.char_type('@'), "O"); // Not matching any pattern
    }

    #[test]
    fn test_char_type_chinese() {
        let segmenter = Segmenter::new(Language::Chinese);

        assert_eq!(segmenter.char_type('的'), "F"); // Function word
        assert_eq!(segmenter.char_type('中'), "C"); // CJK Unified
        assert_eq!(segmenter.char_type('国'), "C"); // CJK Unified
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('A'), "A"); // Latin
        assert_eq!(segmenter.char_type('5'), "N"); // Digit
        assert_eq!(segmenter.char_type('@'), "O"); // Other
    }

    #[test]
    fn test_char_type_korean() {
        let segmenter = Segmenter::new(Language::Korean);

        assert_eq!(segmenter.char_type('는'), "E"); // Particle (topic marker)
        assert_eq!(segmenter.char_type('가'), "SN"); // Hangul Syllable without 받침
        assert_eq!(segmenter.char_type('한'), "SF"); // Hangul Syllable with 받침
        assert_eq!(segmenter.char_type('ㄱ'), "G"); // Compatibility Jamo
        assert_eq!(segmenter.char_type('漢'), "H"); // Hanja
        assert_eq!(segmenter.char_type('A'), "A"); // Latin
        assert_eq!(segmenter.char_type('5'), "N"); // Digit
        assert_eq!(segmenter.char_type('@'), "O"); // Other
    }

    #[test]
    fn test_char_type_english() {
        let segmenter = Segmenter::new(Language::English);

        assert_eq!(segmenter.char_type('T'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('t'), "A"); // Lowercase
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('\''), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('.'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('5'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_char_type_thai() {
        let segmenter = Segmenter::new(Language::Thai);

        assert_eq!(segmenter.char_type('ก'), "C"); // Consonant
        assert_eq!(segmenter.char_type('เ'), "L"); // Leading vowel
        assert_eq!(segmenter.char_type('า'), "F"); // Following vowel
        assert_eq!(segmenter.char_type('\u{0E48}'), "M"); // Tone mark (combining)
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('๕'), "N"); // Thai digit
        assert_eq!(segmenter.char_type('ฯ'), "P"); // Paiyannoi
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_char_type_vietnamese() {
        // English's types (#333).
        let segmenter = Segmenter::new(Language::Vietnamese);

        assert_eq!(segmenter.char_type('V'), "U"); // ASCII uppercase
        assert_eq!(segmenter.char_type('a'), "A"); // ASCII lowercase
        assert_eq!(segmenter.char_type('ơ'), "O"); // Letter with a diacritic
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('.'), "P"); // Punctuation
    }

    #[test]
    fn test_char_type_classical_chinese() {
        // Chinese's types (#334).
        let segmenter = Segmenter::new(Language::ClassicalChinese);

        assert_eq!(segmenter.char_type('不'), "F"); // Modern function word
        assert_eq!(segmenter.char_type('之'), "C"); // CJK Unified
        assert_eq!(segmenter.char_type('㐀'), "X"); // CJK Extension A
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('\u{2365C}'), "O"); // Above the BMP
    }

    #[test]
    fn test_char_type_cantonese() {
        // Chinese's types with Cantonese function words in "F" (#382).
        let segmenter = Segmenter::new(Language::Cantonese);

        assert_eq!(segmenter.char_type('嘅'), "F"); // Cantonese function word
        assert_eq!(segmenter.char_type('㗎'), "F"); // Function word in Extension A
        assert_eq!(segmenter.char_type('的'), "C"); // Chinese's function word only
        assert_eq!(segmenter.char_type('㐀'), "X"); // CJK Extension A
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('\u{20FEA}'), "O"); // Above the BMP
    }

    #[test]
    fn test_char_type_lao() {
        // Thai's codes, with the Lao letters in the classes of their Thai
        // counterparts (#388).
        let segmenter = Segmenter::new(Language::Lao);

        assert_eq!(segmenter.char_type('ກ'), "C"); // Consonant
        assert_eq!(segmenter.char_type('ເ'), "L"); // Leading vowel
        assert_eq!(segmenter.char_type('າ'), "F"); // Following vowel
        assert_eq!(segmenter.char_type('\u{0EC8}'), "M"); // Tone mark (combining)
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('໕'), "N"); // Lao digit
        assert_eq!(segmenter.char_type('ໆ'), "P"); // Ko la
        assert_eq!(segmenter.char_type('ก'), "O"); // Thai letter
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_char_type_classical_tibetan() {
        // The letters and the signs on them are one class; the tsheg that
        // ends a syllable has its own (#416).
        let segmenter = Segmenter::new(Language::ClassicalTibetan);

        assert_eq!(segmenter.char_type('ཀ'), "C"); // Consonant
        assert_eq!(segmenter.char_type('\u{0F72}'), "C"); // Vowel sign i (combining)
        assert_eq!(segmenter.char_type('\u{0FB1}'), "C"); // Subjoined ya (combining)
        assert_eq!(segmenter.char_type('་'), "T"); // Tsheg
        assert_eq!(segmenter.char_type('།'), "P"); // Shad
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('༣'), "N"); // Tibetan digit
        assert_eq!(segmenter.char_type('ก'), "O"); // Thai letter
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_char_type_spanish() {
        // French's types (#474): letters with diacritics are letters, and
        // the inverted marks are "O".
        let segmenter = Segmenter::new(Language::Spanish);

        assert_eq!(segmenter.char_type('ñ'), "A"); // Lowercase
        assert_eq!(segmenter.char_type('Á'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('»'), "P"); // Guillemet
        assert_eq!(segmenter.char_type('¿'), "O"); // Inverted mark
        assert_eq!(segmenter.char_type('\u{202F}'), "W"); // Narrow no-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_char_type_portuguese() {
        // French's types (#465): letters with diacritics are letters, and
        // the ordinal signs are "O".
        let segmenter = Segmenter::new(Language::Portuguese);

        assert_eq!(segmenter.char_type('ã'), "A"); // Lowercase
        assert_eq!(segmenter.char_type('Õ'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('»'), "P"); // Guillemet
        assert_eq!(segmenter.char_type('º'), "O"); // Ordinal sign
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "O"); // Other
    }

    #[test]
    fn test_add_corpus_with_writer() {
        let segmenter = Segmenter::new(Language::Japanese);
        let sentence = "テスト です";
        let mut collected = Vec::new();

        segmenter.add_corpus_with_writer(sentence, |attrs, label| {
            collected.push((attrs, label));
        });

        // "テスト です" has 5 characters; the callback loop runs for indices 4..8
        // (skipping the first character at index 3), producing 4 instances.
        assert_eq!(collected.len(), 4);

        // Exactly one word boundary (at "で", start of second word "です")
        let positive_count = collected.iter().filter(|(_, label)| *label == 1).count();
        let negative_count = collected.iter().filter(|(_, label)| *label == -1).count();
        assert_eq!(positive_count, 1);
        assert_eq!(negative_count, 3);

        // Check that attributes contain expected keys
        let (attrs, _) = &collected[0];
        assert!(attrs.iter().any(|a| a.starts_with("UW")));
        assert!(attrs.iter().any(|a| a.starts_with("UC")));
    }

    #[test]
    fn test_add_corpus_tsv_with_writer() {
        let segmenter = Segmenter::new(Language::Korean);
        // Space-preserving TSV corpus: 나는 + inter-eojeol space + 봄 + period.
        // Training text is "나는 봄." (5 chars); the callback skips the first
        // character, producing 4 instances: 는, ' ', 봄, '.'.
        let sentence = "나는\t \t봄\t.";
        let mut collected = Vec::new();

        segmenter.add_corpus_tsv_with_writer(sentence, |attrs, label| {
            collected.push((attrs, label));
        });

        assert_eq!(collected.len(), 4);

        // Per-position boundary labels: 는 is a continuation of 나는; the
        // space, 봄, and '.' each start a token.
        let labels: Vec<i8> = collected.iter().map(|(_, label)| *label).collect();
        assert_eq!(labels, vec![-1, 1, 1, 1]);

        // The space character must appear inside UW context features, proving
        // the training text preserved it.
        let has_space_feature = collected
            .iter()
            .any(|(attrs, _)| attrs.iter().any(|a| a.starts_with("UW") && a.ends_with(' ')));
        assert!(has_space_feature, "expected a UW feature whose value is the space character");
    }

    #[test]
    fn test_add_corpus_tsv_ignores_empty_tokens() {
        let segmenter = Segmenter::new(Language::Korean);
        let mut with_empty = Vec::new();
        segmenter.add_corpus_tsv_with_writer("나는\t\t봄", |attrs, label| {
            with_empty.push((attrs, label));
        });
        let mut without_empty = Vec::new();
        segmenter.add_corpus_tsv_with_writer("나는\t봄", |attrs, label| {
            without_empty.push((attrs, label));
        });
        // The empty token contributes no characters, so both corpora are
        // identical to the pipeline.
        assert_eq!(with_empty, without_empty);
    }

    #[test]
    fn test_add_corpus() {
        let mut segmenter = Segmenter::new(Language::Japanese);
        let sentence = "テスト です";
        segmenter.add_corpus(sentence);
        // Should not panic or add anything, just a smoke test
    }

    #[test]
    fn test_segment() {
        let sentence = "これはテストです。";

        let model_file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../models")
            .join("japanese.model");
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_path(&model_file).unwrap();

        let segmenter = Segmenter::with_learner(Language::Japanese, learner);

        let result = segmenter.segment(sentence);

        assert!(!result.is_empty());
        // "これはテストです。" segments into: "これ", "は", "テスト", "です", "。"
        // japanese.model predicts word boundaries after these positions.
        assert_eq!(result.len(), 5);
        assert_eq!(result[0], "これ");
        assert_eq!(result[1], "は");
        assert_eq!(result[2], "テスト");
        assert_eq!(result[3], "です");
        assert_eq!(result[4], "。");
    }

    #[test]
    fn test_add_sentence_empty() {
        let mut segmenter = Segmenter::new(Language::Japanese);
        segmenter.add_corpus("");
        // Should not panic or add anything
    }

    #[test]
    fn test_segment_empty_sentence() {
        let segmenter = Segmenter::new(Language::Japanese);
        let result = segmenter.segment("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_get_attributes() {
        let segmenter = Segmenter::new(Language::Japanese);

        let tags: Vec<&'static str> = vec!["U"; 7];

        let chars = vec![
            "B3", // index 0
            "B2", // index 1
            "B1", // index 2
            "あ", // index 3
            "い", // index 4
            "う", // index 5
            "E1", // index 6
        ];

        let types: Vec<&'static str> = vec!["O", "O", "O", "O", "I", "I", "O"];

        let attrs = segmenter.get_attributes(4, &tags, &chars, &types);
        assert!(attrs.contains("UW4:い"));
        assert!(attrs.contains("UC4:I"));
        assert!(attrs.contains("UP3:U"));
        // Language-specific WC features (Japanese includes them)
        assert!(attrs.contains("WC1:あI")); // w3 + c4
        assert!(attrs.contains("WC2:Oい")); // c3 + w4
        assert!(attrs.contains("WC3:あO")); // w3 + c3
        assert!(attrs.contains("WC4:いI")); // w4 + c4
        // Character trigrams (Japanese, English and Thai include them)
        assert!(attrs.contains("TW1:B2B1あ")); // w1 + w2 + w3
        assert!(attrs.contains("TW4:いうE1")); // w4 + w5 + w6
        // 38 base features (UP/BP/UW/BW/UC/BC/TC/UQ/BQ/TQ) + 4 WC + 4 TW features
        assert_eq!(attrs.len(), 46);
    }

    #[test]
    fn test_write_attributes_exact_strings_japanese() {
        // Pin test for issue #136: the exact attribute strings AND their
        // emission order are load-bearing. The strings are the model's feature
        // keys, and segment() sums f64 weights in emission order (float
        // addition is not associative), so neither may change. Every slot in
        // the fixture holds a distinct value so that any slot-mapping mistake
        // changes the output.
        let segmenter = Segmenter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];

        let mut attrs: Vec<String> = Vec::new();
        segmenter.collect_attributes(4, &tags, &chars, &types, &mut attrs);

        let expected = [
            "UP1:B",
            "UP2:O",
            "UP3:U",
            "BP1:BO",
            "BP2:OU",
            "UW1:B2",
            "UW2:B1",
            "UW3:あ",
            "UW4:い",
            "UW5:う",
            "UW6:E1",
            "BW1:B1あ",
            "BW2:あい",
            "BW3:いう",
            "UC1:P",
            "UC2:A",
            "UC3:N",
            "UC4:I",
            "UC5:H",
            "UC6:K",
            "BC1:AN",
            "BC2:NI",
            "BC3:IH",
            "TC1:PAN",
            "TC2:ANI",
            "TC3:NIH",
            "TC4:IHK",
            "UQ1:BP",
            "UQ2:OA",
            "UQ3:UN",
            "BQ1:OAN",
            "BQ2:ONI",
            "BQ3:UAN",
            "BQ4:UNI",
            "TQ1:OPAN",
            "TQ2:OANI",
            "TQ3:UPAN",
            "TQ4:UANI",
            "WC1:あI",
            "WC2:Nい",
            "WC3:あN",
            "WC4:いI",
            "TW1:B2B1あ",
            "TW2:B1あい",
            "TW3:あいう",
            "TW4:いうE1",
        ];
        assert_eq!(attrs, expected);
    }

    #[test]
    fn test_write_attributes_exact_strings_with_tw() {
        // A segmenter writes the strings of its own template set: with the
        // TW* templates in the set (#336), the strings of the set without
        // them are followed by the four character trigrams, sentinels
        // included: TW(k+1) reads context indices i-3+k..=i-1+k.
        let with_set = |templates| {
            Segmenter::with_learner_and_templates(
                Language::Japanese,
                templates,
                AdaBoost::default(),
            )
        };
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];

        let mut with_tw: Vec<String> = Vec::new();
        with_set(TemplateSet {
            wc: true,
            tw: true,
            qw: false,
            sy: false,
            sy_wide: false,
        })
        .collect_attributes(4, &tags, &chars, &types, &mut with_tw);
        let mut without_tw: Vec<String> = Vec::new();
        with_set(TemplateSet {
            wc: true,
            tw: false,
            qw: false,
            sy: false,
            sy_wide: false,
        })
        .collect_attributes(4, &tags, &chars, &types, &mut without_tw);

        let tw = ["TW1:B2B1あ", "TW2:B1あい", "TW3:あいう", "TW4:いうE1"];
        assert_eq!(with_tw[..without_tw.len()], without_tw[..]);
        assert_eq!(with_tw[without_tw.len()..], tw);
    }

    #[test]
    fn test_write_attributes_exact_strings_with_qw() {
        // With the QW* templates in the set (#343), the strings of the set
        // without them are followed by the three character 4-grams,
        // sentinels included: QW(k+1) reads context indices i-3+k..=i+k.
        // The same holds for a set with QW* but no TW* (as Korean would
        // have it), where the 4-grams follow the base templates.
        let with_set = |templates| {
            Segmenter::with_learner_and_templates(
                Language::Japanese,
                templates,
                AdaBoost::default(),
            )
        };
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];
        let qw = ["QW1:B2B1あい", "QW2:B1あいう", "QW3:あいうE1"];

        let pairs = [
            (
                TemplateSet::ALL,
                TemplateSet {
                    wc: true,
                    tw: true,
                    qw: false,
                    sy: false,
                    sy_wide: false,
                },
            ),
            (
                TemplateSet {
                    wc: false,
                    tw: false,
                    qw: true,
                    sy: false,
                    sy_wide: false,
                },
                TemplateSet {
                    wc: false,
                    tw: false,
                    qw: false,
                    sy: false,
                    sy_wide: false,
                },
            ),
        ];
        for (with, without) in pairs {
            let mut with_qw: Vec<String> = Vec::new();
            with_set(with).collect_attributes(4, &tags, &chars, &types, &mut with_qw);
            let mut without_qw: Vec<String> = Vec::new();
            with_set(without).collect_attributes(4, &tags, &chars, &types, &mut without_qw);
            assert_eq!(with_qw[..without_qw.len()], without_qw[..], "{with:?}");
            assert_eq!(with_qw[without_qw.len()..], qw, "{with:?}");
        }
    }

    #[test]
    fn test_write_attributes_exact_strings_korean() {
        // Korean counterpart of the pin test above: 38 features (no WC*), and
        // the two-character type codes SN/SF concatenate without separators.
        let segmenter = Segmenter::new(Language::Korean);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "한", "국", "어", "E1"];
        let types: Vec<&'static str> = vec!["O", "E", "SN", "SF", "J", "G", "H"];

        let mut attrs: Vec<String> = Vec::new();
        segmenter.collect_attributes(4, &tags, &chars, &types, &mut attrs);

        let expected = [
            "UP1:B",
            "UP2:O",
            "UP3:U",
            "BP1:BO",
            "BP2:OU",
            "UW1:B2",
            "UW2:B1",
            "UW3:한",
            "UW4:국",
            "UW5:어",
            "UW6:E1",
            "BW1:B1한",
            "BW2:한국",
            "BW3:국어",
            "UC1:E",
            "UC2:SN",
            "UC3:SF",
            "UC4:J",
            "UC5:G",
            "UC6:H",
            "BC1:SNSF",
            "BC2:SFJ",
            "BC3:JG",
            "TC1:ESNSF",
            "TC2:SNSFJ",
            "TC3:SFJG",
            "TC4:JGH",
            "UQ1:BE",
            "UQ2:OSN",
            "UQ3:USF",
            "BQ1:OSNSF",
            "BQ2:OSFJ",
            "BQ3:USNSF",
            "BQ4:USFJ",
            "TQ1:OESNSF",
            "TQ2:OSNSFJ",
            "TQ3:UESNSF",
            "TQ4:USNSFJ",
        ];
        assert_eq!(attrs, expected);
    }

    #[test]
    fn test_collect_attributes_reuses_buffer() {
        let segmenter = Segmenter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U"; 7];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "O", "O", "O", "I", "I", "O"];

        let mut buf: Vec<String> = Vec::new();
        segmenter.collect_attributes(4, &tags, &chars, &types, &mut buf);
        assert_eq!(buf.len(), 46);
        // The slice contents must match the HashSet variant.
        let set = segmenter.get_attributes(4, &tags, &chars, &types);
        for attr in &buf {
            assert!(set.contains(attr), "missing from set: {}", attr);
        }
        // A second collection reuses the buffer and yields the same result.
        segmenter.collect_attributes(4, &tags, &chars, &types, &mut buf);
        assert_eq!(buf.len(), 46);
    }

    #[test]
    #[should_panic]
    fn test_get_attributes_panics_index_too_low() {
        let segmenter = Segmenter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U"; 7];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O"; 7];
        // i=2 is out of valid range [3, chars.len()-3); should panic on chars[i-3]
        let _ = segmenter.get_attributes(2, &tags, &chars, &types);
    }

    #[test]
    #[should_panic]
    fn test_get_attributes_panics_index_too_high() {
        let segmenter = Segmenter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U"; 7];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O"; 7];
        // i=5 means i+2=7 which exceeds chars.len()=7; should panic on chars[i+2]
        let _ = segmenter.get_attributes(5, &tags, &chars, &types);
    }

    #[test]
    fn test_get_attributes_korean() {
        let segmenter = Segmenter::new(Language::Korean);

        let tags: Vec<&'static str> = vec!["U"; 7];

        let chars = vec![
            "B3", // index 0
            "B2", // index 1
            "B1", // index 2
            "한", // index 3
            "국", // index 4
            "어", // index 5
            "E1", // index 6
        ];

        let types: Vec<&'static str> = vec!["O", "O", "O", "SF", "SF", "SN", "O"];

        let attrs = segmenter.get_attributes(4, &tags, &chars, &types);
        assert!(attrs.contains("UW4:국"));
        assert!(attrs.contains("UC4:SF"));
        // Korean does NOT include WC features
        assert!(!attrs.contains("WC1:한SF"));
        assert!(!attrs.contains("WC2:SF국"));
        // 38 base features only (Korean does not include WC word-character features)
        assert_eq!(attrs.len(), 38);
    }

    // --- POS corpus pipeline tests ---

    #[test]
    fn test_add_corpus_with_pos_writer() {
        let segmenter = Segmenter::new(Language::Japanese);
        let corpus = "テスト/NOUN です/AUX";
        let mut collected = Vec::new();

        segmenter.add_corpus_with_pos_writer(corpus, |attrs, label| {
            collected.push((attrs, label));
        });

        // "テストです" has 5 characters; the POS pipeline emits every
        // position including the first one (i=3..8), producing 5 instances:
        // テ=B-NOUN, ス=O, ト=O, で=B-AUX, す=O.
        assert_eq!(collected.len(), 5);
        assert_eq!(collected[0].1, SegmentLabel::B(Upos::NOUN));

        let boundary_count = collected.iter().filter(|(_, l)| l.is_boundary()).count();
        assert_eq!(boundary_count, 2); // B-NOUN at "テ" and B-AUX at "で"

        // Check the B-AUX label
        let b_aux = collected.iter().find(|(_, l)| *l == SegmentLabel::B(Upos::AUX));
        assert!(b_aux.is_some());
    }

    #[test]
    fn test_add_corpus_tsv_with_pos_writer() {
        // Space-preserving POS corpus (issue #198): the literal-space token
        // becomes one B-labeled position of its own, and the space character
        // reaches the training text so neighbouring positions see it.
        let segmenter = Segmenter::new(Language::English);
        let corpus = "do/AUX\t \tit/PRON";
        let mut collected = Vec::new();

        segmenter.add_corpus_tsv_with_pos_writer(corpus, |attrs, label| {
            collected.push((attrs, label));
        });

        // "do it" has 5 characters, the space included: d=B-AUX, o=O,
        // " "=B-X, i=B-PRON, t=O.
        assert_eq!(collected.len(), 5);
        assert_eq!(collected[0].1, SegmentLabel::B(Upos::AUX));
        // The space token has no /POS suffix, so it is labeled B-X; the
        // two-stage extractor collapses every stage-1 label to B/O, making
        // the tag itself inert there.
        assert_eq!(collected[2].1, SegmentLabel::B(Upos::X));
        assert_eq!(collected[3].1, SegmentLabel::B(Upos::PRON));

        let boundary_count = collected.iter().filter(|(_, l)| l.is_boundary()).count();
        assert_eq!(boundary_count, 3); // "do", the space, and "it"

        // The space character must be visible in the feature context -- this
        // is the whole reason the TSV variant exists.
        assert!(
            collected.iter().any(|(attrs, _)| attrs.contains("UW4: ")),
            "the space character must reach the training features"
        );
    }

    #[test]
    fn test_pos_writer_emits_first_position() {
        // Regression test for #100: the POS pipeline must emit the first
        // character position (its label carries the first word's POS, which
        // segment_with_pos predicts at inference), while the AdaBoost
        // boundary pipeline keeps skipping it (the boundary label at the
        // first position is degenerate — always a word start).
        let segmenter = Segmenter::new(Language::Japanese);

        let mut pos_labels = Vec::new();
        segmenter.add_corpus_with_pos_writer("テスト/NOUN です/AUX", |_, label| {
            pos_labels.push(label);
        });
        assert_eq!(pos_labels.len(), 5);
        assert_eq!(pos_labels[0], SegmentLabel::B(Upos::NOUN));

        let mut boundary_instances = 0;
        segmenter.add_corpus_with_writer("テスト です", |_, _| {
            boundary_instances += 1;
        });
        assert_eq!(boundary_instances, 4); // AdaBoost path still starts at i=4
    }

    // --- Packed scoring path tests (#136) ---

    /// Sentences whose packed keys must round-trip: golden-style inputs plus
    /// sentinel-lookalike stress strings (real "B1"/"E2" substrings, mixed
    /// scripts, digits, ASCII).
    const STRESS_SENTENCES: [&str; 8] = [
        "B1テスト",
        "テB1あE2ト",
        "E1E2E3",
        "B1B2B3E1E2E3",
        "abc B1 123",
        "UOBそのタグ文字",
        "SNSF가나한글",
        "漢字とtestと123。",
    ];

    fn load_adaboost(model: &str) -> AdaBoost {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(model);
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_path(&path).unwrap();
        learner
    }

    /// The reference reads its input as given, while `segment` scores the
    /// NFC form (#359), so the reference gets the NFC form and the tokens of
    /// `segment`, which slice the input, are compared in NFC. (None of the
    /// sentences has a Vietnamese tone mark that `segment` would move.)
    fn assert_segment_matches_reference(segmenter: &Segmenter, sentences: &[&str]) {
        for sentence in sentences {
            let tokens: Vec<String> =
                segmenter.segment(sentence).iter().map(|t| t.nfc().collect()).collect();
            let nfc: String = sentence.nfc().collect();
            assert_eq!(
                tokens,
                segmenter.segment_reference(&nfc),
                "packed segment() diverged from the string-keyed reference for {sentence:?}"
            );
        }
    }

    #[test]
    fn test_segment_differential_japanese_models() {
        let sentences = [
            "これはテストです。",
            "私の猫は可愛い。",
            "東京都に住んでいます。",
            "字",
            "こんにちは",
            "価格は1000円です。",
            "RustでNLPを実装する。",
        ];
        // japanese.model exercises the WC merged rows and the TW triples;
        // its WC-free and TW-free copies exercise the skip of an empty WC
        // or TW table.
        let full = Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        assert!(full.with_packed(|p| !p.wc.is_empty() && !p.tw.is_empty()));
        let without_wc = Segmenter::with_learner(
            Language::Japanese,
            load_adaboost_without("japanese.model", crate::packed_model::WC_IDS),
        );
        assert!(
            without_wc.with_packed(|p| p.wc.is_empty() && !p.tw.is_empty()),
            "WC features must be filtered out"
        );
        let without_tw = Segmenter::with_learner(
            Language::Japanese,
            load_adaboost_without("japanese.model", crate::packed_model::TW_IDS),
        );
        assert!(
            without_tw.with_packed(|p| !p.wc.is_empty() && p.tw.is_empty()),
            "TW features must be filtered out"
        );
        for segmenter in [&full, &without_wc, &without_tw] {
            assert_segment_matches_reference(segmenter, &sentences);
            assert_segment_matches_reference(segmenter, &STRESS_SENTENCES);
        }
    }

    #[test]
    fn test_segment_differential_chinese_model() {
        let sentences =
            ["这是一个测试。", "我喜欢吃中国菜。", "他在北京工作。", "好", "2024年的春天。"];
        let segmenter = Segmenter::with_learner(Language::Chinese, load_adaboost("chinese.model"));
        assert!(segmenter.with_packed(|p| !p.wc.is_empty() && p.tw.is_empty()));
        assert_segment_matches_reference(&segmenter, &sentences);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    #[test]
    fn test_segment_differential_korean_model() {
        let sentences =
            ["이것은 테스트입니다.", "나는 고양이를 좋아한다.", "한국어 형태소 분석기.", "글"];
        let segmenter = Segmenter::with_learner(Language::Korean, load_adaboost("korean.model"));
        assert_segment_matches_reference(&segmenter, &sentences);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    #[test]
    fn test_segment_differential_english_model() {
        let sentences = [
            "This is a test.",
            "I don't know.",
            "Google's search engine.",
            "The price is $1,000.",
            "word",
        ];
        // english.model is tag-free and has TW rows (issue #336).
        let segmenter = Segmenter::with_learner(Language::English, load_adaboost("english.model"));
        assert!(segmenter.with_packed(|p| !p.has_tag_features && !p.tw.is_empty()));
        assert_segment_matches_reference(&segmenter, &sentences);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Thai sentences for the packed-path tests: spaces between phrases,
    /// paiyannoi and maiyamok, Thai and ASCII digits, Latin text and a
    /// single character.
    const THAI_SENTENCES: [&str; 6] = [
        "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น",
        "กรุงเทพฯ เป็นเมืองหลวงของประเทศไทย",
        "เด็กๆ เล่นกันอยู่ในสนาม",
        "ราคา 1,000 บาท หรือ ๑๐๐๐ บาท",
        "ภาษาไทยกับ English",
        "ก",
    ];

    #[test]
    fn test_segment_differential_thai_model() {
        // thai.model keeps the tag features, so this exercises the tagged
        // path with multi-byte Thai characters and literal space tokens,
        // with TW and QW rows and without WC rows (Thai uses the 38 base
        // templates, TW and QW).
        let segmenter = Segmenter::with_learner(Language::Thai, load_adaboost("thai.model"));
        assert!(segmenter.with_packed(|p| {
            p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && !p.qw.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &THAI_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Classical Chinese sentences for the packed-path tests: unpunctuated
    /// text as in UD Classical_Chinese-Kyoto (the second with a word the
    /// model joins), punctuated text, an ideograph above the BMP (a 4-byte
    /// character of type "O"), Latin text with spaces and a single
    /// character.
    const CLASSICAL_CHINESE_SENTENCES: [&str; 6] = [
        "學而時習之不亦說乎",
        "子曰君子不器學而不思則罔",
        "天下皆知美之爲美，斯惡已。",
        "其\u{2365C}也",
        "史記 Shiji 一百三十卷",
        "仁",
    ];

    #[test]
    fn test_segment_differential_classical_chinese_model() {
        // classical_chinese.model is tag-free and has the base templates
        // only (#334), so this exercises the pointwise path with no WC, TW
        // or QW rows.
        let segmenter = Segmenter::with_learner(
            Language::ClassicalChinese,
            load_adaboost("classical_chinese.model"),
        );
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features && p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &CLASSICAL_CHINESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Cantonese sentences for the packed-path tests (#382): Cantonese
    /// function words, one of them in CJK Extension A (㗎), Chinese's
    /// function words (的, 了), which are "C" here, an ideograph above the
    /// BMP (a 4-byte character of type "O"), Latin text with spaces, digits
    /// and a single character.
    const CANTONESE_SENTENCES: [&str; 7] = [
        "佢唔係我嘅朋友。",
        "你食咗飯未呀？",
        "呢個係咪你㗎？",
        "我的書了",
        "佢\u{20FEA}咗一聲",
        "立法會 LegCo 2024年會議",
        "嘅",
    ];

    #[test]
    fn test_segment_differential_cantonese_model() {
        // cantonese.model is tag-free with WC rows and no TW or QW rows
        // (#382), so this exercises the pointwise path with the merged
        // char/type rows.
        let segmenter =
            Segmenter::with_learner(Language::Cantonese, load_adaboost("cantonese.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features && !p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &CANTONESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Spanish sentences for the packed-path tests (#474): pronouns written
    /// together with their verb, inverted marks, guillemets, a raya, the
    /// no-break spaces of typeset text, a run of two spaces, a tab, spaces
    /// at both ends and a single character.
    const SPANISH_SENTENCES: [&str; 8] = [
        "Voy a comprarlo mañana.",
        "Está situándose al lado del árbol.",
        "«¿Vienes?», preguntó Ana.",
        "—¡Claro que sí! —respondió él.",
        "El 40\u{00A0}% de los 10\u{202F}000 vecinos",
        "dos  espacios\ty tabulador",
        " AÑO 2010 ",
        "y",
    ];

    #[test]
    fn test_segment_differential_spanish_model() {
        // spanish.model is tag-free with TW rows and no WC or QW rows
        // (#474): the pointwise path with the type triples, on multi-byte
        // Latin letters.
        let segmenter = Segmenter::with_learner(Language::Spanish, load_adaboost("spanish.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &SPANISH_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Portuguese sentences for the packed-path tests (#465): pronouns after
    /// a hyphen, a verb with one inside, guillemets, a dash, an ordinal, a
    /// title and two sentences, a run of two spaces, a tab, spaces at both
    /// ends and a single character.
    const PORTUGUESE_SENTENCES: [&str; 8] = [
        "Vou ao mercado comprá-lo amanhã.",
        "Far-se-á uma reunião na sexta-feira.",
        "—Não, disse-lhe ele: «já».",
        "O 1º artigo prevê 40\u{00A0}% dos R$ 10.000,00.",
        "O Sr. Silva chegou. Ele trouxe os livros.",
        "dois  espaços\te tabulação",
        " AÇÃO 2010 ",
        "é",
    ];

    #[test]
    fn test_segment_differential_portuguese_model() {
        // portuguese.model is tag-free with TW rows and no WC or QW rows
        // (#465): the pointwise path with the type triples, on multi-byte
        // Latin letters.
        let segmenter =
            Segmenter::with_learner(Language::Portuguese, load_adaboost("portuguese.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &PORTUGUESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Lao sentences for the packed-path tests (#388): Lao written without
    /// spaces between words, with spaces between phrases, ko la (ໆ), Lao
    /// and ASCII digits, the two spellings of the vowel am (U+0EB3, and
    /// U+0ECD U+0EB2), a run of two spaces, a tab and a no-break space,
    /// spaces at both ends, Latin text and a single character.
    const LAO_SENTENCES: [&str; 9] = [
        "ພວກເຮົາໄປໂຮງຮຽນ",
        "ສາທາລະນະລັດ ປະຊາທິປະໄຕ ປະຊາຊົນລາວ",
        "ເດັກໆ ຫຼິ້ນຢູ່ສະໜາມ",
        "ກົດໝາຍອາຍາ ມາດຕາ ໑໒ ແລະ 13",
        "ກຳລັງ ແລະ ກໍາລັງ",
        "ສອງ  ຍະຫວ່າງ\tແທັບ\u{00A0}NBSP",
        " ສະບາຍດີ ",
        "ພາສາລາວ ກັບ English",
        "ກ",
    ];

    /// Returns the words of `segmenter`'s output that start or end with
    /// whitespace without being whitespace only. Where the two gaps of a
    /// space are decided together (#333, #388), a space is a word of its
    /// own or inside a word, so there are none.
    fn half_attached_spaces(segmenter: &Segmenter, sentence: &str) -> Vec<String> {
        segmenter
            .segment(sentence)
            .into_iter()
            .filter(|w| {
                let ends = w.starts_with(char::is_whitespace) || w.ends_with(char::is_whitespace);
                ends && !w.chars().all(char::is_whitespace)
            })
            .collect()
    }

    #[test]
    fn test_segment_differential_lao_models() {
        // lao.model is tag-free with TW and QW rows and no WC or SY rows,
        // and Lao decides the two gaps of a space together (#388): the
        // pointwise path with the joint decision of a space and without
        // syllable features. lao_pos.model's stage 1 has the tag features:
        // the tagged path, with TW and QW and no joint decision.
        let segmenter = Segmenter::with_learner(Language::Lao, load_adaboost("lao.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features
                && p.wc.is_empty()
                && !p.tw.is_empty()
                && !p.qw.is_empty()
                && p.sy.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &LAO_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &LAO_SENTENCES);
        let segmenter =
            Segmenter::with_two_stage_learner(Language::Lao, load_two_stage("lao_pos.model"));
        assert!(segmenter.with_packed(|p| p.has_tag_features && p.sy.is_empty()));
        assert_segment_matches_reference(&segmenter, &LAO_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &LAO_SENTENCES);
    }

    #[test]
    fn test_segment_differential_lao_bench_corpus() {
        // The packed path (tie_spaces) and the string-keyed reference agree
        // on every line of the Lao bench corpus, and lao.model never
        // attaches a space to one side only (#388).
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/kotmai_aya.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.len() > 600, "Lao corpus unexpectedly small: {}", lines.len());
        let segmenter = Segmenter::with_learner(Language::Lao, load_adaboost("lao.model"));
        let diverged = lines
            .iter()
            .filter(|line| segmenter.segment(line) != segmenter.segment_reference(line))
            .count();
        assert_eq!(diverged, 0, "{diverged} of {} lines diverged", lines.len());
        let half: Vec<String> = lines
            .iter()
            .chain(&LAO_SENTENCES)
            .flat_map(|line| half_attached_spaces(&segmenter, line))
            .collect();
        assert!(half.is_empty(), "{half:?}");
    }

    /// Classical Tibetan sentences for the packed-path tests (#416): shads
    /// followed by a space, a clitic that joins the syllable before it, a
    /// head mark, digits, tshegs and spaces at the edges and in runs, a
    /// space after a tsheg, the tsheg that does not break (U+0F0C), a word
    /// in Latin letters, a syllable without a tsheg and a 4-byte character.
    const CLASSICAL_TIBETAN_SENTENCES: [&str; 10] = [
        "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།",
        "སངས་རྒྱས་དང་བྱང་ཆུབ་སེམས་དཔའ་ཐམས་ཅད་ལ་ཕྱག་འཚལ་ལོ། །",
        "༄༅། །ལོ་ ༡༢ ལ་སོང་།",
        "་་ང་ ་ས་",
        " བླ་མས་  གསུངས་པ། ",
        "བདག་\u{0F0C}གིས\u{0F0C}ཐོས་",
        "Tibet་བོད་ཡུལ།",
        "བོད",
        "བོད་\u{20027}་ཡུལ་",
        "་",
    ];

    #[test]
    fn test_segment_differential_classical_tibetan_models() {
        // classical_tibetan.model is tag-free with TW and the syllable
        // features of both groups (#416): the pointwise path with those of
        // two syllables on each side of a tsheg. classical_tibetan_pos.model
        // has them in stage 1 next to the tag features: the tagged path.
        let language = Language::ClassicalTibetan;
        let segmenter = Segmenter::with_learner(language, load_adaboost("classical_tibetan.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features
                && p.wc.is_empty()
                && !p.tw.is_empty()
                && p.qw.is_empty()
                && !p.sy.is_empty()
                && p.sy_wide
        }));
        assert_segment_matches_reference(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
        let segmenter = Segmenter::with_two_stage_learner(
            language,
            load_two_stage("classical_tibetan_pos.model"),
        );
        assert!(segmenter.with_packed(|p| p.has_tag_features && p.sy_wide));
        assert_segment_matches_reference(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
    }

    #[test]
    fn test_segment_differential_classical_tibetan_bench_corpus() {
        // The packed path (SentenceUnits) and the string-keyed reference
        // (units_around_gap) agree on the Classical Tibetan bench corpus,
        // whose lines are whole sides of a folio.
        let text = bundled::corpus_text(Language::ClassicalTibetan);
        let lines: Vec<&str> = text.lines().take(40).collect();
        assert_eq!(lines.len(), 40);
        let segmenter = Segmenter::with_learner(
            Language::ClassicalTibetan,
            load_adaboost("classical_tibetan.model"),
        );
        let diverged = lines
            .iter()
            .filter(|line| segmenter.segment(line) != segmenter.segment_reference(line))
            .count();
        assert_eq!(diverged, 0, "{diverged} of {} lines diverged", lines.len());
    }

    /// Vietnamese sentences for the packed-path tests (#333): syllables
    /// separated by single spaces, punctuation attached and spaced, an
    /// uppercase headline, brackets, a run of two spaces, a tab and a
    /// no-break space, spaces at both ends, decomposed diacritics, a 4-byte
    /// character, quotes and a single syllable.
    const VIETNAMESE_SENTENCES: [&str; 11] = [
        "Hôm nay trời đẹp quá.",
        "Tôi là sinh viên trường Đại học Bách khoa Hà Nội .",
        "HÀ NỘI, ngày 2 tháng 9 năm 1945",
        "Công trình ( TP. HCM ) vừa xây dựng",
        "hai  khoảng trắng\tvà\u{00A0}NBSP",
        " Việt Nam ",
        "Vie\u{0302}\u{0323}t Nam",
        "chữ \u{20027} Nôm",
        "\"Xin chào\" , anh ấy nói",
        "ừ",
        "Hà Nội",
    ];

    #[test]
    fn test_segment_differential_vietnamese_models() {
        // vietnamese.model is tag-free with the base templates and SY
        // (#333): the pointwise path with syllable features and the joint
        // decision of a space. vietnamese_pos.model's stage 1 has the tag
        // features and SY: the tagged path, with SY and no joint decision.
        let segmenter =
            Segmenter::with_learner(Language::Vietnamese, load_adaboost("vietnamese.model"));
        assert!(segmenter.with_packed(|p| {
            !p.has_tag_features
                && p.wc.is_empty()
                && p.tw.is_empty()
                && p.qw.is_empty()
                && !p.sy.is_empty()
        }));
        assert_segment_matches_reference(&segmenter, &VIETNAMESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &VIETNAMESE_SENTENCES);
        let segmenter = Segmenter::with_two_stage_learner(
            Language::Vietnamese,
            load_two_stage("vietnamese_pos.model"),
        );
        assert!(segmenter.with_packed(|p| p.has_tag_features && !p.sy.is_empty()));
        assert_segment_matches_reference(&segmenter, &VIETNAMESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &VIETNAMESE_SENTENCES);
    }

    #[test]
    fn test_segment_differential_vietnamese_bench_corpus() {
        // The packed path (SentenceUnits, tie_spaces) and the string-keyed
        // reference (units_around_gap, margins) agree on every line of
        // the Vietnamese bench corpus.
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/viet_nam_phong_tuc.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.len() > 400, "Vietnamese corpus unexpectedly small: {}", lines.len());
        let segmenter =
            Segmenter::with_learner(Language::Vietnamese, load_adaboost("vietnamese.model"));
        let diverged = lines
            .iter()
            .filter(|line| segmenter.segment(line) != segmenter.segment_reference(line))
            .count();
        assert_eq!(diverged, 0, "{diverged} of {} lines diverged", lines.len());
    }

    /// Bias −1: every decision is O. A space adds +2 to the gap before it
    /// ("W" at the decided character, `UC4`) and −2 to the gap after it
    /// ("W" before it, `UC3`): margins +1 and −3, whose sum −2 joins.
    const SPACE_PAIR_JOINS: &str = "UC4:W\t2.0\nUC3:W\t-2.0\n-1.0\n";
    /// The same with +4 before a space: margins +3 and −3, whose sum 0 is
    /// a boundary.
    const SPACE_PAIR_SPLITS: &str = "UC4:W\t4.0\nUC3:W\t-2.0\n-1.0\n";

    #[test]
    fn test_vietnamese_decides_a_space_once() {
        // #333: Vietnamese decides the two gaps of a single space by the
        // sum of their margins; English, with the same weights, decides
        // each gap alone and can glue the space to one of the words.
        let english = synthetic_segmenter(Language::English, SPACE_PAIR_JOINS);
        assert_eq!(segment_checked(&english, "ab cd"), vec!["ab", " cd"]);
        let vietnamese = synthetic_segmenter(Language::Vietnamese, SPACE_PAIR_JOINS);
        assert_eq!(segment_checked(&vietnamese, "ab cd"), vec!["ab cd"]);
        assert_segment_matches_reference(&vietnamese, &["ab cd", "ab cd ef"]);

        let english = synthetic_segmenter(Language::English, SPACE_PAIR_SPLITS);
        assert_eq!(segment_checked(&english, "ab cd"), vec!["ab", " cd"]);
        let vietnamese = synthetic_segmenter(Language::Vietnamese, SPACE_PAIR_SPLITS);
        assert_eq!(segment_checked(&vietnamese, "ab cd"), vec!["ab", " ", "cd"]);
        assert_segment_matches_reference(&vietnamese, &["ab cd", "ab cd ef"]);
    }

    #[test]
    fn test_vietnamese_spaces_at_the_edges_and_in_runs_are_tokens() {
        // A space at either end of the sentence, and every space of a run
        // of two or more, is a token of its own, whatever the margins; a
        // tab or a no-break space between two characters pairs like a
        // space ("W").
        let segmenter = synthetic_segmenter(Language::Vietnamese, JOIN_ALL);
        let cases: [(&str, Vec<&str>); 6] = [
            ("ab cd", vec!["ab cd"]),
            (" ab", vec![" ", "ab"]),
            ("ab ", vec!["ab", " "]),
            ("ab  cd", vec!["ab", " ", " ", "cd"]),
            ("ab\tcd", vec!["ab\tcd"]),
            ("ab\u{00A0}cd", vec!["ab\u{00A0}cd"]),
        ];
        for (sentence, expected) in cases {
            assert_eq!(segment_checked(&segmenter, sentence), expected, "{sentence:?}");
            assert_segment_matches_reference(&segmenter, &[sentence]);
        }
        // English keeps every gap to the model.
        let english = synthetic_segmenter(Language::English, JOIN_ALL);
        assert_eq!(segment_checked(&english, " ab  cd "), vec![" ab  cd "]);
    }

    #[test]
    fn test_vietnamese_tag_dependent_model_forces_only_edges_and_runs() {
        // With tag features, each decision depends on the previous ones, so
        // the two gaps of a single space are decided one by one, as in
        // English with the same weights; a space at the edge of the
        // sentence or in a run of spaces is still a token of its own.
        let english = synthetic_segmenter(Language::English, AFTER_B_JOINS);
        let vietnamese = synthetic_segmenter(Language::Vietnamese, AFTER_B_JOINS);
        for sentence in ["ab cd", "a b c d e"] {
            assert_eq!(
                segment_checked(&vietnamese, sentence),
                segment_checked(&english, sentence),
                "{sentence:?}"
            );
        }
        assert_eq!(segment_checked(&vietnamese, "ab cd"), vec!["a", "b ", "cd"]);
        assert_eq!(segment_checked(&english, "ab "), vec!["a", "b "]);
        assert_eq!(segment_checked(&vietnamese, "ab "), vec!["a", "b", " "]);
        assert_eq!(segment_checked(&english, "ab  cd"), vec!["a", "b ", " c", "d"]);
        assert_eq!(segment_checked(&vietnamese, "ab  cd"), vec!["a", "b", " ", " ", "cd"]);
        assert_segment_matches_reference(
            &vietnamese,
            &["ab cd", "a b c d e", "ab ", " ab", "ab  cd", " a  b "],
        );
    }

    #[test]
    fn test_vietnamese_user_dictionary_wins_over_space_boundaries() {
        // A user-dictionary word across a run of spaces keeps its
        // decisions: the boundaries at the edges and in runs of spaces only
        // fill the gaps the dictionary leaves free, on both kinds of model.
        // The word starts and ends next to punctuation, at unit boundaries
        // (#357), and away from single spaces, which a tag-dependent model
        // decides gap by gap.
        for (model, expected) in [
            (JOIN_ALL, vec!["a.", "b  c", ".d"]),
            (AFTER_B_JOINS, vec!["a", ".", "b  c", ".d"]),
        ] {
            let segmenter = synthetic_segmenter(Language::Vietnamese, model)
                .with_user_dictionary(dictionary(&["b  c"], None));
            assert_eq!(segment_checked(&segmenter, "a.b  c.d"), expected, "{model:?}");
        }
    }

    #[test]
    fn test_vietnamese_user_dictionary_decides_a_space_once() {
        // A word that ends or starts at a tied space forces a boundary on
        // one gap of the space; the other gap follows, so the space stays a
        // token of its own instead of joining the neighboring word.
        let with = |model: &str, words: &[&str]| {
            synthetic_segmenter(Language::Vietnamese, model)
                .with_user_dictionary(dictionary(words, None))
        };
        assert_eq!(segment_checked(&with(JOIN_ALL, &["cd"]), "ab cd"), vec!["ab", " ", "cd"]);
        assert_eq!(segment_checked(&with(JOIN_ALL, &["ab"]), "ab cd"), vec!["ab", " ", "cd"]);
        // A word with a space inside joins both of its gaps.
        assert_eq!(segment_checked(&with(SPLIT_ALL, &["ab cd"]), "ab cd"), vec!["ab cd"]);
        assert_eq!(
            segment_checked(&with(SPLIT_ALL, &["ab cd"]), "x ab cd"),
            vec!["x", " ", "ab cd"]
        );
    }

    #[test]
    fn test_write_attributes_syllable_strings_vietnamese() {
        // #333: at the gaps on both sides of a space, the Vietnamese
        // attributes end with SY1..SY3 of the syllables around it,
        // lowercased; elsewhere they have none. English never writes them.
        let segmenter = Segmenter::new(Language::Vietnamese);
        let (chars, types) = segmenter.sentence_context("Hôm Nay trời");
        let tags = vec!["U"; chars.len()];
        let mut attrs = Vec::new();
        let expected = ["SY1:hôm", "SY2:nay", "SY3:hôm nay"];
        for i in [6, 7] {
            segmenter.collect_attributes(i, &tags, &chars, &types, &mut attrs);
            assert_eq!(attrs[attrs.len() - 3..], expected, "position {i}");
        }
        for i in [4, 5, 8, 9] {
            segmenter.collect_attributes(i, &tags, &chars, &types, &mut attrs);
            assert!(!attrs.iter().any(|a| a.starts_with("SY")), "position {i}: {attrs:?}");
        }
        let english = Segmenter::new(Language::English);
        english.collect_attributes(6, &tags, &chars, &types, &mut attrs);
        assert!(!attrs.iter().any(|a| a.starts_with("SY")), "{attrs:?}");
    }

    #[test]
    fn test_write_attributes_syllable_strings_classical_tibetan() {
        // #416: at the gap after a tsheg, the attributes end with SY1..SY7
        // of the two syllables on each side; elsewhere they have none.
        let segmenter = Segmenter::new(Language::ClassicalTibetan);
        let (chars, types) = segmenter.sentence_context("ང་ཁ་ས་ཀ།");
        let tags = vec!["U"; chars.len()];
        let mut attrs = Vec::new();
        segmenter.collect_attributes(7, &tags, &chars, &types, &mut attrs);
        let expected = ["SY1:ཁ", "SY2:ས", "SY3:ཁ ས", "SY4:ང", "SY5:ཀ", "SY6:ང ཁ", "SY7:ས ཀ"];
        assert_eq!(attrs[attrs.len() - 7..], expected);
        for i in [4, 6, 8, 10] {
            segmenter.collect_attributes(i, &tags, &chars, &types, &mut attrs);
            assert!(!attrs.iter().any(|a| a.starts_with("SY")), "position {i}: {attrs:?}");
        }
    }

    #[test]
    fn test_classical_tibetan_syllable_features_decide_after_a_tsheg() {
        // #416: one weight on each syllable template, over a bias that joins
        // every gap. The template decides at the gap after the tsheg between
        // its syllables, in the packed scorer and in the reference.
        let text = "ང་ཁ་ས་ཀ་";
        for feature in ["SY1:ཁ", "SY2:ས", "SY3:ཁ ས", "SY4:ང", "SY5:ཀ", "SY6:ང ཁ", "SY7:ས ཀ"]
        {
            let version = if feature < "SY4" { "v4" } else { "v5" };
            let model = format!("litsea-segmentation {version}\n{feature}\t2.0\n-1.0\n");
            let segmenter = synthetic_segmenter(Language::ClassicalTibetan, &model);
            assert_eq!(segment_checked(&segmenter, text), ["ང་ཁ་", "ས་ཀ་"], "{feature}");
            assert_segment_matches_reference(&segmenter, &[text]);
        }
    }

    #[test]
    fn test_bundled_models_parse_in_their_template_sets() {
        // #336: every feature of a bundled segmentation model, and of a
        // bundled POS model's stage 1, parses for a template of its
        // language's set. A model trained with templates the language does
        // not use (an experiment's build, say) would otherwise lose those
        // weights at load without an error. #349: every `*.model` in
        // `models/` is checked, with its language taken from its file name,
        // so a new language's models need no case here; a file whose name
        // is not a language fails. A syllable feature (#333) is kept by
        // string when the set has its group, as `PackedModel::build` does.
        fn unparsed_features(language: Language, learner: &AdaBoost) -> Vec<String> {
            let set = language.templates();
            let mut keys = Vec::new();
            let mut unparsed = Vec::new();
            for (feature, _) in learner.feature_weights() {
                if crate::syllable::syllable_feature_group(feature)
                    .is_some_and(|group| set.contains_group(group))
                {
                    continue;
                }
                keys.clear();
                crate::packed_model::parse_feature_keys(language, set, feature, &mut keys);
                if keys.is_empty() {
                    unparsed.push(feature.to_string());
                }
            }
            unparsed
        }

        // Every failure is collected, so one run names every wrong model.
        let mut wrong = Vec::new();
        for bundled in &bundled::models() {
            let (language, name, path) = (bundled.language, &bundled.name, bundled.path());
            let unparsed = if bundled.pos {
                let mut learner = TwoStageLearner::new();
                learner
                    .load_model_from_path(&path)
                    .map(|()| unparsed_features(language, learner.stage1()))
            } else {
                let mut learner = AdaBoost::new(0.01, 100);
                learner
                    .load_model_from_path(&path)
                    .map(|()| unparsed_features(language, &learner))
            };
            match unparsed {
                Err(e) => wrong.push(format!("{name}: does not load: {e}")),
                Ok(unparsed) if !unparsed.is_empty() => wrong.push(format!(
                    "{name}: {} features parse for no {language} template, e.g. {:?}",
                    unparsed.len(),
                    &unparsed[..unparsed.len().min(5)]
                )),
                Ok(_) => {}
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn test_bundled_models_declare_the_version_their_features_need() {
        // #347: every bundled model declares exactly the format version its
        // non-zero features need, in the lines the writers would write for
        // it. Declaring less fails at load. Declaring more, or a `v1` line
        // (which the writers never write), loads, but then engines that read
        // only older versions refuse a model they could read: litsea 0.16.0
        // refuses any version line. Every `*.model` in `models/` is checked,
        // so a new language's models need no case here.

        // The version line that a segmentation model, or the `[stage1]`
        // section of a two-stage model, starts with: none below version 2.
        let expected_line =
            |version: u32| (version > 1).then(|| format!("litsea-segmentation v{version}"));
        // The version line a model or section starts with, if any.
        let declared_line = |first: Option<&str>| {
            first.filter(|line| line.starts_with("litsea-segmentation")).map(str::to_string)
        };

        // Every mismatch is collected, so one run names every wrong model.
        let mut wrong = Vec::new();
        for bundled in &bundled::models() {
            let (name, path) = (&bundled.name, bundled.path());
            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            if bundled.pos {
                let mut learner = TwoStageLearner::new();
                if let Err(e) = learner.load_model_from_path(&path) {
                    wrong.push(format!("{name}: does not load: {e}"));
                    continue;
                }
                let needed = learner.stage1().required_format_version();
                let magic = format!("litsea-two-stage v{needed}");
                if lines.first() != Some(&magic.as_str()) {
                    wrong.push(format!(
                        "{name}: magic line {:?}, expected {magic:?}",
                        lines.first()
                    ));
                }
                let stage1_first = lines
                    .iter()
                    .position(|line| *line == "[stage1]")
                    .and_then(|i| lines.get(i + 1).copied());
                let declared = declared_line(stage1_first);
                if declared != expected_line(needed) {
                    wrong.push(format!(
                        "{name}: [stage1] version line {declared:?}, expected {:?}",
                        expected_line(needed)
                    ));
                }
            } else {
                let mut learner = AdaBoost::new(0.01, 100);
                if let Err(e) = learner.load_model_from_path(&path) {
                    wrong.push(format!("{name}: does not load: {e}"));
                    continue;
                }
                let needed = learner.required_format_version();
                let declared = declared_line(lines.first().copied());
                if declared != expected_line(needed) {
                    wrong.push(format!(
                        "{name}: version line {declared:?}, expected {:?}",
                        expected_line(needed)
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn test_segment_differential_bocchan_corpus() {
        // Broad-coverage differential run over real text: the first 100
        // non-empty lines of bocchan.txt against japanese.model.
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(100).collect();
        assert!(!lines.is_empty());
        let segmenter =
            Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        assert_segment_matches_reference(&segmenter, &lines);
    }

    /// Reconstructs tokens from `segment_into`'s byte ranges and asserts
    /// they match `segment()`'s output, and that the ranges tile the input
    /// exactly: first start 0, each start equal to the previous end, last
    /// end equal to the sentence length.
    fn assert_segment_into_matches(segmenter: &Segmenter, sentences: &[&str]) {
        let mut buf = SegmentBuffer::new();
        for sentence in sentences {
            let ranges = segmenter.segment_into(sentence, &mut buf);
            let mut cursor = 0usize;
            for &(start, end) in ranges {
                assert_eq!(start, cursor, "ranges do not tile {sentence:?}: {ranges:?}");
                assert!(start < end, "empty or reversed range in {sentence:?}: {ranges:?}");
                cursor = end;
            }
            assert_eq!(cursor, sentence.len(), "ranges do not cover {sentence:?}: {ranges:?}");
            let tokens: Vec<String> =
                ranges.iter().map(|&(s, e)| sentence[s..e].to_string()).collect();
            assert_eq!(
                tokens,
                segmenter.segment(sentence),
                "segment_into diverged from segment on {sentence:?}"
            );
        }
    }

    #[test]
    fn test_segment_into_tiles_and_matches_segment() {
        let sentences = [
            "これはテストです。",
            "私の猫は可愛い。",
            "東京都に住んでいます。",
            "字",
            "こんにちは",
            "価格は1000円です。",
            "RustでNLPを実装する。",
        ];
        // Tagged path, with and without the WC merged rows and the TW
        // triples.
        for learner in [
            load_adaboost("japanese.model"),
            load_adaboost_without("japanese.model", crate::packed_model::WC_IDS),
            load_adaboost_without("japanese.model", crate::packed_model::TW_IDS),
        ] {
            let segmenter = Segmenter::with_learner(Language::Japanese, learner);
            assert_segment_into_matches(&segmenter, &sentences);
            assert_segment_into_matches(&segmenter, &STRESS_SENTENCES);
        }
        // Tagged path without WC rows: thai.model, with multi-byte Thai
        // characters and literal space tokens.
        let segmenter = Segmenter::with_learner(Language::Thai, load_adaboost("thai.model"));
        assert_segment_into_matches(&segmenter, &THAI_SENTENCES);
        // Pointwise fast path (#183): korean.model is tag-free, and its
        // corpus contains multi-byte Hangul plus literal space tokens.
        let segmenter = Segmenter::with_learner(Language::Korean, load_adaboost("korean.model"));
        assert_segment_into_matches(
            &segmenter,
            &["이것은 테스트입니다.", "나는 고양이를 좋아한다.", "글", "2024년 봄."],
        );
        // Pointwise fast path: english.model is tag-free too, with literal
        // space tokens and ASCII text.
        let segmenter = Segmenter::with_learner(Language::English, load_adaboost("english.model"));
        assert_segment_into_matches(
            &segmenter,
            &["This is a test.", "I don't know.", "Google's search engine.", "word"],
        );
        // Pointwise fast path with the base templates only:
        // classical_chinese.model, with a 4-byte character.
        let segmenter = Segmenter::with_learner(
            Language::ClassicalChinese,
            load_adaboost("classical_chinese.model"),
        );
        assert_segment_into_matches(&segmenter, &CLASSICAL_CHINESE_SENTENCES);
        // Pointwise fast path with WC rows: cantonese.model.
        let segmenter =
            Segmenter::with_learner(Language::Cantonese, load_adaboost("cantonese.model"));
        assert_segment_into_matches(&segmenter, &CANTONESE_SENTENCES);
        // Pointwise fast path with TW and QW rows and the joint decision of
        // a space: lao.model.
        let segmenter = Segmenter::with_learner(Language::Lao, load_adaboost("lao.model"));
        assert_segment_into_matches(&segmenter, &LAO_SENTENCES);
        // Pointwise fast path with TW rows alone: spanish.model.
        let segmenter = Segmenter::with_learner(Language::Spanish, load_adaboost("spanish.model"));
        assert_segment_into_matches(&segmenter, &SPANISH_SENTENCES);
        // The same with portuguese.model.
        let segmenter =
            Segmenter::with_learner(Language::Portuguese, load_adaboost("portuguese.model"));
        assert_segment_into_matches(&segmenter, &PORTUGUESE_SENTENCES);
        // Empty input yields an empty range slice.
        let mut buf = SegmentBuffer::new();
        assert!(segmenter.segment_into("", &mut buf).is_empty());
    }

    #[test]
    fn test_segment_into_buffer_reuse_is_stateless() {
        // A buffer carrying capacity (and stale contents) from previous
        // sentences must produce exactly what a fresh buffer produces:
        // long -> short -> long again, across models with and without tag
        // features. This is the load-bearing test for the clear/refill
        // logic — stale range, tag, or score entries would surface here.
        let tagged = Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        let pointwise =
            Segmenter::with_learner(Language::Japanese, load_adaboost_tag_free("japanese.model"));
        let sequence = [
            "東京都に住んでいます。価格は1000円です。これはテストです。",
            "字",
            "こんにちは",
            "東京都に住んでいます。価格は1000円です。これはテストです。",
            "",
            "私の猫は可愛い。",
        ];
        for segmenter in [&tagged, &pointwise] {
            let mut reused = SegmentBuffer::new();
            for sentence in sequence {
                let got: Vec<(usize, usize)> =
                    segmenter.segment_into(sentence, &mut reused).to_vec();
                let mut fresh = SegmentBuffer::new();
                let want = segmenter.segment_into(sentence, &mut fresh);
                assert_eq!(got, want, "reused buffer diverged on {sentence:?}");
            }
        }
    }

    /// Loads a bundled model with its tag-dependent (`UP*`/`BP*`/`UQ*`/
    /// `BQ*`/`TQ*`) feature lines filtered out, producing a pointwise model
    /// that exercises `segment()`'s tag-free fast path (#183).
    fn load_adaboost_tag_free(model: &str) -> AdaBoost {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(model);
        let text = std::fs::read_to_string(&path).unwrap();
        let filtered: String = text
            .lines()
            .filter(|l| !crate::packed_model::is_tag_dependent_feature(l))
            .collect::<Vec<_>>()
            .join("\n");
        let mut learner = AdaBoost::default();
        learner.load_model_from_reader(filtered.as_bytes()).unwrap();
        learner
    }

    /// Loads a bundled model with the feature lines of the templates `ids`
    /// (for example `WC_IDS` or `TW_IDS`) filtered out. Every bundled
    /// Japanese model carries `WC*` and `TW*` weights, so these filtered
    /// models are what exercise `segment()`'s skip of an empty `WC` or `TW`
    /// table for a language that uses those templates.
    fn load_adaboost_without(model: &str, ids: std::ops::Range<usize>) -> AdaBoost {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(model);
        let text = std::fs::read_to_string(&path).unwrap();
        let excluded = |line: &str| {
            crate::packed_model::TEMPLATES[ids.clone()]
                .iter()
                .any(|t| line.strip_prefix(t.prefix).is_some_and(|rest| rest.starts_with(':')))
        };
        let filtered: String = text.lines().filter(|l| !excluded(l)).collect::<Vec<_>>().join("\n");
        let mut learner = AdaBoost::default();
        learner.load_model_from_reader(filtered.as_bytes()).unwrap();
        learner
    }

    #[test]
    fn test_segment_differential_tag_free_fast_path() {
        // The pointwise fast path (#183) must produce output identical to
        // the string-keyed reference. Filter the tag features out of a real
        // bundled model, confirm the gate actually fires, and run the same
        // differential coverage as the tagged path gets: fixed sentences,
        // stress sentences, and real bocchan text.
        let segmenter =
            Segmenter::with_learner(Language::Japanese, load_adaboost_tag_free("japanese.model"));
        assert!(
            segmenter.with_packed(|p| !p.has_tag_features),
            "tag-filtered model must take the pointwise fast path"
        );
        let sentences = [
            "これはテストです。",
            "私の猫は可愛い。",
            "東京都に住んでいます。",
            "字",
            "こんにちは",
            "価格は1000円です。",
            "RustでNLPを実装する。",
        ];
        assert_segment_matches_reference(&segmenter, &sentences);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(100).collect();
        assert!(!lines.is_empty());
        assert_segment_matches_reference(&segmenter, &lines);

        // Control: the unfiltered bundled model takes the tagged path.
        let tagged = Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        assert!(tagged.with_packed(|p| p.has_tag_features));
    }

    #[test]
    fn test_segment_differential_synthetic_ambiguity_model() {
        // Handpicked sentinel-adjacent features: the packed table must give
        // each of these strings its own key so scoring matches the
        // string-keyed reference on inputs that generate them.
        let model = "BW1:B1x\t0.5\nUW1:B1\t0.4\nBW2:B1\t0.3\nUW4:x\t-0.2\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let segmenter = Segmenter::with_learner(Language::Japanese, learner);
        assert_segment_matches_reference(&segmenter, &["xyz", "B1x", "xB1", "B1", "x"]);
    }

    #[test]
    fn test_segment_scatter_offsets_per_template() {
        // One synthetic model per UW/BW template, each with a single strong
        // feature, segmented over strings where that feature fires at the
        // head/tail sentinel boundaries. An off-by-one in the scatter-add
        // offsets flips a boundary decision and diverges from the
        // string-keyed reference, so each template's offset is verified in
        // isolation.
        let single_feature_models = [
            "UW1:あ\t2.0\n0.0\n",
            "UW2:あ\t2.0\n0.0\n",
            "UW3:あ\t2.0\n0.0\n",
            "UW4:あ\t2.0\n0.0\n",
            "UW5:あ\t2.0\n0.0\n",
            "UW6:あ\t2.0\n0.0\n",
            "UW1:B2\t2.0\n0.0\n",
            "UW6:E2\t2.0\n0.0\n",
            "BW1:あい\t2.0\n0.0\n",
            "BW2:あい\t2.0\n0.0\n",
            "BW3:あい\t2.0\n0.0\n",
            "BW1:B1あ\t2.0\n0.0\n",
            "BW3:いE1\t2.0\n0.0\n",
        ];
        let inputs =
            ["あ", "あい", "あいう", "xあいうy", "ああああ", "あいあい", "いいあ", "あ漢い"];
        for model in single_feature_models {
            let mut learner = AdaBoost::new(0.01, 100);
            learner.load_model_from_reader(model.as_bytes()).unwrap();
            let segmenter = Segmenter::with_learner(Language::Japanese, learner);
            for input in inputs {
                assert_eq!(
                    segmenter.segment(input),
                    segmenter.segment_reference(input),
                    "model {model:?} input {input:?}"
                );
            }
        }
    }

    /// A synthetic model with a weight on every value of one template's
    /// slots (tags `U`/`B`/`O`, the language's type codes) and bias 0, so
    /// the score at a position is that template's weight for the values
    /// there. The weights are half-integers between -6.5 and 5.5 that vary
    /// with every slot value.
    fn all_values_model(language: Language, template: &crate::packed_model::Template) -> String {
        let mut values = vec![String::new()];
        for slot in template.slots {
            let alternatives: &[&str] = match slot {
                Slot::Tag(_) => &["U", "B", "O"],
                Slot::Typ(_) => language.type_codes(),
                Slot::Chr(_) => panic!("{} has a char slot", template.prefix),
            };
            values = values
                .iter()
                .flat_map(|prefix| alternatives.iter().map(move |v| format!("{prefix}{v}")))
                .collect();
        }
        let mut model = String::new();
        for (k, value) in values.iter().enumerate() {
            let weight = ((k * 7 + 3) % 13) as f64 - 6.5;
            model.push_str(&format!("{}:{value}\t{weight}\n", template.prefix));
        }
        model.push_str("0.0\n");
        model
    }

    #[test]
    fn test_segment_sequential_pass_per_template() {
        // One synthetic model per tag-dependent template (#318): only that
        // template's weights reach the score, so the folded tables of the
        // sequential pass must read the very entry the string-keyed
        // reference reads. A swapped or shifted index reads another weight
        // and flips decisions. Japanese and Korean cover two type radices
        // (8 and 10).
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources");
        for (language, corpus) in
            [(Language::Japanese, "bocchan.txt"), (Language::Korean, "mujeong.txt")]
        {
            let text = std::fs::read_to_string(root.join(corpus)).unwrap();
            let mut sentences: Vec<&str> =
                text.lines().filter(|line| !line.is_empty()).take(20).collect();
            sentences.extend(STRESS_SENTENCES);
            let templates: Vec<_> =
                TEMPLATES.iter().filter(|t| t.is_dense() && t.has_tag_slot()).collect();
            assert_eq!(templates.len(), 16);
            for template in templates {
                let mut learner = AdaBoost::new(0.01, 100);
                learner
                    .load_model_from_reader(all_values_model(language, template).as_bytes())
                    .unwrap();
                let segmenter = Segmenter::with_learner(language, learner);
                for sentence in &sentences {
                    assert_eq!(
                        segmenter.segment(sentence),
                        segmenter.segment_reference(sentence),
                        "{language} {}: {sentence:?}",
                        template.prefix
                    );
                }
            }
        }
    }

    /// A synthetic model for one character n-gram template (`TW*`, #336;
    /// `QW*`, #343), n being its slot count: a weight on every character
    /// n-gram of `sentences`, the sentinels at both ends included, with
    /// bias 0 and the version line the template's group needs. The weights
    /// are half-integers between -6.5 and 5.5 that vary from n-gram to
    /// n-gram.
    fn ngram_model(template: &crate::packed_model::Template, sentences: &[&str]) -> String {
        let mut ngrams = std::collections::BTreeSet::new();
        for sentence in sentences {
            let chars: Vec<String> = ["B3", "B2", "B1"]
                .into_iter()
                .map(str::to_string)
                .chain(sentence.chars().map(String::from))
                .chain(["E1", "E2", "E3"].into_iter().map(str::to_string))
                .collect();
            for ngram in chars.windows(template.slots.len()) {
                ngrams.insert(ngram.concat());
            }
        }
        let mut model = format!("litsea-segmentation v{}\n", template.group.format_version());
        for (k, ngram) in ngrams.iter().enumerate() {
            let weight = ((k * 7 + 3) % 13) as f64 - 6.5;
            model.push_str(&format!("{}:{ngram}\t{weight}\n", template.prefix));
        }
        model.push_str("0.0\n");
        model
    }

    #[test]
    fn test_segment_tw_pass_per_template() {
        // One synthetic model per TW* template (#336): only that template's
        // weights reach the score, so the static pass must add each triple's
        // weight at the very position the string-keyed reference does. A
        // shifted position or a swapped key flips decisions. Japanese runs
        // with WC and TW, Thai with TW only.
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources");
        let cases = [
            (Language::Japanese, "bocchan.txt", TemplateSet::ALL),
            (
                Language::Thai,
                "phraratchaphongsawadan.txt",
                TemplateSet {
                    wc: false,
                    tw: true,
                    qw: false,
                    sy: false,
                    sy_wide: false,
                },
            ),
        ];
        for (language, corpus, set) in cases {
            let text = std::fs::read_to_string(root.join(corpus)).unwrap();
            let mut sentences: Vec<&str> =
                text.lines().filter(|line| !line.is_empty()).take(20).collect();
            sentences.extend(STRESS_SENTENCES);
            for template in &TEMPLATES[crate::packed_model::TW_IDS] {
                let mut learner = AdaBoost::new(0.01, 100);
                learner
                    .load_model_from_reader(ngram_model(template, &sentences).as_bytes())
                    .unwrap();
                let segmenter = Segmenter::with_learner_and_templates(language, set, learner);
                assert!(segmenter.with_packed(|p| !p.tw.is_empty()));
                let mut joined = 0;
                for sentence in &sentences {
                    let got = segmenter.segment(sentence);
                    assert_eq!(
                        got,
                        segmenter.segment_reference(sentence),
                        "{language} {}: {sentence:?}",
                        template.prefix
                    );
                    // Bias 0 alone splits every character; count the
                    // sentences the TW weights joined somewhere.
                    if got.len() < sentence.chars().count() {
                        joined += 1;
                    }
                }
                assert!(joined > 0, "{language} {}: no weight took effect", template.prefix);
            }
        }
    }

    #[test]
    fn test_segment_qw_pass_per_template() {
        // One synthetic model per QW* template (#343): only that template's
        // weights reach the score, so the static pass must add each
        // 4-gram's weight at the very position the string-keyed reference
        // does. A shifted position or a swapped key flips decisions.
        // Japanese runs with WC, TW and QW, Thai with TW and QW, Korean
        // with QW only (no TW pass before it).
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources");
        let cases = [
            (Language::Japanese, "bocchan.txt", TemplateSet::ALL),
            (
                Language::Thai,
                "phraratchaphongsawadan.txt",
                TemplateSet {
                    wc: false,
                    tw: true,
                    qw: true,
                    sy: false,
                    sy_wide: false,
                },
            ),
            (
                Language::Korean,
                "mujeong.txt",
                TemplateSet {
                    wc: false,
                    tw: false,
                    qw: true,
                    sy: false,
                    sy_wide: false,
                },
            ),
        ];
        for (language, corpus, set) in cases {
            let text = std::fs::read_to_string(root.join(corpus)).unwrap();
            let mut sentences: Vec<&str> =
                text.lines().filter(|line| !line.is_empty()).take(20).collect();
            sentences.extend(STRESS_SENTENCES);
            for template in &TEMPLATES[crate::packed_model::QW_IDS] {
                let mut learner = AdaBoost::new(0.01, 100);
                learner
                    .load_model_from_reader(ngram_model(template, &sentences).as_bytes())
                    .unwrap();
                let segmenter = Segmenter::with_learner_and_templates(language, set, learner);
                assert!(segmenter.with_packed(|p| !p.qw.is_empty() && p.tw.is_empty()));
                let mut joined = 0;
                for sentence in &sentences {
                    let got = segmenter.segment(sentence);
                    assert_eq!(
                        got,
                        segmenter.segment_reference(sentence),
                        "{language} {}: {sentence:?}",
                        template.prefix
                    );
                    // Bias 0 alone splits every character; count the
                    // sentences the QW weights joined somewhere.
                    if got.len() < sentence.chars().count() {
                        joined += 1;
                    }
                }
                assert!(joined > 0, "{language} {}: no weight took effect", template.prefix);
            }
        }
    }

    #[test]
    fn test_segment_tw_ambiguous_feature_strings() {
        // A sentinel renders as two characters, so "TW1:B1B1" is both
        // (sentinel B1, 'B', '1') and ('B', '1', sentinel B1), and
        // "TW3:E1E1" both (sentinel E1, 'E', '1') and ('E', '1', sentinel
        // E1). Only one reading of each occurs in a sentence; the packed
        // table keeps both, so the weight applies whichever it is.
        let model = "litsea-segmentation v2\nTW1:B1B1\t-5\nTW2:B1B1\t-5\nTW3:E1E1\t-5\n\
                     TW4:E1E1\t-5\n1.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let segmenter =
            Segmenter::with_learner_and_templates(Language::Japanese, TemplateSet::ALL, learner);
        let sentences = ["B1xy", "xyE1", "B1E1", "B1B1", "E1E1", "xB1E1y"];
        assert_segment_matches_reference(&segmenter, &sentences);
        // Bias 1 splits every character; the weights join the start of
        // "B1xy" (TW2 before '1', TW1 before 'x') and the end of "xyE1"
        // (TW4 before 'E', TW3 before '1').
        assert_eq!(segmenter.segment("B1xy"), ["B1x", "y"]);
        assert_eq!(segmenter.segment("xyE1"), ["x", "yE1"]);
    }

    #[test]
    fn test_segment_qw_ambiguous_feature_strings() {
        // With four Chr slots, a string can parse in two or three ways:
        // "QW1:B2B1B1" is (B2, B1, 'B', '1') and two readings no sentence
        // produces, "QW3:E1E1E2" is ('E', '1', E1, E2) and two more. The
        // packed table keeps every reading, so the weight applies to the
        // one that occurs.
        let model = "litsea-segmentation v3\nQW1:B2B1B1\t-5\nQW2:B1B1x\t-5\n\
                     QW2:yE1E1\t-5\nQW3:E1E1E2\t-5\n1.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let segmenter =
            Segmenter::with_learner_and_templates(Language::Japanese, TemplateSet::ALL, learner);
        let sentences = ["B1xy", "xyE1", "B1E1", "B1B1", "E1E1", "xB1E1y"];
        assert_segment_matches_reference(&segmenter, &sentences);
        // Bias 1 splits every character; the weights join the start of
        // "B1xy" (QW1 and QW2 before '1') and the end of "xyE1" (QW2 and
        // QW3 before the last '1').
        assert_eq!(segmenter.segment("B1xy"), ["B1", "x", "y"]);
        assert_eq!(segmenter.segment("xyE1"), ["x", "y", "E1"]);
    }

    #[test]
    fn test_segment_cache_invalidated_by_learner_mut() {
        // Loading another model through learner_mut() must drop the compiled
        // table. Note load_model_from_reader MERGES into an already-populated
        // learner, so the correct oracle is the string-keyed reference (which
        // always reads the learner's current weights), not a fresh segmenter.
        let sentence = "これはテストです。";
        let mut segmenter =
            Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        let before = segmenter.segment(sentence);

        // A one-feature model whose weight forbids a boundary before "テ",
        // so the merged learner must segment the sentence differently.
        let model = "UW4:テ\t-1000000\n0\n";
        segmenter.learner_mut().load_model_from_reader(model.as_bytes()).unwrap();
        let after = segmenter.segment(sentence);

        assert_eq!(after, segmenter.segment_reference(sentence));
        assert_ne!(before, after, "the merged model must actually disagree on this sentence");
    }

    #[test]
    fn test_segment_cache_invalidated_by_add_corpus_and_train() {
        // The add_corpus + learner_mut().train() workflow must also
        // invalidate: afterwards segment() must equal the string-keyed
        // reference (which always reads current weights).
        let mut segmenter = Segmenter::new(Language::Japanese);
        let _ = segmenter.segment("テストです");
        for _ in 0..10 {
            segmenter.add_corpus("テスト です");
        }
        let running = AtomicBool::new(true);
        segmenter.learner_mut().train(&running);
        assert_segment_matches_reference(&segmenter, &["テストです", "これはテストです。"]);
    }

    #[test]
    fn test_debug_impls() {
        // #129: user-facing types are debuggable.
        let segmenter = Segmenter::new(Language::Japanese);
        assert!(!format!("{:?}", segmenter).is_empty());
        let extractor = crate::extractor::Extractor::new(Language::Japanese);
        assert!(!format!("{:?}", extractor).is_empty());
        // #263: the user dictionary shows up in the segmenter's Debug output.
        let segmenter = segmenter.with_user_dictionary(UserDictionary::from_words(["あい"]));
        assert!(format!("{segmenter:?}").contains("user_dictionary: Some("));
    }

    #[test]
    fn test_segment_with_pos_without_learner_errors() {
        // #127: calling segment_with_pos without a two-stage learner returns
        // a recoverable error instead of panicking.
        let segmenter = Segmenter::new(Language::Japanese);
        let result = segmenter.segment_with_pos("これはテストです。");
        assert!(matches!(result, Err(LitseaError::PosLearnerNotSet)));
        // The empty sentence stays Ok regardless of learner state.
        assert!(segmenter.segment_with_pos("").unwrap().is_empty());
    }

    #[test]
    fn test_process_corpus_with_pos_empty() {
        let segmenter = Segmenter::new(Language::Japanese);
        let mut called = false;
        segmenter.add_corpus_with_pos_writer("", |_, _| {
            called = true;
        });
        assert!(!called);
    }

    // ---- User dictionary (#263) ----

    /// Builds a segmenter from an inline model text (the format of
    /// `load_model_from_reader`: `feature\tweight` lines, then the bias).
    fn synthetic_segmenter(language: Language, model: &str) -> Segmenter {
        let mut learner = AdaBoost::default();
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        Segmenter::with_learner(language, learner)
    }

    /// Bias −1 and no feature: every decision is O (pointwise), so the
    /// sentence comes out as one token.
    const JOIN_ALL: &str = "-1.0\n";
    /// Bias +1 and no feature: every decision is B (pointwise), one token
    /// per character.
    const SPLIT_ALL: &str = "1.0\n";
    /// Tag-dependent: +0.5 at every position except right after a B
    /// (−2.5), so `あいうえ` is `あ | いう | え`.
    const AFTER_B_JOINS: &str = "UP3:B\t-3.0\n0.5\n";

    fn dictionary(words: &[&str], gate: Option<f64>) -> UserDictionary {
        let mut dictionary = UserDictionary::from_words(words);
        dictionary.set_gate(gate).unwrap();
        dictionary
    }

    /// Segments through `segment` after checking that `segment_into` tiles
    /// the sentence and agrees with it.
    fn segment_checked(segmenter: &Segmenter, sentence: &str) -> Vec<String> {
        assert_segment_into_matches(segmenter, &[sentence]);
        segmenter.segment(sentence)
    }

    fn with_dictionary(model: &str, words: &[&str], gate: Option<f64>) -> Segmenter {
        synthetic_segmenter(Language::Japanese, model).with_user_dictionary(dictionary(words, gate))
    }

    #[test]
    fn test_synthetic_models_behave_as_documented() {
        let join = synthetic_segmenter(Language::Japanese, JOIN_ALL);
        assert_eq!(segment_checked(&join, "あいうえ"), vec!["あいうえ"]);
        let split = synthetic_segmenter(Language::Japanese, SPLIT_ALL);
        assert_eq!(segment_checked(&split, "あいうえ"), vec!["あ", "い", "う", "え"]);
        let tagged = synthetic_segmenter(Language::Japanese, AFTER_B_JOINS);
        assert_eq!(segment_checked(&tagged, "あいうえ"), vec!["あ", "いう", "え"]);
        assert_segment_matches_reference(&tagged, &["あいうえ", "あいうえおか"]);
    }

    #[test]
    fn test_user_dictionary_accessors() {
        let mut segmenter = Segmenter::new(Language::Japanese);
        assert!(segmenter.user_dictionary().is_none());
        segmenter.set_user_dictionary(Some(dictionary(&["あい"], Some(0.5))));
        let dictionary = segmenter.user_dictionary().unwrap();
        assert!(dictionary.contains("あい"));
        assert_eq!(dictionary.gate(), Some(0.5));
        segmenter.set_user_dictionary(None);
        assert!(segmenter.user_dictionary().is_none());
        let segmenter = segmenter.with_user_dictionary(UserDictionary::from_words(["うえ"]));
        assert!(segmenter.user_dictionary().unwrap().contains("うえ"));
    }

    #[test]
    fn test_user_dictionary_forces_both_edges() {
        // The model never splits; the word's edges must still become
        // boundaries.
        let segmenter = with_dictionary(JOIN_ALL, &["いう"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "いう", "え"]);
    }

    #[test]
    fn test_user_dictionary_joins_inside() {
        // The model splits everywhere; nothing inside the word may split,
        // including the single inside position of a two-character word.
        let segmenter = with_dictionary(SPLIT_ALL, &["いう"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "いう", "え"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["あい"], None);
        assert_eq!(segment_checked(&segmenter, "あい"), vec!["あい"]);
        assert_eq!(segment_checked(&segmenter, "あいあい"), vec!["あい", "あい"]);
    }

    #[test]
    fn test_user_dictionary_at_every_position() {
        for (model, unchanged) in
            [(SPLIT_ALL, vec!["あ", "い", "う", "え"]), (JOIN_ALL, vec!["あいうえ"])]
        {
            // Start of the sentence: no decision before the first character.
            let segmenter = with_dictionary(model, &["あい"], None);
            let expected = if model == SPLIT_ALL {
                vec!["あい", "う", "え"]
            } else {
                vec!["あい", "うえ"]
            };
            assert_eq!(segment_checked(&segmenter, "あいうえ"), expected, "{model:?}");
            // End of the sentence: the final word is closed by the caller.
            let segmenter = with_dictionary(model, &["うえ"], None);
            let expected = if model == SPLIT_ALL {
                vec!["あ", "い", "うえ"]
            } else {
                vec!["あい", "うえ"]
            };
            assert_eq!(segment_checked(&segmenter, "あいうえ"), expected, "{model:?}");
            // The whole sentence.
            let segmenter = with_dictionary(model, &["あいうえ"], None);
            assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あいうえ"], "{model:?}");
            // Two adjacent words share the forced edge.
            let segmenter = with_dictionary(model, &["あい", "うえ"], None);
            assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あい", "うえ"], "{model:?}");
            // A word longer than the sentence, or absent from it, changes
            // nothing.
            let segmenter = with_dictionary(model, &["あいうえお", "かき"], None);
            assert_eq!(segment_checked(&segmenter, "あいうえ"), unchanged, "{model:?}");
        }
    }

    #[test]
    fn test_user_dictionary_leftmost_longest() {
        // Overlap: the leftmost occurrence wins, and among the words
        // starting there the longest.
        let segmenter = with_dictionary(SPLIT_ALL, &["あい", "いうえ"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あい", "う", "え"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["あい", "あいう"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あいう", "え"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["雪だる", "だるま"], None);
        assert_eq!(
            segment_checked(&segmenter, "雪だるまを作る"),
            vec!["雪だる", "ま", "を", "作", "る"]
        );
        // After a selected word, matching resumes at its end.
        let segmenter = with_dictionary(SPLIT_ALL, &["あい", "うえ", "いう"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あい", "うえ"]);
    }

    #[test]
    fn test_user_dictionary_ignores_single_characters() {
        let dictionary = dictionary(&["あ", "い"], None);
        assert!(dictionary.is_empty());
        let segmenter =
            synthetic_segmenter(Language::Japanese, JOIN_ALL).with_user_dictionary(dictionary);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あいうえ"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["あ"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "い", "う", "え"]);
    }

    #[test]
    fn test_user_dictionary_gate_on_pointwise_model() {
        // SPLIT_ALL scores +1.0 everywhere. `いう` in `あいうえ` constrains
        // three positions (B, O, B) and flips one: ratio 1/3.
        for (gate, expected) in [
            (Some(0.5), vec!["あ", "いう", "え"]),
            (Some(0.3), vec!["あ", "い", "う", "え"]),
            (None, vec!["あ", "いう", "え"]),
        ] {
            let segmenter = with_dictionary(SPLIT_ALL, &["いう"], gate);
            assert_eq!(segment_checked(&segmenter, "あいうえ"), expected, "gate {gate:?}");
        }
        // The whole sentence flips every constrained position: ratio 1.0.
        let segmenter = with_dictionary(SPLIT_ALL, &["あいうえ"], Some(1.0));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あいうえ"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["あいうえ"], Some(0.99));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "い", "う", "え"]);
        // When the longest word is rejected, a shorter one at the same
        // start can still apply: `いうえ` flips 2 of 4 (0.5 > 0.4), `いう`
        // flips 1 of 3.
        let segmenter = with_dictionary(SPLIT_ALL, &["いう", "いうえ"], Some(0.4));
        assert_eq!(segment_checked(&segmenter, "あいうえお"), vec!["あ", "いう", "え", "お"]);
        // JOIN_ALL scores −1.0 everywhere: `いう` flips both edges but not
        // the inside, ratio 2/3.
        let segmenter = with_dictionary(JOIN_ALL, &["いう"], Some(0.5));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あいうえ"]);
        let segmenter = with_dictionary(JOIN_ALL, &["いう"], Some(0.7));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "いう", "え"]);
    }

    #[test]
    fn test_user_dictionary_gate_on_tag_dependent_model() {
        // AFTER_B_JOINS decides あ | いう | え with margins 0.5, 2.5, 0.5.
        // `いう` agrees with every decision: ratio 0, applied even at gate 0.
        let segmenter = with_dictionary(AFTER_B_JOINS, &["いう"], Some(0.0));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "いう", "え"]);
        // `あい` flips both of its constrained positions (0.5 inside, 2.5 at
        // its end): ratio 1.0.
        let segmenter = with_dictionary(AFTER_B_JOINS, &["あい"], Some(0.9));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あ", "いう", "え"]);
        let segmenter = with_dictionary(AFTER_B_JOINS, &["あい"], Some(1.0));
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あい", "うえ"]);
    }

    #[test]
    fn test_user_dictionary_gate_sees_tw_weights() {
        // #336: the gate compares a word against the model's decisions,
        // TW* weights included. JOIN_ALL's bias -1 plus TW2:B1あい (+2)
        // puts a boundary before い in `あいうえ`: あ | いうえ. `いう` then
        // flips one of its three constrained positions (its end), ratio
        // 1/3; without the TW weight it would flip two, ratio 2/3.
        let learner = || {
            let mut learner = AdaBoost::default();
            let model = "litsea-segmentation v2\nTW2:B1あい\t2.0\n-1.0\n";
            learner.load_model_from_reader(model.as_bytes()).unwrap();
            learner
        };
        let tw = |words: &[&str], gate| {
            Segmenter::with_learner_and_templates(Language::Japanese, TemplateSet::ALL, learner())
                .with_user_dictionary(dictionary(words, gate))
        };
        assert_eq!(segment_checked(&tw(&[], None), "あいうえ"), vec!["あ", "いうえ"]);
        assert_eq!(
            segment_checked(&tw(&["いう"], Some(0.5)), "あいうえ"),
            vec!["あ", "いう", "え"]
        );
        assert_eq!(segment_checked(&tw(&["いう"], Some(0.3)), "あいうえ"), vec!["あ", "いうえ"]);
        // A set without TW does not compile the weight, and `いう` flips 2
        // of 3 under JOIN_ALL alone.
        let without_tw = TemplateSet {
            wc: true,
            tw: false,
            qw: false,
            sy: false,
            sy_wide: false,
        };
        let plain =
            Segmenter::with_learner_and_templates(Language::Japanese, without_tw, learner())
                .with_user_dictionary(dictionary(&["いう"], Some(0.5)));
        assert_eq!(segment_checked(&plain, "あいうえ"), vec!["あいうえ"]);
    }

    #[test]
    fn test_user_dictionary_gate_sees_qw_weights() {
        // #343: as for TW above, with QW2:B1あいう (+2), which reads the
        // characters at i-2..=i+1 and so fires before い too: あ | いうえ,
        // and `いう` flips one of three constrained positions (ratio 1/3)
        // instead of two.
        let learner = || {
            let mut learner = AdaBoost::default();
            let model = "litsea-segmentation v3\nQW2:B1あいう\t2.0\n-1.0\n";
            learner.load_model_from_reader(model.as_bytes()).unwrap();
            learner
        };
        let qw = |words: &[&str], gate| {
            Segmenter::with_learner_and_templates(Language::Japanese, TemplateSet::ALL, learner())
                .with_user_dictionary(dictionary(words, gate))
        };
        assert_eq!(segment_checked(&qw(&[], None), "あいうえ"), vec!["あ", "いうえ"]);
        assert_eq!(
            segment_checked(&qw(&["いう"], Some(0.5)), "あいうえ"),
            vec!["あ", "いう", "え"]
        );
        assert_eq!(segment_checked(&qw(&["いう"], Some(0.3)), "あいうえ"), vec!["あ", "いうえ"]);
        // A set without QW does not compile the weight, and `いう` flips 2
        // of 3 under JOIN_ALL alone.
        let without_qw = TemplateSet {
            wc: true,
            tw: true,
            qw: false,
            sy: false,
            sy_wide: false,
        };
        let plain =
            Segmenter::with_learner_and_templates(Language::Japanese, without_qw, learner())
                .with_user_dictionary(dictionary(&["いう"], Some(0.5)));
        assert_eq!(segment_checked(&plain, "あいうえ"), vec!["あいうえ"]);
    }

    #[test]
    fn test_user_dictionary_forced_tags_enter_the_history() {
        // With `あい` forced, the B at `う` is in the history when `え` is
        // decided, so the model joins `うえ`. Pushing the model's own tag
        // (O) instead would split `う | え`.
        let segmenter = with_dictionary(AFTER_B_JOINS, &["あい"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえ"), vec!["あい", "うえ"]);
        // The positions after the word are still the model's: `新幹線誕生日`
        // style — the forced B at `誕` then `生 | 日` by the model.
        let segmenter = with_dictionary(AFTER_B_JOINS, &["あい"], None);
        assert_eq!(segment_checked(&segmenter, "あいうえお"), vec!["あい", "うえ", "お"]);
    }

    #[test]
    fn test_user_dictionary_empty_or_absent_equals_no_dictionary() {
        let sentences =
            ["これはテストです。", "東京都に住んでいます。", "価格は1000円です。", "字"];
        let loaders: [fn(&str) -> AdaBoost; 2] = [load_adaboost, load_adaboost_tag_free];
        for load in loaders {
            let plain = Segmenter::with_learner(Language::Japanese, load("japanese.model"));
            let empty = Segmenter::with_learner(Language::Japanese, load("japanese.model"))
                .with_user_dictionary(UserDictionary::default());
            let absent = Segmenter::with_learner(Language::Japanese, load("japanese.model"))
                .with_user_dictionary(dictionary(&["存在しない語", "xyzzy"], Some(0.5)));
            for sentence in sentences.iter().chain(STRESS_SENTENCES.iter()) {
                let want = plain.segment(sentence);
                assert_eq!(
                    segment_checked(&empty, sentence),
                    want,
                    "empty dictionary on {sentence:?}"
                );
                assert_eq!(
                    segment_checked(&absent, sentence),
                    want,
                    "absent words on {sentence:?}"
                );
            }
            assert_segment_matches_reference(&empty, &sentences);
            assert_segment_matches_reference(&absent, &sentences);
        }
    }

    #[test]
    fn test_user_dictionary_buffer_reuse_is_stateless() {
        // Dictionary scratch (candidates, forced slots, free scores) must
        // not leak between sentences: a hit, then a miss, then a hit at a
        // different offset, with and without a gate, on both branches.
        let words = ["雪だるま", "新幹線"];
        let sequence =
            ["雪だるまを作る", "こんにちは", "東京の新幹線と雪だるま", "", "雪だるま", "字"];
        let loaders: [fn(&str) -> AdaBoost; 2] = [load_adaboost, load_adaboost_tag_free];
        for load in loaders {
            for gate in [None, Some(0.5)] {
                let segmenter = Segmenter::with_learner(Language::Japanese, load("japanese.model"))
                    .with_user_dictionary(dictionary(&words, gate));
                let mut reused = SegmentBuffer::new();
                for sentence in sequence {
                    let got: Vec<(usize, usize)> =
                        segmenter.segment_into(sentence, &mut reused).to_vec();
                    let mut fresh = SegmentBuffer::new();
                    let want = segmenter.segment_into(sentence, &mut fresh);
                    assert_eq!(got, want, "reused buffer diverged on {sentence:?} (gate {gate:?})");
                }
            }
        }
    }

    #[test]
    fn test_user_dictionary_word_with_space() {
        let segmenter = synthetic_segmenter(Language::English, SPLIT_ALL)
            .with_user_dictionary(dictionary(&["New York"], None));
        assert_eq!(segment_checked(&segmenter, "in New York"), vec!["i", "n", " ", "New York"]);
    }

    #[test]
    fn test_user_dictionary_applies_to_segment_with_pos() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../models")
            .join("japanese_pos.model");
        let mut learner = TwoStageLearner::new();
        learner.load_model_from_path(&path).unwrap();
        let segmenter = Segmenter::with_two_stage_learner(Language::Japanese, learner)
            .with_user_dictionary(dictionary(&["雪だるま"], None));
        let tagged = segmenter.segment_with_pos("雪だるまを作る").unwrap();
        let words: Vec<&str> = tagged.iter().map(|(word, _)| word.as_str()).collect();
        assert_eq!(words, segment_checked(&segmenter, "雪だるまを作る"));
        assert_eq!(words[0], "雪だるま");
    }

    #[test]
    fn test_user_dictionary_with_bundled_model() {
        let segmenter =
            Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        // Baselines pinned so the dictionary cases below are meaningful.
        assert_eq!(
            segment_checked(&segmenter, "雪だるまを作る"),
            vec!["雪", "だる", "ま", "を", "作る"]
        );
        assert_eq!(segment_checked(&segmenter, "新幹線で帰る"), vec!["新", "幹線", "で", "帰る"]);
        assert_eq!(segment_checked(&segmenter, "山中野球部"), vec!["山中", "野球", "部"]);
        assert_eq!(
            segment_checked(&segmenter, "私の名前は中野です"),
            vec!["私", "の", "名前", "は", "中野", "です"]
        );
        let segmenter = segmenter.with_user_dictionary(dictionary(&["雪だるま", "新幹線"], None));
        assert_eq!(segment_checked(&segmenter, "雪だるまを作る"), vec!["雪だるま", "を", "作る"]);
        assert_eq!(segment_checked(&segmenter, "新幹線で帰る"), vec!["新幹線", "で", "帰る"]);
        // Context-free matching: `中野` is applied inside `山中野球部`
        // without a gate, and skipped with gate 0 (the model disagrees),
        // while `中野` in `私の名前は中野です` is applied either way.
        let mut segmenter = segmenter;
        segmenter.set_user_dictionary(Some(dictionary(&["中野"], None)));
        let forced = segment_checked(&segmenter, "山中野球部");
        assert!(forced.iter().any(|w| w == "中野"), "{forced:?}");
        assert_ne!(forced, vec!["山中", "野球", "部"]);
        segmenter.set_user_dictionary(Some(dictionary(&["中野"], Some(0.0))));
        assert_eq!(segment_checked(&segmenter, "山中野球部"), vec!["山中", "野球", "部"]);
        assert_eq!(
            segment_checked(&segmenter, "私の名前は中野です"),
            vec!["私", "の", "名前", "は", "中野", "です"]
        );
    }

    #[test]
    fn test_user_dictionary_at_unit_boundaries() {
        // #357: in English, Vietnamese, Korean, French (#437), Spanish (#474)
        // and Portuguese (#465) an occurrence must start and end at a unit boundary;
        // SPLIT_ALL makes every character a token, so an applied word is
        // the only multi-character token.
        let split = |language: Language, words: &[&str], gate: Option<f64>, text: &str| {
            let segmenter = synthetic_segmenter(language, SPLIT_ALL)
                .with_user_dictionary(dictionary(words, gate));
            segment_checked(&segmenter, text)
        };
        let mut failures = Vec::new();
        let mut check = |label: &str, got: Vec<String>, expected: &[&str]| {
            if got != expected {
                failures.push(format!("{label}: got {got:?}, expected {expected:?}"));
            }
        };
        for language in [
            Language::English,
            Language::Vietnamese,
            Language::French,
            Language::Spanish,
            Language::Portuguese,
        ] {
            let tag = format!("{language:?}");
            // At the sentence edges, next to spaces and punctuation: applied.
            check(&format!("{tag} edges"), split(language, &["ab"], None, "ab"), &["ab"]);
            check(
                &format!("{tag} space"),
                split(language, &["ab"], None, "x ab y"),
                &["x", " ", "ab", " ", "y"],
            );
            check(
                &format!("{tag} punctuation"),
                split(language, &["ab"], None, "(ab)."),
                &["(", "ab", ")", "."],
            );
            // Starting or ending inside a run of letters or digits: refused.
            check(&format!("{tag} start"), split(language, &["ab"], None, "xab"), &["x", "a", "b"]);
            check(&format!("{tag} end"), split(language, &["ab"], None, "abx"), &["a", "b", "x"]);
            check(&format!("{tag} digit"), split(language, &["ab"], None, "ab1"), &["a", "b", "1"]);
            // A combining mark belongs to the unit of the letter before it.
            check(
                &format!("{tag} combining mark"),
                split(language, &["ab"], None, "ab\u{0301}"),
                &["a", "b", "\u{0301}"],
            );
            // A refused occurrence is no candidate, so even gate 1.0 (apply
            // every candidate) leaves it out.
            check(
                &format!("{tag} gate"),
                split(language, &["ab"], Some(1.0), "xab"),
                &["x", "a", "b"],
            );
            // The longest word at a boundary wins over a longer one that
            // ends inside a unit.
            check(
                &format!("{tag} longest at a boundary"),
                split(language, &["ab", "abc"], None, "ab abcd"),
                &["ab", " ", "a", "b", "c", "d"],
            );
        }
        // French: an accented letter is a letter of the unit; an elided
        // word's apostrophe and a narrow no-break space are not.
        check(
            "French accented letter",
            split(Language::French, &["ab"], None, "éab abé"),
            &["é", "a", "b", " ", "a", "b", "é"],
        );
        check(
            "French elision",
            split(Language::French, &["ab"], None, "l’ab"),
            &["l", "’", "ab"],
        );
        check(
            "French narrow no-break space",
            split(Language::French, &["ab"], None, "ab\u{202F}!"),
            &["ab", "\u{202F}", "!"],
        );
        check(
            "Korean start",
            split(Language::Korean, &["가나"], None, "다가나"),
            &["다", "가", "나"],
        );
        check(
            "Korean end",
            split(Language::Korean, &["가나"], None, "가나다"),
            &["가", "나", "다"],
        );
        check(
            "Korean space",
            split(Language::Korean, &["가나"], None, "가나 다"),
            &["가나", " ", "다"],
        );
        // Thai, Lao and Japanese words split runs of letters: no rule there.
        check("Thai", split(Language::Thai, &["กข"], None, "คกขค"), &["ค", "กข", "ค"]);
        check("Lao", split(Language::Lao, &["ກຂ"], None, "ຄກຂຄ"), &["ຄ", "ກຂ", "ຄ"]);
        // A particle can join the last syllable of a Tibetan word (#416).
        check(
            "Classical Tibetan",
            split(Language::ClassicalTibetan, &["ཁ་པ"], None, "ང་ཁ་པས་"),
            &["ང", "་", "ཁ་པ", "ས", "་"],
        );
        check(
            "Japanese",
            split(Language::Japanese, &["いう"], None, "あいうえ"),
            &["あ", "いう", "え"],
        );
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_user_dictionary_at_unit_boundaries_with_bundled_models() {
        // #357: the examples of the issue with the bundled models. A word
        // that would start or end inside a unit leaves the output as it is
        // without the dictionary; the same word at unit boundaries applies.
        let mut failures = Vec::new();
        /// Language, model, words, text, output without and with them.
        type Case = (Language, &'static str, &'static [&'static str], &'static str, Outputs);
        type Outputs = (&'static [&'static str], &'static [&'static str]);
        let cases: [Case; 5] = [
            (
                Language::Vietnamese,
                "vietnamese.model",
                &["an ninh"],
                "Công an ninh Bình bắt ban ninh.",
                (
                    &["Công an ninh", " ", "Bình", " ", "bắt", " ", "ban ninh", "."],
                    &["Công", " ", "an ninh", " ", "Bình", " ", "bắt", " ", "ban ninh", "."],
                ),
            ),
            (
                Language::English,
                "english.model",
                &["New York"],
                "I visited New Yorkshire.",
                (
                    &["I", " ", "visited", " ", "New", " ", "Yorkshire", "."],
                    &["I", " ", "visited", " ", "New", " ", "Yorkshire", "."],
                ),
            ),
            (
                Language::English,
                "english.model",
                &["New York"],
                "I visited New York, then left.",
                (
                    &[
                        "I", " ", "visited", " ", "New", " ", "York", ",", " ", "then", " ",
                        "left", ".",
                    ],
                    &["I", " ", "visited", " ", "New York", ",", " ", "then", " ", "left", "."],
                ),
            ),
            (
                Language::Korean,
                "korean.model",
                &["현대 자동차", "현대"],
                "현대증권 현대 자동차를 샀다.",
                (
                    &["현대증권", " ", "현대", " ", "자동차를", " ", "샀다", "."],
                    &["현대증권", " ", "현대", " ", "자동차를", " ", "샀다", "."],
                ),
            ),
            (
                Language::Korean,
                "korean.model",
                &["현대 자동차"],
                "현대 자동차 샀다.",
                (&["현대", " ", "자동차", " ", "샀다", "."], &["현대 자동차", " ", "샀다", "."]),
            ),
        ];
        for (language, model, words, text, (without, with)) in cases {
            let segmenter = Segmenter::with_learner(language, load_adaboost(model));
            let got = segment_checked(&segmenter, text);
            if got != without {
                failures.push(format!("{model} {text:?} without: {got:?}"));
            }
            let segmenter = segmenter.with_user_dictionary(dictionary(words, None));
            let got = segment_checked(&segmenter, text);
            if got != with {
                failures.push(format!("{model} {text:?} with {words:?}: {got:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    // ---- User dictionary tags (#264) ----

    /// Stage-2 tagger for the tag tests: classes NOUN and VERB, with
    /// surface features that lean `うえ` and `おか` to VERB. Any other
    /// unknown word scores all zeros and gets class 0 (NOUN).
    const TAG_STAGE2: &str = "2\nNOUN\nVERB\nWS:うえ\tVERB\t1\nWS:おか\tVERB\t1\n";

    /// A synthetic two-stage segmenter over the stage-1 model `stage1`
    /// whose stage 2 reaches every tagging path on `あいうえおか`: `あい`
    /// is lexicon-fixed (NOUN), `うえ` is ambiguous in the lexicon and
    /// decided by the candidate-masked argmax (VERB), and `おか` is
    /// unknown and decided by the full argmax (VERB).
    fn two_stage_segmenter(stage1: &str) -> Segmenter {
        let mut stage1_learner = AdaBoost::default();
        stage1_learner.load_model_from_reader(stage1.as_bytes()).unwrap();
        let mut stage2 = AveragedPerceptron::new();
        stage2.load_model_from_reader(TAG_STAGE2.as_bytes()).unwrap();
        let lexicon = vec![
            ("あい".to_string(), vec![(Upos::NOUN, 1)]),
            ("うえ".to_string(), vec![(Upos::NOUN, 3), (Upos::VERB, 2)]),
        ];
        let learner = TwoStageLearner::from_parts(stage1_learner, stage2, lexicon, 0.99).unwrap();
        Segmenter::with_two_stage_learner(Language::Japanese, learner)
    }

    /// A dictionary of untagged `words` and `tagged` words with their tags.
    fn tagged_dictionary(
        words: &[&str],
        tagged: &[(&str, Upos)],
        gate: Option<f64>,
    ) -> UserDictionary {
        let mut dictionary = dictionary(words, gate);
        for &(word, pos) in tagged {
            dictionary.add_with_pos(word, pos);
        }
        dictionary
    }

    /// Tags through `segment_with_pos` after checking that its words are
    /// exactly what `segment` produces.
    fn pos_checked(segmenter: &Segmenter, sentence: &str) -> Vec<(String, Upos)> {
        let tagged = segmenter.segment_with_pos(sentence).unwrap();
        let words: Vec<String> = tagged.iter().map(|(word, _)| word.clone()).collect();
        assert_eq!(words, segment_checked(segmenter, sentence), "words of {sentence:?}");
        tagged
    }

    fn owned(pairs: &[(&str, Upos)]) -> Vec<(String, Upos)> {
        pairs.iter().map(|&(word, pos)| (word.to_string(), pos)).collect()
    }

    fn load_two_stage(model: &str) -> TwoStageLearner {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(model);
        let mut learner = TwoStageLearner::new();
        learner.load_model_from_path(&path).unwrap();
        learner
    }

    #[test]
    fn test_user_dictionary_tags_beat_every_stage2_path() {
        // The three words tile the sentence, so every stage-1 model emits
        // the same tokens and only the tags are under test.
        for stage1 in [JOIN_ALL, SPLIT_ALL, AFTER_B_JOINS] {
            let untagged = two_stage_segmenter(stage1)
                .with_user_dictionary(dictionary(&["あい", "うえ", "おか"], None));
            assert_eq!(
                pos_checked(&untagged, "あいうえおか"),
                owned(&[("あい", Upos::NOUN), ("うえ", Upos::VERB), ("おか", Upos::VERB)]),
                "untagged, stage 1 {stage1:?}"
            );
            let tagged = two_stage_segmenter(stage1).with_user_dictionary(tagged_dictionary(
                &[],
                &[("あい", Upos::PROPN), ("うえ", Upos::NOUN), ("おか", Upos::ADJ)],
                None,
            ));
            assert_eq!(
                pos_checked(&tagged, "あいうえおか"),
                owned(&[("あい", Upos::PROPN), ("うえ", Upos::NOUN), ("おか", Upos::ADJ)]),
                "tagged, stage 1 {stage1:?}"
            );
        }
    }

    #[test]
    fn test_user_dictionary_tags_at_every_position() {
        let tag =
            |tagged: &[(&str, Upos)], sentence: &str| {
                let segmenter = two_stage_segmenter(SPLIT_ALL)
                    .with_user_dictionary(tagged_dictionary(&[], tagged, None));
                pos_checked(&segmenter, sentence)
            };
        // Sentence start, sentence end, the whole sentence.
        assert_eq!(
            tag(&[("あい", Upos::PROPN)], "あいうえ"),
            owned(&[("あい", Upos::PROPN), ("う", Upos::NOUN), ("え", Upos::NOUN)])
        );
        assert_eq!(
            tag(&[("うえ", Upos::ADJ)], "あいうえ"),
            owned(&[("あ", Upos::NOUN), ("い", Upos::NOUN), ("うえ", Upos::ADJ)])
        );
        assert_eq!(tag(&[("あいうえ", Upos::ADJ)], "あいうえ"), owned(&[("あいうえ", Upos::ADJ)]));
        // Two adjacent words with different tags.
        assert_eq!(
            tag(&[("あい", Upos::PROPN), ("うえ", Upos::ADJ)], "あいうえ"),
            owned(&[("あい", Upos::PROPN), ("うえ", Upos::ADJ)])
        );
    }

    #[test]
    fn test_user_dictionary_tags_follow_leftmost_longest() {
        let tag = |words: &[&str], tagged: &[(&str, Upos)], gate, sentence: &str| {
            let segmenter = two_stage_segmenter(SPLIT_ALL)
                .with_user_dictionary(tagged_dictionary(words, tagged, gate));
            pos_checked(&segmenter, sentence)
        };
        // The longer untagged `あいう` wins, so the tagged `いう` inside it
        // is no token and its tag appears nowhere.
        assert_eq!(
            tag(&["あいう"], &[("いう", Upos::PROPN)], None, "あいうえ"),
            owned(&[("あいう", Upos::NOUN), ("え", Upos::NOUN)])
        );
        // The longer tagged word wins over a shorter untagged one.
        assert_eq!(
            tag(&["いう"], &[("いうえ", Upos::PROPN)], None, "あいうえお"),
            owned(&[("あ", Upos::NOUN), ("いうえ", Upos::PROPN), ("お", Upos::NOUN)])
        );
        // The gate rejects the longer `いうえ` (flips 2 of 4), so the
        // shorter tagged `いう` (1 of 3) applies with its tag.
        assert_eq!(
            tag(&["いうえ"], &[("いう", Upos::PROPN)], Some(0.4), "あいうえお"),
            owned(&[
                ("あ", Upos::NOUN),
                ("いう", Upos::PROPN),
                ("え", Upos::NOUN),
                ("お", Upos::NOUN)
            ])
        );
    }

    #[test]
    fn test_user_dictionary_tags_follow_the_surface_under_a_gate() {
        // JOIN_ALL scores −1.0 everywhere. With gate 0.4, `えお` alone
        // flips 1 of its 2 constrained positions (0.5) and is rejected:
        // the sentence stays one token and the tag appears nowhere.
        let alone = two_stage_segmenter(JOIN_ALL).with_user_dictionary(tagged_dictionary(
            &[],
            &[("えお", Upos::PROPN)],
            Some(0.4),
        ));
        assert_eq!(pos_checked(&alone, "あいうえお"), owned(&[("あいうえお", Upos::NOUN)]));
        // `あいう` flips 1 of 3 and is accepted; its forced end boundary
        // makes the model emit `えお` exactly as registered, so the tag
        // applies even though the occurrence of `えお` itself was rejected.
        let both = two_stage_segmenter(JOIN_ALL).with_user_dictionary(tagged_dictionary(
            &["あいう"],
            &[("えお", Upos::PROPN)],
            Some(0.4),
        ));
        assert_eq!(
            pos_checked(&both, "あいうえお"),
            owned(&[("あいう", Upos::NOUN), ("えお", Upos::PROPN)])
        );
    }

    #[test]
    fn test_user_dictionary_tags_change_only_the_tagged_tokens() {
        // Differential on the bundled model: a tagged dictionary and the
        // same words untagged must give identical tokens, and identical
        // tags on every token that is not a tagged word. The nicknames in
        // `bocchan.txt` get several different tags from the tagger
        // depending on the context, so the override is visible.
        // `無鉄砲` stays untagged on both sides.
        let tagged_words =
            [("山嵐", Upos::PROPN), ("赤シャツ", Upos::PROPN), ("うらなり", Upos::PROPN)];
        let words: Vec<&str> = tagged_words.iter().map(|&(word, _)| word).collect();
        let all_words: Vec<&str> = words.iter().copied().chain(["無鉄砲"]).collect();
        let untagged = Segmenter::with_two_stage_learner(
            Language::Japanese,
            load_two_stage("japanese_pos.model"),
        )
        .with_user_dictionary(dictionary(&all_words, None));
        let tagged = Segmenter::with_two_stage_learner(
            Language::Japanese,
            load_two_stage("japanese_pos.model"),
        )
        .with_user_dictionary(tagged_dictionary(&["無鉄砲"], &tagged_words, None));

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let hits = text.lines().filter(|line| words.iter().any(|word| line.contains(word)));
        let sentences: Vec<&str> =
            hits.take(80).chain(text.lines().take(100)).chain(STRESS_SENTENCES).collect();
        let (mut overridden, mut changed) = (0usize, 0usize);
        for sentence in sentences.iter().filter(|s| !s.trim().is_empty()) {
            assert_eq!(tagged.segment(sentence), untagged.segment(sentence), "{sentence:?}");
            let want = pos_checked(&untagged, sentence);
            let got = pos_checked(&tagged, sentence);
            assert_eq!(got.len(), want.len(), "{sentence:?}");
            for ((word, got_tag), (want_word, want_tag)) in got.iter().zip(&want) {
                assert_eq!(word, want_word, "{sentence:?}");
                match tagged_words.iter().find(|&&(w, _)| w == word) {
                    Some(&(_, pos)) => {
                        assert_eq!(*got_tag, pos, "{word:?} in {sentence:?}");
                        overridden += 1;
                        changed += usize::from(want_tag != got_tag);
                    }
                    None => assert_eq!(got_tag, want_tag, "{word:?} in {sentence:?}"),
                }
            }
        }
        // Not vacuous: tagged words occurred, and the tagger had chosen a
        // different tag for some of them.
        assert!(overridden > 50, "only {overridden} tagged tokens");
        assert!(changed > 0, "the tagger already agreed on every tagged token");
    }

    #[test]
    fn test_user_dictionary_tags_with_bundled_models() {
        let japanese = |dictionary: UserDictionary| {
            Segmenter::with_two_stage_learner(
                Language::Japanese,
                load_two_stage("japanese_pos.model"),
            )
            .with_user_dictionary(dictionary)
        };
        // Baselines: `ポケモン` is lexicon-fixed to NOUN, and `チャットGPT`
        // is unknown to the lexicon and gets NOUN from the full argmax.
        let untagged = japanese(dictionary(&["ポケモン", "チャットGPT"], None));
        assert_eq!(
            pos_checked(&untagged, "ポケモンを集める"),
            owned(&[("ポケモン", Upos::NOUN), ("を", Upos::ADP), ("集める", Upos::VERB)])
        );
        assert_eq!(
            pos_checked(&untagged, "チャットGPTに聞く"),
            owned(&[("チャットGPT", Upos::NOUN), ("に", Upos::ADP), ("聞く", Upos::VERB)])
        );
        let tagged = japanese(tagged_dictionary(
            &[],
            &[("ポケモン", Upos::PROPN), ("チャットGPT", Upos::PROPN)],
            None,
        ));
        assert_eq!(
            pos_checked(&tagged, "ポケモンを集める"),
            owned(&[("ポケモン", Upos::PROPN), ("を", Upos::ADP), ("集める", Upos::VERB)])
        );
        assert_eq!(
            pos_checked(&tagged, "チャットGPTに聞く"),
            owned(&[("チャットGPT", Upos::PROPN), ("に", Upos::ADP), ("聞く", Upos::VERB)])
        );

        // A word containing a space is looked up whole. The tagger already
        // says PROPN for `New York`, so a different tag shows the override.
        let english = |dictionary: UserDictionary| {
            Segmenter::with_two_stage_learner(
                Language::English,
                load_two_stage("english_pos.model"),
            )
            .with_user_dictionary(dictionary)
        };
        let untagged = english(dictionary(&["New York"], None));
        let tagged = english(tagged_dictionary(&[], &[("New York", Upos::NOUN)], None));
        let want = pos_checked(&untagged, "I live in New York.");
        let got = pos_checked(&tagged, "I live in New York.");
        assert!(want.contains(&("New York".to_string(), Upos::PROPN)), "{want:?}");
        let expected: Vec<(String, Upos)> = want
            .into_iter()
            .map(|(word, pos)| {
                let pos = if word == "New York" { Upos::NOUN } else { pos };
                (word, pos)
            })
            .collect();
        assert_eq!(got, expected);
    }

    // --- segment_with_pos_into (#318) ---

    /// The tagged tokens of a `segment_with_pos_into` result as owned
    /// pairs, after checking that there is one tag per range.
    fn owned_tagged(
        sentence: &str,
        ranges: &[(usize, usize)],
        tags: &[Upos],
    ) -> Vec<(String, Upos)> {
        assert_eq!(tags.len(), ranges.len(), "one tag per range of {sentence:?}");
        ranges
            .iter()
            .zip(tags)
            .map(|(&(s, e), &tag)| (sentence[s..e].to_string(), tag))
            .collect()
    }

    #[test]
    fn test_segment_with_pos_into_ranges_are_segment_into() {
        // Tagging leaves stage 1 alone: the ranges are exactly those of
        // segment_into (which tile the sentence and match segment), with
        // one tag per range.
        for bundled in bundled::models().iter().filter(|m| m.pos) {
            let model = &bundled.name;
            let sentence = bundled::sentence(bundled.language);
            let sentence = sentence.as_str();
            let segmenter =
                Segmenter::with_two_stage_learner(bundled.language, load_two_stage(model));
            assert_segment_into_matches(&segmenter, &[sentence]);
            let mut buf = SegmentBuffer::new();
            let (ranges, tags) = segmenter.segment_with_pos_into(sentence, &mut buf).unwrap();
            let ranges = ranges.to_vec();
            assert_eq!(tags.len(), ranges.len(), "{model}: {sentence:?}");
            assert_eq!(
                ranges,
                segmenter.segment_into(sentence, &mut SegmentBuffer::new()),
                "{model}: {sentence:?}"
            );
        }
    }

    #[test]
    fn test_segment_with_pos_into_buffer_reuse_is_stateless() {
        // A buffer reused across sentences (long, short, empty, long) and
        // across segment_into / segment_with_pos_into calls gives exactly
        // what a fresh buffer gives (segment_with_pos uses one per call),
        // with and without user-dictionary tags and across models. Stale
        // tags or scores would surface here.
        let japanese = || {
            Segmenter::with_two_stage_learner(
                Language::Japanese,
                load_two_stage("japanese_pos.model"),
            )
        };
        let plain = japanese();
        let tagged =
            japanese().with_user_dictionary(tagged_dictionary(&[], &[("猫", Upos::VERB)], None));
        let chinese = Segmenter::with_two_stage_learner(
            Language::Chinese,
            load_two_stage("chinese_pos.model"),
        );
        let sequence = [
            "東京都に住んでいます。価格は1000円です。私の猫は可愛い。",
            "字",
            "猫",
            "",
            "我喜欢吃中国菜。",
            "東京都に住んでいます。価格は1000円です。私の猫は可愛い。",
        ];
        let mut overridden = 0;
        for segmenter in [&plain, &tagged, &chinese] {
            let mut reused = SegmentBuffer::new();
            for sentence in sequence {
                let (ranges, tags) =
                    segmenter.segment_with_pos_into(sentence, &mut reused).unwrap();
                let got = owned_tagged(sentence, ranges, tags);
                assert_eq!(got, segmenter.segment_with_pos(sentence).unwrap(), "{sentence:?}");
                overridden +=
                    got.iter().filter(|&(word, tag)| word == "猫" && *tag == Upos::VERB).count();
                // segment_into on the same buffer ignores the tagging state.
                let ranges = segmenter.segment_into(sentence, &mut reused).to_vec();
                assert_eq!(ranges, segmenter.segment_into(sentence, &mut SegmentBuffer::new()));
            }
        }
        // The dictionary tag applied (three sentences with 猫 as a word).
        assert_eq!(overridden, 3);
    }

    #[test]
    fn test_segment_with_pos_into_learner_contract() {
        // Same contract as segment_with_pos: the empty sentence gives empty
        // ranges and tags whatever the learner state (and whatever the
        // buffer held before); otherwise no two-stage learner is an error.
        let two_stage = Segmenter::with_two_stage_learner(
            Language::Japanese,
            load_two_stage("japanese_pos.model"),
        );
        let boundary_only =
            Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"));
        let mut buf = SegmentBuffer::new();
        for segmenter in [&two_stage, &boundary_only] {
            two_stage.segment_with_pos_into("これはテストです。", &mut buf).unwrap();
            let (ranges, tags) = segmenter.segment_with_pos_into("", &mut buf).unwrap();
            assert!(ranges.is_empty() && tags.is_empty(), "{ranges:?} {tags:?}");
        }
        let result = boundary_only.segment_with_pos_into("これはテストです。", &mut buf);
        assert!(matches!(result, Err(LitseaError::PosLearnerNotSet)));
    }

    #[test]
    fn test_user_dictionary_tags_on_segmentation_only_model() {
        // `segment` ignores tags: a tagged and an untagged dictionary give
        // the same tokens, and `segment_with_pos` still needs a two-stage
        // model.
        let untagged = Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"))
            .with_user_dictionary(dictionary(&["雪だるま"], None));
        let tagged = Segmenter::with_learner(Language::Japanese, load_adaboost("japanese.model"))
            .with_user_dictionary(tagged_dictionary(&[], &[("雪だるま", Upos::PROPN)], None));
        for sentence in
            ["雪だるまを作る", "これはテストです。"].iter().chain(STRESS_SENTENCES.iter())
        {
            assert_eq!(segment_checked(&tagged, sentence), untagged.segment(sentence));
        }
        assert!(matches!(
            tagged.segment_with_pos("雪だるまを作る"),
            Err(LitseaError::PosLearnerNotSet)
        ));
    }

    // ---- One-character tag-only entries (#276) ----

    /// A synthetic two-stage segmenter (stage 1 `SPLIT_ALL`, one token per
    /// character) whose stage 2 reaches every tagging path on `あいう`:
    /// `あ` is lexicon-fixed (NOUN), `い` is ambiguous in the lexicon and
    /// decided by the candidate-masked argmax (VERB), and `う` is unknown
    /// and decided by the full argmax (VERB).
    fn one_character_two_stage_segmenter() -> Segmenter {
        let mut stage1 = AdaBoost::default();
        stage1.load_model_from_reader(SPLIT_ALL.as_bytes()).unwrap();
        let mut stage2 = AveragedPerceptron::new();
        stage2
            .load_model_from_reader("2\nNOUN\nVERB\nWS:い\tVERB\t1\nWS:う\tVERB\t1\n".as_bytes())
            .unwrap();
        let lexicon = vec![
            ("あ".to_string(), vec![(Upos::NOUN, 1)]),
            ("い".to_string(), vec![(Upos::NOUN, 3), (Upos::VERB, 2)]),
        ];
        let learner = TwoStageLearner::from_parts(stage1, stage2, lexicon, 0.99).unwrap();
        Segmenter::with_two_stage_learner(Language::Japanese, learner)
    }

    #[test]
    fn test_one_character_entries_change_no_segmentation() {
        // A one-character entry forces nothing: the sentence stays one
        // token under JOIN_ALL and one token per character under SPLIT_ALL.
        let entries = [("あ", Upos::PROPN), ("う", Upos::ADJ)];
        for (stage1, want) in
            [(JOIN_ALL, vec!["あいうえ"]), (SPLIT_ALL, vec!["あ", "い", "う", "え"])]
        {
            let segmenter = synthetic_segmenter(Language::Japanese, stage1)
                .with_user_dictionary(tagged_dictionary(&[], &entries, None));
            assert_eq!(segment_checked(&segmenter, "あいうえ"), want, "stage 1 {stage1:?}");
        }
        // Next to a longer word, the segmentation is that of the longer
        // word alone.
        for stage1 in [JOIN_ALL, SPLIT_ALL, AFTER_B_JOINS] {
            let mixed = synthetic_segmenter(Language::Japanese, stage1)
                .with_user_dictionary(tagged_dictionary(&["いう"], &entries, None));
            let longer = synthetic_segmenter(Language::Japanese, stage1)
                .with_user_dictionary(dictionary(&["いう"], None));
            for sentence in ["あいうえ", "うあいう", "あ"] {
                assert_eq!(
                    segment_checked(&mixed, sentence),
                    segment_checked(&longer, sentence),
                    "{sentence:?}, stage 1 {stage1:?}"
                );
            }
        }
    }

    #[test]
    fn test_one_character_tags_beat_every_stage2_path() {
        let baseline = one_character_two_stage_segmenter();
        assert_eq!(
            pos_checked(&baseline, "あいう"),
            owned(&[("あ", Upos::NOUN), ("い", Upos::VERB), ("う", Upos::VERB)])
        );
        // A dictionary of one-character entries only.
        let tagged = one_character_two_stage_segmenter().with_user_dictionary(tagged_dictionary(
            &[],
            &[("あ", Upos::PROPN), ("い", Upos::ADJ), ("う", Upos::SYM)],
            None,
        ));
        assert_eq!(
            pos_checked(&tagged, "あいう"),
            owned(&[("あ", Upos::PROPN), ("い", Upos::ADJ), ("う", Upos::SYM)])
        );
    }

    #[test]
    fn test_one_character_tags_retag_only_exact_tokens() {
        let entries = [("い", Upos::PROPN), ("え", Upos::SYM)];
        let tagged = |stage1, gate| {
            two_stage_segmenter(stage1).with_user_dictionary(tagged_dictionary(&[], &entries, gate))
        };
        // SPLIT_ALL emits every character as a token: the registered
        // characters take their tags, the others keep the tagger's.
        assert_eq!(
            pos_checked(&tagged(SPLIT_ALL, None), "あいうえ"),
            owned(&[
                ("あ", Upos::NOUN),
                ("い", Upos::PROPN),
                ("う", Upos::NOUN),
                ("え", Upos::SYM)
            ])
        );
        // JOIN_ALL emits one token: the characters inside it change nothing.
        assert_eq!(
            pos_checked(&tagged(JOIN_ALL, None), "あいうえ"),
            pos_checked(&two_stage_segmenter(JOIN_ALL), "あいうえ")
        );
        // The gate does not apply to one-character entries, which are
        // never matched.
        assert_eq!(
            pos_checked(&tagged(SPLIT_ALL, Some(0.0)), "あい"),
            owned(&[("あ", Upos::NOUN), ("い", Upos::PROPN)])
        );
    }

    #[test]
    fn test_one_character_tags_change_only_exact_tokens_on_bundled_model() {
        // Differential on the bundled model: one-character entries change
        // no token, and no tag except on the tokens that are exactly a
        // registered character. `で` is a function word whose tag depends
        // on the context, so the override is visible there.
        let entries = [("楓", Upos::PROPN), ("★", Upos::SYM), ("で", Upos::AUX)];
        let plain = Segmenter::with_two_stage_learner(
            Language::Japanese,
            load_two_stage("japanese_pos.model"),
        );
        let tagged = Segmenter::with_two_stage_learner(
            Language::Japanese,
            load_two_stage("japanese_pos.model"),
        )
        .with_user_dictionary(tagged_dictionary(&[], &entries, None));

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let hits = text.lines().filter(|line| line.contains('で'));
        let sentences: Vec<&str> = hits
            .take(80)
            .chain(text.lines().take(100))
            .chain(STRESS_SENTENCES)
            .chain(["楓が笑った。", "★が三つ付いた。", "楓林で★を見た。"])
            .collect();
        let (mut overridden, mut changed) = (0usize, 0usize);
        for sentence in sentences.iter().filter(|s| !s.trim().is_empty()) {
            assert_eq!(tagged.segment(sentence), plain.segment(sentence), "{sentence:?}");
            let want = pos_checked(&plain, sentence);
            let got = pos_checked(&tagged, sentence);
            assert_eq!(got.len(), want.len(), "{sentence:?}");
            for ((word, got_tag), (want_word, want_tag)) in got.iter().zip(&want) {
                assert_eq!(word, want_word, "{sentence:?}");
                match entries.iter().find(|&&(w, _)| w == word) {
                    Some(&(_, pos)) => {
                        assert_eq!(*got_tag, pos, "{word:?} in {sentence:?}");
                        overridden += 1;
                        changed += usize::from(want_tag != got_tag);
                    }
                    None => assert_eq!(got_tag, want_tag, "{word:?} in {sentence:?}"),
                }
            }
        }
        assert!(overridden > 50, "only {overridden} tagged tokens");
        assert!(changed > 0, "the tagger already agreed on every tagged token");

        // The use cases of #276: a one-character name and a symbol missing
        // from the training data.
        assert_eq!(
            pos_checked(&plain, "楓が笑った。")[0],
            ("楓".to_string(), Upos::NOUN),
            "baseline"
        );
        assert_eq!(pos_checked(&tagged, "楓が笑った。")[0], ("楓".to_string(), Upos::PROPN));
        assert_eq!(
            pos_checked(&plain, "★が三つ付いた。")[0],
            ("★".to_string(), Upos::PUNCT),
            "baseline"
        );
        assert_eq!(pos_checked(&tagged, "★が三つ付いた。")[0], ("★".to_string(), Upos::SYM));
    }

    #[test]
    #[ignore = "full-corpus sweep (slow with the string-keyed reference); run explicitly with --ignored"]
    fn test_segment_differential_bocchan_full() {
        // Full-corpus differential net for the packed AdaBoost scorer:
        // every non-empty bocchan line must match the string-keyed
        // reference exactly. Added with the WC merged-row restructuring
        // (#157); japanese.model exercises the WC scatter path (6153 WC
        // features) and the TW pass (42862 TW features, per the #336
        // retraining), and its WC-free and TW-free copies the empty-map
        // skips.
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.len() > 400, "bocchan corpus unexpectedly small: {}", lines.len());
        for (model, learner) in [
            ("japanese.model", load_adaboost("japanese.model")),
            (
                "japanese.model without WC",
                load_adaboost_without("japanese.model", crate::packed_model::WC_IDS),
            ),
            (
                "japanese.model without TW",
                load_adaboost_without("japanese.model", crate::packed_model::TW_IDS),
            ),
        ] {
            let segmenter = Segmenter::with_learner(Language::Japanese, learner);
            let mut diverged = 0usize;
            for line in &lines {
                if segmenter.segment(line) != segmenter.segment_reference(line) {
                    diverged += 1;
                }
            }
            assert_eq!(diverged, 0, "{model}: {diverged} of {} lines diverged", lines.len());
        }
    }

    // ---- Input normalization (#359) ----

    /// The tokens of `segment` in NFC.
    fn nfc_tokens(segmenter: &Segmenter, sentence: &str) -> Vec<String> {
        segment_checked(segmenter, sentence).iter().map(|t| t.nfc().collect()).collect()
    }

    #[test]
    fn test_nfd_input_segments_like_nfc_with_bundled_models() {
        // The examples of the issue: NFD input used to split every
        // decomposed syllable. The tokens now slice the NFD input and, in
        // NFC, are the tokens of the NFC input.
        let mut failures = Vec::new();
        let cases = [
            (Language::Japanese, "japanese.model", "彼が学校へ行きました。"),
            (Language::Korean, "korean.model", "안녕하세요 반갑습니다"),
            (
                Language::Vietnamese,
                "vietnamese.model",
                "Hai nước ký hiệp định hòa bình và hợp tác .",
            ),
        ];
        for (language, model, nfc) in cases {
            let segmenter = Segmenter::with_learner(language, load_adaboost(model));
            let nfd: String = nfc.nfd().collect();
            assert_ne!(nfd, nfc, "{model}: the example has no decomposable character");
            let expected = segment_checked(&segmenter, nfc);
            let got = nfc_tokens(&segmenter, &nfd);
            if got != expected {
                failures.push(format!("{model}: {got:?}, expected {expected:?}"));
            }
            if segmenter.segment(&nfd).concat() != nfd {
                failures.push(format!("{model}: the tokens are not the NFD input"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_vietnamese_tone_placement_segments_like_vtb() {
        // `khoẻ` (tone on the second vowel) segments like VTB's `khỏe`, and
        // keeps its own spelling in the output.
        let segmenter =
            Segmenter::with_learner(Language::Vietnamese, load_adaboost("vietnamese.model"));
        for word in ["khỏe mạnh", "khoẻ mạnh"] {
            assert_eq!(
                segment_checked(&segmenter, &format!("Ông ấy vẫn {word} và vui vẻ.")),
                vec!["Ông", " ", "ấy", " ", "vẫn", " ", word, " ", "và", " ", "vui vẻ", "."]
            );
        }
        // Other languages keep the spelling as given.
        let english = synthetic_segmenter(Language::English, JOIN_ALL);
        let mut buf = SegmentBuffer::new();
        english.segment_into("thuỷ", &mut buf);
        assert!(!buf.rewritten);
    }

    #[test]
    fn test_nfc_runs_stay_whole_when_every_position_splits() {
        // A model that splits after every character: a combining mark that
        // NFC leaves after the composed character (`a` + U+0323 + U+0301 is
        // `ạ` + U+0301) stays with it instead of becoming a token of its
        // own, and a composed character keeps every input character it was
        // made from.
        let mut failures = Vec::new();
        let cases: [(Language, &str, &[&str]); 3] = [
            (Language::Vietnamese, "xa\u{0301}\u{0323}y", &["x", "a\u{0301}\u{0323}", "y"]),
            (Language::Japanese, "か\u{3099}き", &["か\u{3099}", "き"]),
            (
                Language::Korean,
                "\u{1100}\u{1161}\u{11A8}\u{1102}",
                &["\u{1100}\u{1161}\u{11A8}", "\u{1102}"],
            ),
        ];
        for (language, sentence, expected) in cases {
            let segmenter = synthetic_segmenter(language, SPLIT_ALL);
            let got = segment_checked(&segmenter, sentence);
            if got != expected {
                failures.push(format!("{language:?} {sentence:?}: {got:?}, expected {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_precomposed_tibetan_letters_segment_like_nfc() {
        // #416: the six letters NFC decomposes, which older texts have. The
        // boundary before such a letter stays before it.
        let segmenter = Segmenter::with_learner(
            Language::ClassicalTibetan,
            load_adaboost("classical_tibetan.model"),
        );
        let mut failures = Vec::new();
        for letter in ['\u{0F43}', '\u{0F4D}', '\u{0F52}', '\u{0F57}', '\u{0F5C}', '\u{0F69}'] {
            for sentence in [format!("རི་བོ་{letter}་ག་བཞིན་"), format!("།  །{letter}རྨ་ཏ་ཤཱི་ལ་")]
            {
                let nfc: String = sentence.nfc().collect();
                assert_ne!(nfc, sentence);
                let expected = segment_checked(&segmenter, &nfc);
                let got = nfc_tokens(&segmenter, &sentence);
                if got != expected {
                    failures.push(format!("{sentence:?}: {got:?}, expected {expected:?}"));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// A synthetic two-stage segmenter over `stage1` whose lexicon fixes
    /// the tag of a long word (`がぎぐげ`, `INTJ`) and of `y` (`SYM`); the
    /// stage-2 model only knows `NOUN` and `VERB`.
    fn two_stage_with_lexicon(language: Language, stage1: &str) -> Segmenter {
        let mut stage1_learner = AdaBoost::default();
        stage1_learner.load_model_from_reader(stage1.as_bytes()).unwrap();
        let mut stage2 = AveragedPerceptron::new();
        stage2.load_model_from_reader(TAG_STAGE2.as_bytes()).unwrap();
        let lexicon = vec![
            ("がぎぐげ".to_string(), vec![(Upos::INTJ, 5)]),
            ("y".to_string(), vec![(Upos::SYM, 5)]),
        ];
        let learner = TwoStageLearner::from_parts(stage1_learner, stage2, lexicon, 0.99).unwrap();
        Segmenter::with_two_stage_learner(language, learner)
    }

    #[test]
    fn test_pos_tags_of_nfd_input() {
        // A long word (more than SHORT_SURFACE_MAX characters) is looked up
        // by its NFC text, not by the NFD slice of the input.
        let joined = two_stage_with_lexicon(Language::Japanese, JOIN_ALL);
        let nfd: String = "がぎぐげ".nfd().collect();
        assert_eq!(pos_checked(&joined, &nfd), vec![(nfd.clone(), Upos::INTJ)]);
        // The mark left after `ạ` belongs to that word for the tagger too,
        // so `y` alone is looked up (and gets its lexicon tag).
        let split = two_stage_with_lexicon(Language::Vietnamese, SPLIT_ALL);
        let tagged = pos_checked(&split, "xa\u{0301}\u{0323}y");
        assert_eq!(tagged.last(), Some(&("y".to_string(), Upos::SYM)), "{tagged:?}");
        // The bundled Korean model tags NFD input like NFC input.
        let korean =
            Segmenter::with_two_stage_learner(Language::Korean, load_two_stage("korean_pos.model"));
        let sentence = "안녕하세요 반갑습니다";
        let nfc_tags: Vec<Upos> =
            pos_checked(&korean, sentence).into_iter().map(|(_, t)| t).collect();
        let nfd: String = sentence.nfd().collect();
        let nfd_tags: Vec<Upos> = pos_checked(&korean, &nfd).into_iter().map(|(_, t)| t).collect();
        assert_eq!(nfd_tags, nfc_tags);
    }

    #[test]
    fn test_user_dictionary_across_normalization_forms() {
        let mut failures = Vec::new();
        // NFC word, NFD input, and the reverse.
        let nfd_word: String = "がぎ".nfd().collect();
        let nfd_text: String = "がぎく".nfd().collect();
        let cases: [(Language, &str, &str, Vec<String>); 4] = [
            (Language::Japanese, "がぎ", &nfd_text, vec![nfd_word.clone(), "く".to_string()]),
            (
                Language::Japanese,
                &nfd_word,
                "がぎく",
                vec!["がぎ".to_string(), "く".to_string()],
            ),
            // Vietnamese: the two tone placements are one word.
            (
                Language::Vietnamese,
                "hoà bình",
                "ký hòa bình",
                ["k", "ý", " ", "hòa bình"].map(String::from).to_vec(),
            ),
            (
                Language::Vietnamese,
                "hòa bình",
                "ký hoà bình",
                ["k", "ý", " ", "hoà bình"].map(String::from).to_vec(),
            ),
        ];
        for (language, word, sentence, expected) in cases {
            let segmenter = synthetic_segmenter(language, SPLIT_ALL)
                .with_user_dictionary(dictionary(&[word], None));
            let got = segment_checked(&segmenter, sentence);
            if got != expected {
                failures.push(format!("{word:?} on {sentence:?}: {got:?}, expected {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");

        // Tags follow: a Vietnamese segmenter's dictionary answers for both
        // placements, and segment_with_pos applies the tag.
        let segmenter = two_stage_with_lexicon(Language::Vietnamese, SPLIT_ALL)
            .with_user_dictionary(tagged_dictionary(&[], &[("hoà bình", Upos::PROPN)], None));
        let dictionary = segmenter.user_dictionary().unwrap();
        assert_eq!(dictionary.pos("hòa bình"), Some(Upos::PROPN));
        assert_eq!(dictionary.pos("hoà bình"), Some(Upos::PROPN));
        let tagged = pos_checked(&segmenter, "ký hòa bình");
        assert_eq!(tagged.last(), Some(&("hòa bình".to_string(), Upos::PROPN)), "{tagged:?}");
    }
}
