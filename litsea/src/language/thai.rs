//! Thai.

use super::char_class::{
    DIGIT_TYPE_ID, LATIN_TYPE_ID, PUNCT_TYPE_ID, other_script_type_id, punct_latin_digit,
};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Thai.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "thai",
    code: "th",
    type_codes: TYPE_CODES,
    classify: thai_char_type_id,
    rewrite: None,
    space_type_id: Some(8),
    syllable_mark_type_id: None,
    // Words split inside runs of letters (64% of the gold boundaries), so
    // dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // On the UD Thai-TUD dev split, `WC*` made no difference beyond the
    // standard error (issue #332), so the model without them, which reads
    // fewer features, wins. `TW*` raised the best Word F1 by 4.76 points
    // (issue #336; the train split has only 148 distinct characters, so
    // character pairs carry little word knowledge), and `QW*` by 0.90 (issue
    // #343), each more than one standard error.
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: true,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    // No word of UD Thai-TUD has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

/// The type codes, in the order of their ids. Lao uses them too.
pub(super) const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "C", "L", "F", "M", "W"];

/// Character type classification for Thai, returning type ids.
///
/// The Thai classes follow where a character can sit in a word: in the
/// UD Thai-TUD train split, a leading vowel never ends a word, and no
/// following vowel or combining mark ever starts one (issue #332).
///
/// Type codes (ids per [`TYPE_CODES`]):
/// - "C" (4): Consonants (U+0E01..=U+0E2E)
/// - "L" (5): Leading vowels (U+0E40..=U+0E44)
/// - "F" (6): Following vowels (U+0E30, U+0E32, U+0E33, U+0E45)
/// - "M" (7): Combining marks: above and below vowels (U+0E31,
///   U+0E34..=U+0E3A), maitaikhu, tone marks, thanthakhat, nikhahit and
///   yamakkan (U+0E47..=U+0E4E)
/// - "W" (8): Horizontal whitespace (space, tab, NBSP), as in English
/// - "P" (1): Thai signs written apart from a syllable (U+0E2F paiyannoi,
///   U+0E3F baht, U+0E46 maiyamok, U+0E4F fongman, U+0E5A, U+0E5B), ASCII
///   punctuation and General Punctuation (U+2010..=U+2027), and the shared
///   punctuation of [`punct_latin_digit`]
/// - "N" (3): Thai digits (U+0E50..=U+0E59) and the shared digits
/// - "A" (2): Latin, via [`punct_latin_digit`], and the letters of other
///   scripts, via [`other_script_type_id`]
/// - "O" (0): Other (fallback)
fn thai_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E01}'..='\u{0E2E}' => 4,                           // "C"
        '\u{0E40}'..='\u{0E44}' => 5,                           // "L"
        '\u{0E30}' | '\u{0E32}' | '\u{0E33}' | '\u{0E45}' => 6, // "F"
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0E50}'..='\u{0E59}' => DIGIT_TYPE_ID,               // "N"
        // Thai signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0E2F}'
        | '\u{0E3F}'
        | '\u{0E46}'
        | '\u{0E4F}'
        | '\u{0E5A}'
        | '\u{0E5B}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or_else(|| other_script_type_id(c, LATIN_TYPE_ID)),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_thai_is_listed() {
        check_listed(Language::Thai, "thai", "th");
    }

    #[test]
    fn test_thai_char_types() {
        let lang = Language::Thai;
        assert_eq!(lang.char_type('\u{0E01}'), "C"); // ก, first consonant
        assert_eq!(lang.char_type('\u{0E2E}'), "C"); // ฮ, last consonant
        assert_eq!(lang.char_type('\u{0E40}'), "L"); // เ, leading vowel
        assert_eq!(lang.char_type('\u{0E44}'), "L"); // ไ, last leading vowel
        assert_eq!(lang.char_type('\u{0E30}'), "F"); // ะ, following vowel
        assert_eq!(lang.char_type('\u{0E32}'), "F"); // า
        assert_eq!(lang.char_type('\u{0E33}'), "F"); // ำ
        assert_eq!(lang.char_type('\u{0E45}'), "F"); // ๅ
        assert_eq!(lang.char_type('\u{0E31}'), "M"); // mai han-akat (above vowel)
        assert_eq!(lang.char_type('\u{0E34}'), "M"); // sara i (above vowel)
        assert_eq!(lang.char_type('\u{0E3A}'), "M"); // phinthu (below)
        assert_eq!(lang.char_type('\u{0E47}'), "M"); // maitaikhu
        assert_eq!(lang.char_type('\u{0E48}'), "M"); // mai ek (tone mark)
        assert_eq!(lang.char_type('\u{0E4C}'), "M"); // thanthakhat
        assert_eq!(lang.char_type('\u{0E4E}'), "M"); // yamakkan
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{0E50}'), "N"); // Thai digit zero
        assert_eq!(lang.char_type('\u{0E59}'), "N"); // Thai digit nine
        assert_eq!(lang.char_type('5'), "N"); // ASCII digit via shared fallback
        assert_eq!(lang.char_type('\u{0E2F}'), "P"); // paiyannoi
        assert_eq!(lang.char_type('\u{0E3F}'), "P"); // baht sign
        assert_eq!(lang.char_type('\u{0E46}'), "P"); // maiyamok
        assert_eq!(lang.char_type('\u{0E4F}'), "P"); // fongman
        assert_eq!(lang.char_type('\u{0E5A}'), "P"); // angkhankhu
        assert_eq!(lang.char_type('\u{0E5B}'), "P"); // khomut
        assert_eq!(lang.char_type('.'), "P"); // ASCII punctuation
        assert_eq!(lang.char_type('"'), "P"); // ASCII double quote
        // '@' is "P" for Thai, as for English (uniform ASCII punctuation)
        assert_eq!(lang.char_type('@'), "P");
        assert_eq!(lang.char_type('\u{2010}'), "P"); // Hyphen, first of the widened range
        assert_eq!(lang.char_type('\u{201C}'), "P"); // Left double quotation mark
        assert_eq!(lang.char_type('\u{2027}'), "P"); // Hyphenation point, last of the range
        assert_eq!(lang.char_type('\u{3002}'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('A'), "A"); // Latin via shared fallback
        assert_eq!(lang.char_type('\u{0E00}'), "O"); // Unassigned, before the Thai block
        assert_eq!(lang.char_type('\u{0E5C}'), "O"); // Unassigned, after the Thai block
        assert_eq!(lang.char_type('\u{2028}'), "O"); // Line separator, after the widened range
        assert_eq!(lang.char_type('\u{5B57}'), "A"); // A letter of another script
        for c in "СδשاकགĀéあ한\u{0301}\u{0E81}".chars() {
            assert_eq!(lang.char_type(c), "A", "{c:?}");
        }
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }
}
