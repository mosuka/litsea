//! Syllable units around a gap, for languages that separate syllables
//! rather than words: with spaces (Vietnamese, issue #333) or with a mark
//! (the tsheg of Tibetan, issue #416).
//!
//! The string-keyed attribute writer (feature extraction and the reference
//! scorer) finds the units of one gap with [`units_around_gap`]; the
//! packed scorer finds the units of a whole sentence in one pass with
//! [`SentenceUnits`]. Both render the `SY*` feature strings through
//! [`write_syllable_features`] and [`push_unit_text`], so the two produce
//! the same strings by construction.
//!
//! Context indices follow the segmenter's layout: three sentinels, the real
//! characters at `3..n - 3`, three sentinels. Decision position `i` is the
//! gap before context index `i`, for `i` in `4..=n - 4`.

use crate::packed_model::TemplateGroup;

/// What separates the syllables of a language, by the type ids of its
/// characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SyllableSeparator {
    /// The type id of the language's spaces, if it has any.
    pub(crate) space: Option<u8>,
    /// The type id of the mark between syllables, or `None` if the spaces
    /// separate them.
    pub(crate) mark: Option<u8>,
}

impl SyllableSeparator {
    /// The class of a real character.
    ///
    /// # Arguments
    /// * `type_id` - The type id of the character.
    /// * `c` - The character, or `None` if its code is no character.
    #[inline]
    pub(crate) fn class(self, type_id: u8, c: Option<char>) -> UnitClass {
        if self.space == Some(type_id) {
            if self.mark.is_some() { UnitClass::Blank } else { UnitClass::Space }
        } else if self.mark == Some(type_id) {
            UnitClass::Mark
        } else if c.is_some_and(is_syllable_char) {
            UnitClass::Word
        } else {
            UnitClass::Other
        }
    }
}

/// What a context index holds, as far as syllable units are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnitClass {
    /// A sentinel: the start or the end of the sentence.
    Edge,
    /// A space of a language whose spaces separate syllables: the gaps at
    /// the edges of a run of them have syllable features.
    Space,
    /// A mark that separates syllables: the gap after it has syllable
    /// features.
    Mark,
    /// A space of a language whose syllables are separated by a mark. It is
    /// no unit, and has no syllable features of its own.
    Blank,
    /// A letter, a digit or a combining mark: part of a syllable.
    Word,
    /// Any other character (punctuation, symbols): a unit of its own.
    Other,
}

impl UnitClass {
    /// Whether the character lies between units rather than in one.
    fn is_between_units(self) -> bool {
        matches!(self, UnitClass::Space | UnitClass::Mark | UnitClass::Blank)
    }
}

/// Returns true for the characters a syllable is made of: letters, digits,
/// combining diacritical marks (U+0300..=U+036F), which follow a base
/// letter in decomposed input, the signs written on Tibetan letters (issue
/// #416), the Hebrew accents (issue #442) and the virama and the nukta of
/// Devanagari (issue #539) that Unicode does not count as alphabetic, and the
/// zero-width non-joiner and joiner (U+200C and U+200D), which only change the
/// shape of the letters around them (`می‌کند`, issue #463).
///
/// ASCII and the blocks of Latin, Cyrillic, Hebrew, Arabic, Devanagari, Korean
/// and Tibetan letters are answered without `char::is_alphanumeric`, whose Unicode table search
/// costs hundreds of instructions for Korean (issue #357) and Cyrillic (issue
/// #467); `test_is_syllable_char_fast_paths` checks the ranges.
#[inline]
pub(crate) fn is_syllable_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    match c {
        // Latin-1 Supplement letters, Latin Extended-A and -B (× and ÷
        // excluded), combining diacritical marks, Latin Extended
        // Additional, and Hangul syllables.
        '\u{00C0}'..='\u{00D6}'
        | '\u{00D8}'..='\u{00F6}'
        | '\u{00F8}'..='\u{024F}'
        | '\u{0300}'..='\u{036F}'
        | '\u{1E00}'..='\u{1EFF}'
        | '\u{AC00}'..='\u{D7A3}' => true,
        _ => is_other_syllable_char(c),
    }
}

