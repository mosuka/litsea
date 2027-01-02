//! German, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of German.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "german",
    code: "de",
    // With English's types the umlauts, `ß` and the guillemets are "O". On
    // held-out sentences of UD German-GSD (issue #439) the Word F1 with the two
    // differed by 0.05 points at most, in places without any of these
    // characters, so German has the types of the other languages in this
    // script.
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // UD German-GSD has a word boundary inside a unit only in `km|²` and the
    // like.
    user_words_at_unit_boundaries: true,
    // On text from the German Wikipedia (issue #439), a model with `TW*` kept
    // the period of 94% of the abbreviations and ordinals, and one without it
    // that of 92%. On top of `TW*`, `WC*` and `QW*` changed the Word F1 by
    // less than two standard errors.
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
    // A space is a word boundary in German.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_german_is_listed() {
        check_listed(Language::German, "german", "de");
    }

    #[test]
    fn test_german_char_types() {
        let lang = Language::German;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            ("aäöüßz", "A"),
            ("AÄÖÜẞZ", "U"),
            // The quotation marks, one of them as in Switzerland, and the dash.
            ("„“»«‚‘–.-", "P"),
            ("'\u{2019}", "Q"),
            (" \u{00A0}\u{202F}", "W"),
            ("09", "N"),
            ("€§°", "O"),
        ] {
            for ch in letters.chars() {
                assert_eq!(lang.char_type(ch), code, "{ch:?}");
            }
        }
    }
}
