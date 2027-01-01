//! The text and the tags of the Marathi treebanks (issue #455).
//!
//! UD Marathi-CMUPAN has a space on both sides of every mark, cuts an
//! abbreviation from its period in some places only, and leaves quotation marks
//! and hyphens inside some words. Its tags differ from those of UD Marathi-UFAL
//! in small words: `आणि` (and) is a `SCONJ`, a demonstrative before a noun a
//! `PRON`, and `आहे` (is) an `AUX` in some places and a `VERB` in others. The
//! marks get their place here, and the words the tags that UD means for them,
//! which are those of UFAL.

use litsea::Upos;

use super::conllu::{Sentence, Word};

/// The abbreviations that the treebank cuts from their period in some places:
/// titles (`श्री.`, `डॉ.`) and initials of names. The names of the letters of the
/// Latin alphabet are initials, too. `scripts/corpus/corpus_marathi.py` knows
/// these and more.
const ABBREVIATIONS: &[&str] = &[
    "श्री",
    "ता",
    "प्रा",
    "ऍड",
    "सौ",
    "व्ही",
    "कै",
    "मा",
    "न्या",
    "कॉ",
    "ऍड्",
    "दै",
    "मो",
    "एड",
    "डॉ",
    "पं",
    "स्व",
    "कु",
    "रा",
    "ग",
    "द",
    "वि",
    "ब",
    "बा",
    "गो",
    "भा",
    "शां",
    "प",
    "पीएच",
    "कि",
    "ए",
    "बी",
    "सी",
    "डी",
    "ई",
    "एफ",
    "जी",
    "एच",
    "आय",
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
    "डब्ल्यू",
    "एक्स",
    "वाय",
    "झेड",
];

/// Words that are often typed with a colon for their visarga (`स्वत:` for `स्वतः`).
const VISARGA_WORDS: &[&str] = &[
    "सामान्यत",
    "मुख्यत",
    "विशेषत",
    "स्वत",
    "साधारणत",
    "सर्वसाधारणत",
    "मूळत",
    "मूलत",
    "प्रथमत",
    "क्रमश",
    "जन्मत",
    "तत्त्वत",
    "निसर्गत",
    "संभाव्यत",
    "संभवत",
    "प्रमुखत",
    "अंशत",
    "पूर्णत",
    "वस्तुत",
    "प्राय",
    "पुन",
    "अक्षरश",
    "शब्दश",
];

/// And, or, but.
const CONJUNCTIONS: &[&str] =
    &["आणि", "व", "किंवा", "अथवा", "वा", "पण", "परंतु", "अन्", "अन्\u{200C}", "नि", "तसेच"];

/// This and such.
const DEMONSTRATIVES: &[&str] = &[
    "या",
    "हा",
    "ही",
    "हे",
    "ह्या",
    "त्या",
    "असे",
    "अशी",
    "असा",
    "अशा",
    "अशाच",
    "याच",
    "हाच",
    "हीच",
];

/// Very, most, more.
const INTENSIFIERS: &[&str] = &[
    "सर्वात",
    "सर्वांत",
    "खूप",
    "खूपच",
    "अत्यंत",
    "अतिशय",
    "फार",
    "फारच",
    "सर्वाधिक",
    "अधिक",
    "आणखी",
    "एकदम",
    "अगदी",
    "बरेच",
    "बरीच",
];

/// The finite forms of `to be` and of `not to be`.
const TO_BE: &[&str] = &[
    "आहे",
    "आहेत",
    "आहेस",
    "आहोत",
    "आहात",
    "होता",
    "होती",
    "होत्या",
    "होते",
    "होतास",
    "होतीस",
    "होतं",
    "असते",
    "असतो",
    "असतात",
    "असती",
    "असतं",
    "असेल",
    "असतील",
    "असत",
    "नाही",
    "नाहीत",
    "नाहीस",
    "नव्हता",
    "नव्हती",
    "नव्हते",
    "नव्हत्या",
    "नव्हतं",
    "नसतं",
    "नसते",
    "नसतो",
    "नसतात",
    "नसे",
    "नसेल",
];

/// Here and there, where, when and how, and about.
const ADVERBS: &[&str] = &[
    "येथे",
    "तेथे",
    "इथे",
    "तिथे",
    "जेथे",
    "जिथे",
    "कुठे",
    "कोठे",
    "कधी",
    "केव्हा",
    "कसे",
    "कसा",
    "कशी",
    "कसं",
    "सुमारे",
];

