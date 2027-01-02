//! Indonesian, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Indonesian.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "indonesian",
    code: "id",
    // Indonesian is written with the letters of English, and others stand in
    // foreign names (`Citroën`). On held-out sentences of the three treebanks
    // (issue #444), the Word F1 with the types of English differed by 0.08
    // points at most, so Indonesian has those of the other languages in this
    // script.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // Of the words of the train split of UD Indonesian-GSD, 1,726 start inside
    // a unit: attached pronouns and particles, and the verbs after an attached
    // `ku` or `kau`.
    user_words_at_unit_boundaries: true,
    // On held-out sentences (issue #444), `WD1` on top of `TW*` raised the F1
    // of the boundaries without a space from 90.5% to 92.6% on UD
    // Indonesian-GSD and from 91.5% to 92.6% on the news of UD Indonesian-PUD.
    // On top of both, `WC*` and `QW*` did not raise the Word F1 on all three
    // treebanks, and `QW*` made the model 1.5 times as large.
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
    // A space is a word boundary in Indonesian.
    joint_spaces: false,
    separate_spaces: false,
    // The pronoun `nya` has a capital when it stands for God (`kepada` `Nya`).
    capitals_inside_words: false,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_indonesian_is_listed() {
        check_listed(Language::Indonesian, "indonesian", "id");
    }

    #[test]
    fn test_indonesian_char_types() {
        let lang = Language::Indonesian;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            ("azé", "A"),
            ("AZÉ", "U"),
            // The marks between the parts of a word, and the curly quotation
            // marks.
            ("-/.“”–", "P"),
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
