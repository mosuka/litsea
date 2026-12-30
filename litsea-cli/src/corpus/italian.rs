//! One way to cut and to tag the words of the Italian treebanks, and what they
//! lack (issue #446).
//!
//! The treebanks of Italian that may be used for any purpose are small: tweets
//! (UD Italian-TWITTIRO), essays of students (UD Italian-MarkIT), speeches in the
//! Senate (UD Italian-ParlaMint) and news (UD Italian-PUD). All of them cut an
//! elided word from the next one (`l'|uomo`), a pronoun from its verb (`far|lo`)
//! and a percent sign from its number. They differ, also within themselves, in
//! what [`mend`] decides:
//!
//! - A preposition and its article are one word. Most of them cannot be cut, as
//!   the letters are not those of the two words (`del`, `alla`, `nei`). Those that
//!   can (`a|i`, `da|gli`) are not cut either, so that all are treated alike.
//! - A compound with a hyphen, a range, a date, a fraction and a decimal are one
//!   word (`Emilia-Romagna`, `2004-2006`, `33/136`, `1,9`), and so are `150mila`
//!   and `2°`.
//! - Some frequent words have the tag that most of their places have. UD
//!   Italian-PUD tags them in another way than the other three.
//! - A sentence with spaces where Italian has none (`l' uomo`, `parola ,`) loses
//!   them. Nearly all of those of MarkIT have some.
//!
//! [`additions`] makes sentences with verbs and pronouns that the treebanks do
//! not have together, with amounts, compounds and ends that they hardly have, and
//! with words that look like a verb and a pronoun and are none.

use std::collections::BTreeSet;

use litsea::Upos;

use super::abbreviations::{Place, is_letters, is_name, places};
use super::attached::copy;
use super::conllu::{Sentence, Word};
use super::random::Random;
use super::{Line, Token};

/// Cuts and tags the words of a sentence in one way, and moves its spaces to
/// where Italian has them.
pub(super) fn mend(mut sentence: Sentence) -> Option<Sentence> {
    if has_wrong_space(&sentence.words) {
        close_spaces(&mut sentence.words);
    }
    sentence.words = join(sentence.words);
    retag(&mut sentence.words);
    Some(sentence)
}

/// Whether a sentence has a space before a mark that follows its word at once, or
/// after an elision. A space before `!` or `...` does not count: people write it,
/// and a tweet has its spaces from its writer.
fn has_wrong_space(words: &[Word]) -> bool {
    words.windows(2).any(|pair| {
        pair[0].space_after
            && (matches!(&*pair[1].text, "," | "." | ";" | ":" | "?") || is_elision(pair))
    })
}

/// Closes the spaces before a closing mark, after an opening one, inside a pair of
/// quotation marks and after an elision. Where a `"` has no other one, nothing
/// tells which of them open, and their spaces stay.
fn close_spaces(words: &mut [Word]) {
    let are_paired = words.iter().filter(|word| &*word.text == "\"").count() % 2 == 0;
    let mut is_quoted = false;
    for index in 0..words.len() {
        let (is_opening, is_closing) = match &*words[index].text {
            "\"" if are_paired => {
                is_quoted = !is_quoted;
                (is_quoted, !is_quoted)
            }
            "(" | "[" | "«" | "“" => (true, false),
            ")" | "]" | "»" | "”" | "," | "." | ";" | ":" | "?" | "!" | "…" | "..." | "!!!" => {
                (false, true)
            }
            _ => (words.get(index..index + 2).is_some_and(is_elision), false),
        };
        if is_opening {
            words[index].space_after = false;
        }
        if is_closing && index > 0 {
            words[index - 1].space_after = false;
        }
    }
}

/// Whether the first of two words has lost its last vowel before the second one
/// (`l'` `uomo`, `dell'` `11`). An apostrophe after a vowel stands for a syllable
/// (`po'`), for an accent (`perche'`) or for a quotation mark, and a space
/// follows it.
fn is_elision(pair: &[Word]) -> bool {
    let is_vowel = |c: char| "aeiouàèéìòù".contains(c);
    let small = |c: char| c.to_lowercase().next();
    let start = pair[0].text.trim_end_matches(['\'', '’']);
    let last = start.chars().next_back().and_then(small);
    let next = pair[1].text.chars().next().and_then(small);
    start.len() < pair[0].text.len()
        && last.is_some_and(|c| c.is_alphabetic() && !is_vowel(c))
        && next.is_some_and(|c| is_vowel(c) || matches!(c, 'h' | '1' | '"'))
}

/// Joins the parts of contractions, compounds and numbers.
fn join(words: Vec<Word>) -> Vec<Word> {
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    let mut words = words.into_iter().peekable();
    while let Some(word) = words.next() {
        let Some(last) = result.last_mut().filter(|last| !last.space_after) else {
            result.push(word);
            continue;
        };
        if is_contraction(last, &word)
            || is_number(&last.text) && matches!(&*word.text, "mila" | "°")
        {
            let tag = last.tag;
            append(last, word, tag);
            continue;
        }
        let is_joined =
            |next: &Word| !word.space_after && is_joint(&last.text, &word.text, &next.text);
        match words.next_if(is_joined) {
            Some(next) => {
                let tag = next.tag;
                append(last, word, tag);
                append(last, next, tag);
            }
            None => result.push(word),
        }
    }
    result
}

/// Adds the text of a word to the one before it, which is no longer a word of the
/// treebank.
fn append(last: &mut Word, word: Word, tag: Upos) {
    last.text.push_str(&word.text);
    last.tag = tag;
    last.space_after = word.space_after;
    last.lemma.clear();
    last.features.clear();
}

/// Whether two words are a preposition and an article that keep their letters
/// when they are written as one (`ai`, `dagli`). `Dagli` (give him) is a verb.
fn is_contraction(first: &Word, second: &Word) -> bool {
    first.tag == Upos::ADP
        && matches!(&*first.text.to_lowercase(), "a" | "da" | "su")
        && matches!(&*second.text.to_lowercase(), "i" | "gli")
}

/// Whether a mark joins two words of letters, or two numbers.
fn is_joint(first: &str, mark: &str, second: &str) -> bool {
    match mark {
        "-" if is_compound(first) => is_compound(second),
        "-" | "–" | "/" | "," => is_number(first) && is_number(second),
        _ => false,
    }
}

/// Whether a text is of letters, with hyphens only between them.
fn is_compound(text: &str) -> bool {
    text.split('-').all(is_letters)
}

/// Whether a text starts and ends with a digit.
fn is_number(text: &str) -> bool {
    let is_digit = |c: char| c.is_ascii_digit();
    text.starts_with(is_digit) && text.ends_with(is_digit)
}

/// Whether a feature is that of a possessive (`suo`, `loro`): UD Italian-PUD has the
/// number of the owner, and the other treebanks `Poss=Yes`.
fn is_possessive(feature: &str) -> bool {
    feature == "Poss=Yes" || feature.starts_with("Number[psor]=")
}

