//! One way to cut the words of the Hindi treebanks (issue #539).
//!
//! UD Hindi-PUD cuts some forms in two ways: an abbreviation has its period in
//! some places (`डॉ.`) and not in others (`डॉ|.`), and an amount of money, a
//! range and three periods are one word or several. The words are cut here as
//! most of its places have them, or as UD Hindi-HDTB has them where PUD is
//! undecided. The tags stay.

use litsea::Upos;

use super::conllu::{Sentence, Word};

/// What an abbreviation with several parts is made of: the names of the letters
/// of the Latin alphabet (`जी.डी.पी.`), and the parts of units, eras and titles
/// (`कि.मी.`, `ई.पू.`, `पीएच.डी.`). `scripts/corpus/corpus_hindi.py` knows the
/// same ones.
const PARTS: &[&str] = &[
    "ए",
    "बी",
    "सी",
    "डी",
    "ई",
    "एफ",
    "ऍफ",
    "जी",
    "एच",
    "आई",
    "जे",
    "के",
    "एल",
    "एम",
    "एन",
    "ओ",
    "पी",
    "क्यू",
    "आर",
    "एस",
    "टी",
    "यू",
    "वी",
    "डब्ल्यू",
    "डब्लू",
    "एक्स",
    "वाई",
    "जेड",
    "जैड",
    "कि",
    "मि",
    "सें",
    "से",
    "मी",
    "पू",
    "ग्रा",
    "ली",
    "सं",
    "वि",
    "प्र",
    "उ",
    "म",
    "पीएच",
    "फिल",
    "टेक",
    "कॉम",
    "हे",
    "मै",
    "वा",
    "घं",
    "प्रा",
];

/// The other abbreviations: titles (`डॉ.`), and what stands before or after a
/// number or at the end of a name (`पृ.`, `किमी.`, `लि.`).
const ABBREVIATIONS: &[&str] = &[
    "डॉ",
    "डा",
    "प्रो",
    "पं",
    "मो",
    "कु",
    "सु",
    "श्री",
    "ले",
    "कै",
    "मे",
    "स्व",
    "किमी",
    "सेमी",
    "मिमी",
    "किग्रा",
    "इंक",
    "लि",
    "उदा",
    "मृ",
    "पृ",
    "नं",
    "रु",
    "रू",
    "जन",
    "फा",
    "ज",
];

/// Cuts the words of a sentence in one way. No sentence is left out.
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    let mut words = Vec::with_capacity(sentence.words.len());
    for word in sentence.words {
        cut(word, &mut words);
    }
    Some(Sentence {
        words: join_abbreviations(join_periods(words)),
        ..sentence
    })
}

/// Cuts a word that has several in it: periods after a word (`शब्द...`), an
/// amount (`$1.5`) and a range (`2013-2014`).
///
/// # Arguments
/// * `word` - The word.
/// * `words` - Where its parts go.
fn cut(word: Word, words: &mut Vec<Word>) {
    let text = &*word.text;
    let letters = text.trim_end_matches('.');
    let number = text.trim_start_matches(is_currency);
    let parts: Vec<(&str, Upos)> = if text.len() - letters.len() > 1 && is_letters(letters) {
        vec![(letters, word.tag), (&text[letters.len()..], Upos::PUNCT)]
    } else if number.len() < text.len() && is_number(number) {
        vec![(&text[..text.len() - number.len()], Upos::SYM), (number, Upos::NUM)]
    } else if let Some((from, mark, to)) = range(text) {
        vec![(from, Upos::NUM), (mark, Upos::PUNCT), (to, Upos::NUM)]
    } else {
        words.push(word);
        return;
    };
    let last = parts.len() - 1;
    words.extend(parts.into_iter().enumerate().map(|(n, (text, tag))| Word {
        text: text.to_string(),
        tag,
        space_after: n == last && word.space_after,
        ..word.clone()
    }));
}

/// Joins periods that follow each other without a space (`.|.|.`).
fn join_periods(words: Vec<Word>) -> Vec<Word> {
    let is_periods = |text: &str| text.chars().all(|c| c == '.');
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for word in words {
        match result.last_mut() {
            Some(last) if !last.space_after && is_periods(&last.text) && is_periods(&word.text) => {
                last.text.push_str(&word.text);
                last.space_after = word.space_after;
            }
            _ => result.push(word),
        }
    }
    result
}

