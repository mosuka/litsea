//! Supported languages and character type classification.
//!
//! Defines [`Language`]. The settings of each language, with its character
//! classification rules, are in a file of its own.
//!
//! Every character maps to a language-specific type code (e.g. "H" for
//! Kanji) through `match`-based Unicode range checks, looked up in a table
//! built from them for the BMP, feeding the type-based feature templates of
//! the segmenter.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

mod afrikaans;
mod arabic;
mod cantonese;
mod char_class;
mod chinese;
mod classical_chinese;
mod classical_tibetan;
mod cyrillic;
mod czech;
mod devanagari;
mod dutch;
mod english;
mod french;
mod german;
mod hebrew;
mod hindi;
mod indonesian;
mod italian;
mod japanese;
mod korean;
mod lao;
mod latin;
mod marathi;
mod persian;
mod polish;
mod portuguese;
mod romanian;
mod russian;
mod spanish;
mod spec;
mod thai;
mod turkish;
mod vietnamese;

pub(crate) use char_class::{
    DIGIT_TYPE_ID, LATIN_TYPE_ID, OTHER_TYPE_ID, is_capital_letter, is_small_letter, is_space,
};
use spec::LanguageSpec;

use crate::emoji::is_joiner;
use crate::normalize::{Rewrite, is_stable_bmp};
use crate::packed_model::TemplateSet;
use crate::syllable::SyllableSeparator;

/// Error returned when parsing a [`Language`] from a string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Unsupported language: '{input}'. Supported: {}", supported())]
pub struct ParseLanguageError {
    input: String,
}

/// The supported languages with their codes, for [`ParseLanguageError`].
fn supported() -> String {
    let names: Vec<String> = Language::ALL
        .iter()
        .map(|language| {
            let spec = language.spec();
            format!("{} ({})", spec.name, spec.code)
        })
        .collect();
    names.join(", ")
}

impl ParseLanguageError {
    /// Returns the string that failed to parse.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }
}