/// Gives some frequent words the tag that most of their places in the treebanks
/// have.
fn retag(words: &mut [Word]) {
    for index in 0..words.len() {
        let next = words.get(index + 1);
        // A verb follows a pronoun of two letters: `tutto ci sembra`, unlike
        // `tutto ciò`.
        let is_long = next.is_some_and(|word| word.text.chars().count() > 2);
        let next = next.map(|word| word.tag);
        let word = &words[index];
        let tag = match &*word.text.to_lowercase() {
            "ciò" => Upos::PRON,
            "milione" | "milioni" | "miliardo" | "miliardi" => Upos::NOUN,
            "altro" | "altra" | "altri" | "altre" => match next {
                Some(Upos::NOUN | Upos::PROPN | Upos::ADJ | Upos::NUM) => Upos::ADJ,
                _ => Upos::PRON,
            },
            "tutto" | "tutta" | "tutti" | "tutte" => match next {
                Some(Upos::DET | Upos::NOUN | Upos::PROPN) => Upos::DET,
                Some(Upos::PRON) if is_long => Upos::DET,
                _ => Upos::PRON,
            },
            "qualcuno" | "nessuno" | "qualcosa" | "nulla" if word.tag == Upos::NOUN => Upos::PRON,
            "se" if word.tag == Upos::ADP => Upos::SCONJ,
            _ if word.tag == Upos::PRON && word.features.split('|').any(is_possessive) => Upos::DET,
            _ => word.tag,
        };
        words[index].tag = tag;
    }
}

/// A verb of one form in the place of another verb with a pronoun.
struct Verb {
    /// How many sentences to make, in copies.
    weight: usize,
    what: &'static str,
    /// Whether the verb of a place can be replaced: it stands where the new one
    /// can.
    replaces: fn(&str) -> bool,
    /// The form that takes pronouns, of a verb in its place.
    form: fn(&Line<'_>, usize) -> Option<String>,
    /// The pronouns, with a space between two of them. A frequent one is there
    /// more than once.
    pronouns: &'static [&'static str],
}

const PRONOUNS: &[&str] = &[
    "si", "si", "si", "si", "lo", "lo", "la", "la", "li", "le", "ne", "ci", "mi", "ti", "vi", "gli",
];
const PAIRS_OF_PRONOUNS: &[&str] = &[
    "me lo", "te lo", "se lo", "se la", "se ne", "glie lo", "glie la", "ce lo", "ce la", "ce ne",
    "glie ne", "ve lo",
];

const VERBS: &[Verb] = &[
    Verb {
        weight: 12,
        what: "an infinitive with a pronoun",
        replaces: |verb| verb.ends_with('r'),
        form: infinitive,
        pronouns: PRONOUNS,
    },
    Verb {
        weight: 3,
        what: "an infinitive with a pronoun",
        replaces: |verb| verb.ends_with('r'),
        form: infinitive,
        pronouns: PAIRS_OF_PRONOUNS,
    },
    // The treebanks have few verbs of a first and a second person, which
    // dialogues are full of.
    Verb {
        weight: 3,
        what: "an infinitive with a pronoun",
        replaces: |verb| verb.ends_with('r'),
        form: infinitive,
        pronouns: &["mi", "mi", "ti", "ti", "me ne", "te ne"],
    },
    Verb {
        weight: 6,
        what: "a gerund or an imperative with a pronoun",
        replaces: |verb| verb.ends_with("ndo") || verb.ends_with(['e', 'i']),
        form: gerund,
        pronouns: PRONOUNS,
    },
    Verb {
        weight: 1,
        what: "a gerund or an imperative with a pronoun",
        replaces: |verb| verb.ends_with("ndo") || verb.ends_with(['e', 'i']),
        form: gerund,
        pronouns: PAIRS_OF_PRONOUNS,
    },
    Verb {
        weight: 6,
        what: "a gerund or an imperative with a pronoun",
        replaces: |verb| verb.ends_with("ndo") || verb.ends_with(['e', 'i']),
        form: participle,
        pronouns: &["si", "si", "si", "gli", "ci", "lo", "la"],
    },
    Verb {
        weight: 1,
        what: "an imperative with a pronoun",
        replaces: |verb| verb.ends_with(['e', 'o']),
        form: |line, index| verb_with(line, index, &["ate", "ete", "ite"]),
        pronouns: &["mi", "lo", "la", "li", "le", "gli", "ci", "vi"],
    },
    Verb {
        weight: 1,
        what: "an imperative with a pronoun",
        replaces: |verb| verb.ends_with(['e', 'o']),
        form: |line, index| verb_with(line, index, &["iamo"]),
        pronouns: &["ci", "lo", "la", "li", "le", "gli"],
    },
];

/// Verbs that end like an infinitive or a gerund and are none, next to those in
/// `-corre` and `-ondo`: no pronoun follows them (`appare`, `intendo`).
const FINITE_VERBS: &[&str] = &[
    "appare",
    "compare",
    "ricompare",
    "scompare",
    "traspare",
    "accendo",
    "apprendo",
    "arrendo",
    "attendo",
    "comando",
    "comprendo",
    "difendo",
    "dipendo",
    "domando",
    "intendo",
    "mando",
    "prendo",
    "pretendo",
    "raccomando",
    "rendo",
    "riprendo",
    "scendo",
    "sospendo",
    "spendo",
    "vendo",
];

/// Returns the word of a place if it is a verb in lower case with one of the
/// endings and three letters or more before it, and not one of the
/// [`FINITE_VERBS`].
fn verb_with(line: &Line<'_>, index: usize, endings: &[&str]) -> Option<String> {
    let Token { word, tag } = &line[index];
    let is_verb = *tag == Some(Upos::VERB) && word.chars().all(char::is_lowercase);
    let has_ending =
        |ending: &&str| word.strip_suffix(*ending).is_some_and(|start| start.chars().count() > 2);
    let is_finite =
        FINITE_VERBS.contains(&&**word) || word.ends_with("corre") || word.ends_with("ondo");
    (is_verb && !is_finite && endings.iter().any(has_ending)).then(|| word.to_string())
}

/// The infinitive without what it loses before a pronoun: `vedere` is `veder|lo`,
/// and `condurre` `condur|lo`.
fn infinitive(line: &Line<'_>, index: usize) -> Option<String> {
    let mut verb = verb_with(line, index, &["are", "ere", "ire", "rre"])?;
    verb.truncate(verb.len() - if verb.ends_with("rre") { 2 } else { 1 });
    Some(verb)
}

fn gerund(line: &Line<'_>, index: usize) -> Option<String> {
    verb_with(line, index, &["ndo"])
}

/// The participle after an auxiliary. Without one, a word that ends like it is
/// often of another form (`conti`, `presenti`).
fn participle(line: &Line<'_>, index: usize) -> Option<String> {
    let is_after_auxiliary =
        index > 1 && line[index - 1].is_space() && line[index - 2].tag == Some(Upos::AUX);
    verb_with(line, index, &["to", "ta", "ti", "te", "so", "sa"]).filter(|_| is_after_auxiliary)
}

/// Makes sentences of Italian with what the treebanks hardly have, from their own
/// ones: verbs with pronouns, commands, amounts, compounds, ends after a Roman
/// numeral, a letter or a foreign name, and the [`WHOLE_WORDS`]. See
/// [`Additions`](super::attached::Additions).
///
/// # Errors
/// Returns a message if the corpus lacks what they are made of.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let mut added = Vec::new();
    for verb in VERBS {
        add_verbs(&mut added, lines, verb, copies * verb.weight, random)?;
    }
    add_commands(&mut added, lines, copies * 10, random)?;
    add_amounts(&mut added, lines, copies * 10, random)?;
    add_compounds(&mut added, lines, copies * 10, random)?;
    add_ends(&mut added, lines, copies * 6, random)?;
    for (tag, words) in WHOLE_WORDS {
        add_whole_words(&mut added, lines, *tag, words, copies.div_ceil(3), random)?;
    }
    Ok(added)
}

