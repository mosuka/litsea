//! Syllable units around a space, for languages whose spaces separate
//! syllables rather than words (Vietnamese, issue #333).
//!
//! The string-keyed attribute writer (feature extraction and the reference
//! scorer) finds the units of one gap with [`units_around_space`]; the
//! packed scorer finds the units of a whole sentence in one pass with
//! [`SentenceUnits`]. Both render the `SY*` feature strings through
//! [`write_syllable_features`] and [`push_unit_text`], so the two produce
//! the same strings by construction.
//!
//! Context indices follow the segmenter's layout: three sentinels, the real
//! characters at `3..n - 3`, three sentinels. Decision position `i` is the
//! gap before context index `i`, for `i` in `4..=n - 4`.

/// What a context index holds, as far as syllable units are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnitClass {
    /// A sentinel: the start or the end of the sentence.
    Edge,
    /// A character of the language's whitespace class ("W").
    Space,
    /// A letter, a digit or a combining mark: part of a syllable.
    Word,
    /// Any other character (punctuation, symbols): a unit of its own.
    Other,
}

/// Returns true for the characters a syllable is made of: letters, digits
/// and combining diacritical marks (U+0300..=U+036F), which follow a base
/// letter in decomposed input.
///
/// ASCII and the blocks of Vietnamese and Korean letters are answered
/// without `char::is_alphanumeric`, whose Unicode table search costs
/// hundreds of instructions for the latter (issue #357); every character of
/// these blocks is a letter, which `test_is_syllable_char_fast_paths`
/// checks.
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
        _ => c.is_alphanumeric(),
    }
}

/// Returns whether position `i` of a sentence, given as character codes, is
/// a unit boundary (issue #357): the start or the end of the sentence, or a
/// position whose two neighbors are not both syllable characters. A
/// position between two characters of one run of letters, digits and
/// combining marks is inside a unit.
///
/// # Arguments
/// * `codes` - The characters of the sentence as Unicode scalar values.
/// * `i` - The position, in `0..=codes.len()`: before character `i`.
pub(crate) fn is_unit_boundary(codes: &[u32], i: usize) -> bool {
    if i == 0 || i >= codes.len() {
        return true;
    }
    let syllable = |code: u32| char::from_u32(code).is_some_and(is_syllable_char);
    !(syllable(codes[i - 1]) && syllable(codes[i]))
}

/// A unit as a half-open range (of context indices, or of bytes of
/// [`SentenceUnits`]' text), or `None` past the start or the end of the
/// sentence.
pub(crate) type Unit = Option<(usize, usize)>;

/// The units around decision position `i` when `i` is a gap at the edge of
/// a run of spaces (the gap before its first space or after its last):
/// `[the unit before the run, the unit after it]`. Returns `None` for every
/// other gap.
///
/// A unit is a maximal run of [`UnitClass::Word`] characters or a single
/// [`UnitClass::Other`] character; spaces between units are skipped.
///
/// # Arguments
/// * `i` - The decision position (`4..=n - 4`).
/// * `class` - The class of each context index.
pub(crate) fn units_around_space(
    i: usize,
    class: impl Fn(usize) -> UnitClass,
) -> Option<[Unit; 2]> {
    let (left, right) = (class(i - 1), class(i));
    let at_edge = (left == UnitClass::Space) != (right == UnitClass::Space);
    if !at_edge {
        return None;
    }
    Some([unit_ending_before(i, &class), unit_starting_at(i, &class)])
}

/// The unit that ends before context index `end`, skipping spaces.
fn unit_ending_before(end: usize, class: &impl Fn(usize) -> UnitClass) -> Unit {
    let mut last = end.checked_sub(1)?;
    while class(last) == UnitClass::Space {
        last = last.checked_sub(1)?;
    }
    match class(last) {
        UnitClass::Edge => None,
        UnitClass::Other => Some((last, last + 1)),
        UnitClass::Word => {
            let mut start = last;
            while start > 0 && class(start - 1) == UnitClass::Word {
                start -= 1;
            }
            Some((start, last + 1))
        }
        UnitClass::Space => unreachable!("spaces were skipped"),
    }
}

