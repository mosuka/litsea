//! Mending sentences that a treebank does not have as its source had them, or
//! cuts in two ways.

use litsea::Upos;

use super::random::Random;
use super::{Line, SPACE, Token, abbreviations};

/// Mends a line, or returns `None` for one to leave out. The random numbers are
/// for what the treebank has left out.
pub(super) type Mend = for<'a> fn(Line<'a>, &mut Random) -> Option<Line<'a>>;

const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// Words before the number of a day or a century: `am 3. Oktober`.
const BEFORE_ORDINAL: [&str; 14] = [
    "am", "Am", "vom", "zum", "im", "Im", "dem", "den", "des", "der", "das", "die", "ab", "bis",
];

/// Words next to the hyphen that stands for a part of a compound:
/// `Wohn- und Esszimmer`, `Eltern oder -teile`.
const NEXT_TO_HANGING_HYPHEN: [&str; 8] =
    ["und", "oder", "bis", "als", "wie", "sowie", "bzw.", "beziehungsweise"];

/// Words that a compound does not start or end with, so that the hyphen next
/// to them is a dash: `Sie wurde - mit Ausnahmen - alle zwei Jahre gewählt`.
const NEXT_TO_DASH: [&str; 21] = [
    "aber", "alle", "das", "der", "die", "ein", "eine", "er", "es", "hat", "im", "ist", "mit",
    "sie", "sind", "um", "war", "waren", "wird", "wurde", "wurden",
];

/// Mends a line of German (issue #439).
///
/// The text of UD German-GSD is not that of its source: compounds have
/// spaces around their hyphens (`Paul - Löbe - Haus`), and so do slashes; a
/// few abbreviations are cut from their periods; and a sentence often ends
/// after an ordinal or an abbreviation (`am 3.`), with the rest of it as
/// another one (`Oktober 1990 ...`). The spaces are closed and the periods put
/// back.
///
/// The halves of sentences are left out, and so are whole sentences that end
/// with an abbreviation of the table (`Friedrich II.`, `usw.`). The treebank
/// cuts the period off there, which teaches a model to do so inside a sentence
/// too.
///
/// A dash with spaces looks like such a hyphen, and only some are told from
/// one ([`NEXT_TO_DASH`]). The treebank writes nearly all of its dashes as
/// `--`.
pub(super) fn german<'a>(line: Line<'a>, _: &mut Random) -> Option<Line<'a>> {
    if is_half(&line) || ends_with_abbreviation(&line) {
        return None;
    }
    let mut line = join_periods(line);
    write_hyphens(&mut line);
    Some(close_spaces(&line))
}

/// Whether a line is one half of a sentence that was cut in two.
fn is_half(line: &Line<'_>) -> bool {
    let word = |index: usize| line.get(index).map_or("", |token| &*token.word);
    // `Oktober 1990 ...`, but not `August Macke ...`.
    if MONTHS.contains(&word(0)) && word(2).starts_with(|c: char| c.is_ascii_digit()) {
        return true;
    }
    if matches!(word(0), "Jahrhundert" | "Jahrhunderts") {
        return true;
    }
    // `... am 3.`
    let [.., before, space, last, period] = &line[..] else {
        return false;
    };
    let is_day = last.word.len() <= 2 && last.word.bytes().all(|b| b.is_ascii_digit());
    period.word == "." && space.is_whitespace() && is_day && BEFORE_ORDINAL.contains(&&*before.word)
}

/// Whether the last two words of a line are an abbreviation and its period.
fn ends_with_abbreviation(line: &Line<'_>) -> bool {
    matches!(&line[..], [.., last, period] if period.word == "." && is_abbreviation(last))
}

/// Whether a word is an abbreviation without its period. A capital letter alone
/// is none: `Vitamin C.`
fn is_abbreviation(token: &Token<'_>) -> bool {
    let word = &*token.word;
    let is_letter = word.len() == 1 && word.starts_with(char::is_uppercase);
    let is_number = word.starts_with(|c: char| c.is_ascii_digit());
    !is_letter && !is_number && abbreviations::has_stem(abbreviations::GERMAN, word)
}

