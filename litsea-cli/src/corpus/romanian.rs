//! One way to cut the words of the Romanian treebanks (issue #466).
//!
//! UD Romanian-RRT and UD Romanian-SiMoNERo cut Romanian alike where it matters
//! most: a pronoun, an auxiliary or an article that a hyphen joins to another
//! word is a word of its own (`s-|a`, `într-|o`, `să|-l`). They differ in small
//! things, and so do the splits of RRT: the number of an EU act is one word in
//! its train split (`275/2004`) and three in its test split. What most of the
//! places have decides here.
//!
//! SiMoNERo was made from the text of PDF files, and some of its sentences have
//! what was left of a layout. They are mended or left out.

use litsea::Upos;

use super::conllu::{Sentence, Word};

/// Greek letters that UD Romanian-SiMoNERo has as names (`&b.beta;-celulare`).
const GREEK: [(&str, &str); 5] = [
    ("&b.alpha;", "α"),
    ("&b.beta;", "β"),
    ("&b.chi;", "χ"),
    ("&b.delta;", "δ"),
    ("&b.mu;", "μ"),
];

/// The first parts of compounds that UD Romanian-RRT cuts off some of its
/// words. Most of its compounds are one word (`social-democrat`).
const FIRST_PARTS: [&str; 7] = ["austro-", "auto-", "ex-", "non-", "pre-", "prim-", "super-"];

/// Cuts the words of a sentence in one way.
///
/// # Returns
/// The sentence, or `None` for one that is not written as text is: with a mark
/// that stands for another one (`8_10%`), or with the numbers of references,
/// which were raised in the source and look like a decimal (`ficat6,7`).
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    let mut words = sentence.words;
    for word in &mut words {
        for (name, letter) in GREEK {
            word.text = word.text.replace(name, letter);
        }
    }
    if words.iter().any(is_broken) || has_references(&words) {
        return None;
    }
    cut_number_of_paragraph(&mut words);
    cut_de_a(&mut words);
    move_hyphens(&mut words);
    Some(Sentence {
        words: join(words),
        ..sentence
    })
}

/// Whether a word has a mark that stands for another one.
fn is_broken(word: &Word) -> bool {
    ["_", "&sup", "&frac"].iter().any(|mark| word.text.contains(mark))
}

/// Whether two numbers have a comma between them that is a word of its own,
/// and no space after it.
fn has_references(words: &[Word]) -> bool {
    words.windows(3).any(|three| {
        let [first, comma, second] = three else {
            return false;
        };
        comma.text == ","
            && first.text.ends_with(is_digit)
            && second.text.starts_with(is_digit)
            && !comma.space_after
    })
}

/// Cuts the period off the number that a sentence starts with (`2.1|. Textul`).
fn cut_number_of_paragraph(words: &mut Vec<Word>) {
    let Some(first) = words.first_mut() else {
        return;
    };
    let Some(number) = first.text.strip_suffix('.').filter(|text| is_number(text)) else {
        return;
    };
    let number = number.to_string();
    let period = Word {
        text: ".".to_string(),
        tag: Upos::PUNCT,
        ..first.clone()
    };
    first.text = number;
    first.space_after = false;
    words.insert(1, period);
}

/// Cuts `de-a` in two (`de-|a lungul`), as most of its places have it.
fn cut_de_a(words: &mut Vec<Word>) {
    let mut index = 0;
    while index < words.len() {
        if words[index].text.eq_ignore_ascii_case("de-a") {
            let mut first = words[index].clone();
            let a = first.text.split_off("de-".len());
            first.space_after = false;
            words[index].text = a;
            words.insert(index, first);
        }
        index += 1;
    }
}

/// Moves the hyphen between a verb and its pronoun to the pronoun
/// (`bazându|-se`), where UD Romanian-RRT has it.
fn move_hyphens(words: &mut [Word]) {
    for index in 1..words.len() {
        let (before, after) = words.split_at_mut(index);
        let (verb, pronoun) = (&mut before[index - 1], &mut after[0]);
        if verb.tag == Upos::VERB
            && pronoun.tag == Upos::PRON
            && !verb.space_after
            && verb.text.ends_with('-')
        {
            verb.text.pop();
            pronoun.text.insert(0, '-');
        }
    }
}