/// The unit that starts at context index `start`, skipping spaces.
fn unit_starting_at(start: usize, class: &impl Fn(usize) -> UnitClass) -> Unit {
    let mut first = start;
    while class(first) == UnitClass::Space {
        first += 1;
    }
    match class(first) {
        UnitClass::Edge => None,
        UnitClass::Other => Some((first, first + 1)),
        UnitClass::Word => {
            let mut end = first + 1;
            while class(end) == UnitClass::Word {
                end += 1;
            }
            Some((first, end))
        }
        UnitClass::Space => unreachable!("spaces were skipped"),
    }
}

/// Prefixes of the syllable templates, in emission order. With `L1` the
/// unit before a run of spaces and `R1` the unit after it: `SY1` is `L1`,
/// `SY2` is `R1` and `SY3` is `L1 R1` (joined by one space, which no unit
/// contains).
pub(crate) const SYLLABLE_PREFIXES: [&str; 3] = ["SY1", "SY2", "SY3"];

/// Marker of a unit past the start of the sentence. Contains characters of
/// two classes, so no unit of text renders as it.
pub(crate) const START_MARKER: &str = "<s>";
/// Marker of a unit past the end of the sentence.
pub(crate) const END_MARKER: &str = "</s>";

/// Returns true when `feature` is a string of a syllable template: one of
/// [`SYLLABLE_PREFIXES`] followed by `':'`. Checks bytes only, as it runs
/// on every feature of every model when a model is loaded.
pub(crate) fn is_syllable_feature(feature: &str) -> bool {
    matches!(feature.as_bytes(), [b'S', b'Y', b'1'..=b'3', b':', ..])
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
/// * `units` - From [`units_around_space`], or unit ranges of another index
///   space that `push_unit` understands.
/// * `push_unit` - Appends the rendered text of a unit (through
///   [`push_unit_text`], or text it already rendered).
/// * `buf` - Scratch; cleared before each feature.
/// * `sink` - Receives each feature string.
pub(crate) fn write_syllable_features(
    units: &[Unit; 2],
    push_unit: &mut dyn FnMut(&mut String, usize, usize),
    buf: &mut String,
    sink: &mut dyn FnMut(&str),
) {
    let [left, right] = units;
    let mut push = |buf: &mut String, unit: &Unit, marker: &str| match *unit {
        None => buf.push_str(marker),
        Some((a, b)) => push_unit(buf, a, b),
    };
    let parts: [&[(&Unit, &str)]; 3] = [
        &[(left, START_MARKER)],
        &[(right, END_MARKER)],
        &[(left, START_MARKER), (right, END_MARKER)],
    ];
    for (prefix, members) in SYLLABLE_PREFIXES.iter().zip(parts) {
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

/// The syllable units of one sentence and the runs of spaces between them,
/// found in one pass, so the packed scorer renders each run's features
/// once instead of scanning for the units at every gap.
///
/// Gives the same units as [`units_around_space`]: a unit is a maximal run
/// of [`UnitClass::Word`] characters or a single [`UnitClass::Other`]
/// character, and the units around a run of spaces are the ones nearest to
/// it on either side.
#[derive(Debug, Default)]
pub(crate) struct SentenceUnits {
    /// The rendered unit texts ([`push_unit_text`]), laid end to end.
    text: String,
    /// Byte ranges of the units in `text`, in sentence order.
    units: Vec<(usize, usize)>,
    /// Runs of spaces: first and last context index, and the index in
    /// `units` of the first unit after the run.
    runs: Vec<(usize, usize, usize)>,
    /// Scratch for the feature strings.
    feature: String,
}

impl SentenceUnits {
    /// Finds the units and the runs of spaces of a sentence.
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
        self.runs.clear();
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
                self.runs.push((start, q - 1, self.units.len()));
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

    /// Renders the syllable features of every run of spaces once and passes
    /// each, with the decision positions it scores, to `f`: the gap before
    /// the run and the gap after it, those of them in `lo..=hi`.
    ///
    /// # Arguments
    /// * `lo`, `hi` - The decision positions of the sentence.
    /// * `f` - Receives the positions and each feature string.
    pub(crate) fn for_each_feature(
        &mut self,
        lo: usize,
        hi: usize,
        f: &mut dyn FnMut(&[usize], &str),
    ) {
        let Self {
            text,
            units,
            runs,
            feature,
        } = self;
        for &(a, b, k) in runs.iter() {
            let mut gaps = [0usize; 2];
            let mut m = 0;
            for g in [a, b + 1] {
                if (lo..=hi).contains(&g) {
                    gaps[m] = g;
                    m += 1;
                }
            }
            if m == 0 {
                continue;
            }
            let unit = |j: Option<usize>| j.and_then(|j| units.get(j)).copied();
            let around = [unit(k.checked_sub(1)), unit(Some(k))];
            write_syllable_features(
                &around,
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

    /// The class of context index `q`: a space is [`UnitClass::Space`],
    /// as in a language whose "W" class holds the space.
    fn class_of(chars: &[Option<char>], q: usize) -> UnitClass {
        match chars[q] {
            None => UnitClass::Edge,
            Some(' ') => UnitClass::Space,
            Some(c) if is_syllable_char(c) => UnitClass::Word,
            Some(_) => UnitClass::Other,
        }
    }

    /// The syllable features of decision position `i` of `text`, as the
    /// attribute writer renders them, or `None` if `i` is not at the edge of
    /// a run of spaces.
    fn features_at(text: &str, i: usize) -> Option<Vec<String>> {
        let (chars, _) = context(text);
        let units = units_around_space(i, |q| class_of(&chars, q))?;
        let mut out = Vec::new();
        let mut buf = String::new();
        write_syllable_features(
            &units,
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
        // answer as the general rule, for every Unicode scalar value.
        let differ: Vec<char> = (0..=u32::from(char::MAX))
            .filter_map(char::from_u32)
            .filter(|&c| {
                is_syllable_char(c)
                    != (c.is_alphanumeric() || ('\u{0300}'..='\u{036F}').contains(&c))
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
            (0..=codes.len()).filter(|&i| is_unit_boundary(&codes, i)).collect();
        assert_eq!(boundaries, vec![0, 2, 3, 4, 5, 8]);
        assert!(is_unit_boundary(&[], 0));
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
    fn test_sentence_units_match_units_around_space() {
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
        ] {
            let (chars, n) = context(text);
            let char_starts: Vec<usize> =
                text.char_indices().map(|(b, _)| b).chain(std::iter::once(text.len())).collect();
            let mut units = SentenceUnits::default();
            units.fill(
                n,
                |q| class_of(&chars, q),
                |buf, a, e| push_unit_text(buf, &text[char_starts[a - 3]..char_starts[e - 3]]),
            );
            let mut by_gap: Vec<Vec<String>> = vec![Vec::new(); n];
            units.for_each_feature(4, n - 4, &mut |gaps, f| {
                for &i in gaps {
                    by_gap[i].push(f.to_string());
                }
            });
            for (i, got) in by_gap.iter().enumerate().take(n - 3).skip(4) {
                let want = features_at(text, i).unwrap_or_default();
                assert_eq!(got, &want, "{text:?} at position {i}");
            }
        }
    }

    #[test]
    fn test_is_syllable_feature() {
        for f in ["SY1:hôm", "SY2:</s>", "SY3:<s> nay", "SY1:"] {
            assert!(is_syllable_feature(f), "{f}");
        }
        for f in ["SY1", "SY4:hôm", "SY0:a", "XSY1:a", "sy1:a", "UW1:S", ""] {
            assert!(!is_syllable_feature(f), "{f}");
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
