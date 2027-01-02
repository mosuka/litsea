//! The character classes that all languages share.

use unicode_normalization::char::is_combining_mark;

/// Type id of the "O" (Other) code. Shared by every language: index 0 of
/// every type-code table. Also used by the segmenter as the padding type id
/// (padding is intentionally indistinguishable from a real Other-class
/// character, matching the string representation).
pub(crate) const OTHER_TYPE_ID: u8 = 0;
/// Type id of the shared "P" (punctuation) code (index 1 in every table).
pub(super) const PUNCT_TYPE_ID: u8 = 1;
/// Type id of the shared "A" (Latin) code (index 2 in every table).
pub(crate) const LATIN_TYPE_ID: u8 = 2;
/// Type id of the shared "N" (digit) code (index 3 in every table).
pub(crate) const DIGIT_TYPE_ID: u8 = 3;

/// Classes shared by all languages, checked after the language-specific ones:
/// - "P" (id 1): CJK Symbols and Punctuation, without the iteration marks and
///   the other letters among them (`々`), + full-width punctuation
/// - "A" (id 2): ASCII and full-width Latin characters
/// - "N" (id 3): Digits (ASCII and full-width)
pub(super) fn punct_latin_digit(c: char) -> Option<u8> {
    match c {
        '\u{3000}'..='\u{3004}'
        | '\u{3007}'..='\u{3030}'
        | '\u{3036}'..='\u{303A}'
        | '\u{303D}'..='\u{303F}'
        | '\u{FF01}'..='\u{FF0F}'
        | '\u{FF1A}'..='\u{FF20}'
        | '\u{FF3B}'..='\u{FF40}'
        | '\u{FF5B}'..='\u{FF65}' => Some(PUNCT_TYPE_ID),
        'a'..='z' | 'A'..='Z' | 'ａ'..='ｚ' | 'Ａ'..='Ｚ' => Some(LATIN_TYPE_ID),
        '0'..='9' | '０'..='９' => Some(DIGIT_TYPE_ID),
        _ => None,
    }
}

/// Classifies a character that no class of a language has: a letter of
/// another script as a letter, and everything else as "O" (issue #591).
///
/// With "O" for both, as before, models learned from the symbols of their
/// training data to cut around every "O", and cut `Сергей` into its letters.
/// A letter that the language itself is written with and that is "O" on
/// purpose must not get here: the function of the language lists it.
///
/// - A small letter and a combining diacritical mark (U+0300..=U+036F) are "A"
///   (2).
/// - A capital, a letter without case, a sign on such a letter and the
///   zero-width non-joiner get `upper`.
/// - Letters that serve as symbols (`℃`, `ℓ`, `Ⓐ`, `🅰`, mathematical ones),
///   the marks on symbols, the variation selectors and the digits of other
///   scripts are "O" (0), and so is the zero-width joiner, which emoji have.
///
/// # Arguments
/// * `c` - The character.
/// * `upper` - The id of the language's "U", or [`LATIN_TYPE_ID`] if it has
///   none.
pub(super) fn other_script_type_id(c: char, upper: u8) -> u8 {
    let is_letter = c.is_alphabetic() || is_combining_mark(c) || c == '\u{200C}';
    if is_symbol(c) || !is_letter || c.is_numeric() {
        OTHER_TYPE_ID
    } else if c.is_lowercase() || matches!(c, '\u{0300}'..='\u{036F}') {
        LATIN_TYPE_ID
    } else {
        upper
    }
}

