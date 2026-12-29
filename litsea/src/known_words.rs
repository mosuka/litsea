//! The templates that ask whether the rest is a word (issue #442), for
//! languages that write short words together with the next or the previous one.
//!
//! In Hebrew, `לעיר` (to a city) is two words, `ל` and `עיר`, and `לשון`
//! (language) is one: whether the first letter is a word of its own depends on
//! whether the rest is one. The other templates read characters only, and tell
//! this for the strings of the training corpus alone. So a model of such a
//! language has the words of its training corpus ([`KnownWords`]), and the
//! templates look the parts of a unit (see `crate::whole_word`) up in them. In
//! Turkish (issue #476), the word that others are attached to comes first:
//! `güzeldi` (it was beautiful) is `güzel` and `di`, and `şimdi` (now) is one
//! word.
//!
//! - `KW1` has the part of the unit before the gap, or [`LONG`] for one of more
//!   than [`MAX_KEY`] characters, and two states: how many characters, up to
//!   [`MAX_CUT`], have to go from the end of the part after the gap until a
//!   known word is left, and the same for the whole unit.
//! - `KW2` is its mirror image: the part after the gap, and what has to go from
//!   the start of the part before it and from the start of the unit.
//!
//! So a feature is `KW1:ל 00` if both `עיר` and `לעיר` are known words, and
//! `KW1:ל 0-` if only `עיר` is.
//!
//! In training, the words of the unit itself do not count: with them, every
//! word would be a known one, and a model would not learn what to do with one
//! that is not. See [`FeatureWriter::rows`](crate::features::FeatureWriter).
//!
//! The string-keyed attribute writer (feature extraction and the reference
//! scorer) renders the two features of a gap with
//! [`write_known_word_features`]. The packed scorer ([`KnownWordWeights`]) finds
//! the known words of a unit once, from each of its characters on, and reads the
//! weights of a part as one row over the two states.

use std::iter::once;

use rustc_hash::FxHashMap;

#[cfg(doc)]
use crate::packed_model::TemplateSet;
use crate::syllable::is_unit_mark;
use crate::trie::Trie;
use crate::user_dictionary::UserDictionary;
use crate::whole_word::{for_each_unit, is_part};

/// Prefixes of the templates.
const PREFIXES: [&str; 2] = ["KW1", "KW2"];

/// What stands for a part of more than [`MAX_KEY`] characters in a feature. No
/// unit contains it.
const LONG: &str = "*";

/// The number of characters of the longest part that a feature has as it is.
const MAX_KEY: usize = 3;

/// The largest number of characters to take off a part to find a known word.
/// The state of a part without one is one more.
const MAX_CUT: usize = 3;

/// The number of states of a part.
const STATES: usize = MAX_CUT + 2;

/// The smallest number of characters that have to be left of a part that some
/// were taken off.
const MIN_REST: usize = 2;

/// The number of characters of the longest word that can be known: the scorer
/// has the words from a character on as the bits of a number.
const MAX_WORD: usize = 64;

/// How a feature writes the states.
const STATE_CHARS: [char; STATES] = ['0', '1', '2', '3', '-'];

/// Returns whether `feature` starts as a string of the templates does. Checks
/// bytes only, as it runs on every feature of every model when a model is
/// loaded.
#[inline]
pub(crate) fn has_known_word_prefix(feature: &str) -> bool {
    matches!(feature.as_bytes(), [b'K', b'W', b'1' | b'2', b':', ..])
}

/// Returns whether `feature` is a string that [`write_known_word_features`]
/// gives for a gap of a text.
///
/// # Arguments
/// * `feature` - The feature.
/// * `marks` - Whether units have marks in them ([`TemplateSet::unit_marks`]).
pub(crate) fn is_known_word_feature(feature: &str, marks: bool) -> bool {
    parse(feature, marks).is_some()
}

/// Reads a feature.
///
/// # Arguments
/// * `feature` - The feature.
/// * `marks` - Whether units have marks in them ([`TemplateSet::unit_marks`]).
///
/// # Returns
/// The index of its template in [`PREFIXES`], the part it has ([`LONG`] for a
/// long one), and the states as an index of a row of [`KnownWordWeights`].
/// `None` if `feature` is not one of the templates.
fn parse(feature: &str, marks: bool) -> Option<(usize, &str, usize)> {
    let (prefix, rest) = feature.split_once(':')?;
    let template = PREFIXES.iter().position(|known| *known == prefix)?;
    let (key, states) = rest.split_once(' ')?;
    if key != LONG && !(is_part(key, marks) && key.chars().count() <= MAX_KEY) {
        return None;
    }
    let mut states = states.chars().map(|c| STATE_CHARS.iter().position(|&state| state == c));
    let (Some(Some(part)), Some(Some(unit)), None) = (states.next(), states.next(), states.next())
    else {
        return None;
    };
    Some((template, key, part * STATES + unit))
}

