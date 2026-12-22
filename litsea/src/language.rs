//! Supported languages and character type classification.
//!
//! Defines [`Language`] and the per-language character classification
//! rules: every character maps to a language-specific type code (e.g. "H"
//! for Kanji) through `match`-based Unicode range checks, looked up in a
//! table built from them for the BMP, feeding the type-based feature
//! templates of the segmenter.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use crate::normalize::is_stable_bmp;

/// Error returned when parsing a [`Language`] from a string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "Unsupported language: '{input}'. Supported: japanese (ja), chinese (zh), korean (ko), english (en), thai (th), classical_chinese (lzh), vietnamese (vi), cantonese (yue), lao (lo)"
)]
pub struct ParseLanguageError {
    input: String,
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
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Language::Japanese => write!(f, "japanese"),
            Language::Chinese => write!(f, "chinese"),
            Language::Korean => write!(f, "korean"),
            Language::English => write!(f, "english"),
            Language::Thai => write!(f, "thai"),
            Language::ClassicalChinese => write!(f, "classical_chinese"),
            Language::Vietnamese => write!(f, "vietnamese"),
            Language::Cantonese => write!(f, "cantonese"),
            Language::Lao => write!(f, "lao"),
        }
    }
}

impl FromStr for Language {
    type Err = ParseLanguageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "japanese" | "ja" => Ok(Language::Japanese),
            "chinese" | "zh" => Ok(Language::Chinese),
            "korean" | "ko" => Ok(Language::Korean),
            "english" | "en" => Ok(Language::English),
            "thai" | "th" => Ok(Language::Thai),
            "classical_chinese" | "lzh" => Ok(Language::ClassicalChinese),
            "vietnamese" | "vi" => Ok(Language::Vietnamese),
            "cantonese" | "yue" => Ok(Language::Cantonese),
            "lao" | "lo" => Ok(Language::Lao),
            _ => Err(ParseLanguageError {
                input: s.to_string(),
            }),
        }
    }
}

/// Type id of the "O" (Other) code. Shared by every language: index 0 of
/// every [`Language::type_codes`] table. Also used by the segmenter as the
/// padding type id (padding is intentionally indistinguishable from a real
/// Other-class character, matching the string representation).
pub(crate) const OTHER_TYPE_ID: u8 = 0;
/// Type id of the shared "P" (punctuation) code (index 1 in every table).
const PUNCT_TYPE_ID: u8 = 1;
/// Type id of the shared "A" (Latin) code (index 2 in every table).
const LATIN_TYPE_ID: u8 = 2;
/// Type id of the shared "N" (digit) code (index 3 in every table).
const DIGIT_TYPE_ID: u8 = 3;

impl Language {
    /// Returns the ordered table of type codes this language can produce.
    ///
    /// The index of a code in this table is its type id as returned by
    /// [`char_type_id`](Self::char_type_id). The shared codes occupy fixed
    /// indices across all languages ("O" = 0, "P" = 1, "A" = 2, "N" = 3);
    /// language-specific codes follow from index 4.
    pub(crate) fn type_codes(self) -> &'static [&'static str] {
        match self {
            Language::Japanese => &["O", "P", "A", "N", "M", "H", "I", "K"],
            Language::Chinese | Language::ClassicalChinese | Language::Cantonese => {
                &["O", "P", "A", "N", "F", "C", "X", "R", "B"]
            }
            Language::Korean => &["O", "P", "A", "N", "E", "SN", "SF", "J", "G", "H"],
            Language::English | Language::Vietnamese => &["O", "P", "A", "N", "U", "W", "Q"],
            Language::Thai | Language::Lao => &["O", "P", "A", "N", "C", "L", "F", "M", "W"],
        }
    }

    /// Returns the type id of the language's whitespace class ("W"), or
    /// `None` if the language has none (its spaces fall into another
    /// class).
    pub(crate) const fn space_type_id(self) -> Option<u8> {
        match self {
            Language::English | Language::Vietnamese => Some(5),
            Language::Thai | Language::Lao => Some(8),
            Language::Japanese
            | Language::Chinese
            | Language::Korean
            | Language::ClassicalChinese
            | Language::Cantonese => None,
        }
    }

    /// Returns whether a user-dictionary occurrence must start and end at a
    /// unit boundary in this language (issue #357), that is, not between
    /// two characters of a run of letters, digits and combining marks (the
    /// units of `crate::syllable`).
    ///
    /// True for the languages whose words are made of whole units: in the
    /// gold test splits no word boundary falls inside a unit in Vietnamese
    /// (VTB, whole syllables) or Korean (GSD, whole eojeols), and 0.40% do
    /// in English (EWT), all contraction splits such as `do|n't` that the
    /// model makes without a dictionary. There, an occurrence that starts or
    /// ends inside a unit (`York` in `Yorkshire`) cannot be a word. Thai,
    /// Lao, Japanese, Chinese, Classical Chinese and Cantonese split words
    /// inside runs of letters (64% and 83% of the Thai and Japanese gold
    /// boundaries), so their dictionary words match anywhere.
    pub(crate) const fn user_words_at_unit_boundaries(self) -> bool {
        match self {
            Language::English | Language::Vietnamese | Language::Korean => true,
            Language::Japanese
            | Language::Chinese
            | Language::ClassicalChinese
            | Language::Cantonese
            | Language::Thai
            | Language::Lao => false,
        }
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
            Some(&entry) => entry & !STABLE_BIT,
            None => self.char_type_id_by_range(c),
        }
    }

    /// [`char_type_id`](Self::char_type_id) with [`STABLE_BIT`] set when the
    /// character is in the BMP and stable under NFC
    /// (`crate::normalize::is_stable_bmp`): the table entry as stored, the
    /// segmenter's per-character read (issue #359). The segmenter tests and
    /// clears the bit over the whole sentence afterwards, which costs less
    /// than testing it character by character.
    ///
    /// # Returns
    /// The type id, with [`STABLE_BIT`] set for a stable BMP character (never
    /// for a character outside the BMP).
    #[inline]
    pub(crate) fn char_type_entry(self, c: char) -> u8 {
        match bmp_type_table(self).get(c as usize) {
            Some(&entry) => entry,
            None => self.char_type_id_by_range(c),
        }
    }

    /// Classifies a character with the language's `match` on character
    /// ranges: the definition the BMP table of
    /// [`char_type_id`](Self::char_type_id) is built from.
    fn char_type_id_by_range(self, c: char) -> u8 {
        match self {
            Language::Japanese => japanese_char_type_id(c),
            Language::Chinese | Language::ClassicalChinese => chinese_char_type_id(c),
            Language::Korean => korean_char_type_id(c),
            Language::English | Language::Vietnamese => english_char_type_id(c),
            Language::Thai => thai_char_type_id(c),
            Language::Cantonese => cantonese_char_type_id(c),
            Language::Lao => lao_char_type_id(c),
        }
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

/// Number of code points in the BMP (U+0000..=U+FFFF).
const BMP_LEN: usize = 0x1_0000;

/// The bit of a BMP type table entry set when the character is stable under
/// NFC (issue #359); the type id is the entry without it.
pub(crate) const STABLE_BIT: u8 = 0x80;

/// Returns the BMP type table of `language`: the id
/// [`Language::char_type_id_by_range`] gives each BMP code point (0 for the
/// surrogates, which are not characters), with [`STABLE_BIT`] set for the
/// characters that are stable under NFC. Built on the language's first
/// call and kept for the life of the process.
///
/// # Arguments
/// * `language` - The language whose table to return.
///
/// # Returns
/// The table, indexed by code point.
fn bmp_type_table(language: Language) -> &'static [u8; BMP_LEN] {
    static TABLES: [OnceLock<Box<[u8; BMP_LEN]>>; 9] = [const { OnceLock::new() }; 9];
    let slot = match language {
        Language::Japanese => 0,
        Language::Chinese => 1,
        Language::Korean => 2,
        Language::English => 3,
        Language::Thai => 4,
        Language::ClassicalChinese => 5,
        Language::Vietnamese => 6,
        Language::Cantonese => 7,
        Language::Lao => 8,
    };
    TABLES[slot].get_or_init(|| {
        // Built on the heap: a 64 KiB array is too large for some stacks
        // (e.g. wasm32's).
        let mut table = vec![0u8; BMP_LEN];
        for (code, id) in (0u32..).zip(table.iter_mut()) {
            if let Some(c) = char::from_u32(code) {
                let type_id = language.char_type_id_by_range(c);
                debug_assert!(type_id < STABLE_BIT, "type ids fit in seven bits");
                *id = type_id | if is_stable_bmp(c) { STABLE_BIT } else { 0 };
            }
        }
        table.into_boxed_slice().try_into().expect("the table holds BMP_LEN entries")
    })
}