/// Joins the parts of numbers and of compounds.
fn join(words: Vec<Word>) -> Vec<Word> {
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    let mut words = words.into_iter().peekable();
    while let Some(word) = words.next() {
        let last = result.last_mut().filter(|last| !last.space_after);
        match last {
            Some(last) if belongs_to_number(&word, &last.text, words.peek()) => {
                last.text.push_str(&word.text);
                last.space_after = word.space_after;
            }
            Some(last) if is_compound(&last.text, &word.text) => {
                last.text.push_str(&word.text);
                last.tag = word.tag;
                last.space_after = word.space_after;
            }
            _ => result.push(word),
        }
    }
    result
}

/// Whether a word goes on with the number before it: that of a percentage
/// (`35%`), of a range (`20-40%`), of a fraction or of an act (`275/2004`,
/// `70/524/CEE`).
///
/// # Arguments
/// * `word` - The word, without a space before it.
/// * `number` - The word before it, with what was joined to it.
/// * `next` - The word after it.
fn belongs_to_number(word: &Word, number: &str, next: Option<&Word>) -> bool {
    // What can follow a mark: another number, or the letters of an act after a
    // slash.
    let is_part = |mark: &str, word: &str| {
        is_number(word) || (mark == "/" && word.starts_with(char::is_uppercase))
    };
    if let Some(parts) = number.strip_suffix(is_mark) {
        return parts.split(is_mark).all(is_number) && is_part(&number[parts.len()..], &word.text);
    }
    if !number.split(is_mark).all(is_number) {
        return false;
    }
    match &*word.text {
        "%" => true,
        mark @ ("/" | "-" | "–") => next.is_some_and(|next| is_part(mark, &next.text)),
        _ => false,
    }
}

/// Whether two words without a space between them are one compound.
fn is_compound(first: &str, second: &str) -> bool {
    let first = first.to_lowercase();
    second.starts_with(char::is_alphabetic)
        && (FIRST_PARTS.contains(&&*first) || (first == "e-" && second.starts_with("mail")))
}