/// Returns whether a word can be a known one: it has only characters of a unit,
/// as no part of a unit has others, and at most [`MAX_WORD`] of them. It can
/// have the marks of a unit inside, but not at an end, where a mark is mostly
/// the quotation mark before or after the word.
pub(crate) fn can_be_known(word: &str) -> bool {
    let is_mark = |c: char| is_unit_mark(c.into());
    let is_short = word.chars().nth(MAX_WORD).is_none();
    is_short && is_part(word, true) && !word.starts_with(is_mark) && !word.ends_with(is_mark)
}

/// The words of a training corpus, with how often it has each.
#[derive(Debug, Clone, Default)]
pub(crate) struct KnownWords {
    counts: FxHashMap<Box<str>, u32>,
}

impl KnownWords {
    /// Adds an occurrence of a word. One that [cannot be known](can_be_known)
    /// is left out.
    pub(crate) fn add(&mut self, word: &str) {
        match self.counts.get_mut(word) {
            Some(count) => *count += 1,
            None if can_be_known(word) => {
                self.counts.insert(word.into(), 1);
            }
            None => {}
        }
    }

    /// Returns how often a word was added.
    pub(crate) fn count(&self, word: &str) -> usize {
        self.counts.get(word).map_or(0, |&count| count as usize)
    }

    /// Returns the words, in any order.
    pub(crate) fn words(&self) -> impl Iterator<Item = &str> + '_ {
        self.counts.keys().map(|word| &**word)
    }
}

impl<S: AsRef<str>> FromIterator<S> for KnownWords {
    fn from_iter<I: IntoIterator<Item = S>>(words: I) -> Self {
        let mut known = KnownWords::default();
        for word in words {
            known.add(word.as_ref());
        }
        known
    }
}

/// The smallest number of characters, up to [`MAX_CUT`], that leave a known
/// word of a part when they are taken off it, or one more if none does.
///
/// # Arguments
/// * `len` - The number of characters of the part.
/// * `is_known_without` - Whether the part without so many characters, at one of
///   its ends, is known.
#[inline]
fn state(len: usize, is_known_without: impl Fn(usize) -> bool) -> usize {
    (0..=MAX_CUT)
        .take_while(|&cut| cut == 0 || len >= cut + MIN_REST)
        .find(|&cut| is_known_without(cut))
        .unwrap_or(MAX_CUT + 1)
}

/// Renders the two features of a gap.
///
/// # Arguments
/// * `before`, `after` - The characters of the unit before and after the gap.
/// * `known` - Whether a part of the unit is a known word.
/// * `buf` - A buffer to write to.
/// * `sink` - Receives the features.
pub(crate) fn write_known_word_features(
    before: &[&str],
    after: &[&str],
    known: impl Fn(&str) -> bool,
    buf: &mut String,
    sink: &mut dyn FnMut(&str),
) {
    let text = [before, after].concat().concat();
    let starts: Vec<usize> =
        text.char_indices().map(|(at, _)| at).chain(once(text.len())).collect();
    let part = |from: usize, to: usize| &text[starts[from]..starts[to]];
    // How much has to go from the end of a part, and from its start.
    let end_state = |from, to| state(to - from, |cut| known(part(from, to - cut)));
    let start_state = |from, to| state(to - from, |cut| known(part(from + cut, to)));
    let (gap, end) = (before.len(), starts.len() - 1);
    let features = [
        ((0, gap), [end_state(gap, end), end_state(0, end)]),
        ((gap, end), [start_state(0, gap), start_state(0, end)]),
    ];
    for (prefix, ((from, to), states)) in PREFIXES.iter().zip(features) {
        buf.clear();
        buf.push_str(prefix);
        buf.push(':');
        buf.push_str(if to - from > MAX_KEY { LONG } else { part(from, to) });
        buf.push(' ');
        buf.extend(states.map(|state| STATE_CHARS[state]));
        sink(buf);
    }
}

/// The weights of a template and a part, by the state of the other part and
/// that of the unit.
type Row = [f64; STATES * STATES];

