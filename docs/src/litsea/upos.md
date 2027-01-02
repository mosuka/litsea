# UPOS

The `upos` module defines the Universal POS (UPOS) tagset used for POS tagging.

## Upos

### Definition

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Upos {
    ADJ,    // Adjective
    ADP,    // Adposition
    ADV,    // Adverb
    AUX,    // Auxiliary
    CCONJ,  // Coordinating conjunction
    DET,    // Determiner
    INTJ,   // Interjection
    NOUN,   // Noun
    NUM,    // Numeral
    PART,   // Particle
    PRON,   // Pronoun
    PROPN,  // Proper noun
    PUNCT,  // Punctuation
    SCONJ,  // Subordinating conjunction
    SYM,    // Symbol
    VERB,   // Verb
    X,      // Other
}
```

Litsea supports all 17 UPOS tags from the [Universal Dependencies](https://universaldependencies.org/u/pos/) project:

| Tag | Description | Example (Japanese) |
|-----|-------------|-------------------|
| `ADJ` | Adjective | いい, 大きい |
| `ADP` | Adposition | は, が, を, に |
| `ADV` | Adverb | とても, まだ |
| `AUX` | Auxiliary | です, ます, た |
| `CCONJ` | Coordinating conjunction | と, や |
| `DET` | Determiner | この, その |
| `INTJ` | Interjection | ああ, はい |
| `NOUN` | Noun | 天気, 本 |
| `NUM` | Numeral | 一, 二, 100 |
| `PART` | Particle | ね, よ |
| `PRON` | Pronoun | これ, それ |
| `PROPN` | Proper noun | 東京, 太郎 |
| `PUNCT` | Punctuation | 。, 、 |
| `SCONJ` | Subordinating conjunction | ので, から |
| `SYM` | Symbol | %, $ |
| `VERB` | Verb | 読む, 書く |
| `X` | Other | (unclassified tokens, and every token that is whitespace alone) |

### Constant

#### `Upos::ALL`

```rust
pub const ALL: [Upos; 17]
```

Returns an array of all 17 UPOS tags.

### Trait Implementations

- `Display`: Converts to a string such as `"NOUN"`, `"VERB"`, etc.
- `FromStr`: Parses a string into `Upos`. Matching is case-sensitive (upper case only: `"noun"` is rejected). Returns a `ParseUposError` for invalid strings.

```rust
use litsea::upos::Upos;

let pos: Upos = "NOUN".parse().unwrap();
assert_eq!(pos.to_string(), "NOUN");
```

### ParseUposError

`ParseUposError` (re-exported at the crate root as `litsea::ParseUposError`) is returned when a string is not a valid UPOS tag. Its `input()` accessor returns the string that failed to parse, and the message reads `Unknown UPOS tag: '<input>'`.

### Where `Upos` Is Used

- [`Segmenter::segment_with_pos`](segmenter.md#segment_with_pos) returns `(String, Upos)` pairs.
- [`UserDictionary::add_with_pos(word, pos)`](segmenter.md#tags) registers a user word with a `Upos` tag, and `UserDictionary::pos(word)` returns the registered tag (`Option<Upos>`).