/// Supported languages for word segmentation.
///
/// Marked `#[non_exhaustive]`: new languages are expected to be added (the
/// language-support guide documents the extension procedure), so external
/// matches must carry a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Language {
    /// Japanese (日本語)
    #[default]
    Japanese,
    /// Chinese (中文) - covers both Simplified and Traditional
    Chinese,
    /// Korean (한국어)
    Korean,
    /// English
    English,
    /// Thai (ภาษาไทย)
    Thai,
    /// Classical Chinese (文言), as annotated in UD Classical_Chinese-Kyoto:
    /// nearly every word is one character. Shares the character types of
    /// [`Chinese`](Language::Chinese) but has its own feature templates and
    /// models (issue #334).
    ClassicalChinese,
    /// Vietnamese (Tiếng Việt): a space follows every syllable, and a word
    /// can span several syllables, so a word can contain spaces. Each space
    /// between two syllables is one boundary decision, and the syllables
    /// around it are features (issue #333). Characters are classified as in
    /// [`English`](Language::English).
    Vietnamese,
    /// Cantonese (粵語), written in Traditional characters, as annotated in UD
    /// Cantonese-HK. Shares the character types of
    /// [`Chinese`](Language::Chinese) except the function-word class "F",
    /// which lists Cantonese words such as 嘅, 咗 and 喺 (issue #382).
    Cantonese,
    /// Lao (ພາສາລາວ), as segmented in HVULao_NLP: words are written without
    /// spaces between them, and spaces mark phrase and sentence breaks, as
    /// in [`Thai`](Language::Thai). Has Thai's character types, with the Lao
    /// letters in the classes of their Thai counterparts (issue #388).
    Lao,
    /// French (français): words are written with spaces between them. The
    /// letters with diacritics are letters, and the guillemets and the narrow
    /// no-break space of typeset text get classes of their own (issue #437).
    /// A token such as `du` (`de` + `le`), which UD splits into words that
    /// do not spell it, is kept whole.
    French,
    /// Classical Tibetan (written with a mark, the tsheg, between syllables
    /// and none between words), as segmented in the corpus of the project
    /// Tibetan in Digital Communication: texts from about the 9th century to
    /// 1505, not modern Tibetan.
    ClassicalTibetan,
    /// Spanish (español): words are written with spaces between them. Shares
    /// the character types of [`French`](Language::French). `del` (`de` +
    /// `el`) and `al` (`a` + `el`) are one word each; a pronoun written
    /// together with its verb is a word of its own (`hacer|lo`,
    /// `situándo|se`), as in UD Spanish (issue #474).
    Spanish,
    /// Portuguese (português): words are written with spaces between them.
    /// Shares French's character types. `do` and `na` stay one word, `ao` is
    /// cut into `a` and `o`, and the pronouns after a hyphen are cut off with
    /// the hyphen (`tornou|-se`), as the words of UD Portuguese (issue #465).
    Portuguese,
    /// Russian (русский): words are written with spaces between them. The
    /// Cyrillic letters are letters by case, as the Latin ones are. A word
    /// such as `кто-то` is kept whole, and an abbreviation keeps its period
    /// (`г.`, and two words in `т.|д.`), mostly also at the end of a sentence,
    /// as in UD Russian-Taiga (issue #467).
    Russian,
    /// German (Deutsch): words are written with spaces between them. The
    /// umlauts and `ß` are letters by case. The parts of a word with hyphens
    /// are cut from the hyphens (`US|-|Präsident`), as in UD German-GSD; an
    /// ordinal and an abbreviation keep their period (`3.`, `bzw.`), and
    /// `z. B.` is two words (issue #439).
    German,
    /// Persian (فارسی): words are written with spaces between them. A pronoun
    /// or a form of the copula written together with a word is a word of its
    /// own (`کتاب|ش`, `چی|ست`), and the parts that a zero-width non-joiner
    /// separates are not (`می‌کند`), as in UD Persian-PerDT. The Arabic
    /// letters `ي`, `ى` and `ك` are read as the Persian `ی` and `ک` (issue
    /// #463).
    Persian,
    /// Indonesian (Bahasa Indonesia): words are written with spaces between
    /// them. A pronoun or a particle attached to the word before it is a word of
    /// its own (`rumah|nya`, `apa|kah`), as in the UD treebanks; the `ku` and
    /// `kau` attached to a verb after them often stay with it. A word with a
    /// hyphen is kept whole (`anak-anak`), two numbers are not
    /// (`2008|-|2012`), and a title keeps its period (issue #444).
    Indonesian,
    /// Hebrew (עברית): words are written with spaces between them, but the
    /// prepositions, the article, the conjunctions and the pronouns are written
    /// together with a word, and each is a word of its own (`ו|ב|בית`), as in
    /// UD Hebrew-IAHLTwiki. An article that is not written is no word. A model
    /// has the words of its training corpus, to tell whether the rest of a
    /// string is one. The other quotation marks and apostrophes (`״`, `׳`, `”`)
    /// are read as `"` and `'` (issue #442).
    Hebrew,
    /// Turkish (Türkçe): words are written with spaces between them. A form of
    /// the copula attached to a noun or an adjective is a word of its own
    /// (`güzel|di`), and so is `ki` (`evde|ki`); after the tense of a verb it is
    /// not (`geliyordu`), and neither are the other endings (`Ankara'da`). An
    /// ordinal and an abbreviation keep their period (`19.`, `Dr.`), and a
    /// percentage its sign (`%50`) (issue #476).
    Turkish,
    /// Romanian (română): words are written with spaces between them. A pronoun,
    /// an auxiliary or an article that a hyphen joins to another word is a word
    /// of its own, and the hyphen stays with it (`s-|a`, `într-|o`, `să|-l`,
    /// `site|-ul`), as in UD Romanian-RRT. A compound (`prim-ministru`) and a
    /// percentage (`35%`) are one word. The letters `ş` and `ţ` with a cedilla
    /// are read as `ș` and `ț` (issue #466).
    Romanian,
    /// Dutch (Nederlands): words are written with spaces between them, and so
    /// are the tokens of UD Dutch-LassySmall and Dutch-Alpino but for the
    /// punctuation. A word keeps its apostrophe (`zo'n`, `foto's`, `'s`), an
    /// abbreviation its period (`blz.`, `o.a.`), and a number its percent sign
    /// (`9%`) and its hyphen (`1914-1918`, `21-jarige`) (issue #432).
    Dutch,
    /// Czech (čeština): words are written with spaces between them. The period
    /// of an abbreviation or an ordinal is a word of its own (`např|.`,
    /// `31|.`), and so is a hyphen (`je|-|li`), and letters are cut from digits
    /// (`53|letého`, `F|1`), as in the UD treebanks. A number is one word with
    /// its decimals and with the spaces before its thousands (`1,5`,
    /// `25 000`), and `aby` and `kdyby` are kept whole (issue #430).
    Czech,
    /// Italian (italiano): words are written with spaces between them. Shares
    /// French's character types. An elided word is cut from the next one
    /// (`l'|uomo`), a pronoun written together with its verb from the verb
    /// (`far|lo`, `andar|se|ne`), and a percent sign from its number, as in the
    /// UD treebanks. A preposition with its article (`del`, `ai`), a compound with
    /// a hyphen and a range are kept whole, and an abbreviation keeps its period
    /// (issue #446).
    Italian,
    /// Hindi (हिन्दी): words are written with spaces between them. The letters,
    /// vowel signs, digits and marks of Devanagari have the character types of
    /// the Latin ones. A mark is cut from its word (`है|।`), a sign of a currency
    /// or of a percentage from its number, and the parts around a hyphen from
    /// each other (`माता|-|पिता`), also those of a range. An abbreviation keeps
    /// its period (`डॉ.`, `कि.मी.`) (issue #539).
    Hindi,
    /// Arabic (العربية), Modern Standard Arabic: words are written with spaces
    /// between them, but a conjunction, a preposition and a pronoun are written
    /// together with the next or the previous word, and are cut from it
    /// (`و|ب|كتاب|ه`, "and with his book"). The article is not (`الكتاب`). The
    /// letters stay as they are written (`ل|لسلطة`). The letters, digits and
    /// marks of the Arabic script have the character types of the Latin ones,
    /// as in Persian (issue #540).
    Arabic,
    /// Afrikaans: words are written with spaces between them, and the
    /// character types are those of French. The article `'n`, also written `’n`
    /// and `ŉ`, is one word, and so are a compound with a hyphen (`e-pos`,
    /// `15-jarige`), the first part of one (`winter- en somermaande`), a plural
    /// or a possessive with an apostrophe (`foto's`) and an amount (`R50`,
    /// `10%`). An abbreviation keeps its period (`bv.`, `v.C.`) (issue #422).
    Afrikaans,
    /// Marathi (मराठी): words are written with spaces between them, and the
    /// character types are those of Hindi. A case ending or a postposition is
    /// written together with its word, and is not cut from it (`घरामध्ये`, in the
    /// house), nor from a number (`१९८०मध्ये`). A mark is cut from its word, and the
    /// parts around a hyphen from each other (`आई|-|वडील`), also those of a range.
    /// A percentage is one word (`२५%`), and an abbreviation keeps its period
    /// (`डॉ.`, `इ.स.`, `कि.मी.`) (issue #455).
    Marathi,
    /// Polish (polski): words are written with spaces between them. The endings
    /// of a verb in the past tense and `by` are words of their own: `zrobiłem` (I
    /// did) is `zrobił` and `em`, and `byłby` (would be) is `był` and `by`. A name
    /// of two parts with a hyphen is three words (`Kowalska|-|Nowak`), and the
    /// period of an abbreviation is a word of its own (`dr|.`). The character
    /// types are those of French (issue #464).
    Polish,
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.spec().name)
    }
}

