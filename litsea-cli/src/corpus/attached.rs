//! Adding sentences with attached words that a treebank has rarely or never.
//!
//! Indonesian attaches pronouns and particles to other words without a space:
//! `rumahnya` (his house) is `rumah` and `nya`. The treebanks are news and
//! encyclopedia articles, which have `nya` in one sentence of four, but hardly
//! ever the words of the first and the second person: `rumahku` (my house),
//! `rumahmu` (your house), `kulihat` (I see). A model trained on them alone
//! leaves most of these whole (issue #444). The sentences to add are copies of
//! those of the corpus with one word replaced, or with a particle added.
//!
//! Romanian joins an ordinal to its article with a hyphen, which UD
//! Romanian-RRT cuts off with the article (`a III|-a`). The treebank has them in
//! Roman numerals, and hardly ever in digits (`a 3|-a`): a model trained on it
//! alone cut only 59% of these in the Romanian Wikipedia (issue #466).
//! The treebank also hardly ever starts a sentence with the pronoun `Și-|a`,
//! and has as many that start with `Și|-a` ("and has"): a model cut nearly all
//! of the 213 such starts that were looked at in the Wikipedia like the latter.
//! And it has three periods only after a space, and never before a closing
//! mark. A model left 77% of those after a word (`nisip|...`) in the word, and
//! took those before a quotation mark (`...|”`) as one word with the mark.
//! Hardly any of its sentences ends with a unit (`300 m|.`): with the sentences
//! for abbreviations, which show periods that stay, the period of `m.` stayed in
//! 17% to 82% of 208 such ends.
//! The other way around, `e-mail` is one word. The training part of the treebank
//! has it in one sentence, in two parts that `litsea corpus convert` joins, and
//! most hyphens after an `e` are cut (`de-|a`, `ne-|am`). Some of the models that
//! differ only in the order of the sentences cut `e-|mail` nearly everywhere.
//!
//! Dutch attaches nothing but punctuation. The sentences for its abbreviations
//! show many short words with a period that stays, and the treebanks hardly end
//! a sentence with a unit (`300 m|.`) or a short name (`World Cup|.`), or have a
//! mark after a single letter (`Karel V|,`). In the Dutch Wikipedia, models
//! left the period in the word in 9% to 15% of the ends in a name of three
//! letters, and the comma in 14% to 17% of the places after a letter
//! (issue #432).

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

/// The units whose places [`romanian`] takes: the medical text of UD
/// Romanian-SiMoNERo has the smaller ones.
const UNITS: &[&str] = &["m", "km", "cm", "mm", "kg", "g", "mg", "l", "ml", "ha"];

