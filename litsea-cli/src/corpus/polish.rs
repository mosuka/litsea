//! The numbers of the Polish treebank, and what the Polish corpus lacks (issue
//! #464).
//!
//! The models are trained on NKJP1M-SGJP, which `scripts/corpus/corpus_nkjp.py`
//! turns into a corpus, and measured on UD Polish-PUD. Both cut the endings of a
//! verb in the past tense and `by` from it: `zrobiłem` (I did) is `zrobił` and
//! `em`. PUD has a few tags of its own for numbers, which [`mend`] replaces.
//!
//! Many nouns look like such a verb: `oddziałem` (by a department) ends like
//! `wiedziałem` (I knew), and `specjaliści` like `powinniście`. The corpus has the
//! former twice, and a model trained on it alone cut it. In the Polish Wikipedia,
//! a dictionary found 474 wrong cuts in 1.7 million words, and 313 after
//! [`additions`] had put such words into pieces of the corpus. A corpus has most of
//! them in another form (`oddziału`), which tells how this one is written. Without
//! as many verbs next to them, the model left verbs whole: `usiadłem` (I sat down)
//! like `kowadłem` (with an anvil).

use std::collections::{BTreeMap, BTreeSet};

use litsea::Upos;

use super::abbreviations::{Place, is_letters, places};
use super::conllu::Sentence;
use super::diacritics;
use super::random::Random;
use super::{Line, Token};

/// Gives the numbers of UD Polish-PUD in digits the tag `NUM`. There, those of a
/// year or a day are an `ADJ`, as the ordinals that they are read as, and some others
/// `X`. No sentence is left out.
pub(super) fn mend(mut sentence: Sentence) -> Option<Sentence> {
    for word in &mut sentence.words {
        if matches!(word.tag, Upos::ADJ | Upos::X) && is_number(&word.text) {
            word.tag = Upos::NUM;
        }
    }
    Some(sentence)
}

/// Whether a word is a number in digits, with periods and commas.
fn is_number(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
        && text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
}

/// The ends of verbs with an ending, which nouns and adjectives have too. In text
/// without diacritics, `atlas` and `Charles` end like `byłaś` and `byłeś`.
const VERB_ENDS: &[&str] = &[
    "łem", "lem", "łam", "łom", "łym", "lam", "lom", "lym", "liści", "liście", "łas", "las", "les",
];
/// The ends of verbs before `by`, with and without diacritics.
const BEFORE_BY: &[&str] = &["ł", "ła", "ło", "ły", "li", "l", "la", "lo", "ly"];

/// Whether a word ends like a verb with an ending: `oddziałem`, `żłoby`.
fn looks_like_verb(word: &str) -> bool {
    let has_end = |word: &str, ends: &[&str]| {
        ends.iter().any(|end| word.len() > end.len() && word.ends_with(end))
    };
    has_end(word, VERB_ENDS)
        || ["", "m", "mi", "ch"].iter().any(|ending| {
            let verb = word.strip_suffix(ending).and_then(|word| word.strip_suffix("by"));
            verb.is_some_and(|verb| has_end(verb, BEFORE_BY))
        })
}

/// The words of a corpus, with the tags that each has.
struct Words<'c>(BTreeMap<&'c str, BTreeMap<Upos, usize>>);

impl<'c> Words<'c> {
    fn new(lines: &'c [Line<'_>]) -> Self {
        let mut words: BTreeMap<&str, BTreeMap<Upos, usize>> = BTreeMap::new();
        for token in lines.iter().flatten().filter(|token| is_letters(&token.word)) {
            let tags = words.entry(&token.word).or_default();
            if let Some(tag) = token.tag {
                *tags.entry(tag).or_default() += 1;
            }
        }
        Words(words)
    }

    fn has(&self, word: &str, tags: &[Upos]) -> bool {
        self.0
            .get(word)
            .is_some_and(|found| tags.iter().any(|tag| found.contains_key(tag)))
    }

    /// The words with one of some tags, each with the one of these that it has most.
    fn with(&self, tags: &[Upos]) -> impl Iterator<Item = (&'c str, Upos)> {
        self.0.iter().filter_map(move |(&word, found)| {
            let found = found.iter().filter(|(tag, _)| tags.contains(tag));
            found.max_by_key(|(_, count)| **count).map(|(&tag, _)| (word, tag))
        })
    }
}

const NOUNS: &[Upos] = &[Upos::NOUN, Upos::PROPN];
const VERBS: &[Upos] = &[Upos::VERB, Upos::AUX];

/// Returns the verbs of a corpus in the past tense, with each of the endings that the
/// corpus has rarely: `zrobił|em`, `zrobiła|m` (I did) and `zrobił|eś`, `zrobiła|ś` (you
/// did) for `zrobił` and `zrobiła`, and `zrobili|ście` (you all did) for `zrobili`.
///
/// A verb in `-ła` or `-li` may be in the present tense (`działa`, `myśli`), which has no
/// such ending. So only those are there that the corpus has in `-ł` or `-ły`, too, and not
/// with a `ć` after them (`działać`). A noun in `-ł` may have the tag of a verb somewhere
/// (`podział`), and is left out.
fn verbs_with_endings<'a>(words: &Words) -> Vec<Line<'a>> {
    let with_endings = |verb: &str| -> Option<(String, &[&str])> {
        if let Some(stem) = verb.strip_suffix('ł') {
            // `niósł` and `mógł` make `niosł|em` and `mogł|em`.
            let stem = match stem.rsplit_once('ó') {
                Some((start, end)) if !end.contains(is_vowel) => format!("{start}o{end}"),
                _ => stem.to_string(),
            };
            return (!words.has(verb, &[Upos::NOUN])).then(|| (stem + "ł", &["em", "eś"][..]));
        }
        let (stem, endings) = match verb.strip_suffix("ła") {
            Some(stem) => (stem, &["m", "ś"][..]),
            None => (verb.strip_suffix("li")?, &["ście"][..]),
        };
        let is_past = ["ł", "ły"].iter().any(|end| {
            past_stems(stem).iter().any(|stem| words.has(&format!("{stem}{end}"), VERBS))
        });
        let is_present = words.has(&format!("{verb}ć"), VERBS);
        (is_past && !is_present).then(|| (verb.to_string(), endings))
    };
    let small = words.with(VERBS).filter(|(verb, _)| verb.chars().all(char::is_lowercase));
    let mut lines = Vec::new();
    for (verb, tag) in small {
        let Some((verb, endings)) = with_endings(verb) else {
            continue;
        };
        lines.extend(endings.iter().map(|&ending| {
            vec![Token::new(verb.clone(), Some(tag)), Token::new(ending, Some(Upos::AUX))]
        }));
    }
    lines
}