/// Whether a text is a number, with marks only between its digits (`1.250,5`).
fn is_number(text: &str) -> bool {
    text.split(['.', ','])
        .all(|part| !part.is_empty() && part.chars().all(is_digit))
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Whether a character joins the parts of a number (`20-40`, `275/2004`).
fn is_mark(c: char) -> bool {
    matches!(c, '/' | '-' | '–')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::conllu::sentences;

    /// The words of a sentence after [`mend`], with `|` between two that no
    /// space separates.
    ///
    /// # Arguments
    /// * `text` - The words of the treebank in the same form. Those that a tag
    ///   follows (`dându-/VERB`) have that tag, and the others `X`.
    fn mended(text: &str) -> Option<String> {
        let words: Vec<(&str, bool)> = text
            .split(' ')
            .flat_map(|run| {
                let words: Vec<&str> = run.split('|').collect();
                let last = words.len() - 1;
                words.into_iter().enumerate().map(move |(n, word)| (word, n == last))
            })
            .collect();
        let rows: String = words
            .iter()
            .enumerate()
            .map(|(n, (word, space_after))| {
                let tagged = word.rsplit_once('/').filter(|(_, tag)| tag.len() > 2);
                let (form, tag) = tagged.unwrap_or((word, "X"));
                let misc = if *space_after { "_" } else { "SpaceAfter=No" };
                format!("{}\t{form}\t_\t{tag}\t_\t_\t_\t_\t_\t{misc}\n", n + 1)
            })
            .collect();
        let words = mend(sentences(&rows).expect("CoNLL-U").remove(0))?.words;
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
        Some(result)
    }

    /// Checks what sentences become.
    fn check(cases: &[(&str, &str)]) {
        let mut failures = Vec::new();
        for (text, expected) in cases {
            let got = mended(text);
            if got.as_deref() != Some(*expected) {
                failures.push(format!("{text}: {got:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// What the treebanks cut alike stays: `s-a`, `într-un`, `site-ul`.
    #[test]
    fn test_words_that_stay() {
        for text in [
            "s-/PRON|a/AUX dus într-/ADP|un oraș|.",
            "să/PART|-l/PRON site/NOUN|-ul/DET",
            "secolul al XIX|-lea",
            "social-democrat",
        ] {
            assert_eq!(mended(text).as_deref(), Some(text));
        }
    }

    #[test]
    fn test_numbers_are_joined() {
        check(&[
            ("cu 35/NUM|%/SYM mai", "cu 35%/NUM mai"),
            ("3,5|% și 1.250,5|%|.", "3,5% și 1.250,5%|."),
            ("35 % și alt|%", "35 % și alt|%"),
            ("20|-|40|% din", "20-40% din"),
            ("1990|–|2000", "1990–2000"),
            ("nr. 275|/|2004 și", "nr. 275/2004 și"),
            ("Directiva 70|/|524|/|CEE|,", "Directiva 70/524/CEE|,"),
            ("Directiva 96|/|29|/|Euratom", "Directiva 96/29/Euratom"),
            ("10-20|/|30", "10-20/30"),
            // A mark after a number that no number follows, and one before it.
            ("2|/|zi", "2|/|zi"),
            ("5|-|6|-|a", "5-6|-|a"),
            ("și|/|70", "și|/|70"),
            ("km/|70", "km/|70"),
            ("4|)|5", "4|)|5"),
            ("20|-", "20|-"),
            ("20-|lea 1990-|2000", "20-|lea 1990-2000"),
            // Letters after another mark than a slash are not those of an act.
            ("1990|–|Italia 5|-|HT", "1990|–|Italia 5|-|HT"),
            // Not a number.
            ("cu 1.|/|2", "cu 1.|/|2"),
            ("a1|%", "a1|%"),
        ]);
    }

    #[test]
    fn test_compounds_are_joined() {
        check(&[
            ("un prim-/NUM|ministru/NOUN|.", "un prim-ministru/NOUN|."),
            ("Austro-|Ungar", "Austro-Ungar"),
            ("auto-|apărări ex-|post non-|texte", "auto-apărări ex-post non-texte"),
            ("pre-|alegerilor super-|răcit", "pre-alegerilor super-răcit"),
            ("prin e-|mail e-|mailul", "prin e-mail e-mailul"),
            // `e-` is a verb as well (it is covered).
            ("e-|acoperit", "e-|acoperit"),
            ("prim- și", "prim- și"),
            // A mark is no second part.
            ("pre-|/|post-operator", "pre-|/|post-operator"),
            ("non-|\"|text|\"", "non-|\"|text|\""),
        ]);
    }

    #[test]
    fn test_hyphens_go_to_the_pronoun() {
        check(&[
            ("bazându-/VERB|se/PRON pe", "bazându/VERB|-se/PRON pe"),
            // Another word before or after the hyphen.
            ("s-/PRON|o/PRON", "s-/PRON|o/PRON"),
            ("lua-/VERB|voi/AUX", "lua-/VERB|voi/AUX"),
            ("dând/VERB|se/PRON", "dând/VERB|se/PRON"),
            ("inhibând-/VERB se/PRON", "inhibând-/VERB se/PRON"),
        ]);
    }

    #[test]
    fn test_de_a_is_cut() {
        check(&[
            ("de-a/ADP lungul", "de-/ADP|a/ADP lungul"),
            ("De-a/ADP|, de-a/ADP|.", "De-/ADP|a/ADP|, de-/ADP|a/ADP|."),
            ("de-/ADP|a/DET doua de-al", "de-/ADP|a/DET doua de-al"),
        ]);
    }

    #[test]
    fn test_period_of_a_paragraph_is_cut() {
        check(&[
            ("4. Textul", "4|./PUNCT Textul"),
            ("2.1.|Textul", "2.1|./PUNCT|Textul"),
            ("Articolul 4. Textul", "Articolul 4. Textul"),
            ("A. Textul", "A. Textul"),
        ]);
    }

    #[test]
    fn test_greek_letters() {
        check(&[
            ("&b.alpha; &b.beta;-celulare &b.chi;2", "α β-celulare χ2"),
            ("&b.delta; 5 &b.mu;g", "δ 5 μg"),
            ("R&D &", "R&D &"),
        ]);
    }

    #[test]
    fn test_sentences_that_are_left_out() {
        for text in ["8_10% din", "5 cm&sup2;", "&frac12; oră", "în ficat6|,|7", "vezi1|,|2|,|3 și"]
        {
            assert_eq!(mended(text), None, "{text}");
        }
        for text in ["6,7 kg", "în 2006|, 2007", "a|,|b", "6|,|b", "b|,|6"] {
            assert_eq!(mended(text).as_deref(), Some(text));
        }
    }
}
