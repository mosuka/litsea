//! Writing some of the integers of a corpus in the other forms that numbers
//! have in the language: with a decimal mark, with a mark before the
//! thousands, as a range and so on.

use litsea::Upos;

use super::random::Random;
use super::{Line, Token};

/// The forms that the integers of a language are written in.
///
/// In a form, `#` stands for the integer and `9` for a new digit. A `-` is a
/// hyphen or an en dash, and another number of as many digits follows it. The
/// mark of a range is a word of its own in most languages, and a bracket in all.
/// A `|` ends a word: `#|:|99` is a time in three words.
#[derive(Debug)]
pub(super) struct Forms {
    /// Those of an integer of up to three digits.
    numbers: &'static [&'static str],
    /// Those of an integer of four digits. It is mostly a year, which has
    /// neither decimals nor a mark before the thousands.
    years: &'static [&'static str],
    /// The tag of the mark of a range, or `None` if a range is one word.
    range: Option<Upos>,
    /// Whether the corpus has a number with a space before the thousands as two
    /// words, of which neither is an integer to change.
    has_split_thousands: bool,
}

/// The forms of Hebrew (issue #442).
///
/// The training data have 120 numbers with a point or a comma inside and more
/// with one after them, at the end of a clause, and 63 ranges. Models trained
/// on them cut up to 4% of such numbers in the Hebrew Wikipedia in two, and 12%
/// of the ranges not into three words. No sentence is added for them: the words
/// of a copied one would no longer be new ones for `KW1` and `KW2` in training.
///
/// The mark of a range is a symbol, as most of those of UD Hebrew-IAHLTwiki.
pub(super) const HEBREW: Forms = Forms {
    numbers: &["#-", "#-", "#,999", "#,999", "#.9"],
    years: &["#-"],
    range: Some(Upos::SYM),
    has_split_thousands: false,
};

/// The forms of Turkish (issue #476), which has the comma and the period the
/// other way round, and the percent sign before the number.
///
/// The train split of UD Turkish-BOUN has six percentages, none of them in
/// brackets, and one number with a decimal comma.
pub(super) const TURKISH: Forms = Forms {
    numbers: &["#-", "#.999", "#,9", "#,99", "%#", "%#,9", "(%#)", "(%#,9)", "#:99", "#.99"],
    years: &["#-", "99.99.#"],
    range: Some(Upos::PUNCT),
    has_split_thousands: false,
};

/// The forms of Italian (issue #446), whose ranges, fractions and times are one
/// word each. The training data have 21 numbers with a decimal comma, and models
/// trained on them cut 5% of those in the Italian Wikipedia in two.
pub(super) const ITALIAN: Forms = Forms {
    numbers: &["#,9", "#,99", "#.999", "#-", "#/99", "#:99"],
    years: &["#-", "#/99"],
    range: None,
    has_split_thousands: false,
};

/// The forms of Polish (issue #464), whose corpus cuts ranges, times and dates at
/// their marks, and a number at the space before its thousands. Models trained on
/// it alone cut dates otherwise in 10% of their places in the Polish Wikipedia.
///
/// The corpus has `1.500` as one word and `12.50`, a time or a section, as three. A
/// model sees three characters after a gap, so before the period it cannot tell the
/// two apart. The second kind is four times as frequent in the corpus. Models
/// trained with more numbers of the first kind left a third of the second whole, so
/// no form has a period before the thousands.
pub(super) const POLISH: Forms = Forms {
    numbers: &[
        "#,9",
        "#,9",
        "#,99",
        "#,99",
        "#| |999",
        "#| |000",
        "#|\u{00A0}|999",
        "#|\u{00A0}|000",
        "#-",
        "#-",
        "#-",
        "#|:|99",
        "#|:|99",
    ],
    // A month is often written with two digits: `03`, `12`.
    years: &[
        "#-",
        "#-",
        "9|.|9|.|#",
        "99|.|99|.|#",
        "9|.|09|.|#",
        "9|.|19|.|#",
        "99|.|09|.|#",
        "99|.|19|.|#",
    ],
    range: Some(Upos::PUNCT),
    has_split_thousands: true,
};

/// Writes integers of a line in other forms.
///
/// # Arguments
/// * `line` - The line.
/// * `forms` - The forms of the language.
/// * `share` - The share of the integers to change.
/// * `random` - Chooses the integers, the forms and the new digits.
pub(super) fn vary<'a>(
    line: &[Token<'a>],
    forms: &Forms,
    share: f64,
    random: &mut Random,
) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        let is_part = forms.has_split_thousands && is_part_of_number(line, index);
        if !can_change(line, index) || is_part || !random.chance(share) {
            result.push(token.clone());
            continue;
        }
        let form = match if token.word.len() == 4 { forms.years } else { forms.numbers } {
            [only] => only,
            several => random.choice(several),
        };
        write(form, token, forms.range, random, &mut result);
    }
    result
}

