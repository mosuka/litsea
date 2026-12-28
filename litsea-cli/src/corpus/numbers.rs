//! Writing some of the integers of a corpus with a decimal point, with a comma
//! before the thousands or as a range.

use litsea::Upos;

use super::random::Random;
use super::{Line, Token};

/// Writes integers of a line as `7.3`, `7,315` or `7–9` instead of `7`
/// (issue #442).
///
/// The training data of Hebrew have 120 numbers with a point or a comma inside
/// and more with one after them, at the end of a clause, and 63 ranges. Models
/// trained on them cut up to 4% of such numbers in the Hebrew Wikipedia in two,
/// and 12% of the ranges not into three words. No sentence is added for them:
/// the words of a copied one would no longer be new ones for `KW1` and `KW2` in
/// training.
///
/// A range is three words, and its mark a symbol, as in most of those of UD
/// Hebrew-IAHLTwiki.
///
/// # Arguments
/// * `line` - The line.
/// * `share` - The share of the integers to change.
/// * `random` - Chooses the integers, the forms and the new digits.
pub(super) fn vary<'a>(line: &[Token<'a>], share: f64, random: &mut Random) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        if !can_change(line, index) || !random.chance(share) {
            result.push(token.clone());
            continue;
        }
        let number = &*token.word;
        // A number of four digits is mostly a year, which has neither a point
        // nor a comma.
        let form = if number.len() == 4 { 0 } else { random.below(5) };
        match form {
            0 | 1 => {
                // `1948–1954`, but any two numbers of fewer digits.
                let end = match number.len() {
                    4 => format!("{}{}", &number[..2], digits(2, random)),
                    len => digits(len, random),
                };
                let mark = *random.choice(&["-", "–"]);
                result.push(token.clone());
                result.push(Token::new(mark, token.tag.map(|_| Upos::SYM)));
                result.push(Token::new(end, token.tag));
            }
            2 | 3 => {
                let word = format!("{number},{}", digits(3, random));
                result.push(Token::new(word, token.tag));
            }
            _ => {
                let word = format!("{number}.{}", digits(1, random));
                result.push(Token::new(word, token.tag));
            }
        }
    }
    result
}

/// Returns a string of random digits.
fn digits(count: usize, random: &mut Random) -> String {
    (0..count).map(|_| char::from(b"0123456789"[random.below(10)])).collect()
}

/// Whether a word is an integer of up to four digits that stands alone or
/// after a prefix with a hyphen (`ב-20`). One in a range, a time or a date is
/// not, and neither is one before a mark.
fn can_change(line: &[Token<'_>], index: usize) -> bool {
    let word = &*line[index].word;
    let is_integer = (1..=4).contains(&word.len())
        && word.bytes().all(|b| b.is_ascii_digit())
        && !word.starts_with('0');
    let starts = match &line[..index] {
        [] => true,
        [.., before, mark] if matches!(&*mark.word, "-" | "\u{05BE}") => {
            !before.word.ends_with(|c: char| c.is_ascii_digit())
        }
        [.., before] => before.is_whitespace(),
    };
    is_integer && starts && line.get(index + 1).is_none_or(Token::is_whitespace)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::corpus::testing::{line, text};

    /// The texts that the seeds give, with a `9` for every digit that is new.
    fn shapes(sentence: &str, share: f64) -> BTreeSet<String> {
        let tabs = sentence.replace('|', "\t");
        let line = line(&tabs);
        // The sentence up to its number, and the number.
        let start = sentence.find(|c: char| c.is_ascii_digit()).unwrap();
        let rest = &sentence[start..];
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let kept = start + if end == 4 { 0 } else { end };
        (0..60)
            .map(|seed| {
                let new = text(&vary(&line, share, &mut Random::new(seed, "test")));
                let new = new.replace('\t', "|");
                let (old, new) = new.split_at(kept.min(new.len()));
                let new = new.chars().map(|c| if c.is_ascii_digit() { '9' } else { c });
                old.chars().chain(new).collect()
            })
            .collect()
    }

    #[test]
    fn test_vary() {
        let mut failures = Vec::new();
        for (sentence, expected) in [
            ("20| |איש", vec!["20,999| |איש", "20.9| |איש", "20|-|99| |איש", "20|–|99| |איש"]),
            ("עלה| |ל|-|500", vec!["500,999", "500.9", "500|-|999", "500|–|999"]),
            (
                "ב|־|7| |ימים",
                vec!["7,999| |ימים", "7.9| |ימים", "7|-|9| |ימים", "7|–|9| |ימים"],
            ),
            (
                "7/NUM| |איש/NOUN",
                vec![
                    "7,999/NUM| |איש/NOUN",
                    "7.9/NUM| |איש/NOUN",
                    "7/NUM|-/SYM|9/NUM| |איש/NOUN",
                    "7/NUM|–/SYM|9/NUM| |איש/NOUN",
                ],
            ),
            // A year is only written as a range.
            ("1948| |עד", vec!["9999|-|9999| |עד", "9999|–|9999| |עד"]),
            // Not an integer of up to four digits, or not alone.
            ("12345| |איש", vec![]),
            ("07| |איש", vec![]),
            ("7.3| |איש", vec![]),
            ("8:30| |בבוקר", vec![]),
            ("20א| |איש", vec![]),
            // A range, a mark after it and a letter before it.
            ("10|-|20| |איש", vec![]),
            ("20|%| |איש", vec![]),
            ("עלה| |20|.", vec![]),
            ("ב|20| |איש", vec![]),
        ] {
            let same = shapes(sentence, 0.0);
            if same.len() != 1 {
                failures.push(format!("{sentence}: changed with a share of 0"));
            }
            let start = sentence.find(|c: char| c.is_ascii_digit()).unwrap();
            let mut expected: BTreeSet<String> =
                expected.iter().map(|end| format!("{}{end}", &sentence[..start])).collect();
            if expected.is_empty() {
                expected = same;
            }
            let got = shapes(sentence, 1.0);
            if got != expected {
                failures.push(format!("{sentence}: {got:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_the_century_of_a_range_stays() {
        let years = line("1948");
        for seed in 0..20 {
            let range = vary(&years, 1.0, &mut Random::new(seed, "test"));
            assert_eq!(range[0].word, "1948");
            assert!(range[2].word.len() == 4 && range[2].word.starts_with("19"), "{range:?}");
        }
    }

    #[test]
    fn test_vary_a_share() {
        let sentence = vec!["20"; 2000].join("\t \t");
        let line = line(&sentence);
        let words = |seed| -> Vec<String> {
            let new = vary(&line, 0.25, &mut Random::new(seed, "test"));
            new.iter().filter(|t| !t.is_space()).map(|t| t.word.to_string()).collect()
        };
        let new = words(0);
        let count = |mark: &str| new.iter().filter(|word| word.contains(mark)).count();
        // 500 of the 2,000 integers, a tenth or two for each form. Five
        // standard deviations.
        for (mark, range) in [("-", 52..=148), ("–", 52..=148), (",", 135..=265), (".", 52..=148)]
        {
            assert!(range.contains(&count(mark)), "{mark}: {}", count(mark));
        }
        // Every digit is used, and another seed gives other numbers.
        let digits: String = new.iter().filter_map(|word| word.strip_prefix("20,")).collect();
        assert!(('0'..='9').all(|digit| digits.contains(digit)), "{digits}");
        assert_ne!(new, words(1));
    }
}