/// [`is_syllable_char`] for the characters outside its first blocks. Out of
/// line, so the Cyrillic, Arabic, Devanagari and Tibetan ranges do not make the callers
/// slower for the other languages.
#[inline(never)]
fn is_other_syllable_char(c: char) -> bool {
    match c {
        // Tibetan letters, vowel signs, subjoined letters and signs on
        // letters (the first three are honorific marks and the tsa-phru).
        '\u{0F35}'
        | '\u{0F37}'
        | '\u{0F39}'
        | '\u{0F40}'..='\u{0F47}'
        | '\u{0F49}'..='\u{0F6C}'
        | '\u{0F71}'..='\u{0F84}'
        | '\u{0F86}'..='\u{0F97}'
        | '\u{0F99}'..='\u{0FBC}' => true,
        // Cyrillic letters.
        '\u{0400}'..='\u{0481}' | '\u{048A}'..='\u{052F}' => true,
        // Hebrew letters, vowel points and accents. The accents, which only
        // the Bible and prayers have, are not alphabetic in Unicode.
        '\u{0591}'..='\u{05BD}'
        | '\u{05BF}'
        | '\u{05C1}'
        | '\u{05C2}'
        | '\u{05C4}'
        | '\u{05C5}'
        | '\u{05C7}'
        | '\u{05D0}'..='\u{05EA}'
        | '\u{05EF}'..='\u{05F2}' => true,
        // Arabic letters, the marks on them and digits, and the two joiners.
        '\u{0620}'..='\u{0657}' | '\u{0671}'..='\u{06D3}' | '\u{200C}' | '\u{200D}' => true,
        // Devanagari letters, vowel signs, signs on letters and digits, but not
        // the marks (`।`, `॥`, `॰`).
        '\u{0900}'..='\u{0963}' | '\u{0966}'..='\u{096F}' | '\u{0971}'..='\u{097F}' => true,
        _ => c.is_alphanumeric(),
    }
}

/// Returns whether a character is one of the marks that can be in a unit
/// ([`TemplateSet::unit_marks`]).
///
/// [`TemplateSet::unit_marks`]: crate::packed_model::TemplateSet::unit_marks
#[inline]
pub(crate) fn is_unit_mark(code: u32) -> bool {
    code == u32::from('"') || code == u32::from('\'')
}

/// Returns whether position `i` of a sentence, given as character codes, is
/// a unit boundary (issue #357): the start or the end of the sentence, or a
/// position whose two neighbors are not both syllable characters. A
/// position between two characters of one run of letters, digits, combining
/// marks and zero-width joiners and non-joiners is inside a unit.
///
/// # Arguments
/// * `codes` - The characters of the sentence as Unicode scalar values.
/// * `i` - The position, in `0..=codes.len()`: before character `i`.
/// * `marks` - Whether a [mark](is_unit_mark) between two syllable characters
///   is in their unit.
pub(crate) fn is_unit_boundary(codes: &[u32], i: usize, marks: bool) -> bool {
    if i == 0 || i >= codes.len() {
        return true;
    }
    let syllable = |i: usize| {
        codes
            .get(i)
            .and_then(|&code| char::from_u32(code))
            .is_some_and(is_syllable_char)
    };
    let in_unit = |i: usize| {
        syllable(i)
            || marks && is_unit_mark(codes[i]) && i > 0 && syllable(i - 1) && syllable(i + 1)
    };
    !(in_unit(i - 1) && in_unit(i))
}

/// A unit as a half-open range (of context indices, or of bytes of
/// [`SentenceUnits`]' text), or `None` past the start or the end of the
/// sentence.
pub(crate) type Unit = Option<(usize, usize)>;

