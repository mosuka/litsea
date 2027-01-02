//! Russian, with the character types of [`cyrillic`](super::cyrillic).

use super::cyrillic::cyrillic_char_type_id;
use super::english::TYPE_CODES;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Russian.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "russian",
    code: "ru",
    // With English's types every Cyrillic letter is "O". On held-out data of
    // UD r2.19 (issue #467), the Cyrillic types raised the Word F1 by 0.50
    // points on social media (standard error 0.27) and 0.10 on reviews (0.05)
    // and changed it little elsewhere, and the initials before a name stayed
    // whole in all of 864 cases instead of 796.
    type_codes: TYPE_CODES,
    classify: cyrillic_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // On held-out data 0.02% of the token boundaries or fewer fall inside a
    // unit, such as `5|см`.
    user_words_at_unit_boundaries: true,
    // On held-out data of UD r2.19 (issue #467), `TW*` raised the Word F1 by
    // 0.32 points on reviews and 0.16 on GSD (standard errors 0.09 and 0.06).
    // On top of `TW*`, `QW*` gained 0.09 on questions (0.04) and 0.30 on social
    // media (0.17) for a model twice as large, and `WC*` gained only on social
    // media.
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
    // A space is a word boundary in Russian: of all tokens of the train splits
    // only three, numbers such as `10 000`, contain one.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_russian_is_listed() {
        check_listed(Language::Russian, "russian", "ru");
    }

    #[test]
    fn test_russian_char_types() {
        let lang = Language::Russian;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('ж'), "A"); // Cyrillic lowercase
        assert_eq!(lang.char_type('ё'), "A");
        assert_eq!(lang.char_type('Щ'), "U"); // Cyrillic uppercase
        assert_eq!(lang.char_type('Ё'), "U");
        assert_eq!(lang.char_type('a'), "A"); // Latin
        assert_eq!(lang.char_type('Z'), "U");
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `кто-то`
        assert_eq!(lang.char_type('«'), "P"); // Guillemets
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type('\u{2014}'), "P"); // Em dash
        assert_eq!(lang.char_type('№'), "O"); // Numero sign
        assert_eq!(lang.char_type('\u{0301}'), "A"); // Combining stress mark
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\''), "Q"); // Apostrophe
        assert_eq!(lang.char_type('9'), "N");
    }
}
