//! The character classes that all languages share.

/// Type id of the "O" (Other) code. Shared by every language: index 0 of
/// every type-code table. Also used by the segmenter as the padding type id
/// (padding is intentionally indistinguishable from a real Other-class
/// character, matching the string representation).
pub(crate) const OTHER_TYPE_ID: u8 = 0;
/// Type id of the shared "P" (punctuation) code (index 1 in every table).
pub(super) const PUNCT_TYPE_ID: u8 = 1;
/// Type id of the shared "A" (Latin) code (index 2 in every table).
pub(super) const LATIN_TYPE_ID: u8 = 2;
/// Type id of the shared "N" (digit) code (index 3 in every table).
pub(super) const DIGIT_TYPE_ID: u8 = 3;

/// Classes shared by all languages, checked after the language-specific ones:
/// - "P" (id 1): CJK Symbols and Punctuation + full-width punctuation
/// - "A" (id 2): ASCII and full-width Latin characters
/// - "N" (id 3): Digits (ASCII and full-width)
pub(super) fn punct_latin_digit(c: char) -> Option<u8> {
    match c {
        '\u{3000}'..='\u{303F}'
        | '\u{FF01}'..='\u{FF0F}'
        | '\u{FF1A}'..='\u{FF20}'
        | '\u{FF3B}'..='\u{FF40}'
        | '\u{FF5B}'..='\u{FF65}' => Some(PUNCT_TYPE_ID),
        'a'..='z' | 'A'..='Z' | 'ａ'..='ｚ' | 'Ａ'..='Ｚ' => Some(LATIN_TYPE_ID),
        '0'..='9' | '０'..='９' => Some(DIGIT_TYPE_ID),
        _ => None,
    }
}
