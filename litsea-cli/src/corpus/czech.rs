//! What the text of UD Czech-CAC lacks (issue #430).
//!
//! The treebank is the Czech Academic Corpus, newspapers, administrative and
//! scientific texts of the 1970s and 1980s. Its first version left out the
//! punctuation, the numbers in digits and some of the units. The punctuation was
//! put back later, but the numbers are still `#`, and units, initials and some
//! other things `*`. A model trained on it as it is had a Tagged Word F1 of 93.6%
//! on the news of UD Czech-PUD, and one trained on what these functions make of
//! it 95.6% (means over ten models).
//!
//! [`mend`] closes the spaces that the text of the treebank has in the wrong
//! places, [`restore`] writes numbers and units for the wildcards, and
//! [`additions`] makes sentences with abbreviations and with other words that
//! the treebank does not have.
//!
//! The words are those of the Czech treebanks of UD, which cut a period and a
//! hyphen from every word, and the letters from the digits: `např` `.`,
//! `je` `-` `li`, `31` `.`, `53` `letého`, `F` `1`. A number stays whole with
//! its decimals and with the spaces before its thousands.

use std::collections::BTreeMap;

use litsea::Upos;

use super::abbreviations::{Place, places};
use super::attached::copy;
use super::conllu::{Sentence, Word};
use super::random::Random;
use super::{Line, Token};

/// The wildcard of the treebank for a number.
const NUMBER: &str = "#";
/// The wildcard of the treebank for a unit, an initial or an abbreviation.
const OTHER: &str = "*";

/// Moves the spaces of a sentence of UD Czech-CAC to where Czech has them. Text
/// with its spaces in the right places stays as it is.
pub(super) fn mend(mut sentence: Sentence) -> Option<Sentence> {
    let words = &mut sentence.words;
    let space_after: Vec<bool> = words.iter().map(|word| word.space_after).collect();
    let quotes: Vec<usize> = (0..words.len()).filter(|n| words[*n].text == "\"").collect();
    let mut opens = quotes.first().is_some_and(|first| {
        // A quotation of several sentences has one of its marks in this one.
        let ends_quotation =
            *first > 0 && matches!(words[first - 1].text.as_str(), "," | "." | "?" | "!");
        quotes.len().is_multiple_of(2) || !ends_quotation
    });
    for n in 0..words.len() {
        let text = |n: usize| words.get(n).map_or("", |word| word.text.as_str());
        match text(n) {
            "\"" => {
                // A space on one side alone tells which mark it is.
                let space_before = n == 0 || space_after[n - 1];
                if space_before != space_after[n] {
                    opens = space_before;
                }
                if opens {
                    words[n].space_after = false;
                } else if n > 0 {
                    words[n - 1].space_after = false;
                }
                opens = !opens;
            }
            "(" => words[n].space_after = false,
            // `je- li`, `není - li` and `Praha- východ`, but not a dash or
            // `dvou- i třídenní`.
            "-" if n > 0 => {
                let is_range = text(n - 1) == NUMBER && text(n + 1) == NUMBER;
                let is_part = !words[n - 1].space_after && !JOINTS.contains(&text(n + 1));
                if text(n + 1) == "li" || is_range || is_part {
                    words[n - 1].space_after = false;
                    words[n].space_after = false;
                }
            }
            // `je-lito`, `Elektro-Pragaservis`: no two words are written as one.
            word if word.ends_with(char::is_alphabetic) && starts_with_letter(text(n + 1)) => {
                words[n].space_after = true;
            }
            _ => {}
        }
        if n > 0 && is_closing(&words[n]) {
            words[n - 1].space_after = false;
        }
    }
    Some(sentence)
}

/// Words and marks between two numbers of the same kind (`od 5. do 7. května`) or
/// two parts of a word (`dvou- i třídenní`).
const JOINTS: [&str; 7] = ["až", "a", "do", "i", "nebo", ",", "-"];

/// Whether a word is a mark that no space stands before.
fn is_closing(word: &Word) -> bool {
    matches!(word.text.as_str(), "." | "," | ":" | ";" | "?" | "!" | ")")
}

fn starts_with_letter(word: &str) -> bool {
    word.starts_with(char::is_alphabetic)
}

const MONTHS: [&str; 12] = [
    "ledna",
    "února",
    "března",
    "dubna",
    "května",
    "června",
    "července",
    "srpna",
    "září",
    "října",
    "listopadu",
    "prosince",
];

/// Words before a year.
const YEAR: [&str; 7] = ["rok", "roku", "roce", "rokem", "letech", "léta", "ročník"];

/// Words after an ordinal. Those that stand after a number of things too, such
/// as `schůze`, are not among them.
const COUNTED: [&str; 20] = [
    "století",
    "sjezd",
    "sjezdu",
    "sjezdem",
    "výročí",
    "výročím",
    "ročník",
    "ročníku",
    "čtvrtletí",
    "pololetí",
    "zasedání",
    "místo",
    "místě",
    "kola",
    "třídy",
    "třídě",
    "kategorii",
    "pětiletky",
    "pětiletku",
    "pětiletce",
];

/// Units after a number, those that are often written more often.
const UNITS: [(&str, Upos); 15] = [
    ("%", Upos::SYM),
    ("%", Upos::SYM),
    ("%", Upos::SYM),
    ("%", Upos::SYM),
    ("%", Upos::SYM),
    ("%", Upos::SYM),
    ("km", Upos::NOUN),
    ("m", Upos::NOUN),
    ("cm", Upos::NOUN),
    ("mm", Upos::NOUN),
    ("kg", Upos::NOUN),
    ("g", Upos::NOUN),
    ("Kč", Upos::NOUN),
    ("l", Upos::NOUN),
    ("h", Upos::NOUN),
];

const ROMAN: [&str; 21] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
    "XVI", "XVII", "XVIII", "XIX", "XX", "XXI",
];

/// Writes numbers, units and initials for the wildcards of a line, or returns
/// `None` if nothing around a `*` tells what it stands for.
pub(super) fn restore<'a>(line: Line<'a>, random: &mut Random) -> Option<Line<'a>> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        // The next word after a space.
        let next = line.get(index + 1).filter(|t| t.is_space()).and(line.get(index + 2));
        match &*token.word {
            NUMBER => {
                let (before, after) = (&line[..index], &line[index + 1..]);
                let before = nearest_words(before.iter().rev());
                let (number, is_ordinal) = number(&before, &nearest_words(after.iter()), random);
                result.push(Token::new(number, token.tag));
                if is_ordinal {
                    result.push(Token::new(".", token.tag.map(|_| Upos::PUNCT)));
                }
            }
            // `v letech # * #`, `rozměry # * #`: a dash or a `×`.
            OTHER if next.is_some_and(|token| token.word == NUMBER) => return None,
            OTHER => {
                let is_after_number = match result.as_slice() {
                    [.., number, space] => space.is_space() && is_number(number),
                    _ => false,
                };
                if is_after_number {
                    let (unit, tag) = *random.choice(&UNITS);
                    if unit == "%" && random.chance(0.3) {
                        result.pop();
                    }
                    result.push(Token::new(unit, token.tag.map(|_| tag)));
                } else if next.is_some_and(is_name) {
                    result.push(Token::new(letter(random), token.tag.map(|_| Upos::PROPN)));
                    result.push(Token::new(".", token.tag.map(|_| Upos::PUNCT)));
                } else {
                    return None;
                }
            }
            _ => result.push(token.clone()),
        }
    }
    Some(result)
}

/// Returns the first three words of some tokens.
fn nearest_words<'l>(tokens: impl Iterator<Item = &'l Token<'l>>) -> Vec<&'l str> {
    tokens
        .filter(|token| !token.is_space())
        .take(3)
        .map(|token| &*token.word)
        .collect()
}

