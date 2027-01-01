//! One way to cut the words of the Turkish treebanks (issue #476).
//!
//! A treebank cuts the same string in one place and not in another. UD
//! Turkish-BOUN cuts `ken` off a verb (`gelir|ken`) in 86% of the places of its
//! train split and in 11% of those of its test split, and FrameNet and Tourism
//! cut no copula off at all. A model that learns from both does neither well.
//!
//! What to cut follows the guidelines of Universal Dependencies for Turkish: a
//! copula is a word of its own after a noun or an adjective (`güzel|di`), and
//! an ending after the tense of a verb (`geliyordu`). Spelling alone does not
//! tell them apart, and neither do the tags: `fiyatı` (its price) ends as a
//! noun with a copula does. So this step needs the features of a word, which a
//! corpus no longer has.
//!
//! The endings change their vowels with the word before them, and some their
//! consonants. They are written here as in grammars: `I` is one of `ı`, `i`,
//! `u` and `ü`, `A` is `a` or `e`, `D` is `d` or `t`, and `K` is `k` or `ğ`.

use litsea::Upos;

use super::abbreviations::{TURKISH, has_stem};
use super::conllu::{Sentence, Word};

/// Cuts the words of a sentence in one way, and gives them the tags that most
/// of their places in UD Turkish-BOUN have.
///
/// # Returns
/// The sentence, or `None` for one with a word that the treebank has not
/// analyzed (`gibiydi`, tagged `X`), or for which it has another word's
/// analysis.
pub(super) fn mend(sentence: Sentence) -> Option<Sentence> {
    if sentence.words.iter().any(is_not_analyzed) {
        return None;
    }
    let words = join(attach_marks(sentence.words));
    let mut result: Vec<Word> = Vec::new();
    for word in words.into_iter().flat_map(cut_marks) {
        let is_after_dative = result.last().is_some_and(|last| last.features.contains("Case=Dat"));
        result.extend(cut_ending(word, is_after_dative));
    }
    Some(Sentence {
        words: result.into_iter().map(with_usual_tag).collect(),
        ..sentence
    })
}

/// Whether nothing tells what a word with a copula is.
fn is_not_analyzed(word: &Word) -> bool {
    let (text, lemma) = (letters(&word.text), letters(&word.lemma));
    // `birisiydi`, with the lemma `biri`
    let ends_with_copula = |place: usize, holds: fn(Copula) -> bool| {
        text.char_indices()
            .filter(|(start, _)| *start >= place)
            .any(|(start, _)| Copula::parse(&text[start..]).is_some_and(holds))
    };
    if word.tag == Upos::X {
        return text.starts_with(&lemma) && ends_with_copula(lemma.len(), |_| true);
    }
    // In UD Turkish-Tourism, some words have the lemma and the features of the
    // word next to them: `ben` (I) for `güzeldi`, before `bence`. Others have
    // those of another word: `katil` (murderer) for `katıldım` (I took part).
    let first = |word: &str| match word.chars().next() {
        // `aşık`, with the lemma `âşık`
        Some('â') => Some('A'),
        first => first,
    };
    let dots =
        |word: &str| lowercase(word).chars().filter(|c| matches!(c, 'ı' | 'i')).collect::<String>();
    let second = text.char_indices().nth(2).map_or(text.len(), |(start, _)| start);
    lemma.starts_with(char::is_alphabetic)
        && (first(&text) != first(&lemma)
            || text.len() > lemma.len()
                && text.starts_with(&lemma)
                && !dots(&word.text).starts_with(&dots(&word.lemma)))
        && !matches!(word.tag, Upos::VERB | Upos::AUX | Upos::PART)
        && ends_with_copula(second, |copula| copula != Copula::Person)
}

/// Attaches the marks of a sentence to the words next to them.
///
/// FrameNet and Tourism have a space after every word. A sentence of another
/// treebank, which says where there is none, stays as it is.
fn attach_marks(mut words: Vec<Word>) -> Vec<Word> {
    if !words.iter().all(|word| word.space_after) {
        return words;
    }
    let is_quote = |word: &Word| word.text == "\"";
    let has_pairs = words.iter().filter(|word| is_quote(word)).count() % 2 == 0;
    let mut is_open = false;
    for index in 0..words.len() {
        let (opens, closes) = match &*words[index].text {
            "\"" if has_pairs => {
                is_open = !is_open;
                (is_open, !is_open)
            }
            "(" | "%" => (true, false),
            ")" | "." | "," | "!" | "?" | "..." | ":" | ";" => (false, true),
            _ => (false, false),
        };
        words[index].space_after = !opens;
        if closes && index > 0 {
            words[index - 1].space_after = false;
        }
    }
    words
}

/// Joins the words that are one: a verb with the endings after its tense, a
/// number with its marks, an abbreviation with its period.
fn join(words: Vec<Word>) -> Vec<Word> {
    let mut result: Vec<Word> = Vec::with_capacity(words.len());
    let mut words = words.into_iter().peekable();
    while let Some(word) = words.next() {
        if let Some(last) = result.last_mut().filter(|last| !last.space_after)
            && let Some(tag) = joined_tag(last, &word, words.peek())
        {
            last.text.push_str(&word.text);
            last.tag = tag;
            last.space_after = word.space_after;
            last.features.clear();
            continue;
        }
        result.push(word);
    }
    result
}

