//! Classical Tibetan.

use super::char_class::{
    DIGIT_TYPE_ID, LATIN_TYPE_ID, OTHER_TYPE_ID, PUNCT_TYPE_ID, other_script_type_id,
    punct_latin_digit,
};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Classical Tibetan. The numbers are Word F1 on the works of
/// the corpus left out of the training data in turn (issue #416).
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "classical_tibetan",
    code: "xct",
    type_codes: &["O", "P", "A", "N", "C", "T", "W"],
    classify: classical_tibetan_char_type_id,
    rewrite: None,
    space_type_id: Some(6),
    syllable_mark_type_id: Some(5),
    // Words split inside syllables: in `བའི་` the case particle `འི་` is a
    // word of its own.
    user_words_at_unit_boundaries: false,
    // The other templates read three characters on each side of a gap, which
    // are two characters of the syllable before a tsheg. With `TW*` and `QW*`
    // alone the F1 was 90.0%; `SY1..SY3` raised it to 91.6% and, with
    // `SY4..SY7`, `TW*` reached 93.0%. On top of those, `QW*` and `WC*` made
    // no difference, and leaving out `TW*` lowered it by 0.35 points (standard
    // error 0.04).
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: true,
        sy_wide: true,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // A space follows a shad, so both of its gaps are boundaries: deciding
    // them together changed nothing.
    joint_spaces: false,
    // No word of the corpus has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

/// Character type classification for Classical Tibetan, returning type ids.
///
/// Classes for the consonants, the subjoined letters and the vowel signs made
/// no difference (within 0.05 points of Word F1, issue #416): all of them are
/// one class.
///
/// Type codes (ids per the table above):
/// - "C" (4): Letters, vowel signs, subjoined letters and the signs written on
///   a letter (U+0F00, U+0F35, U+0F37, U+0F39, U+0F40..=U+0F84,
///   U+0F86..=U+0FBC)
/// - "T" (5): The tsheg between syllables (U+0F0B) and its non-breaking form
///   (U+0F0C)
/// - "W" (6): Horizontal whitespace (space, tab, NBSP), as in English
/// - "P" (1): Tibetan marks written apart from a syllable: the shads and head
///   marks (U+0F01..=U+0F0A, U+0F0D..=U+0F14), the brackets
///   (U+0F3A..=U+0F3D), the paluta (U+0F85) and the marks
///   U+0FD0..=U+0FD4, U+0FD9 and U+0FDA; ASCII punctuation and General
///   Punctuation (U+2010..=U+2027), and the shared punctuation of
///   [`punct_latin_digit`]
/// - "N" (3): Tibetan digits (U+0F20..=U+0F33) and the shared digits
/// - "A" (2): Latin, via [`punct_latin_digit`], and the letters of other
///   scripts, via [`other_script_type_id`]
/// - "O" (0): Other (fallback), including the astrological and cantillation
///   signs
fn classical_tibetan_char_type_id(c: char) -> u8 {
    match c {
        '\u{0F00}'
        | '\u{0F35}'
        | '\u{0F37}'
        | '\u{0F39}'
        | '\u{0F40}'..='\u{0F84}'
        | '\u{0F86}'..='\u{0FBC}' => 4, // "C"
        '\u{0F0B}' | '\u{0F0C}' => 5,             // "T"
        ' ' | '\t' | '\u{00A0}' => 6,             // "W"
        '\u{0F20}'..='\u{0F33}' => DIGIT_TYPE_ID, // "N"
        '\u{0F01}'..='\u{0F0A}'
        | '\u{0F0D}'..='\u{0F14}'
        | '\u{0F3A}'..='\u{0F3D}'
        | '\u{0F85}'
        | '\u{0FD0}'..='\u{0FD4}'
        | '\u{0FD9}'
        | '\u{0FDA}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        // The astrological and cantillation signs, some of which are marks
        '\u{0F00}'..='\u{0FFF}' => OTHER_TYPE_ID,
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_classical_tibetan_is_listed() {
        check_listed(Language::ClassicalTibetan, "classical_tibetan", "xct");
    }

    #[test]
    fn test_classical_tibetan_char_types() {
        let lang = Language::ClassicalTibetan;
        let cases = [
            // The first and the last letter, vowel sign and subjoined letter
            // of each range, and the signs written on a letter.
            ("C", "\u{0F00}\u{0F35}\u{0F37}\u{0F39}\u{0F40}\u{0F6C}\u{0F71}\u{0F7C}\u{0F84}"),
            ("C", "\u{0F86}\u{0F90}\u{0FB1}\u{0FBC}"),
            ("T", "\u{0F0B}\u{0F0C}"),
            ("W", " \t\u{00A0}"),
            ("N", "\u{0F20}\u{0F33}5"),
            // Head marks, shads, brackets, the paluta, and other punctuation.
            ("P", "\u{0F01}\u{0F04}\u{0F0A}\u{0F0D}\u{0F11}\u{0F14}\u{0F3A}\u{0F3D}\u{0F85}"),
            ("P", "\u{0FD0}\u{0FD4}\u{0FD9}\u{0FDA}.@\u{2010}\u{2027}\u{3002}"),
            ("A", "Az\u{0E01}\u{5B57}"), // Latin and other scripts
            // Astrological signs, unassigned code points and a newline.
            (
                "O",
                "\u{0F15}\u{0F1F}\u{0F34}\u{0F3E}\u{0FBE}\u{0FBD}\u{0FCF}\u{0FD5}\u{0FDB}\n",
            ),
        ];
        let wrong: Vec<_> = cases
            .iter()
            .flat_map(|(code, chars)| chars.chars().map(move |c| (*code, c)))
            .filter(|&(code, c)| lang.char_type(c) != code)
            .collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