fn is_number(token: &Token) -> bool {
    token.tag == Some(Upos::NUM) || token.word.ends_with(|c: char| c.is_ascii_digit())
}

fn is_name(token: &Token) -> bool {
    token
        .tag
        .map_or(token.word.starts_with(char::is_uppercase), |tag| tag == Upos::PROPN)
}

/// Returns a number that fits the words around it, and whether it is an
/// ordinal, which a period follows.
///
/// # Arguments
/// * `before` - The words before it, the nearest one first.
/// * `after` - The words after it, up to three.
fn number(before: &[&str], after: &[&str], random: &mut Random) -> (String, bool) {
    // `od # do # května`, `# a # století`: the word after both.
    let after = match after {
        [joint, NUMBER, after] if JOINTS.contains(joint) => after,
        [after, ..] => after,
        [] => "",
    };
    let is_year = |word: Option<&&str>| word.is_some_and(|w| YEAR.contains(&&*w.to_lowercase()));
    if MONTHS.contains(&after) {
        return (between(1, 31, random), true);
    }
    // `v roce #`, `v letech # až #`
    let joins = before.first().is_some_and(|word| JOINTS.contains(word));
    if is_year(before.first()) || joins && is_year(before.get(2)) {
        return (year_of(random).to_string(), false);
    }
    if COUNTED.contains(&after) {
        if random.chance(0.25) {
            return (random.choice(&ROMAN).to_string(), true);
        }
        return (between(1, 30, random), true);
    }
    (cardinal(random), false)
}

fn between(from: usize, to: usize, random: &mut Random) -> String {
    (from + random.below(to - from + 1)).to_string()
}

/// Returns a year, more often one that a newspaper writes of.
fn year_of(random: &mut Random) -> usize {
    match random.below(10) {
        0 => 1100 + random.below(800),
        1..4 => 1900 + random.below(130),
        _ => 1945 + random.below(82),
    }
}

/// Returns a number as Czech writes it: with a comma before the decimals, and a
/// space or a period before the thousands.
fn cardinal(random: &mut Random) -> String {
    let three_digits = |random: &mut Random| format!("{:03}", random.below(1000));
    match random.below(100) {
        0..40 => between(1, 99, random),
        40..55 => between(100, 999, random),
        55..70 => format!("{},{}", random.below(100), random.below(10)),
        70..75 => format!("{},{:02}", random.below(100), random.below(100)),
        75..82 => between(1000, 99_999, random),
        82..92 => format!("{} {}", between(1, 999, random), three_digits(random)),
        92..94 => {
            let first = between(1, 99, random);
            format!("{first} {} {}", three_digits(random), three_digits(random))
        }
        94..97 => format!("{}.{}", between(1, 999, random), three_digits(random)),
        _ => format!("{}.{:02}", random.below(24), random.below(60)),
    }
}

/// The letters that Czech names start with.
const LETTERS: &[u8] = b"ABCDEFGHJKLMNOPRSTUVZ";

fn letter(random: &mut Random) -> String {
    char::from(*random.choice(LETTERS)).to_string()
}

/// Abbreviations and units, each with its tag in the Czech treebanks and the
/// words whose place it can take. A word with a hyphen at its end stands for
/// every word that starts like it.
const ABBREVIATIONS: &[(&str, Upos, &[&str])] = &[
    ("např.", Upos::PART, &["například"]),
    ("tzv.", Upos::ADJ, &["takzvan-"]),
    ("tj.", Upos::CCONJ, &["tedy"]),
    ("tzn.", Upos::CCONJ, &["tedy"]),
    ("resp.", Upos::ADV, &["respektive"]),
    ("popř.", Upos::ADV, &["popřípadě"]),
    ("příp.", Upos::ADV, &["případně"]),
    ("zejm.", Upos::ADV, &["zejména"]),
    ("mj.", Upos::ADV, &["například"]),
    ("max.", Upos::ADV, &["maximálně", "nejvýše"]),
    ("cca", Upos::PART, &["asi"]),
    ("č.", Upos::NOUN, &["číslo", "čísla", "čísle", "čísel"]),
    ("čp.", Upos::NOUN, &["číslo", "čísla", "čísle"]),
    ("str.", Upos::NOUN, &["strana", "straně", "strany", "stran"]),
    ("stol.", Upos::NOUN, &["století"]),
    ("r.", Upos::NOUN, &["roku", "roce", "rok"]),
    ("roč.", Upos::NOUN, &["ročník", "ročníku"]),
    ("čl.", Upos::NOUN, &["článek", "článku", "článků"]),
    ("odst.", Upos::NOUN, &["odstavec", "odstavce", "odstavci", "článek", "článku"]),
    ("obr.", Upos::NOUN, &["obrázek", "obrázku", "obraz", "obraze", "obrazu"]),
    ("tab.", Upos::NOUN, &["tabulka", "tabulce", "tabulky"]),
    ("kap.", Upos::NOUN, &["kapitola", "kapitole", "kapitoly"]),
    ("pozn.", Upos::NOUN, &["poznámka", "poznámky", "poznámku"]),
    ("okr.", Upos::NOUN, &["okres", "okresu", "okrese"]),
    ("ul.", Upos::NOUN, &["ulice", "ulici"]),
    ("nám.", Upos::NOUN, &["náměstí"]),
    ("min.", Upos::NOUN, &["minut", "minuty"]),
    ("hod.", Upos::NOUN, &["hodin", "hodiny", "hodině"]),
    ("spol.", Upos::NOUN, &["společnost", "společnosti"]),
    ("tel.", Upos::NOUN, &["telefon", "telefonu"]),
    ("hl.", Upos::ADJ, &["hlavní", "hlavního", "hlavním"]),
    ("čs.", Upos::ADJ, &["československ-"]),
    ("mil.", Upos::NUM, &["milión-", "milion-"]),
    ("mld.", Upos::NUM, &["miliard-"]),
    ("tis.", Upos::NUM, &["tisíc", "tisíce", "tisíců"]),
    ("Kč", Upos::NOUN, &["korun", "koruny", "korunu"]),
    ("USD", Upos::NOUN, &["dolarů", "dolary", "korun"]),
    ("m", Upos::NOUN, &["metr", "metru", "metry", "metrů"]),
    ("km", Upos::NOUN, &["kilometr", "kilometru", "kilometry", "kilometrů"]),
    ("kg", Upos::NOUN, &["tun", "tuny"]),
    ("h", Upos::NOUN, &["hodin", "hodiny"]),
    ("%", Upos::SYM, &["procent", "procenta"]),
];

const TITLES: [(&str, Upos); 14] = [
    ("Dr.", Upos::NOUN),
    ("dr.", Upos::NOUN),
    ("Ing.", Upos::NOUN),
    ("ing.", Upos::NOUN),
    ("Mgr.", Upos::NOUN),
    ("Bc.", Upos::NOUN),
    ("Prof.", Upos::NOUN),
    ("prof.", Upos::NOUN),
    ("doc.", Upos::NOUN),
    ("MUDr.", Upos::NOUN),
    ("JUDr.", Upos::NOUN),
    ("PhDr.", Upos::NOUN),
    ("gen.", Upos::NOUN),
    ("sv.", Upos::ADJ),
];

/// Abbreviations at the end of a list.
const AND_SO_ON: [(&str, Upos); 5] = [
    ("atd", Upos::ADV),
    ("apod", Upos::ADV),
    ("atp", Upos::ADV),
    ("ap", Upos::ADV),
    ("aj", Upos::ADJ),
];

/// `latinsky`, `anglicky` and so on, before a name in that language.
const IN_LANGUAGE: [&str; 6] = ["lat", "angl", "něm", "fr", "rus", "řec"];

/// Abbreviations that are often written before a number without a space.
const BEFORE_NUMBER: [&str; 6] = ["č", "str", "čl", "odst", "obr", "tab"];