/// Returns the tag of the word that two words without a space between them
/// are, or `None` if they are two.
///
/// # Arguments
/// * `last` - The first of them.
/// * `word` - The second.
/// * `next` - The word after them.
fn joined_tag(last: &Word, word: &Word, next: Option<&Word>) -> Option<Upos> {
    let (stem, ending) = (letters(&last.text), letters(&word.text));
    // `yok|sa` (otherwise), `öyle|yse` (then), `neden|se` (somehow) and
    // `nerede|yse` (almost) are one word, as in most of their places.
    if matches!(
        (&*stem, &*ending),
        ("yoK", "sA") | ("öylA", "ysA") | ("nADAn", "sA") | ("nArADA", "ysA")
    ) {
        return Some(Upos::ADV);
    }
    match (last.tag, word.tag) {
        (Upos::VERB | Upos::AUX, Upos::AUX) => {
            // `geliyor|du`, `olmuş|lardır`
            let is_ending = has_tense(&stem)
                // `değil|di` (was not), `mi|ydi` (was it), which the treebanks
                // mostly have as one word
                || matches!(&*lowercase(&last.text), "değil" | "mı" | "mi" | "mu" | "mü")
                // `ol|sa`, without a tense before the ending, but not
                // `koşmasından|sa`, after a case
                || matches!(Copula::parse(&ending), Some(Copula::If))
                    && !ending.starts_with('y')
                    && !last.features.contains("Case=")
                // `yap|acaktı`
                || ending.starts_with("AcAK");
            return is_ending.then_some(last.tag);
        }
        // `önem|li`, `para|sız`: an ending that makes another word.
        (Upos::NOUN | Upos::ADJ | Upos::PROPN, Upos::ADP)
            if matches!(&*ending, "lI" | "sIz" | "lIK") =>
        {
            return Some(Upos::ADJ);
        }
        // `yıl|dır`, `asır|lardır` (see [`is_time`])
        (Upos::NOUN | Upos::ADJ | Upos::PROPN, Upos::AUX | Upos::ADP)
            if is_time(&stem) && matches!(&*ending, "DIr" | "lArDIr") =>
        {
            return Some(Upos::NOUN);
        }
        // `öte|ki` (other), which is one word (see [`find_ki`]).
        (_, Upos::PART) if stem == "öDA" && ending.starts_with("KI") => return Some(last.tag),
        _ => {}
    }

    let is_digit = |c: char| c.is_ascii_digit();
    let is_mark = |c: char| matches!(c, '.' | ',');
    if word.text.starts_with(is_digit) {
        // `2.|9`, joined from `2|.|9`, `198|4`, and `%|50`
        let number = last.text.strip_suffix(is_mark).unwrap_or(&last.text);
        return (last.text == "%" || is_number(number)).then_some(Upos::NUM);
    }
    let after_mark = word.text.strip_prefix(is_mark)?;
    if is_number(&last.text) {
        // `2|.9`, `2|.|9`
        let decimals = match next {
            Some(next) if after_mark.is_empty() && !word.space_after => &next.text,
            _ => after_mark,
        };
        if decimals.starts_with(is_digit) {
            return Some(Upos::NUM);
        }
    }
    // `3|.| |madde`, `Dr|.| |Ali`
    if word.text != "." || !word.space_after {
        return None;
    }
    let next = next?.text.chars().next()?;
    let is_ordinal = last.text.bytes().all(|b| b.is_ascii_digit() || b"IVX".contains(&b));
    if is_ordinal && next.is_lowercase() {
        return Some(Upos::NUM);
    }
    // UD Turkish-BOUN has the interjection `A` for the letter before the period.
    let tag = if last.tag == Upos::INTJ { Upos::PROPN } else { last.tag };
    (!is_ordinal && has_stem(TURKISH, &last.text) && next.is_alphabetic()).then_some(tag)
}

