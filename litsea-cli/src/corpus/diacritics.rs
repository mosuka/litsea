//! Adding the sentences of a corpus again without their diacritics.
//!
//! Some languages are often typed without diacritics: `s-a facut` for the
//! Romanian `s-a făcut`. A treebank has text with all of them, and a model
//! trained on it does not know the words without. On UD Romanian-RRT dev without
//! diacritics, such a model had a Tagged Word F1 of 86.1%, and one that was
//! trained on both forms of each sentence 93.9% (issue #466). Rewriting some of
//! the sentences instead costs accuracy on the text with diacritics. For Czech
//! (`prilis zlutoucky kun` for `příliš žluťoučký kůň`), the same made it 94.2%
//! instead of 78.6% on the news of UD Czech-PUD (issue #430), and for Polish
//! (`zolc` for `żółć`) 95.8% instead of 82.5% on those of UD Polish-PUD (issue
//! #464).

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

/// The letters of Czech.
pub(super) const CZECH: &Letters = &[
    ('á', 'a'),
    ('č', 'c'),
    ('ď', 'd'),
    ('é', 'e'),
    ('ě', 'e'),
    ('í', 'i'),
    ('ň', 'n'),
    ('ó', 'o'),
    ('ř', 'r'),
    ('š', 's'),
    ('ť', 't'),
    ('ú', 'u'),
    ('ů', 'u'),
    ('ý', 'y'),
    ('ž', 'z'),
    ('Á', 'A'),
    ('Č', 'C'),
    ('Ď', 'D'),
    ('É', 'E'),
    ('Ě', 'E'),
    ('Í', 'I'),
    ('Ň', 'N'),
    ('Ó', 'O'),
    ('Ř', 'R'),
    ('Š', 'S'),
    ('Ť', 'T'),
    ('Ú', 'U'),
    ('Ů', 'U'),
    ('Ý', 'Y'),
    ('Ž', 'Z'),
];

/// The letters of Polish.
pub(super) const POLISH: &Letters = &[
    ('ą', 'a'),
    ('ć', 'c'),
    ('ę', 'e'),
    ('ł', 'l'),
    ('ń', 'n'),
    ('ó', 'o'),
    ('ś', 's'),
    ('ź', 'z'),
    ('ż', 'z'),
    ('Ą', 'A'),
    ('Ć', 'C'),
    ('Ę', 'E'),
    ('Ł', 'L'),
    ('Ń', 'N'),
    ('Ó', 'O'),
    ('Ś', 'S'),
    ('Ź', 'Z'),
    ('Ż', 'Z'),
];

/// Returns a word as it is typed without its diacritics.
pub(super) fn plain(word: &str, letters: &Letters) -> String {
    word.chars()
        .map(|letter| {
            letters.iter().find(|(from, _)| *from == letter).map_or(letter, |(_, to)| *to)
        })
        .collect()
}

/// Returns a line without its diacritics, or `None` if it has none.
///
/// # Arguments
/// * `line` - The line. The tags stay as they are.
/// * `letters` - The letters to replace.
pub(super) fn strip<'a>(line: &Line<'a>, letters: &Letters) -> Option<Line<'a>> {
    let mut changed = false;
    let tokens = line
        .iter()
        .map(|token| {
            let word = plain(&token.word, letters);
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

        let stripped = |words: &str| strip(&line(words), CZECH).map(|line| text(&line));
        assert_eq!(
            stripped("příliš/ADV\t \tžluťoučký/ADJ\t \tkůň/NOUN"),
            Some("prilis/ADV\t \tzlutoucky/ADJ\t \tkun/NOUN".to_string())
        );
        assert_eq!(
            stripped("áčďéěíňóřšťúůýžÁČĎÉĚÍŇÓŘŠŤÚŮÝŽ"),
            Some("acdeeinorstuuyzACDEEINORSTUUYZ".to_string())
        );
        assert_eq!(stripped("ä\tľ"), None);

        let stripped = |words: &str| strip(&line(words), POLISH).map(|line| text(&line));
        assert_eq!(
            stripped("zrobił/VERB\tem/AUX\t \tżółć/NOUN"),
            Some("zrobil/VERB\tem/AUX\t \tzolc/NOUN".to_string())
        );
        assert_eq!(stripped("ąćęłńóśźżĄĆĘŁŃÓŚŹŻ"), Some("acelnoszzACELNOSZZ".to_string()));
        assert_eq!(stripped("š\tü"), None);
    }
}
