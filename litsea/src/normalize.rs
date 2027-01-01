//! Normalization of the input (issue #359) and of a training corpus (issue
//! #548).
//!
//! The bundled models were trained on NFC text, and the Vietnamese ones on
//! VTB, which puts the tone mark of a syllable ending in `oa`, `oe` or `uy`
//! on the first vowel (`hòa`). `Segmenter::segment_into` brings each
//! sentence to that form before scoring it, without rewriting the caller's
//! string:
//!
//! * While the characters are read, the language's type table gives each
//!   its type id and, in one more bit, whether it is stable
//!   ([`is_stable_bmp`]; `Language::char_type_entry`). A sentence made only
//!   of stable characters is NFC; any other goes through
//!   [`is_nfc_marked`], the NFC quick check.
//! * [`nfc_with_starts`] normalizes a sentence that is not NFC, run by run
//!   (a run starts at a character that nothing before it can combine with,
//!   [`starts_run`]), and gives every character of the result the byte
//!   offset in the input that a word range should use.
//! * A language with text that can be written in two ways has a [`Rewrite`],
//!   which works in place and changes no character count:
//!   [`move_vietnamese_tones`] moves the tone mark of the second vowel to the
//!   first, [`use_persian_letters`] replaces the Arabic letters that stand for
//!   Persian ones, [`use_ascii_quotes`] the other quotation marks in Hebrew
//!   and Turkish, and [`use_romanian_letters`] the letters with a cedilla in
//!   Romanian.
//!
//! [`normalize_words`] brings the words of a corpus to the same form, so that
//! training sees the characters that the segmenter scores.

mod stable;

use std::iter::once;

use unicode_normalization::char::{canonical_combining_class, compose, decompose_canonical};
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

use crate::syllable::is_syllable_char;

use stable::STABLE;

/// Returns whether a character is stable under NFC: NFC_QC=Yes with
/// canonical combining class 0. Normalization never moves, removes or
/// combines across such a character, so the NFC form of a sentence is the
/// NFC form of its runs, each starting at a stable character.
///
/// # Arguments
/// * `c` - The character.
///
/// # Returns
/// `true` if `c` is NFC_QC=Yes with canonical combining class 0.
#[inline]
pub(crate) fn is_stable(c: char) -> bool {
    is_stable_bmp(c)
        || (u32::from(c) > 0xFFFF
            && canonical_combining_class(c) == 0
            && is_nfc_quick(once(c)) == IsNormalized::Yes)
}

/// [`is_stable`] for the BMP only, from the table alone: one load and a
/// shift, for the loop that reads every character of a sentence.
///
/// # Arguments
/// * `c` - The character.
///
/// # Returns
/// `true` if `c` is in the BMP and stable; `false` for every character
/// outside the BMP.
#[inline]
pub(crate) fn is_stable_bmp(c: char) -> bool {
    let u = u32::from(c);
    STABLE.get((u >> 6) as usize).is_some_and(|word| (word >> (u & 63)) & 1 == 1)
}

/// Returns the canonical combining class of the Thai vowel and tone marks
/// that have one (NFC_QC=Yes): the marks of Thai text, answered without a
/// lookup in `unicode-normalization`.
///
/// # Arguments
/// * `c` - The character.
///
/// # Returns
/// The class of U+0E38..U+0E3A and U+0E48..U+0E4B, `None` for any other
/// character.
#[inline]
fn thai_mark_class(c: char) -> Option<u8> {
    match c {
        '\u{0E38}' | '\u{0E39}' => Some(103),
        '\u{0E3A}' => Some(9),
        '\u{0E48}'..='\u{0E4B}' => Some(107),
        _ => None,
    }
}

/// Returns whether a run of [`nfc_with_starts`] starts at a character: it is
/// stable, or its canonical decomposition starts with a stable character.
///
/// The second kind are characters NFC always replaces, such as the Tibetan
/// letter U+0F57 (U+0F56 U+0FB7, issue #416) and the CJK compatibility
/// ideographs: nothing before one combines with it, so they need not share
/// a run, whose later characters would lose their own offsets.
///
/// # Arguments
/// * `c` - The character.
///
/// # Returns
/// `true` if normalization never moves, removes or combines across the gap
/// before `c`.
fn starts_run(c: char) -> bool {
    let mut first = None;
    is_stable(c) || {
        decompose_canonical(c, |d| {
            first.get_or_insert(d);
        });
        first.is_some_and(is_stable)
    }
}