/// Adjectives that are written after a number without a space: `53letý`.
const AFTER_DIGITS: [&str; 13] = [
    "letý",
    "letá",
    "leté",
    "letého",
    "bitový",
    "bitové",
    "procentní",
    "milimetrový",
    "denní",
    "členný",
    "členná",
    "metrový",
    "stupňový",
];

/// A kind of sentences that are made from those of the corpus.
struct Kind {
    /// How many are made for each abbreviation of [`ABBREVIATIONS`].
    weight: usize,
    /// What a sentence needs to be changed.
    what: &'static str,
    /// Whether it has that at an index.
    holds: fn(&Line, usize) -> bool,
    /// Changes it there. The number is that of the sentence among those of the
    /// kind.
    change: for<'a> fn(&mut Line<'a>, usize, usize, &mut Random),
}

/// Returns the word of a line at a distance from an index, or `None` outside of
/// the line.
fn near<'l, 'a>(line: &'l Line<'a>, index: usize, distance: isize) -> Option<&'l Token<'a>> {
    line.get(index.checked_add_signed(distance)?)
}

/// Whether the word is a first name or the like: another name follows it, and
/// none stands before it.
fn is_first_name(line: &Line, index: usize) -> bool {
    let is_proper =
        |distance| near(line, index, distance).is_some_and(|token| token.tag == Some(Upos::PROPN));
    is_proper(0)
        && line[index].word.starts_with(char::is_uppercase)
        && near(line, index, 1).is_some_and(Token::is_space)
        && is_proper(2)
        && !is_proper(-2)
}

/// Whether the word is a name of letters inside a sentence.
fn is_lone_name(line: &Line, index: usize) -> bool {
    let word = &line[index].word;
    index > 0
        && line[index].tag == Some(Upos::PROPN)
        && word.starts_with(char::is_uppercase)
        && word.chars().count() > 1
        && word.chars().all(char::is_alphabetic)
}

/// Whether the word is an integer of some digits before a space and a word that
/// `after` holds for.
fn is_integer(line: &Line, index: usize, digits: &[usize], after: fn(&Token) -> bool) -> bool {
    let word = &line[index].word;
    digits.contains(&word.len())
        && word.bytes().all(|b| b.is_ascii_digit())
        && near(line, index, 1).is_some_and(Token::is_space)
        && near(line, index, 2).is_some_and(after)
}

fn is_year(line: &Line, index: usize) -> bool {
    is_integer(line, index, &[4], |after| after.tag != Some(Upos::NOUN))
}

fn is_count(line: &Line, index: usize) -> bool {
    is_integer(line, index, &[1, 2, 3], |after| after.tag == Some(Upos::NOUN))
}

/// Whether the word is a noun before the period at the end of the sentence.
fn is_last_noun(line: &Line, index: usize) -> bool {
    index > 3
        && index + 2 == line.len()
        && line[index].tag == Some(Upos::NOUN)
        && line[index + 1].word == "."
}

/// Whether the word is an adjective before a space and a noun.
fn is_adjective(line: &Line, index: usize) -> bool {
    index > 0
        && line[index].tag == Some(Upos::ADJ)
        && line[index].word.starts_with(char::is_lowercase)
        && line[index - 1].is_space()
        && near(line, index, 2).is_some_and(|after| after.tag == Some(Upos::NOUN))
}

/// Whether the word has letters and a space on both sides.
fn is_between_spaces(line: &Line, index: usize) -> bool {
    starts_with_letter(&line[index].word)
        && index.checked_sub(1).is_some_and(|before| line[before].is_space())
        && near(line, index, 1).is_some_and(Token::is_space)
}

fn token<'a>(word: impl Into<std::borrow::Cow<'a, str>>, tag: Upos) -> Token<'a> {
    Token::new(word, Some(tag))
}

fn period<'a>() -> Token<'a> {
    token(".", Upos::PUNCT)
}

/// The marks between the numbers of a range, a score, a fraction or a size,
/// those that are often written more often.
const BETWEEN_NUMBERS: [(&str, Upos); 12] = [
    ("–", Upos::PUNCT),
    ("–", Upos::PUNCT),
    ("–", Upos::PUNCT),
    ("-", Upos::PUNCT),
    ("-", Upos::PUNCT),
    (":", Upos::PUNCT),
    (":", Upos::PUNCT),
    (":", Upos::PUNCT),
    ("/", Upos::PUNCT),
    ("x", Upos::SYM),
    ("×", Upos::SYM),
    ("+", Upos::SYM),
];

/// Units after the number that they measure, each as its words, `Kč` more often.
/// A sign (`°C`, `km/h`, `km2`) is cut from the letters, but not a small digit
/// (`km²`).
const MEASURES: [&[(&str, Upos)]; 28] = [
    &[("%", Upos::SYM)],
    &[("°", Upos::SYM)],
    &[("°", Upos::SYM), ("C", Upos::PROPN)],
    &[("km", Upos::NOUN), ("/", Upos::PUNCT), ("h", Upos::NOUN)],
    &[("m³", Upos::NOUN), ("/", Upos::PUNCT), ("s", Upos::NOUN)],
    &[("km", Upos::NOUN), ("2", Upos::NUM)],
    &[("m", Upos::NOUN), ("2", Upos::NUM)],
    &[("km²", Upos::NOUN)],
    &[("m²", Upos::NOUN)],
    &[("m³", Upos::NOUN)],
    &[("mm", Upos::NOUN)],
    &[("cm", Upos::NOUN)],
    &[("m", Upos::NOUN)],
    &[("km", Upos::NOUN)],
    &[("g", Upos::NOUN)],
    &[("kg", Upos::NOUN)],
    &[("l", Upos::NOUN)],
    &[("ml", Upos::NOUN)],
    &[("h", Upos::NOUN)],
    &[("V", Upos::NOUN)],
    &[("kW", Upos::NOUN)],
    &[("MHz", Upos::NOUN)],
    &[("MB", Upos::NOUN)],
    &[("GB", Upos::NOUN)],
    &[("Kč", Upos::NOUN)],
    &[("Kč", Upos::NOUN)],
    &[("Kč", Upos::NOUN)],
    &[("EUR", Upos::NOUN)],
];

