//! Spanish, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Spanish.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "spanish",
    code: "es",
    // Trained on UD Spanish-AnCora as written (issue #474), French's types
    // raised the Word F1 on the dev split rewritten with guillemets and
    // no-break spaces by 2.01 points over English's (standard error 0.11).
    // Half of the bundled models' training text is rewritten so, and there
    // the two are level. The inverted marks `¿` and `¡` stay "O": as "P"
    // they changed the Word F1 by less than 0.02 points either way.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // On the dev splits 0.2% of the token boundaries fall inside a unit,
    // most of them before a pronoun written together with its verb
    // (`hacer|lo`).
    user_words_at_unit_boundaries: true,
    // On the dev splits of UD r2.19 (issue #474), `TW*` raised the Word F1 by
    // 0.02 points on AnCora and 0.01 on GSD (standard error 0.01 each). On
    // top of `TW*`, `QW*` gained nothing for a model 60% larger, and `WC*`
    // scored 0.03 points lower than `TW*` on AnCora (0.01).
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
    // A space is a word boundary in Spanish, except inside numbers such as
    // `10 000`; deciding both gaps together gave the same scores as deciding
    // them one by one (issue #474).
    joint_spaces: false,
    separate_spaces: false,
    // The attached pronoun `le` can have a capital out of respect (`decir` `Le`).
    capitals_inside_words: false,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_spanish_is_listed() {
        check_listed(Language::Spanish, "spanish", "es");
    }

    #[test]
    fn test_spanish_char_types() {
        let lang = Language::Spanish;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('ñ'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('á'), "A");
        assert_eq!(lang.char_type('ü'), "A");
        assert_eq!(lang.char_type('Ñ'), "U"); // Uppercase with a diacritic
        assert_eq!(lang.char_type('Á'), "U");
        assert_eq!(lang.char_type('a'), "A");
        assert_eq!(lang.char_type('E'), "U");
        assert_eq!(lang.char_type('«'), "P"); // Guillemets
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type('\u{2014}'), "P"); // Em dash (raya)
        assert_eq!(lang.char_type('?'), "P");
        assert_eq!(lang.char_type('¿'), "O"); // Inverted marks
        assert_eq!(lang.char_type('¡'), "O");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{202F}'), "W"); // Narrow no-break space
        assert_eq!(lang.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(lang.char_type('9'), "N");
    }
}