/// Whether a word is a number: `50`, `1.250`, `%2,9`.
fn is_number(word: &str) -> bool {
    let digits = word.strip_prefix('%').unwrap_or(word);
    digits
        .split(['.', ','])
        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// Cuts a word where the treebanks mostly do so: a mark at the end of a
/// sentence before a closing one (`.|"`), and the parts of a compound with
/// hyphens (`Bağdat|-|Berlin`).
fn cut_marks(word: Word) -> Vec<Word> {
    let is_end = |c: char| matches!(c, '.' | '?' | '!' | '…');
    let closing = word.text.trim_start_matches(is_end);
    if closing.len() < word.text.len()
        && !closing.is_empty()
        && closing.chars().all(|c| matches!(c, '"' | '”' | '\'' | ')'))
    {
        let end = word.text.len() - closing.len();
        return cut_at(word, end, Upos::PUNCT).into();
    }

    let parts: Vec<&str> = word.text.split_inclusive(['-', '–']).collect();
    let starts_with = |holds: fn(char) -> bool| parts.iter().all(|part| part.starts_with(holds));
    // `e-posta`, `el-Kaide`, `İbn-i`
    let is_prefix = matches!(&*lowercase(parts[0]), "e-" | "el-" | "al-" | "ibn-");
    if is_prefix || !starts_with(char::is_alphabetic) && !starts_with(|c| c.is_ascii_digit()) {
        return vec![word];
    }
    let ends: Vec<usize> = parts.iter().map(|part| part.len()).collect();
    let mut result = Vec::new();
    let mut rest = word;
    for end in &ends[..ends.len() - 1] {
        let tag = rest.tag;
        let mark = rest.text[..*end].char_indices().next_back().expect("a hyphen").0;
        let [part, after] = cut_at(rest, mark, Upos::PUNCT);
        let [mark, after] = cut_at(after, end - mark, tag);
        result.extend([part, mark]);
        rest = after;
    }
    result.push(rest);
    result
}

/// Cuts a word in two. The part before the place keeps what the treebank says
/// of the word, and the other one gets a tag.
fn cut_at(mut word: Word, place: usize, tag: Upos) -> [Word; 2] {
    let rest = Word {
        text: word.text.split_off(place),
        tag,
        lemma: String::new(),
        xpos: String::new(),
        features: String::new(),
        relation: String::new(),
        ..word
    };
    word.space_after = false;
    [word, rest]
}

/// Cuts off the copula or the `ki` that a word ends with.
///
/// # Arguments
/// * `word` - The word.
/// * `is_after_dative` - Whether the word before it is in the dative.
fn cut_ending(word: Word, is_after_dative: bool) -> Vec<Word> {
    // `evine vardı` (arrived at home), not `var|dı` (there was)
    if is_after_dative && word.tag == Upos::VERB && letters(&word.lemma) == "vAr" {
        return vec![word];
    }

    let place = |count: usize| word.text.char_indices().nth(count).expect("a letter").0;
    if let Some(count) = find_ki(&word) {
        let place = place(count);
        return cut_at(word, place, Upos::PART).into();
    }
    if let Some((count, tag)) = find_copula(&word) {
        let place = place(count);
        return cut_at(Word { tag, ..word }, place, Upos::AUX).into();
    }
    vec![word]
}

/// Words that `ki` comes after, but for those with the ending of a place or of
/// an owner.
const BEFORE_KI: [&str; 11] = [
    "benim", "bizim", "şimdi", "önce", "sonra", "akşam", "sabah", "yıl", "sene", "zaman", "evvel",
];

/// Finds the `ki` of `evdeki` (the one in the house), `bugünkü` (today's) and
/// `evdekiler` (those in the house).
///
/// # Returns
/// How many characters are before it.
fn find_ki(word: &Word) -> Option<usize> {
    let is_noun = matches!(
        word.tag,
        Upos::NOUN | Upos::PROPN | Upos::PRON | Upos::ADJ | Upos::NUM | Upos::ADV
    );
    if !is_noun {
        return None;
    }
    let text = lowercase(&word.text);
    text.char_indices().enumerate().skip(3).find_map(|(count, (start, _))| {
        let (stem, ending) = text.split_at(start);
        let rest = ending.strip_prefix("ki").or_else(|| ending.strip_prefix("kü"))?;
        // `evdekiler`, `evdekinin`, `evdekisi`, `evdekiyle`
        let is_ending = ["ler", "n", "s", "y"].iter().any(|next| rest.starts_with(next));
        // After the ending of a place or of an owner, and after some words, most
        // of them for a time. `öteki` (other), `çünkü` (because) and `posteki`
        // (sheepskin) are one word.
        let is_attached = ["DA", "In"].iter().any(|case| letters(stem).ends_with(case))
            || BEFORE_KI.contains(&stem);
        // `Ankara'daki`, but `Gültekin` is a name.
        let is_word = matches!(stem, "öte" | "çün" | "poste")
            || word.tag == Upos::PROPN && !stem.contains('\'');
        ((rest.is_empty() || is_ending) && is_attached && !is_word).then_some(count)
    })
}

/// Finds the copula after a noun or an adjective: `güzel|di`, `var|mış`,
/// `memnun|um`.
///
/// # Returns
/// How many characters are before it, and the tag of these.
fn find_copula(word: &Word) -> Option<(usize, Upos)> {
    let has = |feature: &str| word.features.split('|').any(|f| f.starts_with(feature));
    let has_no_features = matches!(&*word.features, "" | "_");
    let text = letters(&word.text);
    let lemma = letters(&word.lemma);
    let plain = lowercase(&word.text);
    let is_noun = matches!(word.tag, Upos::NOUN | Upos::ADJ);
    // With a polarity it is a verb.
    let can_have_copula = (is_noun
        || matches!(word.tag, Upos::PROPN | Upos::NUM | Upos::ADP | Upos::PRON))
        && !has("Polarity=");
    // The treebanks that cut no copula off have the tense and the person at the
    // noun, and no case then.
    let has_copula = can_have_copula && has("Person=") && !has("Case=");

    text.char_indices().enumerate().skip(2).find_map(|(count, (start, _))| {
        let (stem, ending) = text.split_at(start);
        let copula = Copula::parse(ending)?;
        // `yoksa` is a word (otherwise). `var` is not told from `ver` by `letters`.
        if plain.starts_with("var") && count == 3 || stem == "yoK" && copula != Copula::If {
            return (copula != Copula::Person).then_some((count, word.tag));
        }
        // No other ending of a noun is spelled as these. UD Turkish-BOUN left
        // half of them whole, with a case: `gerekli|dir`, `hasta|yım`.
        let is_clear = match copula {
            Copula::Is => !is_time(stem),
            Copula::If if word.tag == Upos::PRON => false,
            // `meclisin` (of the parliament) and `gelsin` (let it come) end so too.
            _ if ending.starts_with("sIn") => has("Person=2") || stem == lemma,
            _ => ending.starts_with('y'),
        };
        let is_adjective = word.tag == Upos::ADJ
            && stem == lemma
            && match copula {
                // UD Turkish-Tourism has `memnunum` (I am glad) as "my glad one" in
                // some places.
                Copula::Person => has("Person[psor]=") || has_no_features,
                // `küçük|tü`
                Copula::Past | Copula::Reported => has_no_features && !ending.ends_with('K'),
                _ => false,
            };
        // `yapmak|tır`, `yapması|dır`, `ortalama|ydı`: what a verb becomes a noun
        // with. `-dır` follows more of these: `davranış|tır`, `olan|dır`.
        let is_verb = matches!(word.tag, Upos::VERB | Upos::AUX);
        let is_verbal_noun = (is_verb || is_noun && has("Polarity="))
            && copula != Copula::Person
            && (["mAK", "mAsI", "mAlArI", "DIKI"].iter().any(|noun| stem.ends_with(noun))
                || stem.ends_with("mA") && ending.starts_with('y')
                || copula == Copula::Is
                    && has("Case=")
                    && !has_tense(stem)
                    // `kaldır` (remove), `çalıştır` (run) and `yapıştır` (glue) are
                    // verbs, and `değildir` (is not) is one word.
                    && !matches!(stem, "KAl" | "çAlIş" | "yApIş" | "DAKIl"));
        // UD Turkish-BOUN has some nouns and adjectives with a copula as verbs,
        // but without the polarity that its verbs have: `mümkün|dü`.
        let is_predicate = word.tag == Upos::VERB
            && !has("Polarity=")
            && !has("Voice=")
            // The verbs of UD Turkish-PUD have a mood instead.
            && !(has("Mood=") && copula != Copula::If)
            && match copula {
                Copula::Past | Copula::Reported => has("Evident="),
                Copula::Is => has("Case=Nom"),
                Copula::If => has("Mood=Cnd") && !has("Tense="),
                Copula::While | Copula::Person => false,
            }
            // `kurul|du` (was founded), `kız|dı` (got angry) and `kal|dır` (remove) are
            // verbs, and the others question words and negations.
            && !matches!(&*word.lemma, "kurul" | "kız" | "kal" | "mi" | "değil");
        let is_homograph = word.tag == Upos::VERB && HOMOGRAPHS.contains(&(&*plain, &*word.lemma));
        let holds = match copula {
            _ if is_adjective || is_verbal_noun || is_predicate || is_homograph => true,
            _ if is_clear => can_have_copula,
            Copula::Past => has_copula && has("Aspect="),
            // `okul|muş`, also with a case
            Copula::Reported => has_copula && has("Aspect=") || can_have_copula && stem == lemma,
            Copula::Is => false,
            Copula::If => has_copula && word.tag != Upos::PRON,
            Copula::While => is_noun && has("Aspect=Prog"),
            // `ihtiyacınız` (your need) and `bizim` (our) have the ending of an
            // owner, whatever the features are.
            Copula::Person => {
                has_copula
                    && is_noun
                    && (has("Person=1") || has("Person=2"))
                    && !has("Number[psor]=")
                    && stem.strip_suffix("lAr").unwrap_or(stem) == lemma
                    && !matches!(&*plain, "benim" | "bizim")
            }
        };
        // `Ada|'dır`, `Ankara'da|dır`
        let name = stem.strip_suffix('\'').unwrap_or(stem);
        let is_word = name.chars().all(|c| c.is_alphanumeric() || c == '\'');
        if !holds || !is_word || ["mIş", "AcAK", "AbIlIr"].iter().any(|tense| stem.ends_with(tense))
        {
            return None;
        }
        // `lezzeti` (its taste) is no form of `lezze`, and the `y` of `beydi` is that
        // of `bey`. UD Turkish-PUD has `manas` as the lemma of `manastır`
        // (monastery).
        let holds = count >= lemma.chars().count() && plain != "manastır" || is_homograph;
        let tag = match word.tag {
            _ if is_homograph => Upos::ADJ,
            _ if is_predicate && has("Case=") => Upos::NOUN,
            _ if is_predicate => Upos::ADJ,
            tag => tag,
        };
        // The apostrophe is of the ending.
        holds.then_some((name.chars().count(), tag))
    })
}

/// Adjectives with a copula that UD Turkish-Tourism has as the verbs that are
/// written the same or nearly so, with their lemma there: `Merkeze yakındı` (it
/// was near the center) for `yakındı` (complained).
const HOMOGRAPHS: [(&str, &str); 3] = [("yakındı", "yakın"), ("azdı", "az"), ("pisti", "piş")];

/// The nouns of [`is_time`], as [`letters`] writes them.
const TIMES: [&str; 11] = [
    "yIl", "sAnA", "DAKIKA", "Ay", "hAfDA", "gIn", "sAAD", "AsIr", "zAmAn", "sIrA", "çoKDAn",
];

/// Whether a noun is one for a time. With `-dır`, it is mostly an adverb:
/// `yıllardır` (for years).
fn is_time(noun: &str) -> bool {
    TIMES.contains(&noun.strip_suffix("lAr").unwrap_or(noun))
}

/// Gives a word the tag that most of its places in UD Turkish-BOUN have, if
/// the other splits or treebanks have another one.
fn with_usual_tag(mut word: Word) -> Word {
    let tag = match (&*lowercase(&word.text), word.tag) {
        ("de" | "da", Upos::CCONJ | Upos::ADV | Upos::SCONJ) => Upos::PART,
        ("ki", Upos::ADP) => Upos::PART,
        ("ise", Upos::PART | Upos::VERB) => Upos::AUX,
        // Also with an ending: `değildir`.
        (text, Upos::VERB) if text.starts_with("değil") => Upos::AUX,
        ("yoksa" | "nedense", Upos::NOUN | Upos::INTJ) => Upos::ADV,
        ("olarak", Upos::VERB | Upos::ADP | Upos::ADV) => Upos::AUX,
        ("var" | "yok", Upos::ADJ | Upos::VERB) => Upos::NOUN,
        (text, _) if text.starts_with('%') && is_number(text) => Upos::NUM,
        (_, tag) => tag,
    };
    word.tag = tag;
    word
}

/// A form of the copula, by what decides whether it is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Copula {
    /// `-ydi`: was.
    Past,
    /// `-ymiş`: is said to be.
    Reported,
    /// `-dir`: is.
    Is,
    /// `-yse`: if it is.
    If,
    /// `-yken`: while it is.
    While,
    /// `-yim`, `-sin`: am, are.
    Person,
}

