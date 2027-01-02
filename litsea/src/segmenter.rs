//! Text segmentation engine.
//!
//! Defines [`Segmenter`], which finds the words of a text with a [`Model`],
//! and with a POS model their UPOS tags too. It scores through the packed
//! tables of `crate::packed_model` and `crate::packed_two_stage`, which it
//! compiles from the weights of the model.

use crate::emoji::{for_each_inner_gap, has_joiner};
use crate::error::{LitseaError, Result};
#[cfg(test)]
use crate::features::FeatureWriter;
use crate::language::{
    CAPITAL_BIT, Language, OTHER_TYPE_ID, SMALL_BIT, STABLE_BIT, TYPE_BITS, is_capital_letter,
    is_small_letter, is_space,
};
#[cfg(test)]
use crate::model::boundary::BoundaryModel;
use crate::model::{Model, ModelKind};
use crate::normalize::{is_nfc_marked, nfc_with_starts};
use crate::packed_model::{
    PackedModel, SENTINEL_BASE, TAG_B, TAG_O, TAG_U, TemplateSet, qw_key, tw_key,
};
use crate::packed_two_stage::{PackedTwoStageModel, SegmentedSentence};
use crate::syllable::{
    SentenceUnits, SyllableSeparator, Tie, for_each_tie, is_unit_boundary, push_unit_text,
};
use crate::upos::Upos;
use crate::user_dictionary::UserDictionary;

/// `SegmentBuffer::forced` value: the model decides this position.
const FORCE_NONE: u8 = 0;
/// `SegmentBuffer::forced` value: a user-dictionary occurrence forces a
/// boundary here (its first character, or the character after it).
const FORCE_B: u8 = 1;
/// `SegmentBuffer::forced` value: a user-dictionary occurrence forbids a
/// boundary here (a character inside the word), or a capital stands right behind
/// a small letter (#599).
const FORCE_O: u8 = 2;
/// No boundary in the output, as the gap is inside an emoji (#591). The tag
/// history gets the decision of the model all the same, so the rule changes
/// no other gap.
const FORCE_JOIN: u8 = 3;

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
    /// normalized to NFC or rewritten for the language (#359). When
    /// set, `char_starts` may repeat an offset (see
    /// `crate::normalize::nfc_with_starts`) and the text of a word must be
    /// read from `char_codes`.
    rewritten: bool,
    /// Whether every character of the sentence has `STABLE_BIT`, so that none
    /// makes an emoji of several characters (#591) or is a space to separate
    /// (#594).
    stable: bool,
    /// Whether the sentence has a capital right behind a small letter, in a
    /// language that puts no boundary there (#599).
    inner_capitals: bool,
    /// Per-position static-pass score accumulator.
    static_scores: Vec<f64>,
    /// Boundary-tag scratch for the sequential pass (unused on the
    /// pointwise fast path, #183).
    tags: Vec<u8>,
    /// User-dictionary occurrences `(start, end)` in real-character
    /// indices, in start order (#263). Untouched without a dictionary.
    candidates: Vec<(usize, usize)>,
    /// Forced decision per context index (`FORCE_NONE` / `FORCE_B` /
    /// `FORCE_O`) from the user dictionary (#263), for spaces that are always
    /// words of their own (#594), for emoji of several characters (#591) and for
    /// capitals inside a word (#599). Only filled when a sentence has one of the
    /// four.
    forced: Vec<u8>,
    /// Unconstrained sequential-pass scores, scratch for the user
    /// dictionary's gate on tag-dependent models (#263).
    free_scores: Vec<f64>,
    /// The syllable units and runs of spaces of the sentence, and scratch
    /// for their `SY*` feature strings (#333). Untouched unless the model
    /// has syllable features.
    syllable_units: SentenceUnits,
    /// The text of `char_codes` and the byte offset of each character in it,
    /// for the units of `WD1` (#463). Only filled for a sentence that is
    /// `rewritten`, with a model that has the template.
    scored_text: (String, Vec<usize>),
    /// The known words in a unit, for `KW1` and `KW2` (#442). Untouched unless
    /// the model has these templates.
    known_ends: Vec<u64>,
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

