//! The character types of the languages written in the Devanagari script,
//! first Hindi (issue #539). They are those of [`latin`](super::latin), with
//! the letters, digits and marks of the script in the classes of the Latin
//! ones.

use super::char_class::{DIGIT_TYPE_ID, LATIN_TYPE_ID, PUNCT_TYPE_ID};
use super::latin::latin_char_type_id;

/// Character type classification for the Devanagari script, returning ids of
/// English's [`TYPE_CODES`](super::english::TYPE_CODES).
///
/// - The letters, the vowel signs and the other signs on letters are "A" (2).
///   So are the zero-width joiner and non-joiner, which only change how the
///   letters around them look. With the type that they have in the Latin
///   script ("O"), a model cut up to 69% of the words that have one (issue
///   #539).
/// - The digits `०` to `९` are "N" (3), as `0` to `9` are.
/// - The danda `।`, the double danda `॥` and the abbreviation sign `॰` are "P"
///   (1).
///
/// Everything else is classified by [`latin_char_type_id`].
pub(super) fn devanagari_char_type_id(c: char) -> u8 {
    match c {
        '\u{0966}'..='\u{096F}' => DIGIT_TYPE_ID,
        '\u{0964}' | '\u{0965}' | '\u{0970}' => PUNCT_TYPE_ID,
        '\u{0900}'..='\u{097F}' | '\u{200C}' | '\u{200D}' => LATIN_TYPE_ID,
        _ => latin_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::english::TYPE_CODES;
    use crate::syllable::is_syllable_char;

    /// The type code of `c`.
    fn code(c: char) -> &'static str {
        TYPE_CODES[devanagari_char_type_id(c) as usize]
    }

    #[test]
    fn test_devanagari_char_types() {
        // Letters, vowel signs, the signs on letters, the nukta, the virama, om,
        // a letter of Marathi and the joiners
        for c in ['अ', 'क', 'ह', 'ा', 'ि', 'ौ', 'ं', 'ँ', 'ः', '\u{093C}', '\u{094D}', 'ॐ', 'ळ']
        {
            assert_eq!(code(c), "A", "{c:?}");
        }
        assert_eq!(code('\u{200C}'), "A");
        assert_eq!(code('\u{200D}'), "A");
        // The edges of the ranges, and what lies between them
        assert_eq!(code('\u{08FF}'), "O"); // An Arabic mark
        assert_eq!(code('\u{0900}'), "A"); // Inverted candrabindu
        assert_eq!(code('\u{0963}'), "A"); // Vowel sign vocalic LL
        assert_eq!(code('।'), "P");
        assert_eq!(code('॥'), "P");
        assert_eq!(code('०'), "N");
        assert_eq!(code('९'), "N");
        assert_eq!(code('॰'), "P");
        assert_eq!(code('\u{0971}'), "A"); // High spacing dot
        assert_eq!(code('\u{097F}'), "A"); // Letter BBA
        assert_eq!(code('\u{0980}'), "O"); // A letter of Bengali
    }

    /// A word of a user dictionary may not start or end between two letters,
    /// signs or digits, and may next to a mark.
    #[test]
    fn test_letters_and_digits_are_in_a_unit() {
        for c in ('\u{0900}'..='\u{097F}').chain(['\u{200C}', '\u{200D}']) {
            assert_eq!(is_syllable_char(c), code(c) != "P", "{c:?}");
        }
    }

    #[test]
    fn test_other_characters_as_in_latin() {
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            if !matches!(c, '\u{0900}'..='\u{097F}' | '\u{200C}' | '\u{200D}') {
                assert_eq!(devanagari_char_type_id(c), latin_char_type_id(c), "{c:?}");
            }
        }
    }
}
