//! French, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of French.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "french",
    code: "fr",
    // English's types put the accented letters, the guillemets and the
    // narrow no-break space in "O". On the UD French-GSD dev split rewritten
    // with typeset spaces (issue #437), the Latin types raised the Word F1
    // from 99.50 to 99.79 (GSD train, 10 epochs); on the dev split as written
    // they changed it by less than 0.01.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // In the UD French-GSD test split 0.06% of the word boundaries fall
    // inside a unit, all in times such as `18h45`.
    user_words_at_unit_boundaries: true,
    // On the dev splits of UD r2.19 (issue #437), `TW*` raised the Word F1 by
    // 0.04 points on GSD (standard error 0.02) and the Tagged Word F1 of the
    // two-stage model by 0.04 (0.02). On top of `TW*`, `QW*` changed the Word
    // F1 by 0.00 (0.01) for a model 58% larger, and `WC*` scored 0.05 (0.02)
    // lower than `TW*`.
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
    // A space is always a word boundary in French, except inside numbers
    // such as `10 000`; deciding both gaps together gave the same scores as
    // deciding them one by one (issue #437).
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_french_is_listed() {
        check_listed(Language::French, "french", "fr");
    }

    #[test]
    fn test_french_char_types() {
        let lang = Language::French;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('é'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('ç'), "A");
        assert_eq!(lang.char_type('œ'), "A");
        assert_eq!(lang.char_type('É'), "U"); // Uppercase with a diacritic
        assert_eq!(lang.char_type('À'), "U");
        assert_eq!(lang.char_type('a'), "A");
        assert_eq!(lang.char_type('P'), "U");
        assert_eq!(lang.char_type('«'), "P"); // Guillemets
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{202F}'), "W"); // Narrow no-break space
        assert_eq!(lang.char_type('\''), "Q"); // Apostrophe
        assert_eq!(lang.char_type('\u{2019}'), "Q");
        assert_eq!(lang.char_type(';'), "P");
        assert_eq!(lang.char_type('9'), "N");
    }
}
