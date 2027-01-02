//! Abbreviations with a period after each of their letters (`U.S.`), which a corpus may
//! hardly have (issue #598).
//!
//! The Lao corpus has hundreds of sentences that end in a word in Latin letters and a
//! period, which is a word of its own, but only 15 words that end in such a letter and a
//! period. Models of some orders of its lines cut the last period of `U.S.` in the middle of
//! a sentence. The corpus has many abbreviations in capital letters alone (`FIFA`), so copies
//! of their sentences show where one with periods stands.

use super::abbreviations::{Place, places};
use super::random::Random;
use super::{Line, Token};

/// The most words that a sentence has to have to be copied. Some lines are whole
/// paragraphs, whose copies would change what the corpus has most of.
const MOST_WORDS: usize = 100;

/// Whether the word is an abbreviation of two to four capital letters, between two spaces.
/// At the end of a sentence, a period would be the full stop as well.
fn is_between_spaces(line: &Line, index: usize) -> bool {
    let word = &line[index].word;
    let is_space =
        |index: Option<usize>| index.and_then(|i| line.get(i)).is_some_and(Token::is_space);
    line.len() <= MOST_WORDS
        && (2..=4).contains(&word.len())
        && word.bytes().all(|byte| byte.is_ascii_uppercase())
        && is_space(index.checked_sub(1))
        && is_space(Some(index + 1))
        && index + 2 < line.len()
}

/// Returns two or three capital letters, in no order, each with a period: `Q.F.`. A model
/// learns nothing from random letters but that the last period belongs to the word.
fn word(random: &mut Random) -> String {
    let count = *random.choice(&[2, 2, 3]);
    (0..count)
        .flat_map(|_| [char::from(b'A' + random.below(26) as u8), '.'])
        .collect()
}

/// Makes copies of sentences that have an abbreviation in capital letters between two
/// spaces, with one that has periods in its place.
///
/// # Arguments
/// * `lines` - The corpus, with tags or without. The new word has the tag of the old one.
/// * `copies` - How many to make.
/// * `random` - The random choices.
///
/// # Errors
/// Returns a message if no sentence has a place for them.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let places: Vec<Place> = places(lines, is_between_spaces);
    if places.is_empty() {
        return Err(format!(
            "no sentence of up to {MOST_WORDS} words has an abbreviation of two to four capital \
             letters between two spaces"
        ));
    }
    let copy = |_| {
        let &(line, index) = random.choice(&places);
        let mut line = lines[line].clone();
        line[index] = Token::new(word(random), line[index].tag);
        line
    };
    Ok((0..copies).map(copy).collect())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::corpus::testing::line;

    #[test]
    fn test_word() {
        let random = &mut Random::new(0, "test");
        let words: Vec<String> = (0..1000).map(|_| word(random)).collect();
        let mut letters = BTreeSet::new();
        for word in &words {
            let of_word: Vec<&str> = word.split_terminator('.').collect();
            assert!(matches!(of_word.len(), 2 | 3) && word.ends_with('.'), "{word}");
            assert!(of_word.iter().all(|letter| letter.len() == 1), "{word}");
            letters.extend(word.bytes().filter(|&byte| byte != b'.'));
        }
        assert_eq!(letters, (b'A'..=b'Z').collect());
        // A third of them, give or take five standard deviations
        let long = words.iter().filter(|word| word.len() == 6).count();
        assert!((258..=408).contains(&long), "{long}");
    }

    #[test]
    fn test_additions() {
        for text in [
            "ຢູ່/ADP\t \tUN/NOUN\t \tແລະ/CCONJ\t \tEVFTA/NOUN\t \tກັບ/ADP",
            "ຢູ່\t \tUN\t \tແລະ\t \tEVFTA\t \tກັບ",
        ] {
            let lines = [line(text)];
            let new = additions(&lines, 50, &mut Random::new(0, "test")).unwrap();
            assert_eq!(new.len(), 50);
            for new in &new {
                // The word of five letters stays, as all others do.
                let changed: Vec<usize> =
                    (0..new.len()).filter(|&i| new[i] != lines[0][i]).collect();
                assert_eq!((changed, new[2].tag), (vec![2], lines[0][2].tag), "{new:?}");
                assert!(new[2].word.ends_with('.'), "{new:?}");
            }
            assert!(new.iter().any(|line| *line != new[0]));
        }
        // From every sentence that has a place
        let lines = ["ກ\t \tUN\t \tຂ", "ກ\t \tຂ", "ຂ\t \tEU\t \tກ"].map(line);
        let new = additions(&lines, 50, &mut Random::new(0, "test")).unwrap();
        let first: BTreeSet<&str> = new.iter().map(|line| &*line[0].word).collect();
        assert_eq!(first, BTreeSet::from(["ກ", "ຂ"]));
    }

    #[test]
    fn test_additions_without_a_place() {
        let long = ["ກ\t \tUN\t ", &"\tກ".repeat(MOST_WORDS)].concat();
        for text in [
            // At the start, at the end, and next to a word or a mark
            "UN\t \tກ",
            "ກ\t \tUN",
            "ກ\t \tUN\t ",
            "ກ\tUN\t \tກ",
            "ກ\t \tUN\tກ",
            "ກ\t \tUN\t.\t \tກ",
            // Not two to four capital letters
            "ກ\t \tU\t \tກ",
            "ກ\t \tUNHCR\t \tກ",
            "ກ\t \tUn\t \tກ",
            "ກ\t \tF1\t \tກ",
            "ກ\t \tກຂ\t \tກ",
            &long,
        ] {
            let message = additions(&[line(text)], 1, &mut Random::new(0, "test")).unwrap_err();
            let expected = "no sentence of up to 100 words has an abbreviation of two to four \
                            capital letters between two spaces";
            assert_eq!(message, expected, "{text}");
        }
        // With as many words as a sentence may have
        let most = long.rsplitn(5, '\t').last().unwrap();
        assert_eq!(line(most).len(), MOST_WORDS);
        assert!(additions(&[line(most)], 1, &mut Random::new(0, "test")).is_ok());
    }
}
