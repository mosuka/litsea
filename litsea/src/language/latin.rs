//! The character types of the languages written in the Latin script with
//! letters beyond `a` to `z`, first French (issue #437). They are English's
//! types, with three more rules for such text.

use super::char_class::{LATIN_TYPE_ID, PUNCT_TYPE_ID};
use super::english::english_char_type_id;

/// Type id of "U" (uppercase) in [`TYPE_CODES`](super::english::TYPE_CODES).
pub(super) const UPPER_TYPE_ID: u8 = 4;
/// Type id of "W" (whitespace) in [`TYPE_CODES`](super::english::TYPE_CODES).
const SPACE_TYPE_ID: u8 = 5;

/// Character type classification for the Latin script, returning ids of
/// English's [`TYPE_CODES`](super::english::TYPE_CODES).
///
/// English's classification, with three changes that its text does not
/// need:
/// - Latin letters with diacritics (U+00C0..=U+024F without `×` and `÷`,
///   and U+1E00..=U+1EFF) are letters: "U" (4) if uppercase, else "A" (2).
///   English leaves them "O".
/// - The guillemets `«` and `»` are punctuation, "P" (1).
/// - The narrow no-break space (U+202F), which typeset French puts before
///   `;`, `!` and `?` and inside numbers, is whitespace, "W" (5).
///
/// Everything else is classified by [`english_char_type_id`].
pub(super) fn latin_char_type_id(c: char) -> u8 {
    match c {
        '\u{00C0}'..='\u{00D6}'
        | '\u{00D8}'..='\u{00F6}'
        | '\u{00F8}'..='\u{024F}'
        | '\u{1E00}'..='\u{1EFF}' => {
            if c.is_uppercase() {
                UPPER_TYPE_ID
            } else {
                LATIN_TYPE_ID
            }
        }
        '\u{00AB}' | '\u{00BB}' => PUNCT_TYPE_ID,
        '\u{202F}' => SPACE_TYPE_ID,
        _ => english_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::english::TYPE_CODES;

    /// The type code of `c`.
    fn code(c: char) -> &'static str {
        TYPE_CODES[latin_char_type_id(c) as usize]
    }

    #[test]
    fn test_ids_match_english_codes() {
        assert_eq!(TYPE_CODES[UPPER_TYPE_ID as usize], "U");
        assert_eq!(TYPE_CODES[SPACE_TYPE_ID as usize], "W");
        assert_eq!(TYPE_CODES[LATIN_TYPE_ID as usize], "A");
        assert_eq!(TYPE_CODES[PUNCT_TYPE_ID as usize], "P");
    }

    #[test]
    fn test_latin_char_types() {
        // Letters with diacritics, by case
        for c in ['é', 'à', 'ç', 'œ', 'ÿ', 'ß', 'ā', 'ł', 'ơ', 'ệ'] {
            assert_eq!(code(c), "A", "{c:?}");
        }
        for c in ['É', 'À', 'Ç', 'Œ', 'Ÿ', 'Ā', 'Ł', 'Ơ', 'Ệ'] {
            assert_eq!(code(c), "U", "{c:?}");
        }
        // The edges of the ranges, and the two signs inside them
        assert_eq!(code('\u{00C0}'), "U"); // À
        assert_eq!(code('\u{00D6}'), "U"); // Ö
        assert_eq!(code('\u{00D7}'), "O"); // ×, as in English
        assert_eq!(code('\u{00F7}'), "O"); // ÷, as in English
        assert_eq!(code('\u{024F}'), "A"); // ɏ
        assert_eq!(code('\u{0250}'), "O"); // ɐ, IPA
        assert_eq!(code('\u{1EFF}'), "A"); // ỿ
        // Guillemets and the narrow no-break space
        assert_eq!(code('«'), "P");
        assert_eq!(code('»'), "P");
        assert_eq!(code('\u{202F}'), "W");
        // The rest as in English
        assert_eq!(code('\u{00A0}'), "W");
        assert_eq!(code('\''), "Q");
        assert_eq!(code('\u{2019}'), "Q");
        assert_eq!(code('a'), "A");
        assert_eq!(code('Z'), "U");
        assert_eq!(code('7'), "N");
        assert_eq!(code(';'), "P");
        assert_eq!(code('あ'), "U"); // Another script
        assert_eq!(code('р'), "A");
    }

    #[test]
    fn test_other_characters_as_in_english() {
        // Only the listed characters differ from English.
        let changed = [
            '\u{00C0}'..='\u{00D6}',
            '\u{00D8}'..='\u{00F6}',
            '\u{00F8}'..='\u{024F}',
            '\u{1E00}'..='\u{1EFF}',
            '«'..='«',
            '»'..='»',
            '\u{202F}'..='\u{202F}',
        ];
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            if !changed.iter().any(|range| range.contains(&c)) {
                assert_eq!(latin_char_type_id(c), english_char_type_id(c), "{c:?}");
            }
        }
    }
}