/// Classes shared by all languages, checked after the language-specific ones:
/// - "P" (id 1): CJK Symbols and Punctuation + full-width punctuation
/// - "A" (id 2): ASCII and full-width Latin characters
/// - "N" (id 3): Digits (ASCII and full-width)
fn punct_latin_digit(c: char) -> Option<u8> {
    match c {
        '\u{3000}'..='\u{303F}'
        | '\u{FF01}'..='\u{FF0F}'
        | '\u{FF1A}'..='\u{FF20}'
        | '\u{FF3B}'..='\u{FF40}'
        | '\u{FF5B}'..='\u{FF65}' => Some(PUNCT_TYPE_ID),
        'a'..='z' | 'A'..='Z' | 'ａ'..='ｚ' | 'Ａ'..='Ｚ' => Some(LATIN_TYPE_ID),
        '0'..='9' | '０'..='９' => Some(DIGIT_TYPE_ID),
        _ => None,
    }
}

/// Character type classification for Japanese, returning type ids.
///
/// Type codes (ids per the Japanese [`Language::type_codes`] table):
/// - "M" (4): Kanji numbers (一二三四五六七八九十百千万億兆)
/// - "H" (5): Kanji (CJK Unified Ideographs, U+4E00..=U+9FFF, plus 々〆ヵヶ)
/// - "I" (6): Hiragana
/// - "K" (7): Katakana (full-width and half-width)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
fn japanese_char_type_id(c: char) -> u8 {
    match c {
        '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十' | '百' | '千'
        | '万' | '億' | '兆' => 4, // "M"
        // CJK Unified Ideographs (U+4E00..=U+9FFF) plus 々〆ヵヶ
        '\u{4E00}'..='\u{9FFF}' | '々' | '〆' | 'ヵ' | 'ヶ' => 5, // "H"
        // ぁ-ん
        '\u{3041}'..='\u{3093}' => 6, // "I"
        // ァ-ヴ, ー, half-width ｱ-ﾝ and ﾞﾟ
        '\u{30A1}'..='\u{30F4}' | 'ー' | '\u{FF71}'..='\u{FF9D}' | 'ﾞ' | 'ﾟ' => 7, // "K"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

/// Character type classification for Chinese, returning type ids. Classical
/// Chinese uses it too: a list of Classical function words in place of the
/// modern one in "F" did not change quality on held-out works of UD
/// Classical_Chinese-Kyoto (issue #334).
///
/// Type codes (ids per the Chinese [`Language::type_codes`] table):
/// - "F" (4): High-frequency function words (虚词: 的了在是和不也 etc.)
/// - "C" (5): CJK Unified Ideographs (U+4E00..U+9FFF)
/// - "X" (6): CJK Extension A (U+3400..U+4DBF)
/// - "R" (7): CJK Radicals and Kangxi Radicals (U+2E80..U+2FDF)
/// - "B" (8): Bopomofo (Zhuyin)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
fn chinese_char_type_id(c: char) -> u8 {
    match c {
        // High-frequency function words (虚词): structural particles,
        // aspect/modal particles, conjunctions, prepositions, and common
        // grammatical verbs/adverbs
        '的' | '地' | '得' | '了' | '着' | '过' | '吗' | '呢' | '吧' | '啊' | '嘛' | '和'
        | '与' | '或' | '但' | '而' | '且' | '及' | '在' | '从' | '到' | '把' | '被' | '对'
        | '向' | '给' | '是' | '有' | '不' | '也' | '都' | '就' | '要' | '会' | '能' | '可' =>
        {
            4 // "F"
        }
        '\u{4E00}'..='\u{9FFF}' => 5, // "C"
        '\u{3400}'..='\u{4DBF}' => 6, // "X"
        '\u{2E80}'..='\u{2FDF}' => 7, // "R"
        // Bopomofo + Bopomofo Extended
        '\u{3100}'..='\u{312F}' | '\u{31A0}'..='\u{31BF}' => 8, // "B"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

/// Character type classification for Cantonese, returning type ids: the
/// Chinese table ([`chinese_char_type_id`]) with its own function-word
/// class.
///
/// "F" (4) holds the 36 Cantonese characters most often tagged ADP, AUX,
/// CCONJ, PART, PRON or SCONJ among the one-character words tagged so in at
/// least half of their occurrences, in three of the four documents of UD
/// Cantonese-HK (the rule of issue #334). It raised the segmentation Word
/// F1 of models scored on held-out documents by 0.89 points over Chinese's
/// list, and by 0.60 with UD Chinese-GSD in the training data (issue #382).
/// Chinese's function words that are not in the list (的, 了, …) are
/// ideographs like any other here: "C".
///
/// The other codes are Chinese's: "C", "X", "R", "B", "P", "A", "N" and "O".
fn cantonese_char_type_id(c: char) -> u8 {
    match c {
        '嘅' | '我' | '呢' | '你' | '呀' | '佢' | '咗' | '㗎' | '喺' | '啦' | '要' | '會'
        | '想' | '到' | '而' | '囖' | '嘞' | '過' | '先' | '阿' | '唧' | '得' | '喇' | '喎'
        | '咩' | '由' | '吖' | '可' | '所' | '緊' | '唻' | '晒' | '上' | '住' | '嘑' | '嘛' =>
        {
            4 // "F"
        }
        _ => match chinese_char_type_id(c) {
            // Chinese's function words, all in U+4E00..=U+9FFF
            4 => 5, // "C"
            id => id,
        },
    }
}

/// Character type classification for Korean, returning type ids.
///
/// Type codes (ids per the Korean [`Language::type_codes`] table):
/// - "E" (4): High-frequency particles/endings (조사/어미: 은는을를의에)
/// - "SN" (5): Hangul Syllable without 받침 (e.g., 가, 나, 하)
/// - "SF" (6): Hangul Syllable with 받침 (e.g., 한, 글, 각)
/// - "J" (7): Hangul Jamo (U+1100..U+11FF)
/// - "G" (8): Hangul Compatibility Jamo (U+3130..U+318F)
/// - "H" (9): Hanja / CJK Ideographs (U+4E00..U+9FFF)
/// - "P" / "A" / "N": see [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
fn korean_char_type_id(c: char) -> u8 {
    match c {
        // Overwhelmingly used as grammatical particles:
        // 은/는 (topic), 을/를 (object), 의 (possessive), 에 (locative)
        '은' | '는' | '을' | '를' | '의' | '에' => 4, // "E"
        // Hangul Syllables: (codepoint - 0xAC00) % 28 == 0 means no 받침
        // (final consonant)
        '\u{AC00}'..='\u{D7AF}' => {
            if (c as u32 - 0xAC00).is_multiple_of(28) {
                5 // "SN"
            } else {
                6 // "SF"
            }
        }
        '\u{1100}'..='\u{11FF}' => 7, // "J"
        '\u{3130}'..='\u{318F}' => 8, // "G"
        '\u{4E00}'..='\u{9FFF}' => 9, // "H"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

/// Character type classification for English, returning type ids.
///
/// Type codes (ids per the English [`Language::type_codes`] table):
/// - "U" (4): Uppercase Latin (A-Z, full-width Ａ-Ｚ) — sentence-initial
///   capitals, proper nouns, and acronyms correlate with boundaries
/// - "W" (5): Horizontal whitespace (space, tab, NBSP). Only U+0020 occurs
///   in training data; tab and NBSP share the id so pasted input inherits
///   space behavior instead of falling back to "O"
/// - "Q" (6): Apostrophe (U+0027 and U+2019) — the intra-token marker of
///   contractions and possessives (`do|n't`, `Google|'s`)
/// - "P" (1): ASCII punctuation except the apostrophe, plus General
///   Punctuation (dashes, typographic quotes, ellipsis) except U+2019.
///   Note this deliberately includes characters other languages leave as
///   "O" (e.g. '@'); CJK/full-width punctuation still maps to "P" via
///   [`punct_latin_digit`]
/// - "A" (2): Lowercase Latin (uppercase is intercepted by "U" above);
///   "N" (3): digits — both via [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
fn english_char_type_id(c: char) -> u8 {
    match c {
        'A'..='Z' | 'Ａ'..='Ｚ' => 4, // "U"
        ' ' | '\t' | '\u{00A0}' => 5, // "W"
        '\'' | '\u{2019}' => 6,       // "Q"
        // ASCII punctuation minus the apostrophe (U+0027), plus General
        // Punctuation (U+2010..U+2027) minus the apostrophe (U+2019)
        '!'..='&'
        | '('..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2018}'
        | '\u{201A}'..='\u{2027}' => 1, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

/// Character type classification for Thai, returning type ids.
///
/// The Thai classes follow where a character can sit in a word: in the
/// UD Thai-TUD train split, a leading vowel never ends a word, and no
/// following vowel or combining mark ever starts one (issue #332).
///
/// Type codes (ids per the Thai [`Language::type_codes`] table):
/// - "C" (4): Consonants (U+0E01..=U+0E2E)
/// - "L" (5): Leading vowels (U+0E40..=U+0E44)
/// - "F" (6): Following vowels (U+0E30, U+0E32, U+0E33, U+0E45)
/// - "M" (7): Combining marks: above and below vowels (U+0E31,
///   U+0E34..=U+0E3A), maitaikhu, tone marks, thanthakhat, nikhahit and
///   yamakkan (U+0E47..=U+0E4E)
/// - "W" (8): Horizontal whitespace (space, tab, NBSP), as in English
/// - "P" (1): Thai signs written apart from a syllable (U+0E2F paiyannoi,
///   U+0E3F baht, U+0E46 maiyamok, U+0E4F fongman, U+0E5A, U+0E5B), ASCII
///   punctuation and General Punctuation (U+2010..=U+2027), and the shared
///   punctuation of [`punct_latin_digit`]
/// - "N" (3): Thai digits (U+0E50..=U+0E59) and the shared digits
/// - "A" (2): Latin, via [`punct_latin_digit`]
/// - "O" (0): Other (fallback)
fn thai_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E01}'..='\u{0E2E}' => 4,                           // "C"
        '\u{0E40}'..='\u{0E44}' => 5,                           // "L"
        '\u{0E30}' | '\u{0E32}' | '\u{0E33}' | '\u{0E45}' => 6, // "F"
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0E50}'..='\u{0E59}' => DIGIT_TYPE_ID,               // "N"
        // Thai signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0E2F}'
        | '\u{0E3F}'
        | '\u{0E46}'
        | '\u{0E4F}'
        | '\u{0E5A}'
        | '\u{0E5B}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

/// Character type classification for Lao, returning type ids.
///
/// Lao uses Thai's codes, with each Lao letter in the class of its Thai
/// counterpart (issue #388). On the HVULao_NLP dev split, the classes were
/// level with classifying every Lao character as "O" for the full model
/// (-0.10 points of Word F1, standard error 0.15), and 0.47 points higher
/// (standard error 0.18) with the model pruned to 50,000 features.
///
/// Type codes (ids per the Lao [`Language::type_codes`] table, Thai's):
/// - "C" (4): Consonants (the assigned code points of U+0E81..=U+0EAE, and
///   U+0EDC..=U+0EDF: ໜ, ໝ and the two Khmu letters)
/// - "L" (5): Leading vowels (U+0EC0..=U+0EC4)
/// - "F" (6): Following vowels (U+0EB0, U+0EB2, U+0EB3, and the semivowel
///   sign nyo U+0EBD)
/// - "M" (7): Combining marks: above and below vowels, the Pali virama and
///   the semivowel sign lo (U+0EB1, U+0EB4..=U+0EBC), tone marks, the
///   cancellation mark, niggahita and yamakkan (U+0EC8..=U+0ECE)
/// - "W" (8): Horizontal whitespace (space, tab, NBSP), as in Thai
/// - "P" (1): Lao signs written apart from a syllable (U+0EAF ellipsis,
///   U+0EC6 ko la), ASCII punctuation and General Punctuation
///   (U+2010..=U+2027), and the shared punctuation of [`punct_latin_digit`]
/// - "N" (3): Lao digits (U+0ED0..=U+0ED9) and the shared digits
/// - "A" (2): Latin, via [`punct_latin_digit`]
/// - "O" (0): Other (fallback), including the unassigned code points of the
///   Lao block
fn lao_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E81}'
        | '\u{0E82}'
        | '\u{0E84}'
        | '\u{0E86}'..='\u{0E8A}'
        | '\u{0E8C}'..='\u{0EA3}'
        | '\u{0EA5}'
        | '\u{0EA7}'..='\u{0EAE}'
        | '\u{0EDC}'..='\u{0EDF}' => 4, // "C"
        '\u{0EC0}'..='\u{0EC4}' => 5,                           // "L"
        '\u{0EB0}' | '\u{0EB2}' | '\u{0EB3}' | '\u{0EBD}' => 6, // "F"
        '\u{0EB1}' | '\u{0EB4}'..='\u{0EBC}' | '\u{0EC8}'..='\u{0ECE}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0ED0}'..='\u{0ED9}' => DIGIT_TYPE_ID,               // "N"
        // Lao signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0EAF}'
        | '\u{0EC6}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_type_id_table_matches_ranges() {
        // char_type_id looks BMP characters up in a table built from the
        // range match (#318). It must give the match's id for every BMP
        // character of every language, and characters above the BMP must
        // take the match ("O" in every language), not the table entry of
        // their low 16 bits (A, あ, 一, Ａ and U+FFFF here).
        let above_bmp = ['\u{10041}', '\u{13042}', '\u{14E00}', '\u{1FF21}', '\u{10FFFF}'];
        for language in ALL_LANGUAGES {
            for c in (0..=0xFFFF).filter_map(char::from_u32).chain(above_bmp) {
                assert_eq!(
                    language.char_type_id(c),
                    language.char_type_id_by_range(c),
                    "{language}: {c:?}"
                );
            }
            for c in above_bmp {
                assert_eq!(language.char_type(c), "O", "{language}: {c:?}");
            }
        }
    }

    // --- Language enum tests ---

    #[test]
    fn test_language_from_str() {
        assert_eq!("japanese".parse::<Language>().unwrap(), Language::Japanese);
        assert_eq!("ja".parse::<Language>().unwrap(), Language::Japanese);
        assert_eq!("Japanese".parse::<Language>().unwrap(), Language::Japanese);
        assert_eq!("chinese".parse::<Language>().unwrap(), Language::Chinese);
        assert_eq!("zh".parse::<Language>().unwrap(), Language::Chinese);
        assert_eq!("Chinese".parse::<Language>().unwrap(), Language::Chinese);
        assert_eq!("korean".parse::<Language>().unwrap(), Language::Korean);
        assert_eq!("ko".parse::<Language>().unwrap(), Language::Korean);
        assert_eq!("KOREAN".parse::<Language>().unwrap(), Language::Korean);
        assert_eq!("english".parse::<Language>().unwrap(), Language::English);
        assert_eq!("en".parse::<Language>().unwrap(), Language::English);
        assert_eq!("English".parse::<Language>().unwrap(), Language::English);
        assert_eq!("thai".parse::<Language>().unwrap(), Language::Thai);
        assert_eq!("th".parse::<Language>().unwrap(), Language::Thai);
        assert_eq!("Thai".parse::<Language>().unwrap(), Language::Thai);
        assert_eq!("classical_chinese".parse::<Language>().unwrap(), Language::ClassicalChinese);
        assert_eq!("lzh".parse::<Language>().unwrap(), Language::ClassicalChinese);
        assert_eq!("LZH".parse::<Language>().unwrap(), Language::ClassicalChinese);
        assert_eq!("vietnamese".parse::<Language>().unwrap(), Language::Vietnamese);
        assert_eq!("vi".parse::<Language>().unwrap(), Language::Vietnamese);
        assert_eq!("VI".parse::<Language>().unwrap(), Language::Vietnamese);
        assert_eq!("cantonese".parse::<Language>().unwrap(), Language::Cantonese);
        assert_eq!("yue".parse::<Language>().unwrap(), Language::Cantonese);
        assert_eq!("YUE".parse::<Language>().unwrap(), Language::Cantonese);
        assert_eq!("lao".parse::<Language>().unwrap(), Language::Lao);
        assert_eq!("lo".parse::<Language>().unwrap(), Language::Lao);
        assert_eq!("LO".parse::<Language>().unwrap(), Language::Lao);
        assert!("french".parse::<Language>().is_err());
        assert!("".parse::<Language>().is_err());
    }

    #[test]
    fn test_parse_language_error_message() {
        // #128: the typed parse error must render the exact message the CLI
        // shows through clap (pinned end-to-end by the CLI integration test).
        let err = "french".parse::<Language>().unwrap_err();
        assert_eq!(
            err.to_string(),
            "Unsupported language: 'french'. Supported: japanese (ja), chinese (zh), korean (ko), english (en), thai (th), classical_chinese (lzh), vietnamese (vi), cantonese (yue), lao (lo)"
        );
        assert_eq!(err.input(), "french");
    }

    #[test]
    fn test_language_display() {
        assert_eq!(Language::Japanese.to_string(), "japanese");
        assert_eq!(Language::Chinese.to_string(), "chinese");
        assert_eq!(Language::Korean.to_string(), "korean");
        assert_eq!(Language::English.to_string(), "english");
        assert_eq!(Language::Thai.to_string(), "thai");
        assert_eq!(Language::ClassicalChinese.to_string(), "classical_chinese");
        assert_eq!(Language::Vietnamese.to_string(), "vietnamese");
        assert_eq!(Language::Cantonese.to_string(), "cantonese");
        assert_eq!(Language::Lao.to_string(), "lao");
    }

    #[test]
    fn test_language_default() {
        assert_eq!(Language::default(), Language::Japanese);
    }

    // --- Type-code table tests (#136) ---

    const ALL_LANGUAGES: [Language; 9] = [
        Language::Japanese,
        Language::Chinese,
        Language::Korean,
        Language::English,
        Language::Thai,
        Language::ClassicalChinese,
        Language::Vietnamese,
        Language::Cantonese,
        Language::Lao,
    ];

    #[test]
    fn test_space_type_id_is_the_whitespace_class() {
        // space_type_id (#333) names the "W" class where a language has
        // one, and a space, a tab and a no-break space fall into it;
        // languages without "W" return None.
        for lang in ALL_LANGUAGES {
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
    fn test_type_codes_unique_and_shared_prefix() {
        // The packed-key encoding relies on ids (table indices) mapping
        // one-to-one to codes, and on the shared codes sitting at fixed
        // indices so punct_latin_digit can stay language-agnostic.
        for lang in ALL_LANGUAGES {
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
        for lang in ALL_LANGUAGES {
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
        for lang in ALL_LANGUAGES {
            for c in samples {
                let id = lang.char_type_id(c) as usize;
                assert!(id < lang.type_codes().len());
                assert_eq!(lang.type_codes()[id], lang.char_type(c));
            }
        }
    }

    // --- Japanese pattern tests ---

    #[test]
    fn test_japanese_char_types() {
        let lang = Language::Japanese;
        assert_eq!(lang.char_type('三'), "M"); // Kanji number
        assert_eq!(lang.char_type('千'), "M"); // Kanji number (boundary)
        assert_eq!(lang.char_type('万'), "M"); // Kanji number (large unit)
        assert_eq!(lang.char_type('億'), "M"); // Kanji number (large unit)
        assert_eq!(lang.char_type('漢'), "H"); // Kanji
        assert_eq!(lang.char_type('々'), "H"); // Iteration mark
        assert_eq!(lang.char_type('あ'), "I"); // Hiragana
        assert_eq!(lang.char_type('ア'), "K"); // Katakana
        assert_eq!(lang.char_type('ー'), "K"); // Prolonged sound mark
        assert_eq!(lang.char_type('ｱ'), "K"); // Half-width Katakana
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('、'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('「'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('ａ'), "A"); // Full-width Latin
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('５'), "N"); // Full-width digit
        assert_eq!(lang.char_type('@'), "O"); // Other
    }

    #[test]
    fn test_japanese_kanji_range_covers_full_cjk_block() {
        // #130: the Japanese classifier previously stopped at U+9FA0 while
        // Chinese and Korean already covered the full CJK Unified
        // Ideographs block (U+4E00..=U+9FFF). Pin the full range for all
        // three languages so they can't drift apart again.
        assert_eq!(Language::Japanese.char_type('\u{9FA0}'), "H"); // old upper bound
        assert_eq!(Language::Japanese.char_type('\u{9FA1}'), "H"); // 龡, first newly-included
        assert_eq!(Language::Japanese.char_type('\u{9FFF}'), "H"); // 鿿, block end

        assert_eq!(Language::Chinese.char_type('\u{9FA1}'), "C");
        assert_eq!(Language::Korean.char_type('\u{9FA1}'), "H");
    }

    // --- Chinese pattern tests ---

    #[test]
    fn test_chinese_char_types() {
        let lang = Language::Chinese;
        assert_eq!(lang.char_type('的'), "F"); // Function word (structural particle)
        assert_eq!(lang.char_type('了'), "F"); // Function word (aspect particle)
        assert_eq!(lang.char_type('在'), "F"); // Function word (preposition)
        assert_eq!(lang.char_type('是'), "F"); // Function word (verb)
        assert_eq!(lang.char_type('中'), "C"); // CJK Unified (not a function word)
        assert_eq!(lang.char_type('国'), "C"); // CJK Unified
        assert_eq!(lang.char_type('人'), "C"); // CJK Unified
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('⺀'), "R"); // CJK Radicals Supplement (U+2E80)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // Chinese punctuation (U+3002)
        assert_eq!(lang.char_type('，'), "P"); // Full-width comma (U+FF0C)
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('@'), "O"); // Other
    }

    // --- Classical Chinese pattern tests ---

    #[test]
    fn test_classical_chinese_char_types() {
        // Classical Chinese classifies with Chinese's table (#334): every
        // character gets the same type, and the codes are the same.
        let lang = Language::ClassicalChinese;
        assert_eq!(lang.type_codes(), Language::Chinese.type_codes());
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{2365C}', '\u{2A6DF}']) {
            assert_eq!(lang.char_type_id(c), Language::Chinese.char_type_id(c), "{c:?}");
        }
        assert_eq!(lang.char_type('不'), "F"); // Modern function-word list, kept
        assert_eq!(lang.char_type('之'), "C"); // Classical particle, not in the list
        assert_eq!(lang.char_type('學'), "C"); // CJK Unified
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('⺀'), "R"); // CJK Radicals Supplement (U+2E80)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        // CJK Extension B, above the BMP: "O", as for Chinese (U+2365C
        // occurs in the UD Classical_Chinese-Kyoto train split)
        assert_eq!(lang.char_type('\u{2365C}'), "O");
    }

    // --- Cantonese pattern tests ---

    #[test]
    fn test_cantonese_char_types() {
        // Cantonese classifies with Chinese's table except "F" (#382): the
        // codes are the same, the 36 Cantonese function words are "F", the
        // Chinese function words not among them are "C", and every other
        // character gets Chinese's type.
        let lang = Language::Cantonese;
        assert_eq!(lang.type_codes(), Language::Chinese.type_codes());
        let cantonese_f: Vec<char> =
            "嘅我呢你呀佢咗㗎喺啦要會想到而囖嘞過先阿唧得喇喎咩由吖可所緊唻晒上住嘑嘛"
                .chars()
                .collect();
        assert_eq!(cantonese_f.len(), 36);
        let mut chinese_only_f = 0;
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20FEA}', '\u{2A6DF}']) {
            let chinese = Language::Chinese.char_type(c);
            let expected = if cantonese_f.contains(&c) {
                "F"
            } else if chinese == "F" {
                chinese_only_f += 1;
                "C"
            } else {
                chinese
            };
            assert_eq!(lang.char_type(c), expected, "{c:?}");
        }
        // Chinese's list has 36 characters, 7 of them in Cantonese's too
        assert_eq!(chinese_only_f, 29);
        assert_eq!(lang.char_type('嘅'), "F"); // Possessive particle
        assert_eq!(lang.char_type('咗'), "F"); // Perfective aspect particle
        assert_eq!(lang.char_type('㗎'), "F"); // Sentence particle, CJK Extension A
        assert_eq!(lang.char_type('呢'), "F"); // In both lists
        assert_eq!(lang.char_type('的'), "C"); // Chinese's list only
        assert_eq!(lang.char_type('係'), "C"); // Copula, mostly VERB in the treebank
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        // CJK Extension B, above the BMP: "O", as for Chinese (U+20FEA
        // occurs in UD Cantonese-HK)
        assert_eq!(lang.char_type('\u{20FEA}'), "O");
    }

    // --- Vietnamese pattern tests ---

    #[test]
    fn test_vietnamese_char_types() {
        // Vietnamese classifies with English's table (#333): every
        // character gets the same type, and the codes are the same. Its
        // letters with diacritics stay "O", as in English: Vietnamese
        // types for them lowered dev Word F1 by 0.25 points.
        let lang = Language::Vietnamese;
        assert_eq!(lang.type_codes(), Language::English.type_codes());
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20000}', '\u{1F600}']) {
            assert_eq!(lang.char_type_id(c), Language::English.char_type_id(c), "{c:?}");
        }
        assert_eq!(lang.char_type('V'), "U"); // ASCII uppercase
        assert_eq!(lang.char_type('a'), "A"); // ASCII lowercase
        assert_eq!(lang.char_type('ơ'), "O"); // Latin Extended-B
        assert_eq!(lang.char_type('Đ'), "O"); // Latin Extended-A
        assert_eq!(lang.char_type('ệ'), "O"); // Latin Extended Additional
        assert_eq!(lang.char_type('\u{0302}'), "O"); // Combining circumflex
        assert_eq!(lang.char_type(' '), "W"); // Space
        assert_eq!(lang.char_type(','), "P"); // Punctuation
        assert_eq!(lang.char_type('9'), "N"); // Digit
    }

    // --- Korean pattern tests ---

    #[test]
    fn test_korean_char_types() {
        let lang = Language::Korean;
        assert_eq!(lang.char_type('는'), "E"); // Particle (topic marker)
        assert_eq!(lang.char_type('은'), "E"); // Particle (topic marker)
        assert_eq!(lang.char_type('을'), "E"); // Particle (object marker)
        assert_eq!(lang.char_type('를'), "E"); // Particle (object marker)
        assert_eq!(lang.char_type('의'), "E"); // Particle (possessive)
        assert_eq!(lang.char_type('에'), "E"); // Particle (locative)
        assert_eq!(lang.char_type('가'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('나'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('하'), "SN"); // Hangul Syllable without 받침
        assert_eq!(lang.char_type('한'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('글'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('각'), "SF"); // Hangul Syllable with 받침
        assert_eq!(lang.char_type('ㄱ'), "G"); // Compatibility Jamo (consonant)
        assert_eq!(lang.char_type('ㅏ'), "G"); // Compatibility Jamo (vowel)
        assert_eq!(lang.char_type('ㅎ'), "G"); // Compatibility Jamo (last consonant)
        assert_eq!(lang.char_type('\u{1100}'), "J"); // Hangul Jamo (choseong kiyeok)
        assert_eq!(lang.char_type('\u{1161}'), "J"); // Hangul Jamo (jungseong a)
        assert_eq!(lang.char_type('漢'), "H"); // Hanja
        assert_eq!(lang.char_type('。'), "P"); // Punctuation (U+3002)
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('@'), "O"); // Other
    }

    // --- English pattern tests ---

    #[test]
    fn test_english_char_types() {
        let lang = Language::English;
        assert_eq!(lang.char_type('T'), "U"); // Uppercase
        assert_eq!(lang.char_type('Z'), "U"); // Uppercase (boundary)
        assert_eq!(lang.char_type('Ｔ'), "U"); // Full-width uppercase
        assert_eq!(lang.char_type('t'), "A"); // Lowercase
        assert_eq!(lang.char_type('ｔ'), "A"); // Full-width lowercase
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\''), "Q"); // Apostrophe (U+0027)
        assert_eq!(lang.char_type('\u{2019}'), "Q"); // Right single quotation mark
        assert_eq!(lang.char_type('.'), "P"); // Sentence-final punctuation
        assert_eq!(lang.char_type(','), "P"); // Comma
        assert_eq!(lang.char_type('-'), "P"); // Hyphen (EWT splits hyphenated compounds)
        assert_eq!(lang.char_type('"'), "P"); // ASCII double quote
        assert_eq!(lang.char_type('\u{201C}'), "P"); // Left double quotation mark
        assert_eq!(lang.char_type('\u{2018}'), "P"); // Left single quotation mark (not Q)
        assert_eq!(lang.char_type('\u{2014}'), "P"); // Em dash
        assert_eq!(lang.char_type('\u{2026}'), "P"); // Horizontal ellipsis
        assert_eq!(lang.char_type('$'), "P"); // Currency symbol
        // '@' is deliberately "P" for English (uniform ASCII punctuation),
        // unlike the other languages where it stays "O".
        assert_eq!(lang.char_type('@'), "P");
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('5'), "N"); // Digit
        assert_eq!(lang.char_type('５'), "N"); // Full-width digit
        assert_eq!(lang.char_type('字'), "O"); // CJK ideograph is Other in English
        assert_eq!(lang.char_type('é'), "O"); // Accented Latin outside ASCII
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }

    // --- Thai pattern tests ---

    #[test]
    fn test_thai_char_types() {
        let lang = Language::Thai;
        assert_eq!(lang.char_type('\u{0E01}'), "C"); // ก, first consonant
        assert_eq!(lang.char_type('\u{0E2E}'), "C"); // ฮ, last consonant
        assert_eq!(lang.char_type('\u{0E40}'), "L"); // เ, leading vowel
        assert_eq!(lang.char_type('\u{0E44}'), "L"); // ไ, last leading vowel
        assert_eq!(lang.char_type('\u{0E30}'), "F"); // ะ, following vowel
        assert_eq!(lang.char_type('\u{0E32}'), "F"); // า
        assert_eq!(lang.char_type('\u{0E33}'), "F"); // ำ
        assert_eq!(lang.char_type('\u{0E45}'), "F"); // ๅ
        assert_eq!(lang.char_type('\u{0E31}'), "M"); // mai han-akat (above vowel)
        assert_eq!(lang.char_type('\u{0E34}'), "M"); // sara i (above vowel)
        assert_eq!(lang.char_type('\u{0E3A}'), "M"); // phinthu (below)
        assert_eq!(lang.char_type('\u{0E47}'), "M"); // maitaikhu
        assert_eq!(lang.char_type('\u{0E48}'), "M"); // mai ek (tone mark)
        assert_eq!(lang.char_type('\u{0E4C}'), "M"); // thanthakhat
        assert_eq!(lang.char_type('\u{0E4E}'), "M"); // yamakkan
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{0E50}'), "N"); // Thai digit zero
        assert_eq!(lang.char_type('\u{0E59}'), "N"); // Thai digit nine
        assert_eq!(lang.char_type('5'), "N"); // ASCII digit via shared fallback
        assert_eq!(lang.char_type('\u{0E2F}'), "P"); // paiyannoi
        assert_eq!(lang.char_type('\u{0E3F}'), "P"); // baht sign
        assert_eq!(lang.char_type('\u{0E46}'), "P"); // maiyamok
        assert_eq!(lang.char_type('\u{0E4F}'), "P"); // fongman
        assert_eq!(lang.char_type('\u{0E5A}'), "P"); // angkhankhu
        assert_eq!(lang.char_type('\u{0E5B}'), "P"); // khomut
        assert_eq!(lang.char_type('.'), "P"); // ASCII punctuation
        assert_eq!(lang.char_type('"'), "P"); // ASCII double quote
        // '@' is "P" for Thai, as for English (uniform ASCII punctuation)
        assert_eq!(lang.char_type('@'), "P");
        assert_eq!(lang.char_type('\u{2010}'), "P"); // Hyphen, first of the widened range
        assert_eq!(lang.char_type('\u{201C}'), "P"); // Left double quotation mark
        assert_eq!(lang.char_type('\u{2027}'), "P"); // Hyphenation point, last of the range
        assert_eq!(lang.char_type('\u{3002}'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('A'), "A"); // Latin via shared fallback
        assert_eq!(lang.char_type('\u{0E00}'), "O"); // Unassigned, before the Thai block
        assert_eq!(lang.char_type('\u{0E5C}'), "O"); // Unassigned, after the Thai block
        assert_eq!(lang.char_type('\u{2028}'), "O"); // Line separator, after the widened range
        assert_eq!(lang.char_type('\u{5B57}'), "O"); // CJK ideograph is Other in Thai
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }

    // --- Lao pattern tests ---

    #[test]
    fn test_lao_char_types() {
        let lang = Language::Lao;
        assert_eq!(lang.type_codes(), Language::Thai.type_codes()); // Thai's codes (#388)
        assert_eq!(lang.char_type('\u{0E81}'), "C"); // ກ, first consonant
        assert_eq!(lang.char_type('\u{0E9A}'), "C"); // ບ
        assert_eq!(lang.char_type('\u{0EAE}'), "C"); // ຮ, last consonant of the range
        assert_eq!(lang.char_type('\u{0E86}'), "C"); // Pali letter (Unicode 12)
        assert_eq!(lang.char_type('\u{0EDC}'), "C"); // ໜ (ho no)
        assert_eq!(lang.char_type('\u{0EDD}'), "C"); // ໝ (ho mo)
        assert_eq!(lang.char_type('\u{0EDF}'), "C"); // Khmu letter nyo
        assert_eq!(lang.char_type('\u{0EC0}'), "L"); // ເ, leading vowel
        assert_eq!(lang.char_type('\u{0EC4}'), "L"); // ໄ, last leading vowel
        assert_eq!(lang.char_type('\u{0EB0}'), "F"); // ະ, following vowel
        assert_eq!(lang.char_type('\u{0EB2}'), "F"); // າ
        assert_eq!(lang.char_type('\u{0EB3}'), "F"); // ຳ
        assert_eq!(lang.char_type('\u{0EBD}'), "F"); // ຽ (semivowel sign nyo)
        assert_eq!(lang.char_type('\u{0EB1}'), "M"); // mai kan (above vowel)
        assert_eq!(lang.char_type('\u{0EB4}'), "M"); // sign i (above vowel)
        assert_eq!(lang.char_type('\u{0EBA}'), "M"); // Pali virama
        assert_eq!(lang.char_type('\u{0EBC}'), "M"); // semivowel sign lo (below)
        assert_eq!(lang.char_type('\u{0EC8}'), "M"); // mai ek (tone mark)
        assert_eq!(lang.char_type('\u{0ECB}'), "M"); // mai catawa (tone mark)
        assert_eq!(lang.char_type('\u{0ECD}'), "M"); // niggahita
        assert_eq!(lang.char_type('\u{0ECE}'), "M"); // yamakkan
        assert_eq!(lang.char_type(' '), "W"); // Space (U+0020)
        assert_eq!(lang.char_type('\t'), "W"); // Tab
        assert_eq!(lang.char_type('\u{00A0}'), "W"); // No-break space
        assert_eq!(lang.char_type('\u{0ED0}'), "N"); // Lao digit zero
        assert_eq!(lang.char_type('\u{0ED9}'), "N"); // Lao digit nine
        assert_eq!(lang.char_type('5'), "N"); // ASCII digit via shared fallback
        assert_eq!(lang.char_type('\u{0EAF}'), "P"); // Lao ellipsis
        assert_eq!(lang.char_type('\u{0EC6}'), "P"); // ko la (repetition)
        assert_eq!(lang.char_type('.'), "P"); // ASCII punctuation
        assert_eq!(lang.char_type('@'), "P"); // '@' is "P", as for Thai
        assert_eq!(lang.char_type('\u{2010}'), "P"); // Hyphen, first of the widened range
        assert_eq!(lang.char_type('\u{2027}'), "P"); // Hyphenation point, last of the range
        assert_eq!(lang.char_type('\u{3002}'), "P"); // CJK punctuation via shared fallback
        assert_eq!(lang.char_type('A'), "A"); // Latin via shared fallback
        // The unassigned code points of the Lao block are Other.
        for c in ['\u{0E80}', '\u{0E83}', '\u{0E85}', '\u{0E8B}', '\u{0EA4}', '\u{0EA6}'] {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        for c in ['\u{0EBE}', '\u{0EC5}', '\u{0EC7}', '\u{0ECF}', '\u{0EDA}', '\u{0EE0}'] {
            assert_eq!(lang.char_type(c), "O", "{c:?}");
        }
        assert_eq!(lang.char_type('\u{0E01}'), "O"); // Thai letter is Other in Lao
        assert_eq!(lang.char_type('\u{5B57}'), "O"); // CJK ideograph is Other in Lao
        assert_eq!(lang.char_type('\n'), "O"); // Newline is not horizontal whitespace
    }
}