/// Writes an integer in a form of [`Forms`] to the end of `result`.
fn write<'a>(
    form: &str,
    integer: &Token<'a>,
    range: Option<Upos>,
    random: &mut Random,
    result: &mut Line<'a>,
) {
    let number = &*integer.word;
    let mark = |mark: &'static str, tag| Token::new(mark, integer.tag.map(|_| tag));
    // A word of a form with `|`: a part of the number, a mark or a space.
    let part = |word: String| {
        let tag = match word.chars().next() {
            Some(c) if c.is_ascii_digit() => integer.tag,
            Some(c) if c.is_whitespace() => None,
            _ => integer.tag.map(|_| Upos::PUNCT),
        };
        Token::new(word, tag)
    };
    let mut word = String::new();
    for c in form.chars() {
        match c {
            '#' => word.push_str(number),
            '9' => word.push_str(&digits(1, random)),
            '-' => {
                // `1948–1954`, but any two numbers of fewer digits.
                let end = match number.len() {
                    4 => format!("{}{}", &number[..2], digits(2, random)),
                    len => digits(len, random),
                };
                if let Some(range) = range {
                    result.push(Token::new(std::mem::replace(&mut word, end), integer.tag));
                    result.push(mark(random.choice(&["-", "–"]), range));
                } else {
                    word.push_str(random.choice(&["-", "–"]));
                    word.push_str(&end);
                }
            }
            '|' => result.push(part(std::mem::take(&mut word))),
            '(' => result.push(mark("(", Upos::PUNCT)),
            ')' => {
                result.push(Token::new(std::mem::take(&mut word), integer.tag));
                result.push(mark(")", Upos::PUNCT));
            }
            _ => word.push(c),
        }
    }
    if !word.is_empty() {
        result.push(Token::new(word, integer.tag));
    }
}