impl FromStr for Language {
    type Err = ParseLanguageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lower = s.to_lowercase();
        Language::ALL
            .iter()
            .copied()
            .find(|language| {
                let spec = language.spec();
                lower == spec.name || lower == spec.code
            })
            .ok_or_else(|| ParseLanguageError {
                input: s.to_string(),
            })
    }
}

impl Language {
    /// All languages, in the order in which they were added.
    ///
    /// A new language is added at the end: the bindings number the languages
    /// by their place here.
    pub const ALL: &'static [Language] = &[
        Language::Japanese,
        Language::Chinese,
        Language::Korean,
        Language::English,
        Language::Thai,
        Language::ClassicalChinese,
        Language::Vietnamese,
        Language::Cantonese,
        Language::Lao,
        Language::French,
        Language::ClassicalTibetan,
        Language::Spanish,
        Language::Portuguese,
        Language::Russian,
        Language::German,
        Language::Persian,
        Language::Indonesian,
        Language::Hebrew,
        Language::Turkish,
        Language::Romanian,
        Language::Dutch,
        Language::Czech,
        Language::Italian,
        Language::Hindi,
        Language::Arabic,
        Language::Afrikaans,
        Language::Marathi,
        Language::Polish,
    ];

    /// Returns the settings of the language.
    ///
    /// The match is deliberately exhaustive (no wildcard arm): a language
    /// without settings must be a compile error.
    fn spec(self) -> &'static LanguageSpec {
        match self {
            Language::Japanese => &japanese::SPEC,
            Language::Chinese => &chinese::SPEC,
            Language::Korean => &korean::SPEC,
            Language::English => &english::SPEC,
            Language::Thai => &thai::SPEC,
            Language::ClassicalChinese => &classical_chinese::SPEC,
            Language::Vietnamese => &vietnamese::SPEC,
            Language::Cantonese => &cantonese::SPEC,
            Language::Lao => &lao::SPEC,
            Language::French => &french::SPEC,
            Language::ClassicalTibetan => &classical_tibetan::SPEC,
            Language::Spanish => &spanish::SPEC,
            Language::Portuguese => &portuguese::SPEC,
            Language::Russian => &russian::SPEC,
            Language::German => &german::SPEC,
            Language::Persian => &persian::SPEC,
            Language::Indonesian => &indonesian::SPEC,
            Language::Hebrew => &hebrew::SPEC,
            Language::Turkish => &turkish::SPEC,
            Language::Romanian => &romanian::SPEC,
            Language::Dutch => &dutch::SPEC,
            Language::Czech => &czech::SPEC,
            Language::Italian => &italian::SPEC,
            Language::Hindi => &hindi::SPEC,
            Language::Arabic => &arabic::SPEC,
            Language::Afrikaans => &afrikaans::SPEC,
            Language::Marathi => &marathi::SPEC,
            Language::Polish => &polish::SPEC,
        }
    }

    /// Returns the ordered table of type codes this language can produce.
    ///
    /// The index of a code in this table is its type id as returned by
    /// [`char_type_id`](Self::char_type_id). The shared codes occupy fixed
    /// indices across all languages ("O" = 0, "P" = 1, "A" = 2, "N" = 3);
    /// language-specific codes follow from index 4.
    pub(crate) fn type_codes(self) -> &'static [&'static str] {
        self.spec().type_codes
    }

    /// Returns the rewriting of the characters before they are scored (see
    /// [`LanguageSpec::rewrite`]).
    pub(crate) fn rewrite(self) -> Option<Rewrite> {
        self.spec().rewrite
    }

    /// Returns the type id of the language's whitespace class ("W"), or
    /// `None` if the language has none (its spaces fall into another
    /// class).
    pub(crate) fn space_type_id(self) -> Option<u8> {
        self.spec().space_type_id
    }

    /// Returns what separates the syllables of the language, for the
    /// syllable templates: its spaces, or a mark (see
    /// [`LanguageSpec::syllable_mark_type_id`]).
    pub(crate) fn syllable_separator(self) -> SyllableSeparator {
        let spec = self.spec();
        SyllableSeparator {
            space: spec.space_type_id,
            mark: spec.syllable_mark_type_id,
        }
    }

    /// Returns whether a user-dictionary occurrence must start and end at a
    /// unit boundary in this language (issue #357; see
    /// [`LanguageSpec::user_words_at_unit_boundaries`]).
    pub(crate) fn user_words_at_unit_boundaries(self) -> bool {
        self.spec().user_words_at_unit_boundaries
    }

    /// Returns the template groups the language uses.
    pub(crate) fn templates(self) -> TemplateSet {
        self.spec().templates
    }

    /// Returns whether the language decides the two gaps around a space
    /// together (see [`LanguageSpec::joint_spaces`]).
    pub(crate) fn joint_spaces(self) -> bool {
        self.spec().joint_spaces
    }

    /// Returns whether a space is always a word of its own in the language (see
    /// [`LanguageSpec::separate_spaces`]).
    pub(crate) fn separate_spaces(self) -> bool {
        self.spec().separate_spaces
    }

    /// Returns whether a capital right behind a small letter is always inside a
    /// word in the language (see [`LanguageSpec::capitals_inside_words`]).
    pub(crate) fn capitals_inside_words(self) -> bool {
        self.spec().capitals_inside_words
    }

    /// Classifies a character into a language-specific type id (an index
    /// into [`type_codes`](Self::type_codes)).
    ///
    /// A character of the BMP (U+0000..=U+FFFF) is looked up in a 64 KiB
    /// table per language, built on the language's first call from
    /// [`char_type_id_by_range`](Self::char_type_id_by_range), which
    /// classifies the other characters directly (issue #318). Both paths
    /// give the same id by construction; lookups are allocation-free and
    /// O(1).
    #[inline]
    pub(crate) fn char_type_id(self, c: char) -> u8 {
        match bmp_type_table(self).get(c as usize) {
            Some(&entry) => entry & TYPE_BITS,
            None => self.char_type_id_by_range(c),
        }
    }

    /// [`char_type_id`](Self::char_type_id) with [`STABLE_BIT`] set when the
    /// character is in the BMP, stable under NFC
    /// (`crate::normalize::is_stable_bmp`), no part of an emoji of several
    /// characters (`crate::emoji::is_joiner`) and no space that the segmenter has
    /// to separate ([`separate_spaces`](Self::separate_spaces)), and with
    /// [`CAPITAL_BIT`] or [`SMALL_BIT`] set for a letter with case if the
    /// language needs them ([`capitals_inside_words`](Self::capitals_inside_words)):
    /// the table entry as stored, the segmenter's per-character read (issue
    /// #359). The segmenter tests and clears the bits over the whole sentence
    /// afterwards, which costs less than testing them character by character.
    ///
    /// # Returns
    /// The type id, with [`STABLE_BIT`] set for such a BMP character (never
    /// for a character outside the BMP) and with the bit of its case.
    #[inline]
    pub(crate) fn char_type_entry(self, c: char) -> u8 {
        match bmp_type_table(self).get(c as usize) {
            Some(&entry) => entry,
            None => self.char_type_entry_above_bmp(c),
        }
    }

    /// [`char_type_entry`](Self::char_type_entry) for a character outside the
    /// BMP. Out of line, so that the lookup of the others stays small enough for
    /// the segmenter's loop.
    #[inline(never)]
    fn char_type_entry_above_bmp(self, c: char) -> u8 {
        let case = if self.capitals_inside_words() { case_bit(c) } else { 0 };
        self.char_type_id_by_range(c) | case
    }

    /// Classifies a character with the language's `match` on character
    /// ranges: the definition the BMP table of
    /// [`char_type_id`](Self::char_type_id) is built from.
    fn char_type_id_by_range(self, c: char) -> u8 {
        (self.spec().classify)(c)
    }

    /// Classifies a character into a language-specific type code.
    ///
    /// Returns "O" (Other) if the character does not belong to any class.
    /// Implemented as a table lookup over the crate-internal numeric type id
    /// (`char_type_id`) that the segmenter uses, so the string codes and the
    /// numeric ids are consistent by construction.
    ///
    /// # Arguments
    /// * `c` - The character to classify.
    #[must_use]
    pub fn char_type(&self, c: char) -> &'static str {
        self.type_codes()[self.char_type_id(c) as usize]
    }
}

