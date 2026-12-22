//! Declarative feature-template table and the compiled two-pass scoring
//! model.
//!
//! This module is the single source of truth for the segmentation feature
//! template (issues #136/#138/#139). Three consumers derive from the
//! [`TEMPLATES`] table:
//!
//! 1. The string writer ([`crate::segmenter::Segmenter`]'s `write_attributes`),
//!    which renders feature strings for training and extraction in the
//!    table's emission order.
//! 2. The load-time parser ([`parse_feature_keys`]), which converts a
//!    trained model's string feature keys into packed integer keys once,
//!    when the model is compiled into a [`PackedModel`].
//! 3. The two-pass scorer in `segment()`, which reads the compiled tables:
//!    a static pass scatter-adds every tag-free feature (merged `UW`/`BW`/
//!    `TW`/`QW` probes, `WC` probes, `UC`/`BC`/`TC` dense loads) into a
//!    per-position buffer, and a sequential pass adds the 16 tag-dependent
//!    dense loads.
//!
//! The table order still defines the string writer's emission sequence.
//! Scoring accumulates in two-pass order instead, so segmentation output is
//! not bit-for-bit guaranteed against the string-keyed reference; it is
//! pinned empirically by the exact-equality differential tests (zero
//! divergence across all bundled models and corpora). The language-gated
//! groups (`WC1`..`WC4`, `TW1`..`TW4`, then `QW1`..`QW3`) sit after the
//! base templates;
//! a language's [`TemplateSet`] (from [`templates_for`]) filters the table
//! and keeps its order.
//!
//! The table also decides which model-format version a feature needs
//! ([`TemplateGroup::format_version`]): templates added after the format
//! was first fixed need a version line in the model file, so that an older
//! engine refuses the file rather than scoring it without them (#336).

use rustc_hash::FxHashMap;

use crate::adaboost::AdaBoost;
use crate::language::Language;
use crate::syllable::is_syllable_feature;

/// Boundary-tag id for "U" (unknown / padding).
pub(crate) const TAG_U: u8 = 0;
/// Boundary-tag id for "B" (word start).
pub(crate) const TAG_B: u8 = 1;
/// Boundary-tag id for "O" (word continuation).
pub(crate) const TAG_O: u8 = 2;
/// Tag strings indexed by tag id.
const TAG_STRS: [&str; 3] = ["U", "B", "O"];

/// Padding sentinel strings in context order: B3/B2/B1 precede the text,
/// E1/E2/E3 follow it. Index `k` maps to char code `SENTINEL_BASE + k`.
pub(crate) const SENTINELS: [&str; 6] = ["B3", "B2", "B1", "E1", "E2", "E3"];
/// First sentinel char code, directly above the Unicode scalar range
/// (`char::MAX` is U+10FFFF), so sentinel codes can never collide with a
/// real character's code point.
pub(crate) const SENTINEL_BASE: u32 = 0x11_0000;

/// One slot of a feature template. The payload is the position delta: a slot
/// with delta `d` reads context index `i - 3 + d` for character position `i`.
///
/// - `Tag`: a boundary tag ("U"/"B"/"O"); valid deltas are 0..=2 (positions
///   `i-3`..`i-1` — tags exist only for already-decided positions).
/// - `Chr`: a character (a real character or one of the [`SENTINELS`]);
///   valid deltas are 0..=5 (positions `i-3`..`i+2`).
/// - `Typ`: a character type code; valid deltas are 0..=5.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Slot {
    /// Boundary tag slot (delta 0..=2).
    Tag(u8),
    /// Character slot (delta 0..=5).
    Chr(u8),
    /// Character type slot (delta 0..=5).
    Typ(u8),
}

/// Bits a slot value occupies in a packed key payload: 24 per `Chr` slot
/// (char codes and sentinels are at most 0x110005 < 2^24), 8 per
/// `Tag`/`Typ` slot (tag ids < 3, type ids < 256).
const fn slot_width(slot: Slot) -> u32 {
    match slot {
        Slot::Chr(_) => 24,
        Slot::Tag(_) | Slot::Typ(_) => 8,
    }
}

/// The group a template belongs to. Groups are what a language opts into
/// ([`TemplateSet`]) and what decides the model-format version a feature
/// needs ([`format_version`](Self::format_version)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TemplateGroup {
    /// Shared by every language.
    Base,
    /// `WC*`: one character with one character type.
    Wc,
    /// `TW*`: character trigrams (#336).
    Tw,
    /// `QW*`: character 4-grams (#343).
    Qw,
    /// `SY*`: the syllables around a space (#333). Not slot templates:
    /// they are rendered and scored by `crate::syllable`, outside
    /// [`TEMPLATES`].
    Sy,
}

impl TemplateGroup {
    /// The segmentation-model format version an engine must read to score
    /// this group's features. Version 1 is the format every released
    /// engine up to 0.16.0 reads; those engines drop features they cannot
    /// parse without an error, so a template added later needs a higher
    /// version, which the model file declares in a version line that older
    /// engines refuse (see `crate::adaboost`).
    pub(crate) const fn format_version(self) -> u32 {
        match self {
            TemplateGroup::Base | TemplateGroup::Wc => 1,
            TemplateGroup::Tw => 2,
            TemplateGroup::Qw => 3,
            TemplateGroup::Sy => 4,
        }
    }
}

/// One feature template: a distinct prefix plus an ordered slot list.
/// A feature string renders as `{prefix}:{slot values concatenated}`.
#[derive(Debug)]
pub(crate) struct Template {
    /// Template id; equals the index in [`TEMPLATES`] (pinned by a test).
    /// Carried as [`PackedKey::template`] by every packed key from this
    /// template.
    pub(crate) id: u8,
    /// Feature-string prefix, e.g. `"UW4"`. All prefixes are distinct.
    pub(crate) prefix: &'static str,
    /// Ordered slots concatenated after the `:` separator.
    pub(crate) slots: &'static [Slot],
    /// The group the template belongs to.
    pub(crate) group: TemplateGroup,
}

/// A template of the [`TemplateGroup::Base`] group.
const fn t(id: u8, prefix: &'static str, slots: &'static [Slot]) -> Template {
    Template {
        id,
        prefix,
        slots,
        group: TemplateGroup::Base,
    }
}

/// A template of a language-gated group.
const fn g(group: TemplateGroup, id: u8, prefix: &'static str, slots: &'static [Slot]) -> Template {
    Template {
        id,
        prefix,
        slots,
        group,
    }
}

use Slot::{Chr, Tag, Typ};
use TemplateGroup::{Qw, Tw, Wc};

/// The full feature template in historical emission order. Slot deltas map
/// the classic template variables to context positions: `w1..w6` = `Chr(0..5)`,
/// `c1..c6` = `Typ(0..5)`, `p1..p3` = `Tag(0..2)`.
pub(crate) const TEMPLATES: [Template; 49] = [
    t(0, "UP1", &[Tag(0)]),
    t(1, "UP2", &[Tag(1)]),
    t(2, "UP3", &[Tag(2)]),
    t(3, "BP1", &[Tag(0), Tag(1)]),
    t(4, "BP2", &[Tag(1), Tag(2)]),
    t(5, "UW1", &[Chr(0)]),
    t(6, "UW2", &[Chr(1)]),
    t(7, "UW3", &[Chr(2)]),
    t(8, "UW4", &[Chr(3)]),
    t(9, "UW5", &[Chr(4)]),
    t(10, "UW6", &[Chr(5)]),
    t(11, "BW1", &[Chr(1), Chr(2)]),
    t(12, "BW2", &[Chr(2), Chr(3)]),
    t(13, "BW3", &[Chr(3), Chr(4)]),
    t(14, "UC1", &[Typ(0)]),
    t(15, "UC2", &[Typ(1)]),
    t(16, "UC3", &[Typ(2)]),
    t(17, "UC4", &[Typ(3)]),
    t(18, "UC5", &[Typ(4)]),
    t(19, "UC6", &[Typ(5)]),
    t(20, "BC1", &[Typ(1), Typ(2)]),
    t(21, "BC2", &[Typ(2), Typ(3)]),
    t(22, "BC3", &[Typ(3), Typ(4)]),
    t(23, "TC1", &[Typ(0), Typ(1), Typ(2)]),
    t(24, "TC2", &[Typ(1), Typ(2), Typ(3)]),
    t(25, "TC3", &[Typ(2), Typ(3), Typ(4)]),
    t(26, "TC4", &[Typ(3), Typ(4), Typ(5)]),
    t(27, "UQ1", &[Tag(0), Typ(0)]),
    t(28, "UQ2", &[Tag(1), Typ(1)]),
    t(29, "UQ3", &[Tag(2), Typ(2)]),
    t(30, "BQ1", &[Tag(1), Typ(1), Typ(2)]),
    t(31, "BQ2", &[Tag(1), Typ(2), Typ(3)]),
    t(32, "BQ3", &[Tag(2), Typ(1), Typ(2)]),
    t(33, "BQ4", &[Tag(2), Typ(2), Typ(3)]),
    t(34, "TQ1", &[Tag(1), Typ(0), Typ(1), Typ(2)]),
    t(35, "TQ2", &[Tag(1), Typ(1), Typ(2), Typ(3)]),
    t(36, "TQ3", &[Tag(2), Typ(0), Typ(1), Typ(2)]),
    t(37, "TQ4", &[Tag(2), Typ(1), Typ(2), Typ(3)]),
    // Language-gated groups (see templates_for), after the base templates.
    // Char + char-type mixed features.
    g(Wc, 38, "WC1", &[Chr(2), Typ(3)]),
    g(Wc, 39, "WC2", &[Typ(2), Chr(3)]),
    g(Wc, 40, "WC3", &[Chr(2), Typ(2)]),
    g(Wc, 41, "WC4", &[Chr(3), Typ(3)]),
    // Character trigrams (TinySegmenter's TW1..TW4, #336): TW(k+1) reads
    // the characters at i-3+k, i-2+k and i-1+k.
    g(Tw, 42, "TW1", &[Chr(0), Chr(1), Chr(2)]),
    g(Tw, 43, "TW2", &[Chr(1), Chr(2), Chr(3)]),
    g(Tw, 44, "TW3", &[Chr(2), Chr(3), Chr(4)]),
    g(Tw, 45, "TW4", &[Chr(3), Chr(4), Chr(5)]),
    // Character 4-grams (#343): QW(k+1) reads the characters at i-3+k
    // through i+k. These are the only three 4-gram windows of the
    // six-character context, and all of them span the boundary before i.
    g(Qw, 46, "QW1", &[Chr(0), Chr(1), Chr(2), Chr(3)]),
    g(Qw, 47, "QW2", &[Chr(1), Chr(2), Chr(3), Chr(4)]),
    g(Qw, 48, "QW3", &[Chr(2), Chr(3), Chr(4), Chr(5)]),
];

/// The highest model-format version any template needs: the newest
/// version this engine reads.
pub(crate) const MAX_FORMAT_VERSION: u32 = {
    // The syllable templates are not in TEMPLATES.
    let mut version = TemplateGroup::Sy.format_version();
    let mut i = 0;
    while i < TEMPLATES.len() {
        let v = TEMPLATES[i].group.format_version();
        if v > version {
            version = v;
        }
        i += 1;
    }
    version
};

/// Number of templates whose group needs a model format above version 1.
const VERSIONED_COUNT: usize = {
    let mut n = 0;
    let mut i = 0;
    while i < TEMPLATES.len() {
        if TEMPLATES[i].group.format_version() > 1 {
            n += 1;
        }
        i += 1;
    }
    n
};