const KINDS: &[Kind] = &[
    // `Dr. Karel Novák`, `Dr.Karel Novák`
    Kind {
        weight: 14,
        what: "a first name before another name",
        holds: is_first_name,
        change: |line, index, n, random| {
            let (title, tag) = TITLES[n % TITLES.len()];
            let title = title.trim_end_matches('.');
            if random.chance(0.9) {
                line.insert(index, Token::space());
            }
            line.splice(index..index, [token(title, tag), period()]);
        },
    },
    // `Adnan Z. Amin`
    Kind {
        weight: 3,
        what: "a first name before another name",
        holds: is_first_name,
        change: |line, index, _, random| {
            let initial = token(letter(random), Upos::PROPN);
            line.splice(index + 1..index + 1, [Token::space(), initial, period()]);
        },
    },
    // `J. Novák`, `J.Novák`, `J. K. Novák` and `J.K. Novák`
    Kind {
        weight: 3,
        what: "a first name before another name",
        holds: is_first_name,
        change: |line, index, _, random| {
            let mut initials = vec![token(letter(random), Upos::PROPN), period()];
            if random.chance(0.5) {
                if random.chance(0.8) {
                    initials.push(Token::space());
                }
                initials.extend([token(letter(random), Upos::PROPN), period()]);
            }
            if random.chance(0.2) && line.len() > index + 1 {
                line.remove(index + 1);
            }
            line.splice(index..=index, initials);
        },
    },
    // `Karel IV.`, `Karel IV. Novák`
    Kind {
        weight: 3,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, _, random| {
            let number = token(*random.choice(&ROMAN), Upos::NUM);
            let mut after = vec![Token::space(), number, period()];
            // The period of the ordinal ends the sentence as well.
            if line.get(index + 1).is_some_and(|next| next.word == ".") {
                after.pop();
            }
            line.splice(index + 1..index + 1, after);
        },
    },
    // `F1`, `CO2`, `T-34`, `H2O`
    Kind {
        weight: 3,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, _, random| {
            let letters = |random: &mut Random| -> String {
                (0..[1, 1, 1, 2, 3][random.below(5)]).map(|_| letter(random)).collect()
            };
            let number = if random.chance(0.6) { 1 + random.below(9) } else { random.below(1000) };
            let mut name = vec![token(letters(random), Upos::NOUN)];
            if random.chance(0.3) {
                name.push(token("-", Upos::PUNCT));
            }
            name.push(token(number.to_string(), Upos::NUM));
            if random.chance(0.3) {
                name.push(token(letters(random), Upos::NOUN));
            }
            line.splice(index..=index, name);
        },
    },
    // `Sotheby's`, `O’Connor`
    Kind {
        weight: 2,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, n, random| {
            let apostrophe = token(*random.choice(&["'", "’"]), Upos::PUNCT);
            if n.is_multiple_of(2) {
                line.splice(index + 1..index + 1, [apostrophe, token("s", Upos::X)]);
            } else {
                let start = token(*random.choice(&["O", "D", "d", "l"]), Upos::X);
                line.splice(index..index, [start, apostrophe]);
            }
        },
    },
    // `YouTube`
    Kind {
        weight: 3,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, _, random| {
            let word = &line[index].word;
            let start: String = word.chars().take(2 + random.below(4)).collect();
            line[index].word = format!("{start}{word}").into();
        },
    },
    // `Vesna, s. r. o.`, `Vesna, a. s.`, `Karel Novák, Ph.D.`, `Karel Novák, CSc.`
    Kind {
        weight: 3,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, n, random| {
            const FORMS: [&[(&str, Upos)]; 4] = [
                &[("s", Upos::NOUN), ("r", Upos::NOUN), ("o", Upos::ADJ)],
                &[("a", Upos::ADJ), ("s", Upos::NOUN)],
                &[("Ph", Upos::NOUN), ("D", Upos::NOUN)],
                &[("CSc", Upos::NOUN)],
            ];
            let form = FORMS[n % FORMS.len()];
            let has_spaces = form[0].0 != "Ph" && random.chance(0.7);
            let mut after = vec![token(",", Upos::PUNCT)];
            for (n, (letter, tag)) in form.iter().enumerate() {
                if n == 0 || has_spaces {
                    after.push(Token::space());
                }
                after.extend([token(*letter, *tag), period()]);
            }
            if line.get(index + 1).is_some_and(|next| next.word == ".") {
                after.pop();
            }
            line.splice(index + 1..index + 1, after);
        },
    },
    // `5.května`
    Kind {
        weight: 1,
        what: "a day before a month",
        holds: |line, index| {
            is_number(&line[index])
                && near(line, index, 1).is_some_and(|after| after.word == ".")
                && near(line, index, 3).is_some_and(|after| MONTHS.contains(&&*after.word))
        },
        change: |line, index, _, _| {
            if line.len() > index + 2 {
                line.remove(index + 2);
            }
        },
    },
    // `(lat. Bohemia)`
    Kind {
        weight: 3,
        what: "a name",
        holds: is_lone_name,
        change: |line, index, n, _| {
            let language = token(IN_LANGUAGE[n % IN_LANGUAGE.len()], Upos::ADV);
            line.insert(index + 1, token(")", Upos::PUNCT));
            let before = [token("(", Upos::PUNCT), language, period(), Token::space()];
            line.splice(index..index, before);
        },
    },
    // `53letého`
    Kind {
        weight: 3,
        what: "an adjective before a noun",
        holds: is_adjective,
        change: |line, index, _, random| {
            let number = token(between(2, 120, random), Upos::NUM);
            let adjective = token(*random.choice(&AFTER_DIGITS), Upos::ADJ);
            line.splice(index..=index, [number, adjective]);
        },
    },
    // `1918–1938`, `1938/39`
    Kind {
        weight: 3,
        what: "a year",
        holds: is_year,
        change: |line, index, _, random| {
            let year: usize = line[index].word.parse().unwrap_or(1918);
            let (mark, end) = if random.chance(0.2) {
                ("/", format!("{:02}", (year + 1) % 100))
            } else {
                (["–", "–", "–", "-"][random.below(4)], (year + 1 + random.below(30)).to_string())
            };
            let range = [token(mark, Upos::PUNCT), token(end, Upos::NUM)];
            line.splice(index + 1..index + 1, range);
        },
    },
    // `15–70`, `6:2`, `3/4`, `8x8`, `3.–5.`
    Kind {
        weight: 6,
        what: "a number before a noun",
        holds: is_count,
        change: |line, index, _, random| {
            let (mark, tag) = *random.choice(&BETWEEN_NUMBERS);
            let below = *random.choice(&[10, 10, 100, 2100]);
            let mut number = || token(random.below(below).to_string(), Upos::NUM);
            let mut range = vec![number(), token(mark, tag), number()];
            if mark == "–" && random.chance(0.3) {
                range.insert(1, period());
                range.push(period());
            }
            line.splice(index..=index, range);
        },
    },
    // `20 °C`, `50 km/h`, `12 km²`, `5%`, `1000Kč`. With 8, and six of ten with a
    // space, POS models left 3 of 100 units on the number at the end of a line,
    // or cut them inside, where there is no space between the two; with these,
    // 1 of 200 (means over ten models).
    Kind {
        weight: 14,
        what: "a number before a noun",
        holds: is_count,
        change: |line, index, n, random| {
            if random.chance(0.5) {
                line[index].word = cardinal(random).into();
            }
            let measure = MEASURES[n % MEASURES.len()].iter();
            let mut unit: Vec<Token> = measure.map(|(word, tag)| token(*word, *tag)).collect();
            if random.chance(0.4) {
                unit.insert(0, Token::space());
            }
            line.splice(index + 1..index + 1, unit);
        },
    },
    // `č.5`
    Kind {
        weight: 2,
        what: "a number before a noun",
        holds: is_count,
        change: |line, index, n, _| {
            let word = BEFORE_NUMBER[n % BEFORE_NUMBER.len()];
            line.splice(index..index, [token(word, Upos::NOUN), period()]);
        },
    },
    // `510 př. n. l.`
    Kind {
        weight: 1,
        what: "a year",
        holds: is_year,
        change: |line, index, _, random| {
            line[index].word = between(20, 999, random).into();
            let mut era = Vec::new();
            if random.chance(0.8) {
                era.extend([Token::space(), token("př", Upos::ADP), period()]);
            }
            for (letter, tag) in [("n", Upos::DET), ("l", Upos::NOUN)] {
                era.extend([Token::space(), token(letter, tag), period()]);
            }
            line.splice(index + 1..index + 1, era);
        },
    },
    // `... a mléko apod.`
    Kind {
        weight: 5,
        what: "a noun at the end",
        holds: is_last_noun,
        change: |line, index, n, _| {
            let (word, tag) = AND_SO_ON[n % AND_SO_ON.len()];
            line.truncate(index + 1);
            line.extend([Token::space(), token(word, tag), period()]);
        },
    },
    Kind {
        weight: 2,
        what: "a noun between two spaces",
        holds: |line, index| line[index].tag == Some(Upos::NOUN) && is_between_spaces(line, index),
        change: |line, index, n, random| {
            const FORMS: [&str; 4] = ["mail", "mailu", "maily", "mailem"];
            let start = if index == 0 && random.chance(0.5) { "E" } else { "e" };
            line[index] = token(format!("{start}-{}", FORMS[n % FORMS.len()]), Upos::NOUN);
        },
    },
    // Some words in quotation marks or in brackets. The treebank has marks in
    // one sentence of a hundred.
    Kind {
        weight: 10,
        what: "a word between two spaces",
        holds: is_between_spaces,
        change: |line, index, _, random| {
            const MARKS: [[&str; 2]; 6] =
                [["„", "“"], ["„", "“"], ["„", "“"], ["(", ")"], ["(", ")"], ["\"", "\""]];
            let words = [0, 0, 1, 1, 2, 4][random.below(6)];
            // The last of the words is as many spaces away.
            let end = (index..line.len())
                .filter(|n| is_between_spaces(line, *n))
                .take(words + 1)
                .last()
                .unwrap_or(index);
            let [open, close] = *random.choice(&MARKS);
            line.insert(end + 1, token(close, Upos::PUNCT));
            line.insert(index, token(open, Upos::PUNCT));
        },
    },
];