/// Joins an abbreviation with its period (`डॉ|.`), and with its other parts
/// (`जी|.|डी|.|पी|.`).
///
/// The last period of a sentence ends it, and stays a word.
fn join_abbreviations(words: Vec<Word>) -> Vec<Word> {
    // The words after the last one with a letter or a digit are marks.
    let end = words.iter().rposition(|word| word.text.contains(char::is_alphanumeric));
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for (index, word) in words.into_iter().enumerate() {
        let last = result.last_mut().filter(|last| !last.space_after);
        match last {
            Some(last) if word.text == "." => {
                // Some are verbs, too, which end a sentence inside a line
                // (`आई`, came).
                let is_verb = matches!(last.tag, Upos::VERB | Upos::AUX);
                let is_abbreviation =
                    has_parts(&last.text) || ABBREVIATIONS.contains(&last.text.as_str());
                if Some(index) < end && !is_verb && is_abbreviation {
                    last.text.push('.');
                    last.space_after = word.space_after;
                } else {
                    result.push(word);
                }
            }
            Some(last)
                if last.text.strip_suffix('.').is_some_and(has_parts)
                    && has_parts(word.text.strip_suffix('.').unwrap_or(&word.text)) =>
            {
                last.text.push_str(&word.text);
                last.space_after = word.space_after;
                // The parts of a name have the tag of a name.
                last.tag = match last.tag {
                    Upos::PROPN => Upos::PROPN,
                    _ => word.tag,
                };
            }
            _ => result.push(word),
        }
    }
    result
}

/// Whether a text is one of [`PARTS`], or several with a period between two.
fn has_parts(text: &str) -> bool {
    text.split('.').all(|part| PARTS.contains(&part))
}

/// Returns the parts of a range (`2013-2014`).
fn range(text: &str) -> Option<(&str, &str, &str)> {
    let at = text.find(['-', '–'])?;
    let mark = text[at..].chars().next()?;
    let (from, to) = (&text[..at], &text[at + mark.len_utf8()..]);
    let is_digits = |text: &str| !text.is_empty() && text.chars().all(is_digit);
    (is_digits(from) && is_digits(to)).then_some((from, &text[at..text.len() - to.len()], to))
}

/// Whether a text is a number, with marks only after its first digit (`1.5`,
/// `25,000`).
fn is_number(text: &str) -> bool {
    text.starts_with(is_digit) && text.chars().all(|c| is_digit(c) || matches!(c, '.' | ','))
}

/// Whether a text has only letters and vowel signs of the Devanagari script,
/// and the joiners that change how they look.
fn is_letters(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|c| {
            matches!(c, '\u{0900}'..='\u{0963}' | '\u{0971}'..='\u{097F}' | '\u{200C}' | '\u{200D}')
        })
}

fn is_digit(c: char) -> bool {
    matches!(c, '0'..='9' | '०'..='९')
}

