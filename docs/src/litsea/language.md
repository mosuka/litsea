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
    // ... one variant for each supported language
}
```

[Supported Languages](../language-support/overview.md#supported-languages) lists the variants, with the names and the codes that `FromStr` accepts.

The enum is marked `#[non_exhaustive]` because new languages are expected to be added without a breaking change; external `match` expressions over `Language` therefore need a wildcard arm (`_ => ...`).

### Constants

- `Language::ALL` -- Every supported language, as a slice in the order of the variants. A new language is added at the end

### Traits

- `Default` -- Returns `Language::Japanese`
- `Display` -- Returns lowercase name (`"japanese"`, `"classical_chinese"`)
- `FromStr` -- Parses from the full name or the language code (case-insensitive): the ISO 639-1 code, or the ISO 639-3 code for Classical Chinese (`lzh`) and Cantonese (`yue`), which have no ISO 639-1 code

### Parsing

```rust
use litsea::language::Language;

// Full names
let ja: Language = "japanese".parse().unwrap();
let zh: Language = "chinese".parse().unwrap();
let lzh: Language = "classical_chinese".parse().unwrap();
// Language codes (ISO 639-1; ISO 639-3 for Classical Chinese and Cantonese)
let ja: Language = "ja".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let lzh: Language = "lzh".parse().unwrap();
let yue: Language = "yue".parse().unwrap();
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

Internally, `char_type` is a table lookup over the numeric type id returned by a private per-language function (`japanese_char_type_id` for Japanese, for example; a language can also use another's, as Classical Chinese does with `chinese_char_type_id`), so string codes and numeric ids cannot drift apart. The classes common to all languages -- `"P"` (punctuation), `"A"` (Latin), and `"N"` (digits) -- are handled by a shared helper that is checked after the language-specific classes (some languages widen them: English, for example, widens `"P"` to cover ASCII punctuation too, and Thai widens `"N"` to its own digits; see [Character Type Classification](../algorithm/character-type-classification.md)).

## ParseLanguageError

Parsing a `Language` from a string fails with `ParseLanguageError`, which is re-exported at the crate root (`litsea::ParseLanguageError`):

```rust
use litsea::language::{Language, ParseLanguageError};

let err: ParseLanguageError = "klingon".parse::<Language>().unwrap_err();
assert_eq!(err.input(), "klingon");
```

- `input()` -- Returns the string that failed to parse
- The error message enumerates the supported languages: `Unsupported language: 'klingon'. Supported: japanese (ja), chinese (zh), ...`