/// Makes sentences of Czech with what the treebank does not have, from those
/// that have a word in whose place it can stand: each abbreviation of
/// [`ABBREVIATIONS`], and the words of [`KINDS`]. See
/// [`Additions`](super::attached::Additions).
///
/// # Errors
/// Returns a message if no sentence of the corpus has such a word.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let mut words: BTreeMap<String, Vec<Place>> = BTreeMap::new();
    for (n, line) in lines.iter().enumerate() {
        for (index, token) in line.iter().enumerate().filter(|(_, token)| !token.is_space()) {
            words.entry(token.word.to_lowercase()).or_default().push((n, index));
        }
    }

    let mut added = Vec::new();
    for (abbreviation, tag, full) in ABBREVIATIONS {
        let mut places: Vec<Place> = Vec::new();
        for full in *full {
            match full.strip_suffix('-') {
                Some(start) => {
                    let found = words.iter().filter(|(word, _)| word.starts_with(start));
                    places.extend(found.flat_map(|(_, places)| places));
                }
                None => places.extend(words.get(*full).into_iter().flatten()),
            }
        }
        for _ in 0..copies {
            let (mut line, index) = copy(lines, &places, &format!("'{}'", full[0]), random)?;
            abbreviate(&mut line, index, abbreviation, *tag);
            added.push(line);
        }
    }
    for kind in KINDS {
        let places = places(lines, kind.holds);
        for n in 0..kind.weight * copies {
            let (mut line, mut index) = copy(lines, &places, kind.what, random)?;
            // Some stand at the end of a line without a period, and some at its
            // start, as in a heading.
            if random.chance(0.2) {
                line.truncate(index + 1);
            }
            if random.chance(0.2) {
                line.drain(..index);
                index = 0;
            }
            (kind.change)(&mut line, index, n, random);
            added.push(line);
        }
    }
    Ok(added)
}

