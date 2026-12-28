//! The character types of the languages written in the Cyrillic script, first
//! Russian (issue #467). They are those of [`latin`](super::latin), with the
//! Cyrillic letters in the classes of the Latin ones.

use super::char_class::LATIN_TYPE_ID;
use super::latin::{UPPER_TYPE_ID, latin_char_type_id};

/// Character type classification for the Cyrillic script, returning ids of
/// English's [`TYPE_CODES`](super::english::TYPE_CODES).
///
/// Cyrillic letters (U+0400..=U+0481 and U+048A..=U+052F, the blocks Cyrillic
/// and Cyrillic Supplement without the signs between the two ranges) are "U"
/// (4) if uppercase, else "A" (2), as Latin letters are. The Latin letters
/// keep these classes too: Russian text has Latin names, and classes that
/// tell the two scripts apart gained on one of six held-out sets only
/// (issue #467).
///
/// Everything else is classified by [`latin_char_type_id`].
pub(super) fn cyrillic_char_type_id(c: char) -> u8 {
    match c {
        '\u{0400}'..='\u{0481}' | '\u{048A}'..='\u{052F}' => {
            if c.is_uppercase() {
                UPPER_TYPE_ID
            } else {
                LATIN_TYPE_ID
            }
        }
        _ => latin_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::english::TYPE_CODES;

    /// The type code of `c`.
    fn code(c: char) -> &'static str {
        TYPE_CODES[cyrillic_char_type_id(c) as usize]
    }

    #[test]
    fn test_cyrillic_char_types() {
        // Russian, Ukrainian, Belarusian, Serbian and Kazakh letters, by case
        for c in ['а', 'я', 'ё', 'ъ', 'і', 'ї', 'є', 'ґ', 'ў', 'ђ', 'љ', 'џ', 'қ', 'ң', 'ө']
        {
            assert_eq!(code(c), "A", "{c:?}");
        }
        for c in ['А', 'Я', 'Ё', 'Ъ', 'І', 'Ї', 'Є', 'Ґ', 'Ў', 'Ђ', 'Љ', 'Џ', 'Қ', 'Ң', 'Ө']
        {
            assert_eq!(code(c), "U", "{c:?}");
        }
        // The edges of the ranges, and the signs between them
        assert_eq!(code('\u{03FF}'), "O"); // Ͽ, Greek
        assert_eq!(code('\u{0400}'), "U"); // Ѐ
        assert_eq!(code('\u{0481}'), "A"); // ҁ
        assert_eq!(code('\u{0482}'), "O"); // ҂, thousands sign
        assert_eq!(code('\u{0483}'), "O"); // Combining titlo
        assert_eq!(code('\u{0489}'), "O"); // Combining millions sign
        assert_eq!(code('\u{048A}'), "U"); // Ҋ
        assert_eq!(code('\u{04CF}'), "A"); // ӏ, the lowercase palochka
        assert_eq!(code('\u{052F}'), "A"); // ԯ
        assert_eq!(code('\u{0531}'), "O"); // Ա, Armenian
    }

    #[test]
    fn test_other_characters_as_in_latin() {
        // Only the listed characters differ from the Latin types.
        let changed = ['\u{0400}'..='\u{0481}', '\u{048A}'..='\u{052F}'];
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            if !changed.iter().any(|range| range.contains(&c)) {
                assert_eq!(cyrillic_char_type_id(c), latin_char_type_id(c), "{c:?}");
            }
        }
    }
}
