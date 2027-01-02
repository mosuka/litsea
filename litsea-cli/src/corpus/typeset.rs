//! Rewriting sentences in the typography of typeset or word-processed text,
//! which treebanks do not have.

use litsea::Upos;

use super::{Line, Token};

const NO_BREAK_SPACE: &str = "\u{00A0}";
const NARROW_NO_BREAK_SPACE: &str = "\u{202F}";
const APOSTROPHE: &str = "\u{2019}";

/// A typography of a language.
#[derive(Debug)]
pub(super) struct Style {
    pub(super) name: &'static str,
    /// Whether the style is one of those that sentences are rewritten in
    /// without `--style`. The others are for scoring only.
    pub(super) mixed: bool,
    /// Rewrites a line. The new words do not depend on the tags.
    pub(super) rewrite: for<'a> fn(&[Token<'a>]) -> Line<'a>,
}

/// The styles of French (issue #437).
///
/// The UD treebanks write every apostrophe as U+0027 and every space as
/// U+0020, also before `:` `;` `!` `?` and inside guillemets and numbers
/// (`10 000`). Typeset French has U+2019 and a no-break space there.
pub(super) const FRENCH: &[Style] = &[
    // The apostrophe alone.
    Style {
        name: "curly",
        mixed: true,
        rewrite: |line| french(line, FrenchSpaces::Plain),
    },
    // Word processors.
    Style {
        name: "nbsp",
        mixed: true,
        rewrite: |line| french(line, FrenchSpaces::NoBreak),
    },
    // Typeset text.
    Style {
        name: "nnbsp",
        mixed: true,
        rewrite: |line| french(line, FrenchSpaces::Narrow),
    },
    // No space next to the marks, and the straight apostrophe.
    Style {
        name: "tight",
        mixed: false,
        rewrite: |line| french(line, FrenchSpaces::None),
    },
];

/// The styles of Spanish (issue #474).
///
/// UD Spanish-AnCora writes every quotation mark as U+0022, a dash as a
/// hyphen, an ellipsis as three periods, a percentage without a space
/// (`40%`) and thousands with a period (`19.100`). Other text has guillemets
/// or curly quotation marks, the em dash, `…`, and a space in `40 %` and
/// `19 100`, often a no-break one.
pub(super) const SPANISH: &[Style] = &[
    Style {
        name: "curly",
        mixed: true,
        rewrite: |line| spanish(line, ["“", "”"], " "),
    },
    Style {
        name: "angle",
        mixed: true,
        rewrite: |line| spanish(line, ["«", "»"], NO_BREAK_SPACE),
    },
    Style {
        name: "thin",
        mixed: true,
        rewrite: |line| spanish(line, ["«", "»"], NARROW_NO_BREAK_SPACE),
    },
];

/// The styles of Russian (issue #467).
///
/// Both treebanks write most dashes as `--`. UD Russian-GSD writes the
/// quotation marks as two grave accents and as the character references of
/// two apostrophes; UD Russian-Taiga has guillemets, and `"` in a few texts.
/// Other text has guillemets and an em dash, with a no-break space before the
/// dash if it is typeset, or `"` and an en dash.
pub(super) const RUSSIAN: &[Style] = &[
    Style {
        name: "angle",
        mixed: true,
        rewrite: |line| russian(line, ["«", "»"], " ", "—"),
    },
    Style {
        name: "nbsp",
        mixed: true,
        rewrite: |line| russian(line, ["«", "»"], NO_BREAK_SPACE, "—"),
    },
    Style {
        name: "straight",
        mixed: true,
        rewrite: |line| russian(line, ["\"", "\""], " ", "–"),
    },
    Style {
        name: "curly",
        mixed: false,
        rewrite: |line| russian(line, ["“", "”"], " ", "—"),
    },
    Style {
        name: "low",
        mixed: false,
        rewrite: |line| russian(line, ["„", "“"], " ", "—"),
    },
];

/// The styles of German (issue #439).
///
/// UD German-GSD writes the quotation marks as U+0022, or as two grave accents
/// and two apostrophes in the news, and a dash as `--`. Other text has
/// `„` and `“`, or guillemets that point inward, an en dash, also between two
/// numbers, and often a no-break space inside an abbreviation (`z. B.`) and
/// between a number and its unit.
pub(super) const GERMAN: &[Style] = &[
    Style {
        name: "low",
        mixed: true,
        rewrite: |line| german(line, ["„", "“"], " ", "–"),
    },
    Style {
        name: "nbsp",
        mixed: true,
        rewrite: |line| german(line, ["„", "“"], NO_BREAK_SPACE, "–"),
    },
    Style {
        name: "angle",
        mixed: true,
        rewrite: |line| german(line, ["»", "«"], " ", "–"),
    },
    Style {
        name: "straight",
        mixed: true,
        rewrite: |line| german(line, ["\"", "\""], " ", "-"),
    },
    // Text from Switzerland.
    Style {
        name: "swiss",
        mixed: false,
        rewrite: |line| german(line, ["«", "»"], " ", "–"),
    },
];