/// The titles before a name.
const TITLES: &[&str] =
    &["श्री.", "डॉ.", "प्रा.", "ऍड.", "सौ.", "कै.", "पं.", "न्या.", "कॉ.", "स्व.", "कु."];

/// Gives the marks of a sentence their place and its words their tags.
///
/// A sentence with a word that is tagged as a mark is left out: nothing tells
/// what the word is.
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    let is_mistake = |word: &Word| word.tag == Upos::PUNCT && has_letters(&word.text);
    if sentence.words.iter().any(is_mistake) {
        return None;
    }
    let mut words = join_endings(sentence.words);
    for word in &mut words {
        // What is left of a link of a wiki
        if let Some(text) = word.text.strip_prefix("[[") {
            word.text = text.to_string();
        }
    }
    words.retain(|word| !word.text.is_empty());
    let has_marks_in_place = has_marks_in_place(&words);
    let mut words = join_marks(words);
    if !has_marks_in_place {
        words = join_numbers(words);
        attach_marks(&mut words);
    }
    let mut parts = Vec::with_capacity(words.len());
    for word in words {
        cut(word, &mut parts);
    }
    for word in &mut parts {
        word.tag = tag(word);
    }
    Some(Sentence {
        words: parts,
        ..sentence
    })
}

/// Joins a word with the endings that UD Marathi-UFAL cuts from it (`त्या` `च्या`).
///
/// UFAL writes them as one token with several words, which are all at the line of
/// the token. UD Marathi-CMUPAN does not cut them (`त्याच्या/PRON`), and the first
/// of them has the tag of the whole.
fn join_endings(words: Vec<Word>) -> Vec<Word> {
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for word in words {
        match result.last_mut() {
            Some(last) if last.line == word.line => {
                last.text.push_str(&word.text);
                last.space_after = word.space_after;
            }
            _ => result.push(word),
        }
    }
    result
}

/// Returns whether the marks of a sentence are written together with the word before
/// them, as in most of UD Marathi-UFAL. In UD Marathi-CMUPAN, a space is before them.
fn has_marks_in_place(words: &[Word]) -> bool {
    let has_mark_after = |has_space: bool| {
        words.windows(2).any(|pair| {
            pair[0].space_after == has_space
                && matches!(pair[1].text.as_str(), "." | "," | "?" | "!")
        })
    };
    has_mark_after(false) && !has_mark_after(true)
}

/// Joins an abbreviation with its period (`श्री` `.`), a word with the colon that
/// stands for its visarga (`स्वत` `:`), and the hyphens of a dash (`-` `-`).
///
/// A period after the last word of a sentence ends it, and stays a word.
fn join_marks(words: Vec<Word>) -> Vec<Word> {
    let last = words.iter().rposition(|word| has_letters(&word.text)).unwrap_or(0);
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for (index, word) in words.into_iter().enumerate() {
        let before = result.last().map_or("", |before| before.text.as_str());
        let is_part = match word.text.as_str() {
            "." => index < last && ABBREVIATIONS.contains(&before),
            ":" => VISARGA_WORDS.contains(&before),
            "-" => before.ends_with('-'),
            _ => false,
        };
        match result.last_mut() {
            Some(before) if is_part => {
                before.text.push_str(&word.text);
                before.space_after = word.space_after;
            }
            _ => result.push(word),
        }
    }
    result
}

/// Joins the parts of a number with a decimal point (`११` `.` `४६`), of one with a
/// thousands separator (`३` `,` `८२०`), and of a percentage (`३५` `%`).
fn join_numbers(words: Vec<Word>) -> Vec<Word> {
    let is_number = |word: &Word| word.text.chars().all(is_digit);
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    for word in words {
        result.push(word);
        let joined = match result.as_slice() {
            [.., number, mark, rest] if is_number(number) && is_number(rest) => {
                match mark.text.as_str() {
                    "." => 2,
                    "," if rest.text.chars().count() == 3 => 2,
                    _ => 0,
                }
            }
            [.., number, mark] if number.text.ends_with(is_digit) && mark.text == "%" => 1,
            _ => 0,
        };
        for part in result.split_off(result.len() - joined) {
            let number = result.last_mut().expect("the number is before its parts");
            number.text.push_str(&part.text);
            number.space_after = part.space_after;
        }
    }
    result
}

