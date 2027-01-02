//! Japanese.

use super::char_class::{
    LATIN_TYPE_ID, OTHER_TYPE_ID, PUNCT_TYPE_ID, other_script_type_id, punct_latin_digit,
};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Japanese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "japanese",
    code: "ja",
    type_codes: TYPE_CODES,
    classify: japanese_char_type_id,
    rewrite: None,
    space_type_id: None,
    syllable_mark_type_id: None,
    // Words split inside runs of letters (83% of the gold boundaries), so
    // dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // On the dev split of UD r2.18, `TW*` raised the best Word F1 by 0.26
    // points, more than one standard error (issue #336), and `QW*` did not
    // help (-0.11, issue #343).
    templates: TemplateSet {
        wc: true,
        tw: true,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    // No word of UD Japanese-GSD has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

/// The type codes, in the order of their ids.
const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "M", "H", "I", "K"];

/// Character type classification for Japanese, returning type ids.
///
/// Type codes (ids per [`TYPE_CODES`]):
/// - "M" (4): Kanji numbers (一二三四五六七八九十百千万億兆)
/// - "H" (5): Kanji (CJK Unified Ideographs, U+4E00..=U+9FFF, plus 々〆ヵヶ)
/// - "I" (6): Hiragana
/// - "K" (7): Katakana (full-width and half-width)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - Letters of other scripts are "A": see [`other_script_type_id`]
/// - "O" (0): Other (fallback), including the other kanji and kana
fn japanese_char_type_id(c: char) -> u8 {
    match c {
        '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十' | '百' | '千'
        | '万' | '億' | '兆' => 4, // "M"
        // CJK Unified Ideographs (U+4E00..=U+9FFF) plus 々〆ヵヶ
        '\u{4E00}'..='\u{9FFF}' | '々' | '〆' | 'ヵ' | 'ヶ' => 5, // "H"
        // ぁ-ん
        '\u{3041}'..='\u{3093}' => 6, // "I"
        // ァ-ヴ, ー, half-width ｱ-ﾝ and ﾞﾟ
        '\u{30A1}'..='\u{30F4}' | 'ー' | '\u{FF71}'..='\u{FF9D}' | 'ﾞ' | 'ﾟ' => 7, // "K"
        // The other iteration marks
        '\u{3031}'..='\u{3035}' | '\u{303B}' | '\u{303C}' => PUNCT_TYPE_ID,
        // Kanji beyond the basic block, and the other kana
        '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{3FFFF}'
        | '\u{3040}'..='\u{30FF}'
        | '\u{31F0}'..='\u{31FF}'
        | '\u{FF66}'..='\u{FF9F}'
        | '\u{1AFF0}'..='\u{1B16F}' => OTHER_TYPE_ID,
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_japanese_is_listed() {
        check_listed(Language::Japanese, "japanese", "ja");
    }

    #[test]
    fn test_japanese_char_types() {
        let lang = Language::Japanese;
        assert_eq!(lang.char_type('三'), "M"); // Kanji number
        assert_eq!(lang.char_type('千'), "M"); // Kanji number (boundary)
        assert_eq!(lang.char_type('万'), "M"); // Kanji number (large unit)
        assert_eq!(lang.char_type('億'), "M"); // Kanji number (large unit)
        assert_eq!(lang.char_type('漢'), "H"); // Kanji
        assert_eq!(lang.char_type('々'), "H"); // Iteration mark
        assert_eq!(lang.char_type('あ'), "I"); // Hiragana
        assert_eq!(lang.char_type('ア'), "K"); // Katakana
        assert_eq!(lang.char_type('ー'), "K"); // Prolonged sound mark
        assert_eq!(lang.char_type('ｱ'), "K"); // Half-width Katakana
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('、'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('「'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('ａ'), "A"); // Full-width Latin
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('５'), "N"); // Full-width digit
        assert_eq!(lang.char_type('@'), "O"); // Other
        // Kanji outside the basic block, radicals and the other kana
        for c in "\u{2F00}㐂\u{FA19}𠮟ゔゝゞヷヽㇰｦ\u{1B001}".chars() {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        // The other iteration marks
        for c in "〱〵〻〼".chars() {
            assert_eq!(lang.char_type(c), "P", "{c:?}");
        }
        // Letters of other scripts, and of Latin ones with diacritics
        for c in "СδשاकไགกĀé한\u{0301}".chars() {
            assert_eq!(lang.char_type(c), "A", "{c:?}");
        }
    }

    #[test]
    fn test_japanese_kanji_range_covers_full_cjk_block() {
        // #130: the Japanese classifier previously stopped at U+9FA0 while
        // Chinese and Korean already covered the full CJK Unified
        // Ideographs block (U+4E00..=U+9FFF). Pin the full range for all
        // three languages so they can't drift apart again.
        assert_eq!(Language::Japanese.char_type('\u{9FA0}'), "H"); // old upper bound
        assert_eq!(Language::Japanese.char_type('\u{9FA1}'), "H"); // 龡, first newly-included
        assert_eq!(Language::Japanese.char_type('\u{9FFF}'), "H"); // 鿿, block end

        assert_eq!(Language::Chinese.char_type('\u{9FA1}'), "C");
        assert_eq!(Language::Korean.char_type('\u{9FA1}'), "H");
    }
}
