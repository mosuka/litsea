//! Czech, with the character types of [`latin`](super::latin) and one for the
//! small letters with a diacritic.

use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Czech.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "czech",
    code: "cs",
    type_codes: TYPE_CODES,
    classify: czech_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // The treebanks have no boundary inside a unit but that after a number
    // (`53|letého`).
    user_words_at_unit_boundaries: true,
    // The base templates alone. The others gave the same scores on held-out data,
    // and segmentation models with them missed as many of the 778,757 cuts of a
    // rule for every space and mark in 6,000 paragraphs of the Czech Wikipedia:
    // between 77 and 82, against 81 (issue #430, means over ten models).
    templates: TemplateSet {
        wc: false,
        tw: false,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    // A space is a word boundary in Czech.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

/// The type codes, in the order of their ids: those of English, and "D".
const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "U", "W", "Q", "D"];

/// Type id of "D" (small letter with a diacritic) in [`TYPE_CODES`].
const DIACRITIC_TYPE_ID: u8 = 7;

/// Character type classification for Czech, returning ids of [`TYPE_CODES`].
///
/// A small Czech letter with a diacritic is "D" (7). Everything else is
/// classified by [`latin_char_type_id`], the letters of other languages (`ö`)
/// too. The models are trained on every sentence with its diacritics and
/// without, and this type tells the two kinds of text apart. On held-out data
/// (issue #430, means over ten models), it raised the Tagged Word F1 on UD
/// Czech-CAC from 97.90% to 98.02% and that on UD Czech-Poetry from 88.70% to
/// 88.93%, lowered that on news by 0.12 points (twice the standard error), and
/// left that on text without diacritics the same but for the noise.
fn czech_char_type_id(c: char) -> u8 {
    match c {
        'á' | 'č' | 'ď' | 'é' | 'ě' | 'í' | 'ň' | 'ó' | 'ř' | 'š' | 'ť' | 'ú' | 'ů' | 'ý' | 'ž' => {
            DIACRITIC_TYPE_ID
        }
        _ => latin_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_czech_is_listed() {
        check_listed(Language::Czech, "czech", "cs");
    }

    #[test]
    fn test_czech_char_types() {
        let lang = Language::Czech;
        assert_eq!(TYPE_CODES[DIACRITIC_TYPE_ID as usize], "D");
        assert_eq!(TYPE_CODES[..7], *Language::English.type_codes());
        for c in "áčďéěíňóřšťúůýž".chars() {
            assert_eq!(lang.char_type(c), "D", "{c}");
        }
        for c in "aczöłľ".chars() {
            assert_eq!(lang.char_type(c), "A", "{c}");
        }
        assert_eq!(lang.char_type('Č'), "U");
        assert_eq!(lang.char_type('Ž'), "U");
        assert_eq!(lang.char_type('-'), "P"); // The hyphen of `je-li`
        assert_eq!(lang.char_type('„'), "P"); // Quotation marks
        assert_eq!(lang.char_type('‚'), "P");
        assert_eq!(lang.char_type('»'), "P");
        assert_eq!(lang.char_type(' '), "W");
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('9'), "N");
        assert_eq!(lang.char_type('°'), "O");
    }
}