/// The word that a mark is written together with.
enum Side {
    Before,
    After,
}

/// Takes away the space between a mark and the word that it is written together
/// with.
///
/// Straight quotation marks open and close in turn, and two of one kind in a row
/// (`"` `"`) are one mark. One of a pair can be a part of a word (`"` `सकाळ'ला`),
/// and can be another mark than the first: where the text has both, `"` opens and
/// `'` closes. A quotation can also begin in the sentence before.
fn attach_marks(words: &mut [Word]) {
    let last = words.iter().rposition(|word| has_letters(&word.text)).unwrap_or(0);
    let mut is_open = false;
    for index in 0..words.len() {
        let text = words[index].text.as_str();
        let before = index.checked_sub(1).map_or("", |before| words[before].text.as_str());
        let side = match text {
            "." | "," | ";" | ":" | "?" | "!" | ")" | "]" | "}" | "’" | "”" | "…" | ".."
            | "..." => Side::Before,
            "(" | "[" | "{" | "‘" | "“" => Side::After,
            "\"" | "'" | "``" | "`" | "''" => {
                let is_second = text == before;
                let ends_earlier_one = index > last
                    || matches!(before, "?" | "!")
                    || text.starts_with('\'') && matches!(before, "." | ",");
                if !is_second {
                    is_open = !is_open && !ends_earlier_one;
                }
                if is_open { Side::After } else { Side::Before }
            }
            _ => {
                // `"सकाळ'ला` has both marks of a pair.
                is_open ^= text.matches(['"', '\'']).count() % 2 == 1;
                continue;
            }
        };
        match side {
            Side::Before if index > 0 => words[index - 1].space_after = false,
            Side::Before => {}
            Side::After => words[index].space_after = false,
        }
    }
    for word in words {
        match word.text.as_str() {
            "``" => word.text = "\"".to_string(),
            "`" => word.text = "'".to_string(),
            _ => {}
        }
    }
}

/// Cuts a word at the quotation marks and the hyphens in it, and from the periods
/// before or after it.
///
/// # Arguments
/// * `word` - The word.
/// * `words` - Where its parts go.
fn cut(word: Word, words: &mut Vec<Word>) {
    if !has_letters(&word.text) {
        words.push(word);
        return;
    }
    let parts = parts(&word.text);
    let last = parts.len() - 1;
    for (index, part) in parts.iter().enumerate() {
        // `सकाळ'ला`: a name in quotation marks and its ending
        let is_ending = index > 1
            && parts[index - 1].starts_with(is_quotation_mark)
            && has_letters(parts[index - 2]);
        words.push(Word {
            text: part.to_string(),
            tag: if !has_letters(part) {
                Upos::PUNCT
            } else if is_ending {
                Upos::ADP
            } else {
                word.tag
            },
            space_after: index == last && word.space_after,
            ..word.clone()
        });
    }
}

/// Returns the parts of a word: its quotation marks, its hyphens between letters
/// or digits, two or more periods, and what is between them.
fn parts(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let next = at + c.len_utf8();
        let end = match c {
            '-' | '–' if at > 0 && text[next..].starts_with(char::is_alphanumeric) => next,
            '.' if text[next..].starts_with('.') => {
                text.len() - text[at..].trim_start_matches('.').len()
            }
            c if is_quotation_mark(c) => next,
            _ => {
                at = next;
                continue;
            }
        };
        parts.extend([&text[start..at], &text[at..end]]);
        start = end;
        at = end;
    }
    parts.push(&text[start..]);
    parts.retain(|part| !part.is_empty());
    parts
}

