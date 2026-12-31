//! One way to cut the words of the Arabic treebank (issue #540).
//!
//! UD Arabic-PUD cuts a few forms in two ways: the preposition of `بما` ("with
//! what") is a word of its own in some places, and that of `فيما` and `مما` is
//! not in most. The words are cut here as most of its places have them, or as
//! UD Arabic-PADT has them where PUD is undecided. An abbreviation keeps its
//! period, as in the other languages. The tags of the other words stay.

use litsea::Upos;

use super::conllu::{Sentence, Word};

/// Cuts the words of a sentence in one way. No sentence is left out.
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    let mut words = Vec::with_capacity(sentence.words.len());
    for word in sentence.words {
        cut(word, &mut words);
    }
    Some(Sentence {
        words: join(words),
        ..sentence
    })
}

/// Cuts a word that has several in it, and adds its parts to `words`.
fn cut(word: Word, words: &mut Vec<Word>) {
    let parts = parts(&word.text, word.tag);
    let last = parts.len() - 1;
    words.extend(parts.into_iter().enumerate().map(|(n, (text, tag))| Word {
        text: text.to_string(),
        tag,
        space_after: n == last && word.space_after,
        ..word.clone()
    }));
}

/// Returns the words that a word of the treebank has in it, with their tags:
/// `بما`, a number and what is attached to it (`الـ84`, `1973م`), words with a
/// mark between them (`الواي-فاي`), and a word and a quotation mark (`"ريديت`).
///
/// # Arguments
/// * `text` - The word.
/// * `tag` - Its tag.
fn parts(text: &str, tag: Upos) -> Vec<(&str, Upos)> {
    if text == "بما" {
        return vec![("ب", Upos::ADP), ("ما", Upos::PRON)];
    }
    let is_mark = |c| matches!(c, '-' | '–' | '/' | '"');
    let mut parts = Vec::new();
    let (mut rest, mut before) = (text, None);
    for (at, c) in text.char_indices() {
        let is_cut = before.is_some_and(|before| {
            // `--` is one mark.
            (before != c && (is_mark(before) || is_mark(c)))
                || (is_digit(before) && is_letter(c))
                || (is_letter(before) && is_digit(c))
        });
        if is_cut {
            let (part, others) = rest.split_at(at - (text.len() - rest.len()));
            parts.push(part);
            rest = others;
        }
        before = Some(c);
    }
    if parts.is_empty() {
        return vec![(text, tag)];
    }
    parts.push(rest);
    let mut words = Vec::new();
    // In a name (`ب12`), only the article is a word.
    let has_clitics = tag == Upos::NUM || parts[0].starts_with("ال");
    if let Some(clitics) = clitics(parts[0]).filter(|_| has_clitics) {
        words = clitics;
        parts.remove(0);
    }
    let tag = |part: &str| match part {
        _ if part.starts_with(is_mark) => Upos::PUNCT,
        _ if part.starts_with(is_digit) => Upos::NUM,
        // An era (`م`, `هـ`) or a unit of measure.
        _ if tag == Upos::NUM => Upos::NOUN,
        _ => tag,
    };
    words.extend(parts.into_iter().map(|part| (part, tag(part))));
    words
}

/// Returns the words of what is written before a number and together with it
/// (`الـ`, `بـ`, `وال`): a conjunction, a preposition and the article, or some of
/// them. `None` if the text is something else. A tatweel stays with the last word.
fn clitics(text: &str) -> Option<Vec<(&str, Upos)>> {
    let mut words = Vec::new();
    let mut rest = text;
    let mut take = |forms: &[&str], tag| {
        let Some(form) = forms.iter().find(|form| rest.starts_with(**form)) else {
            return false;
        };
        let others = &rest[form.len()..];
        // The tatweel at the end
        let others = if others.chars().all(|c| c == 'ـ') { "" } else { others };
        words.push((&rest[..rest.len() - others.len()], tag));
        rest = others;
        true
    };
    let _ = take(&["و"], Upos::CCONJ) || take(&["ف"], Upos::PART);
    if take(&["ل"], Upos::ADP) {
        // The article has no alef after ل.
        take(&["ل"], Upos::DET);
    } else {
        let _ = take(&["ب", "ك"], Upos::ADP);
        take(&["ال"], Upos::DET);
    }
    rest.is_empty().then_some(words)
}

