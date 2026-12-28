//! Mending sentences that a treebank does not have as its source had them.

use super::{Line, SPACE, Token, abbreviations};

/// Mends a line, or returns `None` for one to leave out.
pub(super) type Mend = for<'a> fn(Line<'a>) -> Option<Line<'a>>;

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
pub(super) fn german(line: Line<'_>) -> Option<Line<'_>> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    /// Mends a line whose words are separated by `|`.
    fn mend(sentence: &str) -> Option<String> {
        german(line(&sentence.replace('|', "\t"))).map(|line| text(&line).replace('\t', "|"))
    }

    fn check(cases: &[(&str, Option<&str>)]) {
        let mut failures = Vec::new();
        for &(sentence, expected) in cases {
            let mended = mend(sentence);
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
}