/// The NFC quick check of `unicode-normalization`, with the table and the
/// Thai marks answered first.
///
/// A sentence passes when every character is NFC_QC=Yes and the combining
/// classes of consecutive marks do not decrease. A character that is
/// NFC_QC=Maybe fails it although the sentence may already be NFC;
/// [`nfc_with_starts`] then finds nothing to change.
///
/// # Arguments
/// * `text` - The sentence.
///
/// # Returns
/// `true` if `text` is known to be NFC.
pub(crate) fn is_nfc(text: &str) -> bool {
    is_nfc_marked(text.chars().map(|c| (c, is_stable_bmp(c))))
}

/// [`is_nfc`] over characters whose stability the caller already knows:
/// `Segmenter::packed_context_into` has the decoded characters and their
/// table bits, and passes them instead of the text.
///
/// # Arguments
/// * `chars` - Each character of the sentence, with `true` if it is in the
///   BMP and stable ([`is_stable_bmp`]).
///
/// # Returns
/// `true` if the sentence is known to be NFC.
pub(crate) fn is_nfc_marked(chars: impl Iterator<Item = (char, bool)>) -> bool {
    let mut last_class = 0u8;
    for (c, stable) in chars {
        let class = if stable {
            0
        } else if let Some(class) = thai_mark_class(c) {
            class
        } else {
            if is_nfc_quick(once(c)) != IsNormalized::Yes {
                return false;
            }
            canonical_combining_class(c)
        };
        if class != 0 && last_class > class {
            return false;
        }
        last_class = class;
    }
    true
}

/// Normalizes a sentence to NFC, run by run, and reports each character of
/// the result with the byte offset in `text` that a word range starting at
/// it should use.
///
/// A run whose NFC form equals the run keeps the offsets of its own
/// characters. In a run that changes, the first character of the result
/// gets the run's start and the others the run's end: a word boundary that
/// falls inside the run moves to its end (the word holding the run's first
/// character keeps the whole run), and a word made only of the run's later
/// characters spans no bytes.
///
/// # Arguments
/// * `text` - The sentence.
/// * `push` - Called with every character of the NFC form, in order, and
///   its byte offset in `text`.
///
/// # Returns
/// `true` if the NFC form differs from `text`.
pub(crate) fn nfc_with_starts(text: &str, mut push: impl FnMut(char, usize)) -> bool {
    let mut changed = false;
    let mut normalized: Vec<char> = Vec::new();
    let mut flush = |start: usize, end: usize, push: &mut dyn FnMut(char, usize)| {
        let run = &text[start..end];
        normalized.clear();
        normalized.extend(run.nfc());
        if normalized.iter().copied().eq(run.chars()) {
            for (i, ch) in run.char_indices() {
                push(ch, start + i);
            }
        } else {
            changed = true;
            for (k, &ch) in normalized.iter().enumerate() {
                push(ch, if k == 0 { start } else { end });
            }
        }
    };
    let mut run_start = 0;
    for (i, ch) in text.char_indices() {
        if i > run_start && starts_run(ch) {
            flush(run_start, i, &mut push);
            run_start = i;
        }
    }
    if run_start < text.len() {
        flush(run_start, text.len(), &mut push);
    }
    changed
}

