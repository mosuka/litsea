//! Adding sentences that end with a short name.
//!
//! The sentences for the abbreviations of a language show many short words
//! with a period that stays, and a model sees only the three characters before
//! the period. It learns that a period stays with a short capitalized word, so
//! it leaves that of `We met Ed. They left.` in its word as well.
//! The sentences that `abbreviations` adds after words like each abbreviation
//! do not cover this, as hardly any of those words is a name. At the end of the
//! paragraphs of the Wikipedia, models cut the period after a name of two or
//! three letters in 72.6% (Portuguese) to 95.8% (English) of the places, and
//! with the sentences of this module in 80.6% to 97.1%. The share of the
//! abbreviations of the tables that stay whole fell by 0.2 points at most, and
//! that of the initials by 0.6 (both in English). These are means over eight
//! seeds (issue #536).
//!
//! The sentences are those of the corpus that have such a name inside, cut off
//! after it. Treebanks write some abbreviations with and without their period
//! (`Jr`, `Dec`, `St`) and tag them as names too. To cut the period after one
//! of these would teach the opposite, so a word that the corpus also has with a
//! period is left out, and so are one without a vowel (`Rt`, `Sp`, `Pd`) and the
//! first part of a compound (`Ex-Minister`).

use std::collections::HashSet;

use litsea::Upos;

use super::abbreviations::{Group, has_stem, is_before_capitalized, places};
use super::random::Random;
use super::{Line, Token};

/// Makes sentences that end with a name of two or three letters.
///
/// Half of them end with one of two letters, if the corpus has any: the
/// treebanks have few of these, and models fail on them more often. In English
/// they are copies of a few sentences. To copy each of them ten times at most
/// did not help models with other names (issue #536).
///
/// # Arguments
/// * `lines` - The corpus.
/// * `copies` - How many sentences to add.
/// * `tags` - The tags of the words that count as names.
/// * `abbreviations` - The abbreviations of the language, which are no names.
/// * `tagged` - Whether the words of the corpus have tags. If not, their form
///   alone tells which are names.
/// * `random` - Makes the choices.
///
/// # Returns
/// The sentences to add.
///
/// # Errors
/// Returns a message if no sentence has such a name.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    tags: &[Upos],
    abbreviations: &[Group],
    tagged: bool,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let with_period: HashSet<&str> = lines
        .iter()
        .flatten()
        .filter_map(|token| token.word.strip_suffix('.'))
        .collect();
    let names = |letters| {
        places(lines, |line, index| {
            let is_name = if tagged {
                is_short_name(line, index, letters, tags)
            } else {
                index > 1
                    && is_short_and_capitalized(&line[index].word, letters)
                    && !is_before_capitalized(line, index)
            };
            let word = &*line[index].word;
            is_name
                && line[index - 1].is_whitespace()
                && is_at_word_end(line, index)
                && has_vowel(word)
                && !with_period.contains(word)
                && !has_stem(abbreviations, word)
        })
    };
    let kinds: Vec<Vec<_>> =
        [names(2), names(3)].into_iter().filter(|kind| !kind.is_empty()).collect();
    if kinds.is_empty() {
        return Err("no sentence has a name of two or three letters".to_string());
    }
    let added = (0..copies).map(|n| {
        let &(line, index) = random.choice(&kinds[n % kinds.len()]);
        let mut tokens = lines[line][..=index].to_vec();
        tokens.push(Token::new(".", tagged.then_some(Upos::PUNCT)));
        tokens
    });
    Ok(added.collect())
}

/// Whether a space or a mark such as a comma follows a word, and not the rest
/// of a compound (`Ex-Minister`, `Hip-Hop`).
fn is_at_word_end(line: &Line<'_>, index: usize) -> bool {
    line.get(index + 1).is_none_or(|next| {
        next.is_whitespace() || next.word.starts_with([',', '.', ';', ':', '!', '?'])
    })
}

/// Whether a word inside a sentence is a name of so many letters, and not the
/// first part of a longer one (`Van Gaal`).
///
/// # Arguments
/// * `line` - The sentence.
/// * `index` - Where the word is in it.
/// * `letters` - The number of letters.
/// * `tags` - The tags of the words that count as names.
pub(super) fn is_short_name(line: &Line<'_>, index: usize, letters: usize, tags: &[Upos]) -> bool {
    index > 1
        && line[index].tag.is_some_and(|tag| tags.contains(&tag))
        && is_short_and_capitalized(&line[index].word, letters)
        && line.get(index + 2).is_none_or(|next| next.tag != Some(Upos::PROPN))
}

/// Whether a word has a letter other than the consonants of English. The words
/// without one are abbreviations, units or codes, not names.
fn has_vowel(word: &str) -> bool {
    word.chars().any(|c| !"bcdfghjklmnpqrstvwxz".contains(c.to_ascii_lowercase()))
}

