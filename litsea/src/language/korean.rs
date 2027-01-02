//! Korean.

use super::char_class::{LATIN_TYPE_ID, OTHER_TYPE_ID, other_script_type_id, punct_latin_digit};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Korean.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "korean",
    code: "ko",
    type_codes: TYPE_CODES,
    classify: korean_char_type_id,
    rewrite: None,
    space_type_id: None,
    syllable_mark_type_id: None,
    // In the UD Korean-GSD test split no word boundary falls inside a unit (a
    // whole eojeol).
    user_words_at_unit_boundaries: true,
    // The types are dominated by one class (uniform Hangul syllables) and the
    // whitespace already resolves most boundaries, so `WC*` adds noise rather
    // than information. On the dev split of UD r2.18, neither `TW*` (issue
    // #336) nor `QW*` (issue #343) raised the best Word F1 (-0.01 points
    // each).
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
    separate_spaces: false,
    capitals_inside_words: true,
};

/// The type codes, in the order of their ids.
const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "E", "SN", "SF", "J", "G", "H"];

/// Character type classification for Korean, returning type ids.
///
/// Type codes (ids per [`TYPE_CODES`]):
/// - "E" (4): High-frequency particles/endings (조사/어미: 은는을를의에)
/// - "SN" (5): Hangul Syllable without 받침 (e.g., 가, 나, 하)
/// - "SF" (6): Hangul Syllable with 받침 (e.g., 한, 글, 각)
/// - "J" (7): Hangul Jamo (U+1100..U+11FF)
/// - "G" (8): Hangul Compatibility Jamo (U+3130..U+318F)
/// - "H" (9): Hanja / CJK Ideographs (U+4E00..U+9FFF)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - Letters of other scripts are "A": see [`other_script_type_id`]
/// - "O" (0): Other (fallback), including the other Jamo and Hanja
fn korean_char_type_id(c: char) -> u8 {
    match c {
        // Overwhelmingly used as grammatical particles:
        // 은/는 (topic), 을/를 (object), 의 (possessive), 에 (locative)
        '은' | '는' | '을' | '를' | '의' | '에' => 4, // "E"
        // Hangul Syllables: (codepoint - 0xAC00) % 28 == 0 means no 받침
        // (final consonant)
        '\u{AC00}'..='\u{D7AF}' => {
            if (c as u32 - 0xAC00).is_multiple_of(28) {
                5 // "SN"
            } else {
                6 // "SF"
            }
        }
        '\u{1100}'..='\u{11FF}' => 7, // "J"
        '\u{3130}'..='\u{318F}' => 8, // "G"
        '\u{4E00}'..='\u{9FFF}' => 9, // "H"
        // Hangul Jamo Extended-A and -B, and the Hanja outside the basic block
        '\u{A960}'..='\u{A97F}'
        | '\u{D7B0}'..='\u{D7FF}'
        | '\u{2E80}'..='\u{2FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{3FFFF}' => OTHER_TYPE_ID,
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_korean_is_listed() {
        check_listed(Language::Korean, "korean", "ko");
    }

    #[test]
    fn test_korean_char_types() {
        let lang = Language::Korean;
        assert_eq!(lang.char_type('는'), "E"); // Particle (topic marker)
        assert_eq!(lang.char_type('은'), "E"); // Particle (topic marker)
        assert_eq!(lang.char_type('을'), "E"); // Particle (object marker)
        assert_eq!(lang.char_type('를'), "E"); // Particle (object marker)
        assert_eq!(lang.char_type('의'), "E"); // Particle (possessive)
        assert_eq!(lang.char_type('에'), "E"); // Particle (locative)
        assert_eq!(lang.char_type('가'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('나'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('하'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('한'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('글'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('각'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('ㄱ'), "G"); // Compatibility Jamo (consonant)
        assert_eq!(lang.char_type('ㅏ'), "G"); // Compatibility Jamo (vowel)
        assert_eq!(lang.char_type('ㅎ'), "G"); // Compatibility Jamo (last consonant)
        assert_eq!(lang.char_type('\u{1100}'), "J"); // Hangul Jamo (choseong kiyeok)
        assert_eq!(lang.char_type('\u{1161}'), "J"); // Hangul Jamo (jungseong a)
        assert_eq!(lang.char_type('漢'), "H"); // Hanja
        assert_eq!(lang.char_type('。'), "P"); // Punctuation (U+3002)
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('@'), "O"); // Other
        // The other Jamo and Hanja
        for c in "\u{A960}\u{D7B0}\u{D7FB}\u{2F00}㐂\u{FA19}𠮟".chars() {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        // Letters of other scripts, and of Latin ones with diacritics
        for c in "СδשاकไགกĀéあア々".chars() {
            assert_eq!(lang.char_type(c), "A", "{c:?}");
        }
    }
}