/// Ids of the templates whose group needs a model format above version 1,
/// in table order: the only ones [`feature_format_version`] tests, so the
/// check the model loader makes on every weight line stays a few prefix
/// comparisons.
const VERSIONED_IDS: [usize; VERSIONED_COUNT] = {
    let mut ids = [0; VERSIONED_COUNT];
    let mut n = 0;
    let mut i = 0;
    while i < TEMPLATES.len() {
        if TEMPLATES[i].group.format_version() > 1 {
            ids[n] = i;
            n += 1;
        }
        i += 1;
    }
    ids
};

// Every template's payload fits in a `PackedKey` payload.
const _: () = {
    let mut i = 0;
    while i < TEMPLATES.len() {
        let slots = TEMPLATES[i].slots;
        let mut bits = 0;
        let mut j = 0;
        while j < slots.len() {
            bits += slot_width(slots[j]);
            j += 1;
        }
        assert!(bits <= u128::BITS);
        i += 1;
    }
};

/// A packed load-time key: a template id and its slot values,
/// shift-accumulated in slot order with [`slot_width`] bits each (24 per
/// `Chr`, 8 per `Tag`/`Typ`). Every slot value is strictly below its field
/// width, so the encoding is injective over (template, slot values); the
/// widest templates (`QW*`, four `Chr` slots) use 96 payload bits, and the
/// `u128` payload leaves room for templates of up to five characters.
///
/// These keys exist only while a model is compiled
/// ([`PackedModel::build`]); the scoring tables use their own compact keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PackedKey {
    /// The template id (its index in [`TEMPLATES`]).
    pub(crate) template: u8,
    /// The slot values, the last slot in the low bits.
    pub(crate) payload: u128,
}

/// Bits per character code in a [`PackedModel::tw`] key.
const TW_CODE_BITS: u32 = 21;
// Char codes and the six sentinels (from `SENTINEL_BASE`) fit in
// `TW_CODE_BITS`, so `tw_key` is injective.
const _: () = assert!(SENTINEL_BASE + SENTINELS.len() as u32 <= 1 << TW_CODE_BITS);

/// The [`PackedModel::tw`] key of the character triple `(a, b, c)`: three
/// 21-bit codes in a `u64`. The table builder and the scorer both call this,
/// so they agree by construction.
#[inline]
pub(crate) fn tw_key(a: u32, b: u32, c: u32) -> u64 {
    (u64::from(a) << (2 * TW_CODE_BITS)) | (u64::from(b) << TW_CODE_BITS) | u64::from(c)
}

/// The [`PackedModel::qw`] key of the character 4-gram `(a, b, c, d)`: the
/// [`tw_key`] of the leading triple followed by the fourth code, four 21-bit
/// codes in a `u128` (84 bits do not fit a `u64`). The table builder and the
/// scorer both call this, so they agree by construction.
#[inline]
pub(crate) fn qw_key(a: u32, b: u32, c: u32, d: u32) -> u128 {
    (u128::from(tw_key(a, b, c)) << TW_CODE_BITS) | u128::from(d)
}

impl Template {
    /// Packs this template's feature at position `i` into a [`PackedKey`]
    /// (see its docs for the layout).
    ///
    /// # Arguments
    /// * `i` - The character position (same convention as the string writer).
    /// * `tags` - Boundary-tag ids per position (`TAG_U`/`TAG_B`/`TAG_O`).
    /// * `chars` - Char codes per position (code points; sentinels are
    ///   `SENTINEL_BASE + k`).
    /// * `types` - Type ids per position ([`Language::char_type_id`]).
    ///
    /// # Returns
    /// The packed key for this feature.
    ///
    /// Test-only since the two-pass scorers: production code (both the
    /// AdaBoost path and the packed POS path) derives keys at build time
    /// via [`parse_feature_keys`] and scores through the merged tables, but
    /// the pack/parse roundtrip tests keep pinning the key encoding that
    /// the builders decode.
    #[cfg(test)]
    pub(crate) fn pack(&self, i: usize, tags: &[u8], chars: &[u32], types: &[u8]) -> PackedKey {
        let mut payload = 0u128;
        for slot in self.slots {
            let value = match *slot {
                Slot::Tag(d) => u32::from(tags[i - 3 + d as usize]),
                Slot::Typ(d) => u32::from(types[i - 3 + d as usize]),
                Slot::Chr(d) => chars[i - 3 + d as usize],
            };
            payload = (payload << slot_width(*slot)) | u128::from(value);
        }
        PackedKey {
            template: self.id,
            payload,
        }
    }

    /// Returns true when every slot is a `Tag`/`Typ` slot, i.e. the
    /// template's key space is the small mixed-radix product of the tag and
    /// type domains and its weights can live in a direct-indexed dense
    /// table ([`PackedModel::dense`]). 29 of the 49 templates qualify (all
    /// but `UW*`, `BW*`, `WC*`, `TW*`, `QW*`, whose weights live in the
    /// merged-vector hash tables).
    pub(crate) fn is_dense(&self) -> bool {
        self.slots.iter().all(|slot| !matches!(slot, Slot::Chr(_)))
    }

    /// Returns true when the template reads at least one boundary tag, i.e.
    /// it depends on earlier segmentation decisions and must be scored in
    /// the sequential pass (`UP*`, `BP*`, `UQ*`, `BQ*`, `TQ*` — 16
    /// templates). Tag-free templates depend only on the input text and are
    /// scored in the static pass. The hot loop uses hard-coded indices
    /// pinned by tests against the id ranges (`TAG_HEAD_IDS` etc.);
    /// production calls this only once per model compilation, to decide
    /// [`PackedModel::has_tag_features`] (issue #183).
    pub(crate) fn has_tag_slot(&self) -> bool {
        self.slots.iter().any(|slot| matches!(slot, Slot::Tag(_)))
    }

    /// Decodes the slot values out of a [`PackedKey`] payload of this
    /// template, in slot order, walking the slots with their pack widths
    /// ([`slot_width`]). The inverse of the accumulation in
    /// [`parse_feature_keys`] and [`pack`](Self::pack).
    pub(crate) fn slot_values(&self, payload: u128) -> impl Iterator<Item = u32> + '_ {
        let mut shift: u32 = self.slots.iter().map(|&slot| slot_width(slot)).sum();
        self.slots.iter().map(move |&slot| {
            let width = slot_width(slot);
            shift -= width;
            ((payload >> shift) & ((1u128 << width) - 1)) as u32
        })
    }

    /// Decodes the (char code, type id) pair out of a packed key payload of
    /// a template with exactly one `Chr` and one `Typ` slot (the `WC*`
    /// templates).
    pub(crate) fn decode_chr_typ(&self, payload: u128) -> (u32, u8) {
        let (mut chr, mut typ) = (0u32, 0u8);
        for (slot, value) in self.slots.iter().zip(self.slot_values(payload)) {
            match slot {
                Slot::Chr(_) => chr = value,
                Slot::Typ(_) => typ = value as u8,
                Slot::Tag(_) => {}
            }
        }
        (chr, typ)
    }

    /// Number of entries in this template's dense table for a language with
    /// `type_radix` type codes: the mixed-radix product of the slot domains
    /// (3 per `Tag` slot, `type_radix` per `Typ` slot). Only meaningful for
    /// [`is_dense`](Self::is_dense) templates.
    pub(crate) fn dense_size(&self, type_radix: usize) -> usize {
        debug_assert!(self.is_dense());
        self.slots.iter().fold(1, |acc, slot| match slot {
            Slot::Tag(_) => acc * TAG_RADIX,
            Slot::Typ(_) => acc * type_radix,
            Slot::Chr(_) => acc, // unreachable: dense templates have no Chr slot
        })
    }

    /// Mixed-radix dense-table index of this template's feature at position
    /// `i`: `idx = idx * radix + value` over the slots in order. Shares its
    /// definition with [`dense_index_from_key`](Self::dense_index_from_key)
    /// so the scorer and the table builder agree by construction. Only
    /// meaningful for [`is_dense`](Self::is_dense) templates.
    ///
    /// # Arguments
    /// * `i` - The character position (same convention as [`pack`](Self::pack)).
    /// * `tags` - Boundary-tag ids per position.
    /// * `types` - Type ids per position.
    /// * `type_radix` - The language's type-code count.
    ///
    /// # Returns
    /// An index strictly below [`dense_size`](Self::dense_size).
    ///
    /// Test-only since the two-pass scorers hard-code the mixed-radix
    /// expressions per family (both `segment()` and the packed POS scorer's
    /// `predict_seq`): this remains the canonical definition the hard-coded
    /// indices are pinned against.
    #[cfg(test)]
    pub(crate) fn dense_index(
        &self,
        i: usize,
        tags: &[u8],
        types: &[u8],
        type_radix: usize,
    ) -> usize {
        debug_assert!(self.is_dense());
        let mut idx = 0usize;
        for slot in self.slots {
            idx = match *slot {
                Slot::Tag(d) => idx * TAG_RADIX + tags[i - 3 + d as usize] as usize,
                Slot::Typ(d) => idx * type_radix + types[i - 3 + d as usize] as usize,
                Slot::Chr(_) => idx, // unreachable: dense templates have no Chr slot
            };
        }
        idx
    }

    /// Recomputes the dense-table index from a packed key payload produced
    /// by [`pack`](Self::pack) or [`parse_feature_keys`]: the slot values
    /// re-accumulated with the same mixed radices as
    /// [`dense_index`](Self::dense_index).
    pub(crate) fn dense_index_from_key(&self, payload: u128, type_radix: usize) -> usize {
        debug_assert!(self.is_dense());
        let mut idx = 0usize;
        for (slot, value) in self.slots.iter().zip(self.slot_values(payload)) {
            let value = value as usize;
            idx = match slot {
                Slot::Tag(_) => idx * TAG_RADIX + value,
                Slot::Typ(_) => idx * type_radix + value,
                Slot::Chr(_) => idx, // unreachable: dense templates have no Chr slot
            };
        }
        idx
    }
}

/// Radix of a tag slot (`TAG_U`/`TAG_B`/`TAG_O`).
const TAG_RADIX: usize = 3;

/// Template-id ranges of the template families, used to route packed keys
/// into the per-family tables and to partition scoring into the static and
/// sequential passes. The ids are pinned by `test_template_ids_match_indices`
/// and the partition by `test_family_ranges_match_predicates`.
/// `UW*`: sparse (char keyed), tag-free — scored in the static pass.
pub(crate) const UW_IDS: std::ops::Range<usize> = 5..11;
/// `BW*`: sparse (char-bigram keyed), tag-free — scored in the static pass.
pub(crate) const BW_IDS: std::ops::Range<usize> = 11..14;
/// `UC*`, `BC*`, `TC*`: dense, tag-free — scored in the static pass.
pub(crate) const TYPE_ONLY_IDS: std::ops::Range<usize> = 14..27;
/// First template id of the `BC*` family (within [`TYPE_ONLY_IDS`]).
pub(crate) const BC_FIRST_ID: usize = 20;
/// First template id of the `TC*` family (within [`TYPE_ONLY_IDS`]).
pub(crate) const TC_FIRST_ID: usize = 23;
/// `UP*`, `BP*`: dense, tag-dependent — scored in the sequential pass
/// (via hard-coded indices pinned by tests against these ranges).
#[cfg(test)]
pub(crate) const TAG_HEAD_IDS: std::ops::Range<usize> = 0..5;
/// `UQ*`, `BQ*`, `TQ*`: dense, tag-dependent — scored in the sequential
/// pass (via hard-coded indices pinned by tests against these ranges).
#[cfg(test)]
pub(crate) const TAG_TAIL_IDS: std::ops::Range<usize> = 27..38;
/// `WC*`: sparse (char/type keyed), tag-free — scored in the static pass;
/// emitted only for languages whose [`TemplateSet`] has `wc`.
pub(crate) const WC_IDS: std::ops::Range<usize> = 38..42;
/// `TW*`: sparse (char-trigram keyed), tag-free — scored in the static
/// pass; emitted only for languages whose [`TemplateSet`] has `tw`.
pub(crate) const TW_IDS: std::ops::Range<usize> = 42..46;
/// `QW*`: sparse (char-4-gram keyed), tag-free — scored in the static
/// pass; emitted only for languages whose [`TemplateSet`] has `qw`.
pub(crate) const QW_IDS: std::ops::Range<usize> = 46..49;

