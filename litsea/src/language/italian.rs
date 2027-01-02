//! Italian, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Italian.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "italian",
    code: "it",
    // On held-out parts of the four treebanks, no score changed by more than
    // 0.08 points with English's types (issue #446, means over ten models).
    // They leave out the letters with an accent, which are letters of a unit
    // for the user words.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // In the training data 0.3% of the word boundaries fall inside a unit, most
    // of them before a pronoun written together with its verb (`far|lo`).
    user_words_at_unit_boundaries: true,
    // In 1.1 million words of the Italian Wikipedia, POS models with `TW*` and
    // `WD*` cut 68 words per million that have no pronoun, and those without
    // them 359 (issue #446, means over ten models). With `KW*` too, they cut
    // off 98.3% of the pronouns and not 94.5%, but cut 2,402 words per million
    // that have none. `QW*` and `WC*` gained nothing on an earlier form of the
    // training corpus.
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
    // A space is a word boundary in Italian.
    joint_spaces: false,
    separate_spaces: false,
    // The attached pronouns `la`, `le` and `vi` have a capital in a formal letter
    // (`incontrar` `La`).
    capitals_inside_words: false,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_italian_is_listed() {
        check_listed(Language::Italian, "italian", "it");
    }

    #[test]
    fn test_italian_char_types() {
        let lang = Language::Italian;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        assert_eq!(lang.char_type('a'), "A");
        assert_eq!(lang.char_type('è'), "A"); // Lowercase with a diacritic
        assert_eq!(lang.char_type('ù'), "A");
        assert_eq!(lang.char_type('P'), "U");
        assert_eq!(lang.char_type('È'), "U"); // Uppercase with a diacritic
        assert_eq!(lang.char_type('\''), "Q"); // Apostrophe
        assert_eq!(lang.char_type('\u{2019}'), "Q");
        assert_eq!(lang.char_type('«'), "P"); // Guillemets
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type('“'), "P"); // Quotation mark
        assert_eq!(lang.char_type('–'), "P"); // En dash
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('9'), "N");
    }
}