fn is_currency(c: char) -> bool {
    matches!(c, '$' | '£' | '€' | '₹')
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
    ///   follows (`है/AUX`) have that tag, and the others `X`.
    fn mended(text: &str) -> String {
        let mut rows = String::new();
        for run in text.split(' ') {
            let words: Vec<&str> = run.split('|').collect();
            for (n, word) in words.iter().enumerate() {
                let tagged = word.rsplit_once('/').filter(|(_, tag)| tag.len() > 2);
                let (form, tag) = tagged.unwrap_or((word, "X"));
                let misc = if n + 1 < words.len() { "SpaceAfter=No" } else { "_" };
                let id = rows.lines().count() + 1;
                rows += &format!("{id}\t{form}\t_\t{tag}\t_\t_\t_\t_\t_\t{misc}\n");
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

    /// What the treebanks cut alike stays.
    #[test]
    fn test_words_that_stay() {
        for text in [
            "माता|-|पिता 1.5 12,000 21वीं 10:30",
            "35|% डॉ. सिंह|, ई.पू. में|।",
            "दिल्ली|, भारत|।",
            // One period, which ends an abbreviation and the sentence.
            "सन 1200 ई.",
        ] {
            assert_eq!(mended(text), text);
        }
    }

    #[test]
    fn test_amounts_are_cut() {
        check(&[
            ("कुल $5,000/NUM का", "कुल $/SYM|5,000/NUM का"),
            ("$103.7|, £7 €8 ₹५००", "$/SYM|103.7/NUM|, £/SYM|7/NUM €/SYM|8/NUM ₹/SYM|५००/NUM"),
            // No number after the sign.
            ("$ $|5 $,5 $5क", "$ $|5 $,5 $5क"),
        ]);
    }

    #[test]
    fn test_ranges_are_cut() {
        check(&[
            ("2013-2014|, में", "2013/NUM|-/PUNCT|2014/NUM|, में"),
            ("२००९–१०", "२००९/NUM|–/PUNCT|१०/NUM"),
            ("-5 5- 5-क 1-2-3 क-ख", "-5 5- 5-क 1-2-3 क-ख"),
        ]);
    }

    #[test]
    fn test_periods_are_one_word() {
        check(&[
            ("शब्द.../NOUN फिर", "शब्द/NOUN|.../PUNCT फिर"),
            ("क्\u{200D}ष.. न\u{200C}र...", "क्\u{200D}ष|../PUNCT न\u{200C}र|.../PUNCT"),
            ("वह|./PUNCT|./PUNCT|./PUNCT फिर", "वह|.../PUNCT फिर"),
            ("शब्द../NOUN|./PUNCT फिर", "शब्द/NOUN|.../PUNCT फिर"),
            ("वह|. . फिर", "वह|. . फिर"),
            ("abc... 5...", "abc... 5..."),
        ]);
    }

    #[test]
    fn test_abbreviations_keep_their_period() {
        check(&[
            ("डॉ/NOUN|./PUNCT सिंह", "डॉ./NOUN सिंह"),
            ("जी|.|डी|.|पी|. की", "जी.डी.पी. की"),
            ("बी|.|सी|.|सी|. (|क|)", "बी.सी.सी. (|क|)"),
            ("कि.|मी. दूर", "कि.मी. दूर"),
            ("कि.|मी दूर", "कि.मी दूर"),
            ("पृ|. 5", "पृ. 5"),
            ("डब्ल्यू|.|एच|.|ओ|. ने", "डब्ल्यू.एच.ओ. ने"),
            ("जॉर्ज डब्ल्यू|. बुश", "जॉर्ज डब्ल्यू. बुश"),
            ("जी.|डी.पी. की", "जी.डी.पी. की"),
            // Other words, a title before a name, and with a space.
            ("घर|. वह", "घर|. वह"),
            ("नहीं/PART|. फिर", "नहीं/PART|. फिर"),
            ("कि.घर|. फिर", "कि.घर|. फिर"),
            ("कि.|मील दूर", "कि.|मील दूर"),
            ("डॉ.|सिंह ने", "डॉ.|सिंह ने"),
            ("डॉ.|के. सिंह", "डॉ.|के. सिंह"),
            ("डॉ|.|सिंह ने", "डॉ.|सिंह ने"),
            ("Dr|. सिंह", "Dr|. सिंह"),
            ("डॉ . सिंह", "डॉ . सिंह"),
            ("कि. मी. दूर", "कि. मी. दूर"),
        ]);
    }

    /// A period that ends a sentence is a word: at the end of the line, also
    /// before a closing mark, and after a verb.
    #[test]
    fn test_full_stops_stay() {
        for text in ["कुल 5 किमी|.", "कुल 5 किमी|.|\" )", "वह आई/VERB|. फिर", "वह ले/AUX|. फिर"]
        {
            assert_eq!(mended(text), text);
        }
    }

    /// The tag of an abbreviation of several words is that of a name if one of
    /// them is a name, and that of the last one otherwise.
    #[test]
    fn test_tags_of_parts() {
        check(&[
            ("जी/PROPN|./PUNCT|डी/NOUN|./PUNCT में", "जी.डी./PROPN में"),
            ("जी/NOUN|./PUNCT|डी/PROPN|./PUNCT में", "जी.डी./PROPN में"),
            ("जी/ADJ|./PUNCT|डी/NOUN|./PUNCT में", "जी.डी./NOUN में"),
        ]);
    }
}