// The position of a language in `ALL` is its slot in the tables of
// `bmp_type_table`, and the order of the error message.
const _: () = {
    let mut i = 0;
    while i < Language::ALL.len() {
        assert!(Language::ALL[i] as usize == i, "ALL is not in the order of the variants");
        i += 1;
    }
};

/// Number of code points in the BMP (U+0000..=U+FFFF).
const BMP_LEN: usize = 0x1_0000;

/// The bit of a BMP type table entry set when the character is stable under
/// NFC (issue #359), makes no emoji of several characters (#591) and is no space
/// in a language that separates them (#594). A sentence whose characters all
/// have the bit needs none of the three looked at.
pub(crate) const STABLE_BIT: u8 = 0x80;

/// The bit of a type table entry set for a capital, in a language that keeps a
/// capital right behind a small letter inside the word (#599).
pub(crate) const CAPITAL_BIT: u8 = 0x40;

/// The bit of a type table entry set for a small letter, in the same languages
/// as [`CAPITAL_BIT`]. One place below it, so that a shift by one compares a
/// letter with the next one.
pub(crate) const SMALL_BIT: u8 = CAPITAL_BIT >> 1;

/// The bits of a type table entry that hold the type id.
pub(crate) const TYPE_BITS: u8 = SMALL_BIT - 1;

