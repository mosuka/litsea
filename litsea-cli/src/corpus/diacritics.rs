//! Adding the sentences of a corpus again without their diacritics.
//!
//! Some languages are often typed without diacritics: `s-a facut` for the
//! Romanian `s-a făcut`. A treebank has text with all of them, and a model
//! trained on it does not know the words without. On UD Romanian-RRT dev without
//! diacritics, such a model had a Tagged Word F1 of 86.1%, and one that was
//! trained on both forms of each sentence 93.9% (issue #466). Rewriting some of
//! the sentences instead costs accuracy on the text with diacritics.

use super::{Line, Token};

/// The letters with diacritics of a language, each with the one that is typed
/// for it.
pub(super) type Letters = [(char, char)];

/// The letters of Romanian, those with a cedilla (`ş`) of older text too.
pub(super) const ROMANIAN: &Letters = &[
    ('ă', 'a'),
    ('â', 'a'),
    ('î', 'i'),
    ('ș', 's'),
    ('ț', 't'),
    ('ş', 's'),
    ('ţ', 't'),
    ('Ă', 'A'),
    ('Â', 'A'),
    ('Î', 'I'),
    ('Ș', 'S'),
    ('Ț', 'T'),
    ('Ş', 'S'),
    ('Ţ', 'T'),
];

/// Returns a line without its diacritics, or `None` if it has none.
///
/// # Arguments
/// * `line` - The line. The tags stay as they are.
/// * `letters` - The letters to replace.
pub(super) fn strip<'a>(line: &Line<'a>, letters: &Letters) -> Option<Line<'a>> {
    let plain = |c: char| letters.iter().find(|(from, _)| *from == c).map_or(c, |(_, to)| *to);
    let mut changed = false;
    let tokens = line
        .iter()
        .map(|token| {
            let word: String = token.word.chars().map(plain).collect();
            if word == token.word {
                return token.clone();
            }
            changed = true;
            Token::new(word, token.tag)
        })
        .collect();
    changed.then_some(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    #[test]
    fn test_strip() {
        let stripped = |words: &str| strip(&line(words), ROMANIAN).map(|line| text(&line));
        assert_eq!(
            stripped("Și/CCONJ\t \ts-/PRON\ta/AUX\t \tfăcut/VERB\t \tașa/ADV\t./PUNCT"),
            Some("Si/CCONJ\t \ts-/PRON\ta/AUX\t \tfacut/VERB\t \tasa/ADV\t./PUNCT".to_string())
        );
        assert_eq!(stripped("ăâîșțşţĂÂÎȘȚŞŢ"), Some("aaiststAAISTST".to_string()));
        // The letters of other languages stay, and a line without diacritics is
        // not repeated.
        assert_eq!(stripped("ș\té"), Some("s\té".to_string()));
        assert_eq!(stripped("El/PRON\t \te/AUX\t \tcafé/NOUN"), None);
    }
}