/// The styles of Dutch (issue #432).
///
/// The treebanks write nearly every quotation mark as `"`, a few as `'`, and
/// every apostrophe as U+0027. Other text has `“` and `”` or, mostly in books,
/// `‘` and `’`, and older text `„` and `”`. Some newspapers have `,,` and `''`.
pub(super) const DUTCH: &[Style] = &[
    Style {
        name: "curly",
        mixed: true,
        rewrite: |line| dutch(line, ["“", "”"], ["’", "’"], " "),
    },
    Style {
        name: "single",
        mixed: true,
        rewrite: |line| dutch(line, ["‘", "’"], ["’", "’"], NO_BREAK_SPACE),
    },
    // Word processors take an apostrophe that starts a word for an opening
    // mark (`‘s avonds`).
    Style {
        name: "low",
        mixed: true,
        rewrite: |line| dutch(line, ["„", "”"], ["‘", "’"], " "),
    },
    Style {
        name: "comma",
        mixed: true,
        rewrite: |line| dutch(line, [",,", "''"], ["'", "'"], " "),
    },
];

/// The styles of Czech (issue #430).
///
/// UD Czech-CAC writes every quotation mark as `"` and every dash as `-`. Other
/// text has `„` and `“`, or `»` and `«` in books, and an en dash. Typeset text
/// has a no-break space after a preposition of one letter, after an
/// abbreviation and inside a number.
pub(super) const CZECH: &[Style] = &[
    Style {
        name: "low",
        mixed: true,
        rewrite: |line| czech(line, ["„", "“"], "–", " "),
    },
    Style {
        name: "nbsp",
        mixed: true,
        rewrite: |line| czech(line, ["„", "“"], "–", NO_BREAK_SPACE),
    },
    Style {
        name: "angle",
        mixed: true,
        rewrite: |line| czech(line, ["»", "«"], "–", " "),
    },
    Style {
        name: "single",
        mixed: true,
        rewrite: |line| czech(line, ["‚", "‘"], "–", " "),
    },
    Style {
        name: "curly",
        mixed: true,
        rewrite: |line| czech(line, ["“", "”"], "—", " "),
    },
];

/// The styles of Italian (issue #446).
///
/// The treebanks write nearly every quotation mark as `"`, every apostrophe as
/// U+0027 and a dash as `-`. Other text has `“` and `”` or guillemets, and U+2019.
/// And where a keyboard has no letters with an accent, or none in upper case, an
/// apostrophe after the letter stands for it (`perche'`, `E'`).
pub(super) const ITALIAN: &[Style] = &[
    Style {
        name: "curly",
        mixed: true,
        rewrite: |line| italian(line, ["“", "”"], "–"),
    },
    Style {
        name: "angle",
        mixed: true,
        rewrite: |line| italian(line, ["«", "»"], "—"),
    },
    Style {
        name: "accents",
        mixed: true,
        rewrite: italian_accents,
    },
];

/// The style of Polish (issue #464).
///
/// The corpus has quotation marks and dashes of several kinds, and no no-break
/// space. Typeset text has one after a preposition or a conjunction of one
/// letter, after a number and after an abbreviation. It is as wide as a space for a
/// model only if the training data have it.
pub(super) const POLISH: &[Style] = &[Style {
    name: "nbsp",
    mixed: true,
    rewrite: polish,
}];

/// The style of Indonesian (issue #444).
///
/// The training data has decimals before `persen` (`7,3 persen`) and hardly any
/// before a percent sign, and a model cut the number of `7,3%`.
pub(super) const INDONESIAN: &[Style] = &[Style {
    name: "percent",
    mixed: true,
    rewrite: indonesian,
}];

/// The spaces of a style of French next to `:` `;` `!` `?` `%`, inside
/// guillemets and inside numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrenchSpaces {
    /// U+0020.
    Plain,
    /// U+00A0.
    NoBreak,
    /// U+202F before `;` `!` `?` `%` and inside numbers, and U+00A0
    /// elsewhere.
    Narrow,
    /// None but the one before `%`.
    None,
}

