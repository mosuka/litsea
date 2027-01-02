//! Lao, with the type codes of [`thai`](super::thai).

use super::char_class::{
    DIGIT_TYPE_ID, LATIN_TYPE_ID, PUNCT_TYPE_ID, other_script_type_id, punct_latin_digit,
};
use super::spec::LanguageSpec;
use super::thai::TYPE_CODES;
use crate::packed_model::TemplateSet;

/// The settings of Lao.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "lao",
    code: "lo",
    type_codes: TYPE_CODES,
    classify: lao_char_type_id,
    rewrite: None,
    space_type_id: Some(8),
    syllable_mark_type_id: None,
    // Words split inside runs of letters, so dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // Thai's groups. On the HVULao_NLP dev split (issue #388), with none of
    // the three groups the Word F1 was 8.47 points below `TW*` alone (standard
    // error 0.32), adding `QW*` to `TW*` raised it by 0.85 points (0.16), and
    // adding `WC*` to both was within one standard error (+0.09, 0.10).
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: true,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // In the training corpus, a space between two words is a token of its own
    // and a space inside a word (the raw text has some) is part of the word,
    // so both gaps of a space carry the same label. On the HVULao_NLP dev
    // split, deciding them together raised the Word F1 by 0.16 points
    // (standard error 0.03, issue #388).
    joint_spaces: true,
    separate_spaces: false,
    capitals_inside_words: true,
};

