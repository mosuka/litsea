//! Emoji of several characters, inside which no word starts (issue #591).
//!
//! An emoji can be a sequence: with a skin tone (`👍🏽`), a variation selector
//! (`❤️`), a keycap (`1️⃣`), a tag (`🏴󠁧󠁢󠁳󠁣󠁴󠁿`), as two letters of a flag (`🇯🇵`) or
//! with zero-width joiners between its parts (`👩‍💻`). Training data has hardly
//! any, and the models see symbols in them, which most of them cut from one
//! another. So the segmenter decides the gaps inside a sequence, and the model
//! those between two emoji. The user dictionary comes first.
//!
//! The joiner also stands between the letters of some scripts (`ශ්‍රී`), where
//! it is not a place for a boundary either.

use unicode_normalization::char::is_combining_mark;

/// The zero-width joiner.
const ZWJ: char = '\u{200D}';

/// The variation selector after a symbol that is shown as an emoji.
const EMOJI_STYLE: char = '\u{FE0F}';

/// Whether a character makes an emoji of several characters. A sentence without
/// one has no gap for [`for_each_inner_gap`].
#[inline]
pub(crate) fn is_joiner(c: char) -> bool {
    c == ZWJ || is_flag_letter(c) || is_sign(c) || is_skin_tone(c) || is_tag(c)
}

/// Whether a sentence has a character for which [`is_joiner`] is true.
///
/// Nearly every sentence has none. So each pass but the last compares all the
/// characters without a branch, which the compiler turns into vector
/// instructions: the first with the lowest joiner, which comes after the
/// letters and marks of most languages, and the second with ranges that hold
/// every joiner.
///
/// # Arguments
/// * `codes` - The code points of the sentence.
pub(crate) fn has_joiner(codes: &[u32]) -> bool {
    codes.iter().fold(false, |any, &code| any | (code >= 0x200D))
        && codes.iter().fold(false, |any, &code| {
            any | (code == 0x200D) | (code == 0x20E3) | (code | 1 == 0xFE0F) | (code >= 0x1F1E6)
        })
        && codes.iter().any(|&code| char::from_u32(code).is_some_and(is_joiner))
}

/// Whether a character is a sign on the one before it, which can be a digit
/// (`1️⃣`) or a letter: the keycap or a variation selector for symbols.
fn is_sign(c: char) -> bool {
    matches!(c, '\u{20E3}' | EMOJI_STYLE | '\u{FE0E}')
}

/// Whether a character is a skin tone. One that does not stand behind an emoji is
/// a symbol of its own.
fn is_skin_tone(c: char) -> bool {
    matches!(c, '\u{1F3FB}'..='\u{1F3FF}')
}

/// Whether a character is a tag, some of which behind an emoji make it a flag.
fn is_tag(c: char) -> bool {
    matches!(c, '\u{E0020}'..='\u{E007F}')
}

/// Whether a character is in a block of symbols that has emoji.
fn is_symbol(c: char) -> bool {
    matches!(c, '\u{2190}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FAFF}')
}

/// Whether a character is one of the 26 letters two of which make a flag.
fn is_flag_letter(c: char) -> bool {
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}')
}

/// Whether a zero-width joiner next to a character joins it: a letter, a mark or
/// a symbol, and not a space or a punctuation mark, next to which a joiner has no
/// effect (`देश‍।`).
fn is_joinable(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c) || is_symbol(c) || is_tag(c)
}