/// Rewrites a line of French.
fn french<'a>(line: &[Token<'a>], spaces: FrenchSpaces) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        if token.is_space() {
            let next = line.get(index + 1).and_then(|token| token.word.chars().next());
            // What typeset text has in place of the space.
            let narrow = match next {
                Some(';' | '!' | '?' | '%') => NARROW_NO_BREAK_SPACE,
                Some(':' | '»') => NO_BREAK_SPACE,
                _ if index > 0 && line[index - 1].word == "«" => NO_BREAK_SPACE,
                _ => {
                    result.push(token.clone());
                    continue;
                }
            };
            match spaces {
                FrenchSpaces::Plain => result.push(token.clone()),
                FrenchSpaces::NoBreak => result.push(Token::new(NO_BREAK_SPACE, None)),
                FrenchSpaces::Narrow => result.push(Token::new(narrow, None)),
                FrenchSpaces::None if next == Some('%') => result.push(token.clone()),
                FrenchSpaces::None => {}
            }
            continue;
        }
        let mut token = token.clone();
        if spaces != FrenchSpaces::None {
            replace(&mut token, "'", APOSTROPHE);
        }
        let number_space = match spaces {
            FrenchSpaces::NoBreak => Some(NO_BREAK_SPACE),
            FrenchSpaces::Narrow => Some(NARROW_NO_BREAK_SPACE),
            FrenchSpaces::Plain | FrenchSpaces::None => None,
        };
        if let Some(space) = number_space
            && token.word.chars().all(|c| c.is_ascii_digit() || c == ' ')
        {
            replace(&mut token, " ", space);
        }
        result.push(token);
    }
    result
}

/// The quotation marks of a line that writes the opening and the closing one
/// alike.
#[derive(Debug, Default)]
struct QuoteMarks {
    /// Whether the last mark opened.
    open: bool,
}

impl QuoteMarks {
    /// Returns the place of the next mark in a pair of an opening and a
    /// closing one: 0 or 1.
    ///
    /// It opens if there is a space, the start of the line or an opening mark
    /// before it and neither a space nor a closing mark after it, and closes
    /// in the opposite case; if its neighbors do not tell, it opens when the
    /// last one closed.
    fn next(&mut self, before: &str, after: &str) -> usize {
        let opens = matches!(before, " " | "(" | "¿" | "¡" | "-");
        let closes = after == " " || after.starts_with(['.', ',', ';', ':', '…', ')', '?', '!']);
        self.open = if opens == closes { !self.open } else { opens };
        usize::from(!self.open)
    }
}

/// Returns the word at an index of a line, or a space outside of the line.
fn word_at<'l>(line: &'l [Token<'_>], index: Option<usize>) -> &'l str {
    index.and_then(|index| line.get(index)).map_or(" ", |token| &token.word)
}

/// Rewrites a line of Spanish.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `number_space` - The space before `%` and between the digit groups of a
///   number.
fn spanish<'a>(line: &[Token<'a>], quotes: [&'static str; 2], number_space: &str) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    let mut marks = QuoteMarks::default();
    for (index, token) in line.iter().enumerate() {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        if token.is_space() {
            if after == "%" {
                token = Token::new(number_space.to_string(), None);
            }
            result.push(token);
            continue;
        }
        match &*token.word {
            "\"" => token.word = quotes[marks.next(before, after)].into(),
            "..." => token.word = "…".into(),
            "-" if before == " " || after == " " => token.word = "—".into(),
            "%" if before.ends_with(|c: char| c.is_ascii_digit()) => {
                result.push(Token::new(number_space.to_string(), None));
            }
            word if has_thousands(word) => replace(&mut token, ".", number_space),
            _ => replace(&mut token, "'", APOSTROPHE),
        }
        result.push(token);
    }
    result
}

/// Rewrites a line of Russian.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `dash_space` - What a space before a dash becomes.
/// * `dash` - The dash.
fn russian<'a>(
    line: &[Token<'a>],
    quotes: [&'static str; 2],
    dash_space: &'static str,
    dash: &'static str,
) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    let mut marks = QuoteMarks::default();
    for (index, token) in line.iter().enumerate() {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        match &*token.word {
            " " if matches!(after, "--" | "—" | "–") => token = Token::new(dash_space, None),
            "``" | "«" => token.word = quotes[0].into(),
            "&#39;&#39;" | "»" => token.word = quotes[1].into(),
            "\"" => token.word = quotes[marks.next(before, after)].into(),
            "--" | "—" | "–" => token.word = dash.into(),
            "..." => token.word = "…".into(),
            _ => {}
        }
        result.push(token);
    }
    result
}

/// Rewrites a line of German.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `unit_space` - The space after an abbreviation or an ordinal, and between
///   a number and its unit.
/// * `dash` - The dash. An en dash stands between two numbers as well.
fn german<'a>(
    line: &[Token<'a>],
    quotes: [&'static str; 2],
    unit_space: &'static str,
    dash: &'static str,
) -> Line<'a> {
    const UNITS: [&str; 16] = [
        "%", "‰", "€", "°", "mm", "cm", "m", "km", "g", "kg", "ha", "Uhr", "Euro", "Prozent",
        "Mio.", "Mrd.",
    ];
    let mut result = Line::with_capacity(line.len());
    let mut marks = QuoteMarks::default();
    for (index, token) in line.iter().enumerate() {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        match &*token.word {
            " " => {
                let is_abbreviation =
                    before.strip_suffix('.').is_some_and(|w| w.ends_with(char::is_alphanumeric));
                let is_number = before.ends_with(|c: char| c.is_ascii_digit());
                if is_abbreviation || is_number && UNITS.contains(&after) {
                    token = Token::new(unit_space, None);
                }
            }
            "``" => token.word = quotes[0].into(),
            "''" => token.word = quotes[1].into(),
            // Guillemets point inward or outward, and `“` closes after `„`
            // and opens before `”`.
            "\"" | "„" | "“" | "”" | "»" | "«" => {
                token.word = quotes[marks.next(before, after)].into();
            }
            "--" | "–" | "—" => token.word = dash.into(),
            "..." => token.word = "…".into(),
            word if dash == "–" && is_range(word) => replace(&mut token, "-", dash),
            _ => {}
        }
        result.push(token);
    }
    result
}

