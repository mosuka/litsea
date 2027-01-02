//! Polish, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Polish.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "polish",
    code: "pl",
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // The endings of a verb (`em`, `śmy`) and `by` start inside a unit, as the
    // pronouns of Indonesian do.
    user_words_at_unit_boundaries: true,
    // Whether `em` is an ending depends on the whole word: `wiedziałem` (I knew)
    // has one and `oddziałem` (by a department) has none. In 1.7 million words of
    // the Polish Wikipedia, a dictionary found 761 wrong cuts with `TW*` alone and
    // 474 with `WD1` too, and with the sentences that `litsea corpus augment`
    // adds 872 and 313. `WC*`, `QW*` and `KW*` did not lower that (issue #464).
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
    // A space is a word boundary in Polish.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_polish_is_listed() {
        check_listed(Language::Polish, "polish", "pl");
    }

    #[test]
    fn test_polish_char_types() {
        let lang = Language::Polish;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            ("ąćęłńóśźża", "A"),
            ("ĄĆĘŁŃÓŚŹŻA", "U"),
            // The marks between the parts of a name, and the quotation marks.
            ("-/.,„”«»–…", "P"),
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