/// Returns the bit that says whether a character is a capital or a small letter,
/// or 0 for any other character.
fn case_bit(c: char) -> u8 {
    if is_small_letter(c) {
        SMALL_BIT
    } else if is_capital_letter(c) {
        CAPITAL_BIT
    } else {
        0
    }
}

/// Returns the BMP type table of `language`: the id
/// [`Language::char_type_id_by_range`] gives each BMP code point (0 for the
/// surrogates, which are not characters), with [`STABLE_BIT`] set for the
/// characters that need no second look and the bit of its case for a letter.
/// Built on the language's first call and kept for the life of the process.
///
/// # Arguments
/// * `language` - The language whose table to return.
///
/// # Returns
/// The table, indexed by code point.
fn bmp_type_table(language: Language) -> &'static [u8; BMP_LEN] {
    static TABLES: [OnceLock<Box<[u8; BMP_LEN]>>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    TABLES[language as usize].get_or_init(|| {
        // Built on the heap: a 64 KiB array is too large for some stacks
        // (e.g. wasm32's).
        let mut table = vec![0u8; BMP_LEN];
        let (separate_spaces, capitals) =
            (language.separate_spaces(), language.capitals_inside_words());
        for (code, id) in (0u32..).zip(table.iter_mut()) {
            if let Some(c) = char::from_u32(code) {
                let type_id = language.char_type_id_by_range(c);
                debug_assert!(type_id <= TYPE_BITS, "type ids fit in five bits");
                let separate = separate_spaces && c.is_whitespace();
                let stable = is_stable_bmp(c) && !is_joiner(c) && !separate;
                let case = if capitals { case_bit(c) } else { 0 };
                *id = type_id | case | if stable { STABLE_BIT } else { 0 };
            }
        }
        table.into_boxed_slice().try_into().expect("the table holds BMP_LEN entries")
    })
}

