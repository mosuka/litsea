//! Romanian, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::normalize::use_romanian_letters;
use crate::packed_model::TemplateSet;

/// The settings of Romanian.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "romanian",
    code: "ro",
    // The types of English changed the Word F1 on the dev splits by less than
    // the noise (issue #466). Those of the other languages in the Latin script
    // have a class for the letters with diacritics.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    // On UD Romanian-RRT dev with the cedilla letters of older text, the Tagged
    // Word F1 was 93.24% without the rewriting and 94.47% with it.
    rewrite: Some(use_romanian_letters),
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // The boundaries that a space does not show are at a hyphen (`într-|un`),
    // which no unit has inside.
    user_words_at_unit_boundaries: true,
    // On UD Romanian-RRT dev (issue #466, means over three seeds), `TW*` raised
    // the Word F1 from 99.74% to 99.76%, less than one standard error, and the
    // Tagged Word F1 from 94.37% to 94.43%, about two. `QW*` on top of it gained
    // 0.02 points of Word F1, with a segmentation model 70% larger, and `WC*`
    // and `KW*` nothing.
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
    // A space is a word boundary in Romanian.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_romanian_is_listed() {
        check_listed(Language::Romanian, "romanian", "ro");
    }

    #[test]
    fn test_romanian_char_types() {
        let lang = Language::Romanian;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            // The letters with a comma below, and with a cedilla.
            ("azăâîșțşţ", "A"),
            ("AZĂÂÎȘȚŞŢ", "U"),
            ("-.,%„”«»–", "P"),
            ("'\u{2019}", "Q"),
            (" \u{00A0}", "W"),
            ("09", "N"),
            ("°²", "O"),
        ] {
            for ch in letters.chars() {
                assert_eq!(lang.char_type(ch), code, "{ch:?}");
            }
        }
    }
}