/// The units around decision position `i`, nearest first on each side:
/// `[L1, R1, L2, R2]`, if `i` is a gap that has syllable features: a gap at
/// the edge of a run of spaces (before its first space or after its last)
/// where spaces separate the syllables, or the gap after a mark that does.
/// Returns `None` for every other gap.
///
/// A unit is a maximal run of [`UnitClass::Word`] characters or a single
/// [`UnitClass::Other`] character; the spaces and marks between units are
/// skipped.
///
/// # Arguments
/// * `i` - The decision position (`4..=n - 4`).
/// * `class` - The class of each context index.
pub(crate) fn units_around_gap(i: usize, class: impl Fn(usize) -> UnitClass) -> Option<[Unit; 4]> {
    let (left, right) = (class(i - 1), class(i));
    let at_edge_of_spaces = (left == UnitClass::Space) != (right == UnitClass::Space);
    if !at_edge_of_spaces && left != UnitClass::Mark {
        return None;
    }
    let l1 = unit_ending_before(i, &class);
    let r1 = unit_starting_at(i, &class);
    let l2 = l1.and_then(|(start, _)| unit_ending_before(start, &class));
    let r2 = r1.and_then(|(_, end)| unit_starting_at(end, &class));
    Some([l1, r1, l2, r2])
}

/// The unit that ends before context index `end`, skipping what lies between
/// units.
fn unit_ending_before(end: usize, class: &impl Fn(usize) -> UnitClass) -> Unit {
    let mut last = end.checked_sub(1)?;
    while class(last).is_between_units() {
        last = last.checked_sub(1)?;
    }
    match class(last) {
        UnitClass::Edge => None,
        UnitClass::Word => {
            let mut start = last;
            while start > 0 && class(start - 1) == UnitClass::Word {
                start -= 1;
            }
            Some((start, last + 1))
        }
        _ => Some((last, last + 1)),
    }
}

/// The unit that starts at context index `start`, skipping what lies between
/// units.
fn unit_starting_at(start: usize, class: &impl Fn(usize) -> UnitClass) -> Unit {
    let mut first = start;
    while class(first).is_between_units() {
        first += 1;
    }
    match class(first) {
        UnitClass::Edge => None,
        UnitClass::Word => {
            let mut end = first + 1;
            while class(end) == UnitClass::Word {
                end += 1;
            }
            Some((first, end))
        }
        _ => Some((first, first + 1)),
    }
}

/// Number of the syllable templates that read one unit on each side of the
/// gap: the first ones of [`SYLLABLE_PREFIXES`]. The others also read a
/// second one.
pub(crate) const NEAR_SYLLABLE_TEMPLATES: usize = 3;

/// Prefixes of the syllable templates, in emission order. With `L1` and `L2`
/// the first and the second unit before the gap and `R1` and `R2` the ones
/// after it:
///
/// - the near templates (issue #333): `SY1` is `L1`, `SY2` is `R1` and `SY3`
///   is `L1 R1`
/// - the wide templates (issue #416): `SY4` is `L2`, `SY5` is `R2`, `SY6` is
///   `L2 L1` and `SY7` is `R1 R2`
///
/// Two units are joined by one space, which no unit contains.
pub(crate) const SYLLABLE_PREFIXES: [&str; 7] = ["SY1", "SY2", "SY3", "SY4", "SY5", "SY6", "SY7"];

/// Marker of a unit past the start of the sentence. Contains characters of
/// two classes, so no unit of text renders as it.
pub(crate) const START_MARKER: &str = "<s>";
/// Marker of a unit past the end of the sentence.
pub(crate) const END_MARKER: &str = "</s>";

/// Returns the group of the syllable template `feature` is a string of (one
/// of [`SYLLABLE_PREFIXES`] followed by `':'`), or `None` if it is a string
/// of no syllable template. Checks bytes only, as it runs on every feature
/// of every model when a model is loaded.
pub(crate) fn syllable_feature_group(feature: &str) -> Option<TemplateGroup> {
    match feature.as_bytes() {
        [b'S', b'Y', b'1'..=b'3', b':', ..] => Some(TemplateGroup::Sy),
        [b'S', b'Y', b'4'..=b'7', b':', ..] => Some(TemplateGroup::SyWide),
        _ => None,
    }
}

/// Appends the text of a unit as the syllable features render it:
/// lowercased, character by character.
///
/// # Arguments
/// * `buf` - The string to append to.
/// * `text` - The unit's characters as they appear in the sentence.
pub(crate) fn push_unit_text(buf: &mut String, text: &str) {
    if text.is_ascii() {
        buf.extend(text.bytes().map(|b| char::from(b.to_ascii_lowercase())));
    } else {
        buf.extend(text.chars().flat_map(char::to_lowercase));
    }
}

