//! Classical Chinese, with the character types of [`chinese`](super::chinese).

use super::chinese::{TYPE_CODES, chinese_char_type_id};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Classical Chinese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "classical_chinese",
    code: "lzh",
    type_codes: TYPE_CODES,
    classify: chinese_char_type_id,
    rewrite: None,
    space_type_id: None,
    syllable_mark_type_id: None,
    // Words split inside runs of letters, so dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // On leave-one-document-out over the eight works of the UD
    // Classical_Chinese-Kyoto train split (issue #334), none of the groups
    // raised the best Word F1: `WC*` -0.06 points, `TW*` -0.01 and `QW*`
    // -0.02, each within one standard error. Kyoto's dev split shares most of
    // its works with train, so the choice was made on held-out works rather
    // than dev, where the groups did not help either.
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
    joint_spaces: false,
    // No word of UD Classical_Chinese-Kyoto has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_classical_chinese_is_listed() {
        check_listed(Language::ClassicalChinese, "classical_chinese", "lzh");
    }

    #[test]
    fn test_classical_chinese_char_types() {
        // Classical Chinese classifies with Chinese's table (#334): every
        // character gets the same type, and the codes are the same.
        let lang = Language::ClassicalChinese;
        assert_eq!(lang.type_codes(), Language::Chinese.type_codes());
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{2365C}', '\u{2A6DF}']) {
            assert_eq!(lang.char_type_id(c), Language::Chinese.char_type_id(c), "{c:?}");
        }
        assert_eq!(lang.char_type('不'), "F"); // Modern function-word list, kept
        assert_eq!(lang.char_type('之'), "C"); // Classical particle, not in the list
        assert_eq!(lang.char_type('學'), "C"); // CJK Unified
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('⺀'), "R"); // CJK Radicals Supplement (U+2E80)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        // CJK Extension B, above the BMP: "O", as for Chinese (U+2365C
        // occurs in the UD Classical_Chinese-Kyoto train split)
        assert_eq!(lang.char_type('\u{2365C}'), "O");
    }
}