/// Whether a space and another number stand before or after a word: `12 500`.
fn is_part_of_number(line: &[Token<'_>], index: usize) -> bool {
    let is_digit = |c: char| c.is_ascii_digit();
    let is_before = matches!(&line[..index], [.., number, space]
        if space.is_whitespace() && number.word.ends_with(is_digit));
    let is_after = matches!(&line[index + 1..], [space, number, ..]
        if space.is_whitespace() && number.word.starts_with(is_digit));
    is_before || is_after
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
    fn shapes(sentence: &str, forms: &Forms, share: f64) -> BTreeSet<String> {
        let tabs = sentence.replace('|', "\t");
        let line = line(&tabs);
        // The sentence up to its number, and the number.
        let start = sentence.find(|c: char| c.is_ascii_digit()).unwrap();
        let rest = &sentence[start..];
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let kept = start + if end == 4 { 0 } else { end };
        (0..60)
            .map(|seed| {
                let new = text(&vary(&line, forms, share, &mut Random::new(seed, "test")));
                let new = new.replace('\t', "|");
                let (old, new) = new.split_at(kept.min(new.len()));
                let new = new.chars().map(|c| if c.is_ascii_digit() { '9' } else { c });
                old.chars().chain(new).collect()
            })
            .collect()
    }

    /// Checks the ends that the sentences can get, from their number on. One
    /// without any stays as it is.
    fn check(forms: &Forms, cases: &[(&str, Vec<&str>)]) {
        let mut failures = Vec::new();
        for (sentence, expected) in cases {
            let same = shapes(sentence, forms, 0.0);
            if same.len() != 1 {
                failures.push(format!("{sentence}: changed with a share of 0"));
            }
            let start = sentence.find(|c: char| c.is_ascii_digit()).unwrap();
            let mut expected: BTreeSet<String> =
                expected.iter().map(|end| format!("{}{end}", &sentence[..start])).collect();
            if expected.is_empty() {
                expected = same;
            }
            let got = shapes(sentence, forms, 1.0);
            if got != expected {
                failures.push(format!("{sentence}: {got:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_vary() {
        let cases = [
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
        ];
        check(&HEBREW, &cases);
    }

    /// Turkish has a word before the number in some forms.
    #[test]
    fn test_vary_turkish() {
        for (number, expected) in [
            (
                "7/NUM",
                vec![
                    "9/NUM -/PUNCT 9/NUM",
                    "9/NUM –/PUNCT 9/NUM",
                    "9.999/NUM",
                    "9,9/NUM",
                    "9,99/NUM",
                    "%9/NUM",
                    "%9,9/NUM",
                    "(/PUNCT %9/NUM )/PUNCT",
                    "(/PUNCT %9,9/NUM )/PUNCT",
                    "9:99/NUM",
                    "9.99/NUM",
                ],
            ),
            (
                "1948/NUM",
                vec!["9999/NUM -/PUNCT 9999/NUM", "9999/NUM –/PUNCT 9999/NUM", "99.99.9999/NUM"],
            ),
        ] {
            let line = line(number);
            let shapes: BTreeSet<String> = (0..200)
                .map(|seed| {
                    let new = text(&vary(&line, &TURKISH, 1.0, &mut Random::new(seed, "test")));
                    new.replace('\t', " ").replace(|c: char| c.is_ascii_digit(), "9")
                })
                .collect();
            assert_eq!(shapes, expected.into_iter().map(str::to_string).collect());
        }
    }

    /// Each form of Italian is one word.
    #[test]
    fn test_vary_italian() {
        for (number, expected) in [
            ("7/NUM", vec!["9,9", "9,99", "9.999", "9-9", "9–9", "9/99", "9:99"]),
            (
                "150/NUM",
                vec!["999,9", "999,99", "999.999", "999-999", "999–999", "999/99", "999:99"],
            ),
            ("1948/NUM", vec!["9999-9999", "9999–9999", "9999/99"]),
        ] {
            let line = line(number);
            let shapes: BTreeSet<String> = (0..200)
                .map(|seed| {
                    let new = text(&vary(&line, &ITALIAN, 1.0, &mut Random::new(seed, "test")));
                    new.replace(|c: char| c.is_ascii_digit(), "9")
                })
                .collect();
            assert_eq!(shapes, expected.into_iter().map(|form| format!("{form}/NUM")).collect());
        }
    }

    /// Polish has times, dates and numbers with a space in several words. A number
    /// that has one already stays as it is.
    #[test]
    fn test_vary_polish() {
        let cases = [
            (
                "12/NUM| |osób/NOUN",
                vec![
                    "12,9/NUM| |osób/NOUN",
                    "12,99/NUM| |osób/NOUN",
                    "12/NUM| |999/NUM| |osób/NOUN",
                    "12/NUM|\u{00A0}|999/NUM| |osób/NOUN",
                    "12/NUM|-/PUNCT|99/NUM| |osób/NOUN",
                    "12/NUM|–/PUNCT|99/NUM| |osób/NOUN",
                    "12/NUM|:/PUNCT|99/NUM| |osób/NOUN",
                ],
            ),
            (
                "1998| |był",
                vec![
                    "9999|-|9999| |był",
                    "9999|–|9999| |był",
                    "9|.|9|.|9999| |był",
                    "9|.|99|.|9999| |był",
                    "99|.|99|.|9999| |był",
                ],
            ),
            ("12| |500| |osób", vec![]),
            ("12|\u{00A0}|500", vec![]),
        ];
        check(&POLISH, &cases);
        // Every second one of the numbers with a thousand ends with three zeros.
        let line = line("12");
        let ends: Vec<String> = (0..600)
            .map(|seed| text(&vary(&line, &POLISH, 1.0, &mut Random::new(seed, "test"))))
            .filter(|number| number.chars().filter(char::is_ascii_digit).count() == 5)
            .collect();
        let zeros = ends.iter().filter(|number| number.ends_with("000")).count();
        assert!((ends.len() * 2 / 5..ends.len() * 3 / 5).contains(&zeros), "{zeros}: {ends:?}");
        // Days and months of one digit and of two, and `0` or `1` before the second one
        // of a month.
        let line = self::line("1998");
        let mut dates = [0; 7];
        for seed in 0..600 {
            let date = text(&vary(&line, &POLISH, 1.0, &mut Random::new(seed, "test")));
            let [day, month, _] = date.split("\t.\t").collect::<Vec<_>>()[..] else {
                continue;
            };
            dates[match (day.len(), month.len(), &month[..1]) {
                (1, 1, _) => 0,
                (1, _, "0") => 1,
                (1, _, "1") => 2,
                (2, _, "0") => 3,
                (2, _, "1") => 4,
                (2, 2, _) => 5,
                _ => 6,
            }] += 1;
        }
        // One of ten has any other digit there, and as many of the days are left.
        assert!(dates[..5].iter().all(|&count| count > 40), "{dates:?}");
        assert!(dates[5] > 30 && dates[6] == 0, "{dates:?}");
    }

    /// The other languages write a number next to another one in a new form.
    #[test]
    fn test_a_number_after_a_number() {
        for forms in [&HEBREW, &TURKISH, &ITALIAN] {
            let line = line("12\t \t500");
            let new = text(&vary(&line, forms, 1.0, &mut Random::new(0, "test")));
            assert!(!new.starts_with("12\t ") && !new.ends_with("\t500"), "{new}");
        }
    }

    #[test]
    fn test_the_century_of_a_range_stays() {
        let years = line("1948");
        for seed in 0..20 {
            let range = vary(&years, &HEBREW, 1.0, &mut Random::new(seed, "test"));
            assert_eq!(range[0].word, "1948");
            assert!(range[2].word.len() == 4 && range[2].word.starts_with("19"), "{range:?}");
        }
    }

    #[test]
    fn test_vary_a_share() {
        let sentence = vec!["20"; 2000].join("\t \t");
        let line = line(&sentence);
        let words = |seed| -> Vec<String> {
            let new = vary(&line, &HEBREW, 0.25, &mut Random::new(seed, "test"));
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