impl Copula {
    /// Reads an ending in the notation of [`letters`].
    fn parse(ending: &str) -> Option<Copula> {
        let is_person = |rest: &str| matches!(rest, "" | "m" | "n" | "K" | "lAr" | "nIz");
        let after_vowel = ending.strip_prefix('y').unwrap_or(ending);
        if after_vowel.strip_prefix("DI").is_some_and(is_person) {
            return Some(Copula::Past);
        }
        if after_vowel.strip_prefix("sA").is_some_and(is_person) {
            return Some(Copula::If);
        }
        match after_vowel {
            "mIş" | "mIşlAr" => Some(Copula::Reported),
            "KAn" => Some(Copula::While),
            "Im" | "Iz" => Some(Copula::Person),
            _ => match ending {
                "DIr" | "DIrlAr" => Some(Copula::Is),
                "sIn" | "sInIz" => Some(Copula::Person),
                _ => None,
            },
        }
    }
}

/// Whether a verb ends with a tense or a mood, or with a person after it
/// (`geliyor`, `gelir`, `gelmişler`, `gelmişsiniz`), and not as the participle
/// of `gelenler` (those who come).
fn has_tense(verb: &str) -> bool {
    let after = |persons: &[&str], tenses: &[&str]| {
        persons
            .iter()
            .filter_map(|person| verb.strip_suffix(person))
            .any(|rest| tenses.iter().any(|tense| rest.ends_with(tense)))
    };
    // `lAr` is the plural of every tense.
    verb.ends_with('r') && !verb.ends_with("AnlAr")
        || after(&["", "Im", "Iz"], &["mIş", "AcAK", "mAKDA", "mAlI", "mAz"])
        || after(&["", "m", "n", "K"], &["DI", "sA"])
        // `geleceksin`, `gelmişsiniz`, `gelsin`
        || after(&["sIn", "sInIz"], &[""])
}

/// Returns a word in lower case, as Turkish has it: `I` is the capital letter of
/// `ı`. The result has as many characters.
fn lowercase(word: &str) -> String {
    word.chars()
        .map(|c| match c {
            'I' => 'ı',
            _ => c.to_lowercase().next().unwrap_or(c),
        })
        .collect()
}