/// Renders the syllable features of `units` into `buf`, one at a time, and
/// passes each to `sink`.
///
/// # Arguments
/// * `units` - From [`units_around_gap`], or unit ranges of another index
///   space that `push_unit` understands.
/// * `wide` - Whether to render the wide templates too.
/// * `push_unit` - Appends the rendered text of a unit (through
///   [`push_unit_text`], or text it already rendered).
/// * `buf` - Scratch; cleared before each feature.
/// * `sink` - Receives each feature string.
pub(crate) fn write_syllable_features(
    units: &[Unit; 4],
    wide: bool,
    push_unit: &mut dyn FnMut(&mut String, usize, usize),
    buf: &mut String,
    sink: &mut dyn FnMut(&str),
) {
    let [l1, r1, l2, r2] = units;
    let mut push = |buf: &mut String, unit: &Unit, marker: &str| match *unit {
        None => buf.push_str(marker),
        Some((a, b)) => push_unit(buf, a, b),
    };
    let parts: [&[(&Unit, &str)]; SYLLABLE_PREFIXES.len()] = [
        &[(l1, START_MARKER)],
        &[(r1, END_MARKER)],
        &[(l1, START_MARKER), (r1, END_MARKER)],
        &[(l2, START_MARKER)],
        &[(r2, END_MARKER)],
        &[(l2, START_MARKER), (l1, START_MARKER)],
        &[(r1, END_MARKER), (r2, END_MARKER)],
    ];
    let count = if wide { parts.len() } else { NEAR_SYLLABLE_TEMPLATES };
    for (prefix, members) in SYLLABLE_PREFIXES.iter().zip(parts).take(count) {
        buf.clear();
        buf.push_str(prefix);
        buf.push(':');
        for (j, (unit, marker)) in members.iter().enumerate() {
            if j > 0 {
                buf.push(' ');
            }
            push(buf, unit, marker);
        }
        sink(buf);
    }
}

/// The syllable units of one sentence and the gaps between them that have
/// syllable features, found in one pass, so the packed scorer renders the
/// features of a run of spaces once instead of scanning for the units at
/// every gap.
///
/// Gives the same units as [`units_around_gap`]: a unit is a maximal run
/// of [`UnitClass::Word`] characters or a single [`UnitClass::Other`]
/// character, and the units around a gap are the ones nearest to it on
/// either side.
#[derive(Debug, Default)]
pub(crate) struct SentenceUnits {
    /// The rendered unit texts ([`push_unit_text`]), laid end to end.
    text: String,
    /// Byte ranges of the units in `text`, in sentence order.
    units: Vec<(usize, usize)>,
    /// The decision positions that share the units around them, and the
    /// index in `units` of the first unit after them: the gap before a run
    /// of spaces and the gap after it, or twice the gap after a mark.
    separators: Vec<(usize, usize, usize)>,
    /// Scratch for the feature strings.
    feature: String,
}

impl SentenceUnits {
    /// Finds the units of a sentence and the gaps that have syllable
    /// features.
    ///
    /// # Arguments
    /// * `n` - The context length (real characters plus six sentinels).
    /// * `class` - The class of each real character (context index
    ///   `3..n - 3`); never [`UnitClass::Edge`].
    /// * `push_unit` - Appends the rendered text ([`push_unit_text`]) of
    ///   the characters at context indices `start..end`.
    pub(crate) fn fill(
        &mut self,
        n: usize,
        class: impl Fn(usize) -> UnitClass,
        push_unit: impl Fn(&mut String, usize, usize),
    ) {
        self.text.clear();
        self.units.clear();
        self.separators.clear();
        let end = n - 3;
        let mut q = 3;
        while q < end {
            let c = class(q);
            let start = q;
            q += 1;
            if c == UnitClass::Space {
                while q < end && class(q) == UnitClass::Space {
                    q += 1;
                }
                self.separators.push((start, q, self.units.len()));
                continue;
            }
            if c == UnitClass::Mark {
                self.separators.push((q, q, self.units.len()));
                continue;
            }
            if c == UnitClass::Blank {
                continue;
            }
            if c == UnitClass::Word {
                while q < end && class(q) == UnitClass::Word {
                    q += 1;
                }
            }
            let from = self.text.len();
            push_unit(&mut self.text, start, q);
            self.units.push((from, self.text.len()));
        }
    }