/// Returns the tag of a word, by the word, its tag and its relation in the
/// treebank.
fn tag(word: &Word) -> Upos {
    let text = word.text.as_str();
    let is_one_of = |words: &[&str]| words.contains(&text);
    let has_relation = |relation: &str| word.relation.split(':').next() == Some(relation);
    if text.starts_with(is_digit) {
        return if is_ordinal(text) { Upos::ADJ } else { Upos::NUM };
    }
    match word.tag {
        Upos::SCONJ if is_one_of(CONJUNCTIONS) => Upos::CCONJ,
        // `मात्र` is an adverb, too (only).
        Upos::SCONJ if text == "मात्र" && has_relation("cc") => Upos::CCONJ,
        Upos::PRON if has_relation("det") => Upos::DET,
        Upos::ADP if is_one_of(DEMONSTRATIVES) => Upos::DET,
        // `यांच्या`, a pronoun after a name that gives it an ending
        Upos::ADP if text.starts_with("यां") => Upos::PRON,
        Upos::PART if is_one_of(INTENSIFIERS) => Upos::ADV,
        Upos::DET | Upos::ADJ if is_one_of(INTENSIFIERS) && has_relation("advmod") => Upos::ADV,
        // The word that makes a question
        Upos::ADP | Upos::PRON if text == "का" => Upos::ADV,
        Upos::VERB | Upos::PART | Upos::ADV if is_one_of(TO_BE) => Upos::AUX,
        _ if is_one_of(ADVERBS) => Upos::ADV,
        _ if is_one_of(TITLES) => Upos::PROPN,
        tag => tag,
    }
}

/// Returns whether a number with letters is an ordinal one: `१२व्या` (twelfth), and
/// from first to fourth `१ला`, `२रा`, `३री`, `४था`. `१९९१ला` is "in 1991".
fn is_ordinal(text: &str) -> bool {
    let ending = text.trim_start_matches(is_digit);
    let number = &text[..text.len() - ending.len()];
    match number {
        "१" | "1" => ["ला", "ली", "ले", "ल्या"].contains(&ending),
        "२" | "2" | "३" | "3" => ["रा", "री", "रे", "ऱ्या", "र्‍या"].contains(&ending),
        "४" | "4" => ["था", "थी", "थे", "थ्या"].contains(&ending),
        _ => ["व्या", "वा", "वी", "वे"].contains(&ending),
    }
}

fn has_letters(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
}