/// Writes an abbreviation in the place of a word. Its period is a word of its
/// own, and the last one of a sentence that ends there.
fn abbreviate(line: &mut Line<'_>, index: usize, abbreviation: &'static str, tag: Upos) {
    let word = abbreviation.trim_end_matches('.');
    let is_start = line[index].word.starts_with(char::is_uppercase);
    line[index] = match word.chars().next().filter(|_| is_start && word != abbreviation) {
        Some(first) => token(format!("{}{}", first.to_uppercase(), &word[first.len_utf8()..]), tag),
        None => token(word, tag),
    };
    if word != abbreviation && line.get(index + 1).is_none_or(|next| next.word != ".") {
        line.insert(index + 1, period());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::conllu::sentences;
    use super::*;
    use crate::corpus::testing::{line, text};

    /// The words of a sentence after [`mend`], in the form of `text`: with `|`
    /// between two that no space separates.
    fn mended(text: &str) -> String {
        let mut rows = String::new();
        for run in text.split(' ') {
            let words: Vec<&str> = run.split('|').collect();
            for (n, word) in words.iter().enumerate() {
                let misc = if n + 1 < words.len() { "SpaceAfter=No" } else { "_" };
                let id = rows.lines().count() + 1;
                rows += &format!("{id}\t{word}\t_\tX\t_\t_\t_\t_\t_\t{misc}\n");
            }
        }
        let words = mend(sentences(&rows).expect("CoNLL-U").remove(0)).expect("a sentence").words;
        let mut result = String::new();
        for (n, word) in words.iter().enumerate() {
            result += &word.text;
            if n + 1 < words.len() {
                result += if word.space_after { " " } else { "|" };
            }
        }
        result
    }

    #[test]
    fn test_mend() {
        let mut failures = Vec::new();
        for (sentence, expected) in [
            // A mark after a wildcard has a space before it in the treebank.
            ("v roce # .", "v roce #|."),
            ("# , * : ( * ) ; co ? ne !", "#|, *|: (|*|)|; co|? ne|!"),
            // The hyphen of `li`, and that of a compound.
            ("Je|-|li to", "Je|-|li to"),
            ("Je|- li to", "Je|-|li to"),
            ("není - li to", "není|-|li to"),
            ("je|-|li|to a|b", "je|-|li to a b"),
            ("Praha|- východ", "Praha|-|východ"),
            // A range, and dashes.
            ("v letech # - #", "v letech #|-|#"),
            ("Praha - město", "Praha - město"),
            ("# - město", "# - město"),
            ("Praha - #", "Praha - #"),
            ("dvou|- i třídenní", "dvou|- i třídenní"),
            ("- li", "- li"),
            // Both marks of a quotation.
            ("Řekl : \" Jdu . \"", "Řekl|: \"|Jdu|.|\""),
            ("zásady \" jeden za vše \" a", "zásady \"|jeden za vše|\" a"),
            ("jen \" za jednoho \" , a", "jen \"|za jednoho|\"|, a"),
            // The mark that ends a quotation of several sentences, and the one
            // that starts it.
            ("Budeme , \" řekl", "Budeme|,|\" řekl"),
            ("Jdeme . \"", "Jdeme|.|\""),
            ("Kdo ? \"", "Kdo|?|\""),
            ("Jdi ! \"", "Jdi|!|\""),
            ("\" To je", "\"|To je"),
            ("Řekl : \" Jdu", "Řekl|: \"|Jdu"),
            ("Řekl , \" ano \" a", "Řekl|, \"|ano|\" a"),
            ("Jdu , \" řekl , \" a \" ty", "Jdu|,|\" řekl|, \"|a|\" ty"),
            // A space on one side alone, whatever the number of the marks.
            ("Jdu domů|\" řekl", "Jdu domů|\" řekl"),
            ("( \"|a|\" )", "(|\"|a|\"|)"),
            ("( \" a \" )", "(|\"|a|\"|)"),
            ("tam|,|\" řekl|. \"|Jdu|,|\" a", "tam|,|\" řekl|. \"|Jdu|,|\" a"),
            // Czech as it is written.
            (
                "„|Kdo|?|“ zeptal se|, e|-|mail (|a|)|.",
                "„|Kdo|?|“ zeptal se|, e|-|mail (|a|)|.",
            ),
        ] {
            let got = mended(sentence);
            if got != expected {
                failures.push(format!("{sentence}: {got}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// The shapes of 20,000 results of a function, with 9 for every digit.
    fn shapes(mut result: impl FnMut(&mut Random) -> String) -> BTreeSet<String> {
        let mut random = Random::new(0, "test");
        (0..20_000)
            .map(|_| result(&mut random).replace(|c: char| c.is_ascii_digit(), "9"))
            .collect()
    }

    fn set(shapes: &[&str]) -> BTreeSet<String> {
        shapes.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_number() {
        let numbers = |before: &[&str], after: &str| {
            shapes(|random| {
                let after: Vec<&str> = after.split(' ').collect();
                let (number, is_ordinal) = number(before, &after, random);
                if is_ordinal { number + "." } else { number }
            })
        };
        let cardinals = set(&[
            "9",
            "99",
            "999",
            "9999",
            "99999",
            "9,9",
            "99,9",
            "9,99",
            "99,99",
            "9 999",
            "99 999",
            "999 999",
            "9 999 999",
            "99 999 999",
            "9.999",
            "99.999",
            "999.999",
            "9.99",
            "99.99",
        ]);
        let year = set(&["9999"]);
        let day = set(&["9.", "99."]);
        let mut ordinals = day.clone();
        ordinals.extend(ROMAN.iter().map(|roman| format!("{roman}.")));

        // The words before the number stand in reverse.
        assert_eq!(numbers(&["asi"], "lidí"), cardinals);
        assert_eq!(numbers(&["roce", "V"], ""), year);
        assert_eq!(numbers(&["Rok"], "byl"), year);
        assert_eq!(numbers(&["až", "#", "letech"], ""), year);
        assert_eq!(numbers(&["-", "#", "roku"], "byl"), year);
        assert_eq!(numbers(&["na", "#", "roku"], "byl"), cardinals);
        assert_eq!(numbers(&["a", "půl", "o"], ""), cardinals);
        assert_eq!(numbers(&["dne"], "května"), day);
        assert_eq!(numbers(&["roku"], "května"), day);
        assert_eq!(numbers(&["na"], "sjezdu"), ordinals);
        assert_eq!(numbers(&["ve"], "století"), ordinals);
        assert_eq!(numbers(&["roku"], "století"), year);
        // The first number of a range.
        assert_eq!(numbers(&["od"], "do # května"), day);
        assert_eq!(numbers(&["na"], "a # sjezdu"), ordinals);
        assert_eq!(numbers(&["od"], "na # května"), cardinals);
        assert_eq!(numbers(&["od"], "do konce května"), cardinals);

        let mut random = Random::new(0, "test");
        let years: Vec<usize> = (0..2000).map(|_| year_of(&mut random)).collect();
        assert!(years.iter().all(|year| (1100..=2029).contains(year)));
        let mut random = Random::new(0, "test");
        assert!((0..2000).all(|_| {
            let (day, _) = number(&[], &["ledna"], &mut random);
            (1..=31).contains(&day.parse::<usize>().expect("a day"))
        }));
    }

    #[test]
    fn test_restore() {
        let restored = |sentence: &str| {
            shapes(|random| match restore(line(&sentence.replace('|', "\t")), random) {
                Some(line) => text(&line).replace('\t', "|"),
                None => "left out".to_string(),
            })
        };
        assert_eq!(restored("v| |roce| |#|."), set(&["v| |roce| |9999|."]));
        assert_eq!(
            restored("#/NUM| |května/NOUN"),
            set(&["9/NUM|./PUNCT| |května/NOUN", "99/NUM|./PUNCT| |května/NOUN"])
        );
        assert_eq!(
            restored("letech/NOUN| |#/NUM| |až/ADP| |#/NUM"),
            set(&["letech/NOUN| |9999/NUM| |až/ADP| |9999/NUM"])
        );
        assert_eq!(restored("žádná| |hvězda|."), set(&["žádná| |hvězda|."]));

        // A unit after a number, `%` with a space and without.
        let mut units: BTreeSet<String> = UNITS
            .iter()
            .map(|(unit, tag)| format!("pět/NUM| |{unit}/{tag}|,/PUNCT"))
            .collect();
        units.insert("pět/NUM|%/SYM|,/PUNCT".to_string());
        assert_eq!(restored("pět/NUM| |*/SYM|,/PUNCT"), units);
        assert!(restored("v| |roce| |#| |*").contains("v| |roce| |9999| |km"));

        // An initial before a name.
        let initials: BTreeSet<String> = LETTERS
            .iter()
            .map(|letter| format!("{}/PROPN|./PUNCT| |Novák/PROPN", char::from(*letter)))
            .collect();
        assert_eq!(restored("*/SYM| |Novák/PROPN"), initials);
        assert!(restored("řekl| |*| |Novák").contains("řekl| |N|.| |Novák"));

        // Nothing tells what it is.
        for sentence in [
            "*/SYM| |řekl/VERB",
            "*/SYM| |Praha/NOUN",
            "v/ADP| |*/SYM|./PUNCT",
            "pět/NUM|-/PUNCT|*/SYM",
            "v/ADP| |letech/NOUN| |#/NUM| |*/SYM| |#/NUM",
            "*/SYM|Novák/PROPN",
            "*",
        ] {
            assert_eq!(restored(sentence), set(&["left out"]), "{sentence}");
        }
    }

    /// What each kind makes of a word between two parts of a sentence.
    #[test]
    fn test_kinds() {
        const NAME: [&str; 3] = ["Přišel/VERB| |", "Karel/PROPN", "| |včera/ADV|./PUNCT"];
        const LAST_NAME: [&str; 3] = ["Přišel/VERB| |", "Karel/PROPN", "|./PUNCT"];
        const NAMES: [&str; 3] = ["Tak/ADV| |řekl/VERB| |", "Karel/PROPN", "| |Novák/PROPN"];
        const YEAR: [&str; 3] = ["Roku/NOUN| |", "1998/NUM", "| |vznikla/VERB"];
        const COUNT: [&str; 3] = ["Má/VERB| |", "12/NUM", "| |domů/NOUN"];
        const END: [&str; 3] = ["Koupil/VERB| |chléb/NOUN| |a/CCONJ| |", "sůl/NOUN", "|./PUNCT"];
        let expected: [([&str; 3], &[&str]); 19] = [
            (
                NAMES,
                &[
                    "Dr/NOUN|./PUNCT| |Karel/PROPN",
                    "sv/ADJ|./PUNCT| |Karel/PROPN",
                    "Dr/NOUN|./PUNCT|Karel/PROPN",
                ],
            ),
            (NAMES, &["Karel/PROPN| |J/PROPN|./PUNCT"]),
            (
                NAMES,
                &[
                    "J/PROPN|./PUNCT",
                    "J/PROPN|./PUNCT| |K/PROPN|./PUNCT",
                    "J/PROPN|./PUNCT|K/PROPN|./PUNCT",
                    "J/PROPN|./PUNCT|",
                ],
            ),
            (NAME, &["Karel/PROPN| |IV/NUM|./PUNCT"]),
            (NAME, &["F/NOUN|1/NUM"]),
            (NAME, &["Karel/PROPN|'/PUNCT|s/X", "O/X|’/PUNCT|Karel/PROPN"]),
            (NAME, &["KaKarel/PROPN", "KarelKarel/PROPN"]),
            (
                NAME,
                &[
                    "Karel/PROPN|,/PUNCT| |s/NOUN|./PUNCT| |r/NOUN|./PUNCT| |o/ADJ|./PUNCT",
                    "Karel/PROPN|,/PUNCT| |s/NOUN|./PUNCT|r/NOUN|./PUNCT|o/ADJ|./PUNCT",
                    "Karel/PROPN|,/PUNCT| |a/ADJ|./PUNCT| |s/NOUN|./PUNCT",
                    "Karel/PROPN|,/PUNCT| |Ph/NOUN|./PUNCT|D/NOUN|./PUNCT",
                    "Karel/PROPN|,/PUNCT| |CSc/NOUN|./PUNCT",
                ],
            ),
            (["Dne/NOUN| |", "5/NUM", "|./PUNCT| |května/NOUN"], &["5/NUM|./PUNCT|"]),
            (NAME, &["(/PUNCT|lat/ADV|./PUNCT| |Karel/PROPN|)/PUNCT"]),
            (
                ["Mluví/VERB| |o/ADP| |", "malém/ADJ", "| |chlapci/NOUN"],
                &["2/NUM|letého/ADJ", "120/NUM|bitový/ADJ"],
            ),
            (
                YEAR,
                &[
                    "1998/NUM|–/PUNCT|1999/NUM",
                    "1998/NUM|-/PUNCT|2028/NUM",
                    "1998/NUM|//PUNCT|99/NUM",
                ],
            ),
            (
                COUNT,
                &[
                    "6/NUM|:/PUNCT|2/NUM",
                    "3/NUM|//PUNCT|4/NUM",
                    "8/NUM|x/SYM|8/NUM",
                    "8/NUM|×/SYM|8/NUM",
                    "1/NUM|+/SYM|1/NUM",
                    "3/NUM|-/PUNCT|5/NUM",
                    "3/NUM|–/PUNCT|5/NUM",
                    "3/NUM|./PUNCT|–/PUNCT|5/NUM|./PUNCT",
                ],
            ),
            (
                COUNT,
                &[
                    "12/NUM| |°/SYM|C/PROPN",
                    "12/NUM| |km/NOUN|//PUNCT|h/NOUN",
                    "12/NUM|m³/NOUN|//PUNCT|s/NOUN",
                    "12/NUM| |km/NOUN|2/NUM",
                    "12/NUM| |km²/NOUN",
                    "12/NUM|m³/NOUN",
                    "12/NUM| |%/SYM",
                    "12/NUM|°/SYM",
                    "12/NUM|Kč/NOUN",
                ],
            ),
            (COUNT, &["č/NOUN|./PUNCT|12/NUM", "tab/NOUN|./PUNCT|12/NUM"]),
            (
                YEAR,
                &[
                    "20/NUM| |př/ADP|./PUNCT| |n/DET|./PUNCT| |l/NOUN|./PUNCT",
                    "999/NUM| |n/DET|./PUNCT| |l/NOUN|./PUNCT",
                ],
            ),
            (END, &["sůl/NOUN| |atd/ADV", "sůl/NOUN| |apod/ADV", "sůl/NOUN| |aj/ADJ"]),
            (
                ["Poslal/VERB| |", "dopis/NOUN", "| |domů/ADV"],
                &["e-mail/NOUN", "e-mailu/NOUN", "e-maily/NOUN", "e-mailem/NOUN"],
            ),
            (
                NAME,
                &[
                    "„/PUNCT|Karel/PROPN|“/PUNCT",
                    "(/PUNCT|Karel/PROPN|)/PUNCT",
                    "\"/PUNCT|Karel/PROPN|\"/PUNCT",
                ],
            ),
        ];
        // What a kind writes between the two parts, with all but the last word
        // of the second one if it changes that.
        let made = |kind: &Kind, [before, word, after]: [&str; 3]| -> BTreeSet<String> {
            let sentence = format!("{before}{word}{after}").replace('|', "\t");
            let line = line(&sentence);
            let index = before.matches('|').count();
            assert!((kind.holds)(&line, index), "{} in {sentence}", kind.what);
            let mut random = Random::new(0, "test");
            (0..20_000)
                .map(|n| {
                    let mut line = line.clone();
                    (kind.change)(&mut line, index, n, &mut random);
                    let text = text(&line).replace('\t', "|");
                    let made = text.strip_prefix(before).and_then(|text| {
                        let last = after.rsplit('|').next()?;
                        text.strip_suffix(after).or_else(|| text.strip_suffix(last))
                    });
                    made.unwrap_or_else(|| panic!("{text} of {sentence}")).to_string()
                })
                .collect()
        };
        assert_eq!(KINDS.len(), expected.len());
        let mut failures: Vec<&str> = Vec::new();
        for (kind, (sentence, expected)) in KINDS.iter().zip(expected) {
            let made = made(kind, sentence);
            failures.extend(expected.iter().filter(|form| !made.contains(**form)));
        }
        // The period of an ordinal or an abbreviation ends the sentence as well.
        for (n, form) in
            [(3, "Karel/PROPN| |IV/NUM"), (7, "Karel/PROPN|,/PUNCT| |a/ADJ|./PUNCT| |s/NOUN")]
        {
            let made = made(&KINDS[n], LAST_NAME);
            failures.extend(Some(form).filter(|form| !made.contains(*form)));
            assert!(made.iter().all(|form| !form.ends_with("./PUNCT")), "{made:?}");
        }
        assert!(failures.is_empty(), "{failures:#?}");

        // No space stands in `Ph.D.`, and no capital letter in an `e-mail`
        // inside a sentence.
        assert!(made(&KINDS[7], NAME).iter().all(|form| !form.contains("Ph/NOUN|./PUNCT| ")));
        let mails = made(&KINDS[17], ["Poslal/VERB| |", "dopis/NOUN", "| |domů/ADV"]);
        assert!(mails.iter().all(|form| form.starts_with('e')), "{mails:?}");

        // Numbers of all kinds before a unit.
        let numbers = made(&KINDS[13], COUNT);
        let numbers = numbers.iter().filter_map(|form| form.split_once("/NUM"));
        let numbers: BTreeSet<Vec<char>> = numbers
            .map(|(number, _)| number.chars().filter(|c| !c.is_ascii_digit()).collect())
            .collect();
        assert!(numbers.is_superset(&BTreeSet::from([vec![], vec![','], vec![' '], vec!['.']])));

        // At the start of a line, `e-mail` has a capital letter in some.
        let mut random = Random::new(0, "test");
        let mails = (0..200).map(|n| {
            let mut line = line("dopis/NOUN\t \tdošel/VERB");
            (KINDS[17].change)(&mut line, 0, n, &mut random);
            line[0].word[..2].to_string()
        });
        assert_eq!(mails.collect::<BTreeSet<_>>(), set(&["E-", "e-"]));

        // Names of one to three letters and as many digits.
        let mut names = BTreeSet::new();
        for (letters, digits) in (1..=3).flat_map(|n| (1..=3).map(move |k| (n, k))) {
            let start = format!("{}/NOUN", "A".repeat(letters));
            let digits = format!("{}/NUM", "9".repeat(digits));
            for number in [format!("{start}|{digits}"), format!("{start}|-/PUNCT|{digits}")] {
                names.extend((1..=3).map(|n| format!("{number}|{}/NOUN", "A".repeat(n))));
                names.insert(number);
            }
        }
        let shape = |token: &str| {
            let (word, tag) = token.rsplit_once('/').expect("a tag");
            let word = word.replace(|c: char| c.is_ascii_uppercase(), "A");
            format!("{}/{tag}", word.replace(|c: char| c.is_ascii_digit(), "9"))
        };
        let made_names = made(&KINDS[4], NAME)
            .into_iter()
            .map(|name| name.split('|').map(shape).collect::<Vec<_>>().join("|"));
        assert_eq!(made_names.collect::<BTreeSet<_>>(), names);

        // Some words between the marks.
        let line = line("a/X\t \tb/X\t \tc/X\t \td/X\t \te/X\t \tf/X\t \tg/X\t \th/X");
        let mut random = Random::new(0, "test");
        let quotations = (0..200).map(|n| {
            let mut line = line.clone();
            (KINDS[18].change)(&mut line, 2, n, &mut random);
            let words: String = line.iter().map(|token| &*token.word).collect();
            words.replace(['“', ')'], "\"").replace(['„', '('], "\"")
        });
        assert_eq!(
            quotations.collect::<BTreeSet<_>>(),
            set(&[
                "a \"b\" c d e f g h",
                "a \"b c\" d e f g h",
                "a \"b c d\" e f g h",
                "a \"b c d e f\" g h",
            ])
        );
    }

    /// The words that each condition of [`KINDS`] holds for.
    #[test]
    fn test_conditions() {
        let holds = |condition: fn(&Line, usize) -> bool, sentence: &str| {
            let sentence = sentence.replace('|', "\t");
            let line = line(&sentence);
            let found = (0..line.len()).filter(|index| condition(&line, *index));
            found.map(|index| line[index].word.to_string()).collect::<Vec<_>>().join(" ")
        };
        let names = "Jan/PROPN| |Karel/PROPN| |Hus/PROPN| |a/CCONJ| |Eva/PROPN|,/PUNCT| \
                     |de/PROPN| |Gaulle/PROPN| |ČR/PROPN|-/PUNCT|EU/PROPN| |X/PROPN| |z/ADP| \
                     |A4/PROPN| |Praha/NOUN| |a/CCONJ| |USA/PROPN|-/PUNCT|Kanada/PROPN";
        assert_eq!(holds(is_first_name, names), "Jan");
        assert_eq!(holds(is_lone_name, names), "Karel Hus Eva Gaulle ČR EU USA Kanada");
        let numbers = "1998/NUM| |byl/AUX| |1999/NUM| |lidí/NOUN| |2000/NUM|,/PUNCT| |12/NUM| \
                       |domů/NOUN| |123/NUM| |a/CCONJ| |1,5/NUM| |metru/NOUN| |pět/NUM| |psů/NOUN";
        assert_eq!(holds(is_year, numbers), "1998");
        assert_eq!(holds(is_count, numbers), "12");
        assert_eq!(holds(is_last_noun, "Má/VERB| |rád/ADJ| |psy/NOUN|./PUNCT"), "psy");
        for sentence in [
            "Psi/NOUN|./PUNCT",
            "Má/VERB| |rád/ADJ| |psy/NOUN|?/PUNCT",
            "Má/VERB| |rád/ADJ| |psy/NOUN",
            "Má/VERB| |rád/ADJ| |psy/NOUN|./PUNCT|“/PUNCT",
            "Psi/NOUN| |ho/PRON| |mají/VERB|./PUNCT",
        ] {
            assert_eq!(holds(is_last_noun, sentence), "", "{sentence}");
        }
        let adjectives = "Malý/ADJ| |pes/NOUN| |má/VERB| |rád/ADJ| |velké/ADJ| |kosti/NOUN| \
                          |a/CCONJ| |Nové/ADJ| |Město/NOUN|,/PUNCT| |česko/ADJ|-/PUNCT|polské/ADJ| \
                          |hory/NOUN| |do/ADP| |školy/NOUN";
        assert_eq!(holds(is_adjective, adjectives), "velké");
        assert_eq!(holds(is_adjective, "malý/ADJ| |pes/NOUN"), "");
        let spaces = "Ano/X|,/X| |to/X| |12/X| |je/X|,/X| |pes/X| |-/X| |a/X|-/X|mail/X| |a/X";
        assert_eq!(holds(is_between_spaces, spaces), "to pes");
        let days = "5/NUM|./PUNCT| |května/NOUN| |6/NUM|,/PUNCT| |května/NOUN| |7/NUM|./PUNCT| \
                    |lidí/NOUN| |Jan/PROPN|./PUNCT| |května/NOUN";
        assert_eq!(holds(KINDS[8].holds, days), "5");
    }

    #[test]
    fn test_abbreviate() {
        for (sentence, abbreviation, expected) in [
            ("a/X| |například/ADV| |to/X", "např.", "a/X| |např/PART|./PUNCT| |to/X"),
            ("a/X| |například/ADV", "např.", "a/X| |např/PART|./PUNCT"),
            ("Ne/X| |Například/ADV|,/PUNCT", "např.", "Ne/X| |Např/PART|./PUNCT|,/PUNCT"),
            ("a/X| |například/ADV|./PUNCT", "např.", "a/X| |např/PART|./PUNCT"),
            ("a/X| |například/ADV|./PUNCT", "%", "a/X| |%/PART|./PUNCT"),
            ("a/X| |Například/ADV| |to/X", "km", "a/X| |km/PART| |to/X"),
            ("a/X| |Číslo/NOUN| |2/NUM", "č.", "a/X| |Č/PART|./PUNCT| |2/NUM"),
        ] {
            let sentence = sentence.replace('|', "\t");
            let mut line = line(&sentence);
            abbreviate(&mut line, 2, abbreviation, Upos::PART);
            assert_eq!(text(&line).replace('\t', "|"), expected);
        }
    }

    #[test]
    fn test_additions() {
        let sentences: Vec<String> = ABBREVIATIONS
            .iter()
            .flat_map(|(_, _, full)| *full)
            .map(|full| format!("Zde\t \t{}\t \tje", full.replace('-', "ý")))
            .collect();
        let made = |more: &[&str], copies| {
            let more = more.iter().map(|line| line.replace('|', "\t"));
            let corpus: Vec<String> = sentences.iter().cloned().chain(more).collect();
            let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
            let added = additions(&lines, copies, &mut Random::new(0, "test"))?;
            Ok::<_, String>(added.iter().map(|line| text(line).replace('\t', "|")).collect())
        };
        let kinds = [
            "a/X| |Jan/PROPN| |Hus/PROPN",
            "1998/NUM| |byl/AUX",
            "Má/VERB| |12/NUM| |domů/NOUN",
            "Psi/NOUN| |mají/VERB| |kosti/NOUN|./PUNCT",
            "Psi/NOUN| |mají/VERB| |velké/ADJ| |kosti/NOUN",
            "Mají/VERB| |kosti/NOUN| |rádi/ADJ",
            "Dne/NOUN| |5/NUM|./PUNCT| |května/NOUN",
        ];
        let lines: Vec<String> = made(&kinds, 2).expect("lines");
        let weights: usize = KINDS.iter().map(|kind| kind.weight).sum();
        assert_eq!(lines.len(), 2 * (ABBREVIATIONS.len() + weights));
        for (n, (abbreviation, tag, _)) in ABBREVIATIONS.iter().enumerate() {
            let word = abbreviation.trim_end_matches('.');
            let period = if word == *abbreviation { "" } else { "|./PUNCT" };
            let expected = format!("Zde| |{word}/{tag}{period}| |je");
            assert_eq!(lines[2 * n..2 * n + 2], [&*expected, &*expected]);
        }
        assert_eq!(made(&kinds, 0), Ok(Vec::new()));

        // A fifth have nothing before the made words, and a fifth nothing after.
        let lines: Vec<String> = made(&kinds, 100).expect("lines");
        let places = |kinds: &[Kind]| kinds.iter().map(|kind| 100 * kind.weight).sum::<usize>();
        let start = 100 * ABBREVIATIONS.len() + places(&KINDS[..12]);
        let measured = &lines[start..start + places(&KINDS[12..15])];
        for (word, at_start) in [("Má/VERB| |", true), ("| |domů/NOUN", false)] {
            let is_whole = |line: &&String| {
                if at_start { line.starts_with(word) } else { line.ends_with(word) }
            };
            let share = measured.iter().filter(is_whole).count() as f64 / measured.len() as f64;
            assert!((0.75..0.85).contains(&share), "{word}: {share}");
        }

        for (n, what) in [
            (0, "a first name before another name"),
            (1, "a year"),
            (2, "a number before a noun"),
            (3, "a noun at the end"),
            (4, "an adjective before a noun"),
            (5, "a noun between two spaces"),
            (6, "a day before a month"),
        ] {
            let others: Vec<&str> = kinds
                .iter()
                .enumerate()
                .filter(|(k, _)| *k != n)
                .map(|(_, line)| *line)
                .collect();
            assert_eq!(made(&others, 1), Err(format!("no sentence has {what}")));
        }
        assert_eq!(
            additions(&[line("Zde/X")], 1, &mut Random::new(0, "test")),
            Err("no sentence has 'například'".to_string())
        );
        // A word at the start of a sentence is one of those words as well.
        assert_eq!(
            additions(&[line("Například/ADV\t \tto/DET")], 1, &mut Random::new(0, "test")),
            Err("no sentence has 'takzvan-'".to_string())
        );
    }
}