/// Character type classification for Lao, returning type ids.
///
/// Lao uses Thai's codes, with each Lao letter in the class of its Thai
/// counterpart (issue #388). On the HVULao_NLP dev split, the classes were
/// level with classifying every Lao character as "O" for the full model
/// (-0.10 points of Word F1, standard error 0.15), and 0.47 points higher
/// (standard error 0.18) with the model pruned to 50,000 features.
///
/// Type codes (ids per [`TYPE_CODES`], Thai's):
/// - "C" (4): Consonants (the assigned code points of U+0E81..=U+0EAE, and
///   U+0EDC..=U+0EDF: ໜ, ໝ and the two Khmu letters)
/// - "L" (5): Leading vowels (U+0EC0..=U+0EC4)
/// - "F" (6): Following vowels (U+0EB0, U+0EB2, U+0EB3, and the semivowel
///   sign nyo U+0EBD)
/// - "M" (7): Combining marks: above and below vowels, the Pali virama and
///   the semivowel sign lo (U+0EB1, U+0EB4..=U+0EBC), tone marks, the
///   cancellation mark, niggahita and yamakkan (U+0EC8..=U+0ECE)
/// - "W" (8): Horizontal whitespace (space, tab, NBSP), as in Thai
/// - "P" (1): Lao signs written apart from a syllable (U+0EAF ellipsis,
///   U+0EC6 ko la), ASCII punctuation and General Punctuation
///   (U+2010..=U+2027), and the shared punctuation of [`punct_latin_digit`]
/// - "N" (3): Lao digits (U+0ED0..=U+0ED9) and the shared digits
/// - "A" (2): Latin, via [`punct_latin_digit`], and the letters of other
///   scripts, via [`other_script_type_id`]
/// - "O" (0): Other (fallback), including the unassigned code points of the
///   Lao block
fn lao_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E81}'
        | '\u{0E82}'
        | '\u{0E84}'
        | '\u{0E86}'..='\u{0E8A}'
        | '\u{0E8C}'..='\u{0EA3}'
        | '\u{0EA5}'
        | '\u{0EA7}'..='\u{0EAE}'
        | '\u{0EDC}'..='\u{0EDF}' => 4, // "C"
        '\u{0EC0}'..='\u{0EC4}' => 5,                           // "L"
        '\u{0EB0}' | '\u{0EB2}' | '\u{0EB3}' | '\u{0EBD}' => 6, // "F"
        '\u{0EB1}' | '\u{0EB4}'..='\u{0EBC}' | '\u{0EC8}'..='\u{0ECE}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0ED0}'..='\u{0ED9}' => DIGIT_TYPE_ID,               // "N"
        // Lao signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0EAF}'
        | '\u{0EC6}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_lao_is_listed() {
        check_listed(Language::Lao, "lao", "lo");
    }

    #[test]
    fn test_lao_char_types() {
        let lang = Language::Lao;
        assert_eq!(lang.type_codes(), Language::Thai.type_codes()); // Thai's codes (#388)
        assert_eq!(lang.char_type('\u{0E81}'), "C"); // ກ, first consonant
        assert_eq!(lang.char_type('\u{0E9A}'), "C"); // ບ
        assert_eq!(lang.char_type('\u{0EAE}'), "C"); // ຮ, last consonant of the range
        assert_eq!(lang.char_type('\u{0E86}'), "C"); // Pali letter (Unicode 12)
        assert_eq!(lang.char_type('\u{0EDC}'), "C"); // ໜ (ho no)
        assert_eq!(lang.char_type('\u{0EDD}'), "C"); // ໝ (ho mo)
        assert_eq!(lang.char_type('\u{0EDF}'), "C"); // Khmu letter nyo
        assert_eq!(lang.char_type('\u{0EC0}'), "L"); // ເ, leading vowel
        assert_eq!(lang.char_type('\u{0EC4}'), "L"); // ໄ, last leading vowel
        assert_eq!(lang.char_type('\u{0EB0}'), "F"); // ະ, following vowel
        assert_eq!(lang.char_type('\u{0EB2}'), "F"); // າ
        assert_eq!(lang.char_type('\u{0EB3}'), "F"); // ຳ
        assert_eq!(lang.char_type('\u{0EBD}'), "F"); // ຽ (semivowel sign nyo)
        assert_eq!(lang.char_type('\u{0EB1}'), "M"); // mai kan (above vowel)
        assert_eq!(lang.char_type('\u{0EB4}'), "M"); // sign i (above vowel)
        assert_eq!(lang.char_type('\u{0EBA}'), "M"); // Pali virama
        assert_eq!(lang.char_type('\u{0EBC}'), "M"); // semivowel sign lo (below)
        assert_eq!(lang.char_type('\u{0EC8}'), "M"); // mai ek (tone mark)
        assert_eq!(lang.char_type('\u{0ECB}'), "M"); // mai catawa (tone mark)
        assert_eq!(lang.char_type('\u{0ECD}'), "M"); // niggahita
        assert_eq!(lang.char_type('\u{0ECE}'), "M"); // yamakkan
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{0ED0}'), "N"); // Lao digit zero
        assert_eq!(lang.char_type('\u{0ED9}'), "N"); // Lao digit nine
        assert_eq!(lang.char_type('5'), "N"); // ASCII digit via shared fallback
        assert_eq!(lang.char_type('\u{0EAF}'), "P"); // Lao ellipsis
        assert_eq!(lang.char_type('\u{0EC6}'), "P"); // ko la (repetition)
        assert_eq!(lang.char_type('.'), "P"); // ASCII punctuation
        assert_eq!(lang.char_type('@'), "P"); // '@' is "P", as for Thai
        assert_eq!(lang.char_type('\u{2010}'), "P"); // Hyphen, first of the widened range
        assert_eq!(lang.char_type('\u{2027}'), "P"); // Hyphenation point, last of the range
        assert_eq!(lang.char_type('\u{3002}'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('A'), "A"); // Latin via shared fallback
        // The unassigned code points of the Lao block are Other.
        for c in ['\u{0E80}', '\u{0E83}', '\u{0E85}', '\u{0E8B}', '\u{0EA4}', '\u{0EA6}'] {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        for c in ['\u{0EBE}', '\u{0EC5}', '\u{0EC7}', '\u{0ECF}', '\u{0EDA}', '\u{0EE0}'] {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        assert_eq!(lang.char_type('\u{0E01}'), "A"); // A letter of another script
        assert_eq!(lang.char_type('\u{5B57}'), "A"); // Another script
        for c in "СδשاकགĀéあ한\u{0301}".chars() {
            assert_eq!(lang.char_type(c), "A", "{c:?}");
        }
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }
}
