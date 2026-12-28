//! Adding sentences with attached words that a treebank has rarely or never.
//!
//! Indonesian attaches pronouns and particles to other words without a space:
//! `rumahnya` (his house) is `rumah` and `nya`. The treebanks are news and
//! encyclopedia articles, which have `nya` in one sentence of four, but hardly
//! ever the words of the first and the second person: `rumahku` (my house),
//! `rumahmu` (your house), `kulihat` (I see). A model trained on them alone
//! leaves most of these whole (issue #444). The sentences to add are copies of
//! those of the corpus with one word replaced, or with a particle added.

use litsea::Upos;

use super::abbreviations::{Place, is_letters, places};
use super::random::Random;
use super::{Line, Token};

/// Makes the sentences to add to a corpus from its own ones.
///
/// # Arguments
/// * `lines` - The lines of the corpus, with the tags of their words.
/// * `copies` - How many sentences to add for each kind of attached word.
/// * `random` - Makes the choices.
///
/// # Returns
/// The sentences to add, or a message if the corpus lacks what they are made
/// of.
pub(super) type Additions =
    for<'a> fn(&[Line<'a>], usize, &mut Random) -> Result<Vec<Line<'a>>, String>;

/// Makes sentences with the attached words of Indonesian. See [`Additions`].
///
/// - `ku` (my) and `mu` (your) for a `nya` (his) after a noun or a preposition;
/// - `ku` (I) and `kau` (you) for the `di` of a passive verb without an agent,
///   which makes `kulihat` (I see) of `dilihat` (is seen);
/// - the particle `lah` after a verb, an adjective, an adverb or `nya`.
pub(super) fn indonesian<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let possessives = places(lines, |line, index| {
        index > 0
            && line[index].word == "nya"
            && line[index].tag == Some(Upos::PRON)
            && matches!(line[index - 1].tag, Some(Upos::NOUN | Upos::ADP))
            && is_letters(&line[index - 1].word)
    });
    let passives = places(lines, |line, index| {
        line[index].tag == Some(Upos::VERB)
            && line[index].word.strip_prefix("di").is_some_and(|stem| {
                stem.len() > 3 && stem.bytes().all(|byte| byte.is_ascii_lowercase())
            })
            && line.get(index + 2).is_none_or(|agent| agent.word != "oleh")
    });
    let stressed = places(lines, |line, index| {
        let Token { word, tag } = &line[index];
        let takes_lah = matches!(tag, Some(Upos::VERB | Upos::ADJ | Upos::ADV | Upos::AUX))
            && word.len() > 2
            && is_letters(word)
            && !["lah", "kah", "nya"].iter().any(|ending| word.ends_with(ending));
        (takes_lah || word == "nya") && line.get(index + 1).is_some_and(Token::is_space)
    });

    let mut added = Vec::with_capacity(4 * copies);
    for pronoun in ["ku", "mu"] {
        for _ in 0..copies {
            let (mut line, index) = copy(lines, &possessives, "`nya` after a noun", random)?;
            line[index].word = pronoun.into();
            added.push(line);
        }
    }
    for _ in 0..copies {
        let (mut line, index) = copy(lines, &passives, "a passive verb with `di`", random)?;
        // `ku` is the more frequent one.
        let pronoun = *random.choice(&["ku", "ku", "kau"]);
        line[index].word = line[index].word["di".len()..].to_string().into();
        line.insert(index, Token::new(pronoun, Some(Upos::PRON)));
        added.push(line);
    }
    for _ in 0..copies {
        let (mut line, index) = copy(lines, &stressed, "a verb before a space", random)?;
        line.insert(index + 1, Token::new("lah", Some(Upos::PART)));
        added.push(line);
    }
    Ok(added)
}