/// Makes sentences with the ordinals of Romanian in digits (`a 3|-a`, `al
/// 19|-lea`), from those in Roman numerals; sentences that start with the
/// pronoun `și-` before an auxiliary (`Și-|a`), from the ends of those that have
/// it inside; and sentences that end with three periods, every other one with a
/// closing mark after them (`...|”`), and half of these with the period too
/// (`...|”|.`); sentences that end with a unit after a number, from those that
/// have one inside; and sentences with `e-mail` in place of a noun after `un`.
/// See [`Additions`].
pub(super) fn romanian<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let mut added = Vec::with_capacity(6 * copies);
    for article in ["-a", "-lea"] {
        let ordinals = places(lines, |line, index| {
            line[index].word.bytes().all(|byte| b"IVXLC".contains(&byte))
                && line.get(index + 1).is_some_and(|next| next.word == article)
        });
        let what = format!("a Roman numeral before `{article}`");
        for _ in 0..copies {
            let (mut line, index) = copy(lines, &ordinals, &what, random)?;
            line[index].word = (2 + random.below(98)).to_string().into();
            added.push(line);
        }
    }
    let pronouns = places(lines, |line, index| {
        line[index].word == "și-"
            && line[index].tag == Some(Upos::PRON)
            && line.get(index + 1).is_some_and(|next| next.tag == Some(Upos::AUX))
    });
    for _ in 0..copies {
        let (line, index) = copy(lines, &pronouns, "the pronoun `și-` before a verb", random)?;
        let mut line = line[index..].to_vec();
        line[0].word = "Și-".into();
        added.push(line);
    }
    let ends = places(lines, |line, index| {
        index + 1 == line.len()
            && line[index].word == "."
            && index > 0
            && line[index - 1].word.ends_with(char::is_alphabetic)
    });
    for n in 0..copies {
        let (mut line, index) = copy(lines, &ends, "a period after its last word", random)?;
        let period = line[index].clone();
        line[index].word = "...".into();
        if n % 2 == 1 {
            let mark = *random.choice(&["”", "\"", "»", ")"]);
            line.push(Token::new(mark, period.tag));
        }
        if n % 4 == 3 {
            line.push(period);
        }
        added.push(line);
    }
    let units = places(lines, |line, index| {
        UNITS.contains(&&*line[index].word)
            && index > 1
            && line[index - 1].is_space()
            && line[index - 2].word.ends_with(|c: char| c.is_ascii_digit())
    });
    for _ in 0..copies {
        let (mut line, index) = copy(lines, &units, "a unit after a number", random)?;
        line.truncate(index + 1);
        line[index].word = (*random.choice(&["m", "km", "cm", "mm", "kg", "ha"])).into();
        line.push(Token::new(".", line[index].tag.map(|_| Upos::PUNCT)));
        added.push(line);
    }
    let nouns = places(lines, |line, index| {
        line[index].tag == Some(Upos::NOUN)
            && index > 1
            && line[index - 1].is_space()
            && line[index - 2].word == "un"
            && line.get(index + 1).is_none_or(|next| !next.word.starts_with('-'))
    });
    for _ in 0..copies {
        let (mut line, index) = copy(lines, &nouns, "a noun after `un`", random)?;
        line[index].word = "e-mail".into();
        added.push(line);
    }
    Ok(added)
}

/// The units that [`dutch`] ends sentences with, and their tags in the
/// treebanks.
const DUTCH_UNITS: &[(&str, Upos)] = &[
    ("m", Upos::SYM),
    ("km", Upos::SYM),
    ("cm", Upos::SYM),
    ("mm", Upos::SYM),
    ("kg", Upos::SYM),
    ("g", Upos::SYM),
    ("ha", Upos::SYM),
    ("km/u", Upos::SYM),
    ("km/h", Upos::SYM),
    ("°C", Upos::SYM),
    ("kW", Upos::SYM),
    ("MHz", Upos::SYM),
    ("km²", Upos::SYM),
    ("uur", Upos::NOUN),
    ("ton", Upos::NOUN),
];