/// Returns the stem of a verb in the past tense, and those that it has before other
/// endings, where the last vowel changes: `krzyknę` (`krzyknęła`) and `krzykną`
/// (`krzyknął`), `nieś` (`nieśli`) and `nios` (`niosły`).
fn past_stems(stem: &str) -> Vec<String> {
    let mut stems = vec![stem.to_string()];
    if let Some((index, vowel)) = stem.char_indices().rfind(|&(_, letter)| is_vowel(letter)) {
        let others: &[char] = match vowel {
            'e' => &['a', 'o', 'ó'],
            'ę' => &['ą'],
            'o' => &['ó'],
            _ => &[],
        };
        let end = stem[index + vowel.len_utf8()..].replace('ź', "z").replace('ś', "s");
        stems.extend(others.iter().map(|other| format!("{}{other}{end}", &stem[..index])));
    }
    stems
}

fn is_vowel(letter: char) -> bool {
    "aąeęioóuy".contains(letter)
}

/// Returns the other words of a corpus that an ending is attached to, in each way that
/// they are there: `by|m`, `żeby|ś`, `powinni|ście`. Strings that the corpus has whole as
/// well are left out (`coś`: something, or `co|ś`).
///
/// They are not rare, but hardly any starts a sentence, and models trained without more
/// of them left `Byś` whole.
fn others_with_endings<'a>(
    lines: &[Line<'a>],
    endings: &[Place],
    words: &Words,
) -> BTreeMap<String, Vec<Line<'a>>> {
    let mut found: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    for cut in endings.iter().map(|place| cut_word(lines, place)) {
        let text = join(&cut).to_lowercase();
        let is_past = BEFORE_BY.iter().any(|end| cut[0].word.ends_with(end));
        if !is_past && !words.0.contains_key(&*text) {
            found.entry(text).or_default().push(cut);
        }
    }
    found
}

/// Returns the verbs of a corpus in the present tense that only look like one with an
/// ending: `działam` (I act) for `działają` (they act), `działasz` and `działamy`.
fn verbs_in_am(words: &Words) -> BTreeSet<String> {
    let verbs: BTreeSet<String> =
        words.with(&[Upos::VERB]).map(|(verb, _)| verb.to_lowercase()).collect();
    let in_am = verbs.iter().filter_map(|verb| {
        // `woła` and `wołać` make `wołam`.
        let of_infinitive = || verb.strip_suffix('ć').filter(|stem| verbs.contains(*stem));
        // `ocala` makes `ocalam`. The past tense has an `ł`, but for a corpus that lacks some.
        let in_la = || {
            let stem = verb.strip_suffix("la")?;
            (!verbs.contains(&format!("{stem}ła"))).then_some(&**verb)
        };
        let stem = ["ją", "sz", "my"].iter().find_map(|end| verb.strip_suffix(end));
        let stem = stem.or_else(of_infinitive).or_else(in_la)?;
        // `zaleją` is `zaleję`.
        stem.ends_with('a').then(|| format!("{stem}m"))
    });
    in_am.filter(|verb| looks_like_verb(verb)).collect()
}

/// Returns the words of a corpus that only look like a verb with an ending, with
/// their tags: those that it has, and the forms of its nouns that do. Each is there
/// with a capital letter too. `cut` has the strings that the corpus cuts, in lower
/// case: the noun `jadło` makes `jadłem`, which nearly always is `jadł|em` (I ate). They
/// are compared without diacritics, too: `dal` makes `dalem`, as `dałem` (I gave) is typed.
fn words_like_verbs(words: &Words, cut: &BTreeSet<String>) -> BTreeMap<String, Upos> {
    const OTHERS: &[Upos] = &[Upos::NOUN, Upos::PROPN, Upos::ADJ, Upos::ADV, Upos::SCONJ];
    let mut found: BTreeMap<String, Upos> = words
        .with(OTHERS)
        .filter(|(word, _)| looks_like_verb(word))
        .map(|(word, tag)| (word.to_string(), tag))
        .collect();
    for (word, tag) in words.with(NOUNS) {
        if let Some(stem) = stem_in_l(word, words) {
            found.entry(format!("{stem}em")).or_insert(tag);
        }
        // `specjalista` and `specjalistów` make `specjaliści` and `specjaliście`.
        let stem = ["a", "y", "ą", "ę", "ów", "om", "ami", "ach"]
            .iter()
            .find_map(|end| word.strip_suffix(end)?.strip_suffix("list"))
            .filter(|stem| stem.chars().count() > 1);
        if let Some(stem) = stem {
            for end in ["liści", "liście"] {
                found.entry(format!("{stem}{end}")).or_insert(tag);
            }
        }
    }
    let typed = |word: &str| diacritics::plain(word, diacritics::POLISH);
    let cut: BTreeSet<String> = cut.iter().map(|word| typed(word)).collect();
    found.retain(|word, _| !cut.contains(&typed(&word.to_lowercase())));
    for (word, tag) in found.clone() {
        if let Some(word) = capitalized(&word) {
            found.entry(word).or_insert(tag);
        }
    }
    found
}

/// Returns the stem of a noun whose instrumental ends like a verb with an ending:
/// `oddział` for `oddziału` (`oddziałem`), `krzesł` for `krzesło`, `kowal` for `kowala`.
fn stem_in_l<'w>(word: &'w str, words: &Words) -> Option<&'w str> {
    let stem = ["owi", "ów", "u", "o", "a", ""].iter().find_map(|&end| {
        let stem = word.strip_suffix(end)?;
        let is_stem = match end {
            "a" => words.has(stem, NOUNS),
            // `węgiel` and `zespół` have another stem: `węglem`, `zespołem`.
            "" => stem.chars().rfind(|&c| is_vowel(c)).is_some_and(|c| c != 'e' && c != 'ó'),
            _ => true,
        };
        (is_stem && stem.ends_with(['ł', 'l']) && stem.chars().count() > 2).then_some(stem)
    })?;
    // A feminine noun has no such form: `skała`, with `skałę` and `skałą`.
    let is_feminine = ["ę", "ą"].iter().any(|end| words.has(&format!("{stem}{end}"), NOUNS));
    (!is_feminine).then_some(stem)
}

/// Returns a word with a capital letter, or nothing if it has one.
fn capitalized(word: &str) -> Option<String> {
    let mut letters = word.chars();
    let first = letters.next().filter(|letter| letter.is_lowercase())?;
    Some(first.to_uppercase().chain(letters).collect())
}

/// The places of words in a corpus: those that the new words are put in, and those
/// that they are made of.
struct Places {
    /// Nouns in `-em` after a space, and before one or a mark. At first they were all
    /// between two spaces, and the models cut `generałem` before a period.
    nouns_in_em: Vec<Place>,
    /// Nouns between two spaces.
    nouns: Vec<Place>,
    /// Names between two spaces.
    names: Vec<Place>,
    /// Nouns of four letters or more, in lower case.
    parts_of_nouns: Vec<Place>,
    /// Names of three letters or more: `Nowak`.
    parts_of_names: Vec<Place>,
    /// Names of two to four capital letters.
    acronyms: Vec<Place>,
    /// The last words of a string of letters that is cut: the `em` of `zrobił|em`.
    endings: Vec<Place>,
    /// Words between two spaces that end with the letters of one: `tym`, `coś`.
    like_endings: Vec<Place>,
}