/// Rewrites a line of Dutch.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `apostrophes` - The apostrophe at the start of a word (`'s`), and that
///   inside a word (`foto's`).
/// * `unit_space` - The space after an abbreviation, and between a number and
///   its unit.
fn dutch<'a>(
    line: &[Token<'a>],
    quotes: [&'static str; 2],
    apostrophes: [&'static str; 2],
    unit_space: &'static str,
) -> Line<'a> {
    const UNITS: [&str; 14] = [
        "%", "€", "°C", "mm", "cm", "m", "km", "g", "kg", "ha", "uur", "euro", "miljoen", "miljard",
    ];
    let is_number = |word: &str| word.ends_with(|c: char| c.is_ascii_digit());
    let mut result = Line::with_capacity(line.len());
    let mut marks = QuoteMarks::default();
    for (index, token) in line.iter().enumerate() {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        match &*token.word {
            " " => {
                let is_abbreviation =
                    before.strip_suffix('.').is_some_and(|w| w.ends_with(char::is_alphanumeric));
                if is_abbreviation || is_number(before) && UNITS.contains(&after) {
                    token = Token::new(unit_space, None);
                }
            }
            "\"" => token.word = quotes[marks.next(before, after)].into(),
            // The treebanks have `9 procent` twice as often as `9%`, which is
            // one word.
            "procent" if before == " " && is_number(word_at(line, index.checked_sub(2))) => {
                result.pop();
                if let Some(number) = result.pop() {
                    token = Token::new(format!("{}%", number.word), token.tag.map(|_| Upos::SYM));
                }
            }
            // Quotation marks, not apostrophes.
            "'" | "''" => {}
            word => {
                if let Some(rest) = word.strip_prefix('\'') {
                    token.word = format!("{}{rest}", apostrophes[0]).into();
                }
                replace(&mut token, "'", apostrophes[1]);
            }
        }
        result.push(token);
    }
    result
}

/// Rewrites a line of Czech.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `dash` - The dash between spaces. Between two numbers it is an en dash.
/// * `no_break` - The space after a word of one letter or the period of an
///   abbreviation or an ordinal, between a number and its unit, and before the
///   thousands of a number.
fn czech<'a>(
    line: &[Token<'a>],
    quotes: [&'static str; 2],
    dash: &'static str,
    no_break: &'static str,
) -> Line<'a> {
    const UNITS: [&str; 10] = ["%", "°", "mm", "cm", "m", "km", "kg", "g", "l", "Kč"];
    let is_number = |word: &str| word.ends_with(|c: char| c.is_ascii_digit());
    let mut result = Line::with_capacity(line.len());
    let mut marks = QuoteMarks::default();
    for (index, token) in line.iter().enumerate() {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        match &*token.word {
            " " => {
                let is_one_letter =
                    before.chars().count() == 1 && before.starts_with(char::is_alphabetic);
                if is_one_letter || before == "." || is_number(before) && UNITS.contains(&after) {
                    token = Token::new(no_break, None);
                }
            }
            "\"" => token.word = quotes[marks.next(before, after)].into(),
            "-" if before == " " && after == " " => token.word = dash.into(),
            "-" if is_number(before) && is_number(after) => token.word = "–".into(),
            word if is_number(word) => replace(&mut token, " ", no_break),
            _ => {}
        }
        result.push(token);
    }
    result
}

/// Rewrites a line of Polish with no-break spaces after a word of one letter, a
/// number and a period.
fn polish<'a>(line: &[Token<'a>]) -> Line<'a> {
    let rewrite = |(index, token): (usize, &Token<'a>)| {
        let before = word_at(line, index.checked_sub(1));
        let is_one_letter = before.chars().count() == 1 && before.starts_with(char::is_alphabetic);
        let is_number = before.ends_with(|c: char| c.is_ascii_digit());
        if token.is_space() && (is_one_letter || is_number || before == ".") {
            Token::new(NO_BREAK_SPACE, None)
        } else {
            token.clone()
        }
    };
    line.iter().enumerate().map(rewrite).collect()
}

