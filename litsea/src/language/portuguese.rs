//! Portuguese, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Portuguese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "portuguese",
    code: "pt",
    // On the dev splits of UD r2.19 (issue #465), French's types and
    // English's differed by less than 0.03 points of Word F1 on text of
    // sentences, and English's were 0.64 points higher on Twitter posts
    // (standard error 0.12). French's are used: they have a class for the
    // accented letters and the guillemets of typeset text.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // On the dev splits 0.3% of the token boundaries fall inside a unit,
    // nearly all of them in `ao` and `aos` (`a|o`).
    user_words_at_unit_boundaries: true,
    // On the dev splits of UD r2.19 (issue #465), `TW*` raised the Word F1 by
    // 0.09 points on theses and 1.15 on Twitter posts (standard errors 0.03
    // and 0.17), and by 0.09 or less elsewhere. On top of `TW*`, `QW*` gained
    // only on the posts, for a model 67% larger, and `WC*` scored lower than
    // `TW*` on every split.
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
    // A space is a word boundary in Portuguese; deciding both gaps together
    // gave the same scores as deciding them one by one (issue #465).
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_portuguese_is_listed() {
        check_listed(Language::Portuguese, "portuguese", "pt");
    }

    #[test]
    fn test_portuguese_char_types() {
        let lang = Language::Portuguese;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('ã'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('ç'), "A");
        assert_eq!(lang.char_type('ê'), "A");
        assert_eq!(lang.char_type('Õ'), "U"); // Uppercase with a diacritic
        assert_eq!(lang.char_type('É'), "U");
        assert_eq!(lang.char_type('a'), "A");
        assert_eq!(lang.char_type('E'), "U");
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `tornou-se`
        assert_eq!(lang.char_type('«'), "P"); // Guillemets
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type('\u{2014}'), "P"); // Em dash (travessão)
        assert_eq!(lang.char_type('º'), "O"); // Ordinal signs
        assert_eq!(lang.char_type('ª'), "O");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{2019}'), "Q"); // Apostrophe
        assert_eq!(lang.char_type('9'), "N");
    }
}
