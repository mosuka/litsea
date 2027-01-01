//! The tags of the Afrikaans treebank (issue #422).
//!
//! UD Afrikaans-AfriBooms was converted from a tag set of its own, in which
//! numbers are symbols, and acronyms, abbreviations and the parts of a word
//! that a hyphen ends are leftovers. They came to UD as `SYM` and `X`. They get
//! the tags here that UD means for them, and foreign words keep `X`. Two of its
//! numbers have a space inside (`3 000`), which cuts all others.

use litsea::Upos;

use super::conllu::{Sentence, Word};

/// Acronyms that are not names: AIDS, HIV, a tax, and those of computers.
const COMMON_ACRONYMS: &[&str] = &["vigs", "miv", "btw", "html", "ikt", "ict"];

/// Gives the words of a sentence their tags. No sentence is left out.
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    let mut words = Vec::with_capacity(sentence.words.len());
    for mut word in sentence.words {
        word.tag = tag(&word);
        cut(word, &mut words);
    }
    Some(Sentence { words, ..sentence })
}

/// Cuts a number at the spaces inside it (`3 000`).
///
/// # Arguments
/// * `word` - The word.
/// * `words` - Where its parts go.
fn cut(word: Word, words: &mut Vec<Word>) {
    if !(word.text.contains(' ') && is_number(&word.text)) {
        words.push(word);
        return;
    }
    let parts: Vec<&str> = word.text.split(' ').collect();
    let last = parts.len() - 1;
    words.extend(parts.into_iter().enumerate().map(|(n, text)| Word {
        text: text.to_string(),
        space_after: n < last || word.space_after,
        ..word.clone()
    }));
}

/// Returns the tag of a word, by what it looks like and by the tag of the
/// treebank's own set.
fn tag(word: &Word) -> Upos {
    let text = &*word.text;
    match (word.tag, &*word.xpos) {
        (Upos::SYM, _) if is_ordinal(text) => Upos::ADJ,
        (Upos::SYM, _) if is_number(text) => Upos::NUM,
        // A part of a word (`winter-`, `-voorwaardes`)
        (Upos::X, "RWD") => Upos::NOUN,
        // An acronym that is spelled (`GCIS`) or read (`Eskom`)
        (Upos::X, "RL" | "RK") => acronym(text),
        // An abbreviation: for example, or a title or a unit
        (Upos::X, "RA") if text == "bv." => Upos::ADV,
        (Upos::X, "RA") => Upos::NOUN,
        // `eie` (own), `belangrikste` (most important)
        (Upos::X, "RO") => Upos::ADJ,
        (tag, _) => tag,
    }
}

/// Returns the tag of an acronym: that of a name, unless it is a common noun or
/// has the ending of the plural (`SETAs`, `GOW's`).
fn acronym(text: &str) -> Upos {
    let stem = text.strip_suffix('s').map(|stem| stem.strip_suffix('\'').unwrap_or(stem));
    let is_plural = stem.is_some_and(|stem| stem.ends_with(char::is_uppercase));
    if is_plural || COMMON_ACRONYMS.contains(&&*text.to_lowercase()) {
        Upos::NOUN
    } else {
        Upos::PROPN
    }
}

/// Whether a word is a number: digits, with marks between and after them (`3,5`,
/// `2004-2006`, `08h00`), and no other letters.
fn is_number(text: &str) -> bool {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    digits.starts_with(|c: char| c.is_ascii_digit())
        && digits.chars().all(|c| c.is_ascii_digit() || ".,:/-–h ".contains(c))
}

/// Whether a word is an ordinal number in digits (`10de`, `30ste`).
fn is_ordinal(text: &str) -> bool {
    let number = text.trim_end_matches(char::is_alphabetic);
    !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
        && matches!(&text[number.len()..], "de" | "ste" | "e")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sentence of words, each with its tag and the one of the treebank's set.
    fn mended(words: &[(&str, Upos, &str)]) -> Vec<(String, Upos, bool)> {
        let words = words.iter().map(|(text, tag, xpos)| Word {
            text: text.to_string(),
            tag: *tag,
            space_after: false,
            lemma: String::new(),
            xpos: xpos.to_string(),
            features: String::new(),
            relation: String::new(),
            line: 1,
        });
        let sentence = Sentence {
            words: words.collect(),
            starts_paragraph: true,
        };
        let sentence = mend(sentence).expect("no sentence is left out");
        assert!(sentence.starts_paragraph);
        sentence
            .words
            .into_iter()
            .map(|word| (word.text, word.tag, word.space_after))
            .collect()
    }

    /// Checks the tag that a word gets.
    fn check_tags(cases: &[(&str, Upos, &str, Upos)]) {
        for (text, tag, xpos, expected) in cases {
            assert_eq!(mended(&[(text, *tag, xpos)]), [(text.to_string(), *expected, false)]);
        }
    }

    #[test]
    fn test_numbers() {
        use Upos::{ADJ, NOUN, NUM, PROPN, SYM};
        check_tags(&[
            ("1998", SYM, "RS", NUM),
            ("000", SYM, "RS", NUM),
            ("3,5", SYM, "RS", NUM),
            ("2004-2006", SYM, "RS", NUM),
            ("+27", SYM, "RS", NUM),
            ("08h00", SYM, "RS", NUM),
            ("10de", SYM, "RS", ADJ),
            ("30ste", SYM, "RS", ADJ),
            // No numbers
            ("10%", SYM, "RS", SYM),
            ("R50", SYM, "RS", SYM),
            ("43(5)", SYM, "RS", SYM),
            ("TM1", SYM, "RS", SYM),
            ("A", SYM, "RS", SYM),
            ("/", SYM, "RS", SYM),
            ("-", SYM, "RS", SYM),
            ("de", SYM, "RS", SYM),
            // Other tags stay.
            ("2010", PROPN, "NEE", PROPN),
            ("36-jarige", NOUN, "NSE", NOUN),
        ]);
    }

    #[test]
    fn test_leftovers() {
        use Upos::{ADJ, ADV, NOUN, PROPN, X};
        check_tags(&[
            ("winter-", X, "RWD", NOUN),
            ("-voorwaardes", X, "RWD", NOUN),
            ("GCIS", X, "RL", PROPN),
            ("Eskom", X, "RK", PROPN),
            ("SETAs", X, "RK", NOUN),
            ("GOW's", X, "RL", NOUN),
            // The last letter of the name, not a plural
            ("OSTS", X, "RL", PROPN),
            ("VIGS", X, "RK", NOUN),
            ("vigs", X, "RK", NOUN),
            ("MIV", X, "RL", NOUN),
            ("bv.", X, "RA", ADV),
            ("nr.", X, "RA", NOUN),
            ("kWh", X, "RA", NOUN),
            ("eie", X, "RO", ADJ),
            // Foreign words, and what has no tag of its own
            ("Save", X, "RV", X),
            ("(e)", X, "RSF", X),
            ("winter-", X, "_", X),
        ]);
    }

    #[test]
    fn test_numbers_with_a_space() {
        let words = mended(&[
            ("3 000", Upos::SYM, "RS"),
            (",", Upos::PUNCT, "ZM"),
            // No number: the space stays.
            ("ten spyte", Upos::ADP, "SVS"),
        ]);
        let expected = [
            ("3", Upos::NUM, true),
            ("000", Upos::NUM, false),
            (",", Upos::PUNCT, false),
            ("ten spyte", Upos::ADP, false),
        ];
        assert_eq!(words, expected.map(|(text, tag, space)| (text.to_string(), tag, space)));
    }
}