impl Places {
    /// Finds the places.
    ///
    /// # Errors
    /// Returns a message if the corpus has none of one kind.
    fn new(lines: &[Line<'_>]) -> Result<Self, String> {
        let find = |what: &str, holds: fn(&Line, usize) -> bool| {
            let found = places(lines, holds);
            if found.is_empty() {
                Err(format!("no sentence has {what}"))
            } else {
                Ok(found)
            }
        };
        Ok(Places {
            nouns_in_em: find("a noun in `-em`", |line, index| {
                let is_joined = |word: &Token| is_letters(&word.word) || word.word == "-";
                line[index].tag == Some(Upos::NOUN)
                    && line[index].word.ends_with("em")
                    && index > 0
                    && line[index - 1].is_space()
                    && !line.get(index + 1).is_some_and(is_joined)
            })?,
            nouns: find("a noun between two spaces", |line, index| {
                is_between_spaces(line, index, Upos::NOUN)
            })?,
            names: find("a name between two spaces", |line, index| {
                is_between_spaces(line, index, Upos::PROPN)
                    && line[index].word.starts_with(char::is_uppercase)
            })?,
            parts_of_nouns: find("a noun of four letters", |line, index| {
                let word = &line[index].word;
                line[index].tag == Some(Upos::NOUN)
                    && word.chars().count() > 3
                    && word.chars().all(char::is_lowercase)
            })?,
            parts_of_names: find("a name of three letters", |line, index| {
                let word = &line[index].word;
                line[index].tag == Some(Upos::PROPN)
                    && word.chars().count() > 2
                    && word.starts_with(char::is_uppercase)
                    && word.chars().skip(1).all(char::is_lowercase)
            })?,
            acronyms: find("an acronym", |line, index| {
                let word = &line[index].word;
                line[index].tag == Some(Upos::PROPN)
                    && (2..=4).contains(&word.chars().count())
                    && word.chars().all(char::is_uppercase)
            })?,
            endings: find("a verb with an ending", |line, index| {
                index > 0
                    && line[index].tag == Some(Upos::AUX)
                    && [index - 1, index].iter().all(|&index| is_letters(&line[index].word))
                    && !line.get(index + 1).is_some_and(|next| is_letters(&next.word))
            })?,
            like_endings: find("a word that ends like an ending", |line, index| {
                let word = &line[index].word;
                line[index].tag.is_some_and(|tag| is_between_spaces(line, index, tag))
                    && is_letters(word)
                    && ["m", "ś", "śmy", "ście", "by"].iter().any(|end| word.ends_with(end))
            })?,
        })
    }
}

/// Whether a word has the tag, a space on both sides, and a word beyond each of
/// them.
fn is_between_spaces(line: &Line, index: usize, tag: Upos) -> bool {
    line[index].tag == Some(tag)
        && index > 1
        && index + 2 < line.len()
        && line[index - 1].is_space()
        && line[index + 1].is_space()
}

/// Gives the word at one of some places.
type Word<'f, 'a> = &'f dyn Fn(&[Place], &mut Random) -> Token<'a>;

/// A kind of words that the corpus has rarely.
struct Kind {
    /// How many are made for each of the copies.
    weight: usize,
    /// The places they are put in.
    places: fn(&Places) -> &[Place],
    /// Makes one.
    make: for<'a> fn(&Places, Word<'_, 'a>, &mut Random) -> Line<'a>,
}

/// How many pieces in capital letters are made for each of the copies: this many with a
/// word with an ending (`ZROBIŁ|EM`), with a word that looks like one (`ODDZIAŁEM`)
/// and with a word that ends like an ending (`COŚ`). The corpus has hardly any such
/// line, and models trained without them left nearly all verbs in capital letters whole.
const IN_CAPITALS: usize = 100;

const KINDS: &[Kind] = &[
    // `Kowalska-Nowak`
    Kind {
        weight: 100,
        places: |places| &places.names,
        make: |places, word, random| {
            vec![
                word(&places.parts_of_names, random),
                hyphen(),
                word(&places.parts_of_names, random),
            ]
        },
    },
    // `F-16`, `MiG-21`, `A-18E`
    Kind {
        weight: 100,
        places: |places| &places.names,
        make: |_, _, random| vec![Token::new(model(random), Some(Upos::PROPN))],
    },
    // `al-Bahari`
    Kind {
        weight: 25,
        places: |places| &places.names,
        make: |places, word, random| {
            const ARTICLES: [&str; 10] =
                ["al", "al", "al", "el", "ad", "an", "as", "ar", "at", "asz"];
            let article = random.choice(&ARTICLES);
            let mut name = word(&places.parts_of_names, random);
            name.word = format!("{article}-{}", name.word).into();
            vec![name]
        },
    },
    // `PKP-PLK`
    Kind {
        weight: 25,
        places: |places| &places.names,
        make: |places, word, random| {
            vec![word(&places.acronyms, random), hyphen(), word(&places.acronyms, random)]
        },
    },
    // `klub-kawiarnia`
    Kind {
        weight: 25,
        places: |places| &places.nouns,
        make: |places, word, random| {
            vec![
                word(&places.parts_of_nouns, random),
                hyphen(),
                word(&places.parts_of_nouns, random),
            ]
        },
    },
    // `C-dur`, `c-moll`
    Kind {
        weight: 12,
        places: |places| &places.nouns,
        make: |_, _, random| {
            const KEYS: [&str; 12] =
                ["C", "D", "E", "F", "G", "A", "H", "B", "Es", "As", "Des", "Fis"];
            let key = *random.choice(&KEYS);
            let (key, mode) = if random.chance(0.5) {
                (key.to_string(), "dur")
            } else {
                (key.to_lowercase(), "moll")
            };
            vec![noun(key), hyphen(), noun(mode)]
        },
    },
    // `12 km²`, `3,5 W/m²`
    Kind {
        weight: 25,
        places: |places| &places.nouns,
        make: |_, _, random| {
            const UNITS: [&str; 7] = ["km²", "km²", "m²", "m³", "cm²", "cm³", "km³"];
            let number = match random.below(4) {
                0 => format!("{},{}", digits(1, random), digits(1, random)),
                count => digits(count, random),
            };
            let space = Token::new(*random.choice(&[" ", "\u{00A0}"]), None);
            let mut words = vec![Token::new(number, Some(Upos::NUM)), space];
            if random.chance(0.4) {
                const OF: [&str; 7] = ["W", "kWh", "g", "mg", "kg", "zł", "os"];
                words.extend([noun(*random.choice(&OF)), Token::new("/", Some(Upos::PUNCT))]);
            }
            words.push(noun(*random.choice(&UNITS)));
            words
        },
    },
    // `44 r. p.n.e.`, `120 n.e.`
    Kind {
        weight: 25,
        places: |places| &places.nouns,
        make: |_, _, random| {
            let year = digits(1 + random.below(3), random);
            let space = Token::new(*random.choice(&[" ", "\u{00A0}"]), None);
            let period = || Token::new(".", Some(Upos::PUNCT));
            let mut words = vec![Token::new(year, Some(Upos::NUM)), space.clone()];
            if random.chance(0.5) {
                words.extend([noun("r"), period(), space]);
            }
            words.extend([noun(*random.choice(&["n.e", "p.n.e"])), period()]);
            words
        },
    },
    // `Сергей`, `Δημήτρης`: letters of another script, in no order. The corpus has
    // two lines with any, and models trained without these cut them into letters.
    Kind {
        weight: 25,
        places: |places| &places.names,
        make: |_, _, random| {
            const LETTERS: [(u32, u32); 4] =
                [(0x0430, 0x044F), (0x03B1, 0x03C9), (0x05D0, 0x05EA), (0x0627, 0x063A)];
            let &(first, last) = random.choice(&LETTERS);
            let letter = |random: &mut Random| {
                let letter = first + random.below((last - first + 1) as usize) as u32;
                char::from_u32(letter).expect("a letter")
            };
            let capital = letter(random).to_uppercase();
            let others = (0..1 + random.below(9)).map(|_| letter(random));
            vec![Token::new(capital.chain(others).collect::<String>(), Some(Upos::X))]
        },
    },
];

fn hyphen<'a>() -> Token<'a> {
    Token::new("-", Some(Upos::PUNCT))
}

fn noun<'a>(word: impl Into<std::borrow::Cow<'a, str>>) -> Token<'a> {
    Token::new(word, Some(Upos::NOUN))
}

