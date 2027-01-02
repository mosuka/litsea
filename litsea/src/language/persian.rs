//! Persian, with the character types of [`arabic`](super::arabic).

use super::arabic::arabic_char_type_id;
use super::english::TYPE_CODES;
use super::spec::LanguageSpec;
use crate::normalize::use_persian_letters;
use crate::packed_model::TemplateSet;

/// The settings of Persian.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "persian",
    code: "fa",
    type_codes: TYPE_CODES,
    classify: arabic_char_type_id,
    // With the Arabic letters in place of the Persian ones, the Tagged Word F1
    // on the UD Persian-PerDT dev split fell from 94.5% to 81% (issue #463).
    // Training with a quarter of the lines written so gave 93.8% there and
    // lost 0.12 points on the text as it is.
    rewrite: Some(use_persian_letters),
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // Of the words of the dev split of UD Persian-PerDT, 370 start inside a
    // unit: pronouns and forms of the copula.
    user_words_at_unit_boundaries: true,
    // On the dev split of UD Persian-PerDT (issue #463), `TW*` raised the Word
    // F1 of the segmentation model by 0.66 points (standard error 0.08). On top
    // of it, `WD1` gained 0.11 (0.03), and 0.14 (0.03) of Tagged Word F1 in the
    // POS model, where the F1 of the boundaries without a space went from 86.5%
    // to 89.5%. `QW*` and `WC*` gained nothing beyond the standard error.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: true,
        kw: false,
        unit_marks: false,
    },
    // A space is a word boundary in Persian: no token of the UD treebanks
    // contains one.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_persian_is_listed() {
        check_listed(Language::Persian, "persian", "fa");
    }

    #[test]
    fn test_persian_char_types() {
        let lang = Language::Persian;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('گ'), "A"); // Letters
        assert_eq!(lang.char_type('ی'), "A");
        assert_eq!(lang.char_type('۵'), "N"); // Digits
        assert_eq!(lang.char_type('5'), "N");
        assert_eq!(lang.char_type('؟'), "P"); // Marks
        assert_eq!(lang.char_type('«'), "P");
        assert_eq!(lang.char_type('\u{200C}'), "O"); // Zero-width non-joiner
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('Z'), "U"); // Latin
    }
}