/// Calls `f` with every gap of a sentence that is inside an emoji of several
/// characters, or next to a zero-width joiner between two letters.
///
/// # Arguments
/// * `chars` - The characters of the sentence.
/// * `f` - Receives the index of the character after the gap.
pub(crate) fn for_each_inner_gap(chars: impl IntoIterator<Item = char>, mut f: impl FnMut(usize)) {
    let mut before: Option<char> = None;
    // How many letters of flags stand in a row before the gap.
    let mut flag_letters = 0;
    for (index, c) in chars.into_iter().enumerate() {
        if let Some(before) = before {
            let is_inner = if is_flag_letter(c) {
                flag_letters % 2 == 1
            } else if is_sign(c) {
                !before.is_whitespace()
            } else if is_skin_tone(c) {
                matches!(before, EMOJI_STYLE | ZWJ) || is_symbol(before) && !is_skin_tone(before)
            } else if is_tag(c) {
                before == EMOJI_STYLE || is_symbol(before) || is_tag(before)
            } else if c == ZWJ {
                is_joinable(before)
            } else {
                before == ZWJ && is_joinable(c)
            };
            if is_inner {
                f(index);
            }
        }
        flag_letters = if is_flag_letter(c) { flag_letters + 1 } else { 0 };
        before = Some(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text with a `|` at every gap that is not inside an emoji.
    fn cut(text: &str) -> String {
        let mut inner = Vec::new();
        for_each_inner_gap(text.chars(), |gap| inner.push(gap));
        let mut result = String::new();
        for (index, c) in text.chars().enumerate() {
            if index > 0 && !inner.contains(&index) {
                result.push('|');
            }
            result.push(c);
        }
        result
    }

    #[test]
    fn test_no_gap_inside_an_emoji() {
        for emoji in [
            "👍🏽",
            "❤️",
            "☎\u{FE0E}",
            "1️⃣",
            "#⃣",
            "🇯🇵",
            "👩‍💻",
            "👨‍👩‍👧",
            "👩🏽‍⚕️",
            "🏳️‍🌈",
            "❤️‍🔥",
            "🏴\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}",
        ] {
            assert_eq!(cut(emoji), emoji);
            assert!(emoji.chars().any(is_joiner), "{emoji}");
        }
    }

    #[test]
    fn test_gaps_between_emoji() {
        assert_eq!(cut("👍👍"), "👍|👍");
        assert_eq!(cut("👍🏽👍🏽"), "👍🏽|👍🏽");
        assert_eq!(cut("🇯🇵🇫🇷🇩"), "🇯🇵|🇫🇷|🇩");
        assert_eq!(cut("🇯a🇵"), "🇯|a|🇵");
        assert_eq!(cut("10️⃣"), "1|0️⃣");
        assert_eq!(cut("a👍🏽b"), "a|👍🏽|b");
    }

    #[test]
    fn test_skin_tone_without_an_emoji() {
        // A colour and not the skin of an emoji
        assert_eq!(cut("は🏽で"), "は|🏽|で");
        assert_eq!(cut("、🏽 🏽"), "、|🏽| |🏽");
        assert_eq!(cut("🏻🏼"), "🏻|🏼");
        // Behind a hand with the sign for the style of emoji
        assert_eq!(cut("☝\u{FE0F}🏽"), "☝\u{FE0F}🏽");
        assert_eq!(cut("a\u{E0067}\u{E007F}"), "a|\u{E0067}\u{E007F}");
    }

    #[test]
    fn test_joiner_between_letters() {
        // Sinhala, and the sign before the joiner, which is no letter
        assert_eq!(cut("ශ්\u{200D}ර"), "ශ|්\u{200D}ර");
        // Next to a space or a mark it joins nothing.
        assert_eq!(cut("श\u{200D}।"), "श\u{200D}|।");
        assert_eq!(cut("श\u{200D} "), "श\u{200D}| ");
        assert_eq!(cut("(\u{200D}श"), "(|\u{200D}श");
        assert_eq!(cut(" \u{200D}श"), " |\u{200D}श");
        assert_eq!(cut(" \u{FE0F}"), " |\u{FE0F}");
    }

    #[test]
    fn test_has_joiner() {
        for c in '\0'..=char::MAX {
            let codes = ['a', c, 'b'].map(u32::from);
            assert_eq!(has_joiner(&codes), is_joiner(c), "{c:?}");
        }
        assert!(!has_joiner(&[]));
    }

    #[test]
    fn test_text_without_joiners() {
        for c in "aé字あ한。 ०\u{0301}\u{200C}\u{20DD}\u{FE0D}😂🅰\u{1F1E5}\u{1F200}".chars()
        {
            assert!(!is_joiner(c), "{c:?}");
        }
        for_each_inner_gap("Où ? 😂→字।".chars(), |gap| panic!("{gap}"));
        for_each_inner_gap("".chars(), |gap| panic!("{gap}"));
        for_each_inner_gap("\u{200D}".chars(), |gap| panic!("{gap}"));
    }
}
