//! English.

use super::char_class::{OTHER_TYPE_ID, punct_latin_digit};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of English.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "english",
    code: "en",
    type_codes: TYPE_CODES,
    classify: english_char_type_id,
    rewrite: None,
    space_type_id: Some(5),
    syllable_mark_type_id: None,
    // In the UD English-EWT test split 0.40% of the word boundaries fall
    // inside a unit, all contraction splits such as `do|n't` that the model
    // makes without a dictionary.
    user_words_at_unit_boundaries: true,
    // The types are dominated by one class (lowercase Latin) and the
    // whitespace already resolves most boundaries, so `WC*` adds noise rather
    // than information. On the dev split of UD r2.18, `TW*` raised the best
    // Word F1 by 0.18 points (issue #336) and `QW*` by 0.09 (issue #343), each
    // more than one standard error. On the test split, the model retrained
    // with `QW*` gained 0.01 points, for 14% more segmentation instructions
    // and twice the file size, so English does not use them. Their gain comes
    // with larger models: at the feature counts of the models trained without
    // them, they did not help.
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
    joint_spaces: false,
};

/// The type codes, in the order of their ids. Vietnamese uses them too.
pub(super) const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "U", "W", "Q"];

/// Character type classification for English, returning type ids.
///
/// Type codes (ids per [`TYPE_CODES`]):
/// - "U" (4): Uppercase Latin (A-Z, full-width Ａ-Ｚ) — sentence-initial
///   capitals, proper nouns, and acronyms correlate with boundaries
/// - "W" (5): Horizontal whitespace (space, tab, NBSP). Only U+0020 occurs
///   in training data; tab and NBSP share the id so pasted input inherits
///   space behavior instead of falling back to "O"
/// - "Q" (6): Apostrophe (U+0027 and U+2019) — the intra-token marker of
///   contractions and possessives (`do|n't`, `Google|'s`)
/// - "P" (1): ASCII punctuation except the apostrophe, plus General
///   Punctuation (dashes, typographic quotes, ellipsis) except U+2019.
///   Note this deliberately includes characters other languages leave as
///   "O" (e.g. '@'); CJK/full-width punctuation still maps to "P" via
///   [`punct_latin_digit`]
/// - "A" (2): Lowercase Latin (uppercase is intercepted by "U" above);
///   "N" (3): digits — both via [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
pub(super) fn english_char_type_id(c: char) -> u8 {
    match c {
        'A'..='Z' | 'Ａ'..='Ｚ' => 4, // "U"
        ' ' | '\t' | '\u{00A0}' => 5, // "W"
        '\'' | '\u{2019}' => 6,       // "Q"
        // ASCII punctuation minus the apostrophe (U+0027), plus General
        // Punctuation (U+2010..U+2027) minus the apostrophe (U+2019)
        '!'..='&'
        | '('..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2018}'
        | '\u{201A}'..='\u{2027}' => 1, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_english_is_listed() {
        check_listed(Language::English, "english", "en");
    }

    #[test]
    fn test_english_char_types() {
        let lang = Language::English;
        assert_eq!(lang.char_type('T'), "U"); // Uppercase
        assert_eq!(lang.char_type('Z'), "U"); // Uppercase (boundary)
        assert_eq!(lang.char_type('Ｔ'), "U"); // Full-width uppercase
        assert_eq!(lang.char_type('t'), "A"); // Lowercase
        assert_eq!(lang.char_type('ｔ'), "A"); // Full-width lowercase
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\''), "Q"); // Apostrophe (U+0027)
        assert_eq!(lang.char_type('\u{2019}'), "Q"); // Right single quotation mark
        assert_eq!(lang.char_type('.'), "P"); // Sentence-final punctuation
        assert_eq!(lang.char_type(','), "P"); // Comma
        assert_eq!(lang.char_type('-'), "P"); // Hyphen (EWT splits hyphenated compounds)
        assert_eq!(lang.char_type('"'), "P"); // ASCII double quote
        assert_eq!(lang.char_type('\u{201C}'), "P"); // Left double quotation mark
        assert_eq!(lang.char_type('\u{2018}'), "P"); // Left single quotation mark (not Q)
        assert_eq!(lang.char_type('\u{2014}'), "P"); // Em dash
        assert_eq!(lang.char_type('\u{2026}'), "P"); // Horizontal ellipsis
        assert_eq!(lang.char_type('$'), "P"); // Currency symbol
        // '@' is deliberately "P" for English (uniform ASCII punctuation),
        // unlike the other languages where it stays "O".
        assert_eq!(lang.char_type('@'), "P");
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('５'), "N"); // Full-width digit
        assert_eq!(lang.char_type('字'), "O"); // CJK ideograph is Other in English
        assert_eq!(lang.char_type('é'), "O"); // Accented Latin outside ASCII
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }
}