/// Joins the parts of a word that no space separates: `في|ما` and `م|ما`,
/// periods that follow each other, and an abbreviation or an initial with its
/// periods (`ق|.|م|.`, `د|.`, `J|.`).
fn join(words: Vec<Word>) -> Vec<Word> {
    // The words after the last one with a letter or a digit are marks. A period
    // among them ends the sentence, and stays a word.
    let end = words.iter().rposition(|word| word.text.contains(char::is_alphanumeric));
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for (index, word) in words.iter().enumerate() {
        let tag = match &result[..] {
            [before @ .., last] if !last.space_after => {
                let after = if Some(index) < end { &words[index + 1..] } else { &[] };
                joined(before.last(), last, word, after)
            }
            _ => None,
        };
        match (tag, result.last_mut()) {
            (Some(tag), Some(last)) => {
                last.text.push_str(&word.text);
                last.tag = tag;
                last.space_after = word.space_after;
            }
            _ => result.push(word.clone()),
        }
    }
    result
}

/// Returns the tag of the word that two words without a space between them are,
/// or `None` if they are two.
///
/// # Arguments
/// * `before` - The word before them.
/// * `first`, `second` - The two words.
/// * `after` - The words after them, none if they are only marks.
fn joined(before: Option<&Word>, first: &Word, second: &Word, after: &[Word]) -> Option<Upos> {
    let is_periods = |text: &str| text.chars().all(|c| c == '.');
    if is_periods(&first.text) && is_periods(&second.text) {
        return Some(Upos::PUNCT);
    }
    if matches!(&*first.text, "في" | "م") && second.text == "ما" {
        return Some(Upos::ADP);
    }
    let mut letters = first.text.split_terminator('.').map(single_letter);
    let letter = letters.next()??;
    if !letters.all(|letter| letter.is_some()) {
        return None;
    }
    // Letters with a period that are no initial of a name: Dr., Prof., Eng.,
    // page, died, and the era BC (`ق. م.`).
    let is_title = matches!(letter, 'د' | 'أ' | 'م' | 'ص' | 'ت' | 'ق');
    // A letter that is a pronoun (`رأيت|ك|.`) follows its word without a space.
    // A title does so only after a conjunction or a preposition (`و|د|.`).
    let is_attached = |w: &Word| !w.space_after && w.text.ends_with(char::is_alphabetic);
    if before.is_some_and(|w| is_attached(w) && !(is_title && clitics(&w.text).is_some())) {
        return None;
    }
    // A letter that no word goes on after (`م|.|و|قال`)
    let is_part = |word: &Word, next: Option<&Word>| {
        let goes_on = next.is_some_and(|next| next.text.starts_with(is_letter));
        single_letter(&word.text).is_some() && (word.space_after || !goes_on)
    };
    let is_several = first.text.contains('.');
    let is_joined = if second.text == "." && !first.text.ends_with('.') {
        // The next letter of the abbreviation, or a word that the initial can
        // stand before. A letter after a number is the era of a year (`1973 م.`),
        // after which a sentence ends.
        let is_next = |c| match is_letter(letter) {
            true => is_letter(c) || is_digit(c),
            false => c.is_ascii_uppercase(),
        };
        let is_era = before.is_some_and(|before| before.text.starts_with(is_digit));
        // `ق. م.`, with a space
        let is_bc = letter == 'ق' && after.first().is_some_and(|after| after.text == "م");
        after.first().is_some_and(|next| {
            is_several
                || is_bc
                || (!second.space_after && is_part(next, after.get(1)))
                || (!is_era && !first.text.ends_with('ـ') && next.text.starts_with(is_next))
        })
    } else {
        first.text.ends_with('.') && is_part(second, after.first())
    };
    let is_noun = is_letter(letter) && (is_several || second.text != "." || is_title);
    is_joined.then_some(if is_noun { Upos::NOUN } else { Upos::PROPN })
}

/// Returns the letter that is all of a text, one of Arabic, which can have a
/// tatweel after it (`هـ`), or a capital letter.
fn single_letter(text: &str) -> Option<char> {
    let mut chars = text.strip_suffix('ـ').unwrap_or(text).chars();
    let letter = chars.next().filter(|c| is_letter(*c) || c.is_ascii_uppercase())?;
    chars.next().is_none().then_some(letter)
}