/// Makes sentences of Dutch that end right after a unit, and right after a name
/// of two or three letters, from those that have one inside; and sentences with
/// a capital letter before a comma or a closing bracket, from those that have a
/// name there. See [`Additions`].
pub(super) fn dutch<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let units = places(lines, |line, index| {
        ["m", "km", "cm", "mm", "ha", "meter", "kilometer"].contains(&&*line[index].word)
            && index > 1
            && line[index - 1].is_space()
            && line[index - 2].word.ends_with(|c: char| c.is_ascii_digit())
    });
    let names = |letters: usize| {
        places(lines, |line, index| {
            let Token { word, tag } = &line[index];
            index > 1
                && *tag == Some(Upos::PROPN)
                && word.chars().count() == letters
                && word.starts_with(char::is_uppercase)
                && word.chars().skip(1).all(char::is_lowercase)
                // Not the first part of a name (`Van Gaal`).
                && line.get(index + 2).is_none_or(|next| next.tag != Some(Upos::PROPN))
        })
    };
    let (two_letters, three_letters) = (names(2), names(3));
    let before_marks = places(lines, |line, index| {
        index > 1
            && line[index].tag == Some(Upos::PROPN)
            && line.get(index + 1).is_some_and(|next| matches!(&*next.word, "," | ")"))
    });

    let mut added = Vec::with_capacity(3 * copies);
    let end = |line: &mut Line<'a>, index: usize| {
        line.truncate(index + 1);
        line.push(Token::new(".", line[index].tag.map(|_| Upos::PUNCT)));
    };
    for n in 0..copies {
        let (unit, tag) = DUTCH_UNITS[n % DUTCH_UNITS.len()];
        let (mut line, index) = copy(lines, &units, "a unit after a number", random)?;
        line[index] = Token::new(unit, line[index].tag.map(|_| tag));
        end(&mut line, index);
        added.push(line);
    }
    // The treebanks have few names of two letters, and many of three.
    for n in 0..copies {
        let (names, what) = if n % 4 == 0 {
            (&two_letters, "a name of two letters")
        } else {
            (&three_letters, "a name of three letters")
        };
        let (mut line, index) = copy(lines, names, what, random)?;
        end(&mut line, index);
        added.push(line);
    }
    for _ in 0..copies {
        let (mut line, index) = copy(lines, &before_marks, "a name before a comma", random)?;
        let letter = char::from(b'A' + random.below(26) as u8);
        line[index].word = letter.to_string().into();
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

    /// The ordinals of Romanian in digits, from those in Roman numerals only,
    /// the pronoun that starts a sentence, from those before an auxiliary, and
    /// three periods for the one after the last word, with and without other
    /// marks after them, the end after a unit, from those after a number, and
    /// `e-mail` for a noun after `un`.
    #[test]
    fn test_romanian() {
        const THIRD: &str = "a/DET| |III/ADJ|-a/DET| |zi/NOUN";
        const LAST: &str = "al/DET| |XIX/ADJ|-lea/DET";
        const UNIT: &str = "la/ADP| |2,5/NUM| |mg/NOUN| |pe/ADP| |zi/NOUN";
        const NOUN: &str = "un/DET| |an/NOUN| |bun/ADJ";
        const PRONOUN: &str = "Ea/PRON| |și-/PRON|a/AUX| |luat/VERB| |cartea/NOUN|./PUNCT";
        let others = [
            "S/NOUN|-a/DET",
            "a/DET| |treia/ADJ",
            "II/NUM| |-a/DET",
            "V/NUM|-ul/DET",
            "I/NUM",
            "s-/PRON|a/AUX| |dus/VERB",
            "luându/VERB| |și-/PRON|zise/VERB",
            "și-/CCONJ|a/AUX",
            "eu/PRON| |și-/PRON",
            "./PUNCT",
            "în/ADP| |2004/NUM|./PUNCT",
            "da/ADV|./PUNCT|)/PUNCT",
            // Units without a number or without a space before them.
            "m/NOUN| |2/NUM",
            "în/ADP| |km/NOUN",
            "5/NUM|cm/NOUN",
            "5/NUM|-/PUNCT|m/NOUN",
            "5/NUM| |min/NOUN",
            // Nouns that `e-mail` cannot stand for.
            "o/DET| |zi/NOUN",
            "un/DET| |alt/DET",
            "un/DET|\"/PUNCT|film/NOUN",
            "un/DET| |CD/NOUN|-ul/DET",
        ];
        let added = |sentences: &[&str], copies| {
            let corpus: Vec<String> =
                sentences.iter().map(|text| text.replace('|', "\t")).collect();
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let added = romanian(&lines, copies, &mut Random::new(0, "test"))?;
            Ok::<_, String>(added.iter().map(|line| text(line).replace('\t', "|")).collect())
        };
        let lines: Vec<String> =
            added(&[&others[..], &[THIRD, LAST, PRONOUN, UNIT, NOUN]].concat(), 300)
                .expect("lines");
        assert_eq!(lines.len(), 1800);
        let start = "Și-/PRON|a/AUX| |luat/VERB| |cartea/NOUN|./PUNCT";
        assert!(lines[600..900].iter().all(|line| line == start));
        let end = PRONOUN.replace("./", ".../");
        let mut closed = std::collections::BTreeMap::new();
        for (n, line) in lines[900..1200].iter().enumerate() {
            let marks = line.strip_prefix(&*end).expect("three periods");
            let period = if n % 4 == 3 { "|./PUNCT" } else { "" };
            let mark = marks.strip_suffix(period).expect("a period");
            assert_eq!(mark.is_empty(), n % 2 == 0, "{line}");
            *closed.entry(mark).or_insert(0) += 1;
        }
        let marks: Vec<&str> = closed.keys().copied().collect();
        assert_eq!(marks, ["", "|\"/PUNCT", "|)/PUNCT", "|»/PUNCT", "|”/PUNCT"]);
        assert!(closed.values().all(|count| *count > 20), "{closed:?}");
        let units: std::collections::BTreeSet<&str> = lines[1200..1500]
            .iter()
            .map(|line| line.strip_prefix("la/ADP| |2,5/NUM| |").expect("the start"))
            .collect();
        let expected =
            ["cm", "ha", "kg", "km", "m", "mm"].map(|unit| format!("{unit}/NOUN|./PUNCT"));
        assert!(units.iter().eq(&expected), "{units:?}");
        assert!(lines[1500..].iter().all(|line| line == "un/DET| |e-mail/NOUN| |bun/ADJ"));
        let mut numbers = [Vec::new(), Vec::new()];
        for (n, line) in lines[..600].iter().enumerate() {
            let number: String = line.chars().filter(char::is_ascii_digit).collect();
            let (roman, ordinal) = if n < 300 { ("III", THIRD) } else { ("XIX", LAST) };
            assert_eq!(*line, ordinal.replace(roman, &number));
            numbers[n / 300].push(number.parse::<u32>().expect("a number"));
        }
        for numbers in numbers {
            assert!(numbers.iter().all(|number| (2..100).contains(number)), "{numbers:?}");
            assert!(numbers.iter().any(|number| *number < 10));
            assert!(numbers.iter().any(|number| *number > 90));
        }

        const NO_END: &str = "al/DET| |XIX/ADJ|-lea/DET| |și-/PRON|a/AUX";
        for (corpus, what) in [
            ([LAST, PRONOUN, UNIT, NOUN], "a Roman numeral before `-a`"),
            ([THIRD, PRONOUN, UNIT, NOUN], "a Roman numeral before `-lea`"),
            ([THIRD, LAST, UNIT, NOUN], "the pronoun `și-` before a verb"),
            ([THIRD, NO_END, UNIT, NOUN], "a period after its last word"),
            ([THIRD, LAST, PRONOUN, NOUN], "a unit after a number"),
            ([THIRD, LAST, PRONOUN, UNIT], "a noun after `un`"),
        ] {
            assert_eq!(added(&corpus, 1), Err(format!("no sentence has {what}")));
        }
    }

    /// The end after a unit, from a word after a number, that after a name of two
    /// or three letters, and a letter for a name before a mark.
    #[test]
    fn test_dutch() {
        const UNIT: &str = "De/DET| |2,5/NUM| |km/NOUN| |naar/ADP| |huis/NOUN";
        const TWO: &str = "De/DET| |Aa/PROPN| |stroomt/VERB";
        const THREE: &str = "Karel/PROPN| |zag/VERB| |Jan/PROPN| |niet/ADV";
        const MARK: &str = "In/ADP| |Delft/PROPN|,/PUNCT| |en/CCONJ";
        const BRACKET: &str = "zag/VERB| |(/PUNCT|Delft/PROPN|)/PUNCT";
        let others = [
            // Units without a number or without a space before them.
            "m/NOUN| |2/NUM",
            "in/ADP| |km/NOUN",
            "een/DET| |5/NUM|-/PUNCT|cm/NOUN",
            "5/NUM| |jaar/NOUN",
            // The first part of a name, one at the start, and words that are no
            // name or have other letters.
            "Met/ADP| |Van/PROPN| |Gaal/PROPN",
            "Met/ADP| |De/PROPN| |Vries/PROPN",
            "Jan/PROPN| |zag/VERB",
            "op/ADP| |Dat/PRON| |punt/NOUN",
            "de/DET| |NS/PROPN| |zei/VERB",
            "de/DET| |NAM/PROPN| |zei/VERB",
            "de/DET| |van/PROPN| |zei/VERB",
            "op/ADP| |A4/PROPN| |zei/VERB",
            // Another mark after a name, and another word before one.
            "In/ADP| |Leiden/PROPN|:/PUNCT",
            "een/DET| |huis/NOUN|,/PUNCT",
            "Leiden/PROPN|,/PUNCT",
        ];
        let added = |sentences: &[&str], copies| {
            let corpus: Vec<String> =
                sentences.iter().map(|text| text.replace('|', "\t")).collect();
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let added = dutch(&lines, copies, &mut Random::new(0, "test"))?;
            Ok::<_, String>(added.iter().map(|line| text(line).replace('\t', "|")).collect())
        };
        let corpus = [&others[..], &[UNIT, TWO, THREE, MARK, BRACKET]].concat();
        let lines: Vec<String> = added(&corpus, 300).expect("lines");
        assert_eq!(lines.len(), 900);
        for (n, line) in lines[..300].iter().enumerate() {
            let (unit, tag) = DUTCH_UNITS[n % DUTCH_UNITS.len()];
            assert_eq!(*line, format!("De/DET| |2,5/NUM| |{unit}/{tag}|./PUNCT"));
        }
        for (n, line) in lines[300..600].iter().enumerate() {
            let expected = if n % 4 == 0 {
                "De/DET| |Aa/PROPN|./PUNCT"
            } else {
                "Karel/PROPN| |zag/VERB| |Jan/PROPN|./PUNCT"
            };
            assert_eq!(line, expected);
        }
        let mut letters = [[0; 26]; 2];
        for line in &lines[600..] {
            let kind = usize::from(line.starts_with("zag"));
            let (start, end) = [
                ("In/ADP| |", "/PROPN|,/PUNCT| |en/CCONJ"),
                ("zag/VERB| |(/PUNCT|", "/PROPN|)/PUNCT"),
            ][kind];
            let letter = line.strip_prefix(start).and_then(|line| line.strip_suffix(end));
            let letter = letter.expect("a letter for the name").as_bytes();
            assert!(letter.len() == 1 && letter[0].is_ascii_uppercase(), "{line}");
            letters[kind][usize::from(letter[0] - b'A')] += 1;
        }
        let all: Vec<i32> = (0..26).map(|n| letters[0][n] + letters[1][n]).collect();
        assert!(all.iter().all(|count| *count > 0), "{letters:?}");
        assert!(letters.iter().all(|kind| kind.iter().sum::<i32>() > 100), "{letters:?}");
        assert_eq!(added(&corpus, 0), Ok(Vec::new()));

        // The words whose places the units take.
        for unit in ["m", "km", "cm", "mm", "ha", "meter", "kilometer"] {
            let lines = added(&[&format!("Nog/ADV| |2/NUM| |{unit}/NOUN"), TWO, THREE, MARK], 1);
            assert_eq!(lines.expect(unit)[0], "Nog/ADV| |2/NUM| |m/SYM|./PUNCT");
        }

        for (corpus, what) in [
            ([TWO, THREE, MARK], "a unit after a number"),
            ([UNIT, THREE, MARK], "a name of two letters"),
            ([UNIT, TWO, MARK], "a name of three letters"),
            ([UNIT, TWO, THREE], "a name before a comma"),
        ] {
            assert_eq!(added(&corpus, 2), Err(format!("no sentence has {what}")));
        }
        // Without tags, no word is a name.
        let untagged = ["De| |2| |km", "De| |Aa| |ziet| |Jan| |niet|, |en"];
        assert_eq!(added(&untagged, 1), Err("no sentence has a name of two letters".to_string()));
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
