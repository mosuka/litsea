# Character Type Classification

Each language in Litsea defines a set of **character type patterns** that classify individual characters into linguistically meaningful categories. These type codes are used as features for the AdaBoost classifier.

## How It Works

`Language::char_type(c: char) -> &'static str` classifies a character with a direct `match` expression on Unicode character ranges — no regex, no allocation. Match arms are tried top to bottom, so the **first matching arm** determines the type code. If no arm matches, the character is classified as `"O"` (Other).

Each language has its own classification function returning a numeric type id (`japanese_char_type_id`, `chinese_char_type_id`, `korean_char_type_id`, `english_char_type_id`); `char_type` is a table lookup over the returned id, so string codes and numeric ids stay consistent by construction. The classes shared by all languages — `"P"` (punctuation), `"A"` (Latin), `"N"` (digits) — live in a common `punct_latin_digit()` helper that is checked after the language-specific classes. Logic beyond plain ranges is expressed with extra code inside an arm body (e.g., Korean's codepoint test for Hangul syllable structure).

At run time, characters of the Basic Multilingual Plane (U+0000–U+FFFF) are not classified through the `match` on every call: each language has a 64 KiB table of type ids for the BMP, built from its classification function on the language's first lookup, and characters above U+FFFF go through the function directly (issue #318). The table holds what the function returns, so the type ids are the same either way.

## Japanese Character Types

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **M** | Kanji Numbers | `[一二三四五六七八九十百千万億兆]` | 一, 千, 億 |
| **H** | Kanji / CJK Ideographs | U+4E00--U+9FFF, plus 々〆ヵヶ | 漢, 字, 学 |
| **I** | Hiragana | `[ぁ-ん]` | あ, い, う |
| **K** | Katakana | `[ァ-ヴーｱ-ﾝﾞﾟ]` | ア, カ, ー |
| **P** | Punctuation | CJK Symbols (U+3000-303F, except 々 and 〆, which are H), full-width punctuation (U+FF01-FF0F, U+FF1A-FF20, U+FF3B-FF40, U+FF5B-FF65) | 。, 、, 「 |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z, Ｂ |
| **N** | Digits | `[0-9０-９]` | 0, ５ |
| **O** | Other | Fallback | @, # |

> **Note:** "M" (Kanji numbers) is checked before "H" (general Kanji), so characters like 一 and 百 are classified as numbers rather than generic ideographs.

## Chinese Character Types

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **F** | Function Words | High-frequency grammatical words | 的, 了, 在, 是 |
| **C** | CJK Unified | U+4E00--U+9FFF | 中, 国, 人 |
| **X** | CJK Extension A | U+3400--U+4DBF | Rare characters |
| **R** | CJK Radicals | U+2E80--U+2FDF | Kangxi radicals |
| **P** | Punctuation | CJK Symbols + Full-width | 。, ，, 《 |
| **B** | Bopomofo | U+3100--U+312F, U+31A0--U+31BF | Zhuyin symbols |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | `[0-9０-９]` | 0, ５ |
| **O** | Other | Fallback | @, # |

**Chinese function words** include:

- Structural particles: 的, 地, 得
- Aspect/modal particles: 了, 着, 过, 吗, 呢, 吧, 啊, 嘛
- Conjunctions: 和, 与, 或, 但, 而, 且, 及
- Prepositions: 在, 从, 到, 把, 被, 对, 向, 给
- Common grammatical verbs/adverbs: 是, 有, 不, 也, 都, 就, 要, 会, 能, 可

## Korean Character Types

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **E** | Particles/Endings | High-frequency grammatical particles | 은, 는, 을, 를, 의, 에 |
| **SN** | Hangul (no batchim) | Hangul Syllable without final consonant | 가, 나, 하 |
| **SF** | Hangul (with batchim) | Hangul Syllable with final consonant | 한, 글, 각 |
| **J** | Hangul Jamo | U+1100--U+11FF | Individual consonants/vowels |
| **G** | Compatibility Jamo | U+3130--U+318F | ㄱ, ㅏ, ㅎ |
| **H** | Hanja | U+4E00--U+9FFF | CJK Ideographs |
| **P** | Punctuation | CJK Symbols + Full-width | 。, ， |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | `[0-9０-９]` | 0, ５ |
| **O** | Other | Fallback | @, # |

### Korean Hangul Syllable Detection

Korean uses a **range arm with a codepoint test** for the SN and SF types. This leverages Unicode's systematic Hangul encoding:

- Hangul Syllables occupy U+AC00--U+D7AF
- Each syllable is encoded as: `(initial * 21 + medial) * 28 + final + 0xAC00`
- If `(codepoint - 0xAC00) % 28 == 0`, the syllable has **no final consonant** (SN)
- Otherwise, it **has a final consonant** (SF, "받침")

This distinction is important because the presence of a final consonant (받침) affects Korean word boundary patterns and particle attachment.

## English Character Types

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **U** | Uppercase Latin | `[A-ZＡ-Ｚ]` | A, Z, Ｔ |
| **W** | Whitespace | Space, tab, U+00A0 | ` `, `\t` |
| **Q** | Apostrophe | U+0027, U+2019 | `'`, `’` |
| **P** | Punctuation | ASCII (minus apostrophe) + U+2010-U+2027 (minus U+2019) + CJK/full-width | `.`, `-`, `@`, `。` |
| **A** | Lowercase Latin | `[a-zａ-ｚ]` | a, z |
| **N** | Digits | `[0-9０-９]` | 0, ５ |
| **O** | Other | Fallback | 字, é |

Unlike the other three languages, English classifies ASCII punctuation
(minus the apostrophe) as `"P"` rather than leaving it as `"O"` — a
deliberate, English-specific difference (`char_type('@')` is `"O"`
elsewhere but `"P"` for English). The apostrophe is split out into its own
type (`"Q"`) because it is the character-level marker of contractions and
possessives (`do` + `n't`, `Google` + `'s`), and uppercase gets its own
type (`"U"`) because it correlates with sentence-initial and proper-noun
boundaries. See [English](../language-support/english.md) for the full
rationale, including why the hyphen stays `"P"` rather than getting an
eighth type.

## Cross-Language Comparison

| Feature | Japanese | Chinese | Korean | English |
|---------|----------|---------|--------|---------|
| Total types | 8 | 9 | 10 | 7 |
| Unique types | M, H, I, K | F, C, X, R, B | E, SN, SF, J, G | U, W, Q |
| Shared types | P, A, N, O | P, A, N, O | P, A, N, O (H shared with JP) | P, A, N, O (P widened to all ASCII punct) |
| Matching method | Range match | Range match | Range match + codepoint test | Range match |
| WC features used | Yes | Yes | No | No |