/// Whether a character is a letter of the Arabic script, or the tatweel.
fn is_letter(c: char) -> bool {
    matches!(c, '\u{0620}'..='\u{06FF}') && c.is_alphabetic()
}

fn is_digit(c: char) -> bool {
    matches!(c, '0'..='9' | '٠'..='٩')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::check_mend;

    /// What the treebanks cut alike stays.
    #[test]
    fn test_words_that_stay() {
        for text in [
            "و|2006 9,9 1.5 99:99 35|%",
            "ل|لسلطة و|ب|كتاب|ه",
            "2013|-|2014|, ربما وبما في ما من",
            "الناس|...",
            "-/SYM ال",
            "قال --/PUNCT ثم",
        ] {
            check_mend(mend, &[(text, text)]);
        }
    }

    #[test]
    fn test_prepositions_with_ma() {
        check_mend(
            mend,
            &[
                ("بما/ADP أن", "ب/ADP|ما/PRON أن"),
                ("و|بما/ADP|, أن", "و|ب/ADP|ما/PRON|, أن"),
                ("في/ADP|ما/PRON قد", "فيما/ADP قد"),
                ("م/ADP|ما/PRON أدى", "مما/ADP أدى"),
                // Two words, with a space.
                ("في/ADP ما/PRON قد", "في/ADP ما/PRON قد"),
            ],
        );
    }

    #[test]
    fn test_numbers_are_cut_from_letters() {
        check_mend(
            mend,
            &[
                ("الـ84/NUM عاما", "الـ/DET|84/NUM عاما"),
                ("ال1,500/NUM|, الـ84/ADJ", "ال/DET|1,500/NUM|, الـ/DET|84/NUM"),
                ("1973م/NUM|.", "1973/NUM|م/NOUN|."),
                ("1430هـ/NUM ٢٠١١م/NUM", "1430/NUM|هـ/NOUN ٢٠١١/NUM|م/NOUN"),
                ("20كم/NOUN جي20/PROPN", "20/NUM|كم/NOUN جي/PROPN|20/NUM"),
                // A conjunction, a preposition and the article
                ("بـ25/NUM و2/NUM ف3/NUM", "بـ/ADP|25/NUM و/CCONJ|2/NUM ف/PART|3/NUM"),
                ("وال84/NUM كال5/NUM", "و/CCONJ|ال/DET|84/NUM ك/ADP|ال/DET|5/NUM"),
                ("ولـ84/NUM لل84/NUM", "و/CCONJ|لـ/ADP|84/NUM ل/ADP|ل/DET|84/NUM"),
                // Something else before a number, and a vitamin.
                ("بس4/NUM ب12/PROPN", "بس/NOUN|4/NUM ب/PROPN|12/NUM"),
                // Letters of another script.
                ("V6 3D CO2/PROPN", "V6 3D CO2/PROPN"),
            ],
        );
    }

    #[test]
    fn test_marks_are_words() {
        check_mend(
            mend,
            &[
                ("الواي-فاي/NOUN في", "الواي/NOUN|-/PUNCT|فاي/NOUN في"),
                ("2013-2014 2–3|,", "2013/NUM|-/PUNCT|2014/NUM 2/NUM|–/PUNCT|3/NUM|,"),
                ("2013--2014", "2013/NUM|--/PUNCT|2014/NUM"),
                (
                    "تموز/يوليو/PROPN 22/3/2005/NUM",
                    "تموز/PROPN|//PUNCT|يوليو/PROPN 22/NUM|//PUNCT|3/NUM|//PUNCT|2005/NUM",
                ),
                ("\"ريديت/PROPN الامتياز\"/NOUN|.", "\"/PUNCT|ريديت/PROPN الامتياز/NOUN|\"/PUNCT|."),
            ],
        );
    }

    #[test]
    fn test_periods_are_one_word() {
        check_mend(
            mend,
            &[
                ("الناس|./PUNCT|./PUNCT|./PUNCT عرفوا", "الناس|.../PUNCT عرفوا"),
                ("الناس|./PUNCT|./PUNCT", "الناس|../PUNCT"),
                ("الناس|./PUNCT ./PUNCT", "الناس|./PUNCT ./PUNCT"),
            ],
        );
    }

    #[test]
    fn test_abbreviations_keep_their_periods() {
        check_mend(
            mend,
            &[
                ("د|./PUNCT أحمد", "د./NOUN أحمد"),
                ("(|د|./PUNCT|أحمد", "(|د./NOUN|أحمد"),
                ("ص|./PUNCT 25", "ص./NOUN 25"),
                ("أ|./PUNCT محمد", "أ./NOUN محمد"),
                ("م|./PUNCT محمد", "م./NOUN محمد"),
                ("(|ت|./PUNCT 1950", "(|ت./NOUN 1950"),
                ("ق|./PUNCT|م|./PUNCT في", "ق.م./NOUN في"),
                ("عام 5 ق|./PUNCT|م في", "عام 5 ق.م/NOUN في"),
                ("ق.م|./PUNCT في", "ق.م./NOUN في"),
                ("أ|./PUNCT|د|./PUNCT أحمد", "أ.د./NOUN أحمد"),
                // After a conjunction and a preposition, and with a space inside.
                ("و/CCONJ|د|./PUNCT سامي", "و/CCONJ|د./NOUN سامي"),
                ("و/CCONJ|ل/ADP|د|./PUNCT سامي", "و/CCONJ|ل/ADP|د./NOUN سامي"),
                ("عام 5 ق|./PUNCT م|./PUNCT في", "عام 5 ق./NOUN م./NOUN في"),
                ("عام 5ق/NUM|./PUNCT م في", "عام 5/NUM|ق./NOUN م في"),
                ("ب|./PUNCT|ت|./PUNCT في", "ب.ت./NOUN في"),
                ("عام 5 ه|./PUNCT|ش في", "عام 5 ه.ش/NOUN في"),
                ("عام 5 هـ|./PUNCT|ش في", "عام 5 هـ.ش/NOUN في"),
                ("عام 5 ق|./PUNCT|هـ في", "عام 5 ق.هـ/NOUN في"),
                // More periods than its own.
                ("ق|./PUNCT|م|./PUNCT|./PUNCT|./PUNCT في", "ق.م./NOUN|../PUNCT في"),
                ("ق.م./NOUN|./PUNCT في", "ق.م./NOUN|./PUNCT في"),
                // Initials of names.
                ("دانيال س|./PUNCT بيرت", "دانيال س./PROPN بيرت"),
                ("J|./PUNCT K|./PUNCT Rowling", "J./PROPN K./PROPN Rowling"),
                ("U|./PUNCT|S|./PUNCT في", "U.S./PROPN في"),
            ],
        );
    }

    /// A period that ends a sentence is a word: at the end of the line, after
    /// the era of a year, after a pronoun and before another script.
    #[test]
    fn test_full_stops_stay() {
        check_mend(
            mend,
            &[
                ("عام 5 ق|./PUNCT|م|./PUNCT", "عام 5 ق.م/NOUN|./PUNCT"),
                ("عام 5 ق|./PUNCT|م|./PUNCT|\"", "عام 5 ق.م/NOUN|./PUNCT|\""),
                ("عام 5 ق|./PUNCT م|./PUNCT", "عام 5 ق./NOUN م|./PUNCT"),
            ],
        );
        for text in [
            "حرف د|.",
            "حرف د|.|\"",
            "عام 1973 م|. ثم",
            "رأيت|ك|. ثم",
            "قال ل|ي|. ثم",
            "رأيت|م|. ثم",
            "عام 5 ق|. ثم",
            "عام 5 م|. م ثم",
            "عام 5 ق|. مات",
            "عام 5 م|. م|.",
            "عام 5 م|.|و|قال عمر",
            "عام 5 م./NOUN|و|قال عمر",
            "عام 5 ق.م./NOUN|و|قال عمر",
            "قرن هـ|. ثم",
            "فيتامين C|. ثم",
            "أحمد|. ثم",
            "حرف د|. J",
            "النقطة x|. J",
            "مع د.أحمد|. ثم",
        ] {
            check_mend(mend, &[(text, text)]);
        }
    }
}