/// Returns a word in lower case with one letter for those that the endings
/// change between (see the [module documentation](self)).
fn letters(word: &str) -> String {
    lowercase(word)
        .chars()
        .map(|c| match c {
            'ı' | 'i' | 'u' | 'ü' => 'I',
            'a' | 'e' => 'A',
            'd' | 't' => 'D',
            'k' | 'ğ' => 'K',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::conllu::sentences;

    /// The words of a sentence after [`mend`], a `_` for every space between
    /// them.
    ///
    /// # Arguments
    /// * `words` - The form, the tag, the lemma and the features of each word,
    ///   with `|` for the spaces between them, and a `+` before the form of a
    ///   word that no space separates from the one before it.
    fn mended(words: &[&str]) -> Option<String> {
        let mut text = String::new();
        for (index, word) in words.iter().enumerate() {
            let mut columns = word.split(' ');
            let mut next = || columns.next().unwrap_or("_");
            let (form, tag, lemma, features) = (next(), next(), next(), next());
            let is_attached = words.get(index + 1).is_some_and(|word| word.starts_with('+'));
            text += &format!(
                "{}\t{}\t{lemma}\t{tag}\t_\t{features}\t_\t_\t_\t{}\n",
                index + 1,
                form.strip_prefix('+').unwrap_or(form),
                if is_attached { "SpaceAfter=No" } else { "_" }
            );
        }
        let sentence = sentences(&text).expect("CoNLL-U").remove(0);
        let words = mend(sentence)?.words;
        let text: String = words
            .iter()
            .map(|word| {
                format!("{}/{}{}", word.text, word.tag, if word.space_after { " _ " } else { " " })
            })
            .collect();
        Some(text.trim_end_matches([' ', '_']).to_string())
    }

    /// Checks what sentences become.
    fn check(cases: &[(&[&str], &str)]) {
        let mut failures = Vec::new();
        for (words, expected) in cases {
            let got = mended(words);
            if got.as_deref() != Some(*expected) {
                failures.push(format!("{words:?}: {got:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_endings_of_a_verb_are_joined() {
        check(&[
            (&["geliyor VERB", "+du AUX"], "geliyordu/VERB"),
            (&["Gelir VERB", "+ken AUX", "+, PUNCT"], "Gelirken/VERB ,/PUNCT"),
            (&["bilirler VERB", "+di AUX"], "bilirlerdi/VERB"),
            (&["gitmiş VERB", "+ti AUX", "ve CCONJ"], "gitmişti/VERB _ ve/CCONJ"),
            (&["almalı VERB", "+ydı AUX"], "almalıydı/VERB"),
            // The features are those of the word before the copula.
            (&["almakta VERB al Evident=Fh", "+ydı AUX"], "almaktaydı/VERB"),
            (&["bilmez VERB", "+dik AUX"], "bilmezdik/VERB"),
            (&["yapmakta VERB", "+dır AUX"], "yapmaktadır/VERB"),
            (&["geldi VERB", "+yse AUX"], "geldiyse/VERB"),
            // `-sa` is an ending of the bare verb as well.
            (&["ol AUX", "+sa AUX"], "olsa/AUX"),
            (&["yap VERB", "+acaktı AUX"], "yapacaktı/VERB"),
            (&["yapacak VERB", "+tı AUX"], "yapacaktı/VERB"),
            // With a person.
            (&["olmuş VERB", "+lardır AUX"], "olmuşlardır/VERB"),
            (&["olmakta VERB", "+yız AUX"], "olmaktayız/VERB"),
            (&["kısıtlanmışız VERB", "+dır AUX"], "kısıtlanmışızdır/VERB"),
            (&["yaşamışsınız VERB", "+dır AUX"], "yaşamışsınızdır/VERB"),
            (&["döneceksin VERB", "+dir AUX"], "döneceksindir/VERB"),
            // The words for "not" and for a question.
            (&["değil AUX", "+di AUX"], "değildi/AUX"),
            (&["Değil VERB", "+se AUX"], "Değilse/AUX"),
            (&["mü AUX", "+ydü AUX"], "müydü/AUX"),
            // Not after a participle, a noun, or a space.
            (&["gelenler VERB", "+di AUX"], "gelenler/VERB di/AUX"),
            (&["gelme VERB", "+ydi AUX"], "gelme/VERB ydi/AUX"),
            (&["koşmasından VERB koş Case=Abl", "+sa AUX"], "koşmasından/VERB sa/AUX"),
            (&["bir NUM", "+dir AUX"], "bir/NUM dir/AUX"),
            (&["gelmiş VERB", "idi AUX", "+. PUNCT"], "gelmiş/VERB _ idi/AUX ./PUNCT"),
            // An ending that makes an adjective.
            (&["önem NOUN", "+li ADP", "+. PUNCT"], "önemli/ADJ ./PUNCT"),
            (&["para NOUN", "+sız ADP", "+. PUNCT"], "parasız/ADJ ./PUNCT"),
            (&["taş NOUN", "+lık ADP", "+. PUNCT"], "taşlık/ADJ ./PUNCT"),
            (&["önem NOUN", "+için ADP"], "önem/NOUN için/ADP"),
            // Words of their own.
            (&["Yok NOUN", "+sa AUX", "o PRON"], "Yoksa/ADV _ o/PRON"),
            (&["öyle ADJ", "+yse AUX", "o PRON"], "öyleyse/ADV _ o/PRON"),
            (&["neden NOUN", "+se AUX", "o PRON"], "nedense/ADV _ o/PRON"),
            (&["nerede PRON", "+yse AUX", "o PRON"], "neredeyse/ADV _ o/PRON"),
            // For years, for centuries.
            (&["yıl NOUN", "+dır AUX", "o PRON"], "yıldır/NOUN _ o/PRON"),
            (&["Asır PROPN", "+lardır ADP", "o PRON"], "Asırlardır/NOUN _ o/PRON"),
            (&["güzel ADJ", "+dir AUX", "+. PUNCT"], "güzel/ADJ dir/AUX ./PUNCT"),
        ]);
    }

    #[test]
    fn test_copula_is_cut_off_a_noun() {
        check(&[
            // With the tense and the person at the noun.
            (
                &["güzeldi ADJ güzel Aspect=Perf|Person=3", "+. PUNCT"],
                "güzel/ADJ di/AUX ./PUNCT",
            ),
            (&["iyiydi ADJ iyi Aspect=Perf|Person=3", "+. PUNCT"], "iyi/ADJ ydi/AUX ./PUNCT"),
            // The `y` of `bey` is its own.
            (&["beydi NOUN bey Aspect=Perf|Person=3", "+. PUNCT"], "bey/NOUN di/AUX ./PUNCT"),
            (
                &["yazarmış NOUN yazar Aspect=Perf|Person=3", "+. PUNCT"],
                "yazar/NOUN mış/AUX ./PUNCT",
            ),
            (&["erdemdir NOUN erdem Person=3", "+. PUNCT"], "erdem/NOUN dir/AUX ./PUNCT"),
            (&["mümkünse ADJ mümkün Person=3", "+. PUNCT"], "mümkün/ADJ se/AUX ./PUNCT"),
            (&["çocukken NOUN çocuk Aspect=Prog", "+. PUNCT"], "çocuk/NOUN ken/AUX ./PUNCT"),
            (&["memnunuz ADJ memnun Person=1", "+. PUNCT"], "memnun/ADJ uz/AUX ./PUNCT"),
            // An adjective with an owner, or without any features.
            (&["memnunum ADJ memnun Person[psor]=1", "+. PUNCT"], "memnun/ADJ um/AUX ./PUNCT"),
            (&["memnunum ADJ memnun", "+. PUNCT"], "memnun/ADJ um/AUX ./PUNCT"),
            (&["küçüktü ADJ küçük", "+. PUNCT"], "küçük/ADJ tü/AUX ./PUNCT"),
            (&["ortopedik ADJ ortope", "+. PUNCT"], "ortopedik/ADJ ./PUNCT"),
            // The spelling says enough.
            (
                &["gereklidir NOUN gerekli Case=Nom|Person=3", "+. PUNCT"],
                "gerekli/NOUN dir/AUX ./PUNCT",
            ),
            (&["hastayım NOUN hasta Case=Nom", "+. PUNCT"], "hasta/NOUN yım/AUX ./PUNCT"),
            (
                &["efendimizsin NOUN efendi Case=Nom|Person=2", "+. PUNCT"],
                "efendimiz/NOUN sin/AUX ./PUNCT",
            ),
            (&["haklısın NOUN haklı", "+. PUNCT"], "haklı/NOUN sın/AUX ./PUNCT"),
            (&["babasıyım NOUN baba Case=Nom", "+. PUNCT"], "babası/NOUN yım/AUX ./PUNCT"),
            (&["içindir ADP için", "+. PUNCT"], "için/ADP dir/AUX ./PUNCT"),
            (&["Beştir NUM beş", "+. PUNCT"], "Beş/NUM tir/AUX ./PUNCT"),
            (&["Kimdir PRON kim", "+. PUNCT"], "Kim/PRON dir/AUX ./PUNCT"),
            (&["okulmuş NOUN okul Case=Nom", "+. PUNCT"], "okul/NOUN muş/AUX ./PUNCT"),
            (&["geçmiş NOUN geçmiş Case=Nom", "+. PUNCT"], "geçmiş/NOUN ./PUNCT"),
            (&["altmış NUM _ Case=Nom|Person=3", "yıl NOUN"], "altmış/NUM _ yıl/NOUN"),
            (
                &["okullarmış NOUN okul Aspect=Perf|Person=3", "+. PUNCT"],
                "okullar/NOUN mış/AUX ./PUNCT",
            ),
            // The apostrophe is of the ending after it.
            (&["Ada'dır PROPN Ada Case=Nom", "+. PUNCT"], "Ada/PROPN 'dır/AUX ./PUNCT"),
            (&["Ada'dadır PROPN Ada Case=Loc", "+. PUNCT"], "Ada'da/PROPN dır/AUX ./PUNCT"),
            // A verb as a noun.
            (&["yapmaktır VERB yap Polarity=Pos", "+. PUNCT"], "yapmak/VERB tır/AUX ./PUNCT"),
            (&["olmasıydı AUX ol Case=Nom", "+. PUNCT"], "olması/AUX ydı/AUX ./PUNCT"),
            (&["yapmalarıydı VERB yap", "+. PUNCT"], "yapmaları/VERB ydı/AUX ./PUNCT"),
            (&["yaptığıydı VERB yap", "+. PUNCT"], "yaptığı/VERB ydı/AUX ./PUNCT"),
            (
                &["geçmesidir NOUN geç Case=Nom|Polarity=Pos", "+. PUNCT"],
                "geçmesi/NOUN dir/AUX ./PUNCT",
            ),
            (
                &["davranıştır VERB davran Case=Nom|Polarity=Pos", "+. PUNCT"],
                "davranış/VERB tır/AUX ./PUNCT",
            ),
            (
                &["ortalamaydı VERB ortala Polarity=Pos", "+. PUNCT"],
                "ortalama/VERB ydı/AUX ./PUNCT",
            ),
            // Tagged as a verb, but without a polarity.
            (
                &["mümkündü VERB mümkün Evident=Fh|Tense=Past", "+. PUNCT"],
                "mümkün/ADJ dü/AUX ./PUNCT",
            ),
            (
                &["insandı VERB insan Case=Nom|Evident=Fh", "+. PUNCT"],
                "insan/NOUN dı/AUX ./PUNCT",
            ),
            (&["modeldir VERB model Case=Nom", "+. PUNCT"], "model/NOUN dir/AUX ./PUNCT"),
            (&["doğalsa VERB doğal Mood=Cnd", "+. PUNCT"], "doğal/ADJ sa/AUX ./PUNCT"),
            // The verb of the same spelling (complained).
            (&["yakındı VERB yakın Polarity=Pos", "+. PUNCT"], "yakın/ADJ dı/AUX ./PUNCT"),
            (&["Azdı VERB az Polarity=Pos", "+. PUNCT"], "Az/ADJ dı/AUX ./PUNCT"),
            (&["pisti VERB piş Polarity=Pos", "+. PUNCT"], "pis/ADJ ti/AUX ./PUNCT"),
            (&["yakındı VERB yak Polarity=Pos", "+. PUNCT"], "yakındı/VERB ./PUNCT"),
            // The same letters, but the ending of an owner, a case, a verb.
            (&["fiyatı NOUN fiyat Case=Nom|Person=3", "+. PUNCT"], "fiyatı/NOUN ./PUNCT"),
            (&["Bilhassa NOUN _ Case=Nom|Person=3", "o PRON"], "Bilhassa/NOUN _ o/PRON"),
            (&["kendi PRON kendi Person=3", "+. PUNCT"], "kendi/PRON ./PUNCT"),
            (
                &["lezzeti NOUN lezzet Aspect=Perf|Person=3", "+. PUNCT"],
                "lezzeti/NOUN ./PUNCT",
            ),
            (&["ihtiyacınız NOUN ihtiyaç Person=1", "+. PUNCT"], "ihtiyacınız/NOUN ./PUNCT"),
            (&["bizim NOUN biz Person=1", "o PRON"], "bizim/NOUN _ o/PRON"),
            (&["beyim NOUN bey Case=Nom", "+. PUNCT"], "beyim/NOUN ./PUNCT"),
            (&["neyse PRON ne", "o PRON"], "neyse/PRON _ o/PRON"),
            (&["meclisin NOUN _ Case=Gen", "o PRON"], "meclisin/NOUN _ o/PRON"),
            (&["kesin ADJ kes", "o PRON"], "kesin/ADJ _ o/PRON"),
            (&["manastır NOUN manas Case=Nom", "o PRON"], "manastır/NOUN _ o/PRON"),
            (&["yapmaktadır VERB yap", "+. PUNCT"], "yapmaktadır/VERB ./PUNCT"),
            (
                &["olabilirdi ADJ olabilir Aspect=Perf|Person=3", "+. PUNCT"],
                "olabilirdi/ADJ ./PUNCT",
            ),
            (&["yakındı ADJ yakın Person=3", "+. PUNCT"], "yakındı/ADJ ./PUNCT"),
            (&["kızım NOUN kız Number[psor]=Sing|Person=1", "+. PUNCT"], "kızım/NOUN ./PUNCT"),
            (&["bizim ADJ biz Person=3", "+. PUNCT"], "bizim/ADJ ./PUNCT"),
            (&["yarım NOUN yar Person=3", "+. PUNCT"], "yarım/NOUN ./PUNCT"),
            (&["geldi VERB gel Aspect=Perf|Person=3", "+. PUNCT"], "geldi/VERB ./PUNCT"),
            // Verbs without a polarity.
            (&["gelmiş VERB gel Evident=Nfh|Mood=Ind", "+. PUNCT"], "gelmiş/VERB ./PUNCT"),
            (&["yapıldı VERB yap Evident=Fh|Voice=Pass", "+. PUNCT"], "yapıldı/VERB ./PUNCT"),
            (&["kuruldu VERB kurul Evident=Fh", "+. PUNCT"], "kuruldu/VERB ./PUNCT"),
            (&["kızdı VERB kız Evident=Fh", "+. PUNCT"], "kızdı/VERB ./PUNCT"),
            (&["mıydı VERB mi Evident=Fh", "+? PUNCT"], "mıydı/VERB ?/PUNCT"),
            (&["değildi VERB değil Evident=Fh", "+. PUNCT"], "değildi/AUX ./PUNCT"),
            (&["değildir AUX değil Case=Nom", "+. PUNCT"], "değildir/AUX ./PUNCT"),
            (&["kaldır VERB kal Case=Nom", "+. PUNCT"], "kaldır/VERB ./PUNCT"),
            (
                &["çalıştır NOUN çal Case=Nom|Polarity=Pos", "+. PUNCT"],
                "çalıştır/NOUN ./PUNCT",
            ),
            (
                &["yapıştır VERB yap Case=Nom|Polarity=Pos", "+. PUNCT"],
                "yapıştır/VERB ./PUNCT",
            ),
            (
                &["yapılmalıdır VERB yap Case=Nom|Polarity=Pos", "+. PUNCT"],
                "yapılmalıdır/VERB ./PUNCT",
            ),
            (&["dedi VERB de Mood=Ind", "+. PUNCT"], "dedi/VERB ./PUNCT"),
            (&["dansa VERB dans Case=Dat", "+. PUNCT"], "dansa/VERB ./PUNCT"),
            (&["olsa VERB ol Mood=Cnd|Tense=Pres", "+. PUNCT"], "olsa/VERB ./PUNCT"),
            // A verb with one, and the same with `-ma-` for "not".
            (&["geldi VERB gel Evident=Fh|Polarity=Pos", "+. PUNCT"], "geldi/VERB ./PUNCT"),
            (
                &["gelmedi VERB gel Evident=Fh|Polarity=Neg", "+. PUNCT"],
                "gelmedi/VERB ./PUNCT",
            ),
            (
                &["olmadı NOUN ol Aspect=Perf|Person=3|Polarity=Neg", "+. PUNCT"],
                "olmadı/NOUN ./PUNCT",
            ),
            (
                &["gelecekti NOUN gelecek Aspect=Perf|Person=3", "+. PUNCT"],
                "gelecekti/NOUN ./PUNCT",
            ),
            (
                &["gelmişti NOUN gelmiş Aspect=Perf|Person=3", "+. PUNCT"],
                "gelmişti/NOUN ./PUNCT",
            ),
            // `var` and `yok`, whatever the features are.
            (&["vardı VERB", "+. PUNCT"], "var/NOUN dı/AUX ./PUNCT"),
            (&["Yoktur ADJ", "+. PUNCT"], "Yok/NOUN tur/AUX ./PUNCT"),
            (&["yoktu VERB yok", "+. PUNCT"], "yok/NOUN tu/AUX ./PUNCT"),
            (&["varsa NOUN", "+. PUNCT"], "var/NOUN sa/AUX ./PUNCT"),
            (&["yoksa CCONJ", "o PRON"], "yoksa/CCONJ _ o/PRON"),
            (&["yoksa ADJ", "+. PUNCT"], "yoksa/ADJ ./PUNCT"),
            (&["verdi VERB", "+. PUNCT"], "verdi/VERB ./PUNCT"),
            (&["varım VERB", "+. PUNCT"], "varım/VERB ./PUNCT"),
            // Arrived at the house.
            (
                &["eve NOUN ev Case=Dat", "vardı VERB var", "+. PUNCT"],
                "eve/NOUN _ vardı/VERB ./PUNCT",
            ),
            (
                &["ev NOUN ev Case=Nom", "vardı VERB var", "+. PUNCT"],
                "ev/NOUN _ var/NOUN dı/AUX ./PUNCT",
            ),
            (
                &["eve NOUN ev Case=Dat", "vardı NOUN var", "+. PUNCT"],
                "eve/NOUN _ var/NOUN dı/AUX ./PUNCT",
            ),
            (
                &["eve NOUN ev Case=Dat", "boştur ADJ boş", "+. PUNCT"],
                "eve/NOUN _ boş/ADJ tur/AUX ./PUNCT",
            ),
        ]);
    }

    /// For years.
    #[test]
    fn test_copula_is_not_cut_off_a_time() {
        for word in [
            "yıldır",
            "yıllardır",
            "senedir",
            "dakikadır",
            "aydır",
            "haftadır",
            "gündür",
            "saattir",
            "asırlardır",
            "zamandır",
            "süredir",
            "çoktandır",
        ] {
            for features in ["Case=Nom|Person=3", "Person=3"] {
                let expected = format!("{word}/NOUN _ o/PRON");
                let word = format!("{word} NOUN _ {features}");
                assert_eq!(mended(&[&word, "o PRON"]), Some(expected));
            }
        }
    }

    #[test]
    fn test_ki_is_cut_off() {
        check(&[
            (&["evdeki ADJ", "+. PUNCT"], "evde/ADJ ki/PART ./PUNCT"),
            (&["İstanbul'daki PROPN", "ev NOUN"], "İstanbul'da/PROPN ki/PART _ ev/NOUN"),
            (&["bugünkü ADJ", "+. PUNCT"], "bugün/ADJ kü/PART ./PUNCT"),
            (&["sonraki ADJ", "+. PUNCT"], "sonra/ADJ ki/PART ./PUNCT"),
            (&["evdekilerin NOUN", "+. PUNCT"], "evde/NOUN kilerin/PART ./PUNCT"),
            (&["bizimkiler PRON", "+. PUNCT"], "bizim/PRON kiler/PART ./PUNCT"),
            (&["bizimkinin PRON", "+. PUNCT"], "bizim/PRON kinin/PART ./PUNCT"),
            (&["bizimkisi PRON", "+. PUNCT"], "bizim/PRON kisi/PART ./PUNCT"),
            (&["bugünküyle ADJ", "+. PUNCT"], "bugün/ADJ küyle/PART ./PUNCT"),
            (&["dünkü ADV", "+. PUNCT"], "dün/ADV kü/PART ./PUNCT"),
            (&["2'deki NUM", "+. PUNCT"], "2'de/NUM ki/PART ./PUNCT"),
            // Words of their own, a name, and a verb.
            (&["öteki ADJ", "+. PUNCT"], "öteki/ADJ ./PUNCT"),
            (&["öte NOUN", "+ki PART", "+. PUNCT"], "öteki/NOUN ./PUNCT"),
            (&["posteki NOUN", "+. PUNCT"], "posteki/NOUN ./PUNCT"),
            (&["Tilki NOUN", "+. PUNCT"], "Tilki/NOUN ./PUNCT"),
            (&["Nitekim ADV", "o PRON"], "Nitekim/ADV _ o/PRON"),
            (&["Çünkü ADV", "o PRON"], "Çünkü/ADV _ o/PRON"),
            (&["Gültekin PROPN", "+. PUNCT"], "Gültekin/PROPN ./PUNCT"),
            (&["dakika NOUN", "+. PUNCT"], "dakika/NOUN ./PUNCT"),
            (&["çekindeki VERB", "+. PUNCT"], "çekindeki/VERB ./PUNCT"),
        ]);
        let stems = "benim bizim şimdi önce sonra akşam sabah yıl sene zaman evvel";
        for stem in stems.split(' ') {
            let word = format!("{stem}ki ADJ");
            assert_eq!(mended(&[&word, "o PRON"]), Some(format!("{stem}/ADJ ki/PART _ o/PRON")));
        }
    }

    #[test]
    fn test_numbers_and_abbreviations_are_joined() {
        check(&[
            (&["2 NUM", "+.9 NUM"], "2.9/NUM"),
            (&["2 NUM", "+, PUNCT", "+9'u NOUN"], "2,9'u/NUM"),
            (&["% PUNCT", "+50 ADV"], "%50/NUM"),
            (&["198 NUM", "+4 NUM"], "1984/NUM"),
            (&["%2,9 X", "+. PUNCT"], "%2,9/NUM ./PUNCT"),
            (&["19 NOUN", "+. PUNCT", "yüzyıl NOUN"], "19./NUM _ yüzyıl/NOUN"),
            (&["XX NOUN", "+. PUNCT", "yüzyıl NOUN"], "XX./NUM _ yüzyıl/NOUN"),
            (&["Dr NOUN", "+. PUNCT", "Ali PROPN"], "Dr./NOUN _ Ali/PROPN"),
            (&["A INTJ", "+. PUNCT", "Ali PROPN"], "A./PROPN _ Ali/PROPN"),
            // The end of a sentence.
            (&["19 NUM", "+. PUNCT", "O PRON"], "19/NUM ./PUNCT _ O/PRON"),
            (&["Dr NOUN", "+. PUNCT"], "Dr/NOUN ./PUNCT"),
            (&["ev NOUN", "+. PUNCT", "o PRON"], "ev/NOUN ./PUNCT _ o/PRON"),
            // Numbers after each other.
            (&["2 NUM", "+, PUNCT", "9 NUM"], "2/NUM ,/PUNCT _ 9/NUM"),
            (&["ev NOUN", "+, PUNCT", "+9 NUM"], "ev/NOUN ,/PUNCT 9/NUM"),
        ]);
    }

    #[test]
    fn test_marks_are_cut() {
        check(&[
            (&["o PRON", "+.\" PUNCT", "ve CCONJ"], "o/PRON ./PUNCT \"/PUNCT _ ve/CCONJ"),
            (&["o PRON", "+?.. PUNCT", "ve CCONJ"], "o/PRON ?../PUNCT _ ve/CCONJ"),
            (
                &["Bağdat-Berlin PROPN", "+. PUNCT"],
                "Bağdat/PROPN -/PUNCT Berlin/PROPN ./PUNCT",
            ),
            (&["1948–54 NUM", "+. PUNCT"], "1948/NUM –/PUNCT 54/NUM ./PUNCT"),
            (&["a-b-c X", "+. PUNCT"], "a/X -/PUNCT b/X -/PUNCT c/X ./PUNCT"),
            (&["e-posta NOUN", "+. PUNCT"], "e-posta/NOUN ./PUNCT"),
            (&["El-Kaide PROPN", "+. PUNCT"], "El-Kaide/PROPN ./PUNCT"),
            (&["Al-Shabaab PROPN", "+. PUNCT"], "Al-Shabaab/PROPN ./PUNCT"),
            (&["İbn-i PROPN", "+. PUNCT"], "İbn-i/PROPN ./PUNCT"),
            (&["- PUNCT", "+x X"], "-/PUNCT x/X"),
            (&["F-16 NOUN", "+. PUNCT"], "F-16/NOUN ./PUNCT"),
        ]);
    }

    /// A treebank with a space after every word does not say where the text has
    /// none.
    #[test]
    fn test_marks_are_attached() {
        check(&[
            (
                &["\" PUNCT", "Cüce PROPN", "\" PUNCT", "( PUNCT", "o PRON", ") PUNCT", ". PUNCT"],
                "\"/PUNCT Cüce/PROPN \"/PUNCT _ (/PUNCT o/PRON )/PUNCT ./PUNCT",
            ),
            (&["% PUNCT", "20 NUM", "kâr NOUN"], "%20/NUM _ kâr/NOUN"),
            // One quotation mark can open or close.
            (&["o PRON", "\" PUNCT", "ev NOUN"], "o/PRON _ \"/PUNCT _ ev/NOUN"),
            // Here the spaces are those of the text.
            (
                &["o PRON", ". PUNCT", "( PUNCT", "+ev NOUN"],
                "o/PRON _ ./PUNCT _ (/PUNCT ev/NOUN",
            ),
        ]);
    }

    #[test]
    fn test_lowercase() {
        assert_eq!(lowercase("IİÇĞÖŞÜ Aı"), "ıiçğöşü aı");
    }

    #[test]
    fn test_tags() {
        check(&[
            (
                &["De CCONJ", "da ADV", "ise VERB", "olarak ADP", "ki ADP", "var ADJ", "yok ADV"],
                "De/PART _ da/PART _ ise/AUX _ olarak/AUX _ ki/PART _ var/NOUN _ yok/ADV",
            ),
            (&["de PROPN", "ki SCONJ"], "de/PROPN _ ki/SCONJ"),
            (&["Yoksa INTJ", "nedense NOUN"], "Yoksa/ADV _ nedense/ADV"),
        ]);
    }

    #[test]
    fn test_a_word_without_analysis() {
        assert_eq!(mended(&["Kapı NOUN", "gibiydi X gibi", "+. PUNCT"]), None);
        assert_eq!(mended(&["İyi ADJ", "birisiydi X biri", "+. PUNCT"]), None);
        // The lemma of the next word, and that of another one.
        assert_eq!(mended(&["güzeldi PRON ben Person=1", "bence VERB", "+. PUNCT"]), None);
        assert_eq!(mended(&["Tura NOUN", "katıldım NOUN katil Person=1", "+. PUNCT"]), None);
        // A verb, a circumflex, a lemma without the letters of Turkish, and no
        // ending of a copula.
        check(&[
            (&["neticelendirdik VERB çöz", "+. PUNCT"], "neticelendirdik/VERB ./PUNCT"),
            (&["aşıktır NOUN âşık Case=Nom", "+. PUNCT"], "aşık/NOUN tır/AUX ./PUNCT"),
            (&["palamar'dır NOUN palamar'dir", "+. PUNCT"], "palamar'dır/NOUN ./PUNCT"),
            (&["evim NOUN konut Case=Nom", "+. PUNCT"], "evim/NOUN ./PUNCT"),
        ]);
        // Foreign words.
        assert!(mended(&["The X The", "Sun X Sun"]).is_some());
    }
}