/// Returns whether a character is a symbol although Unicode calls it a letter,
/// such as `℃`, `Ⓐ`, `🅰` and the mathematical letters, or a mark on a symbol.
fn is_symbol(c: char) -> bool {
    matches!(
        c,
        '\u{20D0}'..='\u{20FF}'
            | '\u{2100}'..='\u{214F}'
            | '\u{24B6}'..='\u{24E9}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{1D400}'..='\u{1D7FF}'
            | '\u{1F100}'..='\u{1F1FF}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Returns whether a character is a capital letter (issue #599). Symbols
/// (`🅿`) and Roman numerals (`Ⅶ`), which Unicode calls uppercase too, are not.
pub(crate) fn is_capital_letter(c: char) -> bool {
    c.is_uppercase() && !is_symbol(c) && !c.is_numeric()
}

/// Returns whether a character is a small letter (issue #599). Symbols (`ⓐ`),
/// Roman numerals (`ⅶ`), the signs of ordinals (`º`), which also stand for a degree
/// (`25ºC`), and the letters in an exponent or an index (`ⁿ`) are not.
pub(crate) fn is_small_letter(c: char) -> bool {
    c.is_lowercase()
        && !is_symbol(c)
        && !c.is_numeric()
        && !matches!(c, 'ª' | 'º' | '\u{2070}'..='\u{209F}')
}

/// Returns whether a character code is a whitespace character, as
/// [`char::is_whitespace`] does for a character. U+3000 is the last one, so
/// one comparison rules out the letters of Japanese and Chinese. The ASCII space,
/// by far the most frequent, is found without the Unicode table.
#[inline]
pub(crate) fn is_space(code: u32) -> bool {
    code <= 0x3000
        && (code == u32::from(' ') || char::from_u32(code).is_some_and(char::is_whitespace))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_space() {
        for code in 0..=u32::from(char::MAX) + 1 {
            let expected = char::from_u32(code).is_some_and(char::is_whitespace);
            assert_eq!(is_space(code), expected, "U+{code:04X}");
        }
    }

    #[test]
    fn test_letters_with_case() {
        for c in "AÉЖΔＡẞ\u{10400}".chars() {
            assert!(is_capital_letter(c) && !is_small_letter(c), "{c:?}");
        }
        for c in "aéжδａßﬁ\u{10428}".chars() {
            assert!(is_small_letter(c) && !is_capital_letter(c), "{c:?}");
        }
        // Without case, or only in the Unicode tables
        for c in "1 あا한ⅦⅶⒶⓐ🅿🄰℃ℓ𝐀𝐚ªºⁿₐ\u{301}".chars() {
            assert!(!is_capital_letter(c) && !is_small_letter(c), "{c:?}");
        }
    }

    #[test]
    fn test_other_script_type_id() {
        const UPPER: u8 = 4;
        let all = |chars: &str, id| {
            for c in chars.chars() {
                assert_eq!(other_script_type_id(c, UPPER), id, "{c:?}");
            }
        };
        // Small letters, and the marks that stand on them
        all("сёδήազგéßﬁ\u{0301}\u{0308}", LATIN_TYPE_ID);
        // Capitals, letters without case, signs on them and the non-joiner
        all("СЁΔՀÉ", UPPER);
        all("字あアー々한ㄱกไשاकবத", UPPER);
        all("\u{093F}\u{094D}\u{09BE}\u{0E31}\u{05B8}\u{064E}\u{0F72}\u{200C}", UPPER);
        all("\u{20000}\u{10330}\u{13042}", UPPER);
        // Symbols, some of which are letters in Unicode, and marks on symbols
        all("€°→№™℃ℓ\u{2126}Ⓐⓩ😂🅰🇯𝐀\u{20E3}\u{FE0F}\u{200D}\u{E0100}", OTHER_TYPE_ID);
        // Digits and numbers of other scripts
        all("১٣३๕Ⅳ〇½", OTHER_TYPE_ID);
        // Punctuation, spaces and controls
        all("।¿\u{2009}\u{200B}\n\u{FFFD}\u{14E00}\u{10FFFF}", OTHER_TYPE_ID);
        // Without "U", all letters are "A".
        for c in "сСア\u{093F}".chars() {
            assert_eq!(other_script_type_id(c, LATIN_TYPE_ID), LATIN_TYPE_ID, "{c:?}");
        }
    }
}
