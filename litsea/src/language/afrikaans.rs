//! Afrikaans, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Afrikaans.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "afrikaans",
    code: "af",
    // Level with the types of English on held-out sentences (issue #422). These
    // take a letter with a diacritic (`reën`, `sê`) and the article `ŉ` for a
    // letter, as in the other languages in the Latin script.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // The training data have hardly any boundary inside a unit.
    user_words_at_unit_boundaries: true,
    // As for Dutch. On held-out sentences (issue #422), `WD1` and `KW*` on top of
    // `TW*` changed the tagged word F1 by 0.01 points at most.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // A space is a word boundary in Afrikaans.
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
    fn test_afrikaans_is_listed() {
        check_listed(Language::Afrikaans, "afrikaans", "af");
    }

    #[test]
    fn test_afrikaans_char_types() {
        let lang = Language::Afrikaans;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('e'), "A");
        assert_eq!(lang.char_type('ê'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('ë'), "A");
        assert_eq!(lang.char_type('ŉ'), "A"); // The article as one character
        assert_eq!(lang.char_type('Ê'), "U");
        assert_eq!(lang.char_type('Z'), "U");
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `15-jarige`
        assert_eq!(lang.char_type('„'), "P"); // Quotation marks
        assert_eq!(lang.char_type('\''), "Q"); // The apostrophe of `'n`
        assert_eq!(lang.char_type('\u{2019}'), "Q");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('9'), "N");
        assert_eq!(lang.char_type('€'), "O");
    }

    #[test]
    fn test_afrikaans_keeps_its_marks() {
        // The training data have each shape of the article and of the quotation marks.
        let words = ["’n", "“", "foto’s", "”", "‘", "’"];
        assert_eq!(normalize_words(&words, Language::Afrikaans.rewrite()), None);
    }
}