/// Copies a line with one of the places, chosen at random.
///
/// # Returns
/// The line and the index of the word in it, or a message if there is no
/// place, with what it is.
fn copy<'a>(
    lines: &[Line<'a>],
    places: &[Place],
    what: &str,
    random: &mut Random,
) -> Result<(Line<'a>, usize), String> {
    if places.is_empty() {
        return Err(format!("no sentence has {what}"));
    }
    let &(line, index) = random.choice(places);
    Ok((lines[line].clone(), index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    /// Makes sentences from lines whose words are separated by `|`, and
    /// returns the different ones of each kind.
    fn added(sentences: &[&str], copies: usize) -> Result<Vec<Vec<String>>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let added = indonesian(&lines, copies, &mut Random::new(0, "test"))?;
        assert_eq!(added.len(), 4 * copies);
        Ok(added
            .chunks(copies.max(1))
            .map(|kind| {
                let mut kind: Vec<String> =
                    kind.iter().map(|line| text(line).replace('\t', "|")).collect();
                kind.sort_unstable();
                kind.dedup();
                kind
            })
            .collect())
    }

    const NOUN: &str = "Rumah/NOUN|nya/PRON|./PUNCT";
    const PASSIVE: &str = "Itu/PRON| |dilihat/VERB|./PUNCT";
    const STRESSED: &str = "Dia/PRON| |datang/VERB| |ke/ADP| |sini/PRON|./PUNCT";

    #[test]
    fn test_indonesian() {
        let kinds = added(&[NOUN, PASSIVE, STRESSED], 40).expect("sentences");
        let expected: [&[&str]; 4] = [
            &["Rumah/NOUN|ku/PRON|./PUNCT"],
            &["Rumah/NOUN|mu/PRON|./PUNCT"],
            &[
                "Itu/PRON| |kau/PRON|lihat/VERB|./PUNCT",
                "Itu/PRON| |ku/PRON|lihat/VERB|./PUNCT",
            ],
            &["Dia/PRON| |datang/VERB|lah/PART| |ke/ADP| |sini/PRON|./PUNCT"],
        ];
        assert_eq!(kinds, expected);
        assert_eq!(added(&[NOUN, PASSIVE, STRESSED], 0), Ok(Vec::new()));
    }

    /// The words that the sentences are not made from: each line has one.
    #[test]
    fn test_indonesian_places() {
        let others = [
            // `nya` after a verb, after a mark, and with another tag.
            "dilakukan/ADV|nya/PRON",
            "PDB-/NOUN|nya/PRON",
            "Rumah/NOUN|nya/DET",
            "nya/PRON",
            // Other words with `di`.
            "dia/PRON",
            "dinding/NOUN",
            "Dilihat/VERB",
            "diam/VERB",
            "di-PHK/VERB",
            // Words that end like one with a particle, that are too short, or
            // that are of another kind, and one at the end of a line.
            "adalah/AUX| |itu/PRON",
            "naikkah/VERB| |itu/PRON",
            "adanya/ADV| |itu/PRON",
            "ya/ADV| |itu/PRON",
            "rumah/NOUN| |itu/PRON",
            "e-mail/VERB| |itu/PRON",
            "itu/PRON| |datang/VERB",
        ];
        let corpus = [&others[..], &[NOUN, PASSIVE, STRESSED]].concat();
        let kinds = added(&corpus, 200).expect("sentences");
        assert_eq!(kinds, added(&[NOUN, PASSIVE, STRESSED], 200).expect("sentences"));

        // A passive verb with its agent, which can take the particle.
        let agent = "Itu/PRON| |dilihat/VERB| |oleh/ADP| |Budi/PROPN";
        let kinds = added(&[NOUN, PASSIVE, agent], 200).expect("sentences");
        assert!(kinds[2].iter().all(|line| !line.contains("oleh")), "{kinds:?}");
        assert_eq!(kinds[3], ["Itu/PRON| |dilihat/VERB|lah/PART| |oleh/ADP| |Budi/PROPN"]);
    }

    #[test]
    fn test_indonesian_particle_after_a_pronoun() {
        let corpus = [NOUN, PASSIVE, "Ada/VERB|nya/PRON| |itu/PRON|./PUNCT"];
        let kinds = added(&corpus, 10).expect("sentences");
        assert_eq!(kinds[3], ["Ada/VERB|nya/PRON|lah/PART| |itu/PRON|./PUNCT"]);
    }

    #[test]
    fn test_indonesian_errors() {
        for (corpus, what) in [
            ([PASSIVE, STRESSED], "`nya` after a noun"),
            ([NOUN, STRESSED], "a passive verb with `di`"),
            ([NOUN, PASSIVE], "a verb before a space"),
        ] {
            assert_eq!(added(&corpus, 1), Err(format!("no sentence has {what}")));
        }
    }
}