/// Cuts some lines off after the new words, and some before them. The words also
/// stand at the start or at the end of a heading or of a query, without a period.
///
/// # Arguments
/// * `line` - The line.
/// * `start` - Where the new words start.
/// * `end` - Where they end.
/// * `random` - Chooses the lines.
fn crop(line: &mut Line<'_>, start: usize, end: usize, random: &mut Random) {
    if random.chance(0.2) {
        line.truncate(end);
    }
    if random.chance(0.2) {
        line.drain(..start);
    }
}

/// Words that models without them cut like a verb with a pronoun (`car|ne`,
/// `diver|si`), by their tag.
const WHOLE_WORDS: &[(Upos, &str)] = &[
    (
        Upos::NOUN,
        "ala allarme allarmi allievi armi arsenale artiglieria atomi carne catene commerci \
         concerti concorsi diocesi firme gendarmi ghiandola ghiandole gondola gondole indole \
         infarto larve marmellata marmi mezzala panorami pendoli pendolo percorsi porcellana \
         quarti querce reclami richiami rilievi sbarco scarti scatola scatole schermi sciami \
         sindaci sintomi stemmi sterline stirpe tendone universi",
    ),
    (
        Upos::ADJ,
        "alterne anomala antartico audaci avversi capaci castigliano controversi costosi \
         cretesi diversi esterne facoltosi famosi finlandesi incapaci incerti inerti interne \
         intimi irlandesi legittimi minimi moderne notturne odierne olandesi paludosi piccola \
         piccolo scarse scarsi sparse sparsi veloci",
    ),
    (
        Upos::VERB,
        "apparsi comparsi concerne emersi imbarcò immersi sbarcò scomparsi sposati trascorsi",
    ),
    (Upos::ADV, "familiarmente militarmente preliminarmente"),
    (
        Upos::PROPN,
        "Amendola Andersen Barcellona Brindisi Campidoglio Carmelo Castiglia Daniela Danilo \
         Giancarlo Marcello Marsala Marvel Melbourne Montecarlo Venezuela",
    ),
    (Upos::PRON, "Egli egli"),
    (Upos::ADP, "Agli"),
];

/// Adds sentences with each of some words in the place of another one that has the
/// same tag.
fn add_whole_words<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    tag: Upos,
    words: &'static str,
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    let found = after_space(lines, tag);
    let what = format!("a word with the tag {tag} after a space");
    for word in words.split(' ') {
        for _ in 0..count {
            let (mut line, index) = copy(lines, &found, &what, random)?;
            line[index].word = word.into();
            crop(&mut line, index, index + 1, random);
            added.push(line);
        }
    }
    Ok(())
}

/// The places of the words with a tag that have a space before them, a space or a
/// mark after them, and three letters or more. A verb with a pronoun after it has
/// neither.
fn after_space(lines: &[Line<'_>], tag: Upos) -> Vec<Place> {
    places(lines, |line, index| {
        index > 0
            && line
                .get(index + 1)
                .is_some_and(|next| next.is_space() || next.tag == Some(Upos::PUNCT))
            && line[index].tag == Some(tag)
            && line[index - 1].is_space()
            && is_letters(&line[index].word)
            && line[index].word.chars().count() > 2
    })
}

/// Adds sentences with a verb and its pronouns in the place of others: `per
/// far|lo` becomes `per veder|la`. The new pair may be one that the treebanks do
/// not have.
fn add_verbs<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    verb: &Verb,
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    let is_pronoun = |line: &Line, index: usize| {
        line.get(index).is_some_and(|token| token.tag == Some(Upos::PRON))
    };
    let pairs = places(lines, |line, index| {
        matches!(line[index].tag, Some(Upos::VERB | Upos::AUX))
            && (verb.replaces)(&line[index].word)
            && is_pronoun(line, index + 1)
    });
    let forms: BTreeSet<String> = lines
        .iter()
        .flat_map(|line| (0..line.len()).filter_map(|index| (verb.form)(line, index)))
        .collect();
    let forms: Vec<String> = forms.into_iter().collect();
    if forms.is_empty() {
        return Err(format!("no sentence has a verb to put in the place of {}", verb.what));
    }
    for _ in 0..count {
        let (mut line, index) = copy(lines, &pairs, verb.what, random)?;
        let mut form = random.choice(&forms).clone();
        if line[index].word.starts_with(char::is_uppercase) {
            form = capitalized(&form);
        }
        let pronouns = random.choice(verb.pronouns).split(' ');
        let end = (index + 1..).find(|end| !is_pronoun(&line, *end)).unwrap_or(index + 1);
        let words: Vec<Token> = std::iter::once(Token::new(form, Some(Upos::VERB)))
            .chain(pronouns.map(|word| Token::new(word, Some(Upos::PRON))))
            .collect();
        let new_end = index + words.len();
        line.splice(index..end, words);
        crop(&mut line, index, new_end, random);
        added.push(line);
    }
    Ok(())
}

/// Commands to one person, with their pronouns, whose verbs are not made from an
/// infinitive that ends in `are`, and `ecco`.
const COMMANDS: &[&str] = &[
    "dim mi",
    "dam mi",
    "fam mi",
    "stam mi",
    "vat te ne",
    "apri mi",
    "senti mi",
    "scrivi mi",
    "rispondi mi",
    "credi mi",
    "prendi lo",
    "prendi la",
    "leggi lo",
    "metti lo",
    "togli lo",
    "tieni lo",
    "finisci la",
    "smetti la",
    "ecco lo",
    "ecco la",
    "ecco li",
    "ecco le",
    "ecco mi",
    "ecco ti",
    "ecco ne",
];

/// Adds sentences with a command to one person and its pronoun in the place of a
/// verb: `ha perso la pazienza` becomes `Guarda|mi la pazienza`. Half of the
/// commands are made from infinitives of the corpus (`guardare`), and the others
/// are the [`COMMANDS`]. Other pronouns than these made models cut words like
/// `ammira|glio` and `brac|ci`.
fn add_commands<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    const PRONOUNS: [&str; 5] = ["mi", "mi", "mi", "lo", "la"];
    let found = places(lines, |line, index| {
        index > 0
            && line[index].tag == Some(Upos::VERB)
            && line[index - 1].is_space()
            && line.get(index + 1).is_some_and(Token::is_space)
            && line.get(index + 2).is_some_and(|token| token.tag == Some(Upos::DET))
    });
    let forms: BTreeSet<String> = lines
        .iter()
        .flat_map(|line| (0..line.len()).filter_map(|index| verb_with(line, index, &["are"])))
        // `Va`, and not `anda`.
        .filter(|verb| verb != "andare")
        .map(|verb| verb[..verb.len() - "re".len()].to_string())
        .collect();
    let forms: Vec<String> = forms.into_iter().collect();
    if forms.is_empty() {
        return Err("no sentence has an infinitive to make a command from".to_string());
    }
    for n in 0..count {
        let (mut line, index) = copy(lines, &found, "a verb before an article", random)?;
        let command = match n % 2 {
            0 => format!("{} {}", random.choice(&forms), random.choice(&PRONOUNS)),
            _ => random.choice(COMMANDS).to_string(),
        };
        let is_start = random.chance(0.7);
        let words = command.split(' ').enumerate().map(|(n, word)| match (n, word) {
            (0, "ecco") => Token::new(word.to_string(), Some(Upos::ADV)),
            (0, _) => Token::new(word.to_string(), Some(Upos::VERB)),
            _ => Token::new(word.to_string(), Some(Upos::PRON)),
        });
        let end = index + words.clone().count();
        line.splice(index..=index, words);
        if random.chance(0.3) {
            line.truncate(end);
            if random.chance(0.5) {
                line.push(mark(random.choice(&["!", "."])));
            }
        }
        if is_start {
            line[index].word = capitalized(&line[index].word).into();
            line.drain(..index);
        }
        added.push(line);
    }
    Ok(())
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
}