/// Brings the words of a sentence to the form in which the segmenter reads the
/// sentence: in NFC, and then rewritten for the language.
///
/// The sentence is normalized as a whole, as the segmenter does it, and not
/// word by word: a character can combine with the word before, and a rewriting
/// can depend on the character after. A word keeps its own characters unless
/// the next ones combine with them; then it ends after those.
///
/// # Arguments
/// * `words` - The words of the sentence, in order.
/// * `rewrite` - The rewriting of the language, if it has one.
///
/// # Returns
/// The words in that form; one whose characters all went to the word before is
/// empty. `None` if the sentence has the form already.
pub(crate) fn normalize_words(words: &[&str], rewrite: Option<Rewrite>) -> Option<Vec<String>> {
    let text = words.concat();
    if rewrite.is_none() && is_nfc(&text) {
        return None;
    }
    let mut codes: Vec<u32> = Vec::with_capacity(text.len());
    let mut starts: Vec<usize> = Vec::with_capacity(text.len() + 1);
    let mut changed = nfc_with_starts(&text, |ch, start| {
        codes.push(u32::from(ch));
        starts.push(start);
    });
    starts.push(text.len());
    changed |= rewrite.is_some_and(|rewrite| rewrite(&mut codes));
    if !changed {
        return None;
    }
    let (mut first, mut end) = (0, 0);
    let words = words.iter().map(|word| {
        end += word.len();
        let next = char_index(&text, &starts, end);
        let chars = codes[first..next].iter().filter_map(|&code| char::from_u32(code));
        first = next;
        chars.collect()
    });
    Some(words.collect())
}

/// Returns how many characters of the NFC form of a text come from the part
/// before a boundary. If characters combine across the boundary, it moves to the
/// first place after it where none do.
///
/// # Arguments
/// * `text` - The text.
/// * `starts` - The offsets that [`nfc_with_starts`] gives for the characters,
///   and the length of the text.
/// * `boundary` - The offset of the boundary in the text.
///
/// # Returns
/// The index of the first character after the boundary in the NFC form.
fn char_index(text: &str, starts: &[usize], boundary: usize) -> usize {
    let after = starts.partition_point(|&start| start < boundary);
    if starts[after] == boundary {
        // The marks left in a run that changed have the offset of the next run
        // too, and come before it.
        return starts.partition_point(|&start| start <= boundary) - 1;
    }
    // Inside a run that changed: its first character has its offset, and the
    // next one that of its end.
    let run = &text[starts[after - 1]..starts[after]];
    let apart = |&place: &usize| {
        let (left, right) = run.split_at(place);
        left.nfc().chain(right.nfc()).eq(run.nfc())
    };
    let mut places = (boundary - starts[after - 1]..).filter(|&place| run.is_char_boundary(place));
    let place = places.find(apart).unwrap_or(run.len());
    after - 1 + run[..place].nfc().count()
}

/// Rewrites the characters of a sentence or of a word, given in NFC as Unicode
/// scalar values, in place, and returns whether any changed.
pub(crate) type Rewrite = fn(&mut [u32]) -> bool;

/// Replaces the Arabic letters that some keyboards and older encodings give
/// for Persian ones: yeh (`ي`) and alef maksura (`ى`) by the Persian yeh
/// (`ی`), and kaf (`ك`) by the Persian kaf (`ک`). UD Persian-PerDT has only the
/// Persian ones (issue #463).
///
/// # Arguments
/// * `codes` - The characters, in NFC, as Unicode scalar values; rewritten in
///   place.
///
/// # Returns
/// `true` if any character changed.
pub(crate) fn use_persian_letters(codes: &mut [u32]) -> bool {
    let mut changed = false;
    for code in codes {
        let letter = match *code {
            0x0649 | 0x064A => 0x06CC,
            0x0643 => 0x06A9,
            other => other,
        };
        changed |= letter != *code;
        *code = letter;
    }
    changed
}

/// Replaces the characters that Hebrew text can have for the ASCII quotation
/// mark and apostrophe, which stand inside words too (`צה"ל`, `ג'ון`): the
/// gershayim `״` and the double quotation marks `“”„‟` by `"`, the geresh `׳`
/// and the single ones `‘’‚‛` by `'`. The UD Hebrew treebanks have the ASCII
/// ones nearly everywhere (issue #442). So do the UD Turkish ones, whose
/// apostrophe stands before the ending of a name (`Ankara'da`, issue #476).
///
/// # Arguments
/// * `codes` - The characters, in NFC, as Unicode scalar values; rewritten in
///   place.
///
/// # Returns
/// `true` if any character changed.
pub(crate) fn use_ascii_quotes(codes: &mut [u32]) -> bool {
    let mut changed = false;
    for code in codes {
        let mark = match *code {
            0x05F4 | 0x201C..=0x201F => u32::from('"'),
            0x05F3 | 0x2018..=0x201B => u32::from('\''),
            other => other,
        };
        changed |= mark != *code;
        *code = mark;
    }
    changed
}

