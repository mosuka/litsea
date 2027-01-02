//! Words of other scripts, which a corpus may hardly have (issue #591).
//!
//! In every language, letters of another script that stand next to each other are
//! one word, as `Сергей` is in an English sentence. The segmenter gives them the
//! character types of Latin letters, and a model learns from those of its corpus that
//! they belong together. The corpora of Thai, Classical Chinese and Classical Tibetan
//! have next to none, and models trained on them alone cut such words. Those of Chinese
//! and Cantonese have them, but few stand before `是`, and a model joins the two, and none
//! after `呢`, and a model cuts them there (issue #594).

use super::abbreviations::{Place, places};
use super::random::Random;
use super::{Line, Token};

use litsea::Upos;

/// The first and the last of the small letters of a script.
type Script = (char, char);

const LATIN: Script = ('a', 'z');
const CYRILLIC: Script = ('а', 'я');
const GREEK: Script = ('α', 'ω');
const HEBREW: Script = ('\u{05D0}', '\u{05EA}');
const ARABIC: Script = ('\u{0627}', '\u{063A}');

/// Scripts for the words in text of a language with Latin letters.
pub(super) const NOT_LATIN: &[Script] = &[CYRILLIC, GREEK, HEBREW, ARABIC];

/// Scripts for the words in text of a language with letters of its own.
const SCRIPTS: &[Script] = &[LATIN, CYRILLIC, GREEK, HEBREW, ARABIC];

/// The most words that a sentence has to have to be copied. Some lines are whole
/// chapters, whose copies would change what the corpus has most of.
const MOST_WORDS: usize = 100;

/// Returns two to ten letters of one of some scripts, in no order, of which the first
/// is a capital if the script has any: `Ухнп`. Random letters leave a model nothing
/// to learn but their types, which the letters of all other scripts have, too.
pub(super) fn word(scripts: &[Script], random: &mut Random) -> String {
    let &(first, last) = random.choice(scripts);
    let count = (u32::from(last) - u32::from(first) + 1) as usize;
    let letter = |random: &mut Random| {
        let letter = u32::from(first) + random.below(count) as u32;
        char::from_u32(letter).expect("a letter")
    };
    let capital = letter(random).to_uppercase();
    let others = (0..1 + random.below(9)).map(|_| letter(random));
    capital.chain(others).collect()
}

/// Returns whether a word put at `index` has no digit and no letter of another script
/// right before or after it. A treebank keeps `160cm` and `3D` whole, and a boundary
/// there would teach a model to cut them (issue #594).
fn stands_apart(line: &Line, index: usize) -> bool {
    let is_near = |c: char| {
        let small = c.to_lowercase().next().unwrap_or(c);
        c.is_numeric() || SCRIPTS.iter().any(|&(first, last)| (first..=last).contains(&small))
    };
    let before = index.checked_sub(1).and_then(|i| line[i].word.chars().next_back());
    let after = line.get(index + 1).and_then(|token| token.word.chars().next());
    !before.is_some_and(is_near) && !after.is_some_and(is_near)
}