/// The forms of a number in an amount, with a `9` for each digit.
const NUMBERS: [&str; 8] = ["9", "99", "999", "9,9", "99,9", "99,99", "9.999", "99.999"];
/// The forms of a score, a range, a year of two digits (`'98`, `anni '80`) and an
/// ordinal.
const OTHER_NUMBERS: [&str; 10] =
    ["9-9", "9–9", "99-99", "99–99", "'99", "'90", "9º", "99º", "9°", "9ª"];
const CURRENCIES: [&str; 3] = ["$", "€", "£"];
const UNITS: [&str; 26] = [
    "m", "km", "cm", "mm", "kg", "g", "ha", "km²", "m²", "m³", "cm³", "km/h", "km/h", "m/s", "°C",
    "W", "kW", "MW", "kWh", "MHz", "GB", "l", "t", "h", "min", "€",
];

/// Returns a number in one of the forms, whose first digit is not 0.
fn number(forms: &[&'static str], random: &mut Random) -> Token<'static> {
    let form = *random.choice(forms);
    let first = form.find('9');
    let digits = form.char_indices().map(|(n, c)| match c {
        '9' if Some(n) == first => char::from(b'1' + random.below(9) as u8),
        '9' => char::from(b'0' + random.below(10) as u8),
        other => other,
    });
    Token::new(digits.collect::<String>(), Some(Upos::NUM))
}

fn mark(mark: &'static str) -> Token<'static> {
    Token::new(mark, Some(Upos::PUNCT))
}

/// Adds as many sentences with a currency, a percentage, a unit and one of the
/// [`OTHER_NUMBERS`], each in the place of an integer.
fn add_amounts<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    let integers = places(lines, |line, index| {
        let word = &*line[index].word;
        word.len() < 5
            && word.bytes().all(|byte| byte.is_ascii_digit())
            && (index == 0 || line[index - 1].is_space())
            && line.get(index + 1).is_some_and(Token::is_space)
    });
    for n in 0..count {
        let space = (n % 4 == 0).then(Token::space);
        let sign = Token::new(*random.choice(&CURRENCIES), Some(Upos::SYM));
        let words = std::iter::once(sign)
            .chain(space.clone())
            .chain([number(&NUMBERS, random)])
            .collect();
        added.push(with_amount(lines, &integers, words, n % 4 == 1, n % 4 == 2, random)?);

        let sign = Token::new(if n % 3 == 0 { "€" } else { "%" }, Some(Upos::SYM));
        let words = std::iter::once(number(&NUMBERS, random)).chain(space).chain([sign]).collect();
        added.push(with_amount(lines, &integers, words, n % 4 == 1, n % 4 == 2, random)?);

        let unit = *random.choice(&UNITS);
        let tag = if unit == "€" { Upos::SYM } else { Upos::NOUN };
        let words = vec![number(&NUMBERS, random), Token::space(), Token::new(unit, Some(tag))];
        added.push(with_amount(lines, &integers, words, n % 4 == 2, n % 2 == 1, random)?);

        let mut other = number(&OTHER_NUMBERS, random);
        if !other.word.ends_with(|c: char| c.is_ascii_digit()) {
            other.tag = Some(Upos::ADJ);
        }
        let words = vec![other];
        added.push(with_amount(lines, &integers, words, n % 4 == 2, n % 4 == 1, random)?);
    }
    Ok(())
}

/// Copies a line with an amount in the place of an integer.
///
/// # Arguments
/// * `lines` - The corpus.
/// * `integers` - The places of its integers.
/// * `amount` - The words of the amount.
/// * `has_brackets` - Whether brackets are around the amount.
/// * `is_end` - Whether the sentence ends after it.
/// * `random` - Chooses the line.
fn with_amount<'a>(
    lines: &[Line<'a>],
    integers: &[Place],
    mut amount: Vec<Token<'a>>,
    has_brackets: bool,
    is_end: bool,
    random: &mut Random,
) -> Result<Line<'a>, String> {
    let (mut line, index) = copy(lines, integers, "a number between two spaces", random)?;
    if has_brackets {
        amount.insert(0, mark("("));
        amount.push(mark(")"));
    }
    let end = index + amount.len();
    line.splice(index..=index, amount);
    if is_end {
        line.truncate(end);
        line.push(mark("."));
    }
    crop(&mut line, index, end, random);
    Ok(line)
}

/// Adds sentences with compounds of two words that the corpus has: names, names
/// with a French word between them, adjectives and nouns.
fn add_compounds<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    const JOINTS: [&str; 6] = ["-", "-et-", "-sur-", "-de-", "-la-", "-en-"];
    let words = |tag: Upos, holds: fn(&str) -> bool| -> Result<Vec<&str>, String> {
        let words: BTreeSet<&str> = lines
            .iter()
            .flatten()
            .filter(|token| token.tag == Some(tag) && holds(&token.word))
            .map(|token| &*token.word)
            .collect();
        match words.len() {
            0 => Err(format!("no sentence has a word with the tag {tag} for a compound")),
            _ => Ok(words.into_iter().collect()),
        }
    };
    let is_small = |word: &str| word.chars().count() > 3 && word.chars().all(char::is_lowercase);
    let names = words(Upos::PROPN, |word| {
        let mut chars = word.chars();
        word.chars().count() > 2
            && chars.next().is_some_and(char::is_uppercase)
            && chars.all(char::is_lowercase)
    })?;
    let nouns = words(Upos::NOUN, is_small)?;
    let adjectives = words(Upos::ADJ, |word| {
        word.chars().count() > 4
            && word.chars().all(char::is_lowercase)
            && word.ends_with(['o', 'a', 'i', 'e'])
    })?;
    let kinds =
        [Upos::PROPN, Upos::PROPN, Upos::ADJ, Upos::NOUN].map(|tag| (tag, after_space(lines, tag)));
    for n in 0..count {
        let (tag, places) = &kinds[n % kinds.len()];
        let compound = match n % kinds.len() {
            0 => format!("{}-{}", random.choice(&names), random.choice(&names)),
            1 => {
                let joint = random.choice(&JOINTS);
                let compound = format!("{}{joint}{}", random.choice(&names), random.choice(&names));
                match n / kinds.len() % 2 {
                    0 => compound,
                    _ => format!("{compound}-{}", random.choice(&names)),
                }
            }
            // `storico-culturale`: the first one ends with an `o`.
            2 => {
                let first = random.choice(&adjectives);
                format!("{}o-{}", &first[..first.len() - 1], random.choice(&adjectives))
            }
            _ => format!("{}-{}", random.choice(&nouns), random.choice(&nouns)),
        };
        let what = format!("a word with the tag {tag} after a space");
        let (mut line, index) = copy(lines, places, &what, random)?;
        line[index].word = compound.into();
        crop(&mut line, index, index + 1, random);
        added.push(line);
    }
    Ok(())
}