/// Returns true when `feature` (a rendered attribute string such as
/// `"UP1:U"`, or a model-file line starting with one) belongs to one of the
/// 16 tag-dependent templates (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`). Used by
/// [`Extractor`](crate::extractor::Extractor)'s tag-free extraction
/// (issue #183) to drop those features so the trained model is pointwise
/// and [`PackedModel::has_tag_features`] stays false.
pub(crate) fn is_tag_dependent_feature(feature: &str) -> bool {
    TEMPLATES.iter().any(|t| t.has_tag_slot() && renders(t, feature))
}

/// Returns true when `feature` starts with `template`'s prefix and the `:`
/// separator, i.e. it is a string of that template.
fn renders(template: &Template, feature: &str) -> bool {
    feature.starts_with(template.prefix)
        && feature.as_bytes().get(template.prefix.len()) == Some(&b':')
}

/// Returns the model-format version an engine must read to score
/// `feature` (a model-file feature string): the
/// [`TemplateGroup::format_version`] of its template. A string of no
/// template needs version 1: every engine ignores strings it cannot parse.
pub(crate) fn feature_format_version(feature: &str) -> u32 {
    if is_syllable_feature(feature) {
        return TemplateGroup::Sy.format_version();
    }
    VERSIONED_IDS
        .iter()
        .map(|&id| &TEMPLATES[id])
        .filter(|t| renders(t, feature))
        .map(|t| t.group.format_version())
        .max()
        .unwrap_or(1)
}

/// The template groups a language uses, beyond the [`TemplateGroup::Base`]
/// templates every language uses. Chosen per language by [`templates_for`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TemplateSet {
    /// Whether the `WC*` templates are used.
    pub(crate) wc: bool,
    /// Whether the `TW*` templates are used.
    pub(crate) tw: bool,
    /// Whether the `QW*` templates are used.
    pub(crate) qw: bool,
    /// Whether the `SY*` syllable templates are used (rendered by
    /// `crate::syllable`, not by [`TemplateSet::templates`]).
    pub(crate) sy: bool,
}

impl TemplateSet {
    /// Every template group, for tests that exercise all templates whatever
    /// the languages use.
    #[cfg(test)]
    pub(crate) const ALL: TemplateSet = TemplateSet {
        wc: true,
        tw: true,
        qw: true,
        sy: true,
    };

    /// Returns true when `template`'s group is in this set.
    pub(crate) fn contains(self, template: &Template) -> bool {
        match template.group {
            TemplateGroup::Base => true,
            TemplateGroup::Wc => self.wc,
            TemplateGroup::Tw => self.tw,
            TemplateGroup::Qw => self.qw,
            TemplateGroup::Sy => self.sy,
        }
    }

    /// The templates of this set, in [`TEMPLATES`] order (the emission
    /// order of the string writer).
    pub(crate) fn templates(self) -> impl Iterator<Item = &'static Template> + Clone {
        let all: &'static [Template] = &TEMPLATES;
        all.iter().filter(move |t| self.contains(t))
    }
}

/// Returns the template groups `language` uses.
///
/// Japanese, Chinese and Cantonese use the `WC*` char/type mixed
/// templates; Korean, English, Thai, Classical Chinese, Vietnamese and Lao
/// do not. For Korean and English, the type distributions
/// are dominated by a single class (uniform Hangul syllables for Korean,
/// lowercase Latin for English) and the whitespace signal already resolves
/// most boundaries, so `WC*` adds noise rather than information. For Thai,
/// `WC*` made no difference beyond the standard error on the UD Thai-TUD
/// dev split (issue #332), so the model without them, which reads fewer
/// features, wins.
///
/// Japanese, English, Thai and Lao use the `TW*` character trigrams; Chinese,
/// Korean, Classical Chinese, Vietnamese and Cantonese do not. On the dev splits of UD r2.18 (issue #336), the trigrams
/// raised the best Word F1 by more than one standard error for Japanese
/// (+0.26 points), English (+0.18) and Thai (+4.76; the UD Thai-TUD train
/// split has only 148 distinct characters, so character pairs carry little
/// word knowledge). For Chinese (-0.14) and Korean (-0.01) they did not
/// help.
///
/// Thai and Lao also use the `QW*` character 4-grams; the other languages do
/// not.
/// On the same dev splits (issue #343), the 4-grams raised the best Word F1
/// by more than one standard error for Thai (+0.90 points) and English
/// (+0.09), but not for Japanese (-0.11), Chinese (-0.16) or Korean
/// (-0.01). On the test split, the English model retrained with them gained
/// 0.01 points, for 14% more segmentation instructions and twice the file
/// size, so English does not use them. Their gain comes with larger models:
/// at the feature counts of the models trained without them, they did not
/// help.
///
/// Classical Chinese uses none of the three groups. On leave-one-document-out
/// over the eight works of the UD Classical_Chinese-Kyoto train split
/// (issue #334), none of them raised the best Word F1: `WC*` -0.06 points,
/// `TW*` -0.01 and `QW*` -0.02, each within one standard error. Kyoto's dev
/// split shares most of its works with train, so the choice was made on
/// held-out works rather than dev, where the groups did not help either.
///
/// Vietnamese uses the `SY*` syllable templates and none of the three
/// groups; the other languages do not use `SY*`. On the UD Vietnamese-VTB
/// dev split (issue #333), the syllable templates raised the Word F1 by
/// 2.74 points (standard error 0.18); on top of them, `TW*` lowered it by
/// 0.44 points (0.13), and `QW*` (+0.03) and `WC*` (-0.02 and +0.06 with
/// the final syllable settings) were within one standard error. The other
/// languages do not separate syllables with spaces and were not tried with
/// `SY*`.
///
/// Cantonese uses Chinese's groups: `WC*` only. On leave-one-document-out
/// over three of the four documents of UD Cantonese-HK (issue #382),
/// training on them alone, dropping `WC*` lowered the pooled Word F1 by
/// 0.79 points (standard error 0.29), and adding `TW*`, `QW*` or both
/// lowered it by 1.0 to 2.0 points. With UD Chinese-GSD's train split in
/// the training data, as for the bundled models, dropping `WC*` was within
/// one standard error (+0.10 points, standard error 0.21), and adding
/// `TW*` (-0.32, 0.21) or `QW*` (-0.32, 0.20) still lowered it.
///
/// Lao uses Thai's groups: `TW*` and `QW*`. On the HVULao_NLP dev split
/// (issue #388), with none of the three groups the Word F1 was 8.47
/// points below `TW*` alone (standard error 0.32), adding `QW*` to `TW*`
/// raised it by 0.85 points (0.16), and adding `WC*` to both was within
/// one standard error (+0.09, 0.10).
///
/// The match is deliberately exhaustive (no wildcard arm), and every arm
/// names every field: adding a language or a group must be a compile error
/// here, so each decision is made explicitly rather than inherited silently.
pub(crate) const fn templates_for(language: Language) -> TemplateSet {
    match language {
        Language::Japanese => TemplateSet {
            wc: true,
            tw: true,
            qw: false,
            sy: false,
        },
        Language::Chinese | Language::Cantonese => TemplateSet {
            wc: true,
            tw: false,
            qw: false,
            sy: false,
        },
        Language::Korean => TemplateSet {
            wc: false,
            tw: false,
            qw: false,
            sy: false,
        },
        Language::English => TemplateSet {
            wc: false,
            tw: true,
            qw: false,
            sy: false,
        },
        Language::Thai | Language::Lao => TemplateSet {
            wc: false,
            tw: true,
            qw: true,
            sy: false,
        },
        Language::ClassicalChinese => TemplateSet {
            wc: false,
            tw: false,
            qw: false,
            sy: false,
        },
        Language::Vietnamese => TemplateSet {
            wc: false,
            tw: false,
            qw: false,
            sy: true,
        },
    }
}

/// Returns whether `language` decides the two gaps around a space
/// together (issue #333): for Vietnamese, a space separates syllables and
/// is either inside a word or between two, so both gaps always carry the
/// same label. The segmenter then decides a single space between two other
/// characters by the sum of the margins of its two gaps, and puts a
/// boundary on every gap of a space at the edge of the sentence or of a run
/// of spaces. A model with tag-dependent features decides the two gaps of a
/// single space one by one (each decision depends on the previous ones) and
/// gets only the boundaries at the edges and in runs.
///
/// Lao decides them together too (issue #388): in its training corpus, a
/// space between two words is a token of its own and a space inside a
/// word (the raw text has some) is part of the word, so both gaps of a
/// space carry the same label. On the HVULao_NLP dev split, deciding them
/// together raised the Word F1 by 0.16 points (standard error 0.03).
///
/// Exhaustive like [`templates_for`], for the same reason.
pub(crate) const fn joint_spaces(language: Language) -> bool {
    match language {
        Language::Vietnamese | Language::Lao => true,
        Language::Japanese
        | Language::Chinese
        | Language::Korean
        | Language::English
        | Language::Thai
        | Language::ClassicalChinese
        | Language::Cantonese => false,
    }
}

/// Parses a model feature string against the templates of `set`, with
/// `language`'s type codes, and pushes the packed key of every slot-value
/// tuple that renders exactly this string. Strings no template can generate
/// (unknown prefix, a template outside `set`, foreign type codes, leftover
/// input) push nothing — such features are unreachable from the attribute
/// writer, so omitting them from the packed map cannot change any score.
///
/// Templates with at most two `Chr` slots parse uniquely (tags are single
/// characters, type-code sets are prefix-free, and sentinel-vs-char choices
/// are forced by full consumption). A template with three or four `Chr`
/// slots can render one string from several contexts, because a sentinel
/// renders as two characters: `TW2:B1B1` is (sentinel `B1`, `B`, `1`) or
/// (`B`, `1`, sentinel `B1`), and `QW1:B2B1B1` has three readings. Pushing
/// every parse gives each context the string's weight, which is what the
/// string-keyed reference does: it cannot tell the contexts apart either.
///
/// # Arguments
/// * `language` - The language whose type codes to parse with.
/// * `set` - The templates to parse against.
/// * `feature` - The feature string from a trained model.
/// * `keys` - Output buffer; cleared by the caller, appended to here.
pub(crate) fn parse_feature_keys(
    language: Language,
    set: TemplateSet,
    feature: &str,
    keys: &mut Vec<PackedKey>,
) {
    // The prefix ends at the first ':' (no prefix contains one), and the
    // prefixes are distinct, so at most one template matches. One lookup
    // per feature keeps the model load cheap: the loader parses every line.
    let Some((prefix, rest)) = feature.split_once(':') else {
        return;
    };
    let Some(template) = TEMPLATES.iter().find(|t| t.prefix == prefix) else {
        return;
    };
    if set.contains(template) {
        parse_slots(language, template.slots, rest, template.id, 0, keys);
    }
}