/// Whether a word has so many letters, the first of them alone a capital.
fn is_short_and_capitalized(word: &str, letters: usize) -> bool {
    word.chars().count() == letters
        && word.starts_with(char::is_uppercase)
        && word.chars().skip(1).all(char::is_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    const TWO: &str = "We/PRON| |met/VERB| |Jo/PROPN| |there/ADV|./PUNCT";
    const THREE: &str = "The/DET| |Cup/PROPN| |began/VERB|./PUNCT";
    const NAMES: &[Upos] = &[Upos::PROPN];

    /// Makes sentences from lines whose words are separated by `|`.
    fn added(sentences: &[&str], copies: usize, tags: &[Upos]) -> Result<Vec<String>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let tagged = lines[0][0].tag.is_some();
        let abbreviations = super::super::abbreviations::ENGLISH;
        let random = &mut Random::new(0, "test");
        let added = additions(&lines, copies, tags, abbreviations, tagged, random)?;
        Ok(added.iter().map(|line| text(line).replace('\t', "|")).collect())
    }

    /// Words that are no name of two or three letters inside a sentence.
    const OTHERS: &[&str] = &[
        "Max/PROPN| |left/VERB|./PUNCT",
        "We/PRON| |met/VERB| |Jill/PROPN|./PUNCT",
        "We/PRON| |met/VERB| |J/PROPN|./PUNCT",
        "the/DET| |UN/PROPN| |met/VERB|./PUNCT",
        "the/DET| |NBA/PROPN| |met/VERB|./PUNCT",
        "the/DET| |iOS/PROPN| |app/NOUN|./PUNCT",
        "by/ADP| |da/PROPN| |too/ADV|./PUNCT",
        "on/ADP| |A4/PROPN| |paper/NOUN|./PUNCT",
        "to/ADP| |Van/PROPN| |Gaal/PROPN|./PUNCT",
        "in/ADP| |\"/PUNCT|Ted/PROPN|\"/PUNCT|./PUNCT",
        "the/DET| |Ex/PROPN|-/PUNCT|Minister/NOUN| |left/VERB|./PUNCT",
        "with/ADP| |Gen/PROPN| |who/PRON|./PUNCT",
        "on/ADP| |Rt/PROPN| |2/NUM|./PUNCT",
        "said/VERB| |Yes/INTJ| |again/ADV|./PUNCT",
        "in/ADP| |Dec/PROPN| |2004/NUM|./PUNCT",
        "in/ADP| |Dec./PROPN| |2005/NUM|./PUNCT",
    ];

    #[test]
    fn test_additions() {
        let corpus = [OTHERS, &[TWO, THREE]].concat();
        let lines = added(&corpus, 100, NAMES).expect("sentences");
        assert_eq!(lines.len(), 100);
        for (n, line) in lines.iter().enumerate() {
            let expected = if n % 2 == 0 {
                "We/PRON| |met/VERB| |Jo/PROPN|./PUNCT"
            } else {
                "The/DET| |Cup/PROPN|./PUNCT"
            };
            assert_eq!(line, expected);
        }
        assert_eq!(added(&corpus, 0, NAMES), Ok(Vec::new()));
    }

    /// Without names of one length, all of the sentences have the other.
    #[test]
    fn test_additions_with_names_of_one_length() {
        for (name, end) in [(TWO, "|Jo/PROPN|./PUNCT"), (THREE, "|Cup/PROPN|./PUNCT")] {
            let lines = added(&[name], 5, NAMES).expect("sentences");
            assert_eq!(lines.len(), 5);
            assert!(lines.iter().all(|line| line.ends_with(end)), "{lines:?}");
        }
        let message = "no sentence has a name of two or three letters".to_string();
        assert_eq!(added(OTHERS, 1, NAMES), Err(message));
    }

    /// The nouns of German are capitalized like its names.
    #[test]
    fn test_additions_with_other_tags() {
        let noun = "um/ADP| |zehn/NUM| |Uhr/NOUN| |war/AUX| |er/PRON| |da/ADV|./PUNCT";
        assert!(added(&[noun], 1, NAMES).is_err());
        let lines = added(&[noun], 1, &[Upos::PROPN, Upos::NOUN]);
        assert_eq!(lines, Ok(vec!["um/ADP| |zehn/NUM| |Uhr/NOUN|./PUNCT".to_string()]));
    }

    #[test]
    fn test_additions_before_a_mark() {
        let comma = "We/PRON| |met/VERB| |Jo/PROPN|,/PUNCT| |and/CCONJ| |left/VERB|./PUNCT";
        let lines = added(&[comma], 1, NAMES);
        assert_eq!(lines, Ok(vec!["We/PRON| |met/VERB| |Jo/PROPN|./PUNCT".to_string()]));
    }

    #[test]
    fn test_additions_without_tags() {
        let untagged = |line: &str| -> String {
            line.split('|')
                .map(|token| token.split_once('/').map_or(token, |(word, _)| word))
                .collect::<Vec<_>>()
                .join("|")
        };
        // Only a tag tells that `Yes` is no name.
        let others: Vec<String> = OTHERS
            .iter()
            .filter(|line| !line.contains("INTJ"))
            .map(|line| untagged(line))
            .collect();
        let others: Vec<&str> = others.iter().map(String::as_str).collect();
        assert!(added(&others, 1, NAMES).is_err());

        let (two, three) = (untagged(TWO), untagged(THREE));
        let lines = added(&[&others[..], &[&two, &three]].concat(), 2, NAMES);
        assert_eq!(lines, Ok(vec!["We| |met| |Jo|.".to_string(), "The| |Cup|.".to_string()]));
    }
}