/// Returns the name of a model with a hyphen and a number: `F-16`, `MiG-21`.
fn model(random: &mut Random) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIKLMNOPRSTUVWXZ";
    let count = *random.choice(&[1, 1, 2, 2, 3]);
    let mut name: String = (0..count).map(|_| char::from(*random.choice(LETTERS))).collect();
    if count > 1 {
        match random.below(8) {
            0..3 => {}
            3 => name[1..].make_ascii_lowercase(),
            other => name = ["MiG", "Mi", "Tu", "An"][other - 4].to_string(),
        }
    }
    let most = *random.choice(&[9, 99, 999]);
    name += &format!("-{}", 1 + random.below(most));
    if random.chance(0.3) {
        name.push(char::from(*random.choice(b"ABCDEF")));
    }
    name
}

/// Returns a number of some digits that does not start with a 0.
fn digits(count: usize, random: &mut Random) -> String {
    let first = char::from(b'1' + random.below(9) as u8);
    let others = (1..count).map(|_| char::from(b'0' + random.below(10) as u8));
    std::iter::once(first).chain(others).collect()
}

/// Makes pieces of sentences of Polish with words that look like a verb with an ending,
/// with verbs and other words that have one, with the [`KINDS`] of words that the corpus
/// has rarely, and in capital letters (see [`IN_CAPITALS`]). See
/// [`Additions`](super::attached::Additions).
///
/// For each of the `copies`, there are two pieces with each word that looks like a verb
/// with an ending, eight with each verb in `-am`, one with each of the other words that an
/// ending is attached to, and half of one with each verb in the past tense and each of its
/// endings. Too few of one kind, and the models cut it wrongly: with a quarter of a piece
/// for each verb in the past tense, those that tag cut only 70% of these in `-ście`, and
/// with four for each in `-am`, they cut `działam`, too.
///
/// A piece has up to four words on each side of the new one. Whole paragraphs would make
/// the corpus several times as large.
///
/// # Errors
/// Returns a message if the corpus lacks what they are made of.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let places = Places::new(lines)?;
    let at = |&(line, index): &Place| lines[line][index].clone();
    let word = |places: &[Place], random: &mut Random| at(random.choice(places));
    let all = Words::new(lines);
    let cut: BTreeSet<String> = places
        .endings
        .iter()
        .map(|place| join(&cut_word(lines, place)).to_lowercase())
        .collect();
    let nouns: Vec<Token> = words_like_verbs(&all, &cut)
        .into_iter()
        .map(|(word, tag)| Token::new(word, Some(tag)))
        .collect();
    if nouns.is_empty() {
        return Err("no sentence has a word that looks like a verb with an ending".to_string());
    }
    let mut added = Vec::new();
    for noun in &nouns {
        for _ in 0..2 * copies {
            let place = random.choice(&places.nouns_in_em);
            added.push(piece(lines, place, vec![noun.clone()], random));
        }
    }
    for verb in verbs_in_am(&all) {
        for _ in 0..8 * copies {
            let place = random.choice(&places.endings);
            let mut verb = vec![Token::new(verb.clone(), Some(Upos::VERB))];
            capitalize_half(&mut verb, random);
            added.push(piece(lines, place, verb, random));
        }
    }
    for verb in verbs_with_endings(&all) {
        for _ in 0..copies.div_ceil(2) {
            let place = random.choice(&places.endings);
            added.push(piece(lines, place, verb.clone(), random));
        }
    }
    for ways in others_with_endings(lines, &places.endings, &all).values() {
        for _ in 0..copies {
            let mut new = random.choice(ways).clone();
            capitalize_half(&mut new, random);
            let place = random.choice(&places.endings);
            added.push(piece(lines, place, new, random));
        }
    }
    for kind in KINDS {
        for _ in 0..kind.weight * copies {
            let new = (kind.make)(&places, &word, random);
            let place = random.choice((kind.places)(&places));
            added.push(piece(lines, place, new, random));
        }
    }
    for _ in 0..IN_CAPITALS * copies {
        let place = random.choice(&places.endings);
        added.push(in_capitals(piece(lines, place, cut_word(lines, place), random)));
        let place = random.choice(&places.nouns_in_em);
        let like_verb = random.choice(&nouns).clone();
        added.push(in_capitals(piece(lines, place, vec![like_verb], random)));
        let place = random.choice(&places.like_endings);
        added.push(in_capitals(piece(lines, place, vec![at(place)], random)));
    }
    Ok(added)
}

/// Gives the first word of half of the lines a capital letter.
fn capitalize_half(line: &mut Line, random: &mut Random) {
    if let Some(word) = capitalized(&line[0].word).filter(|_| random.chance(0.5)) {
        line[0].word = word.into();
    }
}

/// Copies up to four words on each side of a place, and puts new ones in that of the
/// string of letters that ends there, or of the one word that is there.
fn piece<'a>(
    lines: &[Line<'a>],
    &(line, index): &Place,
    new: Line<'a>,
    random: &mut Random,
) -> Line<'a> {
    let first = index + 1 - cut_word(lines, &(line, index)).len().max(1);
    let line = &lines[line];
    let mut start = first.saturating_sub(2 * random.below(5));
    // No piece starts with the ending of a verb.
    while (1..first).contains(&start)
        && [start - 1, start].iter().all(|&index| is_letters(&line[index].word))
    {
        start -= 1;
    }
    let end = line.len().min(index + 1 + 2 * random.below(5));
    let words = [&line[start..first], &new, &line[index + 1..end]].concat();
    let is_word = |token: &Token| !token.is_whitespace();
    let first = words.iter().position(is_word).unwrap_or(0);
    let last = words.iter().rposition(is_word).unwrap_or(0);
    words[first..=last].to_vec()
}