/// Rewrites a line of Italian.
///
/// # Arguments
/// * `line` - The line.
/// * `quotes` - The opening and the closing quotation mark.
/// * `dash` - The dash between spaces.
fn italian<'a>(line: &[Token<'a>], quotes: [&'static str; 2], dash: &'static str) -> Line<'a> {
    let mut marks = QuoteMarks::default();
    let rewrite = |(index, token): (usize, &Token<'a>)| {
        let before = word_at(line, index.checked_sub(1));
        let after = word_at(line, Some(index + 1));
        let mut token = token.clone();
        match &*token.word {
            "\"" => token.word = quotes[marks.next(before, after)].into(),
            "-" if before == " " && after == " " => token.word = dash.into(),
            // A quotation mark, not an apostrophe.
            "'" => {}
            _ => replace(&mut token, "'", APOSTROPHE),
        }
        token
    };
    line.iter().enumerate().map(rewrite).collect()
}

/// Writes an apostrophe for the accent on the last letter of the words of a line
/// of Italian.
fn italian_accents<'a>(line: &[Token<'a>]) -> Line<'a> {
    const ACCENTS: [(char, &str); 12] = [
        ('à', "a'"),
        ('è', "e'"),
        ('é', "e'"),
        ('ì', "i'"),
        ('ò', "o'"),
        ('ù', "u'"),
        ('À', "A'"),
        ('È', "E'"),
        ('É', "E'"),
        ('Ì', "I'"),
        ('Ò', "O'"),
        ('Ù', "U'"),
    ];
    let rewrite = |token: &Token<'a>| {
        let found = ACCENTS
            .iter()
            .find_map(|(letter, plain)| Some((token.word.strip_suffix(*letter)?, plain)));
        match found {
            Some((start, plain)) => Token::new(format!("{start}{plain}"), token.tag),
            None => token.clone(),
        }
    };
    line.iter().map(rewrite).collect()
}

/// Rewrites a line of Indonesian: `7,3 persen` as `7,3%`.
fn indonesian<'a>(line: &[Token<'a>]) -> Line<'a> {
    let mut result = Line::with_capacity(line.len());
    for (index, token) in line.iter().enumerate() {
        let is_after_number = index > 1
            && line[index - 1].is_space()
            && line[index - 2].word.ends_with(|c: char| c.is_ascii_digit());
        if token.word == "persen" && is_after_number {
            result.pop();
            result.push(Token::new("%", token.tag.map(|_| Upos::SYM)));
        } else {
            result.push(token.clone());
        }
    }
    result
}

/// Returns whether a word is two numbers with a hyphen between them, such as
/// `1990-1995`.
fn is_range(word: &str) -> bool {
    let is_digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    word.split_once('-').is_some_and(|(from, to)| is_digits(from) && is_digits(to))
}

/// Returns whether a word is a number of five digits or more with a period
/// before each group of three: `19.100` and `1.500.000`, but not `1.500`,
/// which is written without a space too.
fn has_thousands(word: &str) -> bool {
    let is_digits = |group: &str| group.bytes().all(|b| b.is_ascii_digit());
    let mut groups = word.split('.');
    let first = groups.next().unwrap_or_default();
    let rest: Vec<&str> = groups.collect();
    let min_groups = match first.len() {
        1 => 2,
        2 | 3 => 1,
        _ => return false,
    };
    is_digits(first)
        && rest.len() >= min_groups
        && rest.iter().all(|group| group.len() == 3 && is_digits(group))
}