    /// Renders the syllable features of every run of spaces, and of every
    /// mark, once and passes each, with the decision positions it scores, to
    /// `f`: the gap before the run and the gap after it, or the gap after the
    /// mark, those of them in `lo..=hi`.
    ///
    /// # Arguments
    /// * `wide` - Whether to render the wide templates too.
    /// * `lo`, `hi` - The decision positions of the sentence.
    /// * `f` - Receives the positions and each feature string.
    pub(crate) fn for_each_feature(
        &mut self,
        wide: bool,
        lo: usize,
        hi: usize,
        f: &mut dyn FnMut(&[usize], &str),
    ) {
        let Self {
            text,
            units,
            separators,
            feature,
        } = self;
        for &(a, b, k) in separators.iter() {
            let mut gaps = [0usize; 2];
            let mut m = 0;
            for g in [a, b] {
                if (lo..=hi).contains(&g) && (m == 0 || gaps[0] != g) {
                    gaps[m] = g;
                    m += 1;
                }
            }
            if m == 0 {
                continue;
            }
            let unit = |j: Option<usize>| j.and_then(|j| units.get(j)).copied();
            let (l2, r2) =
                if wide { (unit(k.checked_sub(2)), unit(Some(k + 1))) } else { (None, None) };
            let around = [unit(k.checked_sub(1)), unit(Some(k)), l2, r2];
            write_syllable_features(
                &around,
                wide,
                &mut |out, s, e| out.push_str(&text[s..e]),
                feature,
                &mut |rendered| f(&gaps[..m], rendered),
            );
        }
    }
}

/// A boundary decision the joint rule for spaces makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tie {
    /// A single space between two non-space characters, at context index
    /// `a`: decision positions `a` and `a + 1` are decided together, by
    /// the sum of their margins.
    Pair(usize),
    /// A gap of a space that starts or ends the sentence, or of a run of
    /// two or more spaces: a boundary.
    Boundary(usize),
}