fn is_quotation_mark(c: char) -> bool {
    matches!(c, '"' | '\'' | '‘' | '’' | '“' | '”' | '`')
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || ('०'..='९').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::conllu::sentences;
    use crate::corpus::testing::{check_mend, mended};

    /// What is right in the treebanks stays, as most of UD Marathi-UFAL is.
    #[test]
    fn test_words_that_stay() {
        for text in [
            "तो/PRON घरी/NOUN गेला/VERB|./PUNCT",
            "आई/NOUN|-/PUNCT|वडील/NOUN ३५%/NUM १२.५/NUM कि.मी./NOUN",
            "दु:ख/NOUN (|क/NOUN|)|, '|ख/NOUN|'",
            // The marks have their places, and the numbers are two.
            "तो/PRON म्हणाला/VERB|, '|ख/NOUN|' १/NUM|, २००/NUM|./PUNCT",
            "नाही/INTJ|, तर/SCONJ मात्र/SCONJ",
        ] {
            assert_eq!(mended(mend, text), text);
        }
    }

    #[test]
    fn test_marks_lose_their_spaces() {
        check_mend(
            mend,
            &[
                ("क , ख ; ग : घ ?", "क|, ख|; ग|: घ|?"),
                ("( क ) [ ख ] { ग } !", "(|क|) [|ख|] {|ग|}|!"),
                ("क … ख .. ग ...", "क|… ख|.. ग|..."),
                ("‘ क ’ “ ख ”", "‘|क|’ “|ख|”"),
                // Straight ones open and close in turn.
                ("क \" ख ग \" घ ' च '", "क \"|ख ग|\" घ '|च|'"),
                ("`` क '' ख ` ग '", "\"|क|'' ख '|ग|'"),
                // The other one of the pair is a part of a word, or both are.
                ("\" क'ला ख \" ग \"", "\"|क|'/PUNCT|ला/ADP ख \"|ग|\""),
                ("'क ख ' ग", "'/PUNCT|क ख|' ग"),
                ("'क'ला \" ख \" ग", "'/PUNCT|क|'/PUNCT|ला/ADP \"|ख|\" ग"),
                // Two of one kind are one mark.
                ("क , \" \" ख . ' '", "क|, \"|\"|ख|.|'|'"),
                // They end a quotation that began in the sentence before.
                ("क . '", "क|.|'"),
                ("क . \" )", "क|.|\"|)"),
                ("क , ' ख \" ग \" घ", "क|,|' ख \"|ग|\" घ"),
                ("क ? \" ख", "क|?|\" ख"),
                // After a comma and inside a sentence, `\"` begins one.
                ("क , \" ख \"", "क|, \"|ख|\""),
                // Some of them have their place.
                ("क , ख|.", "क|, ख|."),
                // A dash and a hyphen keep them, and so does a mark at the start.
                ("क - ख", "क - ख"),
                (", क", ", क"),
            ],
        );
    }

    #[test]
    fn test_words_are_cut_at_their_marks() {
        check_mend(
            mend,
            &[
                ("'सकाळ'ला/PROPN", "'/PUNCT|सकाळ/PROPN|'/PUNCT|ला/ADP"),
                ("‘क’च्या/NOUN", "‘/PUNCT|क/NOUN|’/PUNCT|च्या/ADP"),
                ("सकाळ\"ला/PROPN 'सकाळ/PROPN", "सकाळ/PROPN|\"/PUNCT|ला/ADP '/PUNCT|सकाळ/PROPN"),
                (
                    "''सकाळ/PROPN छुरी'चे\"/NOUN",
                    "'/PUNCT|'/PUNCT|सकाळ/PROPN छुरी/NOUN|'/PUNCT|चे/ADP|\"/PUNCT",
                ),
                ("दोन-तीन/NUM", "दोन/NUM|-/PUNCT|तीन/NUM"),
                ("घरी–दारी/NOUN", "घरी/NOUN|–/PUNCT|दारी/NOUN"),
                ("२०१३-१४/NUM", "२०१३/NUM|-/PUNCT|१४/NUM"),
                ("पण.../SCONJ ...पण/SCONJ", "पण/CCONJ|.../PUNCT .../PUNCT|पण/CCONJ"),
                // Before the first letter and after the last, a hyphen stays.
                ("-क/NOUN क-/NOUN", "-क/NOUN क-/NOUN"),
                ("क -- ख ...", "क -- ख|..."),
            ],
        );
    }

    #[test]
    fn test_numbers_are_joined() {
        check_mend(
            mend,
            &[
                ("११/NUM . ४६/NUM टक्के", "११.४६/NUM टक्के"),
                ("५ . ३०/NOUN .", "५.३०/NUM|."),
                ("३५/NUM % व ११ . ४६ %", "३५%/NUM व ११.४६%/NUM"),
                ("क %", "क %"),
                ("११ . ४६/NUM|क ख", "११.४६/NUM|क ख"),
                ("३ , ८२०/NUM मीटर", "३,८२०/NUM मीटर"),
                // A list, and a number that a word follows
                ("१/NUM , २/NUM व", "१/NUM|, २/NUM व"),
                ("१९९७/NUM , १९९८/NUM", "१९९७/NUM|, १९९८/NUM"),
                ("२/NUM . ३रा/NUM", "२/NUM|. ३रा/ADJ"),
                ("क . ३/NUM", "क|. ३/NUM"),
            ],
        );
    }

    #[test]
    fn test_words_are_joined_with_their_marks() {
        check_mend(
            mend,
            &[
                ("श्री . पाटील", "श्री./PROPN पाटील"),
                ("एस|. टी|.|ने", "एस. टी.|ने"),
                // What a wiki has left before a mark and before a word
                ("घर [[.", "घर|."),
                ("[[श्री . घर", "श्री./PROPN घर"),
                ("घर [[ तो .", "घर तो|."),
                // Another word, and the last period of a sentence.
                ("घर . तो", "घर|. तो"),
                ("तो जी .", "तो जी|."),
                ("तो जी . \" )", "तो जी|.|\"|)"),
                // A colon for a visarga, and another one.
                ("स्वत/PRON : घरी", "स्वत:/PRON घरी"),
                ("घरी : तो", "घरी|: तो"),
                // The two hyphens of a dash.
                ("तो - - घरी - तो", "तो -- घरी - तो"),
            ],
        );
    }

    /// A token with several words (`त्या` + `च्या`) is one word, as the other treebank
    /// has it.
    #[test]
    fn test_endings_are_joined() {
        let rows = "1-2\tत्याच्या\t_\t_\t_\t_\t_\t_\t_\t_\n\
                    1\tत्या\t_\tPRON\t_\t_\t_\t_\t_\t_\n\
                    2\tच्या\t_\tADP\t_\t_\t_\t_\t_\t_\n\
                    3-4\tघरी\t_\t_\t_\t_\t_\t_\t_\tSpaceAfter=No\n\
                    3\tघर\t_\tNOUN\t_\t_\t_\t_\t_\t_\n\
                    4\tई\t_\tADP\t_\t_\t_\t_\t_\t_\n\
                    5\t.\t_\tPUNCT\t_\t_\t_\t_\t_\t_\n";
        let sentence = mend(sentences(rows).unwrap().remove(0)).unwrap();
        let words: Vec<(&str, Upos, bool)> =
            sentence.words.iter().map(|w| (&*w.text, w.tag, w.space_after)).collect();
        assert_eq!(
            words,
            [
                ("त्याच्या", Upos::PRON, true),
                ("घरी", Upos::NOUN, false),
                (".", Upos::PUNCT, true)
            ]
        );
    }

    #[test]
    fn test_tags() {
        check_mend(
            mend,
            &[
                ("आणि/SCONJ व/SCONJ की/SCONJ", "आणि/CCONJ व/CCONJ की/SCONJ"),
                ("या/ADP यांच्या/ADP घरी/ADP", "या/DET यांच्या/PRON घरी/ADP"),
                ("सर्वात/PART च/PART", "सर्वात/ADV च/PART"),
                ("का/ADP का/PRON का/NOUN", "का/ADV का/ADV का/NOUN"),
                ("आहे/VERB नाही/PART होते/ADV गेले/VERB", "आहे/AUX नाही/AUX होते/AUX गेले/VERB"),
                ("येथे/NOUN कसे/PRON सुमारे/ADP", "येथे/ADV कसे/ADV सुमारे/ADV"),
                ("डॉ./NOUN कि.मी./NOUN", "डॉ./PROPN कि.मी./NOUN"),
                (
                    "१२व्या/NOUN 12वा/NUM १९८०मध्ये/NOUN १२/ADJ",
                    "१२व्या/ADJ 12वा/ADJ १९८०मध्ये/NUM १२/NUM",
                ),
                (
                    "१ला/NUM 2रे/NUM ३री/NUM ४थ्या/NUM १९९१ला/NUM १२ला/NUM १रा/NUM",
                    "१ला/ADJ 2रे/ADJ ३री/ADJ ४थ्या/ADJ १९९१ला/NUM १२ला/NUM १रा/NUM",
                ),
            ],
        );
    }

    /// The tags that the relation of a word decides.
    #[test]
    fn test_tags_by_relation() {
        let mut failures = Vec::new();
        for (text, tag_before, relation, expected) in [
            ("हे", Upos::PRON, "det", Upos::DET),
            ("हे", Upos::PRON, "det:poss", Upos::DET),
            ("हे", Upos::PRON, "nsubj", Upos::PRON),
            ("हे", Upos::NOUN, "det", Upos::NOUN),
            ("मात्र", Upos::SCONJ, "cc", Upos::CCONJ),
            ("मात्र", Upos::SCONJ, "mark", Upos::SCONJ),
            ("खूप", Upos::DET, "advmod", Upos::ADV),
            ("अधिक", Upos::ADJ, "advmod", Upos::ADV),
            ("अधिक", Upos::ADJ, "amod", Upos::ADJ),
            ("अन्य", Upos::ADJ, "advmod", Upos::ADJ),
        ] {
            let word = Word {
                text: text.to_string(),
                tag: tag_before,
                space_after: true,
                lemma: String::new(),
                xpos: String::new(),
                features: String::new(),
                relation: relation.to_string(),
                line: 1,
            };
            let got = tag(&word);
            if got != expected {
                failures.push(format!("{text}/{tag_before} {relation}: {got}, not {expected}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// Nothing tells what a word is that the treebank takes for a mark.
    #[test]
    fn test_a_word_tagged_as_a_mark_leaves_the_sentence_out() {
        let sentence = |text: &str, tag| Sentence {
            words: vec![Word {
                text: text.to_string(),
                tag,
                space_after: true,
                lemma: String::new(),
                xpos: String::new(),
                features: String::new(),
                relation: String::new(),
                line: 1,
            }],
            starts_paragraph: false,
        };
        assert_eq!(mend(sentence("साठी", Upos::PUNCT)), None);
        assert!(mend(sentence("साठी", Upos::ADP)).is_some());
        assert!(mend(sentence("…", Upos::PUNCT)).is_some());
    }
}