/// Puts the period of an abbreviation in the middle of a line, that is before
/// a space or a parenthesis that closes, back into its word.
fn join_periods(line: Line<'_>) -> Line<'_> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        let is_inside = token.word == "."
            && line.get(index + 1).is_some_and(|next| next.is_whitespace() || next.word == ")");
        match result.last_mut() {
            Some(last) if is_inside && is_abbreviation(last) => {
                last.word = format!("{}.", last.word).into();
            }
            _ => result.push(token.clone()),
        }
    }
    result
}

/// Writes a hyphen for the `--` after a number that shares its second part with
/// another one: `10 -- bis 14 - jährigen` is `10- bis 14-jährigen`.
fn write_hyphens(line: &mut Line<'_>) {
    let is_number = |word: &str| word.bytes().all(|b| b.is_ascii_digit());
    for index in 2..line.len().saturating_sub(6) {
        let word = |index: usize| &*line[index].word;
        if word(index) == "--"
            && is_number(word(index - 2))
            && matches!(word(index + 2), "bis" | "und" | "oder")
            && is_number(word(index + 4))
            && (word(index + 5) == "-" || word(index + 6) == "-")
        {
            line[index].word = "-".into();
        }
    }
}

/// Closes the spaces around hyphens and slashes, and the one in `° C`.
fn close_spaces<'a>(line: &Line<'a>) -> Line<'a> {
    let is_extra = |index: usize| line[index].is_space() && is_extra_space(line, index);
    line.iter()
        .enumerate()
        .filter(|&(index, _)| !is_extra(index))
        .map(|(_, token)| token.clone())
        .collect()
}

/// Whether the text of the source has no space where a line has one.
fn is_extra_space(line: &Line<'_>, index: usize) -> bool {
    let word = |index: Option<usize>| {
        index.and_then(|index| line.get(index)).map_or(SPACE, |token| &*token.word)
    };
    let (before, after) = (word(index.checked_sub(1)), word(Some(index + 1)));
    if before == "°" {
        return matches!(after, "C" | "F");
    }
    let ends_part = |index: usize| {
        let word = word(Some(index));
        // A quotation mark that closes: `"Late Model" - Meisterschaft`.
        let closes = word == "\"" && index > 0 && !line[index - 1].is_whitespace();
        closes || word.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | '%' | ')'))
    };
    // The other sides of the mark, and the word that this space is next to.
    let (mark, left, right, beside) = if matches!(after, "-" | "/") {
        (after, index.checked_sub(1), index + 3, before)
    } else if matches!(before, "-" | "/") {
        (before, index.checked_sub(3), index + 1, after)
    } else {
        return false;
    };
    let Some(left) = left.filter(|&left| ends_part(left)) else {
        return false;
    };
    // A part left out before a comma: `Militär -, Außen - und ...`.
    if after == "-" && matches!(word(Some(index + 2)), "," | ")") {
        return true;
    }
    if word(Some(right - 1)) != SPACE
        || word(Some(left + 1)) != SPACE
        || !word(Some(right)).starts_with(char::is_alphanumeric)
    {
        return false;
    }
    // `Rund - um - die - Uhr` has another hyphen on the other side of `um`.
    let is_dash = NEXT_TO_DASH.contains(&word(Some(left))) && word(left.checked_sub(2)) != "-"
        || NEXT_TO_DASH.contains(&word(Some(right))) && word(Some(right + 2)) != "-";
    mark == "/" || !is_dash && !NEXT_TO_HANGING_HYPHEN.contains(&beside)
}

/// Parts of a compound that are no words of their own: `al-Mutasim`,
/// `pra-sejarah`. A capital letter is one too (`K-pop`).
const PREFIXES: [&str; 28] = [
    "ad", "al", "an", "anti", "antar", "ar", "as", "ash", "at", "az", "de", "e", "eks", "el", "ko",
    "multi", "neo", "non", "pan", "pasca", "pra", "pro", "re", "se", "semi", "sub", "super",
    "ultra",
];

/// Words that attach to the one before them, with a hyphen after an acronym
/// or a foreign word: `PDB-nya`.
const ENCLITICS: [&str; 6] = ["nya", "ku", "mu", "kah", "lah", "pun"];

/// The months, which stand at the ends of a range: `Januari-September`.
const INDONESIAN_MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