/// Recursive helper for [`parse_feature_keys`]: tries every way the next
/// slot could have rendered the head of `rest`, and pushes a key of
/// `template` when all slots and all input are consumed. `payload`
/// accumulates the slot values exactly as [`Template::pack`] does.
fn parse_slots(
    language: Language,
    slots: &[Slot],
    rest: &str,
    template: u8,
    payload: u128,
    keys: &mut Vec<PackedKey>,
) {
    let Some((&slot, tail)) = slots.split_first() else {
        if rest.is_empty() {
            keys.push(PackedKey { template, payload });
        }
        return;
    };
    let shifted = payload << slot_width(slot);
    match slot {
        Slot::Tag(_) => {
            for (id, tag) in TAG_STRS.iter().enumerate() {
                if let Some(r) = rest.strip_prefix(tag) {
                    parse_slots(language, tail, r, template, shifted | id as u128, keys);
                }
            }
        }
        Slot::Typ(_) => {
            for (id, code) in language.type_codes().iter().enumerate() {
                if let Some(r) = rest.strip_prefix(code) {
                    parse_slots(language, tail, r, template, shifted | id as u128, keys);
                }
            }
        }
        Slot::Chr(_) => {
            for (k, sentinel) in SENTINELS.iter().enumerate() {
                if let Some(r) = rest.strip_prefix(sentinel) {
                    let code = SENTINEL_BASE + k as u32;
                    parse_slots(language, tail, r, template, shifted | u128::from(code), keys);
                }
            }
            if let Some(c) = rest.chars().next() {
                let r = &rest[c.len_utf8()..];
                let code = u128::from(u32::from(c));
                parse_slots(language, tail, r, template, shifted | code, keys);
            }
        }
    }
}

/// An [`AdaBoost`]-format model compiled for two-pass scoring in
/// `segment()`.
///
/// "AdaBoost model" here means the on-disk format/struct, not necessarily
/// AdaBoost boosting as the training algorithm: this also compiles
/// two-stage models' stage-1 boundary classifier, which is trained as a
/// 2-class Averaged Perceptron and losslessly collapsed into `AdaBoost`
/// format (see `crate::trainer`'s module docs) before it ever reaches this
/// builder.
///
/// Char-bearing templates live in merged-vector hash tables — one probe
/// covers a whole family at a text position, and the contributions are
/// scatter-added into a per-position static score in a single pass over the
/// sentence. Tag/type-only templates are compiled into dense tables indexed
/// by [`Template::dense_index`] (unset entries stay `0.0`, equivalent to a
/// hash-map miss); [`build`](Self::build) keeps only the views the two
/// passes read: the `uc`/`bc`/`tc` scatter vectors of the type-only tables
/// and the [`SequentialFold`] of the tag-dependent ones (issue #318). The
/// bias is read from the learner.
///
/// A group's table is non-empty only if the [`TemplateSet`] the model was
/// built for contains the group ([`build`](Self::build) parses only the
/// set's templates), so the scorer gates each language-gated group on its
/// table alone and never looks at the language.
#[derive(Debug)]
pub(crate) struct PackedModel {
    /// Char code -> `[UW1..UW6]` weights: one probe per text position
    /// covers all six unigram-word templates (scatter-added to the six
    /// neighboring decision positions).
    pub(crate) uw: FxHashMap<u32, [f64; 6]>,
    /// `(a << 24) | b` (adjacent char codes) -> `[BW1..BW3]` weights: one
    /// probe per adjacent pair covers all three bigram-word templates.
    pub(crate) bw: FxHashMap<u64, [f64; 3]>,
    /// Char code -> merged `WC*` row (Japanese/Chinese only): a flat
    /// `[slot 0..4][type_id 0..type_radix]` array (length
    /// `4 * type_radix`), so one probe per text position covers all four
    /// char/type templates; the type dimension is direct-indexed. Slot
    /// order follows the `WC1`..`WC4` template order (#157).
    pub(crate) wc: FxHashMap<u32, Box<[f64]>>,
    /// [`tw_key`] of a character triple -> `[TW1..TW4]` weights: one probe
    /// per triple covers all four trigram templates (#336). Empty unless the
    /// language uses `TW*`.
    pub(crate) tw: FxHashMap<u64, [f64; 4]>,
    /// [`qw_key`] of a character 4-gram -> `[QW1..QW3]` weights: one probe
    /// per 4-gram covers all three 4-gram templates (#343). Empty unless the
    /// language uses `QW*`.
    pub(crate) qw: FxHashMap<u128, [f64; 3]>,
    /// `SY*` feature string -> weight (#333): syllables vary in length, so
    /// the scorer renders each string and probes it. Empty unless the
    /// language uses `SY*`.
    pub(crate) sy: FxHashMap<String, f64>,
    /// Type id -> `[UC1..UC6]` weights: the scatter twin of the `UC*`
    /// dense tables (one direct index per position).
    pub(crate) uc: Vec<[f64; 6]>,
    /// Type-id pair (`t1 * T + t2`) -> `[BC1..BC3]` weights.
    pub(crate) bc: Vec<[f64; 3]>,
    /// Type-id triple (`(t1 * T + t2) * T + t3`) -> `[TC1..TC4]` weights.
    pub(crate) tc: Vec<[f64; 4]>,
    /// True iff any tag-dependent (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`) table
    /// holds a non-zero weight. When false, the model is pointwise: the
    /// tag-dependent weights all add `0.0`, so `segment()` skips the
    /// sequential pass and its tag bookkeeping entirely (issue #183). The
    /// two paths are exactly equivalent — the skipped loads contribute
    /// nothing — so the gate cannot change output.
    pub(crate) has_tag_features: bool,
    /// The 16 tag-dependent tables folded into the four the sequential
    /// pass reads (issue #318); empty when `has_tag_features` is false.
    pub(crate) fold: SequentialFold,
}

/// The sequential pass's view of the 16 tag-dependent dense tables, folded
/// at build time into one table per group of terms (issue #318). With
/// `p1..p3` the boundary tags at context positions `i-3..i-1`, `c1..c4`
/// the type ids at `i-3..=i`, `T` the language's type radix and
/// `ci = ((c1 * T + c2) * T + c3) * T + c4`, the tag-dependent score at
/// position `i` is `p1_type[p1 * T + c1] + p2_types[p2 * T^4 + ci] +
/// tags[p1 * 9 + p2 * 3 + p3] + p3_types[p3 * T^4 + ci]`.
///
/// Each entry is the sum of the dense entries it covers, added in template
/// order, so the f64 additions happen in another order than summing the
/// 16 tables position by position; the segmentation is pinned to the
/// string-keyed reference by the differential tests.
#[derive(Debug, Default)]
pub(crate) struct SequentialFold {
    /// `UP1`..`UP3`, `BP1`, `BP2` per `(p1, p2, p3)`.
    pub(crate) tags: [f64; 27],
    /// `UQ1` per `(p1, c1)`.
    pub(crate) p1_type: Box<[f64]>,
    /// `UQ2`, `BQ1`, `BQ2`, `TQ1`, `TQ2` per `(p2, c1..c4)`.
    pub(crate) p2_types: Box<[f64]>,
    /// `UQ3`, `BQ3`, `BQ4`, `TQ3`, `TQ4` per `(p3, c1..c4)`.
    pub(crate) p3_types: Box<[f64]>,
}

impl SequentialFold {
    /// Folds the tag-dependent tables of `dense` for type radix `t`.
    ///
    /// # Arguments
    /// * `dense` - The dense tables, indexed by template id.
    /// * `t` - The language's type radix.
    ///
    /// # Returns
    /// The folded tables.
    fn build(dense: &[Vec<f64>], t: usize) -> Self {
        let d = dense;
        let mut tags = [0.0; 27];
        for p1 in 0..TAG_RADIX {
            for p2 in 0..TAG_RADIX {
                for p3 in 0..TAG_RADIX {
                    tags[p1 * 9 + p2 * 3 + p3] =
                        d[0][p1] + d[1][p2] + d[2][p3] + d[3][p1 * 3 + p2] + d[4][p2 * 3 + p3];
                }
            }
        }
        let t4 = t * t * t * t;
        let mut p1_type = vec![0.0; TAG_RADIX * t];
        let mut p2_types = vec![0.0; TAG_RADIX * t4];
        let mut p3_types = vec![0.0; TAG_RADIX * t4];
        for p in 0..TAG_RADIX {
            for c1 in 0..t {
                p1_type[p * t + c1] = d[27][p * t + c1];
                for c2 in 0..t {
                    for c3 in 0..t {
                        for c4 in 0..t {
                            let ci = ((c1 * t + c2) * t + c3) * t + c4;
                            p2_types[p * t4 + ci] = d[28][p * t + c2]
                                + d[30][(p * t + c2) * t + c3]
                                + d[31][(p * t + c3) * t + c4]
                                + d[34][((p * t + c1) * t + c2) * t + c3]
                                + d[35][((p * t + c2) * t + c3) * t + c4];
                            p3_types[p * t4 + ci] = d[29][p * t + c3]
                                + d[32][(p * t + c2) * t + c3]
                                + d[33][(p * t + c3) * t + c4]
                                + d[36][((p * t + c1) * t + c2) * t + c3]
                                + d[37][((p * t + c2) * t + c3) * t + c4];
                        }
                    }
                }
            }
        }
        SequentialFold {
            tags,
            p1_type: p1_type.into_boxed_slice(),
            p2_types: p2_types.into_boxed_slice(),
            p3_types: p3_types.into_boxed_slice(),
        }
    }
}