/// Replaces every `from` in the word of a token.
fn replace(token: &mut Token<'_>, from: &str, to: &str) {
    if token.word.contains(from) {
        token.word = token.word.replace(from, to).into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::{line, text};

    /// Rewrites a line whose words are separated by `|` in a style.
    fn rewrite(styles: &[Style], name: &str, sentence: &str) -> String {
        let style = styles.iter().find(|style| style.name == name).expect("a style");
        text(&(style.rewrite)(&line(&sentence.replace('|', "\t"))))
            .replace('\t', "|")
            .replace(NO_BREAK_SPACE, "~")
            .replace(NARROW_NO_BREAK_SPACE, "^")
    }

    /// Checks the rewrites of a sentence in several styles.
    fn check(styles: &[Style], sentence: &str, expected: &[(&str, &str)]) {
        let failures: Vec<String> = expected
            .iter()
            .filter_map(|(name, expected)| {
                let rewritten = rewrite(styles, name, sentence);
                (rewritten != *expected).then(|| format!("{name}: {rewritten}, not {expected}"))
            })
            .collect();
        assert!(failures.is_empty(), "{sentence}: {failures:#?}");
    }

    #[test]
    fn test_french() {
        check(
            FRENCH,
            "«| |L'|or| |»| |:| |10 000| |%| |!| |a| |;| |b| |?| |c",
            &[
                ("curly", "«| |L’|or| |»| |:| |10 000| |%| |!| |a| |;| |b| |?| |c"),
                ("nbsp", "«|~|L’|or|~|»|~|:| |10~000|~|%|~|!| |a|~|;| |b|~|?| |c"),
                ("nnbsp", "«|~|L’|or|~|»|~|:| |10^000|^|%|^|!| |a|^|;| |b|^|?| |c"),
                ("tight", "«|L'|or|»|:| |10 000| |%|!| |a|;| |b|?| |c"),
            ],
        );
        // A mark that starts a longer word, and a space inside a word that is
        // no number.
        check(
            FRENCH,
            "quoi| |?!| |parce que| |3 h",
            &[("nnbsp", "quoi|^|?!| |parce que| |3 h"), ("tight", "quoi|?!| |parce que| |3 h")],
        );
    }

    /// The tags stay on their words, and the spaces have none.
    #[test]
    fn test_tags() {
        check(
            FRENCH,
            "l'/DET|eau/NOUN| |!/PUNCT",
            &[("nnbsp", "l’/DET|eau/NOUN|^|!/PUNCT"), ("tight", "l'/DET|eau/NOUN|!/PUNCT")],
        );
        check(
            SPANISH,
            "\"/PUNCT|40/NUM|%/SYM|\"/PUNCT",
            &[("angle", "«/PUNCT|40/NUM|~|%/SYM|»/PUNCT")],
        );
    }

    #[test]
    fn test_spanish() {
        check(
            SPANISH,
            "El| |40|%| |-| |19.100| |-| |de| |O'Higgins|...",
            &[
                ("curly", "El| |40| |%| |—| |19 100| |—| |de| |O’Higgins|…"),
                ("angle", "El| |40|~|%| |—| |19~100| |—| |de| |O’Higgins|…"),
                ("thin", "El| |40|^|%| |—| |19^100| |—| |de| |O’Higgins|…"),
            ],
        );
        // A space that is there already, a "%" after no number, and a hyphen
        // between two words.
        check(SPANISH, "40| |%| |el|%| |a|-|b", &[("angle", "40|~|%| |el|%| |a|-|b")]);
    }

    #[test]
    fn test_spanish_quotes() {
        let mut failures = Vec::new();
        for (sentence, expected) in [
            ("\"|a|\"", "«|a|»"),
            ("dijo| |\"|a|\"|.", "dijo| |«|a|»|."),
            ("(|\"|a|\"|)", "(|«|a|»|)"),
            ("¿|\"|a|\"|?", "¿|«|a|»|?"),
            // The opening one is in an earlier line.
            ("a|\"| |b", "a|»| |b"),
            // The neighbors do not tell: the marks take turns.
            ("a|\"|b|\"|c", "a|«|b|»|c"),
            ("a| |\"| |b| |\"| |c", "a| |«| |b| |»| |c"),
        ] {
            let rewritten = rewrite(SPANISH, "angle", sentence);
            if rewritten != expected {
                failures.push(format!("{sentence}: {rewritten}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_russian() {
        check(
            RUSSIAN,
            "``|Да|&#39;&#39;|,| |--| |сказал| |он|...| |1990|--|1995| |кто-то| |-| |я",
            &[
                ("angle", "«|Да|»|,| |—| |сказал| |он|…| |1990|—|1995| |кто-то| |-| |я"),
                ("nbsp", "«|Да|»|,|~|—| |сказал| |он|…| |1990|—|1995| |кто-то| |-| |я"),
                ("straight", "\"|Да|\"|,| |–| |сказал| |он|…| |1990|–|1995| |кто-то| |-| |я"),
                ("curly", "“|Да|”|,| |—| |сказал| |он|…| |1990|—|1995| |кто-то| |-| |я"),
                ("low", "„|Да|“|,| |—| |сказал| |он|…| |1990|—|1995| |кто-то| |-| |я"),
            ],
        );
        // The marks of UD Russian-Taiga, and those that the neighbors of a
        // mark or the last one tell apart.
        check(
            RUSSIAN,
            "«|Да|»| |–| |\"|нет|\"|.| |а|\"|б|\"|в| |—| |я",
            &[
                ("nbsp", "«|Да|»|~|—| |«|нет|»|.| |а|«|б|»|в|~|—| |я"),
                ("straight", "\"|Да|\"| |–| |\"|нет|\"|.| |а|\"|б|\"|в| |–| |я"),
            ],
        );
        check(
            RUSSIAN,
            "``/PUNCT|Да/PART|&#39;&#39;/PUNCT| |--/PUNCT| |он/PRON",
            &[("nbsp", "«/PUNCT|Да/PART|»/PUNCT|~|—/PUNCT| |он/PRON")],
        );
    }

    #[test]
    fn test_german() {
        check(
            GERMAN,
            "Er| |sagte|:| |\"|Ja|\"| |--| |z.| |B.| |am| |3.| |Mai| |1990-1995|...",
            &[
                ("low", "Er| |sagte|:| |„|Ja|“| |–| |z.| |B.| |am| |3.| |Mai| |1990–1995|…"),
                ("nbsp", "Er| |sagte|:| |„|Ja|“| |–| |z.|~|B.|~|am| |3.|~|Mai| |1990–1995|…"),
                ("angle", "Er| |sagte|:| |»|Ja|«| |–| |z.| |B.| |am| |3.| |Mai| |1990–1995|…"),
                (
                    "straight",
                    "Er| |sagte|:| |\"|Ja|\"| |-| |z.| |B.| |am| |3.| |Mai| |1990-1995|…",
                ),
                ("swiss", "Er| |sagte|:| |«|Ja|»| |–| |z.| |B.| |am| |3.| |Mai| |1990–1995|…"),
            ],
        );
        // The marks of the news, units, and what is none of them.
        check(
            GERMAN,
            "``|5| |%|''| |um| |8| |Uhr|.| |5| |Tage| |...| |Und| |US-5| |-5",
            &[("nbsp", "„|5|~|%|“| |um| |8|~|Uhr|.| |5| |Tage| |…| |Und| |US-5| |-5")],
        );
        // The marks of other text.
        check(
            GERMAN,
            "„|Ja|“| |–| |»|Nein|«|,| |«|Doch|»| |—| |“|Ach|”|.",
            &[
                ("low", "„|Ja|“| |–| |„|Nein|“|,| |„|Doch|“| |–| |„|Ach|“|."),
                ("angle", "»|Ja|«| |–| |»|Nein|«|,| |»|Doch|«| |–| |»|Ach|«|."),
                ("straight", "\"|Ja|\"| |-| |\"|Nein|\"|,| |\"|Doch|\"| |-| |\"|Ach|\"|."),
            ],
        );
        check(
            GERMAN,
            "\"/PUNCT|z./ADP| |B./NOUN|\"/PUNCT",
            &[("nbsp", "„/PUNCT|z./ADP|~|B./NOUN|“/PUNCT")],
        );
    }

    #[test]
    fn test_dutch() {
        check(
            DUTCH,
            "'s| |Avonds| |zei| |hij|:| |\"|Zo'n| |foto|!|\"|,| |en| |'|ja|'",
            &[
                ("curly", "’s| |Avonds| |zei| |hij|:| |“|Zo’n| |foto|!|”|,| |en| |'|ja|'"),
                ("single", "’s| |Avonds| |zei| |hij|:| |‘|Zo’n| |foto|!|’|,| |en| |'|ja|'"),
                ("low", "‘s| |Avonds| |zei| |hij|:| |„|Zo’n| |foto|!|”|,| |en| |'|ja|'"),
                ("comma", "'s| |Avonds| |zei| |hij|:| |,,|Zo'n| |foto|!|''|,| |en| |'|ja|'"),
            ],
        );
        // A quotation mark of two characters is not two apostrophes.
        check(
            DUTCH,
            "''|Zo'n| |foto|''| |'t",
            &[("curly", "''|Zo’n| |foto|''| |’t"), ("low", "''|Zo’n| |foto|''| |‘t")],
        );
        // Percentages, units, and what is none of them.
        check(
            DUTCH,
            "Het| |is| |10| |procent|,| |ca.| |2,5| |km| |of| |5| |km|/|u| |in| |3| |dagen| |per| |uur|.| |Het| |procent",
            &[
                (
                    "single",
                    "Het| |is| |10%|,| |ca.|~|2,5|~|km| |of| |5|~|km|/|u| |in| |3| |dagen| |per| |uur|.| |Het| |procent",
                ),
                (
                    "curly",
                    "Het| |is| |10%|,| |ca.| |2,5| |km| |of| |5| |km|/|u| |in| |3| |dagen| |per| |uur|.| |Het| |procent",
                ),
            ],
        );
        check(
            DUTCH,
            "10/NUM| |procent/NOUN| |van/ADP| |'t/DET| |\"/PUNCT|geheel/NOUN|\"/PUNCT",
            &[("low", "10%/SYM| |van/ADP| |‘t/DET| |„/PUNCT|geheel/NOUN|”/PUNCT")],
        );
    }

    #[test]
    fn test_czech() {
        let words = "Řekl|:| |\"|Jdu| |v| |roce| |1998|\"|,| |např|.| |k| |a|-|b| |-| |1-2| |5|-|6| |%| |a| |25 000| |lidí";
        check(
            CZECH,
            words,
            &[
                (
                    "low",
                    "Řekl|:| |„|Jdu| |v| |roce| |1998|“|,| |např|.| |k| |a|-|b| |–| |1-2| |5|–|6| |%| |a| |25 000| |lidí",
                ),
                (
                    "nbsp",
                    "Řekl|:| |„|Jdu| |v|~|roce| |1998|“|,| |např|.|~|k|~|a|-|b|~|–| |1-2| |5|–|6|~|%| |a|~|25~000| |lidí",
                ),
                (
                    "angle",
                    "Řekl|:| |»|Jdu| |v| |roce| |1998|«|,| |např|.| |k| |a|-|b| |–| |1-2| |5|–|6| |%| |a| |25 000| |lidí",
                ),
                (
                    "single",
                    "Řekl|:| |‚|Jdu| |v| |roce| |1998|‘|,| |např|.| |k| |a|-|b| |–| |1-2| |5|–|6| |%| |a| |25 000| |lidí",
                ),
                (
                    "curly",
                    "Řekl|:| |“|Jdu| |v| |roce| |1998|”|,| |např|.| |k| |a|-|b| |—| |1-2| |5|–|6| |%| |a| |25 000| |lidí",
                ),
            ],
        );
    }

    #[test]
    fn test_italian() {
        check(
            ITALIAN,
            "\"/PUNCT|È/AUX| |l'/DET|unica/ADJ|\"/PUNCT|,/PUNCT| |perché/SCONJ| |-/PUNCT| \
             |e-mail/NOUN| |-/PUNCT| |c'/PRON|è/AUX| |un/DET| |po'/ADV| |di/ADP| |'/PUNCT|società/NOUN|'/PUNCT",
            &[
                (
                    "curly",
                    "“/PUNCT|È/AUX| |l’/DET|unica/ADJ|”/PUNCT|,/PUNCT| |perché/SCONJ| |–/PUNCT| \
                     |e-mail/NOUN| |–/PUNCT| |c’/PRON|è/AUX| |un/DET| |po’/ADV| |di/ADP| |'/PUNCT|società/NOUN|'/PUNCT",
                ),
                (
                    "angle",
                    "«/PUNCT|È/AUX| |l’/DET|unica/ADJ|»/PUNCT|,/PUNCT| |perché/SCONJ| |—/PUNCT| \
                     |e-mail/NOUN| |—/PUNCT| |c’/PRON|è/AUX| |un/DET| |po’/ADV| |di/ADP| |'/PUNCT|società/NOUN|'/PUNCT",
                ),
                (
                    "accents",
                    "\"/PUNCT|E'/AUX| |l'/DET|unica/ADJ|\"/PUNCT|,/PUNCT| |perche'/SCONJ| |-/PUNCT| \
                     |e-mail/NOUN| |-/PUNCT| |c'/PRON|e'/AUX| |un/DET| |po'/ADV| |di/ADP| |'/PUNCT|societa'/NOUN|'/PUNCT",
                ),
            ],
        );
        let accents = [
            ("lì| |però| |più| |è", "li'| |pero'| |piu'| |e'"),
            ("À| |É| |Ì| |Ò| |Ù", "A'| |E'| |I'| |O'| |U'"),
        ];
        for (words, expected) in accents {
            assert_eq!(rewrite(ITALIAN, "accents", words), expected);
        }
        // Not inside a word.
        assert_eq!(rewrite(ITALIAN, "accents", "Nicolò|e| |éclair"), "Nicolo'|e| |éclair");
    }

    #[test]
    fn test_polish() {
        check(
            POLISH,
            "W/ADP| |1998/NUM| |r/NOUN|./PUNCT| |był/VERB| |w/ADP| |Łodzi/PROPN| |–/PUNCT| |z/ADP| \
             |10,5/NUM| |%/SYM|,/PUNCT| |on/PRON| |i/CCONJ| |F-16/PROPN| |też/PART",
            &[(
                "nbsp",
                "W/ADP|~|1998/NUM|~|r/NOUN|./PUNCT|~|był/VERB| |w/ADP|~|Łodzi/PROPN| |–/PUNCT| |z/ADP|~\
                 |10,5/NUM|~|%/SYM|,/PUNCT| |on/PRON| |i/CCONJ|~|F-16/PROPN|~|też/PART",
            )],
        );
        // A space at the start, and one that is no-break already.
        assert_eq!(rewrite(POLISH, "nbsp", " |Ż| |x|\u{00A0}|y"), " |Ż|~|x|~|y");
    }

    #[test]
    fn test_has_thousands() {
        let words = [
            "19.100",
            "100.000",
            "1.500.000",
            "1.500",
            "1000.000",
            "19.10",
            "19.1000",
            ".100",
        ];
        let more = ["19", "", "1a.000", "19.00a", "19.100.", "19.100.00"];
        let found: Vec<&str> =
            words.into_iter().chain(more).filter(|word| has_thousands(word)).collect();
        assert_eq!(found, ["19.100", "100.000", "1.500.000"]);
    }

    #[test]
    fn test_indonesian() {
        let failures: Vec<String> = [
            ("naik/VERB| |7,3/NUM| |persen/NOUN|./PUNCT", "naik/VERB| |7,3/NUM|%/SYM|./PUNCT"),
            ("5| |persen| |dari| |10|%", "5|%| |dari| |10|%"),
            // Not after a number.
            ("beberapa| |persen| |saja", "beberapa| |persen| |saja"),
            ("5|persen", "5|persen"),
            ("5|,|persen", "5|,|persen"),
            ("persen", "persen"),
        ]
        .into_iter()
        .map(|(sentence, expected)| (rewrite(INDONESIAN, "percent", sentence), expected))
        .filter(|(rewritten, expected)| rewritten != expected)
        .map(|(rewritten, expected)| format!("{rewritten}, not {expected}"))
        .collect();
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