/// Calls `f` with every tie of the sentence: one per single space between
/// two non-space characters, and a [`Tie::Boundary`] per decision position
/// at the edges and inside of every other run of spaces.
///
/// # Arguments
/// * `n` - The context length (real characters plus six sentinels).
/// * `is_space` - Whether a real character (by context index) is a space.
/// * `f` - Receives each tie.
pub(crate) fn for_each_tie(n: usize, is_space: impl Fn(usize) -> bool, mut f: impl FnMut(Tie)) {
    let (lo, hi) = (4usize, n - 4);
    let mut q = 3usize;
    while q < n - 3 {
        if !is_space(q) {
            q += 1;
            continue;
        }
        let a = q;
        while q < n - 3 && is_space(q) {
            q += 1;
        }
        let b = q - 1;
        if a == b && a >= lo && a < hi {
            f(Tie::Pair(a));
        } else {
            for g in a..=b + 1 {
                if (lo..=hi).contains(&g) {
                    f(Tie::Boundary(g));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The context of `text` as the segmenter lays it out: three sentinels,
    /// the characters, three sentinels. Returns the characters by context
    /// index (sentinels as `None`) and the context length.
    fn context(text: &str) -> (Vec<Option<char>>, usize) {
        let mut chars = vec![None; 3];
        chars.extend(text.chars().map(Some));
        chars.extend([None; 3]);
        let n = chars.len();
        (chars, n)
    }

    /// The type id of a space in these tests.
    const SPACE: u8 = 1;
    /// The type id of the tsheg in these tests.
    const TSHEG: u8 = 2;
    /// A language whose spaces separate the syllables.
    const SPACES: SyllableSeparator = SyllableSeparator {
        space: Some(SPACE),
        mark: None,
    };
    /// A language whose tshegs separate the syllables.
    const TSHEGS: SyllableSeparator = SyllableSeparator {
        space: Some(SPACE),
        mark: Some(TSHEG),
    };

    /// The class of context index `q`.
    fn class_of(separator: SyllableSeparator, chars: &[Option<char>], q: usize) -> UnitClass {
        let Some(c) = chars[q] else {
            return UnitClass::Edge;
        };
        let type_id = match c {
            ' ' => SPACE,
            '\u{0F0B}' => TSHEG,
            _ => 0,
        };
        separator.class(type_id, Some(c))
    }

    /// The near syllable features of decision position `i` of `text`, in a
    /// language whose spaces separate the syllables, or `None` if `i` is not
    /// at the edge of a run of spaces.
    fn features_at(text: &str, i: usize) -> Option<Vec<String>> {
        features_of(SPACES, false, text, i)
    }

    /// The syllable features of decision position `i` of `text`, as the
    /// attribute writer renders them, or `None` if the gap has none.
    fn features_of(
        separator: SyllableSeparator,
        wide: bool,
        text: &str,
        i: usize,
    ) -> Option<Vec<String>> {
        let (chars, _) = context(text);
        let units = units_around_gap(i, |q| class_of(separator, &chars, q))?;
        let mut out = Vec::new();
        let mut buf = String::new();
        write_syllable_features(
            &units,
            wide,
            &mut |b, a, e| {
                let text: String = chars[a..e].iter().map(|c| c.unwrap()).collect();
                push_unit_text(b, &text);
            },
            &mut buf,
            &mut |f| out.push(f.to_string()),
        );
        Some(out)
    }

    fn strings(features: &[&str]) -> Option<Vec<String>> {
        Some(features.iter().map(|f| f.to_string()).collect())
    }

    #[test]
    fn test_is_syllable_char_fast_paths() {
        // The ranges answered without the Unicode tables give the same
        // answer as the general rule, for every Unicode scalar value. The
        // signs on Tibetan letters (#416), the joiners (#463), the Hebrew
        // accents (#442) and some signs of Devanagari (#539) are not alphabetic.
        let tibetan_signs =
            ['\u{0F35}', '\u{0F37}', '\u{0F39}', '\u{0F84}', '\u{0F86}', '\u{0F87}'];
        // The nukta, the virama and the accents of the Vedas.
        let devanagari_signs =
            ['\u{093C}', '\u{094D}', '\u{0951}', '\u{0952}', '\u{0953}', '\u{0954}'];
        let differ: Vec<char> = (0..=u32::from(char::MAX))
            .filter_map(char::from_u32)
            .filter(|&c| {
                is_syllable_char(c)
                    != (c.is_alphanumeric()
                        || ('\u{0300}'..='\u{036F}').contains(&c)
                        || ('\u{0591}'..='\u{05AF}').contains(&c)
                        || tibetan_signs.contains(&c)
                        || devanagari_signs.contains(&c)
                        || ['\u{200C}', '\u{200D}'].contains(&c))
            })
            .collect();
        assert!(differ.is_empty(), "{differ:?}");
    }

    #[test]
    fn test_is_unit_boundary() {
        // #357: the positions of "ab c,1é" (é decomposed) that are unit
        // boundaries: the edges, both sides of the space and of the comma,
        // and none inside "ab" or between "1" and "e" or before the mark.
        let codes: Vec<u32> = "ab c,1e\u{0301}".chars().map(u32::from).collect();
        let boundaries: Vec<usize> =
            (0..=codes.len()).filter(|&i| is_unit_boundary(&codes, i, false)).collect();
        assert_eq!(boundaries, vec![0, 2, 3, 4, 5, 8]);
        assert!(is_unit_boundary(&[], 0, false));

        // #442: with marks, one between two characters of a unit is in it, but
        // not one at its edge nor two in a row.
        let codes: Vec<u32> = "a\"b'c 'a' \"b\"\"c\"".chars().map(u32::from).collect();
        let boundaries = |marks| -> Vec<usize> {
            (0..=codes.len()).filter(|&i| is_unit_boundary(&codes, i, marks)).collect()
        };
        assert_eq!(boundaries(true), vec![0, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        assert_eq!(boundaries(false), (0..=codes.len()).collect::<Vec<_>>());
    }

    #[test]
    fn test_features_at_both_gaps_of_a_run_of_spaces() {
        // "Hôm nay  trời.": the first space is at context index 6, the
        // run of two spaces at 10..=11.
        let text = "Hôm nay  trời.";
        let first = strings(&["SY1:hôm", "SY2:nay", "SY3:hôm nay"]);
        assert_eq!(features_at(text, 6), first); // before the space
        assert_eq!(features_at(text, 7), first); // after it
        let run = strings(&["SY1:nay", "SY2:trời", "SY3:nay trời"]);
        assert_eq!(features_at(text, 10), run); // before the run
        assert_eq!(features_at(text, 12), run); // after it
        // Inside a syllable, inside the run, and between a syllable and
        // punctuation with no space: no syllable features.
        for i in [4, 5, 8, 11, 13, 16] {
            assert_eq!(features_at(text, i), None, "position {i}");
        }
    }

    #[test]
    fn test_features_at_the_edges_of_the_sentence_and_punctuation() {
        // A leading space: the unit before it is the start marker. A
        // comma is a unit of its own. A trailing space: the unit after it
        // is the end marker.
        let text = " Việt, Nam ";
        assert_eq!(features_at(text, 4), strings(&["SY1:<s>", "SY2:việt", "SY3:<s> việt"]));
        assert_eq!(features_at(text, 9), strings(&["SY1:,", "SY2:nam", "SY3:, nam"]));
        assert_eq!(features_at(text, 10), strings(&["SY1:,", "SY2:nam", "SY3:, nam"]));
        assert_eq!(features_at(text, 13), strings(&["SY1:nam", "SY2:</s>", "SY3:nam </s>"]));
        // Between "Việt" and the comma: no space, no feature.
        assert_eq!(features_at(text, 8), None);
    }

    #[test]
    fn test_units_hold_digits_and_combining_marks_and_are_lowercased() {
        // Digits and combining marks (decomposed diacritics) belong to the
        // syllable; uppercase letters, ASCII or not, are lowercased.
        assert_eq!(features_at("NĂM 1945", 7), strings(&["SY1:năm", "SY2:1945", "SY3:năm 1945"]));
        let decomposed = "Vie\u{0302}\u{0323}t Nam";
        assert_eq!(
            features_at(decomposed, 9),
            strings(&["SY1:vie\u{0302}\u{0323}t", "SY2:nam", "SY3:vie\u{0302}\u{0323}t nam"])
        );
        let mut buf = String::new();
        push_unit_text(&mut buf, "HCM");
        push_unit_text(&mut buf, "ĐẠI");
        assert_eq!(buf, "hcmđại");
    }

    #[test]
    fn test_features_after_a_mark() {
        // #416: in "བདེ་བར་ གཤེགས།" (ten syllable characters, two tshegs, a
        // space and a shad), only the gaps after the tshegs (context indices
        // 7 and 10) have features. The space is skipped, the shad is a unit.
        let text = "བདེ་བར་ གཤེགས།";
        let first = [
            "SY1:བདེ",
            "SY2:བར",
            "SY3:བདེ བར",
            "SY4:<s>",
            "SY5:གཤེགས",
            "SY6:<s> བདེ",
            "SY7:བར གཤེགས",
        ];
        assert_eq!(features_of(TSHEGS, true, text, 7), strings(&first));
        let second = [
            "SY1:བར",
            "SY2:གཤེགས",
            "SY3:བར གཤེགས",
            "SY4:བདེ",
            "SY5:།",
            "SY6:བདེ བར",
            "SY7:གཤེགས །",
        ];
        assert_eq!(features_of(TSHEGS, true, text, 10), strings(&second));
        // Without the wide templates, the first three.
        assert_eq!(features_of(TSHEGS, false, text, 10), strings(&second[..3]));
        let (_, n) = context(text);
        for i in (4..=n - 4).filter(|i| ![7, 10].contains(i)) {
            assert_eq!(features_of(TSHEGS, true, text, i), None, "position {i}");
        }
    }

    #[test]
    fn test_wide_features_at_the_edges_and_around_spaces() {
        // Past the edge of the sentence there is a marker for each unit. The
        // wide templates work around a space too.
        assert_eq!(
            features_of(TSHEGS, true, "ང་ས", 5),
            strings(&[
                "SY1:ང",
                "SY2:ས",
                "SY3:ང ས",
                "SY4:<s>",
                "SY5:</s>",
                "SY6:<s> ང",
                "SY7:ས </s>"
            ])
        );
        assert_eq!(
            features_of(SPACES, true, "a b  c d", 8),
            strings(&["SY1:b", "SY2:c", "SY3:b c", "SY4:a", "SY5:d", "SY6:a b", "SY7:c d"])
        );
    }

    #[test]
    fn test_sentence_units_match_units_around_gap() {
        // The packed scorer's one-pass units must give every gap exactly
        // the features the attribute writer gives it.
        for text in [
            "Hôm nay  trời đẹp quá.",
            " Việt, Nam ",
            "( TP. HCM ) vừa xây dựng",
            "\"Xin chào\" , anh ấy nói",
            "a",
            "  ",
            "Vie\u{0302}\u{0323}t Nam 2024",
            "བདེ་བར་གཤེགས་པའི་བསྟན་པ།  །ཤཱཀྱ་སེང་གེ་ལ་ཕྱག་འཚལ་ལོ། །",
            "་་ང་ ་ས་",
        ] {
            let (chars, n) = context(text);
            let char_starts: Vec<usize> =
                text.char_indices().map(|(b, _)| b).chain(std::iter::once(text.len())).collect();
            let mut units = SentenceUnits::default();
            for (separator, wide) in
                [(SPACES, false), (SPACES, true), (TSHEGS, false), (TSHEGS, true)]
            {
                units.fill(
                    n,
                    |q| class_of(separator, &chars, q),
                    |buf, a, e| push_unit_text(buf, &text[char_starts[a - 3]..char_starts[e - 3]]),
                );
                let mut by_gap: Vec<Vec<String>> = vec![Vec::new(); n];
                units.for_each_feature(wide, 4, n - 4, &mut |gaps, f| {
                    for &i in gaps {
                        by_gap[i].push(f.to_string());
                    }
                });
                for (i, got) in by_gap.iter().enumerate().take(n - 3).skip(4) {
                    let want = features_of(separator, wide, text, i).unwrap_or_default();
                    assert_eq!(got, &want, "{text:?} at position {i}, {separator:?}, {wide}");
                }
            }
        }
    }

    #[test]
    fn test_syllable_feature_group() {
        for f in ["SY1:hôm", "SY2:</s>", "SY3:<s> nay", "SY1:"] {
            assert_eq!(syllable_feature_group(f), Some(TemplateGroup::Sy), "{f}");
        }
        for f in ["SY4:<s>", "SY5:ང", "SY6:ང ས", "SY7:"] {
            assert_eq!(syllable_feature_group(f), Some(TemplateGroup::SyWide), "{f}");
        }
        for f in ["SY1", "SY4", "SY8:hôm", "SY0:a", "XSY1:a", "sy1:a", "UW1:S", ""] {
            assert_eq!(syllable_feature_group(f), None, "{f}");
        }
    }

    /// The ties of `text` (a space is the only space character).
    fn ties(text: &str) -> Vec<Tie> {
        let (chars, n) = context(text);
        let mut out = Vec::new();
        for_each_tie(n, |q| chars[q] == Some(' '), |tie| out.push(tie));
        out
    }

    #[test]
    fn test_for_each_tie() {
        // A single space between two characters is a pair of the gaps
        // around it (its context index and the next); a run of spaces and
        // a space at either end of the sentence put a boundary at every gap
        // they touch, within the decision positions.
        assert_eq!(ties("a b"), vec![Tie::Pair(4)]);
        assert_eq!(ties("ab cd ef"), vec![Tie::Pair(5), Tie::Pair(8)]);
        assert_eq!(ties("a  b"), vec![Tie::Boundary(4), Tie::Boundary(5), Tie::Boundary(6)]);
        assert_eq!(ties(" ab"), vec![Tie::Boundary(4)]);
        assert_eq!(ties("ab "), vec![Tie::Boundary(5)]);
        assert_eq!(ties("ab"), vec![]);
        assert_eq!(ties(" "), vec![]);
    }
}