#[cfg(test)]
mod bundled_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that `language` is in [`Language::ALL`] and is read back from
    /// its name and its code, in lower and upper case. Called by the tests
    /// of each language: a language missing in `ALL` compiles.
    pub(super) fn check_listed(language: Language, name: &str, code: &str) {
        assert!(Language::ALL.contains(&language), "{name} is not in Language::ALL");
        assert_eq!(language.to_string(), name);
        for s in [name, code, &name.to_uppercase(), &code.to_uppercase()] {
            assert_eq!(s.parse::<Language>().ok(), Some(language), "{s}");
        }
    }

    #[test]
    fn test_names_and_codes_are_unique() {
        // `FromStr` takes the first match, so a name or code used twice
        // would hide a language.
        let mut seen = std::collections::HashSet::new();
        for &language in Language::ALL {
            let spec = language.spec();
            assert!(seen.insert(spec.name), "{} is used twice", spec.name);
            assert!(seen.insert(spec.code), "{} is used twice", spec.code);
        }
    }

    #[test]
    fn test_char_type_id_table_matches_ranges() {
        // char_type_id looks BMP characters up in a table built from the
        // range match (#318). It must give the match's id for every BMP
        // character of every language, and characters above the BMP must
        // take the match, not the table entry of their low 16 bits (A, あ, 一,
        // Ａ and U+FFFF here).
        let above_bmp = ['\u{10041}', '\u{13042}', '\u{14E00}', '\u{1FF21}', '\u{10FFFF}'];
        for &language in Language::ALL {
            for c in (0..=0xFFFF).filter_map(char::from_u32).chain(above_bmp) {
                assert_eq!(
                    language.char_type_id(c),
                    language.char_type_id_by_range(c),
                    "{language}: {c:?}"
                );
            }
            // The first two are letters of other scripts (Linear B and Egyptian
            // hieroglyphs), and the others are no characters.
            let upper = if language.type_codes().contains(&"U") { "U" } else { "A" };
            for (c, code) in above_bmp.into_iter().zip([upper, upper, "O", "O", "O"]) {
                assert_eq!(language.char_type(c), code, "{language}: {c:?}");
            }
        }
    }

    // --- Language enum tests ---

    #[test]
    fn test_language_from_str() {
        // The names and codes of each language are checked in its own file.
        for s in ["japanese", "ja", "Japanese", "JA"] {
            assert_eq!(s.parse::<Language>().unwrap(), Language::Japanese, "{s}");
        }
        for s in ["classical_chinese", "lzh", "LZH"] {
            assert_eq!(s.parse::<Language>().unwrap(), Language::ClassicalChinese, "{s}");
        }
        assert!("klingon".parse::<Language>().is_err());
        assert!("".parse::<Language>().is_err());
    }

    #[test]
    fn test_parse_language_error_message() {
        // #128: the CLI shows the message of the typed parse error through
        // clap. It lists every language with its code.
        let err = "klingon".parse::<Language>().unwrap_err();
        let message = err.to_string();
        let list = message
            .strip_prefix("Unsupported language: 'klingon'. Supported: ")
            .unwrap_or_else(|| panic!("{message}"));
        assert!(list.starts_with("japanese (ja), chinese (zh), "), "{list}");
        let languages: Vec<&str> = list.split(", ").collect();
        assert_eq!(languages.len(), Language::ALL.len(), "{list}");
        assert_eq!(err.input(), "klingon");
    }

    #[test]
    fn test_language_display() {
        assert_eq!(Language::Japanese.to_string(), "japanese");
        assert_eq!(Language::ClassicalChinese.to_string(), "classical_chinese");
    }

    #[test]
    fn test_language_default() {
        assert_eq!(Language::default(), Language::Japanese);
    }

    // --- Type-code table tests (#136) ---

    #[test]
    fn test_space_type_id_is_the_whitespace_class() {
        // space_type_id (#333) names the "W" class where a language has
        // one, and a space, a tab and a no-break space fall into it;
        // languages without "W" return None.
        for &lang in Language::ALL {
            let w = lang.type_codes().iter().position(|&code| code == "W");
            assert_eq!(lang.space_type_id().map(usize::from), w, "{lang}");
            if let Some(id) = lang.space_type_id() {
                for c in [' ', '\t', '\u{00A0}'] {
                    assert_eq!(lang.char_type_id(c), id, "{lang}: {c:?}");
                }
            }
        }
        assert_eq!(Language::Vietnamese.space_type_id(), Some(5));
        assert_eq!(Language::Japanese.space_type_id(), None);
    }

    #[test]
    fn test_capitals_inside_words() {
        // #599: every language but those that attach a pronoun with a capital to
        // a word, `kepadaNya` in Indonesian. Only there, the case of a letter is
        // not asked for.
        let others: Vec<Language> =
            Language::ALL.iter().copied().filter(|l| !l.capitals_inside_words()).collect();
        assert_eq!(others, [Language::Spanish, Language::Indonesian, Language::Italian]);
        for &lang in Language::ALL {
            // The type id, the case and `STABLE_BIT` share a byte.
            assert!(lang.type_codes().len() <= usize::from(TYPE_BITS) + 1, "{lang}");
            let with_case = lang.capitals_inside_words();
            for (c, case) in [
                ('A', CAPITAL_BIT),
                ('a', SMALL_BIT),
                ('É', CAPITAL_BIT),
                ('ß', SMALL_BIT),
                ('Ж', CAPITAL_BIT),
                ('ж', SMALL_BIT),
                // Outside the BMP, and so not in the table
                ('\u{10400}', CAPITAL_BIT),
                ('\u{10428}', SMALL_BIT),
                // Uppercase in Unicode, but no letters
                ('Ⅶ', 0),
                ('🅿', 0),
                ('1', 0),
                (' ', 0),
                ('あ', 0),
                ('ا', 0),
            ] {
                let entry = lang.char_type_entry(c);
                let expected = if with_case { case } else { 0 };
                assert_eq!(entry & (CAPITAL_BIT | SMALL_BIT), expected, "{lang}: {c:?}");
                assert_eq!(entry & TYPE_BITS, lang.char_type_id(c), "{lang}: {c:?}");
            }
        }
    }

    #[test]
    fn test_separate_spaces() {
        // #594: the languages written without spaces whose words have none
        // inside. Only there, a space needs a second look.
        let separate: Vec<Language> =
            Language::ALL.iter().copied().filter(|l| l.separate_spaces()).collect();
        let expected = [
            Language::Japanese,
            Language::Chinese,
            Language::Thai,
            Language::ClassicalChinese,
            Language::Cantonese,
            Language::ClassicalTibetan,
        ];
        assert_eq!(separate, expected);
        for &lang in Language::ALL {
            // The two settings say different things about a space.
            assert!(!(lang.separate_spaces() && lang.joint_spaces()), "{lang}");
            for c in [' ', '\t', '\u{00A0}', '\u{3000}'] {
                let stable = lang.char_type_entry(c) & STABLE_BIT != 0;
                assert_eq!(stable, !expected.contains(&lang), "{lang}: {c:?}");
                assert_eq!(lang.char_type_entry(c) & !STABLE_BIT, lang.char_type_id(c), "{lang}");
            }
            assert!(lang.char_type_entry('a') & STABLE_BIT != 0, "{lang}");
        }
    }

    #[test]
    fn test_syllable_separator() {
        // #416: the tsheg separates the syllables of Classical Tibetan; no
        // other language has such a mark, so its spaces do, if it has any.
        for &lang in Language::ALL {
            let separator = lang.syllable_separator();
            assert_eq!(separator.space, lang.space_type_id(), "{lang}");
            let tibetan = lang == Language::ClassicalTibetan;
            assert_eq!(separator.mark.is_some(), tibetan, "{lang}");
        }
        let mark = Language::ClassicalTibetan.syllable_separator().mark;
        assert_eq!(mark, Some(Language::ClassicalTibetan.char_type_id('\u{0F0B}')));
    }

    #[test]
    fn test_type_codes_unique_and_shared_prefix() {
        // The packed-key encoding relies on ids (table indices) mapping
        // one-to-one to codes, and on the shared codes sitting at fixed
        // indices so punct_latin_digit can stay language-agnostic.
        for &lang in Language::ALL {
            let codes = lang.type_codes();
            for (i, a) in codes.iter().enumerate() {
                for b in &codes[i + 1..] {
                    assert_ne!(a, b, "duplicate type code in {lang} table");
                }
            }
            assert_eq!(codes[OTHER_TYPE_ID as usize], "O");
            assert_eq!(codes[1], "P");
            assert_eq!(codes[2], "A");
            assert_eq!(codes[3], "N");
        }
    }

    #[test]
    fn test_type_codes_prefix_free() {
        // The load-time feature parser decodes concatenated type codes left
        // to right; that is deterministic only while no code is a prefix of
        // another. In particular "S" alone must not be a Korean code (SN/SF
        // are the only multi-character codes).
        for &lang in Language::ALL {
            let codes = lang.type_codes();
            for (i, a) in codes.iter().enumerate() {
                for (j, b) in codes.iter().enumerate() {
                    if i != j {
                        assert!(!b.starts_with(a), "{lang}: code {a:?} is a prefix of {b:?}");
                    }
                }
            }
            assert!(!codes.contains(&"S"));
        }
    }

    #[test]
    fn test_char_type_id_consistent_with_char_type() {
        // char_type is a table lookup over char_type_id, so consistency is
        // structural; this pins the id values for a representative sample.
        let samples = [
            'あ', 'ア', '漢', '的', '中', '는', '한', '가', 'A', 't', '5', '。', '@', ' ', '\'',
            'ก', 'เ', 'า', '\u{0E48}', '๕',
        ];
        for &lang in Language::ALL {
            for c in samples {
                let id = lang.char_type_id(c) as usize;
                assert!(id < lang.type_codes().len());
                assert_eq!(lang.type_codes()[id], lang.char_type(c));
            }
        }
    }
}
