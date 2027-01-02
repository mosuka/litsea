//! Dutch, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Dutch.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "dutch",
    code: "nl",
    // On the dev splits (issue #432, means over three seeds), the types of
    // English were level with these: 99.82% Word F1 on Wikipedia and 99.84% on
    // news, against 99.81% and 99.83%. These take a letter with a diacritic
    // (`zeeën`) for a letter, as in the other languages in the Latin script.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // The treebanks have hardly any boundary inside a unit.
    user_words_at_unit_boundaries: true,
    // On the dev splits (issue #432, means over three seeds), `TW*` raised the
    // Word F1 on news from 98.90% to 99.10% without the sentences that `litsea
    // corpus augment` adds, and by 0.02 points with them. In the Dutch
    // Wikipedia, the POS models without it left the period on `hof.` in 64 of
    // 82 ends of a sentence, and with it in 3 to 13. `WC*`, `QW*`, `WD1` and
    // `KW*` on top of it changed the scores by less than the noise.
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
    // A space is a word boundary in Dutch.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_dutch_is_listed() {
        check_listed(Language::Dutch, "dutch", "nl");
    }

    #[test]
    fn test_dutch_char_types() {
        let lang = Language::Dutch;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('e'), "A");
        assert_eq!(lang.char_type('ë'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('é'), "A");
        assert_eq!(lang.char_type('ĳ'), "A"); // The one-character IJ
        assert_eq!(lang.char_type('Ĳ'), "U");
        assert_eq!(lang.char_type('Z'), "U");
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `21-jarige`
        assert_eq!(lang.char_type('„'), "P"); // Quotation marks
        assert_eq!(lang.char_type('‘'), "P");
        assert_eq!(lang.char_type('\''), "Q"); // The apostrophe of `zo'n`
        assert_eq!(lang.char_type('\u{2019}'), "Q");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('9'), "N");
        assert_eq!(lang.char_type('€'), "O");
    }
}