/// The weights of one template.
#[derive(Debug)]
struct Weights {
    /// By the [`key_of`] the part that the feature has.
    rows: FxHashMap<u64, Row>,
    /// Those of the parts of more than [`MAX_KEY`] characters.
    long: Row,
}

impl Weights {
    /// The weights for a part, if there are any.
    #[inline]
    fn row(&self, part: &[u32]) -> Option<&Row> {
        if part.len() > MAX_KEY {
            Some(&self.long)
        } else {
            self.rows.get(&key_of(part.iter().copied()))
        }
    }
}

/// The characters of a part of up to [`MAX_KEY`] characters as one number: 21
/// bits each. No unit contains U+0000, so parts of other lengths have other
/// numbers.
#[inline]
fn key_of(part: impl Iterator<Item = u32>) -> u64 {
    part.fold(0, |key, code| (key << 21) | u64::from(code))
}

/// The weights of the two templates, with the words of the model.
#[derive(Debug)]
pub(crate) struct KnownWordWeights {
    weights: [Weights; 2],
    words: Trie,
    is_empty: bool,
    /// Whether units have marks in them.
    marks: bool,
}

impl KnownWordWeights {
    /// Makes the table of a model without any weights yet.
    ///
    /// # Arguments
    /// * `words` - The words of the model.
    /// * `marks` - Whether units have marks in them
    ///   ([`TemplateSet::unit_marks`]).
    pub(crate) fn new<'a>(words: impl IntoIterator<Item = &'a str>, marks: bool) -> Self {
        let mut trie = Trie::default();
        let mut codes = Vec::new();
        for word in words {
            codes.clear();
            codes.extend(word.chars().map(u32::from));
            trie.insert(&codes);
        }
        let weights = [(); 2].map(|()| Weights {
            rows: FxHashMap::default(),
            long: [0.0; STATES * STATES],
        });
        KnownWordWeights {
            weights,
            words: trie,
            is_empty: true,
            marks,
        }
    }

    /// Adds the weight of a feature.
    ///
    /// # Arguments
    /// * `feature` - A string of the templates ([`is_known_word_feature`]). Any
    ///   other is ignored.
    /// * `weight` - Its weight.
    pub(crate) fn insert(&mut self, feature: &str, weight: f64) {
        let Some((template, key, states)) = parse(feature, self.marks) else { return };
        let Weights { rows, long } = &mut self.weights[template];
        let row = if key == LONG {
            long
        } else {
            let key = key_of(key.chars().map(u32::from));
            rows.entry(key).or_insert([0.0; STATES * STATES])
        };
        row[states] = weight;
        self.is_empty = false;
    }

    /// Whether there are no weights.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.is_empty
    }

    /// Adds the weights of the gaps of a sentence to its scores.
    ///
    /// Kept out of line, as only one language calls it: see `add_qw_scores` in
    /// `crate::segmenter`.
    ///
    /// # Arguments
    /// * `chars` - The characters scored, without the sentinels, as Unicode
    ///   scalar values.
    /// * `type_ids` - Their type ids.
    /// * `dictionary` - A user dictionary, whose words of two characters or more
    ///   are known besides those of the model.
    /// * `ends` - Scratch.
    /// * `scores` - The score of each gap, by the index in `chars` of the
    ///   character after it.
    #[inline(never)]
    pub(crate) fn add_scores(
        &self,
        chars: &[u32],
        type_ids: &[u8],
        dictionary: Option<&UserDictionary>,
        ends: &mut Vec<u64>,
        scores: &mut [f64],
    ) {
        let [before_gap, after_gap] = &self.weights;
        for_each_unit(chars, type_ids, self.marks, |start, end| {
            // A unit of one character has no gap.
            if end - start < 2 {
                return;
            }
            let unit = &chars[start..end];
            let len = unit.len();
            // For each character of the unit, the known words from it on: the bit
            // `n` stands for the word of `n + 1` characters.
            ends.clear();
            ends.extend((0..len).map(|from| {
                let mut words = 0;
                let mut add = |to| words |= 1u64.checked_shl((to - from - 1) as u32).unwrap_or(0);
                self.words.matches_from(unit, from, &mut add);
                if let Some(dictionary) = dictionary {
                    dictionary.matches_from(unit, from, &mut add);
                }
                words
            }));
            let is_known = |from: usize, to: usize| {
                ends[from]
                    .checked_shr((to - from - 1) as u32)
                    .is_some_and(|words| words & 1 == 1)
            };
            // How much has to go from the end of a part, and from its start.
            let end_state = |from, to| state(to - from, |cut| is_known(from, to - cut));
            let start_state = |from, to| state(to - from, |cut| is_known(from + cut, to));
            let (unit_end, unit_start) = (end_state(0, len), start_state(0, len));
            for gap in 1..len {
                if let Some(row) = before_gap.row(&unit[..gap]) {
                    scores[start + gap] += row[end_state(gap, len) * STATES + unit_end];
                }
                if let Some(row) = after_gap.row(&unit[gap..]) {
                    scores[start + gap] += row[start_state(0, gap) * STATES + unit_start];
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn characters(text: &str) -> Vec<&str> {
        text.char_indices().map(|(at, c)| &text[at..at + c.len_utf8()]).collect()
    }

    /// The two features of the gap that `|` marks in a unit.
    fn features(unit: &str, known: &[&str]) -> [String; 2] {
        let (before, after) = unit.split_once('|').expect("a gap");
        let mut features = Vec::new();
        write_known_word_features(
            &characters(before),
            &characters(after),
            |part| known.contains(&part),
            &mut String::new(),
            &mut |feature| features.push(feature.to_string()),
        );
        features.try_into().expect("two features")
    }

    #[test]
    fn test_features_of_a_gap() {
        let cases = [
            // The rest is a word, and the unit is none.
            ("ל|עיר", &["עיר"][..], ["KW1:ל 0-", "KW2:עיר -1"]),
            // Both are.
            ("ל|עיר", &["עיר", "לעיר"], ["KW1:ל 00", "KW2:עיר -0"]),
            // What stands before the gap is a word, of one character too.
            ("ל|עיר", &["ל", "עיר"], ["KW1:ל 0-", "KW2:עיר 01"]),
            ("ל|עיר", &[], ["KW1:ל --", "KW2:עיר --"]),
            // One, two and three characters have to go.
            ("ab|cdef", &["cde", "abcd"], ["KW1:ab 12", "KW2:* --"]),
            ("ab|cdefg", &["cd"], ["KW1:ab 3-", "KW2:* --"]),
            ("ab|cdefgh", &["cd"], ["KW1:ab --", "KW2:* --"]),
            ("abcd|e", &["cd", "bcde"], ["KW1:* --", "KW2:e 21"]),
            // The smallest number that leaves a word.
            ("a|bcde", &["bc", "bcd"], ["KW1:a 1-", "KW2:* --"]),
            // Two characters have to be left of a part that some were taken off.
            ("a|bc", &["b", "ab", "a"], ["KW1:a -1", "KW2:bc 0-"]),
            // Three characters are written, four are not.
            ("abc|defg", &["abc"], ["KW1:abc --", "KW2:* 0-"]),
        ];
        let mut failures = Vec::new();
        for (unit, known, expected) in cases {
            let got = features(unit, known);
            if got != expected {
                failures.push(format!("{unit} {known:?}: {got:?}, not {expected:?}"));
            }
            assert!(got.iter().all(|feature| is_known_word_feature(feature, false)));
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_is_known_word_feature() {
        for feature in ["KW1:ל 0-", "KW2:abc 13", "KW1:* --", "KW2:9 22"] {
            let is_one = has_known_word_prefix(feature) && is_known_word_feature(feature, false);
            assert!(is_one, "{feature}");
        }
        for feature in ["", "KW1", "KW3:ל 0-", "XKW1:ל 0-", "kw1:ל 0-", "WD1:ל ש"] {
            let is_one = has_known_word_prefix(feature) || is_known_word_feature(feature, true);
            assert!(!is_one, "{feature}");
        }
        // The marks of a unit, inside the part and next to the gap.
        for feature in ["KW2:ה\"ל 0-", "KW1:ב\" 0-", "KW2:'ון --"] {
            assert!(is_known_word_feature(feature, true), "{feature}");
            assert!(!is_known_word_feature(feature, false), "{feature}");
        }
        // No part, one of four characters or with a mark, no state, one, three,
        // or one that there is not.
        for feature in [
            "KW1: 0-",
            "KW1:abcd 0-",
            "KW1:a. 0-",
            "KW1:** 0-",
            "KW1:ל",
            "KW1:ל 0",
            "KW1:ל 0-0",
            "KW1:ל 04",
        ] {
            assert!(!is_known_word_feature(feature, true), "{feature}");
        }
    }

    #[test]
    fn test_known_words() {
        let long = "a".repeat(MAX_WORD);
        let too_long = "a".repeat(MAX_WORD + 1);
        let words: KnownWords = [
            "עיר",
            "ב",
            "עיר",
            " ",
            ".",
            "\"",
            "צה\"ל",
            "ג'ון",
            "פרופ'",
            "\"ב",
            "",
            &long,
            &too_long,
        ]
        .into_iter()
        .collect();
        assert_eq!(["עיר", "ב", "בית", "."].map(|word| words.count(word)), [2, 1, 0, 0]);
        // A mark, a space, a word with a mark at an end and one that is too long
        // are no part of a unit that is looked up.
        let listed: BTreeSet<&str> = words.words().collect();
        assert_eq!(listed, BTreeSet::from(["עיר", "ב", "צה\"ל", "ג'ון", long.as_str()]));
    }

    /// The scores of the gaps of a text by the strings of the features, each with
    /// a weight of its own, and by the table.
    fn scores(text: &str, words: &[String], added: &[&str]) -> (Vec<f64>, Vec<f64>) {
        let codes: Vec<u32> = text.chars().map(u32::from).collect();
        let chars = characters(text);
        let is_known = |part: &str| words.iter().any(|word| word == part) || added.contains(&part);
        let mut table = KnownWordWeights::new(words.iter().map(String::as_str), true);
        assert!(table.is_empty());
        let mut weights: FxHashMap<String, f64> = FxHashMap::default();
        let mut expected = vec![0.0; chars.len()];
        for_each_unit(&codes, &vec![0; codes.len()], true, |start, end| {
            for gap in start + 1..end {
                let (before, after) = (&chars[start..gap], &chars[gap..end]);
                let buf = &mut String::new();
                write_known_word_features(before, after, is_known, buf, &mut |feature| {
                    let new = f64::from(1u32 << (weights.len() % 20)) + weights.len() as f64;
                    let weight = *weights.entry(feature.to_string()).or_insert(new);
                    table.insert(feature, weight);
                    expected[gap] += weight;
                });
            }
        });
        assert!(!table.is_empty());
        table.insert("KW1:ab 0", 1000.0);
        table.insert("UW1:a", 1000.0);
        let dictionary = UserDictionary::from_words(added);
        let mut got = vec![0.0; chars.len()];
        let dictionary = (!added.is_empty()).then_some(&dictionary);
        // A buffer that was used for another text.
        let mut ends = vec![u64::MAX; 5];
        table.add_scores(&codes, &vec![0; codes.len()], dictionary, &mut ends, &mut got);
        (got, expected)
    }

    #[test]
    fn test_scores_are_those_of_the_strings() {
        let words = |list: &[&str]| -> Vec<String> { list.iter().map(|w| w.to_string()).collect() };
        // Words of the text, parts of them, and one that crosses two units.
        let text = "ולעיר, abcdefgh-ab ab1 e\u{0301}f x. ובבית בצה\"ל";
        let list = words(&[
            "עיר", "ל", "בית", "ab", "abcd", "efgh", "bcde", "gh", "ab ab1", "ef", "צה\"ל", "צה",
        ]);
        let (got, expected) = scores(text, &list, &[]);
        assert_eq!(got, expected);
        // `x` is a unit of one character, and has no gap.
        assert_eq!(expected.iter().filter(|&&s| s != 0.0).count(), 4 + 7 + 1 + 2 + 2 + 4 + 4);
        // The words of a user dictionary are known as well.
        let (with_added, expected) = scores(text, &list, &["לעיר", "bcd"]);
        assert_eq!(with_added, expected);
    }

    /// A unit of more characters than the longest word that can be known.
    #[test]
    fn test_scores_of_a_long_unit() {
        let unit: String = ('a'..='z').cycle().take(3 * MAX_WORD).collect();
        let longest = &unit[..MAX_WORD];
        for list in [vec![longest.to_string()], vec![longest[1..].to_string(), "cd".to_string()]] {
            let (got, expected) = scores(&unit, &list, &[]);
            assert_eq!(got, expected);
        }
        // A user word can be longer, and is not known then.
        let too_long = &unit[..=MAX_WORD];
        let words = [longest.to_string()];
        let (with, _) = scores(&unit, &words, &[too_long]);
        let (without, _) = scores(&unit, &words, &[]);
        assert_eq!(with, without);
    }
}
