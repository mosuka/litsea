//! Turkish, with the character types of [`latin`](super::latin).

use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::normalize::use_ascii_quotes;
use crate::packed_model::TemplateSet;

/// The settings of Turkish.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "turkish",
    code: "tr",
    // The types of English, or a class of the vowels, which the forms of the
    // endings depend on, changed the scores on held-out sentences by less than
    // the noise (issue #476).
    type_codes: TYPE_CODES,
    classify: latin_char_type_id,
    // The treebanks have the ASCII apostrophe before the ending of a name
    // (`Ankara'da`), and other text a curly one as well. With curly marks in
    // place of the ASCII ones and without the rewriting, the Word F1 on
    // held-out sentences fell by 0.2 to 0.5 points.
    rewrite: Some(use_ascii_quotes),
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // A form of the copula and `ki` start inside a unit, and the words of a
    // user dictionary are mostly names, which their endings follow after an
    // apostrophe.
    user_words_at_unit_boundaries: true,
    // On held-out sentences (issue #476), `KW1` and `KW2` on top of `TW*`
    // raised the recall of the boundaries between two letters from 81% to 85%
    // on UD Turkish-BOUN, from 85% to 90% on the news of UD Turkish-PUD, and
    // from 72% to 78% on UD Turkish-Kenet, which is not in the training data
    // (means over three seeds). `WD1` alone in their place gained much less, and
    // `QW*` on top of them only a larger model.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: true,
        unit_marks: false,
    },
    // A space is a word boundary in Turkish.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_turkish_is_listed() {
        check_listed(Language::Turkish, "turkish", "tr");
    }

    #[test]
    fn test_turkish_char_types() {
        let lang = Language::Turkish;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            // The dotted and the dotless i are letters by case, as are those
            // with a circumflex.
            ("azçğıiöşüâîû", "A"),
            ("AZÇĞIİÖŞÜÂÎÛ", "U"),
            (".,-%“”–", "P"),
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