/// Returns the words of the string of letters that ends at a place: `zrobił|em`.
fn cut_word<'a>(lines: &[Line<'a>], &(line, index): &Place) -> Line<'a> {
    let line = &lines[line][..=index];
    let count = line.iter().rev().take_while(|token| is_letters(&token.word)).count();
    line[index + 1 - count..].to_vec()
}

/// Joins the words of a line to the text that they are.
fn join(line: &[Token]) -> String {
    line.iter().map(|token| &*token.word).collect()
}

/// Writes a line in capital letters, as a headline.
fn in_capitals(mut line: Line<'_>) -> Line<'_> {
    for token in &mut line {
        token.word = token.word.to_uppercase().into();
    }
    line
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::corpus::testing::{check_mend, line, text};

    /// Sentences that have all that the additions are made of.
    const SENTENCES: [&str; 5] = [
        "Był/VERB| |przed/ADP| |domem/NOUN| |oddziału/NOUN|./PUNCT",
        "Widzi/VERB| |Anna/PROPN| |psa/NOUN| |i/CCONJ| |PKP/PROPN|./PUNCT",
        "zrobił/VERB|em/AUX| |to/PRON| |i/CCONJ| |jadł/VERB|em/AUX| |jadło/NOUN",
        "Ma/VERB| |specjalistów/NOUN|,/PUNCT| |już/ADV| |coś/PRON| |działają/VERB",
        "żeby/SCONJ|m/AUX| |wiedzieć/VERB",
    ];

    /// The sentences that a function makes of others, in the same order, with a `9`
    /// for each digit.
    fn made(
        sentences: &[&str],
        add: impl for<'a> Fn(&[Line<'a>], &mut Random) -> Result<Vec<Line<'a>>, String>,
    ) -> Result<Vec<String>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let added = add(&lines, &mut Random::new(0, "test"))?;
        let shape = |line| text(line).replace('\t', "|").replace(|c: char| c.is_ascii_digit(), "9");
        Ok(added.iter().map(shape).collect())
    }

    #[test]
    fn test_mend() {
        check_mend(
            mend,
            &[
                (
                    "31/ADJ sierpnia/NOUN 1998/ADJ roku/NOUN|,/PUNCT 2,5",
                    "31/NUM sierpnia/NOUN 1998/NUM roku/NOUN|,/PUNCT 2,5/NUM",
                ),
                ("1.500/ADJ 3/NUM", "1.500/NUM 3/NUM"),
                // Not in digits alone, and other tags.
                ("XX/ADJ wiek/NOUN", "XX/ADJ wiek/NOUN"),
                ("90-tych/ADJ 5a/ADJ .5/ADJ %", "90-tych/ADJ 5a/ADJ .5/ADJ %"),
                ("pierwszy/ADJ 747/PROPN", "pierwszy/ADJ 747/PROPN"),
            ],
        );
    }

    #[test]
    fn test_looks_like_verb() {
        let like = "oddziałem celem skałam ziołom małym salam polom białym goleniliści \
                    specjaliście żłoby osoby siłaby żłobym słabymi słabych żłobami ŁADEM \
                    atlas hałas Charles sylaby strzelby kloby kulyby czas kres";
        let found: Vec<&str> =
            like.split_whitespace().filter(|word| looks_like_verb(word)).collect();
        assert_eq!(
            found.join(" "),
            "oddziałem celem skałam ziołom małym salam polom białym goleniliści specjaliście żłoby \
             siłaby żłobym słabymi słabych atlas hałas Charles sylaby strzelby kloby kulyby"
        );
        // Nothing stands before the end, or it is another one.
        for word in [
            "łem", "łby", "liści", "by", "bym", "dom", "domem", "grobem", "doby", "las", "lby", "",
        ] {
            assert!(!looks_like_verb(word), "{word}");
        }
    }

    #[test]
    fn test_verbs_with_endings() {
        let sentences = [
            "zrobił/VERB| |był/AUX| |byli/AUX| |mogli/VERB| |mogły/VERB| |zrobił/VERB",
            // The present tense, a noun, a capital letter and the other forms.
            "myśli/VERB| |podział/NOUN| |podział/VERB| |wydział/VERB| |wydział/NOUN| |Wziął/VERB| |WZIĄŁ/VERB| |była/AUX",
            "jeśli/SCONJ| |jeśły/NOUN| |zwykł/ADJ| |robi/VERB| |działa/VERB| |działy/NOUN",
            // `działy` and `dzieły` may be of verbs.
            "wstała/VERB| |wstały/VERB| |wstałać/NOUN| |dzieli/VERB| |dzieły/VERB| |dzielić/VERB",
            // An adjective does not count.
            "zmarł/VERB| |zmarł/ADJ",
            // The vowel changes, if it is the last one.
            "niósł/VERB| |nieśli/VERB| |wrócił/VERB| |znaleźli/VERB| |znalazły/VERB",
            "określi/VERB| |okrasły/NOUN| |wiozły/VERB| |wieźli/VERB| |zniosła/VERB| |zniósł/VERB",
            "krzyknęła/VERB| |krzyknął/VERB| |zaczęli/VERB| |zaczęły/VERB| |pękła/VERB| |pąkł/VERB",
            "jadły/VERB| |jedli/VERB| |zgromła/VERB| |zgrómły/VERB| |obromła/VERB| |óbromły/VERB",
        ];
        let found = made(&sentences, |lines, _| Ok(verbs_with_endings(&Words::new(lines))));
        let found = found.expect("sentences").join(" ");
        let expected = "byli/AUX|ście/AUX był/AUX|em/AUX był/AUX|eś/AUX była/AUX|m/AUX \
                        była/AUX|ś/AUX jedli/VERB|ście/AUX krzyknął/VERB|em/AUX \
                        krzyknął/VERB|eś/AUX krzyknęła/VERB|m/AUX krzyknęła/VERB|ś/AUX \
                        mogli/VERB|ście/AUX nieśli/VERB|ście/AUX niosł/VERB|em/AUX \
                        niosł/VERB|eś/AUX pąkł/VERB|em/AUX pąkł/VERB|eś/AUX pękła/VERB|m/AUX \
                        pękła/VERB|ś/AUX wieźli/VERB|ście/AUX wrócił/VERB|em/AUX \
                        wrócił/VERB|eś/AUX wstała/VERB|m/AUX wstała/VERB|ś/AUX \
                        zaczęli/VERB|ście/AUX zgromła/VERB|m/AUX zgromła/VERB|ś/AUX \
                        zmarł/VERB|em/AUX zmarł/VERB|eś/AUX znaleźli/VERB|ście/AUX \
                        zniosła/VERB|m/AUX zniosła/VERB|ś/AUX zniosł/VERB|em/AUX \
                        zniosł/VERB|eś/AUX zrobił/VERB|em/AUX zrobił/VERB|eś/AUX";
        assert_eq!(found, expected);
    }

    #[test]
    fn test_others_with_endings() {
        let sentences = [
            "by/AUX|m/AUX| |by/SCONJ|m/AUX| |Żeby/SCONJ|ś/AUX| |żeby/SCONJ|ś/AUX",
            // A verb in the past tense, and a string that is there whole, too.
            "zrobił/VERB|em/AUX| |była/AUX|by/AUX|m/AUX| |co/PRON|ś/AUX| |coś/PRON| |Co/PRON|ś/AUX",
            "powinni/VERB|ście/AUX|./PUNCT",
        ];
        let found = made(&sentences, |lines, _| {
            let endings = places(lines, |line, index| {
                line[index].tag == Some(Upos::AUX)
                    && !line.get(index + 1).is_some_and(|next| is_letters(&next.word))
            });
            let found = others_with_endings(lines, &endings, &Words::new(lines));
            Ok(found.into_values().flatten().collect())
        });
        let expected = [
            "by/AUX|m/AUX",
            "by/SCONJ|m/AUX",
            "powinni/VERB|ście/AUX",
            "Żeby/SCONJ|ś/AUX",
            "żeby/SCONJ|ś/AUX",
        ];
        assert_eq!(found, Ok(expected.map(String::from).to_vec()));
    }

    #[test]
    fn test_verbs_in_am() {
        let corpus = line(
            "działają/VERB\t \tzasila/VERB\t \tzasilać/VERB\t \tposłać/VERB\t \tśpiewają/VERB\t \t\
             oddalać/VERB\t \toddala/NOUN\t \tuchylają/ADJ\t \tZapalają/VERB\t \tposyłasz/VERB\t \t\
             rozmyślamy/VERB\t \tocala/VERB\t \tzaleją/VERB\t \tskała/NOUN\t \tobala/ADJ\t \t\
             napisala/VERB\t \tnapisała/VERB\t \tdbała/VERB\t \twoła/VERB\t \twołać/VERB",
        );
        let found = verbs_in_am(&Words::new(&[corpus]));
        let expected = ["działam", "ocalam", "posyłam", "rozmyślam", "wołam", "zapalam", "zasilam"];
        assert_eq!(found, expected.map(String::from).into());
    }

    #[test]
    fn test_stem_in_l() {
        let corpus = line(
            "kowal/NOUN\t \tskał/NOUN\t \tskałę/NOUN\t \tsił/NOUN\t \tsiłą/NOUN\t \tJabłoński/PROPN\t \t\
             Michał/PROPN\t \tskrzydł/VERB",
        );
        let corpus = [corpus];
        let words = Words::new(&corpus);
        for (word, stem) in [
            ("oddziału", Some("oddział")),
            ("generałowi", Some("generał")),
            ("generałów", Some("generał")),
            ("krzesło", Some("krzesł")),
            ("hotelu", Some("hotel")),
            // The corpus has `kowal` and `Michał`, and no noun `skrzydł`.
            ("kowala", Some("kowal")),
            ("Michała", Some("Michał")),
            ("skrzydła", None),
            ("minerał", Some("minerał")),
            ("bal", Some("bal")),
            // Another stem in the other forms, feminine nouns, and other letters.
            ("węgiel", None),
            ("zespół", None),
            ("skała", None),
            ("siła", None),
            ("domu", None),
            ("słów", None),
        ] {
            assert_eq!(stem_in_l(word, &words), stem, "{word}");
        }
    }

    #[test]
    fn test_words_like_verbs() {
        let sentences = [
            // The word itself, and one that it makes: `działem`, `krzesłem`,
            // `hotelem`.
            "celem/NOUN| |działu/NOUN| |krzesło/NOUN| |hotelu/NOUN",
            "całym/ADJ| |jeśliby/SCONJ| |mgliście/ADV| |białym/ADJ| |ponieważ/SCONJ",
            "specjalistów/NOUN| |Michałem/PROPN| |realistą/NOUN| |Nobliści/PROPN",
            // A word that is short, of other letters or with another tag.
            "lem/NOUN| |zło/NOUN| |MAŁEM/NOUN| |e-celem/NOUN| |byłem/VERB| |listów/NOUN",
            // Only a noun has these forms.
            "złemu/ADJ| |mału/ADJ| |mało/ADV| |oczywista/ADJ| |falista/ADJ",
            // A verb has the same form, or is typed like it without diacritics.
            "jadło/NOUN| |Budziło/PROPN| |dal/NOUN| |balem/NOUN",
            // So are these, with `ś`. `małym` is an adjective more often.
            "Charles/PROPN| |atlas/NOUN| |małym/NOUN| |małym/ADJ| |małym/ADJ| |les/NOUN",
            // The next word is a mark.
            "wałem/NOUN|,/PUNCT",
        ];
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let cut = BTreeSet::from(["jadłem", "budziłem", "dałem", "bałem"].map(String::from));
        let found: BTreeSet<String> = words_like_verbs(&Words::new(&lines), &cut)
            .iter()
            .map(|(word, tag)| format!("{word}/{tag}"))
            .collect();
        let small = [
            "celem/NOUN",
            "działem/NOUN",
            "krzesłem/NOUN",
            "hotelem/NOUN",
            "całym/ADJ",
            "jeśliby/SCONJ",
            "mgliście/ADV",
            "białym/ADJ",
            "specjaliści/NOUN",
            "specjaliście/NOUN",
            "realiści/NOUN",
            "realiście/NOUN",
            "wałem/NOUN",
            "atlas/NOUN",
            "małym/ADJ",
        ];
        let mut expected: BTreeSet<String> = small.iter().map(|word| word.to_string()).collect();
        expected.extend(small.iter().filter_map(|word| capitalized(word)));
        expected.extend(["Michałem/PROPN", "Nobliści/PROPN", "Charles/PROPN"].map(String::from));
        assert_eq!(found, expected);
    }

    #[test]
    fn test_capitalized() {
        assert_eq!(capitalized("łodzią").as_deref(), Some("Łodzią"));
        for word in ["Łódź", "", "9a"] {
            assert_eq!(capitalized(word), None, "{word}");
        }
    }

    /// What each of the kinds makes, at its place in a sentence.
    #[test]
    fn test_kinds() {
        // `gem` is the noun in `-em` that the places need, too short for a part of
        // another noun.
        const NAMES: [&str; 3] = [
            "a/CCONJ| |Anna/PROPN| |b/CCONJ| |kot/NOUN| |c/CCONJ| |Al/PROPN|,/PUNCT| |UE/PROPN",
            "d/CCONJ|,/PUNCT| |domy/NOUN|./PUNCT| |NATO/PROPN|./PUNCT| |WYDAWNICTWO/PROPN",
            "e/CCONJ| |gem/NOUN| |f/CCONJ| |zna/VERB|m/AUX",
        ];
        let kind = |index: usize| -> BTreeSet<String> {
            made(&NAMES, |lines, random| {
                let places = Places::new(lines)?;
                let word = |places: &[Place], random: &mut Random| {
                    let &(line, index) = random.choice(places);
                    lines[line][index].clone()
                };
                let make = KINDS[index].make;
                Ok((0..4000).map(|_| make(&places, &word, random)).collect())
            })
            .expect("sentences")
            .into_iter()
            .collect()
        };
        let set = |words: &[&str]| -> BTreeSet<String> {
            words.iter().map(|word| word.to_string()).collect()
        };
        assert_eq!(kind(0), set(&["Anna/PROPN|-/PUNCT|Anna/PROPN"]));
        let articles = ["al", "el", "ad", "an", "as", "ar", "at", "asz"];
        let expected = articles.map(|article| format!("{article}-Anna/PROPN"));
        assert_eq!(kind(2), expected.into_iter().collect());
        assert_eq!(
            kind(3),
            set(&[
                "UE/PROPN|-/PUNCT|UE/PROPN",
                "UE/PROPN|-/PUNCT|NATO/PROPN",
                "NATO/PROPN|-/PUNCT|UE/PROPN",
                "NATO/PROPN|-/PUNCT|NATO/PROPN",
            ])
        );
        assert_eq!(kind(4), set(&["domy/NOUN|-/PUNCT|domy/NOUN"]));
        let keys = "C D E F G A H B Es As Des Fis";
        let keys: BTreeSet<String> = keys
            .split(' ')
            .flat_map(|key| {
                let small = key.to_lowercase();
                [
                    format!("{key}/NOUN|-/PUNCT|dur/NOUN"),
                    format!("{small}/NOUN|-/PUNCT|moll/NOUN"),
                ]
            })
            .collect();
        assert_eq!(kind(5), keys);
        let (mut numbers, mut units) = (BTreeSet::new(), BTreeSet::new());
        for made in kind(6) {
            let (number, unit) = made.split_once("/NUM|").expect("a number");
            let (space, unit) = unit.split_once('|').expect("a space");
            numbers.insert(format!("{number}{space}"));
            units.insert(unit.to_string());
        }
        assert_eq!(
            numbers,
            set(&["9,9 ", "9 ", "99 ", "999 ", "9,9\u{A0}", "9\u{A0}", "99\u{A0}", "999\u{A0}"])
        );
        let mut expected = BTreeSet::new();
        for unit in ["km²", "m²", "m³", "cm²", "cm³", "km³"] {
            expected.insert(format!("{unit}/NOUN"));
            for of in ["W", "kWh", "g", "mg", "kg", "zł", "os"] {
                expected.insert(format!("{of}/NOUN|//PUNCT|{unit}/NOUN"));
            }
        }
        assert_eq!(units, expected);
        let mut eras = BTreeSet::new();
        for (year, space) in ["9", "99", "999"]
            .into_iter()
            .flat_map(|year| [" ", "\u{A0}"].map(|space| (year, space)))
        {
            for era in ["n.e", "p.n.e"] {
                eras.insert(format!("{year}/NUM|{space}|{era}/NOUN|./PUNCT"));
                eras.insert(format!(
                    "{year}/NUM|{space}|r/NOUN|./PUNCT|{space}|{era}/NOUN|./PUNCT"
                ));
            }
        }
        assert_eq!(kind(7), eras);
        let scripts = ["ая", "αω", "את", "اغ"].map(|ends| {
            let [first, last] = ends.chars().collect::<Vec<_>>()[..] else {
                unreachable!()
            };
            first..=last
        });
        let mut found = [[false; 11]; 4];
        for made in kind(8) {
            let word = made.strip_suffix("/X").expect("the tag");
            let others: Vec<char> = word.chars().skip(1).collect();
            let script =
                scripts.iter().position(|script| script.contains(&others[0])).expect("a script");
            assert!(others.iter().all(|letter| scripts[script].contains(letter)), "{word}");
            let capital = word.chars().next().unwrap();
            assert!(capital.to_lowercase().all(|letter| scripts[script].contains(&letter)));
            assert!(!capital.is_lowercase(), "{word}");
            found[script][word.chars().count()] = true;
        }
        assert!(found.iter().all(|lengths| lengths[2..].iter().all(|found| *found)), "{found:?}");

        let models = kind(1);
        let is_small = |name: &str| name[1..].chars().all(|c| c.is_ascii_lowercase());
        // `Abc-9`
        let has_small = |made: &String| made.find('-') == Some(3) && is_small(&made[..3]);
        assert!(models.iter().any(has_small), "{models:?}");
        for model in ["A-9/PROPN", "AB-99/PROPN", "MiG-99/PROPN", "An-9/PROPN", "B-999F/PROPN"] {
            // Any letter stands for the first one.
            let shape = |model: &str| {
                let (name, number) = model.split_once('-').unwrap();
                let upper = |c: char| if c.is_ascii_uppercase() { 'A' } else { c };
                let name: String = name.chars().map(upper).collect();
                format!("{name}-{}", number.chars().map(upper).collect::<String>())
            };
            assert!(models.iter().any(|made| shape(made) == shape(model)), "{model}");
        }
        for model in &models {
            let name = model.strip_suffix("/PROPN").expect("a name");
            let (name, number) = name.split_once('-').expect("a hyphen");
            assert!(
                (1..=3).contains(&name.len()) && name.starts_with(char::is_uppercase),
                "{model}"
            );
            let number = number.trim_end_matches(char::is_alphabetic);
            assert!((1..=3).contains(&number.len()), "{model}");
        }
    }

    #[test]
    fn test_digits() {
        let mut random = Random::new(0, "test");
        let numbers: BTreeSet<String> = (0..2000).map(|_| digits(2, &mut random)).collect();
        assert_eq!(numbers, (10..100).map(|number: u32| number.to_string()).collect());
    }

    /// Up to four words stand before the new ones, and up to four after them.
    #[test]
    fn test_piece() {
        const SENTENCE: &str = "a| |b|,| |c| |d| |e| |N| |f| |g|.| |h| |i| |j";
        let pieces: BTreeSet<String> = made(&[SENTENCE], |lines, random| {
            let index = lines[0].iter().position(|token| token.word == "N").unwrap();
            let new = || vec![Token::new("x", None), Token::new("y", None)];
            Ok((0..400).map(|_| piece(lines, &(0, index), new(), random)).collect())
        })
        .expect("pieces")
        .into_iter()
        .collect();
        let before = ["", "e| |", "d| |e| |", "c| |d| |e| |", ",| |c| |d| |e| |"];
        let after = ["", "| |f", "| |f| |g", "| |f| |g|.", "| |f| |g|.| |h"];
        let expected = before
            .iter()
            .flat_map(|before| after.map(|after| format!("{before}x|y{after}")))
            .collect();
        assert_eq!(pieces, expected);
        // A string of letters goes as a whole.
        let pieces = made(&["a| |chciał|by|m| |b"], |lines, random| {
            Ok((0..50)
                .map(|_| piece(lines, &(0, 4), vec![Token::new("x", None)], random))
                .collect())
        });
        let pieces: BTreeSet<String> = pieces.expect("pieces").into_iter().collect();
        assert_eq!(pieces, ["x", "a| |x", "x| |b", "a| |x| |b"].map(String::from).into());
        // None starts within one.
        let pieces = made(&["a| |był|by|m| |b| |c"], |lines, random| {
            Ok((0..50)
                .map(|_| piece(lines, &(0, 8), vec![Token::new("x", None)], random))
                .collect())
        });
        let pieces: BTreeSet<String> = pieces.expect("pieces").into_iter().collect();
        let expected = ["x", "b| |x", "był|by|m| |b| |x", "a| |był|by|m| |b| |x"];
        assert_eq!(pieces, expected.map(String::from).into());
    }

    /// A place for a name is that of one with a space on each side and a word beyond it.
    /// A noun in `-em` may have a mark after it.
    #[test]
    fn test_places() {
        const MORE: &str = "Ala/PROPN| |de/PROPN| |Ola/PROPN| |„/PUNCT|Jan/PROPN| |Ewa/PROPN|,/PUNCT| \
                            |Iga/PROPN";
        const NOUNS: &str = "aktem/NOUN| |b-em/NOUN|,/PUNCT| |c-em/NOUN|-/PUNCT|d-em/NOUN|i/CCONJ| \
                             |e-em/NOUN|f/NOUN| |tem/PRON| |g-em/NOUN";
        let words_at = |find: fn(Places) -> Vec<Place>| {
            made(&[&SENTENCES[..], &[MORE, NOUNS]].concat(), |lines, _| {
                let found = find(Places::new(lines)?);
                Ok(found.iter().map(|&(line, index)| vec![lines[line][index].clone()]).collect())
            })
        };
        let words = |words: [&str; 3]| Ok(words.map(String::from).to_vec());
        assert_eq!(
            words_at(|places| places.names),
            Ok(["Anna/PROPN", "Ola/PROPN"].map(String::from).to_vec())
        );
        assert_eq!(
            words_at(|places| places.nouns_in_em),
            words(["domem/NOUN", "b-em/NOUN", "g-em/NOUN"])
        );
    }

    /// The last words of the strings that are cut, and these strings.
    #[test]
    fn test_endings() {
        const MORE: &str = "„/PUNCT|chciał/VERB|by/AUX|m/AUX| |jest/AUX| |że/SCONJ|ś/AUX|,/PUNCT| \
                            |2/NUM|by/AUX| |by/AUX| |pół/NUM|metra/NOUN";
        let sentences = [&SENTENCES[..], &[MORE]].concat();
        let found = made(&sentences, |lines, _| {
            let places = Places::new(lines)?.endings;
            Ok(places.iter().map(|place| cut_word(lines, place)).collect())
        });
        let expected = [
            "zrobił/VERB|em/AUX",
            "jadł/VERB|em/AUX",
            "żeby/SCONJ|m/AUX",
            "chciał/VERB|by/AUX|m/AUX",
            "że/SCONJ|ś/AUX",
        ];
        assert_eq!(found, Ok(expected.map(String::from).to_vec()));
    }

    #[test]
    fn test_additions() {
        let add = |copies| made(&SENTENCES, |lines, random| additions(lines, copies, random));
        let added = add(3).expect("sentences");
        // `oddziałem`, `specjaliści` and `specjaliście`, each with a capital letter too;
        // `działam`; `zrobił` and `jadł` with `em` and `eś`, and no noun `jadłem`; and
        // `żeby|m`.
        let words = 6 * 2 * 3 + 8 * 3 + 2 * 2 * 2 + 3;
        let kinds: usize = KINDS.iter().map(|kind| kind.weight).sum();
        assert_eq!((kinds, added.len()), (362, words + 3 * (kinds + 3 * IN_CAPITALS)));
        assert!(!added.iter().any(|line| line.to_lowercase().contains("jadłem")));
        for (word, expected) in [
            ("oddziałem/NOUN", 6),
            ("Oddziałem/NOUN", 6),
            ("specjaliści/NOUN", 6),
            ("Specjaliście/NOUN", 6),
        ] {
            let has_word = |line: &&String| line.split('|').any(|other| other == word);
            assert_eq!(added.iter().filter(has_word).count(), expected, "{word}");
        }
        let has_verb = |line: &&String| {
            ["działam/VERB", "Działam/VERB"].iter().any(|verb| line.contains(verb))
        };
        assert_eq!(added.iter().filter(has_verb).count(), 24);
        // A word with an ending, a word that looks like one, and one that only ends like
        // an ending, in capital letters.
        let in_capitals = |parts: &[&str]| {
            let is_one = |line: &&String| {
                !line.contains(char::is_lowercase) && parts.iter().any(|part| line.contains(part))
            };
            added.iter().filter(is_one).count()
        };
        let cut = ["ZROBIŁ/VERB|EM/AUX", "JADŁ/VERB|EM/AUX", "ŻEBY/SCONJ|M/AUX"];
        assert_eq!(in_capitals(&cut), 3 * IN_CAPITALS);
        assert_eq!(in_capitals(&["ODDZIAŁEM/NOUN", "SPECJALIŚCI"]), 3 * IN_CAPITALS);
        assert_eq!(in_capitals(&["DOMEM/NOUN", "COŚ/PRON"]), 3 * IN_CAPITALS);
        // In the place of `domem`, in that of a name, and in that of a noun.
        for part in [
            "przed/ADP| |oddziałem/NOUN",
            "Widzi/VERB| |Anna/PROPN|-/PUNCT|Anna/PROPN",
            "Widzi/VERB| |PKP/PROPN|-/PUNCT|PKP/PROPN",
        ] {
            assert!(added.iter().any(|line| line.contains(part)), "{part}");
        }
        // Each verb in the place of the other one.
        let added = add(40).expect("sentences");
        for part in [
            "jadł/VERB|em/AUX| |to/PRON",
            "i/CCONJ| |zrobił/VERB|em/AUX",
            "i/CCONJ| |działam/VERB",
            "i/CCONJ| |Działam/VERB",
            "żeby/SCONJ|m/AUX| |to/PRON",
            "Żeby/SCONJ|m/AUX| |to/PRON",
        ] {
            assert!(added.iter().any(|line| line.contains(part)), "{part}");
        }
        assert_eq!(add(0), Ok(Vec::new()));
    }

    /// What the corpus must have, each of which one of the sentences lacks.
    #[test]
    fn test_additions_errors() {
        type Case<'a> = (&'a [(&'a str, &'a str)], &'a str);
        let cases: [Case; 5] = [
            (&[("domem", "dworze")], "a noun in `-em`"),
            (&[("Anna/PROPN", "kto/PRON")], "a name between two spaces"),
            (&[("PKP/PROPN", "kto/PRON")], "an acronym"),
            (&[("m/AUX", "m/PART")], "a verb with an ending"),
            (
                &[("oddziału", "domu"), ("specjalistów", "psów")],
                "a word that looks like a verb with an ending",
            ),
        ];
        let failures: Vec<String> = cases
            .into_iter()
            .filter_map(|(words, what)| {
                let sentences = SENTENCES.map(|text| {
                    words
                        .iter()
                        .fold(text.to_string(), |text, (word, other)| text.replace(word, other))
                });
                let sentences = sentences.each_ref().map(String::as_str);
                let got = made(&sentences, |lines, random| additions(lines, 1, random));
                let message = format!("no sentence has {what}");
                (got.as_ref() != Err(&message)).then(|| format!("{words:?}: {got:?}"))
            })
            .collect();
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