/// Mends a line of Indonesian (issue #444).
///
/// The text of UD Indonesian-GSD has spaces around its hyphens and slashes and
/// before its percent and degree signs (`2008 - 2012`, `95 %`), and it cuts the
/// period off every abbreviation. UD Indonesian-CSUI and UD Indonesian-PUD have
/// the text as it is written. So the spaces are closed and the periods put
/// back, and the parts of a compound become one word, as they are in the other
/// two (`pro-Beijing`, `APBN-P`), but not the ends of a range. A hyphen between
/// two other words may be a dash and stays as it is.
pub(super) fn indonesian<'a>(line: Line<'a>, _: &mut Random) -> Option<Line<'a>> {
    let mut result = Line::with_capacity(line.len());
    // The space before a mark, unless it is gone already.
    let close = |result: &mut Line<'_>| {
        result.pop_if(|last| last.is_space());
    };
    let mut index = 0;
    while let Some(token) = line.get(index) {
        // The words on the other sides of the spaces next to this one.
        let before = match index.checked_sub(2) {
            Some(before) if line[index - 1].is_space() => &*line[before].word,
            _ => "",
        };
        let after = match line.get(index + 2) {
            Some(after) if line[index + 1].is_space() => &*after.word,
            _ => "",
        };
        let has_spaces = !before.is_empty() && !after.is_empty();
        match &*token.word {
            "-" if has_spaces && is_one_word(token, before, after) => {
                close(&mut result);
                if let Some(first) = result.last_mut() {
                    if is_prefix(before) {
                        first.tag = line[index + 2].tag;
                    }
                    first.word = format!("{}-{after}", first.word).into();
                }
                index += 2;
            }
            "-" | "–" if has_spaces && has_no_spaces(before, after) => {
                close(&mut result);
                result.push(token.clone());
                index += 1;
            }
            "/" if has_spaces => {
                close(&mut result);
                result.push(token.clone());
                index += 1;
            }
            "%" if starts_with_digit(before) => {
                close(&mut result);
                result.push(token.clone());
            }
            "°" if starts_with_digit(before) => {
                close(&mut result);
                result.push(token.clone());
                if starts_with_digit(after) || matches!(after, "C" | "F") {
                    index += 1;
                }
            }
            // Not at the end of the line, where it ends the sentence.
            "." if !after.is_empty() => match result.last_mut() {
                Some(last) if keeps_period(&last.word, after) => {
                    last.word = format!("{}.", last.word).into();
                }
                _ => result.push(token.clone()),
            },
            "``" | "''" => result.push(Token::new("\"", token.tag)),
            _ => result.push(token.clone()),
        }
        index += 1;
    }
    Some(result)
}

fn is_prefix(word: &str) -> bool {
    PREFIXES.contains(&&*word.to_lowercase())
}

fn is_enclitic(word: &str) -> bool {
    ENCLITICS.contains(&&*word.to_lowercase())
}

fn starts_with_digit(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
}

/// Whether two words of Indonesian with a spaced hyphen between them are one.
fn is_one_word(hyphen: &Token<'_>, before: &str, after: &str) -> bool {
    // `berturut - turut`: the treebank marks the hyphen of a word written in
    // parts.
    if hyphen.tag == Some(Upos::X) {
        return [before, after].iter().all(|word| word.starts_with(char::is_alphabetic));
    }
    if has_no_spaces(before, after) {
        return false;
    }
    let is_letter = before.len() == 1 && before.starts_with(char::is_uppercase);
    if is_letter || is_prefix(before) {
        return after.starts_with(char::is_alphanumeric);
    }
    before.starts_with(char::is_uppercase)
        && (after.starts_with(char::is_uppercase) || starts_with_digit(after))
}

/// Whether the hyphen between two parts of Indonesian text is a word of its
/// own that has no spaces: in a range of numbers or months (`2008-2012`,
/// `XIII-XXII`, `Januari-September`), and before an attached word (`CEO-nya`).
fn has_no_spaces(before: &str, after: &str) -> bool {
    let is_roman = |word: &str| word.bytes().all(|byte| b"IVX".contains(&byte));
    let is_month = |word: &str| INDONESIAN_MONTHS.contains(&word);
    is_enclitic(after)
        || starts_with_digit(before) && starts_with_digit(after)
        || is_roman(before) && is_roman(after)
        || is_month(before) && is_month(after)
}