/// Makes copies of sentences with a word of another script in the place of a noun or a
/// name, where it [stands apart](stands_apart). Three in ten have no capital.
///
/// # Arguments
/// * `lines` - The corpus, with tags.
/// * `copies` - How many to make.
/// * `tag` - The tag of the words: the one that the corpus gives to those it has.
/// * `mark` - A mark that the language has between syllables. Half of the words get it.
/// * `random` - The random choices.
///
/// # Errors
/// Returns a message if no sentence has a place for them.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    tag: Upos,
    mark: Option<char>,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let places = places(lines, |line, index| {
        line.len() <= MOST_WORDS && matches!(line[index].tag, Some(Upos::NOUN | Upos::PROPN))
    });
    let fits = |&(line, index): &Place| stands_apart(&lines[line], index);
    if !places.iter().any(fits) {
        return Err(format!(
            "no sentence of up to {MOST_WORDS} words has a noun or a name that stands apart from \
             digits and words of other scripts"
        ));
    }
    let copy = |_| {
        // Few places do not fit, so the first choice nearly always does.
        let (line, index) = loop {
            let place = *random.choice(&places);
            if fits(&place) {
                break place;
            }
        };
        let mut line = lines[line].clone();
        let mut word = word(SCRIPTS, random);
        if random.chance(0.3) {
            word = word.to_lowercase();
        }
        word.extend(mark.filter(|_| random.chance(0.5)));
        line[index] = Token::new(word, Some(tag));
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
        let words: Vec<String> = (0..2000).map(|_| word(SCRIPTS, random)).collect();
        let lengths: BTreeSet<usize> = words.iter().map(|word| word.chars().count()).collect();
        assert_eq!(lengths, (2..=10).collect());
        let mut letters = BTreeSet::new();
        for word in &words {
            let small = word.to_lowercase();
            // All the letters of a word are of one script.
            let script = SCRIPTS.iter().position(|&(first, last)| {
                small.chars().all(|c| (first..=last).contains(&c) || (last == 'ω' && c == 'ς'))
            });
            let script = script.unwrap_or_else(|| panic!("{word}"));
            // The first is a capital, in the scripts that have them.
            let first = word.chars().next().unwrap();
            assert_eq!(first.is_uppercase(), script < 3, "{word}");
            assert!(!word.chars().skip(1).any(char::is_uppercase), "{word}");
            letters.extend(small.chars());
        }
        for &(first, last) in SCRIPTS {
            assert!(letters.contains(&first) && letters.contains(&last), "{first} {last}");
        }
        assert!((0..200).all(|_| !word(NOT_LATIN, random).is_ascii()));
    }

    #[test]
    fn test_additions() {
        let long = vec!["甲/NOUN"; MOST_WORDS + 1].join("\t");
        let lines =
            ["子/NOUN\t曰/VERB", "孔子/PROPN\t行/VERB\t也/PART", "行/VERB", &long].map(line);
        let mut kinds = BTreeSet::new();
        for new in additions(&lines, 500, Upos::X, None, &mut Random::new(0, "test")).unwrap() {
            // The first two sentences, with another name
            let own = lines.iter().position(|own| own.len() == new.len() && own[1..] == new[1..]);
            let own = own.unwrap_or_else(|| panic!("{new:?}"));
            let word = &new[0].word;
            assert!(own < 2 && *word != lines[own][0].word, "{new:?}");
            assert_eq!(new[0].tag, Some(Upos::X));
            assert!(word.chars().count() >= 2 && word.chars().all(char::is_alphabetic), "{word}");
            kinds.insert((own, word.is_ascii(), word.chars().any(char::is_uppercase)));
        }
        assert_eq!(kinds.len(), 8, "{kinds:?}");
    }

    #[test]
    fn test_additions_with_a_mark() {
        let lines = [line("བླ་མ་/NOUN\tལ་/ADP")];
        let new =
            additions(&lines, 400, Upos::PROPN, Some('\u{0F0B}'), &mut Random::new(0, "test"))
                .unwrap();
        let with_mark = new.iter().filter(|line| line[0].word.ends_with('\u{0F0B}')).count();
        // Five standard deviations, of 10 each
        assert!((150..=250).contains(&with_mark), "{with_mark}");
        assert!(
            new.iter()
                .all(|line| line[0].word.chars().filter(|&c| c == '\u{0F0B}').count() < 2)
        );
    }

    #[test]
    fn test_additions_without_a_place() {
        let long = vec!["甲/NOUN"; MOST_WORDS + 1].join("\t");
        let lines = ["行/VERB", &long].map(line);
        let message =
            additions(&lines, 1, Upos::PROPN, None, &mut Random::new(0, "test")).unwrap_err();
        let expected = "no sentence of up to 100 words has a noun or a name that stands apart \
                        from digits and words of other scripts";
        assert_eq!(message, expected);
        let lines = [line("5/NUM\t月/NOUN\t來/VERB")];
        let message = additions(&lines, 1, Upos::X, None, &mut Random::new(0, "test")).unwrap_err();
        assert_eq!(message, expected);
    }

    #[test]
    fn test_additions_stand_apart() {
        // In these, only `乙` is not next to a digit or a letter of another script.
        for text in [
            "5/NUM\t甲/NOUN\t和/CCONJ\t乙/NOUN",
            "乙/NOUN\t和/CCONJ\t甲/NOUN\t２/NUM\t。/PUNCT",
            "3D/X\t甲/NOUN\t和/CCONJ\t乙/NOUN",
            "Сергей/X\t甲/NOUN\t和/CCONJ\t乙/NOUN",
            "乙/NOUN\t和/CCONJ\t甲/NOUN\tאב/X",
        ] {
            let lines = [line(text)];
            let own = &lines[0];
            let index = own.iter().position(|token| token.word == "乙").unwrap();
            for new in additions(&lines, 100, Upos::X, None, &mut Random::new(0, "test")).unwrap() {
                let changed: Vec<usize> = (0..own.len()).filter(|&i| new[i] != own[i]).collect();
                assert_eq!(changed, [index], "{new:?}");
            }
        }
        // A space between them, or a number in the letters of the language, is no matter.
        for text in ["5/NUM\t \t甲/NOUN", "五/NUM\t甲/NOUN", "「/PUNCT\t甲/NOUN\t」/PUNCT"] {
            assert!(
                additions(&[line(text)], 1, Upos::X, None, &mut Random::new(0, "test")).is_ok(),
                "{text}"
            );
        }
    }
}
