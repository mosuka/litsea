//! Vietnamese, with the character types of [`english`](super::english).

use super::english::{TYPE_CODES, english_char_type_id};
use super::spec::LanguageSpec;
use crate::normalize::move_vietnamese_tones;
use crate::packed_model::TemplateSet;

/// The settings of Vietnamese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "vietnamese",
    code: "vi",
    type_codes: TYPE_CODES,
    classify: english_char_type_id,
    rewrite: Some(move_vietnamese_tones),
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // In the UD Vietnamese-VTB test split no word boundary falls inside a unit
    // (a whole syllable).
    user_words_at_unit_boundaries: true,
    // On the UD Vietnamese-VTB dev split (issue #333), the syllable templates
    // raised the Word F1 by 2.74 points (standard error 0.18); on top of them,
    // `TW*` lowered it by 0.44 points (0.13), and `QW*` (+0.03) and `WC*`
    // (-0.02 and +0.06 with the final syllable settings) were within one
    // standard error. The other languages do not separate syllables with
    // spaces and were not tried with `SY*`.
    templates: TemplateSet {
        wc: false,
        tw: false,
        qw: false,
        sy: true,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // A space separates syllables and is either inside a word or between two,
    // so both gaps around it always carry the same label (issue #333).
    joint_spaces: true,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_vietnamese_is_listed() {
        check_listed(Language::Vietnamese, "vietnamese", "vi");
    }

    #[test]
    fn test_vietnamese_char_types() {
        // Vietnamese classifies with English's table (#333): every
        // character gets the same type, and the codes are the same. Its
        // letters with diacritics stay "O", as in English: Vietnamese
        // types for them lowered dev Word F1 by 0.25 points.
        let lang = Language::Vietnamese;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            assert_eq!(lang.char_type_id(c), Language::English.char_type_id(c), "{c:?}");
        }
        assert_eq!(lang.char_type('V'), "U"); // ASCII uppercase
        assert_eq!(lang.char_type('a'), "A"); // ASCII lowercase
        assert_eq!(lang.char_type('ơ'), "O"); // Latin Extended-B
        assert_eq!(lang.char_type('Đ'), "O"); // Latin Extended-A
        assert_eq!(lang.char_type('ệ'), "O"); // Latin Extended Additional
        assert_eq!(lang.char_type('\u{0302}'), "A"); // Combining circumflex
        assert_eq!(lang.char_type(' '), "W"); // Space
        assert_eq!(lang.char_type(','), "P"); // Punctuation
        assert_eq!(lang.char_type('9'), "N"); // Digit
    }
}
