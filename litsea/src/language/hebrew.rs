//! Hebrew: its character types, those of [`latin`](super::latin) with the
//! Hebrew letters and marks, and its settings.

use super::char_class::{LATIN_TYPE_ID, OTHER_TYPE_ID, PUNCT_TYPE_ID};
use super::english::TYPE_CODES;
use super::latin::latin_char_type_id;
use super::spec::LanguageSpec;
use crate::normalize::use_ascii_quotes;
use crate::packed_model::TemplateSet;

/// The settings of Hebrew.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "hebrew",
    code: "he",
    type_codes: TYPE_CODES,
    classify: hebrew_char_type_id,
    // The treebanks write `צה"ל` with the ASCII quotation mark, and other text
    // has a gershayim or a curly mark there. With these in place of it, the Word
    // F1 on the dev split of UD Hebrew-IAHLTwiki fell by 0.4 and 0.2 points
    // without the rewriting (issue #442).
    rewrite: Some(use_ascii_quotes),
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // About half of the nouns and names of the treebanks start inside a unit,
    // after a preposition or the article. A user word is still forced at the
    // edges of a unit only: with 269 nouns and names that the model does not
    // know, forcing them anywhere lowered the Word F1 on the dev split of UD
    // Hebrew-IAHLTwiki from 97.0% to 95.4%. The words are known to `KW1` and
    // `KW2` instead, which raised it to 97.7%: 390 of their 397 occurrences
    // were found, 344 without the dictionary.
    user_words_at_unit_boundaries: true,
    // On the dev splits of UD Hebrew-IAHLTwiki and -IAHLTknesset (issue #442),
    // the Word F1 of the segmentation model was 93.5% and 94.0% with `TW*`,
    // 95.2% and 95.9% with `WD1` too, and 97.0% and 96.7% with all three.
    // Without `WD1`, they fell by 0.3 and 0.5 points (standard errors 0.1 and
    // 0.2). `QW*` and `WC*` gained nothing beyond two standard errors, and
    // `QW*` made the model 1.5 times as large.
    //
    // The marks of `צה"ל` and `ג'ון` are in the units: without that, no such
    // word can be known, and in text of the Hebrew Wikipedia a prefix was cut
    // off 72% of the abbreviations that the training corpus has, instead of
    // 99.6%.
    // The Word F1 on the dev splits stayed within 0.1 points.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: true,
        kw: true,
        unit_marks: true,
    },
    // A space is a word boundary in Hebrew: no token of the treebanks contains
    // one.
    joint_spaces: false,
    separate_spaces: false,
    capitals_inside_words: true,
};

/// Character type classification for Hebrew, returning ids of English's
/// [`TYPE_CODES`].
///
/// - The Hebrew letters, which have no case, and the Yiddish digraphs are "A"
///   (2), as lowercase Latin letters are.
/// - The maqaf `־`, which joins words as a hyphen does, the paseq `׀`, the sof
///   pasuq `׃`, the geresh `׳` and the gershayim `״` are punctuation, "P" (1).
///
/// The vowel points and the accents stay "O" (0). A class for the final forms
/// of letters, one for the letters of the prefixes, or English's types changed
/// the Word F1 on held-out data by less than two standard errors (issue #442).
///
/// Everything else is classified by [`latin_char_type_id`].
fn hebrew_char_type_id(c: char) -> u8 {
    match c {
        '\u{05D0}'..='\u{05EA}' | '\u{05EF}'..='\u{05F2}' => LATIN_TYPE_ID,
        '\u{05BE}' | '\u{05C0}' | '\u{05C3}' | '\u{05F3}' | '\u{05F4}' => PUNCT_TYPE_ID,
        '\u{0590}'..='\u{05FF}' | '\u{FB1D}'..='\u{FB4F}' => OTHER_TYPE_ID,
        _ => latin_char_type_id(c),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_hebrew_is_listed() {
        check_listed(Language::Hebrew, "hebrew", "he");
    }

    #[test]
    fn test_hebrew_char_types() {
        let lang = Language::Hebrew;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for (letters, code) in [
            // Letters, with final forms, and the digraphs.
            ("אבלםןףץת\u{05EF}װײ", "A"),
            // Marks of Hebrew, and those of other scripts.
            ("\u{05BE}\u{05C0}\u{05C3}\u{05F3}\u{05F4}.,-–\"", "P"),
            ("'", "Q"),
            // Points and accents.
            ("\u{05B0}\u{05BC}\u{05C1}\u{05C2}\u{0591}\u{05C7}", "O"),
            // Letters with points in one character, as NFC does not leave them.
            ("\u{FB1D}\u{FB2A}\u{FB4F}", "O"),
            // Letters of other scripts, by case.
            ("рδ", "A"),
            ("РΔاक字\u{064E}", "U"),
            // The two marks of direction.
            ("\u{200E}\u{200F}", "O"),
            ("aé", "A"),
            ("ZÉ", "U"),
            ("09", "N"),
            (" \u{00A0}", "W"),
        ] {
            for ch in letters.chars() {
                assert_eq!(lang.char_type(ch), code, "{ch:?}");
            }
        }
    }
}
