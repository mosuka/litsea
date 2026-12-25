# Language

The `Language` enum defines language-specific behavior, including character type classification.

## Language Enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Language {
    #[default]
    Japanese,
    Chinese,
    Korean,
    English,
    Thai,
    ClassicalChinese,
    Vietnamese,
    Cantonese,
    Lao,
    French,
}
```

The enum is marked `#[non_exhaustive]` because new languages are expected to be added without a breaking change; external `match` expressions over `Language` therefore need a wildcard arm (`_ => ...`).

### Constants

- `Language::ALL` -- Every supported language, as a slice in the order of the variants. A new language is added at the end

### Traits

- `Default` -- Returns `Language::Japanese`
- `Display` -- Returns lowercase name (`"japanese"`, `"chinese"`, `"korean"`, `"english"`, `"thai"`, `"classical_chinese"`, `"vietnamese"`, `"cantonese"`, `"lao"`, `"french"`)
- `FromStr` -- Parses from the full name or the language code (case-insensitive): the ISO 639-1 code, or the ISO 639-3 code for Classical Chinese (`lzh`) and Cantonese (`yue`), which have no ISO 639-1 code

### Parsing

```rust
use litsea::language::Language;

// Full names
let ja: Language = "japanese".parse().unwrap();
let zh: Language = "chinese".parse().unwrap();
let ko: Language = "korean".parse().unwrap();
let en: Language = "english".parse().unwrap();
let th: Language = "thai".parse().unwrap();
let lzh: Language = "classical_chinese".parse().unwrap();
let vi: Language = "vietnamese".parse().unwrap();
let yue: Language = "cantonese".parse().unwrap();
let lo: Language = "lao".parse().unwrap();
let fr: Language = "french".parse().unwrap();

// Language codes (ISO 639-1; ISO 639-3 for Classical Chinese and Cantonese)
let ja: Language = "ja".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let ko: Language = "ko".parse().unwrap();
let en: Language = "en".parse().unwrap();
let th: Language = "th".parse().unwrap();
let lzh: Language = "lzh".parse().unwrap();
let vi: Language = "vi".parse().unwrap();
let yue: Language = "yue".parse().unwrap();
let lo: Language = "lo".parse().unwrap();
let fr: Language = "fr".parse().unwrap();

// Case-insensitive
let ko: Language = "KOREAN".parse().unwrap();

// Invalid
assert!("klingon".parse::<Language>().is_err());
```

### `char_type`

```rust
pub fn char_type(&self, c: char) -> &'static str
```

Classifies a character into its language-specific type code. Returns `"O"` (Other) if the character does not belong to any class.

Classification is defined by a `match` on character ranges, with no regex involved. Characters up to U+FFFF are looked up in a 64 KiB table per language, built from that `match` on the language's first lookup, and characters above U+FFFF go through the `match` directly; either way a lookup is O(1) and allocates nothing after the table is built.

```rust
use litsea::language::Language;

let lang = Language::Japanese;
assert_eq!(lang.char_type('あ'), "I");
assert_eq!(lang.char_type('漢'), "H");
assert_eq!(lang.char_type('@'), "O");
```

Internally, `char_type` is a table lookup over the numeric type id returned by a private per-language function (`japanese_char_type_id`, `chinese_char_type_id`, `korean_char_type_id`, `english_char_type_id`, `thai_char_type_id`, `cantonese_char_type_id`, which falls back to `chinese_char_type_id` outside its function-word list, `lao_char_type_id`, `latin_char_type_id`, which falls back to `english_char_type_id` outside the accented Latin letters, the guillemets and U+202F; Classical Chinese uses `chinese_char_type_id`, Vietnamese `english_char_type_id`, and French `latin_char_type_id`), so string codes and numeric ids cannot drift apart. The classes common to all languages -- `"P"` (punctuation), `"A"` (Latin), and `"N"` (digits) -- are handled by a shared helper that is checked after the language-specific classes (English, Thai, Vietnamese, Lao and French widen `"P"` to cover ASCII punctuation too, French also to the guillemets `«` and `»`, and Thai and Lao widen `"N"` to their own digits; see [English](../language-support/english.md), [Thai](../language-support/thai.md), [Vietnamese](../language-support/vietnamese.md#character-types), [Lao](../language-support/lao.md#character-types) and [French](../language-support/french.md#character-types)).

## ParseLanguageError

Parsing a `Language` from a string fails with `ParseLanguageError`, which is re-exported at the crate root (`litsea::ParseLanguageError`):

```rust
use litsea::language::{Language, ParseLanguageError};

let err: ParseLanguageError = "klingon".parse::<Language>().unwrap_err();
assert_eq!(err.input(), "klingon");
```

- `input()` -- Returns the string that failed to parse
- The error message enumerates the supported languages: `Unsupported language: 'klingon'. Supported: japanese (ja), chinese (zh), korean (ko), english (en), thai (th), classical_chinese (lzh), vietnamese (vi), cantonese (yue), lao (lo), french (fr)`