/// Replaces the characters that Romanian text can have for those of its
/// standard: `ş` and `ţ` with a cedilla by `ș` and `ț` with a comma below, and
/// the hyphen U+2010 and the no-break hyphen U+2011 by `-`, which joins a word
/// to the next one (`s-a`). UD Romanian-RRT and -SiMoNERo have no such hyphen,
/// and one letter with a cedilla to 35,933 with a comma below (issue #466).
///
/// # Arguments
/// * `codes` - The characters, in NFC, as Unicode scalar values; rewritten in
///   place.
///
/// # Returns
/// `true` if any character changed.
pub(crate) fn use_romanian_letters(codes: &mut [u32]) -> bool {
    let mut changed = false;
    for code in codes {
        let letter = match *code {
            0x015E => 0x0218,
            0x015F => 0x0219,
            0x0162 => 0x021A,
            0x0163 => 0x021B,
            0x2010 | 0x2011 => u32::from('-'),
            other => other,
        };
        changed |= letter != *code;
        *code = letter;
    }
    changed
}

/// The five Vietnamese tone marks as combining characters: grave, acute,
/// tilde, hook above and dot below.
const TONE_MARKS: [char; 5] = ['\u{0300}', '\u{0301}', '\u{0303}', '\u{0309}', '\u{0323}'];

