//! Attaching punctuation marks to the words next to them, as running text
//! does, in a corpus whose treebank puts spaces around them.

use super::{Line, Token};

/// Marks without a space before them.
const CLOSING: [&str; 8] = [",", ".", ":", ";", "?", "!", "...", ")"];
/// The mark without a space after it.
const OPENING: &str = "(";
const QUOTE: &str = "\"";

/// Removes the space before every closing mark and after every opening one
/// (issue #333).
///
/// UD Vietnamese-VTB has a space on both sides of every mark (`gia đình .`),
/// and a model trained on it never sees a boundary without a space. The
/// straight quotation marks of a line open and close by turns; with an odd
/// number of them, all stay as they are, since which one has no partner is
/// not known.
pub(super) fn attach<'a>(line: &[Token<'a>]) -> Line<'a> {
    let is_quote = |token: &&Token| token.word == QUOTE;
    let has_pairs = line.iter().filter(is_quote).count() % 2 == 0;
    let mut opens = vec![false; line.len()];
    let mut closes = vec![false; line.len()];
    let mut in_quotes = false;
    for (index, token) in line.iter().enumerate() {
        let quote = has_pairs && token.word == QUOTE;
        opens[index] = token.word == OPENING || (quote && !in_quotes);
        closes[index] = CLOSING.contains(&&*token.word) || (quote && in_quotes);
        in_quotes ^= quote;
    }
    line.iter()
        .enumerate()
        .filter(|(index, token)| {
            let after_opening = *index > 0 && opens[index - 1];
            let before_closing = closes.get(index + 1) == Some(&true);
            !(token.is_space() && (after_opening || before_closing))
        })
        .map(|(_, token)| token.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    #[test]
    fn test_attach() {
        let mut failures = Vec::new();
        for (sentence, expected) in [
            ("a| |,| |b| |...| |c| |.", "a|,| |b|...| |c|."),
            ("a| |(| |b| |)| |?| |!", "a| |(|b|)|?|!"),
            ("\"| |a| |\"| |b| |\"| |c| |\"", "\"|a|\"| |b| |\"|c|\""),
            // An odd number of quotation marks.
            ("\"| |a| |\"| |b| |\"| |c| |.", "\"| |a| |\"| |b| |\"| |c|."),
            // Other marks, and no space to remove.
            ("a| |-| |b|.", "a| |-| |b|."),
            ("(|a|)", "(|a|)"),
            // A word with a tag is found by its text.
            ("a/NOUN| |./PUNCT", "a/NOUN|./PUNCT"),
        ] {
            let attached = text(&attach(&line(&sentence.replace('|', "\t")))).replace('\t', "|");
            if attached != expected {
                failures.push(format!("{sentence}: {attached}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
