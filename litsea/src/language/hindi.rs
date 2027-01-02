//! Hindi, with the character types of [`devanagari`](super::devanagari).

use super::devanagari::devanagari_char_type_id;
use super::english::TYPE_CODES;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Hindi.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "hindi",
    code: "hi",
    type_codes: TYPE_CODES,
    classify: devanagari_char_type_id,
    // The two spellings of a letter with a nukta (`ड़`) are one in NFC, which
    // the core applies to every text.
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // No two words with letters stand next to each other without a space in the
    // news of UD Hindi-PUD.
    user_words_at_unit_boundaries: true,
    // The base templates alone. On held-out news of UD Hindi-PUD, the others
    // changed the Tagged Word F1 by 0.03 points at most (issue #539).
    templates: TemplateSet {
        wc: false,
        tw: false,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // A space is a word boundary in Hindi.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_hindi_is_listed() {
        check_listed(Language::Hindi, "hindi", "hi");
    }

    #[test]
    fn test_hindi_char_types() {
        let lang = Language::Hindi;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('क'), "A");
        assert_eq!(lang.char_type('ी'), "A"); // Vowel sign
        assert_eq!(lang.char_type('\u{094D}'), "A"); // Virama
        assert_eq!(lang.char_type('\u{200D}'), "A"); // Zero-width joiner
        assert_eq!(lang.char_type('।'), "P"); // Danda
        assert_eq!(lang.char_type('॰'), "P"); // The sign of `डॉ॰`
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `माता-पिता`
        assert_eq!(lang.char_type('५'), "N");
        assert_eq!(lang.char_type('9'), "N");
        assert_eq!(lang.char_type('a'), "A"); // Latin
        assert_eq!(lang.char_type('Z'), "U");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('₹'), "O"); // Rupee sign
    }
}