/// Whether the period after a word in the middle of a line of Indonesian is a
/// part of the word: after an abbreviation of the table, and after the initial
/// of a name.
fn keeps_period(word: &str, after: &str) -> bool {
    if word.chars().count() == 1 {
        return word.starts_with(char::is_uppercase) && after.starts_with(char::is_uppercase);
    }
    abbreviations::has_stem(abbreviations::INDONESIAN, word)
}

/// Mends a line of Hebrew (issue #442).
///
/// UD Hebrew-IAHLTwiki cuts most ranges of numbers into three words
/// (`1963|–|1966`) and keeps some whole. A model trained on both cuts a range
/// at one side of its mark only, so the whole ones are cut too. The mark is a
/// symbol in most of those that the treebank cuts.
pub(super) fn hebrew<'a>(line: Line<'a>, _: &mut Random) -> Option<Line<'a>> {
    let is_number = |word: &str| !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit());
    let mut result = Line::with_capacity(line.len());
    for token in line {
        let parts = token.word.split_once(['-', '–']);
        match parts.filter(|(from, to)| is_number(from) && is_number(to)) {
            Some((from, to)) => {
                let mark = &token.word[from.len()..token.word.len() - to.len()];
                for (word, tag) in [(from, Upos::NUM), (mark, Upos::SYM), (to, Upos::NUM)] {
                    result.push(Token {
                        word: word.to_string().into(),
                        tag: token.tag.map(|_| tag),
                    });
                }
            }
            None => result.push(token),
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    fn check(cases: &[(&str, Option<&str>)]) {
        check_with(german, cases);
    }

    /// Checks the mending of lines whose words are separated by `|`.
    fn check_with(mend: Mend, cases: &[(&str, Option<&str>)]) {
        let mut failures = Vec::new();
        for &(sentence, expected) in cases {
            let mended = mend(line(&sentence.replace('|', "\t")), &mut Random::new(0, "test"))
                .map(|line| text(&line).replace('\t', "|"));
            if mended.as_deref() != expected {
                failures.push(format!("{sentence}: {mended:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_german_spaces() {
        check(&[
            ("das| |Paul| |-| |Löbe| |-| |Haus|.", Some("das| |Paul|-|Löbe|-|Haus|.")),
            ("2004| |/| |05| |80| |km| |/| |h", Some("2004|/|05| |80| |km|/|h")),
            ("28| |°| |C|.", Some("28| |°|C|.")),
            ("90| |°| |Nord", Some("90| |°| |Nord")),
            // A part left out, on either side.
            ("Wohn| |-| |und| |Esszimmer", Some("Wohn|-| |und| |Esszimmer")),
            ("Nummern| |oder| |-| |namen", Some("Nummern| |oder| |-|namen")),
            ("und| |/| |oder", Some("und|/|oder")),
            // After a mark.
            ("\"|Late| |Model|\"| |-| |Cup", Some("\"|Late| |Model|\"|-|Cup")),
            ("St.| |-| |Johns| |0| |%| |-| |Marke", Some("St.|-|Johns| |0| |%|-|Marke")),
            ("Militär| |-|,| |Außen| |-| |und", Some("Militär|-|,| |Außen|-| |und")),
            ("(|Sprach| |-|)| |Witz", Some("(|Sprach|-|)| |Witz")),
            (
                "10| |--| |bis| |14| |-| |jährigen| |--| |und",
                Some("10|-| |bis| |14|-|jährigen| |--| |und"),
            ),
            // Dashes, and words like those next to one inside a compound.
            ("1902| |--| |und| |1910| |war", Some("1902| |--| |und| |1910| |war")),
            (
                "Sie| |wurde| |-| |mit| |Ausnahmen| |-| |alle| |zwei| |Jahre| |gewählt",
                Some("Sie| |wurde| |-| |mit| |Ausnahmen| |-| |alle| |zwei| |Jahre| |gewählt"),
            ),
            ("Rund| |-| |um| |-| |die| |-| |Uhr", Some("Rund|-|um|-|die|-|Uhr")),
            // Not between two parts.
            ("er| |sagte|:| |\"| |-| |Nein", Some("er| |sagte|:| |\"| |-| |Nein")),
            ("jap.|,| |-| |shi", Some("jap.|,| |-| |shi")),
            ("-| |Nein| |-", Some("-| |Nein| |-")),
            ("er| |--| |sie", Some("er| |--| |sie")),
            // A space on one side only.
            ("a|-| |b| |-|c", Some("a|-| |b| |-|c")),
            ("", Some("")),
        ]);
    }

    #[test]
    fn test_german_periods() {
        check(&[
            ("Öl| |bzw|.| |Butter|.", Some("Öl| |bzw.| |Butter|.")),
            ("3| |Std|.| |Fahrt| |(|A|)|.| |B", Some("3| |Std.| |Fahrt| |(|A|)|.| |B")),
            ("(|Hunde| |usw|.|)| |im", Some("(|Hunde| |usw.|)| |im")),
            // The end of a sentence.
            ("um| |1990|.| |Ab", Some("um| |1990|.| |Ab")),
            ("Er| |ging|.| |Sie| |blieb|.", Some("Er| |ging|.| |Sie| |blieb|.")),
            ("Vitamin| |C|.| |Am| |3|.| |Er", Some("Vitamin| |C|.| |Am| |3|.| |Er")),
            ("bzw/CCONJ|./PUNCT| |er/PRON", Some("bzw./CCONJ| |er/PRON")),
        ]);
    }

    #[test]
    fn test_german_halves() {
        check(&[
            ("Er| |starb| |am| |3|.", None),
            ("Er/PRON| |starb/VERB| |am/ADP| |3/NUM|./PUNCT", None),
            ("Ende| |des| |19|.", None),
            ("Oktober| |1990|.", None),
            ("Jahrhunderts| |lebte| |er|.", None),
            ("Sie| |hat| |die| |Nr|.", None),
            ("Mai| |1968| |zog| |er| |um|.", None),
            // Whole ones that end with an abbreviation.
            ("Das| |war| |Friedrich| |II|.", None),
            ("Es| |gab| |Äpfel| |usw|.", None),
            // Whole sentences.
            ("August| |Macke| |malte|.", Some("August| |Macke| |malte|.")),
            ("Mai| |und| |Juni|.", Some("Mai| |und| |Juni|.")),
            ("Mai", Some("Mai")),
            ("Er| |starb| |am| |3.| |Oktober|.", Some("Er| |starb| |am| |3.| |Oktober|.")),
            ("Er| |kam| |auf| |Platz| |3|.", Some("Er| |kam| |auf| |Platz| |3|.")),
            ("Das| |war| |im| |1990|.", Some("Das| |war| |im| |1990|.")),
            ("Er| |ist| |am|-|3|.", Some("Er| |ist| |am|-|3|.")),
            ("Das| |ist| |Vitamin| |C|.", Some("Das| |ist| |Vitamin| |C|.")),
            ("Er| |starb| |am| |3|!", Some("Er| |starb| |am| |3|!")),
        ]);
    }

    #[test]
    fn test_indonesian_hyphens() {
        check_with(
            indonesian,
            &[
                // Parts of one word: a prefix, a letter, two parts with a
                // capital letter or a number.
                ("pro| |-| |Beijing| |itu", Some("pro-Beijing| |itu")),
                ("Al| |-| |Mutasim| |Pra| |-| |sejarah", Some("Al-Mutasim| |Pra-sejarah")),
                ("K| |-| |pop", Some("K-pop")),
                ("APBN| |-| |P| |MD| |-| |11", Some("APBN-P| |MD-11")),
                ("Asia| |-| |Afrika| |-| |Eropa", Some("Asia-Afrika-Eropa")),
                // The ends of a range, and an attached word.
                ("2008| |-| |2012", Some("2008|-|2012")),
                ("2008| |–| |2012", Some("2008|–|2012")),
                ("abad| |V| |-| |XXI", Some("abad| |V|-|XXI")),
                ("Januari| |-| |Mei| |2010", Some("Januari|-|Mei| |2010")),
                ("PDB| |-| |nya", Some("PDB|-|nya")),
                ("K| |-| |Nya| |Al| |-| |nya", Some("K|-|Nya| |Al|-|nya")),
                // Only one of the two can end a range.
                ("II| |-| |A| |Desember| |-| |Raya", Some("II-A| |Desember-Raya")),
                ("Fase| |-| |II| |Awal| |-| |Mei", Some("Fase-II| |Awal-Mei")),
                ("bab| |-| |2", Some("bab| |-| |2")),
                // Maybe a dash.
                ("rumah| |-| |besar", Some("rumah| |-| |besar")),
                ("Jakarta| |-| |kota", Some("Jakarta| |-| |kota")),
                ("Jakarta| |–| |Bogor", Some("Jakarta| |–| |Bogor")),
                ("2008| |-| |sekarang", Some("2008| |-| |sekarang")),
                // No space on one side, or no word.
                ("pro|-| |Beijing| |-|2", Some("pro|-| |Beijing| |-|2")),
                ("PDB|-| |nya", Some("PDB|-| |nya")),
                ("al| |-| |\"", Some("al| |-| |\"")),
                ("-| |Beijing| |-", Some("-| |Beijing| |-")),
                ("", Some("")),
            ],
        );
    }

    #[test]
    fn test_hebrew_ranges() {
        check_with(
            hebrew,
            &[
                ("ב|שנים| |1948–1954|.", Some("ב|שנים| |1948|–|1954|.")),
                ("ב/ADP|-/PUNCT|1948-1954/NUM", Some("ב/ADP|-/PUNCT|1948/NUM|-/SYM|1954/NUM")),
                // Two marks, a sign, a word with a digit, a decimal and a mark.
                ("1-2-3| |-5| |F-16| |5-| |3.5| |–", Some("1-2-3| |-5| |F-16| |5-| |3.5| |–")),
            ],
        );
    }

    /// The word has the tag of its last part after a prefix, and else that of
    /// the first. The tag `X` of a hyphen marks the parts of one word.
    #[test]
    fn test_indonesian_tags() {
        check_with(
            indonesian,
            &[
                ("pro/X| |-/PUNCT| |Beijing/PROPN", Some("pro-Beijing/PROPN")),
                ("MD/PROPN| |-/PUNCT| |11/NUM", Some("MD-11/PROPN")),
                ("berturut/ADV| |-/X| |turut/ADV", Some("berturut-turut/ADV")),
                ("besar/ADJ| |-/PUNCT| |kecil/ADJ", Some("besar/ADJ| |-/PUNCT| |kecil/ADJ")),
                ("2/NUM| |-/X| |kali/NOUN", Some("2/NUM| |-/X| |kali/NOUN")),
                ("``/PUNCT|ya/INTJ|''/PUNCT", Some("\"/PUNCT|ya/INTJ|\"/PUNCT")),
            ],
        );
    }

    #[test]
    fn test_indonesian_marks() {
        check_with(
            indonesian,
            &[
                ("95| |%| |dan| |km| |/| |jam", Some("95|%| |dan| |km|/|jam")),
                ("tanda| |%| |itu", Some("tanda| |%| |itu")),
                ("km|/| |jam| |/|hari", Some("km|/| |jam| |/|hari")),
                ("30| |°| |C| |ke| |utara", Some("30|°|C| |ke| |utara")),
                ("30| |°| |15| |LU", Some("30|°|15| |LU")),
                ("30| |°| |lintang", Some("30|°| |lintang")),
                ("tanda| |°| |C", Some("tanda| |°| |C")),
                // A mark after another one: its space is gone already.
                ("a| |/| |/| |b", Some("a|/|/|b")),
                ("a| |/| |-| |nya", Some("a|/|-|nya")),
            ],
        );
    }

    #[test]
    fn test_indonesian_periods() {
        check_with(
            indonesian,
            &[
                (
                    "Dr|.| |Sutomo| |dan| |B|.| |J|.| |Habibie",
                    Some("Dr.| |Sutomo| |dan| |B.| |J.| |Habibie"),
                ),
                ("Agung| |A.S|.| |dan", Some("Agung| |A.S.| |dan")),
                // The end of a sentence: after another word, before a word in
                // lower case, and at the end of the line.
                ("rumah|.| |Dia", Some("rumah|.| |Dia")),
                ("vitamin| |B|.| |dan", Some("vitamin| |B|.| |dan")),
                ("nilai| |x|.| |Dia", Some("nilai| |x|.| |Dia")),
                ("Agung| |A.S|.", Some("Agung| |A.S|.")),
                (".| |Dia", Some(".| |Dia")),
            ],
        );
    }
}
