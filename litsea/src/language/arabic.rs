//! Arabic, and the character types of the languages written in the Arabic script,
//! which Persian (issue #463) has, too. They are those of
//! [`latin`](super::latin), with the letters, digits and marks of the script in
//! the classes of the Latin ones.

use super::char_class::{DIGIT_TYPE_ID, LATIN_TYPE_ID, OTHER_TYPE_ID, PUNCT_TYPE_ID};
use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Arabic.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "arabic",
    code: "ar",
    type_codes: TYPE_CODES,
    classify: arabic_char_type_id,
    // Many people write `ا` for `أ` and `إ`, and `ى` for a final `ي`. With one
    // letter for each in all text, the Tagged Word F1 on held-out news was 92.4%
    // in every spelling. With some of the training lines in other spellings
    // instead, it was 92.7% for the text as it is, 91.8% without hamzas and
    // 92.3% for the final letters, and nothing has to be rewritten (issue #540).
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // Many nouns start inside a unit, after a conjunction or a preposition. As in
    // Hebrew, a user word is forced at the edges of a unit only, and `KW1` and
    // `KW2` know it elsewhere.
    user_words_at_unit_boundaries: true,
    // On held-out news of UD Arabic-PUD (issue #540), the Tagged Word F1 was
    // 92.19% with `TW*`, 92.35% with `WD1` too, and 92.67% with all three, and
    // the Word F1 98.59%, 98.76% and 99.08%. `QW*` gained nothing and made the
    // models larger.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: true,
        kw: true,
        unit_marks: false,
    },
    // A space is a word boundary in Arabic: no token of the UD treebanks
    // contains one.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

/// Character type classification for the Arabic script, returning ids of
/// English's [`TYPE_CODES`](super::english::TYPE_CODES).
///
/// - The letters of the Arabic script (blocks Arabic and Arabic Supplement),
///   which have no case, and the tatweel are "A" (2), as lowercase Latin
///   letters are.
/// - The digits `٠` to `٩` and `۰` to `۹` are "N" (3), as `0` to `9` are.
/// - The comma `،`, the semicolon `؛`, the question mark `؟`, the full stop
///   `۔`, the percent sign `٪`, the decimal separator `٫`, the thousands
///   separator `٬` and the star `٭` are punctuation, "P" (1).
///
/// The marks on the letters (vowels, `ّ`, the hamza above), the zero-width
/// non-joiner and the letters of the other blocks stay "O" (0). Types that tell the two scripts apart, and types for
/// the marks and the non-joiner, gained 0.03 points of Persian Word F1 at most on
/// held-out data, and nothing in POS tagging (issue #463).
///
/// Everything else is classified by [`latin_char_type_id`].
pub(super) fn arabic_char_type_id(c: char) -> u8 {
    match c {
        '\u{0620}'..='\u{064A}'
        | '\u{066E}'..='\u{066F}'
        | '\u{0671}'..='\u{06D3}'
        | '\u{06D5}'
        | '\u{06EE}'..='\u{06EF}'
        | '\u{06FA}'..='\u{06FC}'
        | '\u{06FF}'
        | '\u{0750}'..='\u{077F}' => LATIN_TYPE_ID,
        '\u{0660}'..='\u{0669}' | '\u{06F0}'..='\u{06F9}' => DIGIT_TYPE_ID,
        '\u{060C}' | '\u{061B}' | '\u{061F}' | '\u{066A}'..='\u{066D}' | '\u{06D4}' => {
            PUNCT_TYPE_ID
        }
        '\u{0600}'..='\u{06FF}'
        | '\u{0870}'..='\u{08FF}'
        | '\u{200C}'
        | '\u{FB50}'..='\u{FDFF}'
        | '\u{FE70}'..='\u{FEFF}' => OTHER_TYPE_ID,
        _ => latin_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::language::tests::check_listed;

    /// The type code of `c`.
    fn code(c: char) -> &'static str {
        TYPE_CODES[arabic_char_type_id(c) as usize]
    }

    #[test]
    fn test_arabic_is_listed() {
        check_listed(Language::Arabic, "arabic", "ar");
    }

    #[test]
    fn test_arabic_char_types() {
        // Letters of Arabic, Persian, Urdu, Sindhi and Uyghur, and the tatweel
        for c in [
            'ا', 'ب', 'ي', 'ء', 'ة', 'پ', 'چ', 'ژ', 'گ', 'ک', 'ی', 'ۀ', 'ٹ', 'ے', 'ڄ', 'ې', 'ە',
            'ـ',
        ] {
            assert_eq!(code(c), "A", "{c:?}");
        }
        for c in ['٠', '٩', '۰', '۹'] {
            assert_eq!(code(c), "N", "{c:?}");
        }
        for c in ['،', '؛', '؟', '٪', '٫', '٬', '٭', '۔'] {
            assert_eq!(code(c), "P", "{c:?}");
        }
        // The marks on the letters, and the two joiners
        for c in ['\u{064B}', '\u{0651}', '\u{0654}', '\u{0670}', '\u{200C}', '\u{200D}'] {
            assert_eq!(code(c), "O", "{c:?}");
        }
        // The edges of the ranges
        assert_eq!(code('\u{061C}'), "O"); // Arabic letter mark, invisible
        assert_eq!(code('\u{06D6}'), "O"); // A Quranic mark
        assert_eq!(code('\u{06DE}'), "O"); // Start of rub el hizb, a symbol
        assert_eq!(code('\u{06FD}'), "O"); // Sindhi ampersand
        assert_eq!(code('\u{0700}'), "O"); // Syriac end of paragraph
        assert_eq!(code('\u{0710}'), "U"); // A letter of Syriac, another script
        assert_eq!(code('\u{0780}'), "U"); // Thaana
        // The other blocks of the script, and what is next to them
        for c in "\u{0870}\u{08A0}\u{08FF}\u{FB50}\u{FDFB}\u{FE70}\u{FEFC}".chars() {
            assert_eq!(code(c), "O", "{c:?}");
        }
        for c in "\u{0860}\u{0900}\u{FB4F}".chars() {
            assert_eq!(code(c), "U", "{c:?}");
        }
    }

    #[test]
    fn test_letters_are_alphabetic() {
        // A letter here is a letter in Unicode, and the ranges leave out no
        // letter of the two blocks.
        for c in ('\u{0600}'..='\u{06FF}').chain('\u{0750}'..='\u{077F}') {
            let mark = matches!(c, '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06ED}');
            assert_eq!(code(c) == "A", c.is_alphabetic() && !mark, "{c:?}");
        }
    }

    #[test]
    fn test_other_characters_as_in_latin() {
        // Only characters of the script and the non-joiner differ from the Latin
        // types.
        let changed = [
            '\u{0600}'..='\u{06FF}',
            '\u{0750}'..='\u{077F}',
            '\u{0870}'..='\u{08FF}',
            '\u{200C}'..='\u{200C}',
            '\u{FB50}'..='\u{FDFF}',
            '\u{FE70}'..='\u{FEFF}',
        ];
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            if !changed.iter().any(|range| range.contains(&c)) {
                assert_eq!(arabic_char_type_id(c), latin_char_type_id(c), "{c:?}");
            }
        }
    }
}