impl PackedModel {
    /// Compiles the learner's string-keyed weights into the two-pass
    /// scoring tables for `language` and the templates of `set`. Called
    /// once per model (re)load, not on the hot path.
    ///
    /// Dense-eligible templates get a 0.0-initialized table sized by
    /// [`Template::dense_size`]; `UW*`/`BW*`/`TW*`/`QW*` keys are decoded
    /// into the merged-vector maps (family slot = template id offset within
    /// the family); `WC*` keys are decoded into per-character rows laid out
    /// `[slot][type_id]` (see the `wc` field docs).
    ///
    /// # Arguments
    /// * `language` - The language whose type codes to compile with.
    /// * `set` - The templates to compile (the language's, from
    ///   [`templates_for`], outside tests).
    /// * `learner` - The learner whose feature weights to compile.
    ///
    /// # Returns
    /// A `PackedModel` mirroring every feature of `learner` that the
    /// attribute writer can generate for `language` and `set`.
    pub(crate) fn build(language: Language, set: TemplateSet, learner: &AdaBoost) -> Self {
        let type_radix = language.type_codes().len();
        let mut uw: FxHashMap<u32, [f64; 6]> = FxHashMap::default();
        let mut bw: FxHashMap<u64, [f64; 3]> = FxHashMap::default();
        let mut wc: FxHashMap<u32, Box<[f64]>> = FxHashMap::default();
        let mut tw: FxHashMap<u64, [f64; 4]> = FxHashMap::default();
        let mut qw: FxHashMap<u128, [f64; 3]> = FxHashMap::default();
        let mut sy: FxHashMap<String, f64> = FxHashMap::default();
        let mut dense: Vec<Vec<f64>> = TEMPLATES
            .iter()
            .map(|t| if t.is_dense() { vec![0.0; t.dense_size(type_radix)] } else { Vec::new() })
            .collect();
        let mut keys = Vec::new();
        for (feature, weight) in learner.feature_weights() {
            if set.sy && is_syllable_feature(feature) {
                sy.insert(feature.to_string(), weight);
                continue;
            }
            keys.clear();
            parse_feature_keys(language, set, feature, &mut keys);
            for &key in &keys {
                let tid = usize::from(key.template);
                let template = &TEMPLATES[tid];
                if template.is_dense() {
                    let idx = template.dense_index_from_key(key.payload, type_radix);
                    dense[tid][idx] = weight;
                } else if UW_IDS.contains(&tid) {
                    // Single Chr slot: the payload is the char code.
                    let code = key.payload as u32;
                    uw.entry(code).or_insert([0.0; 6])[tid - UW_IDS.start] = weight;
                } else if BW_IDS.contains(&tid) {
                    // Two Chr slots: (a << 24) | b in the low 48 bits, the
                    // same layout the scatter pass builds from adjacent
                    // char codes.
                    bw.entry(key.payload as u64).or_insert([0.0; 3])[tid - BW_IDS.start] = weight;
                } else if WC_IDS.contains(&tid) {
                    let (chr, typ) = template.decode_chr_typ(key.payload);
                    let row = wc
                        .entry(chr)
                        .or_insert_with(|| vec![0.0; 4 * type_radix].into_boxed_slice());
                    row[(tid - WC_IDS.start) * type_radix + typ as usize] = weight;
                } else if TW_IDS.contains(&tid) {
                    // Three Chr slots, repacked into the scorer's key.
                    let mut codes = template.slot_values(key.payload);
                    let (a, b, c) = (codes.next(), codes.next(), codes.next());
                    let (Some(a), Some(b), Some(c)) = (a, b, c) else {
                        unreachable!("TW templates have three Chr slots");
                    };
                    tw.entry(tw_key(a, b, c)).or_insert([0.0; 4])[tid - TW_IDS.start] = weight;
                } else if QW_IDS.contains(&tid) {
                    // Four Chr slots, repacked into the scorer's key.
                    let mut codes = template.slot_values(key.payload);
                    let (a, b, c, d) = (codes.next(), codes.next(), codes.next(), codes.next());
                    let (Some(a), Some(b), Some(c), Some(d)) = (a, b, c, d) else {
                        unreachable!("QW templates have four Chr slots");
                    };
                    qw.entry(qw_key(a, b, c, d)).or_insert([0.0; 3])[tid - QW_IDS.start] = weight;
                } else {
                    unreachable!("template {tid} belongs to no table family");
                }
            }
        }
        // Derive the scatter twins of the type-only dense tables: family
        // slot k of entry v holds dense[first_id + k][v]. The dense tables
        // are dropped after build: these views trade memory (a few KB) for
        // one direct index per position in the static pass.
        let t = type_radix;
        let uc: Vec<[f64; 6]> = (0..t)
            .map(|v| std::array::from_fn(|k| dense[TYPE_ONLY_IDS.start + k][v]))
            .collect();
        let bc: Vec<[f64; 3]> =
            (0..t * t).map(|v| std::array::from_fn(|k| dense[BC_FIRST_ID + k][v])).collect();
        let tc: Vec<[f64; 4]> = (0..t * t * t)
            .map(|v| std::array::from_fn(|k| dense[TC_FIRST_ID + k][v]))
            .collect();
        // One linear scan at build time decides the pointwise fast path
        // (#183): a model whose tag-dependent tables are all zero scores
        // identically without the sequential pass.
        let has_tag_features = TEMPLATES
            .iter()
            .enumerate()
            .any(|(tid, tpl)| tpl.has_tag_slot() && dense[tid].iter().any(|&w| w != 0.0));
        // Pointwise models never run the sequential pass, so they skip the
        // fold and its memory (up to about 0.5 MB for Korean).
        let fold = if has_tag_features {
            SequentialFold::build(&dense, t)
        } else {
            SequentialFold::default()
        };
        PackedModel {
            uw,
            bw,
            wc,
            tw,
            qw,
            sy,
            uc,
            bc,
            tc,
            has_tag_features,
            fold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_ids_match_indices() {
        for (i, template) in TEMPLATES.iter().enumerate() {
            assert_eq!(template.id as usize, i, "id mismatch at {}", template.prefix);
        }
    }

    #[test]
    fn test_template_prefixes_distinct() {
        // parse_feature_keys splits a feature at its first ':' and looks the
        // prefix up, which needs prefixes without ':' that are distinct.
        for (i, a) in TEMPLATES.iter().enumerate() {
            assert!(!a.prefix.contains(':'), "{}", a.prefix);
            for b in &TEMPLATES[i + 1..] {
                assert_ne!(a.prefix, b.prefix);
            }
        }
    }

    #[test]
    fn test_template_slot_deltas_in_range() {
        for template in &TEMPLATES {
            for slot in template.slots {
                match *slot {
                    Slot::Tag(d) => assert!(d <= 2, "{}: tag delta {d}", template.prefix),
                    Slot::Chr(d) | Slot::Typ(d) => {
                        assert!(d <= 5, "{}: delta {d}", template.prefix)
                    }
                }
            }
        }
    }

    #[test]
    fn test_templates_for_language_gating() {
        // Exact template prefixes per language, in table (id) order: the
        // 38 base templates plus the language's gated groups.
        let base: Vec<&str> = TEMPLATES
            .iter()
            .filter(|t| t.group == TemplateGroup::Base)
            .map(|t| t.prefix)
            .collect();
        assert_eq!(base.len(), 38);
        let with = |extra: &[&'static str]| -> Vec<&'static str> {
            base.iter().chain(extra).copied().collect()
        };
        let wc = ["WC1", "WC2", "WC3", "WC4"];
        let tw = ["TW1", "TW2", "TW3", "TW4"];
        let qw = ["QW1", "QW2", "QW3"];
        let wc_tw: Vec<&str> = wc.iter().chain(&tw).copied().collect();
        let tw_qw: Vec<&str> = tw.iter().chain(&qw).copied().collect();
        let expected = [
            (Language::Japanese, with(&wc_tw)),
            (Language::Chinese, with(&wc)),
            (Language::Korean, with(&[])),
            (Language::English, with(&tw)),
            (Language::Thai, with(&tw_qw)),
            (Language::ClassicalChinese, with(&[])),
            (Language::Vietnamese, with(&[])),
            (Language::Cantonese, with(&wc)),
            (Language::Lao, with(&tw_qw)),
        ];
        let mut mismatched = Vec::new();
        for (language, prefixes) in expected {
            let set = templates_for(language);
            let got: Vec<&str> = set.templates().map(|t| t.prefix).collect();
            if got != prefixes {
                mismatched.push(language);
            }
            let ids: Vec<u8> = set.templates().map(|t| t.id).collect();
            assert!(ids.windows(2).all(|w| w[0] < w[1]), "{language}: ids not increasing");
        }
        assert!(mismatched.is_empty(), "template sets differ for {mismatched:?}");
        // The full set is the whole table.
        assert_eq!(TemplateSet::ALL.templates().count(), TEMPLATES.len());
        // The SY templates (#333) are outside TEMPLATES; only Vietnamese
        // uses them. Vietnamese and Lao (#388) decide a space's two gaps
        // together.
        for language in ALL_LANGUAGES {
            let vietnamese = language == Language::Vietnamese;
            assert_eq!(templates_for(language).sy, vietnamese, "{language}");
            let joint = vietnamese || language == Language::Lao;
            assert_eq!(joint_spaces(language), joint, "{language}");
        }
    }

    #[test]
    fn test_template_groups_match_id_ranges() {
        // The language-gated groups are exactly the WC/TW/QW id ranges; TW
        // needs model format version 2 and QW version 3, the others 1.
        for template in &TEMPLATES {
            let id = usize::from(template.id);
            let group = template.group;
            assert_eq!(group == TemplateGroup::Wc, WC_IDS.contains(&id), "{}", template.prefix);
            assert_eq!(group == TemplateGroup::Tw, TW_IDS.contains(&id), "{}", template.prefix);
            assert_eq!(group == TemplateGroup::Qw, QW_IDS.contains(&id), "{}", template.prefix);
            let version = match group {
                TemplateGroup::Tw => 2,
                TemplateGroup::Qw => 3,
                TemplateGroup::Sy => unreachable!("SY templates are not in TEMPLATES"),
                TemplateGroup::Base | TemplateGroup::Wc => 1,
            };
            assert_eq!(group.format_version(), version, "{}", template.prefix);
        }
        assert_eq!(TemplateGroup::Sy.format_version(), 4);
        assert_eq!(MAX_FORMAT_VERSION, 4);
        assert_eq!(VERSIONED_IDS.to_vec(), TW_IDS.chain(QW_IDS).collect::<Vec<_>>());
    }

    #[test]
    fn test_feature_format_version() {
        for f in ["TW1:abc", "TW4:B2B1あ", "TW2:x\t0.5"] {
            assert_eq!(feature_format_version(f), 2, "{f}");
        }
        for f in ["QW1:abcd", "QW3:あいうE1", "QW2:wxyz\t0.5"] {
            assert_eq!(feature_format_version(f), 3, "{f}");
        }
        for f in ["SY1:hôm", "SY2:</s>", "SY3:<s> nay", "SY1:", "SY3:a b\t0.5"] {
            assert_eq!(feature_format_version(f), 4, "{f}");
        }
        // Templates of version 1, strings of no template, and near-misses
        // without the ':' separator or with another prefix need version 1.
        for f in [
            "UW1:あ",
            "WC1:あI",
            "TQ1:UOOI",
            "TW1",
            "TW5:abc",
            "XTW1:abc",
            "QW1",
            "QW4:abcd",
            "XQW1:abcd",
            "SY1",
            "SY4:hôm",
            "SY0:hôm",
            "XSY1:hôm",
            "sy1:hôm",
            "ZZZ:x",
            "",
        ] {
            assert_eq!(feature_format_version(f), 1, "{f}");
        }
    }

    /// Test context: parallel string/numeric arrays mirroring what the
    /// segmenter builds. Position i=4 is used, so Tag slots read indices
    /// 1..=3 and Chr/Typ slots read indices 1..=6. Characters include the
    /// sentinel-lookalike real chars 'B' and '1' on purpose.
    struct Ctx {
        tag_strs: [&'static str; 7],
        tag_ids: [u8; 7],
        char_strs: [&'static str; 7],
        char_codes: [u32; 7],
        type_ids: [u8; 7],
    }

    /// Every language, for the tests that must hold for each of them.
    const ALL_LANGUAGES: [Language; 9] = [
        Language::Japanese,
        Language::Chinese,
        Language::Korean,
        Language::English,
        Language::Thai,
        Language::ClassicalChinese,
        Language::Vietnamese,
        Language::Cantonese,
        Language::Lao,
    ];

    fn ctx_for(language: Language) -> Ctx {
        // Type ids 1..=6 exist for every language (all tables have >= 7
        // codes; English has exactly 7); index 0 stays "O".
        let type_ids = [0u8, 1, 2, 3, 4, 5, 6];
        Ctx {
            tag_strs: ["U", "U", "B", "O", "U", "U", "U"],
            tag_ids: [TAG_U, TAG_U, TAG_B, TAG_O, TAG_U, TAG_U, TAG_U],
            char_strs: ["B3", "B2", "B1", "B", "1", "漢", "E1"],
            char_codes: [
                SENTINEL_BASE,
                SENTINEL_BASE + 1,
                SENTINEL_BASE + 2,
                u32::from('B'),
                u32::from('1'),
                u32::from('漢'),
                SENTINEL_BASE + 3,
            ],
            type_ids: {
                let codes = language.type_codes();
                assert!(codes.len() >= 7);
                type_ids
            },
        }
    }

    fn render(language: Language, template: &Template, ctx: &Ctx) -> String {
        let mut s = String::new();
        s.push_str(template.prefix);
        s.push(':');
        for slot in template.slots {
            match *slot {
                Slot::Tag(d) => s.push_str(ctx.tag_strs[1 + d as usize]),
                Slot::Chr(d) => s.push_str(ctx.char_strs[1 + d as usize]),
                Slot::Typ(d) => {
                    s.push_str(language.type_codes()[ctx.type_ids[1 + d as usize] as usize])
                }
            }
        }
        s
    }

    /// Renders the feature string of a packed key: the inverse of the
    /// parse, decoding the payload with [`Template::slot_values`].
    fn render_key(language: Language, key: PackedKey) -> String {
        let template = &TEMPLATES[usize::from(key.template)];
        let mut s = format!("{}:", template.prefix);
        for (slot, value) in template.slots.iter().zip(template.slot_values(key.payload)) {
            match slot {
                Slot::Tag(_) => s.push_str(TAG_STRS[value as usize]),
                Slot::Typ(_) => s.push_str(language.type_codes()[value as usize]),
                Slot::Chr(_) if value >= SENTINEL_BASE => {
                    s.push_str(SENTINELS[(value - SENTINEL_BASE) as usize])
                }
                Slot::Chr(_) => s.push(char::from_u32(value).expect("a char code")),
            }
        }
        s
    }

    #[test]
    fn test_pack_parse_roundtrip_unique_and_injective() {
        // For every language and every template (all groups, whatever the
        // language uses): the packed key is among the parses of the
        // rendered string, every parse renders back to that string, and
        // distinct rendered strings map to distinct keys within a language.
        // Templates with up to two Chr slots parse uniquely. TW2 renders
        // this context as "TW2:B1B1", which is also (B, 1, sentinel B1);
        // QW1 as "QW1:B2B1B1" (three readings), QW2 as "QW2:B1B1漢" and QW3
        // as "QW3:B1漢E1" (two each).
        for language in ALL_LANGUAGES {
            let ctx = ctx_for(language);
            let mut seen: FxHashMap<PackedKey, String> = FxHashMap::default();
            for template in TemplateSet::ALL.templates() {
                let rendered = render(language, template, &ctx);
                let key = template.pack(4, &ctx.tag_ids, &ctx.char_codes, &ctx.type_ids);
                let mut keys = Vec::new();
                parse_feature_keys(language, TemplateSet::ALL, &rendered, &mut keys);
                assert!(keys.contains(&key), "{language}: {rendered}: {keys:?} lacks {key:?}");
                let expected_parses = match template.prefix {
                    "QW1" => 3,
                    "TW2" | "QW2" | "QW3" => 2,
                    _ => 1,
                };
                assert_eq!(keys.len(), expected_parses, "{language}: {rendered}: {keys:?}");
                for &k in &keys {
                    assert_eq!(render_key(language, k), rendered, "{language}: {k:?}");
                    if let Some(other) = seen.insert(k, rendered.clone())
                        && other != rendered
                    {
                        panic!("{language}: key collision between {other} and {rendered}");
                    }
                }
            }
        }
    }

    #[test]
    fn test_parse_tw_ambiguous_strings() {
        // A sentinel renders as two characters, so a three-character
        // string can come from two contexts; every parse is kept.
        let b1 = u128::from(SENTINEL_BASE + 2);
        let e1 = u128::from(SENTINEL_BASE + 3);
        let (b, one, e) = (u128::from('B'), u128::from('1'), u128::from('E'));
        let key = |template, a: u128, b: u128, c: u128| PackedKey {
            template,
            payload: (a << 48) | (b << 24) | c,
        };
        let cases = [
            ("TW2:B1B1", vec![key(43, b1, b, one), key(43, b, one, b1)]),
            ("TW3:E1E1", vec![key(44, e1, e, one), key(44, e, one, e1)]),
            // Two sentinels and a char: only one split works.
            ("TW1:B2B1B", vec![key(42, u128::from(SENTINEL_BASE + 1), b1, b)]),
        ];
        for (feature, expected) in cases {
            let mut keys = Vec::new();
            parse_feature_keys(Language::Thai, TemplateSet::ALL, feature, &mut keys);
            keys.sort_by_key(|k| k.payload);
            let mut expected = expected;
            expected.sort_by_key(|k| k.payload);
            assert_eq!(keys, expected, "{feature}");
        }
    }

    #[test]
    fn test_tw_key_injective_and_bounds() {
        // The largest code (the last sentinel) fills its 21-bit field
        // without reaching the next one, and the order of the codes counts.
        let max = SENTINEL_BASE + SENTINELS.len() as u32 - 1;
        assert_eq!(tw_key(max, 0, 0) >> 42, u64::from(max));
        assert_eq!((tw_key(0, max, 0) >> 21) & 0x1F_FFFF, u64::from(max));
        assert_eq!(tw_key(0, 0, max), u64::from(max));
        assert_ne!(tw_key(1, 2, 3), tw_key(3, 2, 1));
        assert_ne!(tw_key(max, 0, 1), tw_key(0, max, 1));
        assert_ne!(tw_key(0, 1, max), tw_key(0, max, 1));
    }

    #[test]
    fn test_parse_qw_ambiguous_strings() {
        // With four Chr slots, a string with sentinel lookalikes can come
        // from three contexts; every parse is kept.
        let (b3, b2, b1) = (SENTINEL_BASE, SENTINEL_BASE + 1, SENTINEL_BASE + 2);
        let e1 = SENTINEL_BASE + 3;
        let (b, one, two, e) = (u32::from('B'), u32::from('1'), u32::from('2'), u32::from('E'));
        let key = |template, a: u32, b: u32, c: u32, d: u32| PackedKey {
            template,
            payload: (u128::from(a) << 72)
                | (u128::from(b) << 48)
                | (u128::from(c) << 24)
                | u128::from(d),
        };
        let cases = [
            (
                "QW1:B2B1B1",
                vec![key(46, b2, b1, b, one), key(46, b2, b, one, b1), key(46, b, two, b1, b1)],
            ),
            (
                "QW3:E1E1E1",
                vec![key(48, e1, e1, e, one), key(48, e1, e, one, e1), key(48, e, one, e1, e1)],
            ),
            // Three sentinels and a char: only one split works.
            ("QW1:B3B2B1B", vec![key(46, b3, b2, b1, b)]),
        ];
        for (feature, expected) in cases {
            let mut keys = Vec::new();
            parse_feature_keys(Language::Thai, TemplateSet::ALL, feature, &mut keys);
            keys.sort_by_key(|k| k.payload);
            let mut expected = expected;
            expected.sort_by_key(|k| k.payload);
            assert_eq!(keys, expected, "{feature}");
        }
    }

    #[test]
    fn test_qw_key_injective_and_bounds() {
        // Each of the four codes fills its own 21-bit field, the leading
        // three are the triple's tw_key, and the order of the codes counts.
        let max = SENTINEL_BASE + SENTINELS.len() as u32 - 1;
        let mask = 0x1F_FFFF;
        assert_eq!(qw_key(max, 0, 0, 0) >> 63, u128::from(max));
        assert_eq!((qw_key(0, max, 0, 0) >> 42) & mask, u128::from(max));
        assert_eq!((qw_key(0, 0, max, 0) >> 21) & mask, u128::from(max));
        assert_eq!(qw_key(0, 0, 0, max), u128::from(max));
        assert_eq!(qw_key(5, 6, 7, 8) >> 21, u128::from(tw_key(5, 6, 7)));
        assert_ne!(qw_key(1, 2, 3, 4), qw_key(4, 3, 2, 1));
        assert_ne!(qw_key(max, 0, 0, 1), qw_key(0, max, 0, 1));
        assert_ne!(qw_key(0, 0, 1, max), qw_key(0, 0, max, 1));
    }

    #[test]
    fn test_parse_sentinel_vs_real_char_cases() {
        // BW1 = [Chr(1), Chr(2)] (id 11), BW2 = [Chr(2), Chr(3)] (id 12),
        // UW1 = [Chr(0)] (id 5). Full consumption forces a unique parse in
        // every sentinel-lookalike case.
        let key = |template, payload| PackedKey { template, payload };
        let b1 = u128::from(SENTINEL_BASE + 2);
        let cases = [
            // (sentinel B1, 'x')
            ("BW1:B1x", key(11, (b1 << 24) | u128::from('x'))),
            // real chars 'B' then '1'
            ("BW2:B1", key(12, (u128::from('B') << 24) | u128::from('1'))),
            // (sentinel B1, sentinel E1)
            ("BW1:B1E1", key(11, (b1 << 24) | u128::from(SENTINEL_BASE + 3))),
            // single slot, two chars: must be the sentinel
            ("UW1:B1", key(5, b1)),
            // single slot, one char: real 'B'
            ("UW1:B", key(5, u128::from('B'))),
        ];
        let set = templates_for(Language::Japanese);
        for (feature, expected) in cases {
            let mut keys = Vec::new();
            parse_feature_keys(Language::Japanese, set, feature, &mut keys);
            assert_eq!(keys, vec![expected], "{feature}");
        }
    }

    #[test]
    fn test_parse_korean_multichar_type_codes() {
        // Korean ids: E=4, SN=5, SF=6. BC2 = [Typ(2), Typ(3)] (id 21),
        // TC1 = [Typ(0), Typ(1), Typ(2)] (id 23), UQ1 = [Tag(0), Typ(0)]
        // (id 27).
        let key = |template, payload| PackedKey { template, payload };
        let cases = [
            ("BC2:SFN", key(21, (6 << 8) | 3)),
            ("TC1:SNSFE", key(23, (5 << 16) | (6 << 8) | 4)),
            ("UQ1:USN", key(27, (u128::from(TAG_U) << 8) | 5)),
        ];
        let set = templates_for(Language::Korean);
        for (feature, expected) in cases {
            let mut keys = Vec::new();
            parse_feature_keys(Language::Korean, set, feature, &mut keys);
            assert_eq!(keys, vec![expected], "{feature}");
        }
        // "S" alone is not a Korean code: no parse.
        let mut keys = Vec::new();
        parse_feature_keys(Language::Korean, set, "UC1:S", &mut keys);
        assert!(keys.is_empty());
    }

    #[test]
    fn test_parse_skips_unreachable_features() {
        let unparseable = [
            // Hiragana type code under Korean
            (Language::Korean, "UC2:I"),
            // WC templates are not part of the Korean template set
            (Language::Korean, "WC1:하H"),
            // TW templates are not part of the Chinese and Korean sets
            (Language::Chinese, "TW1:中国人"),
            (Language::Korean, "TW2:하나둘"),
            // QW templates are part of the Thai set only
            (Language::Japanese, "QW1:あいうえ"),
            (Language::Chinese, "QW2:中国人民"),
            (Language::Korean, "QW3:하나둘셋"),
            (Language::English, "QW1:word"),
            // Unknown prefix
            (Language::Japanese, "ZZZ:x"),
            // A known prefix followed by more than the ':' separator
            (Language::Japanese, "UW1X:a"),
            // A known prefix without the separator
            (Language::Japanese, "UW1"),
            // The bias bucket has no prefix at all
            (Language::Japanese, ""),
            // Chr slot with no input left
            (Language::Japanese, "UW1:"),
            // Trailing input after all slots
            (Language::Japanese, "UP1:UU"),
        ];
        for (language, feature) in unparseable {
            let mut keys = Vec::new();
            parse_feature_keys(language, templates_for(language), feature, &mut keys);
            assert!(keys.is_empty(), "{language}: {feature:?} should not parse");
        }
    }

    #[test]
    fn test_packed_model_build_skips_foreign_features() {
        let model = "UW4:い\t0.5\nBC2:OI\t-0.25\nUC1:SN\t1.0\nZZZ:x\t2.0\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();

        let packed =
            PackedModel::build(Language::Japanese, templates_for(Language::Japanese), &learner);
        // UW4:い (char-bearing) lands in the merged uw table at family slot
        // 3; BC2:OI (tag/type-only) lands in its dense table; UC1:SN (Korean
        // code) and ZZZ:x parse for no Japanese template and are skipped.
        assert_eq!(packed.uw.len(), 1);
        assert_eq!(packed.uw.get(&u32::from('い')), Some(&[0.0, 0.0, 0.0, 0.5, 0.0, 0.0]));
        assert!(packed.bw.is_empty());
        assert!(packed.wc.is_empty());
        assert!(packed.tw.is_empty());
        assert!(packed.qw.is_empty());
        // BC2 = [Typ(2), Typ(3)] (id 21, family slot 1) with Japanese ids
        // O=0, I=6: pair index = 0 * 8 + 6.
        assert_eq!(packed.bc[6][1], -0.25);
        // UC1:SN was skipped: the UC* view stays all-zero.
        assert!(packed.uc.iter().flatten().all(|&w| w == 0.0));
    }

    #[test]
    fn test_packed_model_build_skips_groups_outside_the_set() {
        // WC, TW and QW lines compile only for a set with their group.
        let model =
            "litsea-segmentation v3\nWC1:いI\t0.5\nTW2:あいう\t0.25\nQW2:あいうえ\t0.125\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let sizes = |wc, tw, qw| {
            let packed = PackedModel::build(
                Language::Japanese,
                TemplateSet {
                    wc,
                    tw,
                    qw,
                    sy: false,
                },
                &learner,
            );
            (packed.wc.len(), packed.tw.len(), packed.qw.len())
        };
        assert_eq!(sizes(false, false, false), (0, 0, 0));
        assert_eq!(sizes(true, false, false), (1, 0, 0));
        assert_eq!(sizes(false, true, false), (0, 1, 0));
        assert_eq!(sizes(false, false, true), (0, 0, 1));
    }

    #[test]
    fn test_packed_model_build_keeps_syllable_features_by_string() {
        // SY lines (#333) go to the string-keyed sy table, with their
        // weights, for a set with SY; without SY they compile to nothing.
        // Either way the other features compile as usual.
        let model = "litsea-segmentation v4\nSY1:hôm\t0.5\nSY3:hôm nay\t0.25\n\
                     SY2:</s>\t-0.125\nUW4:a\t0.1\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed =
            PackedModel::build(Language::Vietnamese, templates_for(Language::Vietnamese), &learner);
        assert_eq!(packed.sy.len(), 3);
        assert_eq!(packed.sy.get("SY1:hôm"), Some(&0.5));
        assert_eq!(packed.sy.get("SY3:hôm nay"), Some(&0.25));
        assert_eq!(packed.sy.get("SY2:</s>"), Some(&-0.125));
        assert_eq!(packed.uw.len(), 1);
        let without = TemplateSet {
            sy: false,
            ..templates_for(Language::Vietnamese)
        };
        let packed = PackedModel::build(Language::Vietnamese, without, &learner);
        assert!(packed.sy.is_empty());
        assert_eq!(packed.uw.len(), 1);
    }

    #[test]
    fn test_is_tag_dependent_feature() {
        // Every tag-dependent template prefix matches; every tag-free
        // prefix does not; near-misses without the ':' separator or with a
        // longer prefix do not.
        for f in ["UP1:U", "BP2:BO", "UQ3:BH", "BQ4:OII", "TQ1:UOOI"] {
            assert!(is_tag_dependent_feature(f), "{f} should be tag-dependent");
        }
        // Model-file lines (feature + tab + weight) match on their prefix.
        assert!(is_tag_dependent_feature("UP1:U\t0.5"));
        for f in [
            "UW1:あ", "BW2:xy", "UC1:H", "BC2:OI", "TC1:III", "WC1:あI", "TW1:abc", "QW1:abcd",
            "UP1", "UPX:U", "",
        ] {
            assert!(!is_tag_dependent_feature(f), "{f} should not be tag-dependent");
        }
    }

    #[test]
    fn test_has_tag_features_flag() {
        fn build(model: &str) -> PackedModel {
            let mut learner = AdaBoost::new(0.01, 100);
            learner.load_model_from_reader(model.as_bytes()).unwrap();
            PackedModel::build(Language::Japanese, templates_for(Language::Japanese), &learner)
        }

        // Tag-free model: only static-pass families -> pointwise.
        assert!(!build("UW3:あ\t0.5\nBC2:OI\t-0.25\n0.0\n").has_tag_features);
        // Any non-zero tag-dependent weight flips the flag, family by family.
        assert!(build("UW3:あ\t0.5\nUP1:U\t0.1\n0.0\n").has_tag_features);
        assert!(build("BQ1:BII\t-0.1\n0.0\n").has_tag_features);
        assert!(build("TQ4:OIII\t0.1\n0.0\n").has_tag_features);
        // A tag feature carrying an explicit zero weight contributes
        // nothing to any score, so the model is still pointwise.
        assert!(!build("UW3:あ\t0.5\nUP1:U\t0\n0.0\n").has_tag_features);
        // An empty model is pointwise (all tables zero).
        assert!(!build("0.0\n").has_tag_features);
    }

    // --- Dense-table tests (#138) ---

    #[test]
    fn test_dense_partition() {
        // Exactly the char-bearing templates (UW*, BW*, WC*, TW*, QW*) are
        // map-scored; the other 29 are dense-eligible.
        let mut dense_count = 0;
        for template in &TEMPLATES {
            let char_bearing =
                ["UW", "BW", "WC", "TW", "QW"].iter().any(|p| template.prefix.starts_with(p));
            assert_eq!(template.is_dense(), !char_bearing, "{}", template.prefix);
            if template.is_dense() {
                dense_count += 1;
            }
        }
        assert_eq!(dense_count, 29);
    }

    #[test]
    fn test_dense_sizes_japanese() {
        // Japanese has 8 type codes; expected mixed-radix products per
        // template family.
        let expected = [
            ("UP1", 3),
            ("BP1", 9),
            ("UC1", 8),
            ("BC1", 64),
            ("TC1", 512),
            ("UQ1", 24),
            ("BQ1", 192),
            ("TQ1", 1536),
        ];
        for (prefix, size) in expected {
            let template = TEMPLATES.iter().find(|t| t.prefix == prefix).unwrap();
            assert_eq!(template.dense_size(8), size, "{prefix}");
        }
    }

    #[test]
    fn test_dense_index_consistent_with_key_decode() {
        // For every dense template and language: the scorer's directly
        // computed index equals the index decoded from the packed key (the
        // builder's path), and both are within the table.
        for language in ALL_LANGUAGES {
            let type_radix = language.type_codes().len();
            let ctx = ctx_for(language);
            for template in TemplateSet::ALL.templates() {
                if !template.is_dense() {
                    continue;
                }
                let key = template.pack(4, &ctx.tag_ids, &ctx.char_codes, &ctx.type_ids);
                let from_key = template.dense_index_from_key(key.payload, type_radix);
                let direct = template.dense_index(4, &ctx.tag_ids, &ctx.type_ids, type_radix);
                assert_eq!(from_key, direct, "{language}: {}", template.prefix);
                assert!(direct < template.dense_size(type_radix), "{}", template.prefix);
            }
        }
    }

    #[test]
    fn test_build_dense_storage_roundtrip() {
        // A weight stored through build's key-decode path must be readable
        // where the sequential pass reads it. TQ4 = [Tag(2), Typ(1),
        // Typ(2), Typ(3)] (id 37) exercises the deepest mixed-radix case;
        // rendered for Japanese with p3=O, types A,N,I.
        let model = "TQ4:OANI\t0.75\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed = PackedModel::build(Language::Japanese, TemplateSet::ALL, &learner);

        // The fold keeps it in the p3 table at p3 = O and c2..c4 = A,N,I
        // (type ids 2, 3, 6), for every c1 since TQ4 does not read c1, and
        // nowhere else.
        let fold = &packed.fold;
        let t = 8usize;
        let t4 = t.pow(4);
        for c1 in 0..t {
            let ci = ((c1 * t + 2) * t + 3) * t + 6;
            assert_eq!(fold.p3_types[usize::from(TAG_O) * t4 + ci], 0.75, "c1={c1}");
        }
        assert_eq!(fold.p3_types.iter().filter(|&&w| w != 0.0).count(), t);
        let others = fold.tags.iter().chain(&*fold.p1_type).chain(&*fold.p2_types);
        assert!(others.copied().all(|w| w == 0.0));
        assert!(packed.uw.is_empty() && packed.bw.is_empty() && packed.wc.is_empty());
        assert!(packed.tw.is_empty() && packed.qw.is_empty());
    }

    // --- Two-pass scoring tests (#139) ---

    #[test]
    fn test_family_ranges_match_predicates() {
        // The pinned id ranges used for build routing and pass partitioning
        // must agree with the slot-derived predicates.
        for (i, template) in TEMPLATES.iter().enumerate() {
            assert_eq!(UW_IDS.contains(&i), template.prefix.starts_with("UW"));
            assert_eq!(BW_IDS.contains(&i), template.prefix.starts_with("BW"));
            assert_eq!(WC_IDS.contains(&i), template.prefix.starts_with("WC"));
            assert_eq!(TW_IDS.contains(&i), template.prefix.starts_with("TW"));
            assert_eq!(QW_IDS.contains(&i), template.prefix.starts_with("QW"));
            // Every id is in exactly one family range, so build routes
            // every key somewhere.
            let ranges = [
                UW_IDS,
                BW_IDS,
                TYPE_ONLY_IDS,
                TAG_HEAD_IDS,
                TAG_TAIL_IDS,
                WC_IDS,
                TW_IDS,
                QW_IDS,
            ];
            let hits = ranges.iter().filter(|r| r.contains(&i)).count();
            assert_eq!(hits, 1, "{}", template.prefix);
            assert_eq!(
                TYPE_ONLY_IDS.contains(&i),
                template.is_dense() && !template.has_tag_slot(),
                "{}",
                template.prefix
            );
            assert_eq!(
                TAG_HEAD_IDS.contains(&i) || TAG_TAIL_IDS.contains(&i),
                template.is_dense() && template.has_tag_slot(),
                "{}",
                template.prefix
            );
        }
        assert_eq!(TYPE_ONLY_IDS.len(), 13);
        assert_eq!(TAG_HEAD_IDS.len() + TAG_TAIL_IDS.len(), 16);
    }

    #[test]
    fn test_sequential_fold_matches_dense_index() {
        // SequentialFold hard-codes the mixed-radix index expressions of
        // the 16 tag-dependent templates (#318). For every language and
        // every (tags, types) context, the four folded terms must add up
        // to the 16 dense entries at the canonical Template::dense_index.
        // The weights are multiples of 1/16 below 32, so every sum is exact
        // in f64 and the comparison does not depend on the order of the
        // additions; they vary along every index, so a swapped or shifted
        // index reads a different value.
        for language in ALL_LANGUAGES {
            let t = language.type_codes().len();
            let mut dense: Vec<Vec<f64>> = TEMPLATES
                .iter()
                .map(|tpl| if tpl.is_dense() { vec![0.0; tpl.dense_size(t)] } else { Vec::new() })
                .collect();
            let ids: Vec<usize> = TAG_HEAD_IDS.chain(TAG_TAIL_IDS).collect();
            let mut k = 0u32;
            for &tid in &ids {
                for w in dense[tid].iter_mut() {
                    k += 1;
                    *w = f64::from(k % 509) / 16.0;
                }
            }
            let fold = SequentialFold::build(&dense, t);
            let t4 = t * t * t * t;
            for p1 in 0..3usize {
                for p2 in 0..3usize {
                    for p3 in 0..3usize {
                        for ci in 0..t4 {
                            let (c1, c2, c3, c4) =
                                (ci / (t * t * t), ci / (t * t) % t, ci / t % t, ci % t);
                            // Position i = 4 reads context indices 1..=3
                            // (tags) and 1..=4 (types).
                            let tags = [0, p1 as u8, p2 as u8, p3 as u8, 0, 0, 0];
                            let types = [0, c1 as u8, c2 as u8, c3 as u8, c4 as u8, 0, 0];
                            let want: f64 = ids
                                .iter()
                                .map(|&tid| {
                                    dense[tid][TEMPLATES[tid].dense_index(4, &tags, &types, t)]
                                })
                                .sum();
                            let got = fold.p1_type[p1 * t + c1]
                                + fold.p2_types[p2 * t4 + ci]
                                + fold.tags[p1 * 9 + p2 * 3 + p3]
                                + fold.p3_types[p3 * t4 + ci];
                            assert_eq!(got, want, "{language}: p={p1}{p2}{p3} c={c1}{c2}{c3}{c4}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_sequential_fold_only_for_tag_models() {
        // Pointwise models skip the sequential pass, so they carry no fold.
        let build = |model: &str| {
            let mut learner = AdaBoost::new(0.01, 100);
            learner.load_model_from_reader(model.as_bytes()).unwrap();
            PackedModel::build(Language::Japanese, templates_for(Language::Japanese), &learner)
        };
        let pointwise = build("UW3:あ\t0.5\nBC2:OI\t-0.25\n0.0\n");
        assert!(pointwise.fold.p2_types.is_empty() && pointwise.fold.p3_types.is_empty());
        let tagged = build("UW3:あ\t0.5\nBQ1:BII\t-0.1\n0.0\n");
        assert_eq!(tagged.fold.p2_types.len(), 3 * 8usize.pow(4));
        assert!(tagged.fold.p2_types.iter().any(|&w| w == -0.1));
    }

    #[test]
    fn test_static_scatter_offsets_match_slots() {
        // The static pass scatter-adds with hard-coded position offsets:
        // unigram families (UW/UC) at i = q + 3 - k, bigram families
        // (BW/BC) at i = q + 2 - k, trigram families (TC/TW) and the 4-gram
        // family (QW) at i = q + 3 - k, and WC gathered at (w3,c4), (c3,w4),
        // (w3,c3), (w4,c4). Derive each template's true offset from its slot
        // deltas and pin the hard-coded values.
        for (k, tid) in UW_IDS.enumerate() {
            let Slot::Chr(d) = TEMPLATES[tid].slots[0] else { panic!() };
            // Slot reads context q = i - 3 + d, so i = q + 3 - d and d == k.
            assert_eq!(d as usize, k, "{}", TEMPLATES[tid].prefix);
        }
        for (k, tid) in (TYPE_ONLY_IDS.start..BC_FIRST_ID).enumerate() {
            let Slot::Typ(d) = TEMPLATES[tid].slots[0] else { panic!() };
            assert_eq!(d as usize, k, "{}", TEMPLATES[tid].prefix);
        }
        for (k, tid) in BW_IDS.enumerate() {
            let [Slot::Chr(a), Slot::Chr(b)] = TEMPLATES[tid].slots else { panic!() };
            // Pair (q, q+1) with q = i - 3 + a, adjacency b = a + 1;
            // i = q + 2 - k requires a == k + 1.
            assert_eq!((*a as usize, *b as usize), (k + 1, k + 2), "{}", TEMPLATES[tid].prefix);
        }
        for (k, tid) in (BC_FIRST_ID..TC_FIRST_ID).enumerate() {
            let [Slot::Typ(a), Slot::Typ(b)] = TEMPLATES[tid].slots else { panic!() };
            assert_eq!((*a as usize, *b as usize), (k + 1, k + 2), "{}", TEMPLATES[tid].prefix);
        }
        for (k, tid) in (TC_FIRST_ID..TYPE_ONLY_IDS.end).enumerate() {
            let [Slot::Typ(a), Slot::Typ(b), Slot::Typ(c)] = TEMPLATES[tid].slots else {
                panic!()
            };
            // Triple (q, q+1, q+2) with q = i - 3 + a; i = q + 3 - k
            // requires a == k.
            assert_eq!(
                (*a as usize, *b as usize, *c as usize),
                (k, k + 1, k + 2),
                "{}",
                TEMPLATES[tid].prefix
            );
        }
        for (k, tid) in TW_IDS.enumerate() {
            let [Slot::Chr(a), Slot::Chr(b), Slot::Chr(c)] = TEMPLATES[tid].slots else {
                panic!()
            };
            // Triple (q, q+1, q+2) with q = i - 3 + a; i = q + 3 - k
            // requires a == k.
            assert_eq!(
                (*a as usize, *b as usize, *c as usize),
                (k, k + 1, k + 2),
                "{}",
                TEMPLATES[tid].prefix
            );
        }
        for (k, tid) in QW_IDS.enumerate() {
            let [Slot::Chr(a), Slot::Chr(b), Slot::Chr(c), Slot::Chr(d)] = TEMPLATES[tid].slots
            else {
                panic!()
            };
            // 4-gram (q, q+1, q+2, q+3) with q = i - 3 + a; i = q + 3 - k
            // requires a == k.
            assert_eq!(
                (*a as usize, *b as usize, *c as usize, *d as usize),
                (k, k + 1, k + 2, k + 3),
                "{}",
                TEMPLATES[tid].prefix
            );
        }
        // WC context deltas: (Chr, Typ) pairs per family index.
        let expected_wc = [(2u8, 3u8), (3, 2), (2, 2), (3, 3)];
        for (k, tid) in WC_IDS.enumerate() {
            let (mut chr_d, mut typ_d) = (0u8, 0u8);
            for slot in TEMPLATES[tid].slots {
                match *slot {
                    Slot::Chr(d) => chr_d = d,
                    Slot::Typ(d) => typ_d = d,
                    Slot::Tag(_) => panic!(),
                }
            }
            assert_eq!((chr_d, typ_d), expected_wc[k], "{}", TEMPLATES[tid].prefix);
        }
    }

    #[test]
    fn test_scatter_vectors_match_dense_tables() {
        // The uc/bc/tc scatter vectors are derived views of the dense
        // tables; verify the derivation on a model with features in each
        // family: each weight lands in its family slot and nothing else
        // is set.
        let model = "UC3:I\t0.1\nBC2:HI\t0.2\nTC4:IHK\t0.3\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed =
            PackedModel::build(Language::Japanese, templates_for(Language::Japanese), &learner);
        let t = 8usize;
        // Japanese ids: I=6, H=5, K=7. UC3 = family slot 2; BC2 = slot 1;
        // TC4 = slot 3.
        assert_eq!(packed.uc[6][2], 0.1);
        assert_eq!(packed.bc[5 * t + 6][1], 0.2);
        assert_eq!(packed.tc[(6 * t + 5) * t + 7][3], 0.3);
        let set = packed.uc.iter().flatten().chain(packed.bc.iter().flatten());
        let set = set.chain(packed.tc.iter().flatten()).filter(|&&w| w != 0.0).count();
        assert_eq!(set, 3);
    }

    #[test]
    fn test_build_merged_uw_bw_wc_tables() {
        // Family slots and key layouts of the merged tables, including
        // sentinel chars and both WC slot orders (WC2 renders type first).
        let model = "UW1:B2\t0.1\nUW6:あ\t0.2\nBW1:B1あ\t0.3\nBW3:あい\t0.4\nWC2:Iい\t0.5\nWC4:いI\t0.6\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed =
            PackedModel::build(Language::Japanese, templates_for(Language::Japanese), &learner);

        let b1 = SENTINEL_BASE + 2;
        let b2 = SENTINEL_BASE + 1;
        assert_eq!(packed.uw.get(&b2), Some(&[0.1, 0.0, 0.0, 0.0, 0.0, 0.0]));
        assert_eq!(packed.uw.get(&u32::from('あ')), Some(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.2]));
        let bw1_key = (u64::from(b1) << 24) | u64::from('あ');
        let bw3_key = (u64::from('あ') << 24) | u64::from('い');
        assert_eq!(packed.bw.get(&bw1_key), Some(&[0.3, 0.0, 0.0]));
        assert_eq!(packed.bw.get(&bw3_key), Some(&[0.0, 0.0, 0.4]));
        // Japanese type id I = 6; both WC features share the char 'い', so
        // they land in one row, laid out [slot 0..4][type_id 0..radix] with
        // WC2 at slot 1 and WC4 at slot 3.
        let radix = Language::Japanese.type_codes().len();
        let row = packed.wc.get(&u32::from('い')).expect("row for い");
        assert_eq!(row.len(), 4 * radix);
        assert_eq!(row[radix + 6], 0.5);
        assert_eq!(row[3 * radix + 6], 0.6);
        assert_eq!(row.iter().filter(|w| **w != 0.0).count(), 2);
        assert_eq!(packed.wc.len(), 1);
    }

    #[test]
    fn test_build_merged_tw_table() {
        // Each TW weight lands at the tw_key of its three characters
        // (sentinels included) in its family slot; TW1 and TW4 of the same
        // triple share a row. Nothing reaches the other char tables.
        let model = "litsea-segmentation v2\nTW1:B2B1あ\t0.1\nTW2:あいう\t0.2\nTW4:あいう\t0.4\nTW3:いうE1\t0.3\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed = PackedModel::build(Language::Japanese, TemplateSet::ALL, &learner);

        let (b2, b1, e1) = (SENTINEL_BASE + 1, SENTINEL_BASE + 2, SENTINEL_BASE + 3);
        let (a, i, u) = (u32::from('あ'), u32::from('い'), u32::from('う'));
        assert_eq!(packed.tw.get(&tw_key(b2, b1, a)), Some(&[0.1, 0.0, 0.0, 0.0]));
        assert_eq!(packed.tw.get(&tw_key(a, i, u)), Some(&[0.0, 0.2, 0.0, 0.4]));
        assert_eq!(packed.tw.get(&tw_key(i, u, e1)), Some(&[0.0, 0.0, 0.3, 0.0]));
        assert_eq!(packed.tw.len(), 3);
        assert!(packed.uw.is_empty() && packed.bw.is_empty() && packed.wc.is_empty());
        assert!(packed.qw.is_empty());
    }

    #[test]
    fn test_build_merged_qw_table() {
        // Each QW weight lands at the qw_key of its four characters
        // (sentinels included) in its family slot; QW1 and QW3 of the same
        // 4-gram share a row. Nothing reaches the other char tables.
        let model = "litsea-segmentation v3\nQW1:B2B1あい\t0.1\nQW2:あいうえ\t0.2\n\
                     QW3:あいうえ\t0.4\nQW3:いうえE1\t0.3\n0.0\n";
        let mut learner = AdaBoost::new(0.01, 100);
        learner.load_model_from_reader(model.as_bytes()).unwrap();
        let packed = PackedModel::build(Language::Japanese, TemplateSet::ALL, &learner);

        let (b2, b1, e1) = (SENTINEL_BASE + 1, SENTINEL_BASE + 2, SENTINEL_BASE + 3);
        let (a, i, u, e) = (u32::from('あ'), u32::from('い'), u32::from('う'), u32::from('え'));
        assert_eq!(packed.qw.get(&qw_key(b2, b1, a, i)), Some(&[0.1, 0.0, 0.0]));
        assert_eq!(packed.qw.get(&qw_key(a, i, u, e)), Some(&[0.0, 0.2, 0.4]));
        assert_eq!(packed.qw.get(&qw_key(i, u, e, e1)), Some(&[0.0, 0.0, 0.3]));
        assert_eq!(packed.qw.len(), 3);
        assert!(packed.uw.is_empty() && packed.bw.is_empty() && packed.wc.is_empty());
        assert!(packed.tw.is_empty());
    }
}