/// Moves the tone mark of an open syllable ending in `oa`, `oe` or `uy`
/// from the second vowel to the first (`hoà` to `hòa`, `khoẻ` to `khỏe`,
/// `thuỷ` to `thủy`), the placement of VTB.
///
/// A syllable is open when the vowel pair ends it: the next character is
/// not a letter, digit or combining mark. `uy` after `q` is left alone (the
/// `u` belongs to the consonant: `quý`). Only a pair whose first vowel is a
/// plain `o`/`u` and whose second carries exactly a tone mark is changed,
/// in either case (`Hoà`, `HOÀ`).
///
/// # Arguments
/// * `codes` - The characters of a sentence, in NFC, as Unicode scalar
///   values; rewritten in place.
///
/// # Returns
/// `true` if any character changed.
pub(crate) fn move_vietnamese_tones(codes: &mut [u32]) -> bool {
    let mut changed = false;
    for i in 1..codes.len() {
        let first = codes[i - 1];
        // `| 0x20` maps exactly `O`/`o` to 0x6F and `U`/`u` to 0x75: one
        // test rejects almost every position.
        let o_pair = first | 0x20 == 0x6F;
        if !o_pair && first | 0x20 != 0x75 {
            continue;
        }
        let u_pair = !o_pair;
        if codes[i] < 0x80 {
            continue;
        }
        let Some(second) = char::from_u32(codes[i]) else {
            continue;
        };
        if codes.get(i + 1).and_then(|&c| char::from_u32(c)).is_some_and(is_syllable_char) {
            continue;
        }
        let mut parts = [None; 3];
        let mut count = 0;
        decompose_canonical(second, |c| {
            if count < parts.len() {
                parts[count] = Some(c);
            }
            count += 1;
        });
        let (Some(base), Some(tone), 2) = (parts[0], parts[1], count) else {
            continue;
        };
        if !TONE_MARKS.contains(&tone) {
            continue;
        }
        let pair_fits = match base.to_ascii_lowercase() {
            'a' | 'e' => o_pair,
            'y' => u_pair && (i < 2 || !matches!(codes[i - 2], 0x71 | 0x51)),
            _ => false,
        };
        if !pair_fits {
            continue;
        }
        let Some(toned) = char::from_u32(first).and_then(|o| compose(o, tone)) else {
            continue;
        };
        codes[i - 1] = u32::from(toned);
        codes[i] = u32::from(base);
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `c` is stable, asked of the crate alone.
    fn stable_by_crate(c: char) -> bool {
        canonical_combining_class(c) == 0 && is_nfc_quick(once(c)) == IsNormalized::Yes
    }

    #[test]
    fn test_stable_table_matches_the_crate() {
        let mut table = [0u64; 1024];
        for u in 0..=0xFFFFu32 {
            if char::from_u32(u).is_some_and(stable_by_crate) {
                table[(u >> 6) as usize] |= 1 << (u & 63);
            }
        }
        if table != STABLE {
            let rows: Vec<String> = table
                .chunks(4)
                .map(|chunk| {
                    let words: Vec<String> = chunk.iter().map(|w| format!("0x{w:016x}")).collect();
                    format!("    {},", words.join(", "))
                })
                .collect();
            panic!(
                "STABLE differs from unicode-normalization; replace the table in \
                 normalize/stable.rs with:\n{}",
                rows.join("\n")
            );
        }
    }

    #[test]
    fn test_is_stable_outside_the_bmp() {
        // A CJK Extension B ideograph and an emoji are stable; a musical
        // symbol with a canonical decomposition (NFC_QC=No) is not.
        for (c, expected) in [('\u{20000}', true), ('\u{1F600}', true), ('\u{1D15E}', false)] {
            assert_eq!(is_stable(c), expected, "U+{:04X}", u32::from(c));
            assert_eq!(stable_by_crate(c), expected, "U+{:04X}", u32::from(c));
        }
    }

    /// The line check of `Segmenter::packed_context_into`: the table first,
    /// [`is_nfc`] for a line it does not settle.
    fn check(text: &str) -> bool {
        text.chars().all(is_stable_bmp) || is_nfc(text)
    }

    #[test]
    fn test_thai_mark_class_matches_the_crate() {
        for u in 0..=0x10FFFFu32 {
            let Some(c) = char::from_u32(u) else { continue };
            if let Some(class) = thai_mark_class(c) {
                assert_eq!(class, canonical_combining_class(c), "U+{u:04X}");
                assert_ne!(class, 0, "U+{u:04X}");
                assert_eq!(is_nfc_quick(once(c)), IsNormalized::Yes, "U+{u:04X}");
            }
        }
    }

    #[test]
    fn test_nfc_check_agrees_with_the_crate() {
        let samples = [
            "",
            "plain ASCII",
            "Hai nước ký hiệp định hòa bình",
            "Hai nu\u{031B}\u{0301}o\u{031B}c",
            "안녕하세요",
            "\u{1100}\u{1161}\u{11A8}",
            "かが",
            "か\u{3099}",
            "ภาษาไทย ที่",
            "\u{0E01}\u{0E48}\u{0E38}",
            "a\u{0301}\u{0323}",
            "a\u{0323}\u{0301}",
            "\u{212B}",
            "😀 𠀀",
        ];
        for text in samples {
            let crate_says = is_nfc_quick(text.chars()) == IsNormalized::Yes;
            assert_eq!(check(text), crate_says, "{text:?}");
        }
        // Thai: a tone mark (class 107) after a vowel mark below (class
        // 103) is in order; the reverse is not NFC.
        assert!(check("\u{0E01}\u{0E38}\u{0E48}"));
        assert!(!check("\u{0E01}\u{0E48}\u{0E38}"));
    }

    /// Runs [`nfc_with_starts`] and returns the result as a string, the
    /// offsets and whether it changed.
    fn nfc(text: &str) -> (String, Vec<usize>, bool) {
        let mut out = String::new();
        let mut starts = Vec::new();
        let changed = nfc_with_starts(text, |c, start| {
            out.push(c);
            starts.push(start);
        });
        (out, starts, changed)
    }

    #[test]
    fn test_use_persian_letters() {
        let rewritten = |text: &str| {
            let mut codes: Vec<u32> = text.chars().map(u32::from).collect();
            let changed = use_persian_letters(&mut codes);
            let text: String = codes.into_iter().filter_map(char::from_u32).collect();
            (text, changed)
        };
        // Kaf, yeh and alef maksura, alone and in a word; the rest stays, the
        // letters with a hamza and teh marbuta included.
        for (text, expected) in [
            ("\u{0643}", "\u{06A9}"),
            ("\u{064A}", "\u{06CC}"),
            ("\u{0649}", "\u{06CC}"),
            ("\u{0643}تاب\u{064A}", "\u{06A9}تاب\u{06CC}"),
        ] {
            assert_eq!(rewritten(text), (expected.to_string(), true), "{text:?}");
        }
        for text in ["", "\u{06A9}تاب\u{06CC}", "\u{0626}\u{06C0}\u{0629}", "abc ۱۲"] {
            assert_eq!(rewritten(text), (text.to_string(), false), "{text:?}");
        }
    }

    #[test]
    fn test_use_romanian_letters() {
        let rewritten = |text: &str| {
            let mut codes: Vec<u32> = text.chars().map(u32::from).collect();
            let changed = use_romanian_letters(&mut codes);
            let text: String = codes.into_iter().filter_map(char::from_u32).collect();
            (text, changed)
        };
        for (text, expected) in [
            ("\u{015E}", "\u{0218}"),
            ("\u{015F}", "\u{0219}"),
            ("\u{0162}", "\u{021A}"),
            ("\u{0163}", "\u{021B}"),
            ("s\u{2010}a", "s-a"),
            ("s\u{2011}a", "s-a"),
            ("ora\u{015F}ul \u{0162}\u{0103}rii", "ora\u{0219}ul \u{021A}\u{0103}rii"),
        ] {
            assert_eq!(rewritten(text), (expected.to_string(), true), "{text:?}");
        }
        // The letters of the standard, the dashes, and the neighbors of the
        // replaced characters in Unicode stay.
        for text in ["", "\u{0219}i \u{021B}ar\u{0103}", "s-a", "1\u{2013}2 \u{2014} \u{2012}"] {
            assert_eq!(rewritten(text), (text.to_string(), false), "{text:?}");
        }
        let neighbors = "\u{015D}\u{0160}\u{0161}\u{0164}\u{200F}";
        assert_eq!(rewritten(neighbors), (neighbors.to_string(), false));
    }

    #[test]
    fn test_use_ascii_quotes() {
        let rewritten = |text: &str| {
            let mut codes: Vec<u32> = text.chars().map(u32::from).collect();
            let changed = use_ascii_quotes(&mut codes);
            let text: String = codes.into_iter().filter_map(char::from_u32).collect();
            (text, changed)
        };
        for (text, expected) in [
            ("צה\u{05F4}ל", "צה\"ל"),
            ("ג\u{05F3}ון", "ג'ון"),
            ("\u{201C}\u{201D}\u{201E}\u{201F}", "\"\"\"\""),
            ("\u{2018}\u{2019}\u{201A}\u{201B}", "''''"),
        ] {
            assert_eq!(rewritten(text), (expected.to_string(), true), "{text:?}");
        }
        // The guillemets, the primes, the maqaf and the ASCII marks stay, and so
        // do the neighbors of the replaced ones in Unicode.
        for text in ["", "צה\"ל ג'ון", "«א» 5\u{2032}", "בית־ספר", "\u{05F2}\u{2017}\u{2020}"]
        {
            assert_eq!(rewritten(text), (text.to_string(), false), "{text:?}");
        }
    }

    #[test]
    fn test_nfc_with_starts_equals_nfc_of_the_whole_text() {
        let samples = [
            "Hai nu\u{031B}\u{0301}o\u{031B}c ky\u{0301} hie\u{0323}\u{0302}p",
            "\u{1100}\u{1161}\u{11A8}\u{1100}\u{1161}",
            "\u{AC00}\u{11A8}",
            "か\u{3099}き\u{3099}",
            "\u{0301}leading mark",
            "a\u{0323}\u{0301}b",
            "\u{212B}ngstr\u{00F6}m",
            "\u{0E01}\u{0E48}\u{0E38}",
            "already NFC: hòa bình",
            "ང་\u{0F57}་\u{0F52}\u{0F62}\u{0FA8}\u{0F73}\u{0F43}",
            "漢\u{FA47}\u{FA47}字",
        ];
        for text in samples {
            let (out, starts, changed) = nfc(text);
            let expected: String = text.nfc().collect();
            assert_eq!(out, expected, "{text:?}");
            assert_eq!(changed, expected != text, "{text:?}");
            assert_eq!(starts.len(), out.chars().count(), "{text:?}");
            assert!(starts.windows(2).all(|w| w[0] <= w[1]), "{text:?}: {starts:?}");
            assert!(starts.iter().all(|&s| text.is_char_boundary(s)), "{text:?}");
        }
    }

    #[test]
    fn test_nfc_with_starts_offsets() {
        // `e` + U+0301 composes into one character starting at the run's
        // start; the plain characters keep their own offsets.
        let (out, starts, changed) = nfc("ae\u{0301}b");
        assert_eq!(out, "aéb");
        assert_eq!(starts, vec![0, 1, 4]);
        assert!(changed);

        // a + dot below + acute: NFC composes `ạ` and keeps the acute as a
        // mark; the mark gets the run's end.
        let (out, starts, _) = nfc("xa\u{0301}\u{0323}y");
        assert_eq!(out, "x\u{1EA1}\u{0301}y");
        assert_eq!(starts, vec![0, 1, 6, 6]);

        // #416: a character NFC replaces starts a run of its own when nothing
        // before it combines with it, and keeps its offset: a Tibetan letter
        // that decomposes into two, and a CJK compatibility ideograph.
        let (out, starts, _) = nfc("་\u{0F57}་");
        assert_eq!(out, "་\u{0F56}\u{0FB7}་");
        assert_eq!(starts, vec![0, 3, 6, 6]);
        let (out, starts, _) = nfc("字\u{FA47}字");
        assert_eq!(out, "字\u{6F22}字");
        assert_eq!(starts, vec![0, 3, 6]);

        // An NFC text keeps every offset.
        let (out, starts, changed) = nfc("hòa");
        assert_eq!(out, "hòa");
        assert_eq!(starts, vec![0, 1, 3]);
        assert!(!changed);
    }

    #[test]
    fn test_normalize_words() {
        let tones: Option<Rewrite> = Some(move_vietnamese_tones);
        type Words<'a> = &'a [&'a str];
        let cases: [(Words, Option<Rewrite>, Option<Words>); 19] = [
            // Each word keeps its characters, in NFC.
            (&["e\u{301}te\u{301}", " ", "x"], None, Some(&["été", " ", "x"])),
            (&["་\u{F57}", "་"], None, Some(&["་\u{F56}\u{FB7}", "་"])),
            // A character that combines with the word before belongs to it.
            (&["\u{AC00}", "\u{11A8}다"], None, Some(&["각", "다"])),
            (&["e", "\u{301}", "x"], None, Some(&["é", "", "x"])),
            (&["x", "e", "\u{301}"], None, Some(&["x", "é", ""])),
            // So does a mark that NFC leaves on its own, but changes the
            // place of; the word after starts with its own character.
            (&["a\u{301}", "\u{323}y"], None, Some(&["\u{1EA1}\u{301}", "y"])),
            (&["a\u{301}\u{323}", "y"], None, Some(&["\u{1EA1}\u{301}", "y"])),
            (&["a\u{301}", "\u{323}"], None, Some(&["\u{1EA1}\u{301}", ""])),
            // Only what combines moves: not a mark after the combined
            // character, nor marks that only change their order.
            (&["e", "\u{301}", "\u{301}"], None, Some(&["é", "", "\u{301}"])),
            (&["e", "\u{301}\u{301}x"], None, Some(&["é", "\u{301}x"])),
            (&["q", "\u{301}\u{323}"], None, Some(&["q", "\u{323}\u{301}"])),
            (&["q", "\u{301}", "\u{323}"], None, Some(&["q", "\u{323}\u{301}", ""])),
            (&[" ", "\u{651}\u{64E}", " "], None, Some(&[" ", "\u{64E}\u{651}", " "])),
            (&["q", "\u{301}e\u{301}"], None, Some(&["q", "\u{301}é"])),
            (&["q", "\u{301}"], None, None),
            // The rewriting sees the sentence too: here `á` ends its syllable
            // only if the next word does not follow at once.
            (&["hoá", " ", "học"], tones, Some(&["hóa", " ", "học"])),
            (&["hoá", "học"], tones, None),
            (&["hoa\u{301}", " ", "học"], tones, Some(&["hóa", " ", "học"])),
            (&["hoa\u{301}", " ", "học"], None, Some(&["hoá", " ", "học"])),
        ];
        let mut failures = Vec::new();
        for (words, rewrite, expected) in cases {
            let got = normalize_words(words, rewrite);
            if got != expected.map(|words| words.iter().map(ToString::to_string).collect()) {
                failures.push(format!("{words:?}: {got:?}, expected {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_starts_run_never_splits_a_combination() {
        // Every character that starts a run without being stable, after
        // characters a composition could start with: NFC of the pair is the
        // two forms side by side.
        let mut seen = 0;
        for c in (0..=0x10FFFFu32).filter_map(char::from_u32) {
            if is_stable(c) || !starts_run(c) {
                continue;
            }
            seen += 1;
            let alone: String = once(c).nfc().collect();
            for before in ['a', 'か', '\u{1100}', '\u{AC00}', '\u{0F40}', '\u{0301}', '\u{0F71}'] {
                let pair: String = [before, c].into_iter().nfc().collect();
                let first: String = once(before).nfc().collect();
                assert_eq!(pair, first + &alone, "U+{:04X} after {before:?}", u32::from(c));
            }
        }
        // The six Tibetan letters and the compatibility ideographs are there.
        assert!(seen > 1000, "{seen}");
        for c in "\u{0F43}\u{0F4D}\u{0F52}\u{0F57}\u{0F5C}\u{0F69}\u{FA47}".chars() {
            assert!(!is_stable(c) && starts_run(c), "U+{:04X}", u32::from(c));
        }
        // A mark that combines with the character before it does not.
        for c in "\u{3099}\u{0301}\u{0F73}\u{1161}".chars() {
            assert!(!starts_run(c), "U+{:04X}", u32::from(c));
        }
    }

    #[test]
    fn test_nfc_with_starts_on_bundled_corpora() {
        // Every line of the bench corpora, in NFD, normalizes back to the
        // line; run by run equals the whole line at once.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../resources");
        let files = ["wagahaiwa_nekodearu.txt", "mujeong.txt", "viet_nam_phong_tuc.txt"];
        for file in files {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            for line in text.lines().take(300) {
                let nfd: String = line.nfd().collect();
                let (out, _, _) = nfc(&nfd);
                assert_eq!(out, line, "{file}: {line}");
            }
        }
    }

    /// Applies [`move_vietnamese_tones`] to `text`.
    fn tones(text: &str) -> String {
        let mut codes: Vec<u32> = text.chars().map(u32::from).collect();
        move_vietnamese_tones(&mut codes);
        codes.into_iter().filter_map(char::from_u32).collect()
    }

    #[test]
    fn test_move_vietnamese_tones() {
        let cases = [
            ("hoà bình", "hòa bình"),
            ("khoẻ", "khỏe"),
            ("thuỷ", "thủy"),
            ("Hoà", "Hòa"),
            ("HOÀ", "HÒA"),
            ("uỷ ban", "ủy ban"),
            ("hoạ, hoá.", "họa, hóa."),
            ("kỳ thuỷ", "kỳ thủy"),
            // Unchanged: after q, closed syllables, the VTB placement, no
            // tone, and pairs that are not oa/oe/uy.
            ("quý quỳ", "quý quỳ"),
            ("hoàng thuyền", "hoàng thuyền"),
            ("hòa khỏe thủy", "hòa khỏe thủy"),
            ("hoa khoe thuy", "hoa khoe thuy"),
            ("muà ià", "muà ià"),
            ("hoă", "hoă"),
        ];
        let mut failures = Vec::new();
        for (input, expected) in cases {
            let got = tones(input);
            if got != expected {
                failures.push(format!("{input:?}: got {got:?}, expected {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_move_vietnamese_tones_reports_changes() {
        let mut codes: Vec<u32> = "hòa".chars().map(u32::from).collect();
        assert!(!move_vietnamese_tones(&mut codes));
        let mut codes: Vec<u32> = "hoà".chars().map(u32::from).collect();
        assert!(move_vietnamese_tones(&mut codes));
        assert_eq!(codes.len(), 3);
    }
}
