//! The template that reads the whole unit a gap is in (issue #463), for
//! languages written with spaces in which some word boundaries have none.
//!
//! In Persian, `کتابش` (his book) is two words, `کتاب` and `ش`, and `دانش`
//! (knowledge) is one. In Indonesian (issue #444), `rumahnya` (his house) is
//! `rumah` and `nya`, and `bertanya` (ask) is one word. The other templates
//! read three characters to each side of a gap, which are not enough to tell
//! the two apart. `WD1` reads the unit
//! (the maximal run of the characters of [`is_syllable_char`]), with the place
//! of the gap in it.
//!
//! The string-keyed attribute writer (feature extraction and the reference
//! scorer) finds the unit of one gap with [`unit_around_gap`] and renders its
//! feature with [`write_word_feature`]. The packed scorer looks each unit of a
//! sentence up once, for the weights of all of its gaps ([`WordWeights`]).
//!
//! Context indices are those of `crate::syllable`.

use rustc_hash::FxHashMap;

use crate::language::{DIGIT_TYPE_ID, LATIN_TYPE_ID};
use crate::syllable::is_syllable_char;

/// Prefix of the template.
pub(crate) const WORD_PREFIX: &str = "WD1";

/// What separates the parts before and after the gap in a feature. No unit
/// contains it.
const GAP: char = ' ';

/// Returns whether `feature` starts as a string of the template does. Checks
/// bytes only, as it runs on every feature of every model when a model is
/// loaded.
#[inline]
pub(crate) fn has_word_prefix(feature: &str) -> bool {
    matches!(feature.as_bytes(), [b'W', b'D', b'1', b':', ..])
}

/// Returns whether `feature` is a string that [`write_word_feature`] gives for
/// a gap of a text.
pub(crate) fn is_word_feature(feature: &str) -> bool {
    parts_of(feature).is_some()
}

/// The parts of a unit before and after the gap in a feature, or `None` if
/// `feature` is not one of the template. A part is never empty: at the edge of
/// a unit there is no gap to decide on.
fn parts_of(feature: &str) -> Option<(&str, &str)> {
    let unit = feature.strip_prefix(WORD_PREFIX)?.strip_prefix(':')?;
    let (before, after) = unit.split_once(GAP)?;
    let in_unit = |part: &str| !part.is_empty() && part.chars().all(is_syllable_char);
    (in_unit(before) && in_unit(after)).then_some((before, after))
}

/// Returns whether a character belongs to a unit: [`is_syllable_char`], which
/// holds for every character of the types "A" and "N" of a language with the
/// template, so most characters are answered by their type.
///
/// # Arguments
/// * `type_id` - The type id of the character.
/// * `code` - The character, as a Unicode scalar value.
#[inline]
fn in_unit(type_id: u8, code: u32) -> bool {
    matches!(type_id, LATIN_TYPE_ID | DIGIT_TYPE_ID)
        || char::from_u32(code).is_some_and(is_syllable_char)
}

/// The unit that decision position `i` is inside of, as a range of context
/// indices, or `None` if one of the two characters around the gap belongs to
/// no unit.
///
/// # Arguments
/// * `i` - The decision position (`4..=n - 4`).
/// * `in_unit` - Whether the character at a context index belongs to a unit;
///   `false` for the sentinels.
pub(crate) fn unit_around_gap(i: usize, in_unit: impl Fn(usize) -> bool) -> Option<(usize, usize)> {
    if !in_unit(i - 1) || !in_unit(i) {
        return None;
    }
    let (mut start, mut end) = (i - 1, i + 1);
    while in_unit(start - 1) {
        start -= 1;
    }
    while in_unit(end) {
        end += 1;
    }
    Some((start, end))
}

/// Renders the feature of a gap into `buf`.
///
/// # Arguments
/// * `before`, `after` - The characters of the unit before and after the gap.
/// * `buf` - The string to write; cleared first.
pub(crate) fn write_word_feature<'a>(
    before: impl IntoIterator<Item = &'a str>,
    after: impl IntoIterator<Item = &'a str>,
    buf: &mut String,
) {
    buf.clear();
    buf.push_str(WORD_PREFIX);
    buf.push(':');
    buf.extend(before);
    buf.push(GAP);
    buf.extend(after);
}

/// The weights of the template, by unit: one lookup gives those of every gap
/// in the unit.
#[derive(Debug, Default)]
pub(crate) struct WordWeights {
    /// Unit -> the gaps with a weight, as the number of characters before the
    /// gap, and the weight.
    gaps: FxHashMap<Box<str>, Vec<(usize, f64)>>,
}

impl WordWeights {
    /// Adds the weight of a feature.
    ///
    /// # Arguments
    /// * `feature` - A string of the template ([`is_word_feature`]). Any other
    ///   is ignored.
    /// * `weight` - Its weight.
    pub(crate) fn insert(&mut self, feature: &str, weight: f64) {
        if let Some((before, after)) = parts_of(feature) {
            let gaps = self.gaps.entry([before, after].concat().into_boxed_str()).or_default();
            gaps.push((before.chars().count(), weight));
        }
    }

    /// Whether there are no weights.
    pub(crate) fn is_empty(&self) -> bool {
        self.gaps.is_empty()
    }