/// Adds a sentence's `WD1` (the unit a gap is in, #463) weights to its static
/// scores: one lookup per unit.
///
/// The static pass calls this only for a model with `WD1` weights, and
/// keeps it out of line for the reason given at [`add_qw_scores`].
///
/// # Arguments
/// * `packed` - The model, with `WD1` weights.
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `type_ids` - The sentence's type ids, sentinels included.
/// * `sentence` - The sentence.
/// * `char_starts` - Byte offset of each character, and the length.
/// * `rewritten` - Whether `char_codes` differ from the sentence's own
///   characters (#359); their text is then written to `scored_text`.
/// * `scored_text` - Scratch for that text and the offsets in it.
/// * `static_scores` - The per-position static scores to add to.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn add_wd_scores(
    packed: &PackedModel,
    char_codes: &[u32],
    type_ids: &[u8],
    sentence: &str,
    char_starts: &[usize],
    rewritten: bool,
    scored_text: &mut (String, Vec<usize>),
    static_scores: &mut [f64],
) {
    let end = char_codes.len() - 3;
    let codes = &char_codes[3..end];
    let (text, starts) = if rewritten {
        let (text, starts) = scored_text;
        text.clear();
        starts.clear();
        for &code in codes {
            starts.push(text.len());
            text.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        starts.push(text.len());
        (text.as_str(), starts.as_slice())
    } else {
        (sentence, char_starts)
    };
    packed
        .wd
        .add_scores(codes, &type_ids[3..end], text, starts, &mut static_scores[3..end]);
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

/// Puts a boundary on both sides of every space (#594), in a language whose
/// words have none inside ([`Language::separate_spaces`]). A gap the user
/// dictionary already forced keeps its decision.
///
/// # Arguments
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `forced` - The forced decision of each position; reset to no
///   decision first unless `has_forced`.
/// * `has_forced` - Whether `forced` already holds the sentence's
///   user-dictionary decisions.
///
/// # Returns
/// Whether `forced` holds decisions of the sentence now.
// Out of line for the reason given at `add_qw_scores`.
#[inline(never)]
fn force_separate_spaces(char_codes: &[u32], forced: &mut Vec<u8>, has_forced: bool) -> bool {
    if !has_forced {
        forced.clear();
        forced.resize(char_codes.len(), FORCE_NONE);
    }
    let codes = &char_codes[3..char_codes.len() - 3];
    for (k, _) in codes.iter().enumerate().filter(|&(_, &code)| is_space(code)) {
        // The gaps before and after it. Those at the edges of the sentence are
        // never read.
        for gap in [k + 3, k + 4] {
            if forced[gap] == FORCE_NONE {
                forced[gap] = FORCE_B;
            }
        }
    }
    true
}

/// Returns whether a sentence has a capital right behind a small letter (#599).
/// Like the test for `STABLE_BIT`, it looks at all the characters without a
/// branch, which the compiler turns into vector instructions.
///
/// # Arguments
/// * `entries` - The sentence's entries of the character table
///   (`Language::char_type_entry`), without sentinels. They have the two bits only
///   in a language that puts no boundary there.
fn has_inner_capital(entries: &[u8]) -> bool {
    const { assert!(SMALL_BIT << 1 == CAPITAL_BIT) };
    let pairs = entries.iter().zip(entries.iter().skip(1));
    pairs.fold(0, |any, (&before, &after)| any | (before << 1) & after) & CAPITAL_BIT != 0
}

/// Returns whether the character at a position is a capital and the one before it
/// a small letter (#599).
#[inline]
fn is_inner_capital(char_codes: &[u32], i: usize) -> bool {
    let is = |code: u32, case: fn(char) -> bool| char::from_u32(code).is_some_and(case);
    is(char_codes[i], is_capital_letter) && is(char_codes[i - 1], is_small_letter)
}

/// Forbids a boundary in front of every capital right behind a small letter
/// (#599), in a language where it is always inside a word
/// ([`Language::capitals_inside_words`]). A gap the user dictionary already
/// forced keeps its decision.
///
/// # Arguments
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `forced` - The forced decision of each position; reset to no
///   decision first unless `has_forced`.
/// * `has_forced` - Whether `forced` already holds decisions of the sentence.
///
/// # Returns
/// Whether `forced` holds decisions of the sentence now.
// Out of line for the reason given at `add_qw_scores`.
#[inline(never)]
fn force_inner_capitals(char_codes: &[u32], forced: &mut Vec<u8>, has_forced: bool) -> bool {
    if !has_forced {
        forced.clear();
        forced.resize(char_codes.len(), FORCE_NONE);
    }
    for (i, slot) in forced.iter_mut().enumerate().take(char_codes.len() - 3).skip(4) {
        if *slot == FORCE_NONE && is_inner_capital(char_codes, i) {
            *slot = FORCE_O;
        }
    }
    true
}

/// Forbids a boundary inside an emoji of several characters (#591). A gap that
/// is already forced, by the user dictionary or next to a space, keeps its
/// decision.
///
/// # Arguments
/// * `char_codes` - The sentence's character codes, sentinels included.
/// * `forced` - The forced decision of each position; reset to no
///   decision first unless `has_forced`.
/// * `has_forced` - Whether `forced` already holds decisions of the sentence.
///
/// # Returns
/// Whether `forced` holds decisions of the sentence now.
// Out of line for the reason given at `add_qw_scores`.
#[inline(never)]
fn force_whole_emoji(char_codes: &[u32], forced: &mut Vec<u8>, has_forced: bool) -> bool {
    let codes = &char_codes[3..char_codes.len() - 3];
    if !has_joiner(codes) {
        return has_forced;
    }
    if !has_forced {
        forced.clear();
        forced.resize(char_codes.len(), FORCE_NONE);
    }
    let chars = codes
        .iter()
        .map(|&code| char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
    for_each_inner_gap(chars, |index| {
        let slot = &mut forced[index + 3];
        if *slot == FORCE_NONE {
            *slot = FORCE_JOIN;
        }
    });
    true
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

/// Finds the words of a text with a [`Model`], and with a POS model their
/// UPOS tags too: [`segment`](Self::segment) gives the words, and
/// [`segment_with_pos`](Self::segment_with_pos) the words and the tags.
///
/// # Example
/// ```
/// use std::path::Path;
///
/// use litsea::{Model, Segmenter};
///
/// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
/// let segmenter = Segmenter::new(Model::open(&models.join("japanese.model"))?);
/// assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
#[derive(Debug)]
pub struct Segmenter {
    language: Language,
    /// The weights that decide where words start.
    packed: PackedModel,
    /// The bias of these weights.
    bias: f64,
    /// The weights and the lexicon that give words their tags. Only of a POS
    /// model.
    two_stage: Option<PackedTwoStageModel>,
    /// Optional user dictionary (#263): registered words that
    /// [`segment_into`](Self::segment_into) emits as single tokens by
    /// forcing the boundary decisions at their edges and inside them.
    /// `None` (or an empty dictionary) leaves the hot path untouched.
    user_dictionary: Option<UserDictionary>,
    /// What `packed` is compiled from.
    #[cfg(test)]
    reference: Reference,
}

/// The features and their weights as strings: what the packed tables must
/// score alike.
#[cfg(test)]
#[derive(Debug)]
struct Reference {
    writer: FeatureWriter,
    model: BoundaryModel,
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
    /// Makes a segmenter of a model.
    ///
    /// # Arguments
    /// * `model` - The model.
    ///
    /// # Returns
    /// A segmenter for the language of the model, without a user dictionary.
    #[must_use]
    pub fn new(model: Model) -> Self {
        Self::with_templates(model.language().templates(), &model)
    }

    /// [`new`](Self::new) with other templates than those of the language, so
    /// that tests can score template groups whatever the languages use.
    fn with_templates(templates: TemplateSet, model: &Model) -> Self {
        let language = model.language();
        Segmenter {
            language,
            packed: PackedModel::build(language, templates, model.boundary()),
            bias: model.bias(),
            two_stage: model.tagger().map(|tagger| PackedTwoStageModel::build(language, tagger)),
            user_dictionary: None,
            #[cfg(test)]
            reference: Reference {
                writer: FeatureWriter::with_templates(language, templates),
                model: model.boundary().clone(),
            },
        }
    }

    /// Returns the language of the model.
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// Returns the kind of the model: only with [`ModelKind::Pos`] can the
    /// segmenter [tag words](Self::segment_with_pos).
    #[must_use]
    pub fn kind(&self) -> ModelKind {
        match self.two_stage {
            None => ModelKind::Segmentation,
            Some(_) => ModelKind::Pos,
        }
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
    /// use std::path::Path;
    ///
    /// use litsea::{Model, Segmenter, UserDictionary};
    ///
    /// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
    /// let segmenter = Segmenter::new(Model::open(&models.join("japanese.model"))?);
    /// assert_eq!(segmenter.segment("雪だるまを作る"), ["雪", "だる", "ま", "を", "作る"]);
    ///
    /// let segmenter = segmenter.with_user_dictionary(UserDictionary::from_words(["雪だるま"]));
    /// assert_eq!(segmenter.segment("雪だるまを作る"), ["雪だるま", "を", "作る"]);
    /// # Ok::<(), litsea::LitseaError>(())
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
    /// A Vietnamese, a Persian, a Hebrew, a Turkish or a Romanian segmenter brings
    /// the dictionary's words to the form it gives its input (#359; see
    /// [`UserDictionary`]), which rebuilds the dictionary once.
    ///
    /// # Arguments
    /// * `dictionary` - `Some(dictionary)` to apply it, `None` to segment
    ///   with the model alone.
    pub fn set_user_dictionary(&mut self, dictionary: Option<UserDictionary>) {
        self.user_dictionary = dictionary.map(|dictionary| match self.language.rewrite() {
            Some(rewrite) => dictionary.with_rewrite(rewrite),
            None => dictionary,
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

    /// Returns the type of a character in the language of the model
    /// ([`Language::char_type`]).
    ///
    /// # Arguments
    /// * `c` - The character to classify.
    ///
    /// # Returns
    /// The type code of the character; `"O"` (other) if no class of the
    /// language has it.
    #[must_use]
    pub fn char_type(&self, c: char) -> &'static str {
        self.language.char_type(c)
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
    /// merged), and then rewritten if the language says so
    /// ([`Language::rewrite`]): in Vietnamese the tone mark of an open syllable
    /// ending in `oa`, `oe` or `uy` moves to the first vowel, in Persian the
    /// Arabic letters `ي`, `ى` and `ك` become `ی` and `ک`, in Hebrew and
    /// Turkish the gershayim, the geresh and the curly quotation marks become the
    /// ASCII ones, and in Romanian the letters with a cedilla become those with a
    /// comma below. `buf.rewritten` records whether either changed anything.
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
        // The entries carry STABLE_BIT for stable BMP characters and the case of
        // the letters; testing and clearing the bits over the whole sentence
        // keeps the loop above as cheap as a plain type lookup.
        let real = &mut buf.type_ids[3..];
        buf.stable = real.iter().fold(STABLE_BIT, |all, &entry| all & entry) != 0;
        let nfc = buf.stable
            || is_nfc_marked(buf.char_codes[3..].iter().zip(real.iter()).map(|(&code, &entry)| {
                let ch = char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER);
                (ch, entry & STABLE_BIT != 0)
            }));
        buf.inner_capitals = has_inner_capital(real);
        real.iter_mut().for_each(|entry| *entry &= TYPE_BITS);
        if !nfc {
            buf.char_codes.truncate(3);
            buf.type_ids.truncate(3);
            buf.char_starts.clear();
            let (codes, types, starts) =
                (&mut buf.char_codes, &mut buf.type_ids, &mut buf.char_starts);
            buf.rewritten = nfc_with_starts(text, |ch, start| {
                starts.push(start);
                codes.push(u32::from(ch));
                types.push(self.language.char_type_entry(ch));
            });
            // A mark between the two letters can be gone now.
            let real = &mut buf.type_ids[3..];
            buf.inner_capitals = has_inner_capital(real);
            real.iter_mut().for_each(|entry| *entry &= TYPE_BITS);
        }
        buf.char_starts.push(text.len());
        if self.language.rewrite().is_some_and(|rewrite| rewrite(&mut buf.char_codes[3..])) {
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
    /// No attribute strings are constructed.
    /// If the sentence is empty, it returns an empty vector.
    ///
    /// # Example
    /// ```
    /// use std::path::Path;
    ///
    /// use litsea::{Model, Segmenter};
    ///
    /// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
    /// let segmenter = Segmenter::new(Model::open(&models.join("japanese.model"))?);
    /// assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
    /// # Ok::<(), litsea::LitseaError>(())
    /// ```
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
    /// on (issue #359): in Unicode NFC, and in some languages with a few
    /// characters replaced. In Vietnamese, for example, the tone mark of an
    /// open syllable ending in `oa`, `oe` or `uy` is on the first vowel, and
    /// in Hebrew and Turkish the curly quotation marks are the ASCII ones.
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
    /// use std::path::Path;
    ///
    /// use litsea::{Model, SegmentBuffer, Segmenter};
    ///
    /// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
    /// let segmenter = Segmenter::new(Model::open(&models.join("japanese.model"))?);
    ///
    /// let sentence = "これはテストです。";
    /// let mut buf = SegmentBuffer::new();
    /// let tokens: Vec<&str> = segmenter
    ///     .segment_into(sentence, &mut buf)
    ///     .iter()
    ///     .map(|&(start, end)| &sentence[start..end])
    ///     .collect();
    /// assert_eq!(tokens, ["これ", "は", "テスト", "です", "。"]);
    /// # Ok::<(), litsea::LitseaError>(())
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

        let bias = self.bias;
        let packed = &self.packed;
        {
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
            // WD1 (the unit a gap is in, #463), out of line (see
            // add_wd_scores). The table is empty unless the language uses WD1,
            // so other models pay one check per sentence.
            if !packed.wd.is_empty() {
                add_wd_scores(
                    packed,
                    char_codes,
                    type_ids,
                    sentence,
                    char_starts,
                    buf.rewritten,
                    &mut buf.scored_text,
                    static_scores,
                );
            }
            // KW1 and KW2 (whether the parts of that unit are known words,
            // #442), out of line. As for WD1, other models pay one check per
            // sentence. The words of the user dictionary are known too.
            if !packed.kw.is_empty() {
                let real = 3..n - 3;
                packed.kw.add_scores(
                    &char_codes[real.clone()],
                    &type_ids[real.clone()],
                    self.user_dictionary.as_ref().filter(|d| d.forces_boundaries()),
                    &mut buf.known_ends,
                    &mut static_scores[real],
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
                // because `is_syllable_char` answers the Latin, Cyrillic and
                // Hangul letters without the Unicode tables.
                if self.language.user_words_at_unit_boundaries() {
                    let marks = self.language.templates().unit_marks;
                    for s in (0..m).filter(|&s| is_unit_boundary(real_codes, s, marks)) {
                        dictionary.matches_from(real_codes, s, |e| {
                            if is_unit_boundary(real_codes, e, marks) {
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
                        // Next to a space that is always a word of its own, the
                        // decision is a boundary, whatever the model says (#594).
                        // In front of a capital behind a small letter, it is
                        // none (#599), not even for a score of 0.
                        let separate = !buf.stable && self.language.separate_spaces();
                        let inner_capitals = buf.inner_capitals;
                        let free = |i: usize, score: f64| -> f64 {
                            if separate && (is_space(char_codes[i - 1]) || is_space(char_codes[i]))
                            {
                                score.abs()
                            } else if inner_capitals && is_inner_capital(char_codes, i) {
                                -score.abs().max(f64::MIN_POSITIVE)
                            } else {
                                score
                            }
                        };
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
                                let score = free(i, tag_score(i, p1, p2, p3));
                                free_scores[i] = score;
                                tags.push(if score >= 0.0 { TAG_B } else { TAG_O });
                            }
                        }
                        let free_scores = &buf.free_scores;
                        let free_score = |i: usize| -> f64 {
                            if packed.has_tag_features {
                                free_scores[i]
                            } else {
                                free(i, bias + static_scores[i])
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

            if !buf.stable {
                if self.language.separate_spaces() {
                    has_forced = force_separate_spaces(char_codes, &mut buf.forced, has_forced);
                }
                has_forced = force_whole_emoji(char_codes, &mut buf.forced, has_forced);
            }
            if buf.inner_capitals {
                has_forced = force_inner_capitals(char_codes, &mut buf.forced, has_forced);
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
                        tags.push(if boundary { TAG_B } else { TAG_O });
                        if boundary && forced[i] != FORCE_JOIN {
                            ranges.push((char_starts[word_start], char_starts[i - 3]));
                            word_start = i - 3;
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
                        FORCE_O | FORCE_JOIN => false,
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
        }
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
        let Reference { writer, model } = &self.reference;
        let (chars, types) = writer.sentence_context(sentence);
        let known = |part: &str, _: &std::ops::Range<usize>| {
            model.words().binary_search_by(|word| word.as_str().cmp(part)).is_ok()
        };
        let bias = model.bias();
        // No boundary inside an emoji of several characters (#591).
        let mut inner_gaps = Vec::new();
        let real = chars[3..chars.len() - 3].iter().flat_map(|c| c.chars());
        for_each_inner_gap(real, |index| inner_gaps.push(index + 3));
        // Nor in front of a capital right behind a small letter (#599).
        let is_inner_capital = |i: usize| {
            self.language.capitals_inside_words()
                && chars[i].chars().all(is_capital_letter)
                && chars[i - 1].chars().all(is_small_letter)
        };
        // Joint decision of the two gaps around a space (#333), on
        // pointwise models: every margin first, then the ties.
        let joint = self.language.joint_spaces() && !self.packed.has_tag_features;
        if joint && let Some(space) = self.language.space_type_id() {
            let n = chars.len();
            let space_code = self.language.type_codes()[usize::from(space)];
            let tags = vec!["U"; n];
            let mut margins = vec![0.0f64; n];
            for (i, margin) in margins.iter_mut().enumerate().take(n - 3).skip(4) {
                let mut score = bias;
                writer.write_attributes(i, &tags, &chars, &types, &known, &mut |attr| {
                    score += model.weight(attr);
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
            for gap in inner_gaps.into_iter().chain((4..n - 3).filter(|&i| is_inner_capital(i))) {
                margins[gap] = f64::NEG_INFINITY;
            }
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
        // In the languages whose words have no space inside, a space is always
        // a word of its own (#594).
        if self.language.separate_spaces() {
            let is_space = |i: usize| chars[i].chars().all(char::is_whitespace);
            for (i, forced) in forced_boundary.iter_mut().enumerate().take(chars.len() - 3).skip(4)
            {
                *forced = is_space(i - 1) || is_space(i);
            }
        }
        let mut tags: Vec<&'static str> = Vec::with_capacity(chars.len());
        tags.extend_from_slice(&["U"; 4]);

        let mut result = Vec::new();
        let mut word = chars[3].to_string();
        for (i, ch) in chars.iter().enumerate().take(chars.len() - 3).skip(4) {
            let mut score = bias;
            writer.write_attributes(i, &tags, &chars, &types, &known, &mut |attr| {
                score += model.weight(attr);
            });
            let boundary = forced_boundary[i] || (score >= 0.0 && !is_inner_capital(i));
            tags.push(if boundary { "B" } else { "O" });
            if boundary && !inner_gaps.contains(&i) {
                result.push(std::mem::take(&mut word));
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
    /// (candidate-masked argmax) and unknown surfaces (full argmax). A word
    /// that is whitespace alone is [`Upos::X`], without the lexicon and the
    /// tagger (issue #597).
    ///
    /// With a user dictionary whose words carry UPOS tags
    /// ([`UserDictionary::add_with_pos`], issue #264), every word whose
    /// surface is a tagged dictionary word, be it whitespace or not, gets the
    /// registered tag instead, ahead of the lexicon and the tagger; every other
    /// word keeps its tag. A one-character entry (issue #276) retags only the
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
    /// Returns [`LitseaError::PosUnavailable`] if the model is not a POS model
    /// ([`kind`](Self::kind)) and the sentence is not empty.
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
    /// empty sentence, whatever the kind of the model.
    ///
    /// # Errors
    /// Returns [`LitseaError::PosUnavailable`] if the model is not a POS model
    /// ([`kind`](Self::kind)) and the sentence is not empty.
    ///
    /// # Example
    /// ```
    /// use std::path::Path;
    ///
    /// use litsea::{Model, SegmentBuffer, Segmenter};
    ///
    /// let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
    /// let segmenter = Segmenter::new(Model::open(&models.join("japanese_pos.model"))?);
    ///
    /// let sentence = "これはテストです。";
    /// let mut buf = SegmentBuffer::new();
    /// let (ranges, tags) = segmenter.segment_with_pos_into(sentence, &mut buf)?;
    /// let tagged: Vec<String> = ranges
    ///     .iter()
    ///     .zip(tags)
    ///     .map(|(&(start, end), tag)| format!("{}/{}", &sentence[start..end], tag))
    ///     .collect();
    /// assert_eq!(tagged, ["これ/PRON", "は/ADP", "テスト/NOUN", "です/AUX", "。/PUNCT"]);
    /// # Ok::<(), litsea::LitseaError>(())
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
        let packed = self.two_stage.as_ref().ok_or(LitseaError::PosUnavailable)?;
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
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use unicode_normalization::UnicodeNormalization;

    use crate::bundled;
    use crate::model::tagger::{LexiconEntry, TaggerModel};
    use crate::normalize::normalize_words;
    use crate::packed_model::{Slot, TEMPLATES};

    /// A segmenter without a feature: every character is a word.
    fn untrained(language: Language) -> Segmenter {
        synthetic_segmenter(language, "0.0\n")
    }

    #[test]
    fn test_char_type_japanese() {
        let segmenter = untrained(Language::Japanese);

        assert_eq!(segmenter.char_type('あ'), "I"); // Hiragana
        assert_eq!(segmenter.char_type('漢'), "H"); // Kanji
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('A'), "A"); // Latin
        assert_eq!(segmenter.char_type('1'), "N"); // Digit
        assert_eq!(segmenter.char_type('@'), "O"); // Not matching any pattern
    }

    #[test]
    fn test_char_type_chinese() {
        let segmenter = untrained(Language::Chinese);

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
        let segmenter = untrained(Language::Korean);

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
        let segmenter = untrained(Language::English);

        assert_eq!(segmenter.char_type('T'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('t'), "A"); // Lowercase
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('\''), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('.'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('5'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_thai() {
        let segmenter = untrained(Language::Thai);

        assert_eq!(segmenter.char_type('ก'), "C"); // Consonant
        assert_eq!(segmenter.char_type('เ'), "L"); // Leading vowel
        assert_eq!(segmenter.char_type('า'), "F"); // Following vowel
        assert_eq!(segmenter.char_type('\u{0E48}'), "M"); // Tone mark (combining)
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('๕'), "N"); // Thai digit
        assert_eq!(segmenter.char_type('ฯ'), "P"); // Paiyannoi
        assert_eq!(segmenter.char_type('字'), "A"); // Another script
    }

    #[test]
    fn test_char_type_vietnamese() {
        // English's types (#333).
        let segmenter = untrained(Language::Vietnamese);

        assert_eq!(segmenter.char_type('V'), "U"); // ASCII uppercase
        assert_eq!(segmenter.char_type('a'), "A"); // ASCII lowercase
        assert_eq!(segmenter.char_type('ơ'), "O"); // Letter with a diacritic
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('.'), "P"); // Punctuation
    }

    #[test]
    fn test_char_type_classical_chinese() {
        // Chinese's types (#334).
        let segmenter = untrained(Language::ClassicalChinese);

        assert_eq!(segmenter.char_type('不'), "F"); // Modern function word
        assert_eq!(segmenter.char_type('之'), "C"); // CJK Unified
        assert_eq!(segmenter.char_type('㐀'), "X"); // CJK Extension A
        assert_eq!(segmenter.char_type('。'), "P"); // Punctuation
        assert_eq!(segmenter.char_type('\u{2365C}'), "O"); // Above the BMP
    }

    #[test]
    fn test_char_type_cantonese() {
        // Chinese's types with Cantonese function words in "F" (#382).
        let segmenter = untrained(Language::Cantonese);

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
        let segmenter = untrained(Language::Lao);

        assert_eq!(segmenter.char_type('ກ'), "C"); // Consonant
        assert_eq!(segmenter.char_type('ເ'), "L"); // Leading vowel
        assert_eq!(segmenter.char_type('າ'), "F"); // Following vowel
        assert_eq!(segmenter.char_type('\u{0EC8}'), "M"); // Tone mark (combining)
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('໕'), "N"); // Lao digit
        assert_eq!(segmenter.char_type('ໆ'), "P"); // Ko la
        assert_eq!(segmenter.char_type('ก'), "A"); // Another script
        assert_eq!(segmenter.char_type('字'), "A"); // Another script
    }

    #[test]
    fn test_char_type_classical_tibetan() {
        // The letters and the signs on them are one class; the tsheg that
        // ends a syllable has its own (#416).
        let segmenter = untrained(Language::ClassicalTibetan);

        assert_eq!(segmenter.char_type('ཀ'), "C"); // Consonant
        assert_eq!(segmenter.char_type('\u{0F72}'), "C"); // Vowel sign i (combining)
        assert_eq!(segmenter.char_type('\u{0FB1}'), "C"); // Subjoined ya (combining)
        assert_eq!(segmenter.char_type('་'), "T"); // Tsheg
        assert_eq!(segmenter.char_type('།'), "P"); // Shad
        assert_eq!(segmenter.char_type(' '), "W"); // Space
        assert_eq!(segmenter.char_type('༣'), "N"); // Tibetan digit
        assert_eq!(segmenter.char_type('ก'), "A"); // Another script
        assert_eq!(segmenter.char_type('字'), "A"); // Another script
    }

    #[test]
    fn test_char_type_spanish() {
        // French's types (#474): letters with diacritics are letters, and
        // the inverted marks are "O".
        let segmenter = untrained(Language::Spanish);

        assert_eq!(segmenter.char_type('ñ'), "A"); // Lowercase
        assert_eq!(segmenter.char_type('Á'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('»'), "P"); // Guillemet
        assert_eq!(segmenter.char_type('¿'), "O"); // Inverted mark
        assert_eq!(segmenter.char_type('\u{202F}'), "W"); // Narrow no-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_portuguese() {
        // French's types (#465): letters with diacritics are letters, and
        // the ordinal signs are "O".
        let segmenter = untrained(Language::Portuguese);

        assert_eq!(segmenter.char_type('ã'), "A"); // Lowercase
        assert_eq!(segmenter.char_type('Õ'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('»'), "P"); // Guillemet
        assert_eq!(segmenter.char_type('º'), "O"); // Ordinal sign
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_romanian() {
        // French's types (#466): letters with diacritics are letters.
        let segmenter = untrained(Language::Romanian);

        assert_eq!(segmenter.char_type('ț'), "A"); // Comma below
        assert_eq!(segmenter.char_type('Ş'), "U"); // Cedilla
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('„'), "P"); // Low quotation mark
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_dutch() {
        // French's types (#432): letters with diacritics are letters.
        let segmenter = untrained(Language::Dutch);

        assert_eq!(segmenter.char_type('ë'), "A"); // Diaeresis
        assert_eq!(segmenter.char_type('Ĳ'), "U"); // IJ as one character
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('„'), "P"); // Low quotation mark
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('\''), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Curly apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_czech() {
        // A type of its own for the small letters with a diacritic (#430).
        let segmenter = untrained(Language::Czech);

        assert_eq!(segmenter.char_type('ř'), "D"); // Caron
        assert_eq!(segmenter.char_type('ů'), "D"); // Ring
        assert_eq!(segmenter.char_type('r'), "A"); // Letter
        assert_eq!(segmenter.char_type('ü'), "A"); // A letter of another language
        assert_eq!(segmenter.char_type('Ř'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('„'), "P"); // Low quotation mark
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_char_type_russian() {
        // Cyrillic letters are letters, as the Latin ones are (#467); the
        // numero sign and the stress mark are "O".
        let segmenter = untrained(Language::Russian);

        assert_eq!(segmenter.char_type('ё'), "A"); // Lowercase
        assert_eq!(segmenter.char_type('Й'), "U"); // Uppercase
        assert_eq!(segmenter.char_type('z'), "A"); // Latin letter
        assert_eq!(segmenter.char_type('-'), "P"); // Hyphen
        assert_eq!(segmenter.char_type('»'), "P"); // Guillemet
        assert_eq!(segmenter.char_type('№'), "O"); // Numero sign
        assert_eq!(segmenter.char_type('\u{0301}'), "A"); // Stress mark
        assert_eq!(segmenter.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(segmenter.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(segmenter.char_type('7'), "N"); // Digit
        assert_eq!(segmenter.char_type('字'), "U"); // Another script
    }

    #[test]
    fn test_segment() {
        let sentence = "これはテストです。";

        let segmenter = Segmenter::new(open("japanese.model"));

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
    fn test_segment_empty_sentence() {
        let segmenter = untrained(Language::Japanese);
        let result = segmenter.segment("");
        assert!(result.is_empty());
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

    /// Opens a bundled model.
    fn open(name: &str) -> Model {
        Model::open(&bundled::root().join("models").join(name)).unwrap()
    }

    /// The reference reads its input as given, while `segment` scores the
    /// NFC form (#359), so the reference gets the NFC form and the tokens of
    /// `segment`, which slice the input, are compared in NFC. (None of the
    /// sentences has a Vietnamese tone mark that `segment` would move.)
    fn assert_segment_matches_reference(segmenter: &Segmenter, sentences: &[&str]) {
        for sentence in sentences.iter().chain(&MIXED_SENTENCES) {
            let tokens: Vec<String> =
                segmenter.segment(sentence).iter().map(|t| t.nfc().collect()).collect();
            let nfc: String = sentence.nfc().collect();
            assert_eq!(
                tokens,
                segmenter.segment_reference(&nfc),
                "packed segment() diverged from the string-keyed reference for {sentence:?}"
            );
        }
        // No model cuts an emoji of several characters (#591).
        for emoji in EMOJI {
            for sentence in
                [emoji.to_string(), format!("a {emoji} b"), format!("字{emoji}{emoji}。")]
            {
                let tokens = segmenter.segment(&sentence);
                let whole = tokens.iter().map(|token| token.matches(emoji).count()).sum::<usize>();
                assert_eq!(whole, sentence.matches(emoji).count(), "{sentence}: {tokens:?}");
            }
        }
    }

    /// Emoji of several characters: a skin tone, a variation selector, a
    /// keycap, a flag, and parts with joiners between them.
    const EMOJI: [&str; 6] = ["👍🏽", "❤️", "1️⃣", "🇯🇵", "👨‍👩‍👧", "🏳️‍🌈"];

    /// Sentences for the models of every language: words of other scripts,
    /// emoji and other symbols (#591).
    const MIXED_SENTENCES: [&str; 4] = [
        "Сергей Иванов, Δημήτρης и שרה 서울에서 서울 मुंबई কলকাতা สวัสดี ጤና",
        "👍🏽👍 🇯🇵🇫🇷 1️⃣2️⃣ 👨‍👩‍👧! ❤️ 🏳️‍🌈. ✓ →← €5 ℃ 🅰",
        "佐々木さんはDvořákとΔημήτρηςが好き👍🏽。",
        "ශ්‍රී ලංකා. श्‍। \u{200D}a \u{FE0F} 🇯",
    ];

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
        let full = Segmenter::new(open("japanese.model"));
        assert!(!full.packed.wc.is_empty() && !full.packed.tw.is_empty());
        let without_wc =
            Segmenter::new(open_without("japanese.model", crate::packed_model::WC_IDS));
        assert!(
            without_wc.packed.wc.is_empty() && !without_wc.packed.tw.is_empty(),
            "WC features must be filtered out"
        );
        let without_tw =
            Segmenter::new(open_without("japanese.model", crate::packed_model::TW_IDS));
        assert!(
            !without_tw.packed.wc.is_empty() && without_tw.packed.tw.is_empty(),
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
        let segmenter = Segmenter::new(open("chinese.model"));
        assert!(!segmenter.packed.wc.is_empty() && segmenter.packed.tw.is_empty());
        assert_segment_matches_reference(&segmenter, &sentences);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    #[test]
    fn test_segment_differential_korean_model() {
        let sentences =
            ["이것은 테스트입니다.", "나는 고양이를 좋아한다.", "한국어 형태소 분석기.", "글"];
        let segmenter = Segmenter::new(open("korean.model"));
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
        let segmenter = Segmenter::new(open("english.model"));
        assert!(!segmenter.packed.has_tag_features && !segmenter.packed.tw.is_empty());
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
        let segmenter = Segmenter::new(open("thai.model"));
        let p = &segmenter.packed;
        assert!(p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && !p.qw.is_empty());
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
        let segmenter = Segmenter::new(open("classical_chinese.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty());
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
        let segmenter = Segmenter::new(open("cantonese.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && !p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty());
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
        let segmenter = Segmenter::new(open("spanish.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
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
        let segmenter = Segmenter::new(open("portuguese.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
        assert_segment_matches_reference(&segmenter, &PORTUGUESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Romanian sentences for the packed-path tests (#466): words joined by a
    /// hyphen, a letter and a combining mark, text without diacritics, low
    /// quotation marks, a title and two sentences, numbers, a run of two spaces,
    /// a tab, spaces at both ends and a single character.
    const ROMANIAN_SENTENCES: [&str; 9] = [
        "S-a dus într-o zi să-l vadă.",
        "Luându-i cartea, n-a spus nimic.",
        "Oras\u{0326}ul s\u{0326}i t\u{0326}ara",
        "S-a facut si m-am dus sa-i spun.",
        "„Da”, a răspuns dl. Popescu. Ea a plecat.",
        "În secolul al XIX-lea, 35% din 1.250,5 km (275/2004).",
        "două  spații\tși tabulator",
        " ȚARĂ 1990 ",
        "ă",
    ];

    #[test]
    fn test_segment_differential_romanian_models() {
        // romanian.model is tag-free with TW rows and no WC or QW rows (#466);
        // romanian_pos.model has them in stage 1 next to the tag features.
        for (name, tagged) in [("romanian.model", false), ("romanian_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &ROMANIAN_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &ROMANIAN_SENTENCES);
        }
    }

    /// Dutch sentences for the packed-path tests (#432): words that start with an
    /// apostrophe or have one, quotation marks of four kinds, abbreviations, a
    /// letter and a combining mark, numbers, a run of two spaces, a tab, spaces
    /// at both ends and a single character.
    const DUTCH_SENTENCES: [&str; 9] = [
        "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi.",
        "‘s Morgens kocht zij twee foto’s, ’s middags één.",
        "„Kom!” zei ze, ‘nu’ of \"straks\".",
        "Hij zei: ,,Dat is waar'', en ging weg.",
        "Zie blz. 12 (okt. 1990): 3,5%, 20-40 euro, 300\u{00A0}m.",
        "De Belgie\u{0308}n en de zeee\u{0308}n",
        "twee  spaties\ten tab",
        " IJSLAND 1990 ",
        "ë",
    ];

    #[test]
    fn test_segment_differential_dutch_models() {
        // dutch.model is tag-free with TW rows and no WC or QW rows (#432);
        // dutch_pos.model has them in stage 1 next to the tag features.
        for (name, tagged) in [("dutch.model", false), ("dutch_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &DUTCH_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &DUTCH_SENTENCES);
        }
    }

    /// Czech sentences for the packed-path tests (#430): abbreviations and
    /// ordinals, hyphens, letters next to digits, a decimal and a number with
    /// spaces, quotation marks of three kinds, text without diacritics, a letter
    /// and a combining mark, a run of two spaces, a tab, spaces at both ends
    /// and a single character.
    const CZECH_SENTENCES: [&str; 9] = [
        "Dne 31. října se zeptal, je-li to pravda.",
        "„Kdo?“ řekl např. dr. Novák, ‚nikdo‘ a »nic«.",
        "Má 25 000 korun, 1,5 % a 300\u{00A0}km/h.",
        "53letý jezdec F1 vyhrál 6:2 v letech 1998–2005.",
        "Prilis zlutoucky kun upel dabelske ody.",
        "Pr\u{030C}i\u{0301}lis\u{030C} z\u{030C}lut\u{030C}ouc\u{030C}ky\u{0301} ku\u{030A}n\u{030C}",
        "dvě  mezery\ta tabulátor",
        " ČSFD 1990 ",
        "ř",
    ];

    #[test]
    fn test_segment_differential_czech_models() {
        // czech.model is tag-free without WC, TW or QW rows (#430);
        // czech_pos.model has the tag features in stage 1.
        for (name, tagged) in [("czech.model", false), ("czech_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &CZECH_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &CZECH_SENTENCES);
        }
    }

    /// Italian sentences for the packed-path tests (#446): elisions with both
    /// apostrophes, pronouns written together with a verb, abbreviations, a
    /// percentage, a range and a time, a compound with a hyphen, quotation marks
    /// of three kinds, an apostrophe for an accent, a letter and a combining
    /// mark, a run of two spaces, a tab, spaces at both ends and a single
    /// character.
    const ITALIAN_SENTENCES: [&str; 9] = [
        "Dopo l'esame il dott. Rossi vuole andarsene.",
        "«C’è un’altra idea», disse “Anna”: \"dirglielo!\"",
        "Nel 2004-2006 l'11,5% scese a 1.500, alle 12:30.",
        "La prof.ssa G. Verdi, dell'Emilia-Romagna, ecc.",
        "Perche' non c'e' piu' nessuno negli anni '80?",
        "Perche\u{0301} la citta\u{0300} e\u{0300} piu\u{0300} bella",
        "due  spazi\te una tabulazione",
        " S.p.A. 1990 ",
        "è",
    ];

    #[test]
    fn test_segment_differential_italian_models() {
        // italian.model is tag-free with TW and WD1 rows and no WC or QW rows
        // (#446); italian_pos.model has them in stage 1 next to the tag features.
        for (name, tagged) in [("italian.model", false), ("italian_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(!p.wd.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &ITALIAN_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &ITALIAN_SENTENCES);
        }
    }

    /// Hindi sentences for the packed-path tests (#539): a danda, a title,
    /// compounds with a hyphen, abbreviations with periods and with the sign for
    /// them, digits of both kinds, an amount and a percentage, quotation marks of
    /// two kinds, letters with a nukta as one character and as two, a zero-width
    /// joiner, a non-joiner, a visarga and a colon, a run of two spaces, a tab,
    /// spaces at both ends and a single character.
    const HINDI_SENTENCES: [&str; 10] = [
        "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।",
        "“क्या आप कल आएँगे?” उसने 'हाँ' कहा॥",
        "सन् 2009-10 में ₹1,500 (35%) मिले; २१वीं सदी 10:30 बजे।",
        "यह 5 कि.मी. दूर है। वह गया।",
        "डॉ॰ वर्मा पं॰ नेहरू से मिले",
        "पढ\u{093C}ना, लड\u{093C}का, \u{095B}रा",
        "क्\u{200D}ष और क्\u{200C}ष, पुनः पुन: दुःख",
        "दो  खाली\tजगह",
        " भारत 1950 ",
        "न",
    ];

    #[test]
    fn test_segment_differential_hindi_models() {
        // hindi.model is tag-free without rows of the optional templates (#539);
        // hindi_pos.model has the same in stage 1 next to the tag features.
        for (name, tagged) in [("hindi.model", false), ("hindi_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.wd.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &HINDI_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &HINDI_SENTENCES);
        }
    }

    /// Arabic sentences for the packed-path tests (#540): conjunctions,
    /// prepositions and pronouns written together with a word, a title, an era
    /// after a number, digits of both kinds, a range, a percentage and an amount,
    /// quotation marks of two kinds, a tatweel before a number, vowel marks, a
    /// letter with a hamza as one character and as two, Latin letters, two
    /// sentences, a run of two spaces, a tab, spaces at both ends and a single
    /// character.
    const ARABIC_SENTENCES: [&str; 10] = [
        "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.",
        "«هل قرأتَ الكتاب؟»، سألها، \"نعم؛ وبسرعة!\"",
        "في 2018-2019 بلغت الأرباح 35% أي 1,500 دولار (٣٥٪).",
        "ولد عام 1973م، ونُشر سنة 1430هـ في الـ84 بـ25 صفحة",
        "ذهب إلى المدرسة. ثم عاد إلى بيته.",
        "بَيْتٌ وَبِكِتَابِهِ مُحَمَّدٌ",
        "ا\u{0654}حمد وأحمد، مسؤول ومسو\u{0654}ول",
        "شركة Google وMicrosoft لها فيتامين C.",
        "  مسافتان\tوعلامة ",
        "و",
    ];

    #[test]
    fn test_segment_differential_arabic_models() {
        // arabic.model is tag-free with TW, WD1 and KW rows and no WC, QW or SY
        // rows (#540); arabic_pos.model has them in stage 1 next to the tag features.
        for (name, tagged) in [("arabic.model", false), ("arabic_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && !p.wd.is_empty() && !p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &ARABIC_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &ARABIC_SENTENCES);
        }
    }

    /// Afrikaans sentences for the packed-path tests (#422): the article with each
    /// of its apostrophes and as one character, a title, initials, an era, the first
    /// part of a compound, compounds with a hyphen, a plural and a year with an
    /// apostrophe, an amount, a percentage, a number with a space, a letter with a
    /// diacritic as one character and as two, quotation marks of three kinds, two
    /// sentences, a run of two spaces, a tab, spaces at both ends and a single
    /// character.
    const AFRIKAANS_SENTENCES: [&str; 9] = [
        "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie.",
        "’n Man en ŉ vrou sê: “Kom, asseblief!” ‘Nee,’ sê hy.",
        "Prof. J.H. Smit, bv., skryf oor 300 v.C. en die 1980's.",
        "Die lees-, skryf- en luistertoetse kos R50 000 (10% meer).",
        "Dis foto’s van 15-jariges in die 19de eeu, 1990-1995.",
        "Dit reën. Hy bly tuis.",
        "Hulle bree\u{0308}r, „se\u{0302}” en \"môre\"…",
        "  twee spasies\ttab ",
        "a",
    ];

    #[test]
    fn test_segment_differential_afrikaans_models() {
        // afrikaans.model is tag-free with TW rows and no WC, QW, SY, WD or KW rows
        // (#422); afrikaans_pos.model has them in stage 1 next to the tag features.
        for (name, tagged) in [("afrikaans.model", false), ("afrikaans_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && p.wd.is_empty() && p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &AFRIKAANS_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &AFRIKAANS_SENTENCES);
        }
    }

    /// Marathi sentences for the packed-path tests (#455): a title, a compound
    /// with a hyphen, a range, a percentage, an amount, a number with an ending,
    /// an era and a unit with periods, a colon for a visarga, an ending after a
    /// quotation mark, quotation marks of three kinds, the two spellings of an
    /// eyelash ra and of a vowel, Latin letters with an ending, two sentences, a
    /// run of two spaces, a tab, spaces at both ends and a single character.
    const MARATHI_SENTENCES: [&str; 10] = [
        "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.",
        "२०१३-१४मध्ये सुमारे २५% रक्कम, म्हणजे ₹१,५००.५० मिळाली.",
        "इ.स. १९८०मध्ये ते १२ कि.मी. दूर राहत होते.",
        "‘सकाळ’ला सांगितले: \"हे खरे आहे का?\"",
        "“सामान्यत: असे होते”; पण दु:ख झाले…",
        "दुसऱ्या आणि दुसर\u{094D}\u{200D}या ॲपचे अ\u{0945}प (ICARच्या Google)",
        "तो घरी गेला. ती शाळेत आहे.",
        "पु. ल. देशपांडे हे लेखक होते",
        "  दोन  जागा\tटॅब ",
        "व",
    ];

    #[test]
    fn test_segment_differential_marathi_models() {
        // marathi.model is tag-free without rows of the optional templates (#455);
        // marathi_pos.model has the same in stage 1 next to the tag features.
        for (name, tagged) in [("marathi.model", false), ("marathi_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && p.wd.is_empty() && p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &MARATHI_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &MARATHI_SENTENCES);
        }
    }

    /// Polish sentences for the packed-path tests (#464): verbs with one ending and
    /// with two, a noun that looks like one, a name of two parts and a model with a
    /// hyphen, an abbreviation, quotation marks and a dash, a decimal comma and a unit
    /// after a no-break space, a date and a time, a letter with a diacritic as two
    /// characters, words without diacritics, two sentences, a run of two spaces, a
    /// tab, spaces at both ends and a single character.
    const POLISH_SENTENCES: [&str; 9] = [
        "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.",
        "„Gdybyśmy byli wiedzieli…” – powiedziała dr Kowalska-Nowak.",
        "Np. F-16 leciał 12,5\u{00A0}km², a z\u{00A0}Warszawy 1\u{00A0}500 km.",
        "Spotkanie 15.03.2010 o 12:30, w latach 1939–1945.",
        "Z\u{0307}o\u{0301}l\u{0301}c\u{0301} i jaz\u{0301}n\u{0301}",
        "Zrobilem to. Bylbym zapomnial o tym.",
        "  dwie  spacje\ttab ",
        "MIAŁEM",
        "w",
    ];

    #[test]
    fn test_segment_differential_polish_models() {
        // polish.model has TW and WD rows and no WC, QW, SY or KW rows (#464), and,
        // unlike those of the other languages with these templates, tag features;
        // polish_pos.model has the same in stage 1.
        for name in ["polish.model", "polish_pos.model"] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert!(p.has_tag_features, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && !p.wd.is_empty() && p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &POLISH_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &POLISH_SENTENCES);
        }
    }

    /// Russian sentences for the packed-path tests (#467): words with a
    /// hyphen, guillemets and a dash after a no-break space, an address and a
    /// title, two sentences, a decimal comma, й and ё as a letter and a
    /// combining mark, stress marks, Latin letters, a run of two spaces, a
    /// tab, spaces at both ends and a single character.
    const RUSSIAN_SENTENCES: [&str; 10] = [
        "Кто-то пришёл из-за угла.",
        "«Да»,\u{00A0}— сказал он.",
        "Он живёт на ул. Ленина, д. 5, кв. 12.",
        "Пришёл проф. Иванов. Она ушла.",
        "Рост 205,1 см, т.е. 40\u{00A0}%.",
        "Мои\u{0306} е\u{0308}жик и за\u{0301}мок.",
        "Компания Google и №\u{00A0}7",
        "два  пробела\tи табуляция",
        " МОСКВА 1990 ",
        "я",
    ];

    #[test]
    fn test_segment_differential_russian_model() {
        // russian.model is tag-free with TW rows and no WC or QW rows
        // (#467): the pointwise path with the type triples, on Cyrillic
        // letters.
        let segmenter = Segmenter::new(open("russian.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
        assert_segment_matches_reference(&segmenter, &RUSSIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// German sentences for the packed-path tests (#439): compounds with a
    /// hyphen, low quotation marks, guillemets that point inward and a dash,
    /// abbreviations with a no-break space, ordinals, two sentences, a decimal
    /// comma, an umlaut as a letter and a combining mark, a capital ß, a run
    /// of two spaces, a tab, spaces at both ends and a single character.
    const GERMAN_SENTENCES: [&str; 10] = [
        "Die Nord- und Ostseeküste, das Paul-Löbe-Haus.",
        "„Ja“, sagte sie – »nein«.",
        "Sie nahm z.\u{00A0}B. Öl bzw. Butter.",
        "Am 3. Mai kam Dr. Müller. Sie ging.",
        "Es kostet 1.200,50\u{00A0}€.",
        "Schön und scho\u{0308}n",
        "STRAẞE, Straße",
        "zwei  Leerzeichen\tund Tab",
        " KÖLN 1990 ",
        "ß",
    ];

    #[test]
    fn test_segment_differential_german_model() {
        // german.model is tag-free with TW rows and no WC or QW rows (#439):
        // the pointwise path with the type triples.
        let segmenter = Segmenter::new(open("german.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
        assert_segment_matches_reference(&segmenter, &GERMAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
    }

    /// Persian sentences for the packed-path tests (#463): attached pronouns
    /// and copulas, words that end like them, zero-width non-joiners, marks and
    /// digits of the script, a decimal separator, Latin words and digits next
    /// to Persian ones, a letter with a combining mark, a run of two spaces, a
    /// tab, spaces at both ends and a single character. All have the Persian
    /// letters in NFC, which the reference expects.
    const PERSIAN_SENTENCES: [&str; 10] = [
        "کتابش را به دانش\u{200C}آموزان داد.",
        "این چیست؟ دانش است؛ نه؟",
        "«می\u{200C}خواهم» را، گفتم!",
        "قیمت ۱۲٫۵٪ از ۱٬۰۰۰ ریال",
        "شرکت Google در 2024 و USB3",
        "مُحَمَّد و مسألهٔ او",
        "دو  فاصله\tو تب",
        " سلام ",
        "پدرم، مادرت و آینده\u{200C}ام است.",
        "و",
    ];

    #[test]
    fn test_segment_differential_persian_models() {
        // persian.model is tag-free with TW and WD1 rows and no WC, QW or SY
        // rows (#463): the pointwise path with the type triples and the whole
        // units. persian_pos.model has WD1 in stage 1 next to the tag
        // features: the tagged path.
        let segmenter = Segmenter::new(open("persian.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
        assert!(p.sy.is_empty() && !p.wd.is_empty());
        assert_segment_matches_reference(&segmenter, &PERSIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &PERSIAN_SENTENCES);
        let segmenter = Segmenter::new(open("persian_pos.model"));
        assert!(segmenter.packed.has_tag_features && !segmenter.packed.wd.is_empty());
        assert_segment_matches_reference(&segmenter, &PERSIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &PERSIAN_SENTENCES);
    }

    #[test]
    fn test_segment_differential_persian_bench_corpus() {
        // The packed path (one lookup per unit) and the string-keyed reference
        // (one feature per gap) agree on the Persian bench corpus, and so does
        // the same text with the Arabic letters (#463).
        let text = bundled::corpus_text(Language::Persian);
        // A tenth of the paragraphs, of all parts of the book.
        let lines: Vec<&str> = text.lines().step_by(10).collect();
        assert!(lines.len() > 15, "Persian corpus unexpectedly small: {}", lines.len());
        let segmenter = Segmenter::new(open("persian.model"));
        let arabic =
            |text: &str| text.replace('\u{06CC}', "\u{064A}").replace('\u{06A9}', "\u{0643}");
        let mut diverged = Vec::new();
        for line in lines {
            let words = segmenter.segment(line);
            if words != segmenter.segment_reference(line) {
                diverged.push(("reference", line));
            }
            let expected: Vec<String> = words.iter().map(|word| arabic(word)).collect();
            if segmenter.segment(&arabic(line)) != expected {
                diverged.push(("Arabic letters", line));
            }
        }
        assert!(diverged.is_empty(), "{diverged:#?}");
    }

    /// Indonesian sentences for the packed-path tests (#444): attached pronouns
    /// and particles, words that end like them, repeated words with a hyphen,
    /// titles, decimals, a percent sign, a range of years, curly quotation
    /// marks, a letter with a combining mark, a run of two spaces, a tab,
    /// spaces at both ends and a single character.
    const INDONESIAN_SENTENCES: [&str; 10] = [
        "Rumahnya besar; apakah itu rumahku?",
        "Mereka bertanya: “Siapakah dia?”",
        "Anak-anak membaca buku-bukunya.",
        "Dr. Sutomo dan Prof. B.J. Habibie",
        "Harga naik 7,3% pada 2008-2012.",
        "Kulihat ibumu, bukanlah dia",
        "cafe\u{0301} dan café-nya",
        "dua  spasi\tdan tab",
        " INDONESIA 1945 ",
        "a",
    ];

    #[test]
    fn test_segment_differential_indonesian_models() {
        // Both models have TW and WD1 rows and no WC, QW or SY rows (#444), as
        // those of Persian do.
        let segmenter = Segmenter::new(open("indonesian.model"));
        let p = &segmenter.packed;
        assert!(!p.has_tag_features && p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty());
        assert!(p.sy.is_empty() && !p.wd.is_empty());
        assert_segment_matches_reference(&segmenter, &INDONESIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &INDONESIAN_SENTENCES);
        let segmenter = Segmenter::new(open("indonesian_pos.model"));
        assert!(segmenter.packed.has_tag_features && !segmenter.packed.wd.is_empty());
        assert_segment_matches_reference(&segmenter, &INDONESIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &INDONESIAN_SENTENCES);
    }

    #[test]
    fn test_segment_differential_indonesian_bench_corpus() {
        // The packed path and the string-keyed reference agree on a tenth of
        // the paragraphs of the Indonesian bench corpus, of all parts of the
        // book.
        let text = bundled::corpus_text(Language::Indonesian);
        let lines: Vec<&str> = text.lines().step_by(10).collect();
        assert!(lines.len() > 50, "Indonesian corpus unexpectedly small: {}", lines.len());
        let segmenter = Segmenter::new(open("indonesian.model"));
        assert_segment_matches_reference(&segmenter, &lines);
    }

    /// Weights of `WD1` for a gap in each of several units, one with two, on
    /// a model that joins everything else.
    const WORD_WEIGHTS: &str = "WD1:کتاب ش\t2.0\nWD1:چی ست\t2.0\nWD1:خانه\u{200C} اش\t2.0\n\
                                WD1:خان ه\u{200C}اش\t1.5\nWD1:دان ش\t0.5\n-1.0\n";

    #[test]
    fn test_word_features_split_whole_units() {
        // #463: a WD1 weight applies to its gap in its unit, and to no other
        // unit that contains the same characters.
        let segmenter = synthetic_segmenter(Language::Persian, WORD_WEIGHTS);
        for (sentence, expected) in [
            ("کتابش", vec!["کتاب", "ش"]),
            ("کتابش چیست", vec!["کتاب", "ش چی", "ست"]),
            ("(کتابش)", vec!["(کتاب", "ش)"]),
            ("کتابشان", vec!["کتابشان"]),
            ("دانش", vec!["دانش"]),
            // Two gaps of one unit; the non-joiner is inside it.
            ("خانه\u{200C}اش", vec!["خان", "ه\u{200C}", "اش"]),
        ] {
            assert_eq!(segment_checked(&segmenter, sentence), expected, "{sentence}");
            assert_segment_matches_reference(&segmenter, &[sentence]);
        }
        assert_segment_matches_reference(&segmenter, &PERSIAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        // On a tag-dependent model too.
        let tagged = format!("UP3:B\t-0.5\n{WORD_WEIGHTS}");
        let tagged = synthetic_segmenter(Language::Persian, &tagged);
        assert!(tagged.packed.has_tag_features);
        assert_eq!(segment_checked(&tagged, "کتابش"), vec!["کتاب", "ش"]);
        assert_segment_matches_reference(&tagged, &PERSIAN_SENTENCES);
    }

    #[test]
    fn test_word_features_read_the_rewritten_text() {
        // #463: a sentence that is rewritten or normalized is looked up as it
        // is scored, and one buffer serves both kinds of sentence. The words
        // returned are those of the input.
        let segmenter = synthetic_segmenter(Language::Persian, WORD_WEIGHTS);
        let mut buf = SegmentBuffer::new();
        let cases = [
            ("\u{0643}تابش", true, vec!["\u{0643}تاب", "ش"]),
            ("کتابش", false, vec!["کتاب", "ش"]),
            ("آ \u{0643}تابش", true, vec!["آ \u{0643}تاب", "ش"]),
            // Decomposed: alef with madda is two characters in the input.
            ("ا\u{0653} کتابش", true, vec!["ا\u{0653} کتاب", "ش"]),
            ("چ\u{064A}ست", true, vec!["چ\u{064A}", "ست"]),
            ("چ\u{0649}ست", true, vec!["چ\u{0649}", "ست"]),
        ];
        for (sentence, rewritten, expected) in cases {
            let ranges = segmenter.segment_into(sentence, &mut buf).to_vec();
            assert_eq!(buf.rewritten, rewritten, "{sentence:?}");
            let words: Vec<&str> = ranges.iter().map(|&(s, e)| &sentence[s..e]).collect();
            assert_eq!(words, expected, "{sentence:?}");
        }
        // Another language keeps the Arabic letters.
        let english = synthetic_segmenter(Language::English, JOIN_ALL);
        english.segment_into("\u{0643}تاب", &mut buf);
        assert!(!buf.rewritten);
    }

    /// Hebrew sentences for the packed-path tests (#442): prefixes, attached
    /// pronouns, abbreviations with a quotation mark, an apostrophe, a maqaf and
    /// a hyphen inside a word, vowel points, Latin words and digits next to
    /// Hebrew ones, a range of years, a run of two spaces, a tab, spaces at both
    /// ends, a single character and a long run of letters.
    const HEBREW_SENTENCES: [&str; 11] = [
        "הילדים הלכו לבית הספר.",
        "וכשהגיע הביתה, אמר לה: \"שלום!\"",
        "צה\"ל ובצה\"ל, ד\"ר לוי וגב' כהן",
        "ג'ון גר בניו־יורק מ-1948 עד 1954.",
        "שָׁלוֹם עֲלֵיכֶם",
        "חברת Google בשנת 2024 וUSB3",
        "בשנים 1948–1954 גר בירושלים",
        "שני  רווחים\tוטאב",
        " לשון ",
        "ו",
        "ולכשתתיישבנהבבתיהםולכשתתיישבנהבבתיהםולכשתתיישבנהבבתיהםולכשתתיישבנהבבתיהם",
    ];

    #[test]
    fn test_segment_differential_hebrew_models() {
        // hebrew.model is tag-free with TW, WD1 and KW rows and no WC, QW or SY
        // rows (#442). hebrew_pos.model has them in stage 1 next to the tag
        // features, and looks the words of its lexicon up.
        for (name, tagged) in [("hebrew.model", false), ("hebrew_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && !p.wd.is_empty() && !p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &HEBREW_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &HEBREW_SENTENCES);
        }
    }

    #[test]
    fn test_segment_differential_hebrew_bench_corpus() {
        // The packed path (one walk from each character of a unit) and the
        // string-keyed reference (one string per feature) agree on the Hebrew
        // bench corpus, and so does the same text with the marks that stand for
        // the ASCII ones (#442).
        let text = bundled::corpus_text(Language::Hebrew);
        // A tenth of the paragraphs, of all parts of the book.
        let lines: Vec<&str> = text.lines().step_by(10).collect();
        assert!(lines.len() > 150, "Hebrew corpus unexpectedly small: {}", lines.len());
        assert!(lines.iter().filter(|line| line.contains('"')).count() > 20);
        let segmenter = Segmenter::new(open("hebrew.model"));
        let mut diverged = Vec::new();
        for line in lines {
            let words = segmenter.segment(line);
            if words != segmenter.segment_reference(line) {
                diverged.push(("reference", line));
            }
            for marks in [["\u{05F4}", "\u{05F3}"], ["\u{201D}", "\u{2019}"]] {
                let typeset = |text: &str| text.replace('"', marks[0]).replace('\'', marks[1]);
                let expected: Vec<String> = words.iter().map(|word| typeset(word)).collect();
                if segmenter.segment(&typeset(line)) != expected {
                    diverged.push(("marks", line));
                }
            }
        }
        assert!(diverged.is_empty(), "{diverged:#?}");
    }

    /// Turkish sentences for the packed-path tests (#476): forms of the copula
    /// and `ki` after a noun, an ending after an apostrophe, the four letters i,
    /// a circumflex, an ordinal, a Roman one, abbreviations, a percent sign
    /// before a number, a decimal comma, a time, a run of two spaces, a tab,
    /// spaces at both ends, a single character and a long run of letters.
    const TURKISH_SENTENCES: [&str; 11] = [
        "Dün evdeydim, kitap okuyordum.",
        "Bahçedeki çiçekler çok güzeldi.",
        "\"Param yoktu!\" dedi.",
        "Atatürk'ün annesi Zübeyde Hanım'dı.",
        "Işık, ILIK ve İzmir; kâğıt",
        "II. Mehmed 1453'te, 1. Dünya Savaşı (d. 1923) vb.",
        "Prof. Dr. A. Kaya: %50, 1,5 ve 14:30'da",
        "iki  boşluk\tve sekme",
        " evdeki ",
        "o",
        "çekoslovakyalılaştıramadıklarımızdanmışsınızçekoslovakyalılaştıramadıklarımızdan",
    ];

    #[test]
    fn test_segment_differential_turkish_models() {
        // turkish.model is tag-free with TW and KW rows and no WC, QW, SY or
        // WD1 rows (#476). turkish_pos.model has them in stage 1 next to the tag
        // features, and looks the words of its lexicon up.
        for (name, tagged) in [("turkish.model", false), ("turkish_pos.model", true)] {
            let segmenter = Segmenter::new(open(name));
            let p = &segmenter.packed;
            assert_eq!(p.has_tag_features, tagged, "{name}");
            assert!(p.wc.is_empty() && !p.tw.is_empty() && p.qw.is_empty(), "{name}");
            assert!(p.sy.is_empty() && p.wd.is_empty() && !p.kw.is_empty(), "{name}");
            assert_segment_matches_reference(&segmenter, &TURKISH_SENTENCES);
            assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
            assert_segment_into_matches(&segmenter, &TURKISH_SENTENCES);
        }
    }

    #[test]
    fn test_segment_differential_turkish_bench_corpus() {
        // As for Hebrew: the packed path and the reference agree on the bench
        // corpus, and so does the same text with curly marks (#476).
        let text = bundled::corpus_text(Language::Turkish);
        let lines: Vec<&str> = text.lines().step_by(20).collect();
        assert!(lines.len() > 150, "Turkish corpus unexpectedly small: {}", lines.len());
        assert!(lines.iter().filter(|line| line.contains('\'')).count() > 20);
        let segmenter = Segmenter::new(open("turkish.model"));
        let mut diverged = Vec::new();
        for line in lines {
            // The reference does not rewrite the marks.
            let ascii = |text: &str| text.replace(['‘', '’'], "'").replace(['“', '”'], "\"");
            let line = ascii(line);
            let words = segmenter.segment(&line);
            if words != segmenter.segment_reference(&line) {
                diverged.push(("reference", line.clone()));
            }
            let typeset = |text: &str| text.replace('"', "”").replace('\'', "’");
            let expected: Vec<String> = words.iter().map(|word| typeset(word)).collect();
            if segmenter.segment(&typeset(&line)) != expected {
                diverged.push(("marks", line));
            }
        }
        assert!(diverged.is_empty(), "{diverged:#?}");
    }

    #[test]
    fn test_known_words_without_the_word_template() {
        // #476: Turkish has KW1 and KW2 without WD1, and a unit ends at an
        // apostrophe. A form of the copula is cut off a known word, unless the
        // whole unit is one, and the words of the user are known too.
        let model = "KW2:di 0-\t2.0\n-1.0\n";
        let boundary = || BoundaryModel::from_text(model).with_words(["güzel", "kendi", "ken"]);
        let turkish = || Segmenter::new(Model::new(Language::Turkish, boundary(), None));
        for (sentence, without, with_words) in [
            ("güzeldi", vec!["güzel", "di"], vec!["güzel", "di"]),
            ("kendi", vec!["kendi"], vec!["kendi"]),
            ("ucuzdu di", vec!["ucuzdu di"], vec!["ucuzdu di"]),
            ("temizdi", vec!["temizdi"], vec!["temiz", "di"]),
            ("a’temizdi", vec!["a’temizdi"], vec!["a’temiz", "di"]),
        ] {
            assert_eq!(segment_checked(&turkish(), sentence), without, "{sentence}");
            let segmenter = turkish().with_user_dictionary(dictionary(&["temiz"], None));
            assert_eq!(segment_checked(&segmenter, sentence), with_words, "{sentence}");
        }
        assert_segment_matches_reference(&turkish(), &TURKISH_SENTENCES);
    }

    /// A Hebrew model that cuts `ל` off a word that it knows, one of them `עיר`,
    /// and joins everything else, with the lines `more`.
    fn known_words_segmenter(more: &str) -> Segmenter {
        let boundary = BoundaryModel::from_text(&format!("KW1:ל 0-\t2.0\n{more}-1.0\n"));
        Segmenter::new(Model::new(Language::Hebrew, boundary.with_words(["עיר", "לעם"]), None))
    }

    #[test]
    fn test_known_words_of_the_model_and_of_the_user() {
        // #442: `ל` is cut off a known word, unless the whole unit is one. The
        // words of a user dictionary are known as well, and at the edges of a
        // unit they are forced as in any other language.
        for (more, tagged) in [("", false), ("UP3:B\t-0.5\n", true)] {
            let plain = known_words_segmenter(more);
            assert_eq!(plain.packed.has_tag_features, tagged);
            let with = |words: &[&str], gate: Option<f64>| {
                known_words_segmenter(more).with_user_dictionary(dictionary(words, gate))
            };
            // `לעם` is a known unit; `עם` is no known word either.
            for (sentence, without, with_words) in [
                ("לעיר", vec!["ל", "עיר"], vec!["ל", "עיר"]),
                ("לעם", vec!["לעם"], vec!["לעם"]),
                ("לבית", vec!["לבית"], vec!["ל", "בית"]),
                ("(לבית)", vec!["(לבית)"], vec!["(ל", "בית)"]),
                ("של בית", vec!["של בית"], vec!["של ", "בית"]),
                ("לביתו", vec!["לביתו"], vec!["לביתו"]),
                ("לגן", vec!["לגן"], vec!["לגן"]),
            ] {
                assert_eq!(segment_checked(&plain, sentence), without, "{sentence}");
                assert_segment_matches_reference(&plain, &[sentence]);
                // The whole unit `לגן` is a user word as well as `גן`.
                let words = ["בית", "גן", "לגן"];
                assert_eq!(
                    segment_checked(&with(&words, None), sentence),
                    with_words,
                    "{sentence}"
                );
            }
            // A word with a mark inside is known too, and so is that of the user
            // where the text has another mark.
            for (sentence, words) in [
                ("לארה\"ב", ["ל", "ארה\"ב"]),
                ("לארה\u{05F4}ב", ["ל", "ארה\u{05F4}ב"]),
                ("לארה\u{201D}ב", ["ל", "ארה\u{201D}ב"]),
            ] {
                assert_eq!(segment_checked(&plain, sentence), [sentence]);
                assert_eq!(segment_checked(&with(&["ארה\"ב"], None), sentence), words);
            }
            // An occurrence inside a unit is no candidate for the gate, so the
            // word is known whatever the gate is.
            for gate in [Some(0.0), Some(1.0)] {
                assert_eq!(segment_checked(&with(&["בית"], gate), "לבית"), ["ל", "בית"]);
            }
            // A dictionary of a tag for one character changes nothing.
            let mut tag_only = UserDictionary::new();
            assert!(tag_only.add_with_pos("ב", Upos::ADP));
            let segmenter = known_words_segmenter(more).with_user_dictionary(tag_only);
            assert_eq!(segment_checked(&segmenter, "לבית"), ["לבית"]);
            // Taking the dictionary away again takes its words away.
            let mut segmenter = with(&["בית"], None);
            segmenter.set_user_dictionary(None);
            assert_eq!(segment_checked(&segmenter, "לבית"), ["לבית"]);
        }
    }

    #[test]
    fn test_marks_in_a_unit() {
        // #442: `WD1` of Hebrew reads a whole abbreviation, with the quotation
        // mark as the text has it, and Persian's ends at the mark.
        let hebrew = synthetic_segmenter(Language::Hebrew, "WD1:ב צה\"ל\t2.0\n-1.0\n");
        for (sentence, words) in [
            ("בצה\"ל", vec!["ב", "צה\"ל"]),
            ("בצה\u{05F4}ל", vec!["ב", "צה\u{05F4}ל"]),
            ("בצה\"", vec!["בצה\""]),
            ("בצה", vec!["בצה"]),
        ] {
            assert_eq!(segment_checked(&hebrew, sentence), words);
        }
        // The reference does not rewrite the marks.
        assert_segment_matches_reference(&hebrew, &["בצה\"ל", "בצה\"", "בצה"]);
        let persian = synthetic_segmenter(Language::Persian, "WD1:a b\t2.0\n-1.0\n");
        assert_eq!(segment_checked(&persian, "ab\"c"), ["a", "b\"c"]);
        assert_segment_matches_reference(&persian, &["ab\"c"]);
    }

    #[test]
    fn test_known_words_read_the_rewritten_text() {
        // #442: one buffer serves sentences with ASCII marks and with others,
        // and units of different lengths. The words returned are those of the
        // input.
        let segmenter = known_words_segmenter("UW3:\"\t3.0\n");
        let mut buf = SegmentBuffer::new();
        for (sentence, rewritten, expected) in [
            ("לעיר \"אב", false, vec!["ל", "עיר \"", "אב"]),
            ("לעיר \u{05F4}אב", true, vec!["ל", "עיר \u{05F4}", "אב"]),
            ("\u{201E}לעיר", true, vec!["\u{201E}", "ל", "עיר"]),
            ("אבגדהוזחטלעיר", false, vec!["אבגדהוזחטלעיר"]),
            ("לעיר", false, vec!["ל", "עיר"]),
        ] {
            let ranges = segmenter.segment_into(sentence, &mut buf).to_vec();
            assert_eq!(buf.rewritten, rewritten, "{sentence:?}");
            let words: Vec<&str> = ranges.iter().map(|&(s, e)| &sentence[s..e]).collect();
            assert_eq!(words, expected, "{sentence:?}");
        }
        // Another language keeps the gershayim.
        let english = synthetic_segmenter(Language::English, JOIN_ALL);
        english.segment_into("צה\u{05F4}ל", &mut buf);
        assert!(!buf.rewritten);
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
        let segmenter = Segmenter::new(open("lao.model"));
        let p = &segmenter.packed;
        assert!(
            !p.has_tag_features
                && p.wc.is_empty()
                && !p.tw.is_empty()
                && !p.qw.is_empty()
                && p.sy.is_empty()
        );
        assert_segment_matches_reference(&segmenter, &LAO_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &LAO_SENTENCES);
        let segmenter = Segmenter::new(open("lao_pos.model"));
        assert!(segmenter.packed.has_tag_features && segmenter.packed.sy.is_empty());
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
        let segmenter = Segmenter::new(open("lao.model"));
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
        let segmenter = Segmenter::new(open("classical_tibetan.model"));
        let p = &segmenter.packed;
        assert!(
            !p.has_tag_features
                && p.wc.is_empty()
                && !p.tw.is_empty()
                && p.qw.is_empty()
                && !p.sy.is_empty()
                && p.sy_wide
        );
        assert_segment_matches_reference(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &CLASSICAL_TIBETAN_SENTENCES);
        let segmenter = Segmenter::new(open("classical_tibetan_pos.model"));
        assert!(segmenter.packed.has_tag_features && segmenter.packed.sy_wide);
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
        let segmenter = Segmenter::new(open("classical_tibetan.model"));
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
        let segmenter = Segmenter::new(open("vietnamese.model"));
        let p = &segmenter.packed;
        assert!(
            !p.has_tag_features
                && p.wc.is_empty()
                && p.tw.is_empty()
                && p.qw.is_empty()
                && !p.sy.is_empty()
        );
        assert_segment_matches_reference(&segmenter, &VIETNAMESE_SENTENCES);
        assert_segment_matches_reference(&segmenter, &STRESS_SENTENCES);
        assert_segment_into_matches(&segmenter, &VIETNAMESE_SENTENCES);
        let segmenter = Segmenter::new(open("vietnamese_pos.model"));
        assert!(segmenter.packed.has_tag_features && !segmenter.packed.sy.is_empty());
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
        let segmenter = Segmenter::new(open("vietnamese.model"));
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
    fn test_classical_tibetan_syllable_features_decide_after_a_tsheg() {
        // #416: one weight on each syllable template, over a bias that joins
        // every gap. The template decides at the gap after the tsheg between
        // its syllables, in the packed scorer and in the reference.
        let text = "ང་ཁ་ས་ཀ་";
        for feature in ["SY1:ཁ", "SY2:ས", "SY3:ཁ ས", "SY4:ང", "SY5:ཀ", "SY6:ང ཁ", "SY7:ས ཀ"]
        {
            let model = format!("{feature}\t2.0\n-1.0\n");
            let segmenter = synthetic_segmenter(Language::ClassicalTibetan, &model);
            assert_eq!(segment_checked(&segmenter, text), ["ང་ཁ་", "ས་ཀ་"], "{feature}");
            assert_segment_matches_reference(&segmenter, &[text]);
        }
    }

    #[test]
    fn test_segment_differential_bocchan_corpus() {
        // Broad-coverage differential run over real text: the first 100
        // non-empty lines of bocchan.txt against japanese.model.
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../resources/bocchan.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(100).collect();
        assert!(!lines.is_empty());
        let segmenter = Segmenter::new(open("japanese.model"));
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
        for model in [
            open("japanese.model"),
            open_without("japanese.model", crate::packed_model::WC_IDS),
            open_without("japanese.model", crate::packed_model::TW_IDS),
        ] {
            let segmenter = Segmenter::new(model);
            assert_segment_into_matches(&segmenter, &sentences);
            assert_segment_into_matches(&segmenter, &STRESS_SENTENCES);
        }
        // Tagged path without WC rows: thai.model, with multi-byte Thai
        // characters and literal space tokens.
        let segmenter = Segmenter::new(open("thai.model"));
        assert_segment_into_matches(&segmenter, &THAI_SENTENCES);
        // Pointwise fast path (#183): korean.model is tag-free, and its
        // corpus contains multi-byte Hangul plus literal space tokens.
        let segmenter = Segmenter::new(open("korean.model"));
        assert_segment_into_matches(
            &segmenter,
            &["이것은 테스트입니다.", "나는 고양이를 좋아한다.", "글", "2024년 봄."],
        );
        // Pointwise fast path: english.model is tag-free too, with literal
        // space tokens and ASCII text.
        let segmenter = Segmenter::new(open("english.model"));
        assert_segment_into_matches(
            &segmenter,
            &["This is a test.", "I don't know.", "Google's search engine.", "word"],
        );
        // Pointwise fast path with the base templates only:
        // classical_chinese.model, with a 4-byte character.
        let segmenter = Segmenter::new(open("classical_chinese.model"));
        assert_segment_into_matches(&segmenter, &CLASSICAL_CHINESE_SENTENCES);
        // Pointwise fast path with WC rows: cantonese.model.
        let segmenter = Segmenter::new(open("cantonese.model"));
        assert_segment_into_matches(&segmenter, &CANTONESE_SENTENCES);
        // Pointwise fast path with TW and QW rows and the joint decision of
        // a space: lao.model.
        let segmenter = Segmenter::new(open("lao.model"));
        assert_segment_into_matches(&segmenter, &LAO_SENTENCES);
        // Pointwise fast path with TW rows alone: spanish.model.
        let segmenter = Segmenter::new(open("spanish.model"));
        assert_segment_into_matches(&segmenter, &SPANISH_SENTENCES);
        // The same with portuguese.model.
        let segmenter = Segmenter::new(open("portuguese.model"));
        assert_segment_into_matches(&segmenter, &PORTUGUESE_SENTENCES);
        // The same with russian.model.
        let segmenter = Segmenter::new(open("russian.model"));
        assert_segment_into_matches(&segmenter, &RUSSIAN_SENTENCES);
        // The same with german.model.
        let segmenter = Segmenter::new(open("german.model"));
        assert_segment_into_matches(&segmenter, &GERMAN_SENTENCES);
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
        let tagged = Segmenter::new(open("japanese.model"));
        let pointwise = Segmenter::new(open_tag_free("japanese.model"));
        let sequence = [
            "東京都に住んでいます。価格は1000円です。これはテストです。",
            "字",
            "こんにちは",
            "これは👍🏽です。",
            "これは本👍🏽です。",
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

    /// Opens a bundled segmentation model without the features that `drop`
    /// chooses.
    fn open_filtered(name: &str, drop: impl Fn(&str) -> bool) -> Model {
        let model = open(name);
        assert!(model.tagger().is_none());
        let weights = model.boundary().weights().filter(|(feature, _)| !drop(feature));
        let weights = weights.map(|(feature, weight)| (feature.to_string(), weight)).collect();
        Model::new(model.language(), BoundaryModel::new(weights, model.bias()), None)
    }

    /// Opens a bundled model without its tag-dependent (`UP*`/`BP*`/`UQ*`/
    /// `BQ*`/`TQ*`) features: a pointwise model that exercises `segment()`'s
    /// tag-free fast path (#183).
    fn open_tag_free(name: &str) -> Model {
        open_filtered(name, crate::packed_model::is_tag_dependent_feature)
    }

    /// Opens a bundled model without the features of the templates `ids` (for
    /// example `WC_IDS` or `TW_IDS`). Every bundled Japanese model carries
    /// `WC*` and `TW*` weights, so these filtered models are what exercise
    /// `segment()`'s skip of an empty `WC` or `TW` table for a language that
    /// uses those templates.
    fn open_without(name: &str, ids: std::ops::Range<usize>) -> Model {
        open_filtered(name, |feature| {
            TEMPLATES[ids.clone()]
                .iter()
                .any(|t| feature.strip_prefix(t.prefix).is_some_and(|rest| rest.starts_with(':')))
        })
    }

    #[test]
    fn test_segment_differential_tag_free_fast_path() {
        // The pointwise fast path (#183) must produce output identical to
        // the string-keyed reference. Filter the tag features out of a real
        // bundled model, confirm the gate actually fires, and run the same
        // differential coverage as the tagged path gets: fixed sentences,
        // stress sentences, and real bocchan text.
        let segmenter = Segmenter::new(open_tag_free("japanese.model"));
        assert!(
            !segmenter.packed.has_tag_features,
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
        let tagged = Segmenter::new(open("japanese.model"));
        assert!(tagged.packed.has_tag_features);
    }

    #[test]
    fn test_segment_differential_synthetic_ambiguity_model() {
        // Handpicked sentinel-adjacent features: the packed table must give
        // each of these strings its own key so scoring matches the
        // string-keyed reference on inputs that generate them.
        let model = "BW1:B1x\t0.5\nUW1:B1\t0.4\nBW2:B1\t0.3\nUW4:x\t-0.2\n0.0\n";
        let segmenter = synthetic_segmenter(Language::Japanese, model);
        assert_segment_matches_reference(&segmenter, &["xyz", "B1x", "XB1", "B1", "x"]);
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
            let segmenter = synthetic_segmenter(Language::Japanese, model);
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
                let segmenter =
                    synthetic_segmenter(language, &all_values_model(language, template));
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
    /// bias 0. The weights are half-integers between -6.5 and 5.5 that vary
    /// from n-gram to n-gram.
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
        let mut model = String::new();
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
                    wd: false,
                    kw: false,
                    unit_marks: false,
                },
            ),
        ];
        for (language, corpus, set) in cases {
            let text = std::fs::read_to_string(root.join(corpus)).unwrap();
            let mut sentences: Vec<&str> =
                text.lines().filter(|line| !line.is_empty()).take(20).collect();
            sentences.extend(STRESS_SENTENCES);
            for template in &TEMPLATES[crate::packed_model::TW_IDS] {
                let model = ngram_model(template, &sentences);
                let segmenter = synthetic_segmenter_with(language, set, &model);
                assert!(!segmenter.packed.tw.is_empty());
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
                    wd: false,
                    kw: false,
                    unit_marks: false,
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
                    wd: false,
                    kw: false,
                    unit_marks: false,
                },
            ),
        ];
        for (language, corpus, set) in cases {
            let text = std::fs::read_to_string(root.join(corpus)).unwrap();
            let mut sentences: Vec<&str> =
                text.lines().filter(|line| !line.is_empty()).take(20).collect();
            sentences.extend(STRESS_SENTENCES);
            for template in &TEMPLATES[crate::packed_model::QW_IDS] {
                let model = ngram_model(template, &sentences);
                let segmenter = synthetic_segmenter_with(language, set, &model);
                assert!(!segmenter.packed.qw.is_empty() && segmenter.packed.tw.is_empty());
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
        let model = "TW1:B1B1\t-5\nTW2:B1B1\t-5\nTW3:E1E1\t-5\n\
                     TW4:E1E1\t-5\n1.0\n";
        let segmenter = synthetic_segmenter_with(Language::Japanese, TemplateSet::ALL, model);
        let sentences = ["B1xy", "XYE1", "B1E1", "B1B1", "E1E1", "XB1E1y"];
        assert_segment_matches_reference(&segmenter, &sentences);
        // Bias 1 splits every character; the weights join the start of
        // "B1xy" (TW2 before '1', TW1 before 'x') and the end of "XYE1"
        // (TW4 before 'E', TW3 before '1').
        assert_eq!(segmenter.segment("B1xy"), ["B1x", "y"]);
        assert_eq!(segmenter.segment("XYE1"), ["X", "YE1"]);
    }

    #[test]
    fn test_segment_qw_ambiguous_feature_strings() {
        // With four Chr slots, a string can parse in two or three ways:
        // "QW1:B2B1B1" is (B2, B1, 'B', '1') and two readings no sentence
        // produces, "QW3:E1E1E2" is ('E', '1', E1, E2) and two more. The
        // packed table keeps every reading, so the weight applies to the
        // one that occurs.
        let model = "QW1:B2B1B1\t-5\nQW2:B1B1x\t-5\n\
                     QW2:YE1E1\t-5\nQW3:E1E1E2\t-5\n1.0\n";
        let segmenter = synthetic_segmenter_with(Language::Japanese, TemplateSet::ALL, model);
        let sentences = ["B1xy", "XYE1", "B1E1", "B1B1", "E1E1", "XB1E1y"];
        assert_segment_matches_reference(&segmenter, &sentences);
        // Bias 1 splits every character; the weights join the start of
        // "B1xy" (QW1 and QW2 before '1') and the end of "XYE1" (QW2 and
        // QW3 before the last '1').
        assert_eq!(segmenter.segment("B1xy"), ["B1", "x", "y"]);
        assert_eq!(segmenter.segment("XYE1"), ["X", "Y", "E1"]);
    }

    #[test]
    fn test_debug_impls() {
        // #129: user-facing types are debuggable.
        let segmenter = untrained(Language::Japanese);
        assert!(!format!("{:?}", segmenter).is_empty());
        // #263: the user dictionary shows up in the segmenter's Debug output.
        let segmenter = segmenter.with_user_dictionary(UserDictionary::from_words(["あい"]));
        assert!(format!("{segmenter:?}").contains("user_dictionary: Some("));
    }

    #[test]
    fn test_segment_with_pos_of_a_segmentation_model_errors() {
        // #127: calling segment_with_pos with a model that has no tags
        // returns a recoverable error instead of panicking.
        let segmenter = untrained(Language::Japanese);
        let result = segmenter.segment_with_pos("これはテストです。");
        assert!(matches!(result, Err(LitseaError::PosUnavailable)));
        // The empty sentence stays Ok with any model.
        assert!(segmenter.segment_with_pos("").unwrap().is_empty());
    }

    // ---- User dictionary (#263) ----

    /// Builds a segmenter from an inline boundary section: `feature\tweight`
    /// lines and the bias.
    fn synthetic_segmenter(language: Language, boundary: &str) -> Segmenter {
        Segmenter::new(Model::new(language, BoundaryModel::from_text(boundary), None))
    }

    /// The same with the templates of `set` instead of those of the language.
    fn synthetic_segmenter_with(language: Language, set: TemplateSet, boundary: &str) -> Segmenter {
        Segmenter::with_templates(
            set,
            &Model::new(language, BoundaryModel::from_text(boundary), None),
        )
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
        let mut segmenter = untrained(Language::Japanese);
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
    fn test_emoji_leaves_other_gaps_alone() {
        // The model puts a boundary inside the emoji and joins what comes after
        // one. The first is not in the output, and still decides the gap after
        // the emoji (#591).
        let segmenter = synthetic_segmenter(Language::Japanese, AFTER_B_JOINS);
        assert_eq!(segment_checked(&segmenter, "👍🏽あい"), vec!["👍🏽あ", "い"]);
    }

    #[test]
    fn test_user_dictionary_before_emoji() {
        // No model cuts inside an emoji (#591), and a word of the user
        // dictionary may end there.
        let text = "あ👍🏽い";
        let segmenter = synthetic_segmenter(Language::Japanese, SPLIT_ALL);
        assert_eq!(segment_checked(&segmenter, text), vec!["あ", "👍🏽", "い"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["あ👍"], None);
        assert_eq!(segment_checked(&segmenter, text), vec!["あ👍", "🏽", "い"]);
        // A word elsewhere leaves the emoji whole.
        let segmenter = with_dictionary(SPLIT_ALL, &["いう"], None);
        assert_eq!(segment_checked(&segmenter, "あ👍🏽いう"), vec!["あ", "👍🏽", "いう"]);
    }

    /// The languages in which a space is always a word of its own (#594).
    fn languages_with_separate_spaces() -> impl Iterator<Item = Language> {
        Language::ALL.iter().copied().filter(|language| language.separate_spaces())
    }

    #[test]
    fn test_spaces_are_words_of_their_own() {
        // One model puts no boundary anywhere, the other joins after each.
        let cases: [(&str, &[&str]); 9] = [
            ("ab cd", &["ab", " ", "cd"]),
            ("ab cd ef", &["ab", " ", "cd", " ", "ef"]),
            (" ab ", &[" ", "ab", " "]),
            ("ab  cd", &["ab", " ", " ", "cd"]),
            ("ab\u{3000}cd", &["ab", "\u{3000}", "cd"]),
            ("ab\tcd\u{00A0}ef", &["ab", "\t", "cd", "\u{00A0}", "ef"]),
            // The character before the space changes under NFC, which takes
            // the sentence down another path.
            ("か\u{3099} か", &["か\u{3099}", " ", "か"]),
            ("👍🏽 👍🏽", &["👍🏽", " ", "👍🏽"]),
            (" ", &[" "]),
        ];
        for language in languages_with_separate_spaces() {
            let join = synthetic_segmenter(language, JOIN_ALL);
            let few = synthetic_segmenter(language, AFTER_B_JOINS);
            assert!(!join.packed.has_tag_features && few.packed.has_tag_features);
            for (sentence, expected) in cases {
                assert_eq!(segment_checked(&join, sentence), expected, "{language}: {sentence:?}");
                let words = segment_checked(&few, sentence);
                let spaces = |words: &[String]| {
                    words.iter().filter(|word| word.chars().any(char::is_whitespace)).count()
                };
                let count = sentence.chars().filter(|c| c.is_whitespace()).count();
                assert_eq!(spaces(&words), count, "{language}: {words:?}");
                assert!(
                    words
                        .iter()
                        .all(|w| w.chars().count() == 1 || !w.contains(char::is_whitespace))
                );
            }
            let sentences = cases.map(|(sentence, _)| sentence);
            assert_segment_matches_reference(&join, &sentences);
            assert_segment_matches_reference(&few, &sentences);
            // No space, and nothing else to look at again
            assert_eq!(segment_checked(&join, "abcd"), ["abcd"], "{language}");
        }
    }

    #[test]
    fn test_boundary_at_a_space_enters_the_history() {
        // After a boundary, the model joins (#594).
        let segmenter = synthetic_segmenter(Language::Japanese, AFTER_B_JOINS);
        assert_eq!(segment_checked(&segmenter, "あ いうえ"), ["あ", " ", "いう", "え"]);
    }

    #[test]
    fn test_spaces_of_other_languages_are_up_to_the_model() {
        // Lao has words with a space inside, and the languages written with
        // spaces show their models enough of them (#594).
        for &language in Language::ALL {
            if !language.separate_spaces() {
                let segmenter = synthetic_segmenter(language, JOIN_ALL);
                // The emoji takes the sentence to the code for the other languages.
                for text in ["ab cd", "ab 👍🏽 cd"] {
                    assert_eq!(segment_checked(&segmenter, text), [text], "{language}");
                }
            }
        }
    }

    #[test]
    fn test_user_dictionary_before_spaces() {
        // A word of the user dictionary may have a space (#594).
        let segmenter = with_dictionary(JOIN_ALL, &["New York"], None);
        assert_eq!(
            segment_checked(&segmenter, "In New York City"),
            ["In", " ", "New York", " ", "City"]
        );
        // So may one that starts or ends with a space.
        let segmenter = with_dictionary(JOIN_ALL, &[" a", "b "], None);
        assert_eq!(segment_checked(&segmenter, "x ay b z"), ["x", " a", "y", " ", "b ", "z"]);
        // With a gate, the model is asked first: SPLIT_ALL is against the word at
        // two of its three gaps.
        for (gate, expected) in
            [(0.5, &["a", " ", "b", " ", "x"][..]), (0.9, &["a b", " ", "x"][..])]
        {
            let segmenter = with_dictionary(SPLIT_ALL, &["a b"], Some(gate));
            assert_eq!(segment_checked(&segmenter, "a b x"), expected, "gate {gate}");
        }
    }

    #[test]
    fn test_user_dictionary_gate_knows_the_boundaries_at_spaces() {
        // JOIN_ALL is for `a b`, but the boundaries at the space are not (#594).
        for (gate, expected) in [(0.9, &["a", " ", "b"][..]), (1.0, &["a b"][..])] {
            let segmenter = with_dictionary(JOIN_ALL, &["a b"], Some(gate));
            assert_eq!(segment_checked(&segmenter, "a b"), expected, "gate {gate}");
        }
        // The model puts a boundary inside `あい` and none around it. Those at the
        // spaces are there without it, so `あい` overturns one decision in three.
        let model = "TW2: あい\t2.0\n-1.0\n";
        for (gate, expected) in [
            (0.3, &["う", " ", "あ", "い", " ", "う"][..]),
            (0.4, &["う", " ", "あい", " ", "う"]),
        ] {
            let segmenter = with_dictionary(model, &["あい"], Some(gate));
            assert_eq!(segment_checked(&segmenter, "う あい う"), expected, "gate {gate}");
        }
        // The boundaries enter the history of a model with tags: it decides
        // `いう | え`, against both decisions that `うえ` needs.
        for (gate, expected) in
            [(0.9, &["あ", " ", "いう", "え"][..]), (1.0, &["あ", " ", "い", "うえ"])]
        {
            let segmenter = with_dictionary(AFTER_B_JOINS, &["うえ"], Some(gate));
            assert_eq!(segment_checked(&segmenter, "あ いうえ"), expected, "gate {gate}");
        }
        // In a language whose model decides at the spaces, it is for `ab cd`, and
        // against one decision in five, the boundary at its end.
        let segmenter = synthetic_segmenter(Language::English, JOIN_ALL)
            .with_user_dictionary(dictionary(&["ab cd"], Some(0.3)));
        assert_eq!(segment_checked(&segmenter, "ab cd ef"), ["ab cd", " ef"]);
    }

    #[test]
    fn test_bundled_models_separate_the_words_of_a_name() {
        for name in bundled::models().iter().filter(|m| m.language.separate_spaces()) {
            let segmenter = Segmenter::new(open(&name.name));
            let text = "Michael Jackson New\u{3000}York → Star Wars";
            let words = segment_checked(&segmenter, text);
            assert_eq!(words.iter().filter(|word| word.trim().is_empty()).count(), 6, "{words:?}");
            assert!(
                words.iter().all(|w| w.trim().is_empty() || !w.contains(char::is_whitespace)),
                "{words:?}"
            );
        }
    }

    /// The languages in which a capital right behind a small letter is always
    /// inside a word (#599).
    fn languages_with_capitals_inside_words() -> impl Iterator<Item = Language> {
        Language::ALL
            .iter()
            .copied()
            .filter(|language| language.capitals_inside_words())
    }

    #[test]
    fn test_capitals_behind_small_letters_are_inside_words() {
        // The model puts a boundary everywhere.
        let cases: [(&str, &[&str]); 15] = [
            ("aB", &["aB"]),
            ("YouTube", &["Y", "o", "uT", "u", "b", "e"]),
            ("aBcDe", &["aB", "cD", "e"]),
            // A capital in front or two capitals are up to the model.
            ("Ab", &["A", "b"]),
            ("ABc", &["A", "B", "c"]),
            ("a B", &["a", " ", "B"]),
            ("a1B", &["a", "1", "B"]),
            // Other alphabets, and letters outside the BMP
            ("кВт", &["кВ", "т"]),
            ("éÀ", &["éÀ"]),
            ("\u{10428}\u{10400}", &["\u{10428}\u{10400}"]),
            // NFC puts the mark, which has no case, into the letter.
            ("e\u{301}B", &["e\u{301}B"]),
            ("aB👍🏽aB", &["aB", "👍🏽", "aB"]),
            // Roman numerals, symbols and the sign of a degree are no letters.
            ("xⅦ", &["x", "Ⅶ"]),
            ("g🅿️です", &["g", "🅿️", "で", "す"]),
            ("25ºC", &["2", "5", "º", "C"]),
        ];
        let sentences = cases.map(|(sentence, _)| sentence);
        for language in languages_with_capitals_inside_words() {
            let split = synthetic_segmenter(language, SPLIT_ALL);
            for (sentence, expected) in cases {
                assert_eq!(segment_checked(&split, sentence), expected, "{language}: {sentence:?}");
            }
            assert_segment_matches_reference(&split, &sentences);
            let tagged = synthetic_segmenter(language, AFTER_B_JOINS);
            assert!(tagged.packed.has_tag_features);
            assert_segment_matches_reference(&tagged, &sentences);
            // The gap enters the history as no boundary, so the next one is one.
            assert_eq!(segment_checked(&tagged, "aBcd"), ["aB", "cd"], "{language}");
        }
        // A letter that is rewritten for the language keeps its case (#359).
        let split = synthetic_segmenter(Language::Romanian, SPLIT_ALL);
        assert_eq!(segment_checked(&split, "\u{15F}B\u{15E}"), ["\u{15F}B", "\u{15E}"]);
    }

    #[test]
    fn test_capitals_of_attached_pronouns_are_up_to_the_model() {
        // `kepadaNya`, `incontrarLa` and `decirLe` are two words each (#599).
        for language in Language::ALL.iter().copied().filter(|l| !l.capitals_inside_words()) {
            let split = synthetic_segmenter(language, SPLIT_ALL);
            for text in ["aB", "a\u{301}B", "\u{10428}\u{10400}"] {
                assert_eq!(segment_checked(&split, text).len(), 2, "{language}: {text:?}");
            }
            assert_segment_matches_reference(&split, &["kepadaNya", "incontrarLa", "aBcDe"]);
        }
    }

    #[test]
    fn test_user_dictionary_before_capitals() {
        // A word of the user dictionary may start with the capital (#599).
        let segmenter = with_dictionary(SPLIT_ALL, &["Tube"], None);
        assert_eq!(segment_checked(&segmenter, "YouTube"), ["Y", "o", "u", "Tube"]);
        // Or end before it. The other gaps keep the rule.
        let segmenter = with_dictionary(JOIN_ALL, &["You"], None);
        assert_eq!(segment_checked(&segmenter, "YouTube"), ["You", "Tube"]);
        let segmenter = with_dictionary(SPLIT_ALL, &["You"], None);
        assert_eq!(segment_checked(&segmenter, "YouaB"), ["You", "aB"]);
        // In a language whose words are made of whole units, `Tube` is no word of
        // `YouTube` (#357).
        let segmenter = synthetic_segmenter(Language::English, JOIN_ALL)
            .with_user_dictionary(dictionary(&["Tube"], None));
        assert_eq!(segment_checked(&segmenter, "YouTube"), ["YouTube"]);
    }

    #[test]
    fn test_user_dictionary_gate_knows_the_capitals_inside_words() {
        // SPLIT_ALL is for the boundary in front of `Tube`, but that one is never
        // there, so the word overturns four decisions in four, not three (#599).
        for (gate, expected) in
            [(0.9, &["Y", "o", "uT", "u", "b", "e"][..]), (1.0, &["Y", "o", "u", "Tube"][..])]
        {
            let segmenter = with_dictionary(SPLIT_ALL, &["Tube"], Some(gate));
            assert_eq!(segment_checked(&segmenter, "YouTube"), expected, "gate {gate}");
        }
        // The same on a model with tags. It decides `aB | cd | e` with a margin of 0
        // at `B`, `c` and `e`, and one of 1 at `d`, where the word starts.
        let segmenter = with_dictionary("UP3:B\t-1.0\n0.0\n", &["de"], Some(0.5));
        assert!(segmenter.packed.has_tag_features);
        assert_eq!(segment_checked(&segmenter, "aBcde"), ["aB", "cd", "e"]);
    }

    #[test]
    fn test_bundled_models_keep_words_with_capitals_inside_whole() {
        // Each of them was cut by a model (#599).
        let words = ["YouTube", "JavaScript", "ChatGPT", "PlayStation", "macOS", "SpaceX"];
        let text = words.join(" ");
        let cut: Vec<String> = bundled::models()
            .iter()
            .filter_map(|model| {
                let tokens = segment_checked(&Segmenter::new(open(&model.name)), &text);
                let whole = |word: &&str| tokens.iter().any(|token| token.contains(*word));
                let cut: Vec<&str> = words.iter().filter(|word| !whole(word)).copied().collect();
                (!cut.is_empty()).then(|| format!("{}: {cut:?}", model.name))
            })
            .collect();
        assert!(cut.is_empty(), "{cut:#?}");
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
        let model = "TW2:B1あい\t2.0\n-1.0\n";
        let tw = |words: &[&str], gate| {
            synthetic_segmenter_with(Language::Japanese, TemplateSet::ALL, model)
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
            wd: false,
            kw: false,
            unit_marks: false,
        };
        let plain = synthetic_segmenter_with(Language::Japanese, without_tw, model)
            .with_user_dictionary(dictionary(&["いう"], Some(0.5)));
        assert_eq!(segment_checked(&plain, "あいうえ"), vec!["あいうえ"]);
    }

    #[test]
    fn test_user_dictionary_gate_sees_qw_weights() {
        // #343: as for TW above, with QW2:B1あいう (+2), which reads the
        // characters at i-2..=i+1 and so fires before い too: あ | いうえ,
        // and `いう` flips one of three constrained positions (ratio 1/3)
        // instead of two.
        let model = "QW2:B1あいう\t2.0\n-1.0\n";
        let qw = |words: &[&str], gate| {
            synthetic_segmenter_with(Language::Japanese, TemplateSet::ALL, model)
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
            wd: false,
            kw: false,
            unit_marks: false,
        };
        let plain = synthetic_segmenter_with(Language::Japanese, without_qw, model)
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
        let loaders: [fn(&str) -> Model; 2] = [open, open_tag_free];
        for load in loaders {
            let plain = Segmenter::new(load("japanese.model"));
            let empty = Segmenter::new(load("japanese.model"))
                .with_user_dictionary(UserDictionary::default());
            let absent = Segmenter::new(load("japanese.model"))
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
        let loaders: [fn(&str) -> Model; 2] = [open, open_tag_free];
        for load in loaders {
            for gate in [None, Some(0.5)] {
                let segmenter = Segmenter::new(load("japanese.model"))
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
        let segmenter = Segmenter::new(open("japanese_pos.model"))
            .with_user_dictionary(dictionary(&["雪だるま"], None));
        let tagged = segmenter.segment_with_pos("雪だるまを作る").unwrap();
        let words: Vec<&str> = tagged.iter().map(|(word, _)| word.as_str()).collect();
        assert_eq!(words, segment_checked(&segmenter, "雪だるまを作る"));
        assert_eq!(words[0], "雪だるま");
    }

    #[test]
    fn test_user_dictionary_with_bundled_model() {
        let segmenter = Segmenter::new(open("japanese.model"));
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
        // #357: in English, Vietnamese, Korean, French (#437), Spanish (#474),
        // Portuguese (#465), Russian (#467), German (#439), Persian (#463),
        // Indonesian (#444), Hebrew (#442), Turkish (#476), Romanian (#466),
        // Dutch (#432), Czech (#430), Italian (#446), Hindi (#539), Arabic (#540),
        // Afrikaans (#422), Marathi (#455) and Polish (#464) an occurrence must start
        // and end at a unit boundary;
        // SPLIT_ALL makes every character a token, so an applied word is the only
        // multi-character token.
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
            Language::Russian,
            Language::German,
            Language::Persian,
            Language::Indonesian,
            Language::Hebrew,
            Language::Turkish,
            Language::Romanian,
            Language::Dutch,
            Language::Czech,
            Language::Italian,
            Language::Hindi,
            Language::Arabic,
            Language::Afrikaans,
            Language::Marathi,
            Language::Polish,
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
        // Russian: Cyrillic letters are letters of the unit, and a hyphen is
        // not.
        check(
            "Russian letters",
            split(Language::Russian, &["да"], None, "да вода дача"),
            &["да", " ", "в", "о", "д", "а", " ", "д", "а", "ч", "а"],
        );
        check(
            "Russian hyphen",
            split(Language::Russian, &["да"], None, "да-да"),
            &["да", "-", "да"],
        );
        // German: an umlaut and ß are letters of the unit, and a hyphen is
        // not.
        check(
            "German letters",
            split(Language::German, &["Tür"], None, "Tür Türen Tür-"),
            &["Tür", " ", "T", "ü", "r", "e", "n", " ", "Tür", "-"],
        );
        // Persian: a zero-width non-joiner is inside the unit, and a mark of
        // the script is not.
        check(
            "Persian non-joiner",
            split(Language::Persian, &["کار"], None, "کار کار\u{200C}ها کار؟"),
            &["کار", " ", "ک", "ا", "ر", "\u{200C}", "ه", "ا", " ", "کار", "؟"],
        );
        // Hebrew: vowel points and accents are inside the unit, and so is the
        // quotation mark of an abbreviation, but not a maqaf nor the marks
        // around a word.
        check(
            "Hebrew marks",
            split(Language::Hebrew, &["של", "צה\"ל"], None, "של־של \"של\" של\"ש בצה\"ל צה\"ל"),
            &[
                "של", "־", "של", " ", "\"", "של", "\"", " ", "ש", "ל", "\"", "ש", " ", "ב", "צ",
                "ה", "\"", "ל", " ", "צה\"ל",
            ],
        );
        check(
            "Hebrew points",
            split(Language::Hebrew, &["של"], None, "של\u{05B8} של\u{0591} של\u{05AF}"),
            &["ש", "ל", "\u{05B8}", " ", "ש", "ל", "\u{0591}", " ", "ש", "ל", "\u{05AF}"],
        );
        // Turkish: the dotless i is a letter of the unit, and the apostrophe
        // before an ending is not, so the word is found before one (#476).
        check(
            "Turkish letters and apostrophe",
            split(Language::Turkish, &["ab"], None, "ab abı ab'da ab’da"),
            &["ab", " ", "a", "b", "ı", " ", "ab", "'", "d", "a", " ", "ab", "’", "d", "a"],
        );
        // Romanian: a letter with a comma below or a cedilla is one of the unit,
        // and the hyphen before an article is not (#466).
        check(
            "Romanian letters and hyphen",
            split(Language::Romanian, &["ab"], None, "ab-ul abș şab"),
            &["ab", "-", "u", "l", " ", "a", "b", "ș", " ", "ş", "a", "b"],
        );
        // Dutch: a letter with a diaeresis is one of the unit, and the apostrophe
        // of a plural is not (#432).
        check(
            "Dutch letters and apostrophe",
            split(Language::Dutch, &["ab"], None, "ab's abë zeeën"),
            &["ab", "'", "s", " ", "a", "b", "ë", " ", "z", "e", "e", "ë", "n"],
        );
        // Czech: digits are of the unit too, though the models cut letters from
        // them, and a letter with a caron is, and a hyphen is not (#430).
        check(
            "Czech digits, letters and hyphen",
            split(Language::Czech, &["ab"], None, "ab-li 1ab abř"),
            &["ab", "-", "l", "i", " ", "1", "a", "b", " ", "a", "b", "ř"],
        );
        // Italian: a letter with an accent is one of the unit, and the apostrophe
        // of an elided word is not (#446).
        check(
            "Italian letters and apostrophe",
            split(Language::Italian, &["ab"], None, "l'ab ab' abà èab"),
            &["l", "'", "ab", " ", "ab", "'", " ", "a", "b", "à", " ", "è", "a", "b"],
        );
        // Hindi: a vowel sign, a virama, which joins two consonants, and a nukta
        // are of the unit, and a danda and a hyphen are not (#539).
        check(
            "Hindi signs",
            split(Language::Hindi, &["कर", "पढ"], None, "कर कर्म पढ\u{093C} करो"),
            &["कर", " ", "क", "र", "्", "म", " ", "प", "ढ", "\u{093C}", " ", "क", "र", "ो"],
        );
        check(
            "Hindi marks",
            split(Language::Hindi, &["कर"], None, "कर। कर-कर कर॥"),
            &["कर", "।", " ", "कर", "-", "कर", " ", "कर", "॥"],
        );
        // Arabic: what is written together with the word and a vowel mark are of the
        // unit, and a comma and a quotation mark are not (#540).
        check(
            "Arabic clitics",
            split(Language::Arabic, &["بيت"], None, "بيت وبيت بيتي بيت\u{064C}"),
            &[
                "بيت", " ", "و", "ب", "ي", "ت", " ", "ب", "ي", "ت", "ي", " ", "ب", "ي", "ت",
                "\u{064C}",
            ],
        );
        check(
            "Arabic marks",
            split(Language::Arabic, &["بيت"], None, "بيت، (بيت) «بيت»؟"),
            &["بيت", "،", " ", "(", "بيت", ")", " ", "«", "بيت", "»", "؟"],
        );
        // Afrikaans: a letter with a diacritic and the article as one character are
        // letters of the unit, and a hyphen is not (#422).
        check(
            "Afrikaans units",
            split(Language::Afrikaans, &["boek"], None, "boek boeke boekë ŉboek e-boek"),
            &[
                "boek", " ", "b", "o", "e", "k", "e", " ", "b", "o", "e", "k", "ë", " ", "ŉ", "b",
                "o", "e", "k", " ", "e", "-", "boek",
            ],
        );
        // Marathi: an ending, a visarga and a joiner are of the unit, and a quotation
        // mark and a hyphen are not (#455).
        check(
            "Marathi endings",
            split(Language::Marathi, &["घर"], None, "घर घरात घरः घर\u{200D}"),
            &["घर", " ", "घ", "र", "ा", "त", " ", "घ", "र", "ः", " ", "घ", "र\u{200D}"],
        );
        check(
            "Marathi marks",
            split(Language::Marathi, &["घर"], None, "‘घर’ घर-घर घर."),
            &["‘", "घर", "’", " ", "घर", "-", "घर", " ", "घर", "."],
        );
        // Polish: an ending is of the unit, and so is a letter with a diacritic. A
        // hyphen and a quotation mark are not (#464).
        check(
            "Polish units",
            split(Language::Polish, &["dom"], None, "dom domem domł żdom „dom” dom-dom"),
            &[
                "dom", " ", "d", "o", "m", "e", "m", " ", "d", "o", "m", "ł", " ", "ż", "d", "o",
                "m", " ", "„", "dom", "”", " ", "dom", "-", "dom",
            ],
        );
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
        /// Model, words, text, output without and with them.
        type Case = (&'static str, &'static [&'static str], &'static str, Outputs);
        type Outputs = (&'static [&'static str], &'static [&'static str]);
        let cases: [Case; 5] = [
            (
                "vietnamese.model",
                &["an ninh"],
                "Công an ninh Bình bắt ban ninh.",
                (
                    &["Công an ninh", " ", "Bình", " ", "bắt", " ", "ban ninh", "."],
                    &["Công", " ", "an ninh", " ", "Bình", " ", "bắt", " ", "ban ninh", "."],
                ),
            ),
            (
                "english.model",
                &["New York"],
                "I visited New Yorkshire.",
                (
                    &["I", " ", "visited", " ", "New", " ", "Yorkshire", "."],
                    &["I", " ", "visited", " ", "New", " ", "Yorkshire", "."],
                ),
            ),
            (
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
                "korean.model",
                &["현대 자동차", "현대"],
                "현대증권 현대 자동차를 샀다.",
                (
                    &["현대증권", " ", "현대", " ", "자동차를", " ", "샀다", "."],
                    &["현대증권", " ", "현대", " ", "자동차를", " ", "샀다", "."],
                ),
            ),
            (
                "korean.model",
                &["현대 자동차"],
                "현대 자동차 샀다.",
                (&["현대", " ", "자동차", " ", "샀다", "."], &["현대 자동차", " ", "샀다", "."]),
            ),
        ];
        for (model, words, text, (without, with)) in cases {
            let segmenter = Segmenter::new(open(model));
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

    /// A POS model with the boundary section `boundary` and a classifier of
    /// the tags NOUN and VERB, whose surface features lean the words `verbs`
    /// to VERB. Any other word that `lexicon` does not have scores zero for
    /// both and gets the first (NOUN).
    fn pos_model(
        language: Language,
        boundary: &str,
        verbs: &[&str],
        lexicon: &[(&str, &[(Upos, u32)])],
    ) -> Model {
        let rows: Vec<String> = verbs.iter().map(|word| format!("WS:{word}")).collect();
        let lexicon = lexicon.iter().map(|&(word, tags)| (word.to_string(), tags.to_vec()));
        let tagger = TaggerModel::new(
            vec![Upos::NOUN, Upos::VERB],
            rows.iter().map(|feature| (feature.as_str(), &[0.0, 1.0][..])),
            lexicon.collect::<Vec<(String, LexiconEntry)>>(),
            0.99,
        );
        Model::new(language, BoundaryModel::from_text(boundary), Some(tagger))
    }

    /// A synthetic two-stage segmenter over the boundary section `stage1`
    /// whose stage 2 reaches every tagging path on `あいうえおか`: `あい`
    /// is lexicon-fixed (NOUN), `うえ` is ambiguous in the lexicon and
    /// decided by the candidate-masked argmax (VERB), and `おか` is
    /// unknown and decided by the full argmax (VERB).
    fn two_stage_segmenter(stage1: &str) -> Segmenter {
        let lexicon: [(&str, &[(Upos, u32)]); 2] =
            [("あい", &[(Upos::NOUN, 1)]), ("うえ", &[(Upos::NOUN, 3), (Upos::VERB, 2)])];
        Segmenter::new(pos_model(Language::Japanese, stage1, &["うえ", "おか"], &lexicon))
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
    fn test_whitespace_is_x_before_the_model_and_after_the_user_dictionary() {
        // #597: the tagger has only nouns and verbs.
        let split = two_stage_segmenter(SPLIT_ALL);
        for space in [" ", "\t", "\u{A0}", "\u{2003}", "\u{3000}"] {
            let text = format!("あ{space}い");
            let expected = [("あ", Upos::NOUN), (space, Upos::X), ("い", Upos::NOUN)];
            assert_eq!(pos_checked(&split, &text), owned(&expected), "{text:?}");
            // A registered tag comes first, and is for this space alone.
            let segmenter = two_stage_segmenter(SPLIT_ALL).with_user_dictionary(tagged_dictionary(
                &[],
                &[(space, Upos::PUNCT), ("\u{2002}", Upos::SYM)],
                None,
            ));
            let expected = [("あ", Upos::NOUN), (space, Upos::PUNCT), ("い", Upos::NOUN)];
            assert_eq!(pos_checked(&segmenter, &text), owned(&expected), "{text:?}");
        }
        // A word with a space inside or at its edge is a word for the tagger.
        let words = ["あ い", "\u{3000}あ", "あ\u{3000}"];
        let joined = two_stage_segmenter(JOIN_ALL).with_user_dictionary(dictionary(&words, None));
        for text in words {
            assert_eq!(pos_checked(&joined, text), owned(&[(text, Upos::NOUN)]), "{text:?}");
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
        let untagged = Segmenter::new(open("japanese_pos.model"))
            .with_user_dictionary(dictionary(&all_words, None));
        let tagged = Segmenter::new(open("japanese_pos.model"))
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
            Segmenter::new(open("japanese_pos.model")).with_user_dictionary(dictionary)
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
            Segmenter::new(open("english_pos.model")).with_user_dictionary(dictionary)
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
            let segmenter = Segmenter::new(open(model));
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
        let japanese = || Segmenter::new(open("japanese_pos.model"));
        let plain = japanese();
        let tagged =
            japanese().with_user_dictionary(tagged_dictionary(&[], &[("猫", Upos::VERB)], None));
        let chinese = Segmenter::new(open("chinese_pos.model"));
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
    fn test_segment_with_pos_into_contract() {
        // Same contract as segment_with_pos: the empty sentence gives empty
        // ranges and tags whatever the model (and whatever the buffer held
        // before); otherwise a segmentation model is an error.
        let two_stage = Segmenter::new(open("japanese_pos.model"));
        let boundary_only = Segmenter::new(open("japanese.model"));
        let mut buf = SegmentBuffer::new();
        for segmenter in [&two_stage, &boundary_only] {
            two_stage.segment_with_pos_into("これはテストです。", &mut buf).unwrap();
            let (ranges, tags) = segmenter.segment_with_pos_into("", &mut buf).unwrap();
            assert!(ranges.is_empty() && tags.is_empty(), "{ranges:?} {tags:?}");
        }
        let result = boundary_only.segment_with_pos_into("これはテストです。", &mut buf);
        assert!(matches!(result, Err(LitseaError::PosUnavailable)));
    }

    #[test]
    fn test_user_dictionary_tags_on_segmentation_only_model() {
        // `segment` ignores tags: a tagged and an untagged dictionary give
        // the same tokens, and `segment_with_pos` still needs a two-stage
        // model.
        let untagged = Segmenter::new(open("japanese.model"))
            .with_user_dictionary(dictionary(&["雪だるま"], None));
        let tagged = Segmenter::new(open("japanese.model"))
            .with_user_dictionary(tagged_dictionary(&[], &[("雪だるま", Upos::PROPN)], None));
        for sentence in
            ["雪だるまを作る", "これはテストです。"].iter().chain(STRESS_SENTENCES.iter())
        {
            assert_eq!(segment_checked(&tagged, sentence), untagged.segment(sentence));
        }
        assert!(matches!(
            tagged.segment_with_pos("雪だるまを作る"),
            Err(LitseaError::PosUnavailable)
        ));
    }

    // ---- One-character tag-only entries (#276) ----

    /// A synthetic two-stage segmenter (stage 1 `SPLIT_ALL`, one token per
    /// character) whose stage 2 reaches every tagging path on `あいう`:
    /// `あ` is lexicon-fixed (NOUN), `い` is ambiguous in the lexicon and
    /// decided by the candidate-masked argmax (VERB), and `う` is unknown
    /// and decided by the full argmax (VERB).
    fn one_character_two_stage_segmenter() -> Segmenter {
        let lexicon: [(&str, &[(Upos, u32)]); 2] =
            [("あ", &[(Upos::NOUN, 1)]), ("い", &[(Upos::NOUN, 3), (Upos::VERB, 2)])];
        Segmenter::new(pos_model(Language::Japanese, SPLIT_ALL, &["い", "う"], &lexicon))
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
        let plain = Segmenter::new(open("japanese_pos.model"));
        let tagged = Segmenter::new(open("japanese_pos.model"))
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
        // Full-corpus differential net for the packed scorer:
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
        for (name, model) in [
            ("japanese.model", open("japanese.model")),
            (
                "japanese.model without WC",
                open_without("japanese.model", crate::packed_model::WC_IDS),
            ),
            (
                "japanese.model without TW",
                open_without("japanese.model", crate::packed_model::TW_IDS),
            ),
        ] {
            let segmenter = Segmenter::new(model);
            let mut diverged = 0usize;
            for line in &lines {
                if segmenter.segment(line) != segmenter.segment_reference(line) {
                    diverged += 1;
                }
            }
            assert_eq!(diverged, 0, "{name}: {diverged} of {} lines diverged", lines.len());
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
            ("japanese.model", "彼が学校へ行きました。"),
            ("korean.model", "안녕하세요 반갑습니다"),
            ("vietnamese.model", "Hai nước ký hiệp định hòa bình và hợp tác ."),
        ];
        for (model, nfc) in cases {
            let segmenter = Segmenter::new(open(model));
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
        let segmenter = Segmenter::new(open("vietnamese.model"));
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
    fn test_romanian_letters_segment_like_the_standard() {
        // The letters with a cedilla of older text and the no-break hyphen give
        // the words and the tags of the letters with a comma below and of the
        // ASCII hyphen, and stay in the output (#466).
        let sentences = [
            "Și-a văzut fraţii şi surorile în oraşul Iaşi.",
            "Aceşti cetăţeni n\u{2011}au ştiut să\u{2011}i răspundă.",
        ];
        for name in ["romanian.model", "romanian_pos.model"] {
            let segmenter = Segmenter::new(open(name));
            for sentence in sentences {
                let standard =
                    sentence.replace('ş', "ș").replace('ţ', "ț").replace('\u{2011}', "-");
                let words = segment_checked(&segmenter, sentence);
                assert_eq!(words.concat(), sentence, "{name}");
                let lengths = |words: &[String]| -> Vec<usize> {
                    words.iter().map(|word| word.chars().count()).collect()
                };
                let expected = segment_checked(&segmenter, &standard);
                assert_eq!(lengths(&words), lengths(&expected), "{name}: {words:?}");
                if let Ok(tagged) = segmenter.segment_with_pos(sentence) {
                    let tags = |tagged: Vec<(String, Upos)>| -> Vec<Upos> {
                        tagged.into_iter().map(|(_, tag)| tag).collect()
                    };
                    let expected = segmenter.segment_with_pos(&standard).unwrap();
                    assert_eq!(tags(tagged), tags(expected), "{name}: {sentence}");
                }
            }
        }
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

    /// Training reads the characters that the segmenter scores, and a word takes
    /// only the next characters that combine with it (#548): for every short text
    /// of some characters that combine, and every way to cut it into words.
    #[test]
    fn test_training_reads_the_characters_of_the_segmenter() {
        let cases = [
            (Language::Vietnamese, "oaàqx \u{300}\u{323}", 4),
            (
                Language::Korean,
                "\u{1100}\u{1161}\u{11A8}\u{AC00}e\u{301}\u{323}\u{F57}\u{3099}か",
                3,
            ),
            (Language::Persian, " ي\u{654}ا\u{653}\u{651}\u{64E}", 4),
        ];
        let mut failures = Vec::new();
        let mut buf = SegmentBuffer::new();
        for (language, alphabet, longest) in cases {
            let segmenter = synthetic_segmenter(language, SPLIT_ALL);
            let alphabet: Vec<char> = alphabet.chars().collect();
            let (mut texts, mut changed) = (vec![String::new()], 0);
            for _ in 0..longest {
                let longer = texts.iter().flat_map(|text| {
                    alphabet.iter().map(move |c| format!("{text}{c}")).collect::<Vec<_>>()
                });
                texts = longer.collect();
                for text in &texts {
                    segmenter.packed_context_into(text, &mut buf);
                    let codes = &buf.char_codes[3..buf.char_codes.len() - 3];
                    let scored: String = codes.iter().filter_map(|&c| char::from_u32(c)).collect();
                    let gaps: Vec<usize> = text.char_indices().skip(1).map(|(i, _)| i).collect();
                    for cuts in 0..1usize << gaps.len() {
                        let cut = (0..gaps.len()).filter(|i| cuts >> i & 1 == 1).map(|i| gaps[i]);
                        let ends: Vec<usize> = cut.chain([text.len()]).collect();
                        let starts = [0].into_iter().chain(ends.iter().copied());
                        let words: Vec<&str> =
                            starts.zip(&ends).map(|(start, &end)| &text[start..end]).collect();
                        let trained = normalize_words(&words, language.rewrite());
                        assert_eq!(trained.is_some(), buf.rewritten, "{words:?}");
                        changed += usize::from(trained.is_some());
                        let trained = trained
                            .unwrap_or_else(|| words.iter().map(ToString::to_string).collect());
                        // The first place from the end of each word on where the
                        // text can be cut before it is normalized.
                        let whole: String = text.nfc().collect();
                        let length = text.len();
                        let cut = |end: &usize| {
                            let mut places = gaps.iter().chain([&length]).filter(|p| *p >= end);
                            let place = places.find(|&&place| {
                                let (left, right) = text.split_at(place);
                                left.nfc().chain(right.nfc()).eq(whole.chars())
                            });
                            text[..*place.unwrap()].nfc().count()
                        };
                        let mut next = 0;
                        let right = trained.concat() == scored
                            && trained.iter().zip(&ends).all(|(word, end)| {
                                next += word.chars().count();
                                next == cut(end)
                            });
                        if !right {
                            failures.push(format!("{language} {words:?}: {trained:?}"));
                        }
                    }
                }
            }
            assert!(changed > 100, "{language}: {changed}");
        }
        failures.truncate(20);
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_precomposed_tibetan_letters_segment_like_nfc() {
        // #416: the six letters NFC decomposes, which older texts have. The
        // boundary before such a letter stays before it.
        let segmenter = Segmenter::new(open("classical_tibetan.model"));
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
        let lexicon: [(&str, &[(Upos, u32)]); 2] =
            [("がぎぐげ", &[(Upos::INTJ, 5)]), ("y", &[(Upos::SYM, 5)])];
        Segmenter::new(pos_model(language, stage1, &["うえ", "おか"], &lexicon))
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
        let korean = Segmenter::new(open("korean_pos.model"));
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
        let cases: [(Language, &str, &str, Vec<String>); 12] = [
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
            // Persian: the Arabic letters are the Persian ones (#463).
            (
                Language::Persian,
                "\u{0643}تاب\u{064A}",
                "و کتابی",
                ["و", " ", "کتابی"].map(String::from).to_vec(),
            ),
            (
                Language::Persian,
                "کتابی",
                "و \u{0643}تاب\u{0649}",
                ["و", " ", "\u{0643}تاب\u{0649}"].map(String::from).to_vec(),
            ),
            // Hebrew: the gershayim is the ASCII quotation mark (#442).
            (
                Language::Hebrew,
                "צה\u{05F4}ל",
                "ב צה\"ל",
                ["ב", " ", "צה\"ל"].map(String::from).to_vec(),
            ),
            (
                Language::Hebrew,
                "צה\"ל",
                "ב צה\u{201D}ל",
                ["ב", " ", "צה\u{201D}ל"].map(String::from).to_vec(),
            ),
            // Turkish: the curly apostrophe is the ASCII one (#476).
            (
                Language::Turkish,
                "Kur’an",
                "o Kur'an",
                ["o", " ", "Kur'an"].map(String::from).to_vec(),
            ),
            (
                Language::Turkish,
                "Kur'an",
                "o Kur’an",
                ["o", " ", "Kur’an"].map(String::from).to_vec(),
            ),
            // Romanian: the letters with a cedilla are those with a comma below,
            // and the no-break hyphen is the hyphen (#466).
            (
                Language::Romanian,
                "ora\u{015F}",
                "o ora\u{0219}",
                ["o", " ", "ora\u{0219}"].map(String::from).to_vec(),
            ),
            (
                Language::Romanian,
                "prim-ora\u{0219}",
                "o prim\u{2011}ora\u{015F}",
                ["o", " ", "prim\u{2011}ora\u{015F}"].map(String::from).to_vec(),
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
