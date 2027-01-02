//! Chinese, Simplified and Traditional.

use super::char_class::{
    LATIN_TYPE_ID, OTHER_TYPE_ID, PUNCT_TYPE_ID, other_script_type_id, punct_latin_digit,
};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Chinese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "chinese",
    code: "zh",
    type_codes: TYPE_CODES,
    classify: chinese_char_type_id,
    rewrite: None,
    space_type_id: None,
    syllable_mark_type_id: None,
    // Words split inside runs of letters, so dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // On the dev split of UD r2.18, neither `TW*` (-0.14 points, issue #336)
    // nor `QW*` (-0.16, issue #343) raised the best Word F1.
    templates: TemplateSet {
        wc: true,
        tw: false,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    // No word of UD Chinese-GSD has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

/// The type codes, in the order of their ids. Classical Chinese and
/// Cantonese use them too.
pub(super) const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "F", "C", "X", "R", "B"];

/// Character type classification for Chinese, returning type ids. Classical
/// Chinese uses it too: a list of Classical function words in place of the
/// modern one in "F" did not change quality on held-out works of UD
/// Classical_Chinese-Kyoto (issue #334).
///
/// Type codes (ids per [`TYPE_CODES`]):
/// - "F" (4): High-frequency function words (虚词: 的了在是和不也 etc.)
/// - "C" (5): CJK Unified Ideographs (U+4E00..U+9FFF)
/// - "X" (6): CJK Extension A (U+3400..U+4DBF)
/// - "R" (7): CJK Radicals and Kangxi Radicals (U+2E80..U+2FDF)
/// - "B" (8): Bopomofo (Zhuyin)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - Letters of other scripts are "A": see [`other_script_type_id`]
/// - "O" (0): Other (fallback), including the ideographs outside these blocks
pub(super) fn chinese_char_type_id(c: char) -> u8 {
    match c {
        // High-frequency function words (虚词): structural particles,
        // aspect/modal particles, conjunctions, prepositions, and common
        // grammatical verbs/adverbs
        '的' | '地' | '得' | '了' | '着' | '过' | '吗' | '呢' | '吧' | '啊' | '嘛' | '和'
        | '与' | '或' | '但' | '而' | '且' | '及' | '在' | '从' | '到' | '把' | '被' | '对'
        | '向' | '给' | '是' | '有' | '不' | '也' | '都' | '就' | '要' | '会' | '能' | '可' =>
        {
            4 // "F"
        }
        '\u{4E00}'..='\u{9FFF}' => 5, // "C"
        '\u{3400}'..='\u{4DBF}' => 6, // "X"
        '\u{2E80}'..='\u{2FDF}' => 7, // "R"
        // Bopomofo + Bopomofo Extended
        '\u{3100}'..='\u{312F}' | '\u{31A0}'..='\u{31BF}' => 8, // "B"
        // The iteration marks (`々`) and the like
        '\u{3005}' | '\u{3006}' | '\u{3031}'..='\u{3035}' | '\u{303B}' | '\u{303C}' => {
            PUNCT_TYPE_ID
        }
        // Compatibility ideographs, and those outside the BMP
        '\u{2FE0}'..='\u{2FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}' => {
            OTHER_TYPE_ID
        }
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_chinese_is_listed() {
        check_listed(Language::Chinese, "chinese", "zh");
    }

    #[test]
    fn test_chinese_char_types() {
        let lang = Language::Chinese;
        assert_eq!(lang.char_type('的'), "F"); // Function word (structural particle)
        assert_eq!(lang.char_type('了'), "F"); // Function word (aspect particle)
        assert_eq!(lang.char_type('在'), "F"); // Function word (preposition)
        assert_eq!(lang.char_type('是'), "F"); // Function word (verb)
        assert_eq!(lang.char_type('中'), "C"); // CJK Unified (not a function word)
        assert_eq!(lang.char_type('国'), "C"); // CJK Unified
        assert_eq!(lang.char_type('人'), "C"); // CJK Unified
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('⺀'), "R"); // CJK Radicals Supplement (U+2E80)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // Chinese punctuation (U+3002)
        assert_eq!(lang.char_type('，'), "P"); // Full-width comma (U+FF0C)
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('@'), "O"); // Other
        // Ideographs outside the blocks above
        for c in "\u{FA19}𠮷\u{2F800}".chars() {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        // Iteration marks and the like
        for c in "々〆〱〻".chars() {
            assert_eq!(lang.char_type(c), "P", "{c:?}");
        }
        // Letters of other scripts, and of Latin ones with diacritics
        for c in "СδשاकไགกĀéあア한".chars() {
            assert_eq!(lang.char_type(c), "A", "{c:?}");
        }
    }
}
