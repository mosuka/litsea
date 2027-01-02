//! Marathi, with the character types of [`devanagari`](super::devanagari).

use super::devanagari::devanagari_char_type_id;
use super::english::TYPE_CODES;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Marathi.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "marathi",
    code: "mr",
    type_codes: TYPE_CODES,
    classify: devanagari_char_type_id,
    // The eyelash ra (`ऱ्`, or `र्` with a joiner) and the two spellings of a
    // vowel in an English word (`ॲ`, `अॅ`) stay as they are written. The training
    // data have both.
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // No two words with letters stand next to each other without a space in the
    // treebanks.
    user_words_at_unit_boundaries: true,
    // The base templates alone, as for Hindi. On the dev split of UD
    // Marathi-CMUPAN, `TW*` and `WD1` changed the Tagged Word F1 by 0.02 points
    // at most (issue #455).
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
    // A space is a word boundary in Marathi.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;
    use crate::normalize::normalize_words;

    #[test]
    fn test_marathi_is_listed() {
        check_listed(Language::Marathi, "marathi", "mr");
    }

    #[test]
    fn test_marathi_char_types() {
        let lang = Language::Marathi;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('ळ'), "A");
        assert_eq!(lang.char_type('ऱ'), "A"); // The ra of `दुसऱ्या`
        assert_eq!(lang.char_type('ॲ'), "A"); // The vowel of `ॲप`
        assert_eq!(lang.char_type('ॅ'), "A"); // Its sign
        assert_eq!(lang.char_type('ः'), "A"); // The visarga of `दुःख`
        assert_eq!(lang.char_type('\u{094D}'), "A"); // Virama
        assert_eq!(lang.char_type('\u{200D}'), "A"); // Zero-width joiner
        assert_eq!(lang.char_type('.'), "P");
        assert_eq!(lang.char_type('॰'), "P"); // The sign of `डॉ॰`
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `आई-वडील`
        assert_eq!(lang.char_type('५'), "N");
        assert_eq!(lang.char_type('9'), "N");
        assert_eq!(lang.char_type('a'), "A"); // Latin
        assert_eq!(lang.char_type('Z'), "U");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('₹'), "O"); // Rupee sign
    }

    /// The letters that can be written in two ways stay as they are.
    #[test]
    fn test_marathi_keeps_its_letters() {
        let words = ["दुस\u{0930}\u{094D}\u{200D}या", "दुसऱ्या", "ॲप", "अ\u{0945}प", "“म”"];
        assert_eq!(normalize_words(&words, Language::Marathi.rewrite()), None);
    }
}