    /// Adds the weights of the gaps of a sentence to its scores.
    ///
    /// # Arguments
    /// * `chars` - The characters scored, without the sentinels, as Unicode
    ///   scalar values.
    /// * `type_ids` - Their type ids.
    /// * `text` - The same characters as text.
    /// * `starts` - The byte offset in `text` of each character, and the
    ///   length of `text`.
    /// * `scores` - The score of each gap, by the index in `chars` of the
    ///   character after it.
    pub(crate) fn add_scores(
        &self,
        chars: &[u32],
        type_ids: &[u8],
        text: &str,
        starts: &[usize],
        scores: &mut [f64],
    ) {
        let mut end = 0;
        while end < chars.len() {
            let start = end;
            while end < chars.len() && in_unit(type_ids[end], chars[end]) {
                end += 1;
            }
            // A unit of one character has no gap.
            if end - start > 1
                && let Some(gaps) = self.gaps.get(&text[starts[start]..starts[end]])
            {
                for &(before, weight) in gaps {
                    scores[start + before] += weight;
                }
            }
            if end == start {
                end += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_word_feature() {
        for feature in ["WD1:کتاب ش", "WD1:a 1", "WD1:خانه\u{200C} اش"] {
            assert!(has_word_prefix(feature) && is_word_feature(feature), "{feature}");
        }
        for feature in ["", "WD1", "WD2:کتاب ش", "XWD1:کتاب ش", "wd1:کتاب ش", "UW1:ک"]
        {
            assert!(!has_word_prefix(feature) && !is_word_feature(feature), "{feature}");
        }
        // No gap, one at the edge of the unit, two, or one next to a mark.
        for feature in ["WD1:", "WD1: ", "WD1:abc", "WD1:abc ", "WD1: abc", "WD1:a b c", "WD1:a. b"]
        {
            assert!(!is_word_feature(feature), "{feature}");
        }
    }

    #[test]
    fn test_unit_around_gap() {
        // Context indices of `ab-cde`: 3 to 8 between the sentinels.
        let text = ['a', 'b', '-', 'c', 'd', 'e'];
        let in_unit = |q: usize| (3..9).contains(&q) && is_syllable_char(text[q - 3]);
        let expected =
            [(4, Some((3, 5))), (5, None), (6, None), (7, Some((6, 9))), (8, Some((6, 9)))];
        for (i, unit) in expected {
            assert_eq!(unit_around_gap(i, in_unit), unit, "position {i}");
        }
    }

    #[test]
    fn test_scores_are_those_of_the_strings() {
        // Every gap of a text gets the weight of the string written for it,
        // whether the type or the character says that a character is in a unit.
        let text = "ab-c d1é e\u{0301}f, gh";
        let chars: Vec<char> = text.chars().collect();
        let codes: Vec<u32> = chars.iter().copied().map(u32::from).collect();
        let starts: Vec<usize> =
            text.char_indices().map(|(at, _)| at).chain([text.len()]).collect();
        let real = 3..chars.len() + 3;
        let mut weights = WordWeights::default();
        assert!(weights.is_empty());
        let mut expected = vec![0.0; chars.len()];
        for i in 4..real.end {
            let in_unit = |q: usize| real.contains(&q) && is_syllable_char(chars[q - 3]);
            if let Some((start, end)) = unit_around_gap(i, in_unit) {
                let part = |from: usize, to: usize| &text[starts[from - 3]..starts[to - 3]];
                let mut feature = String::new();
                write_word_feature([part(start, i)], [part(i, end)], &mut feature);
                assert!(is_word_feature(&feature));
                expected[i - 3] = i as f64;
                weights.insert(&feature, i as f64);
            }
        }
        // `ab`, `d1é`, `é` written with two characters and `f`, and `gh`.
        assert_eq!(expected.iter().filter(|&&weight| weight != 0.0).count(), 1 + 2 + 2 + 1);
        // Strings of no gap: the one after `gh` would be past the end.
        for feature in ["WD1:", "WD1:ab", "WD1:ab ", "WD1: ab", "WD1:gh "] {
            weights.insert(feature, 100.0);
        }
        assert!(!weights.is_empty());
        let by_character = vec![0; chars.len()];
        let by_type: Vec<u8> = chars
            .iter()
            .map(|c| match c {
                c if c.is_ascii_lowercase() => LATIN_TYPE_ID,
                c if c.is_ascii_digit() => DIGIT_TYPE_ID,
                _ => 0,
            })
            .collect();
        for type_ids in [by_character, by_type] {
            let mut scores = vec![0.0; chars.len()];
            weights.add_scores(&codes, &type_ids, text, &starts, &mut scores);
            assert_eq!(scores, expected);
        }
    }

    #[test]
    fn test_every_letter_and_digit_type_is_in_a_unit() {
        // `in_unit` answers the types "A" and "N" without the character.
        use crate::language::Language;
        for &language in Language::ALL.iter().filter(|language| language.templates().wd) {
            for c in (0..=0x10FFFF).filter_map(char::from_u32) {
                if matches!(language.char_type_id(c), LATIN_TYPE_ID | DIGIT_TYPE_ID) {
                    assert!(is_syllable_char(c), "{language}: {c:?}");
                }
            }
        }
    }
}