/// Names that end like an abbreviation: `Simmons` like `mons.`, `Scott` like
/// `dott.`, `Howard` like `card.` and `Fox` like `max.`.
const FOREIGN_NAMES: &str = "Soissons Simmons Nations Barros Siqueiros Scott Barrett Howard \
                             Richard Award Hastings Wings Fox Arc";

/// Adds sentences that end with a Roman numeral or a capital letter after a name,
/// or with one of the [`FOREIGN_NAMES`] in the place of the name. The sentences for
/// the abbreviations show a period that stays with words like these.
fn add_ends<'a>(
    added: &mut Vec<Line<'a>>,
    lines: &[Line<'a>],
    count: usize,
    random: &mut Random,
) -> Result<(), String> {
    const NUMERALS: [&str; 21] = [
        "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV",
        "XV", "XVI", "XVII", "XVIII", "XIX", "XX", "XXI",
    ];
    let names = places(lines, |line, index| {
        is_name(line, index) && matches!(line[index].tag, Some(Upos::PROPN | Upos::NOUN))
    });
    let foreign: Vec<&str> = FOREIGN_NAMES.split(' ').collect();
    for n in 0..count {
        let (mut line, index) = copy(lines, &names, "a name after a word in lower case", random)?;
        line.truncate(index + 1);
        let last = match n % 3 {
            0 => {
                let letter = char::from(b'A' + random.below(26) as u8);
                Some(Token::new(letter.to_string(), Some(Upos::NOUN)))
            }
            1 => Some(Token::new(*random.choice(&NUMERALS), Some(Upos::ADJ))),
            _ => {
                line[index] = Token::new(*random.choice(&foreign), Some(Upos::PROPN));
                None
            }
        };
        if let Some(last) = last {
            line.extend([Token::space(), last]);
        }
        line.push(mark("."));
        added.push(line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::conllu::sentences;
    use super::*;
    use crate::corpus::testing::{line, text};

    /// The words of a sentence after [`mend`], with `|` between two that no
    /// space separates.
    ///
    /// # Arguments
    /// * `text` - The words of the treebank in the same form. Those that a tag
    ///   follows (`a/ADP`) have that tag, and the others `X`. `/POSS` is the
    ///   pronoun of a possession, and `/PSOR` that of UD Italian-PUD.
    fn mended(text: &str) -> String {
        let mut rows = String::new();
        for run in text.split(' ') {
            let words: Vec<&str> = run.split('|').collect();
            for (n, word) in words.iter().enumerate() {
                let tagged = word.rsplit_once('/').filter(|(_, tag)| tag.len() > 2);
                let (form, tag) = tagged.unwrap_or((word, "X"));
                let (tag, features) = match tag {
                    "POSS" => ("PRON", "Number=Sing|Poss=Yes|PronType=Prs"),
                    "PSOR" => ("PRON", "Number=Sing|Number[psor]=Sing|Person=3"),
                    tag => (tag, "_"),
                };
                let misc = if n + 1 < words.len() { "SpaceAfter=No" } else { "_" };
                let id = rows.lines().count() + 1;
                rows += &format!("{id}\t{form}\t_\t{tag}\t_\t{features}\t_\t_\t_\t{misc}\n");
            }
        }
        let words = mend(sentences(&rows).expect("CoNLL-U").remove(0)).expect("a sentence").words;
        let mut result = String::new();
        for (n, word) in words.iter().enumerate() {
            result += &word.text;
            if word.tag != Upos::X {
                result += &format!("/{}", word.tag);
            }
            if n + 1 < words.len() {
                result += if word.space_after { " " } else { "|" };
            }
        }
        result
    }

    /// Checks what sentences become.
    fn check(cases: &[(&str, &str)]) {
        let mut failures = Vec::new();
        for (text, expected) in cases {
            let got = mended(text);
            if got != *expected {
                failures.push(format!("{text}: {got}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_spaces_are_closed() {
        check(&[
            // One wrong space, and all of the sentence is written anew.
            ("l' uomo ( che \" parla \" ) .", "l'|uomo (|che \"|parla|\"|)|."),
            ("ciao , [ a ] « b » “ c ” d", "ciao|, [|a|] «|b|» “|c|” d"),
            ("a ; b : c ? d ! e … f ... g !!! .", "a|; b|: c|? d|! e|… f|... g|!!!|."),
            // Each mark before which no space is right, and those that people
            // write one before.
            ("a ( b .", "a (|b|."),
            ("a ( b ,", "a (|b|,"),
            ("a ( b ;", "a (|b|;"),
            ("a ( b :", "a (|b|:"),
            ("a ( b ?", "a (|b|?"),
            ("a ( b !", "a ( b !"),
            ("a ( b|, c", "a ( b|, c"),
            ("a ( b ...", "a ( b ..."),
            // Elisions, and an apostrophe that is none.
            ("Un' opera dell' 11 c' è l’ hotel", "Un'|opera dell'|11 c'|è l’|hotel"),
            ("l' \" amico \"", "l'|\"|amico|\""),
            ("l' Italia", "l'|Italia"),
            ("un po' alta , e' alta", "un po' alta|, e' alta"),
            ("E' alta , CITTA' IN", "E' alta|, CITTA' IN"),
            ("DELL' ARTE", "DELL'|ARTE"),
            ("con amici ( a", "con amici ( a"),
            // A quotation mark without another one.
            ("la \" barca , ne \" I Malavoglia \" è", "la \" barca|, ne \" I Malavoglia \" è"),
            ("gli anni ' 80 , l' 80", "gli anni ' 80|, l' 80"),
            ("dell' Utri ,", "dell'|Utri|,"),
            ("' amico ,", "' amico|,"),
            ("al 90' a Roma ,", "al 90' a Roma|,"),
        ]);
    }

    #[test]
    fn test_parts_are_joined() {
        check(&[
            ("a/ADP|i/DET figli", "ai/ADP figli"),
            ("Da/ADP|gli/DET SU/ADP|I/DET", "Dagli/ADP SUI/ADP"),
            // Not a preposition and an article, and one that has a space.
            ("da/VERB|gli/PRON", "da/VERB|gli/PRON"),
            ("a/ADP i/DET", "a/ADP i/DET"),
            ("di/ADP|i/DET a/ADP|il/DET", "di/ADP|i/DET a/ADP|il/DET"),
            // Compounds.
            ("Emilia|-|Romagna|-|Marche", "Emilia-Romagna-Marche"),
            ("centro/NOUN|-|destra/ADJ", "centro-destra/ADJ"),
            ("Roma - Milano", "Roma - Milano"),
            ("Roma|- Milano", "Roma|- Milano"),
            ("Roma -|Milano", "Roma -|Milano"),
            ("Roma|–|Milano e|/|o e|/|5", "Roma|–|Milano e|/|o e|/|5"),
            ("F|-|16 16|-|F", "F|-|16 16|-|F"),
            // Numbers.
            ("2004/NUM|-|2006/NUM", "2004-2006/NUM"),
            ("10|–|15 33|/|136 1.250|,|9 12|/|5|/|90", "10–15 33/136 1.250,9 12/5/90"),
            ("10|:|15 10|,|e 2006|- 3", "10|:|15 10|,|e 2006|- 3"),
            ("150/NUM|mila/NUM|euro 2/ADJ|°/SYM", "150mila/NUM|euro 2°/ADJ"),
            ("150 mila due|mila n|°", "150 mila due|mila n|°"),
        ]);
    }

    #[test]
    fn test_frequent_words_have_one_tag() {
        check(&[
            ("Ciò/DET", "Ciò/PRON"),
            (
                "un/DET milione/NUM due/NUM milioni/NUM miliardo/NUM miliardi/ADJ",
                "un/DET milione/NOUN due/NUM milioni/NOUN miliardo/NOUN miliardi/NOUN",
            ),
            (
                "altri/DET due/NUM altre/DET belle/ADJ altro/DET pane/NOUN Altra/DET Roma/PROPN",
                "altri/ADJ due/NUM altre/ADJ belle/ADJ altro/ADJ pane/NOUN Altra/ADJ Roma/PROPN",
            ),
            (
                "altri/ADJ dicono/VERB gli/DET altri/ADJ",
                "altri/PRON dicono/VERB gli/DET altri/PRON",
            ),
            (
                "tutti/PRON i/DET tutta/ADJ gente/NOUN tutta/ADJ Roma/PROPN tutto/PRON questo/PRON",
                "tutti/DET i/DET tutta/DET gente/NOUN tutta/DET Roma/PROPN tutto/DET questo/PRON",
            ),
            (
                "tutto/DET ci/PRON sembra/VERB tutte/DET dicono/VERB tutti/DET",
                "tutto/PRON ci/PRON sembra/VERB tutte/PRON dicono/VERB tutti/PRON",
            ),
            (
                "Qualcuno/NOUN nessuno/NOUN qualcosa/NOUN nulla/NOUN nulla/ADV",
                "Qualcuno/PRON nessuno/PRON qualcosa/PRON nulla/PRON nulla/ADV",
            ),
            ("se/ADP se/PRON", "se/SCONJ se/PRON"),
            (
                "la/DET sua/POSS il/DET loro/PSOR mia/PRON",
                "la/DET sua/DET il/DET loro/DET mia/PRON",
            ),
        ]);
    }

    /// What a function adds to a corpus, whose words `|` separates, with 9 for
    /// every digit.
    fn made(
        sentences: &[&str],
        add: impl for<'a> Fn(&mut Vec<Line<'a>>, &[Line<'a>], &mut Random) -> Result<(), String>,
    ) -> Result<BTreeSet<String>, String> {
        let corpus: Vec<String> = sentences.iter().map(|text| text.replace('|', "\t")).collect();
        let lines: Vec<Line> = corpus.iter().map(|text| line(text)).collect();
        let mut added = Vec::new();
        add(&mut added, &lines, &mut Random::new(0, "test"))?;
        let shape = |line| text(line).replace('\t', "|").replace(|c: char| c.is_ascii_digit(), "9");
        Ok(added.iter().map(shape).collect())
    }

    /// The new words, also without what stands before them, after them or both.
    fn cropped(before: &str, words: &[&str], after: &str) -> BTreeSet<String> {
        let texts = |word: &&str| {
            [
                format!("{before}{word}{after}"),
                format!("{before}{word}"),
                format!("{word}{after}"),
                word.to_string(),
            ]
        };
        words.iter().flat_map(texts).collect()
    }

    fn with_pronouns(kind: usize, sentences: &[&str]) -> Result<BTreeSet<String>, String> {
        made(sentences, |added, lines, random| {
            add_verbs(added, lines, &VERBS[kind], 3000, random)
        })
    }

    #[test]
    fn test_verbs() {
        // The kind, a sentence with a pair, the words with the new forms, and the
        // forms. Of the other words, each fails one of the conditions.
        let cases: [(usize, [&str; 3], &str, &[&str]); 6] = [
            (
                0,
                ["per/ADP| |", "far/VERB|se/PRON|ne/PRON", "| |ora/ADV"],
                "vedere/VERB| |condurre/VERB| |Aprire/VERB| |cantiere/NOUN| |dare/VERB| |porre/VERB\
                 | |appare/VERB| |occorre/VERB",
                &["veder", "condur"],
            ),
            (2, ["per/ADP| |", "far/VERB|lo/PRON", "| |ora/ADV"], "vedere/VERB", &["veder"]),
            (
                3,
                ["e/CCONJ| |", "di/VERB|mi/PRON", "| |ora/ADV"],
                "parlando/VERB| |quando/VERB| |mondo/NOUN| |intendo/VERB| |rispondo/VERB",
                &["parlando", "quando"],
            ),
            (
                5,
                ["e/CCONJ| |", "facendo/VERB|lo/PRON", "| |ora/ADV"],
                "ha/AUX| |preso/VERB| |i/DET| |conti/VERB| |è/AUX| |detto/VERB| |è/AUX| |Vista/VERB",
                &["preso", "detto"],
            ),
            (
                6,
                ["e/CCONJ| |", "prendete/VERB|lo/PRON", "| |ora/ADV"],
                "mangiate/VERB| |sapete/VERB| |estate/NOUN| |rate/VERB",
                &["mangiate", "sapete", "prendete"],
            ),
            (
                7,
                ["e/CCONJ| |", "andiamo/VERB|ci/PRON", "| |ora/ADV"],
                "vediamo/VERB| |siamo/VERB| |chiamo/VERB| |richiamo/NOUN",
                &["vediamo", "andiamo"],
            ),
        ];
        let mut failures = Vec::new();
        for (kind, [before, pair, after], words, forms) in cases {
            let sentence = format!("{before}{pair}{after}");
            // A pronoun after a space, and a word that no pronoun follows.
            let others = ["per/ADP| |far/VERB| |lo/PRON", "e/CCONJ| |far/VERB|e/CCONJ"];
            let sentences = [&sentence, words, others[0], others[1]];
            let words: Vec<String> = forms
                .iter()
                .flat_map(|form| VERBS[kind].pronouns.iter().map(move |pronouns| (form, pronouns)))
                .map(|(form, pronouns)| {
                    format!("{form}/VERB|{}/PRON", pronouns.replace(' ', "/PRON|"))
                })
                .collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let got = with_pronouns(kind, &sentences).expect("sentences");
            let expected = cropped(before, &words, after);
            if got != expected {
                let more: Vec<_> = got.difference(&expected).take(3).collect();
                let less: Vec<_> = expected.difference(&got).take(3).collect();
                failures.push(format!("{kind}: {more:?} instead of {less:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");

        // The pair at the start of a sentence keeps its capital letter.
        let got = with_pronouns(1, &["Far/VERB|lo/PRON", "vedere/VERB"]).expect("sentences");
        assert!(got.contains("Veder/VERB|se/PRON|ne/PRON"), "{got:?}");
        assert!(got.iter().all(|line| line.starts_with("Veder/VERB|")), "{got:?}");

        // Each kind goes in the place of its own pairs, and an auxiliary is a verb.
        let messages: Vec<_> = (0..VERBS.len())
            .map(|kind| {
                let pair = ["dato/VERB|lo/PRON", "aver/AUX|lo/PRON"][usize::from(kind > 2)];
                with_pronouns(kind, &[pair, "vedere/VERB| |ha/AUX| |fatto/VERB| |facendo/VERB"])
                    .map(|_| ())
            })
            .collect();
        for (kind, message) in messages.into_iter().enumerate() {
            let expected = if kind < 6 {
                format!("no sentence has {}", VERBS[kind].what)
            } else {
                format!("no sentence has a verb to put in the place of {}", VERBS[kind].what)
            };
            assert_eq!(message, Err(expected), "{kind}");
        }
        assert!(with_pronouns(0, &["aver/AUX|lo/PRON", "vedere/VERB"]).is_ok());
    }

    #[test]
    fn test_commands() {
        let add = |sentences: &[&str]| {
            made(sentences, |added, lines, random| add_commands(added, lines, 20_000, random))
        };
        const PLACE: &str = "noi/PRON| |vide/VERB| |il/DET| |mare/NOUN";
        // Verbs without a space before them, without a space or an article after
        // them, and one at the start; no verb; and infinitives that make no command.
        let others = [
            "l'/PRON|ho/VERB| |il/DET",
            "e/CCONJ| |ora/VERB|«/PUNCT|il/DET",
            "e/CCONJ| |con/ADP| |il/DET",
            "e/CCONJ| |ora/VERB| |per/ADP",
            "ora/VERB| |il/DET",
            "andare/VERB| |vedere/VERB| |fare/VERB| |mare/NOUN| |traspare/VERB",
        ];
        let sentences = [&[PLACE, "portare/VERB| |guardare/VERB"], &others[..]].concat();
        let got = add(&sentences).expect("sentences");
        let mut commands: Vec<String> =
            COMMANDS.iter().map(|command| command.to_string()).collect();
        for verb in ["porta", "guarda"] {
            commands.extend(["mi", "lo", "la"].map(|pronoun| format!("{verb} {pronoun}")));
        }
        let mut expected = BTreeSet::new();
        for command in commands {
            let (verb, pronouns) = command.split_once(' ').expect("a pronoun");
            let tag = if verb == "ecco" { "ADV" } else { "VERB" };
            let pronouns = format!("{}/PRON", pronouns.replace(' ', "/PRON|"));
            for start in [
                format!("noi/PRON| |{verb}/{tag}|{pronouns}"),
                format!("{}/{tag}|{pronouns}", capitalized(verb)),
            ] {
                for end in ["| |il/DET| |mare/NOUN", "|!/PUNCT", "|./PUNCT", ""] {
                    expected.insert(format!("{start}{end}"));
                }
            }
        }
        assert_eq!(got, expected);

        let message = "no sentence has a verb before an article".to_string();
        assert_eq!(add(&[&["portare/VERB"], &others[..]].concat()), Err(message));
        let message = "no sentence has an infinitive to make a command from".to_string();
        assert_eq!(add(&[&[PLACE], &others[..]].concat()), Err(message));
    }

    #[test]
    fn test_amounts() {
        let add = |sentences: &[&str]| {
            made(sentences, |added, lines, random| add_amounts(added, lines, 20_000, random))
        };
        const PLACE: [&str; 2] = ["Ha/VERB| |", "| |di/ADP| |lei/PRON"];
        let others = [
            "nel/ADP| |19999/NUM| |a/ADP",
            "a/ADP|12/NUM| |b/X",
            "a/ADP| |12/NUM|,/PUNCT",
            "a/ADP| |1,5/NUM| |b/X",
        ];
        let sentence = format!("{}12/NUM{}", PLACE[0], PLACE[1]);
        let got = add(&[&[&*sentence], &others[..]].concat()).expect("sentences");
        let numbers = NUMBERS.map(|number| format!("{number}/NUM"));
        let mut expected = BTreeSet::new();
        for number in &numbers {
            for sign in CURRENCIES {
                expected.insert(format!("{sign}/SYM|{number}"));
                expected.insert(format!("{sign}/SYM| |{number}"));
            }
            for sign in ["%", "€"] {
                expected.insert(format!("{number}|{sign}/SYM"));
                expected.insert(format!("{number}| |{sign}/SYM"));
            }
            for unit in UNITS {
                let tag = if unit == "€" { "SYM" } else { "NOUN" };
                expected.insert(format!("{number}| |{unit}/{tag}"));
            }
        }
        expected.extend(OTHER_NUMBERS.map(|number| {
            let tag = if number.ends_with(['º', '°', 'ª']) { "ADJ" } else { "NUM" };
            format!("{}/{tag}", number.replace('0', "9"))
        }));
        // Without the brackets, the period and the rest of the sentence.
        let amounts: BTreeSet<String> = got
            .iter()
            .map(|line| {
                let line = line.strip_prefix(PLACE[0]).unwrap_or(line);
                let line = line.strip_suffix(PLACE[1]).unwrap_or(line);
                let line = line.strip_suffix("|./PUNCT").unwrap_or(line);
                let inside = line.strip_prefix("(/PUNCT|");
                inside
                    .and_then(|line| line.strip_suffix("|)/PUNCT"))
                    .unwrap_or(line)
                    .to_string()
            })
            .collect();
        assert_eq!(amounts, expected);
        for amount in ["$/SYM|9/NUM", "9/NUM|%/SYM", "9/NUM| |km/h/NOUN", "9-9/NUM"] {
            for words in [
                format!("{}{amount}{}", PLACE[0], PLACE[1]),
                format!("{}(/PUNCT|{amount}|)/PUNCT{}", PLACE[0], PLACE[1]),
                format!("{}{amount}|./PUNCT", PLACE[0]),
                format!("{}{amount}", PLACE[0]),
                amount.to_string(),
            ] {
                assert!(got.contains(&words), "{words}");
            }
        }
        // A year of two digits after the apostrophe, whose last one is 0 in some.
        let mut random = Random::new(0, "test");
        let years: BTreeSet<String> =
            (0..200).map(|_| number(&["'90"], &mut random).word.to_string()).collect();
        assert_eq!(years, (1..10).map(|decade| format!("'{decade}0")).collect());
        let numbers: BTreeSet<String> =
            (0..2000).map(|_| number(&["99"], &mut random).word.to_string()).collect();
        assert_eq!(numbers, (10..100).map(|number| number.to_string()).collect());

        // A number at the start of a line has no space before it.
        assert!(add(&["12/NUM| |euro/NOUN"]).is_ok());
        assert_eq!(add(&others), Err("no sentence has a number between two spaces".to_string()));
    }

    #[test]
    fn test_compounds() {
        let add = |sentences: &[&str]| {
            made(sentences, |added, lines, random| add_compounds(added, lines, 8000, random))
        };
        const NAME: &str = "vide/VERB| |Anna/PROPN| |ieri/ADV";
        const ADJECTIVE: &str = "sono/AUX| |gialli/ADJ| |ora/ADV";
        const NOUN: &str = "il/DET| |cane/NOUN| |corre/VERB";
        // Words that are too short, or not of small letters alone, or no letters.
        const OTHERS: &str = "e/CCONJ|Al/PROPN|USA/PROPN|B2B/PROPN|re/NOUN|Re/NOUN|SpA/NOUN|\
                              nero/ADJ|Verde/ADJ|marron/ADJ|sino-russo/ADJ";
        let mut expected = BTreeSet::new();
        for joint in ["-", "-et-", "-sur-", "-de-", "-la-", "-en-"] {
            let name = format!("Anna{joint}Anna");
            expected.extend(cropped(
                "vide/VERB| |",
                &[&format!("{name}/PROPN"), &format!("{name}-Anna/PROPN")],
                "| |ieri/ADV",
            ));
        }
        expected.extend(cropped("sono/AUX| |", &["giallo-gialli/ADJ"], "| |ora/ADV"));
        expected.extend(cropped("il/DET| |", &["cane-cane/NOUN"], "| |corre/VERB"));
        assert_eq!(add(&[NAME, ADJECTIVE, NOUN, OTHERS]).expect("sentences"), expected);
        for (sentences, tag) in [
            ([ADJECTIVE, NOUN, OTHERS], "PROPN"),
            ([NAME, ADJECTIVE, OTHERS], "NOUN"),
            ([NAME, NOUN, OTHERS], "ADJ"),
        ] {
            let message = format!("no sentence has a word with the tag {tag} for a compound");
            assert_eq!(add(&sentences), Err(message));
        }
        // The words are there, but not between two others.
        let message = "no sentence has a word with the tag PROPN after a space".to_string();
        let name = "Anna/PROPN|,/PUNCT| |ieri/ADV| |Anna/PROPN";
        assert_eq!(add(&[name, ADJECTIVE, NOUN]), Err(message));
    }

    #[test]
    fn test_ends() {
        let add = |sentences: &[&str]| {
            made(sentences, |added, lines, random| add_ends(added, lines, 4000, random))
        };
        const NAME: &str = "vide/VERB| |Anna/PROPN|,/PUNCT| |ieri/ADV";
        let got = add(&[NAME, "di/ADP| |Bella/ADJ"]).expect("sentences");
        assert!(got.iter().all(|line| line.starts_with("vide/VERB| |")), "{got:?}");
        let ends = |before: &str, tag: &str| -> BTreeSet<&str> {
            let end = format!("/{tag}|./PUNCT");
            let words = got.iter().filter_map(|line| line.strip_prefix(before)?.strip_suffix(&end));
            words.filter(|word| !word.contains('|')).collect()
        };
        assert_eq!(ends("vide/VERB| |", "PROPN"), FOREIGN_NAMES.split(' ').collect());
        let numerals = ends("vide/VERB| |Anna/PROPN| |", "ADJ");
        assert_eq!(numerals.len(), 21);
        assert!(numerals.is_superset(&BTreeSet::from(["I", "IV", "XXI"])));
        let letters = ends("vide/VERB| |Anna/PROPN| |", "NOUN");
        assert_eq!(letters.into_iter().collect::<String>(), "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
        let message = "no sentence has a name after a word in lower case".to_string();
        assert_eq!(add(&["Anna/PROPN| |Bianchi/PROPN"]), Err(message));
    }

    #[test]
    fn test_whole_words() {
        let add = |sentences: &[&str]| {
            made(sentences, |added, lines, random| {
                add_whole_words(added, lines, Upos::NOUN, "carne armi", 200, random)
            })
        };
        let others = [
            "due/NUM| |re/NOUN| |a/ADP",
            "due/NUM| |mari/ADJ| |a/ADP",
            "l'/DET|uomo/NOUN| |a/ADP",
            "il/DET| |cane/NOUN|ci/PRON| |a/ADP",
            "il/DET| |CD-rom/NOUN| |a/ADP",
            "Uomini/NOUN| |a/ADP| |mare/NOUN",
        ];
        let sentences = ["il/DET| |pane/NOUN| |buono/ADJ", "un/DET| |cane/NOUN|./PUNCT"];
        let sentences = [&sentences, &others[..]].concat();
        let words = ["carne/NOUN", "armi/NOUN"];
        let mut expected = cropped("il/DET| |", &words, "| |buono/ADJ");
        expected.extend(cropped("un/DET| |", &words, "|./PUNCT"));
        assert_eq!(add(&sentences).expect("sentences"), expected);
        let message = "no sentence has a word with the tag NOUN after a space".to_string();
        assert_eq!(add(&others), Err(message));
    }

    /// A fifth of the lines have nothing after the new words, and a fifth nothing
    /// before them.
    #[test]
    fn test_crop() {
        let mut random = Random::new(0, "test");
        let lines: Vec<String> = (0..2000)
            .map(|_| {
                let mut line = line("a\tb\tc\td");
                crop(&mut line, 1, 3, &mut random);
                text(&line)
            })
            .collect();
        let shapes: BTreeSet<&str> = lines.iter().map(String::as_str).collect();
        assert_eq!(shapes, BTreeSet::from(["a\tb\tc\td", "a\tb\tc", "b\tc\td", "b\tc"]));
        for is_cut in [|line: &str| !line.starts_with('a'), |line: &str| !line.ends_with('d')] {
            let count = lines.iter().filter(|line| is_cut(line)).count();
            // Five standard deviations.
            assert!((310..=490).contains(&count), "{count}");
        }
    }

    #[test]
    fn test_additions() {
        let add = |copies| {
            made(&SENTENCES, |added, lines, random| {
                added.extend(additions(lines, copies, random)?);
                let verbs: usize = VERBS.iter().map(|verb| verb.weight).sum();
                let words = WHOLE_WORDS.iter().flat_map(|(_, words)| words.split(' ')).count();
                assert_eq!(
                    added.len(),
                    copies * (verbs + 10 + 40 + 10 + 6) + copies.div_ceil(3) * words
                );
                Ok(())
            })
        };
        const SENTENCES: [&str; 6] = [
            "lui/PRON| |guarda/VERB| |la/DET| |gente/NOUN| |per/ADP| |lavorare/VERB",
            "per/ADP| |far/VERB|lo/PRON| |vedere/VERB| |ha/AUX| |fatto/VERB| |facendo/VERB|lo/PRON",
            "voi/PRON| |mangiate/VERB|lo/PRON| |e/CCONJ| |mangiamo/VERB| |12/NUM| |pani/NOUN",
            "vide/VERB| |Anna/PROPN| |ieri/ADV| |sono/AUX| |gialli/ADJ| |ora/ADV",
            "Il/DET| |cane/NOUN| |corre/VERB| |per/ADP| |lui/PRON| |ora/ADV",
            "e/CCONJ| |con/ADP| |loro/PRON| |ora/ADV",
        ];
        let added = add(3).expect("sentences");
        for word in ["carne/NOUN", "Agli/ADP", "Egli/PRON", "diversi/ADJ", "militarmente/ADV"] {
            assert!(added.iter().any(|line| line.split('|').any(|w| w == word)), "{word}");
        }
        assert_eq!(add(0), Ok(BTreeSet::new()));
    }
}
