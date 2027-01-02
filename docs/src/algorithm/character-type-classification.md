# Character Type Classification

Each language in Litsea defines a set of **character type patterns** that classify individual characters into linguistically meaningful categories. These type codes are used as features for the AdaBoost classifier.

## How It Works

`Language::char_type(c: char) -> &'static str` classifies a character with a direct `match` expression on Unicode character ranges — no regex, no allocation. Match arms are tried top to bottom, so the **first matching arm** determines the type code. If no arm matches, a letter of another script gets the type of a Latin letter (see [Letters of Other Scripts](#letters-of-other-scripts)), and every other character is classified as `"O"` (Other).

Each language has a classification function returning a numeric type id (`japanese_char_type_id` for Japanese, for example; a language can also use another's, as Classical Chinese does with `chinese_char_type_id`); `char_type` is a table lookup over the returned id, so string codes and numeric ids stay consistent by construction. The classes shared by all languages — `"P"` (punctuation), `"A"` (Latin), `"N"` (digits) — live in a common `punct_latin_digit()` helper that is checked after the language-specific classes, and `other_script_type_id()` is checked last. Each function is in the language's file under `litsea/src/language/`, and the shared helpers in `char_class.rs` there. Logic beyond plain ranges is expressed with extra code inside an arm body (e.g., Korean's codepoint test for Hangul syllable structure).

At run time, characters of the Basic Multilingual Plane (U+0000–U+FFFF) are not classified through the `match` on every call: each language has a 64 KiB table of type ids for the BMP, built from its classification function on the language's first lookup, and characters above U+FFFF go through the function directly (issue #318). The table holds what the function returns, so the type ids are the same either way.

## Letters of Other Scripts

Every language has types for the letters of its own script and for those of ASCII. The letters of all other scripts have the types of Latin letters (issue #591):

| Characters | Languages with `"U"` | Languages without | Examples |
|------------|----------------------|-------------------|----------|
| Small letters, and the marks U+0300--U+036F on Latin, Greek and Cyrillic letters | `"A"` | `"A"` | с, δ, U+0301 |
| Capital letters | `"U"` | `"A"` | С, Δ |
| Letters of a script without capitals, and the marks on them | `"U"` | `"A"` | 字, あ, 한, ש, ا, क |

Japanese, Chinese, Korean, Thai, Classical Chinese, Cantonese, Lao and Classical Tibetan have no `"U"`. The tables below leave these letters out.

These stay `"O"`:

- letters that are used as symbols: `℃`, `Ⓐ`, `𝐀`
- the digits and numerals of other scripts: `१`, `Ⅷ`
- the characters of the language's own script that its classification does not list: rare kanji in Japanese, the points of Hebrew, the letters with diacritics in English and Vietnamese

Before, all of them were `"O"`, as `€` and `😀` are. In the training data, a character of that type is nearly always a symbol, which is a word of its own. So the models cut a word of another script into its letters: `Сергей` in a Czech sentence was six words. With the types of Latin letters, it has the shape of a name.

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
| **O** | Other | Fallback | €, é |

Unlike Japanese, Chinese and Korean, English classifies ASCII punctuation
(minus the apostrophe) as `"P"` rather than leaving it as `"O"` — a
deliberate difference that Thai, Vietnamese, Lao, French, Classical Tibetan, Spanish, Portuguese, Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Arabic, Afrikaans, Marathi and Polish share (`char_type('@')` is `"O"` for
Japanese, Chinese, Korean, Classical Chinese and Cantonese but `"P"` for English, Thai, Vietnamese, Lao, French, Classical Tibetan, Spanish, Portuguese, Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Arabic, Afrikaans, Marathi and Polish). The apostrophe is split out into its own
type (`"Q"`) because it is the character-level marker of contractions and
possessives (`do` + `n't`, `Google` + `'s`), and uppercase gets its own
type (`"U"`) because it correlates with sentence-initial and proper-noun
boundaries. See [English](../language-support/english.md) for the full
rationale, including why the hyphen stays `"P"` rather than getting an
eighth type.

## Thai Character Types

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **C** | Consonants | U+0E01-U+0E2E | ก, น, ฮ |
| **L** | Leading vowels | U+0E40-U+0E44 | เ, แ, ไ |
| **F** | Following vowels | U+0E30, U+0E32, U+0E33, U+0E45 | ะ, า, ำ |
| **M** | Combining marks | U+0E31, U+0E34-U+0E3A, U+0E47-U+0E4E | above and below vowels, tone marks |
| **W** | Whitespace | Space, tab, U+00A0 | ` `, `\t` |
| **P** | Punctuation | U+0E2F, U+0E3F, U+0E46, U+0E4F, U+0E5A, U+0E5B + ASCII + U+2010-U+2027 + CJK/full-width | ฯ, ๆ, ฿, `.`, `@` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | U+0E50-U+0E59, `[0-9０-９]` | ๕, 5 |
| **O** | Other | Fallback | €, 😀 |

The four Thai classes follow where a character can sit in a word: in the
UD Thai-TUD train split a leading vowel never ends a word, and a following
vowel or combining mark never starts one. Thai digits are `"N"`, and the
Thai signs written apart from a syllable (ฯ, ๆ, ฿, ๏, ๚, ๛) are `"P"`.
See [Thai](../language-support/thai.md) for the counts and the dev-split
comparison of alternative type sets.

## Classical Chinese Character Types

Classical Chinese uses the Chinese classification unchanged
(`chinese_char_type_id`): the same nine codes, including the modern
function characters as `"F"`, so `char_type` returns the same code for
every character in both languages. It still has a BMP table of its own,
like every language. A list of classical function characters as `"F"`
made no difference beyond the standard error on works held out of
training (issue #334); see
[Classical Chinese](../language-support/classical-chinese.md#character-types).

## Vietnamese Character Types

Vietnamese uses the English classification unchanged
(`english_char_type_id`): the same seven codes, so its letters with
diacritics (`ơ`, `ư`, `đ`, `ệ`) are `"O"`, like `é` in English, and a space
is `"W"`. It still has a BMP table of its own, like every language.
Classifying every Latin letter as `"A"` or `"U"` by its case lowered the
dev Word F1 by 0.25 points (standard error 0.11, issue #333): the syllable
features (`SY`) read whole syllables anyway. See
[Vietnamese](../language-support/vietnamese.md#character-types).

## Cantonese Character Types

Cantonese uses the Chinese classification with a function-word class of
its own (`cantonese_char_type_id`, which falls back to
`chinese_char_type_id`): the same nine codes, but `"F"` lists 36
Cantonese characters in place of Chinese's 36 Mandarin ones:

```text
嘅我呢你呀佢咗㗎喺啦要會想到而囖嘞過先阿唧得喇喎咩由吖可所緊唻晒上住嘑嘛
```

Seven of them (呢而要到可嘛得) are in Chinese's list too; Chinese's other
29 (的, 了, …) are `"C"` in Cantonese. 㗎 is in CJK Extension A, `"X"`
in Chinese, and `"F"` here. Every other character gets Chinese's code, and
the language has a BMP table of its own, like every language. The list
follows the rule of Classical Chinese: the most frequent one-character
words tagged `ADP`, `AUX`, `CCONJ`, `PART`, `PRON` or `SCONJ` at least half
the time, in the three documents of UD Cantonese-HK used for choosing the
settings (issue #382). It raised the Word F1 on documents held out of
training by 0.89 points over Chinese's list (standard error 0.30); see
[Cantonese](../language-support/cantonese.md#character-types).

## Lao Character Types

Lao (`lao_char_type_id`) uses Thai's nine codes, with each Lao letter in
the class of its Thai counterpart:

| Code | Name | Pattern / Range | Examples |
|------|------|----------------|----------|
| **C** | Consonants | U+0E81-U+0EAE (the assigned code points), U+0EDC-U+0EDF | ກ, ນ, ຮ, ໜ |
| **L** | Leading vowels | U+0EC0-U+0EC4 | ເ, ແ, ໄ |
| **F** | Following vowels | U+0EB0, U+0EB2, U+0EB3, U+0EBD | ະ, າ, ຳ, ຽ |
| **M** | Combining marks | U+0EB1, U+0EB4-U+0EBC, U+0EC8-U+0ECE | above and below vowels, tone marks |
| **W** | Whitespace | Space, tab, U+00A0 | ` `, `\t` |
| **P** | Punctuation | U+0EAF, U+0EC6 + ASCII + U+2010-U+2027 + CJK/full-width | ຯ, ໆ, `.`, `@` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | U+0ED0-U+0ED9, `[0-9０-９]` | ໕, 5 |
| **O** | Other | Fallback, including the unassigned code points of the Lao block | €, 😀 |

The Lao classes and Thai's classification, under which every Lao letter
was `"O"` then, were level for the unpruned model on the HVULao_NLP dev split,
but at 50,000 features the Lao classes were 0.47 points of Word F1
higher (standard error 0.18, issue #388); see
[Lao](../language-support/lao.md#character-types).

## French Character Types

French (`latin_char_type_id`, in `litsea/src/language/latin.rs`, for
other Latin-script languages to reuse) uses English's seven codes and
falls back to `english_char_type_id`, after classifying three groups of
characters that English leaves as `"O"`:

| Code | Characters | Examples |
|------|------------|----------|
| **A** / **U** | Accented Latin letters, U+00C0-U+024F without U+00D7 and U+00F7, and U+1E00-U+1EFF, upper case (`char::is_uppercase`) as `"U"` | é, à, ç, É, Œ |
| **P** | The guillemets U+00AB and U+00BB | `«`, `»` |
| **W** | The narrow no-break space U+202F | |

The guillemets and U+202F are what typeset French puts around quotes
and before `;` `!` `?`. On the GSD dev split rewritten with U+202F,
these classes raised the Word F1 of a model trained on GSD from 99.50%
to 99.79%, and left the split as written level (issue #437); see
[French](../language-support/french.md#character-types).

## Spanish Character Types

Spanish uses French's function and codes. The inverted marks `¿` and `¡`
are `"O"`: counting them as punctuation changed the dev Word F1 by less
than 0.02 points (issue #474); see
[Spanish](../language-support/spanish.md#character-types).

## Portuguese Character Types

Portuguese uses French's function and codes too (issue #465); see
[Portuguese](../language-support/portuguese.md#character-types).

German uses French's function and codes too (issue #439); see
[German](../language-support/german.md#character-types).

Indonesian uses French's function and codes too (issue #444); see
[Indonesian](../language-support/indonesian.md#character-types).

## Russian Character Types

Russian (`cyrillic_char_type_id`, in `litsea/src/language/cyrillic.rs` for
other languages written in Cyrillic) classifies the letters of two Unicode
blocks before falling back to French's function:

| Code | Characters | Examples |
|------|------------|----------|
| **A** / **U** | Cyrillic letters, U+0400-U+0481 and U+048A-U+052F, upper case (`char::is_uppercase`) as `"U"` | ж, ё, і, Щ, Ё |

`№` is `"O"`, and the combining stress mark U+0301 `"A"`, as in every language. With English's
function, every Cyrillic letter was `"O"` then: the Word
F1 was 0.50 points lower on social media (standard error 0.27) and 0.10 on
reviews (0.05), and level on other text, and fewer initials before a name stayed whole (issue #467). See
[Russian](../language-support/russian.md#character-types).

## Persian Character Types

Persian (`arabic_char_type_id`, in `litsea/src/language/arabic.rs` for other
languages written in the Arabic script) classifies the letters, the digits and
the marks of that script before falling back to French's function:

| Code | Characters | Examples |
|------|------------|----------|
| **A** | Letters, U+0620-U+064A (with the tatweel), U+066E-U+066F, U+0671-U+06D3, U+06D5, U+06EE-U+06EF, U+06FA-U+06FC, U+06FF, U+0750-U+077F | ک, ی, پ, ـ |
| **N** | Digits, U+0660-U+0669 and U+06F0-U+06F9 | ۵, ٥ |
| **P** | Marks, U+060C, U+061B, U+061F, U+066A-U+066D, U+06D4 | ، ؛ ؟ ٪ |

The script has no upper case, so only Latin letters are `"U"`. The
vowel signs and the other marks on letters, and the zero-width non-joiner
(U+200C), are `"O"`. Types of their own for the letters, for the marks on them
and for the non-joiner changed the dev scores by no more than their standard
error (issue #463). See [Persian](../language-support/persian.md#character-types).

## Hebrew Character Types

Hebrew (`hebrew_char_type_id`) classifies the letters and the marks of its script
before falling back to French's function:

| Code | Characters | Examples |
|------|------------|----------|
| **A** | Letters, U+05D0-U+05EA, and the Yiddish digraphs, U+05EF-U+05F2 | א, ם, ת |
| **P** | Marks, U+05BE (maqaf), U+05C0, U+05C3, U+05F3 (geresh) and U+05F4 (gershayim) | ־, ״ |

The script has no upper case, so only Latin letters are `"U"`. The vowel points and
the accents are `"O"`. A type of their own for the final forms of letters or for the
letters of the prefixes, and English's function, with which every Hebrew letter was
`"O"` then, changed the dev scores by less than two standard errors (issue #442). See
[Hebrew](../language-support/hebrew.md#character-types).

## Czech Character Types

Czech (`czech_char_type_id`) classifies the small letters with a diacritic before falling back to
French's function:

| Code | Characters | Examples |
|------|------------|----------|
| **D** | `á` `č` `ď` `é` `ě` `í` `ň` `ó` `ř` `š` `ť` `ú` `ů` `ý` `ž` | č, ů |

The capital ones are `"U"`, and the letters of other languages (`ö`) `"A"`. The models are trained
on every sentence with its diacritics and without, and the type tells the two kinds of text apart. It
raised the Tagged Word F1 on the dev split of UD Czech-CAC from 97.90% to 98.02% and that on UD
Czech-Poetry from 88.70% to 88.93%, and lowered that on news by 0.12 points (issue #430). See
[Czech](../language-support/czech.md#character-types).

## Italian Character Types

Italian uses French's function and codes too (issue #446); see
[Italian](../language-support/italian.md#character-types).

## Hindi Character Types

Hindi uses English's codes, for the classes that they have in the Latin script
(`devanagari_char_type_id`, in `litsea/src/language/devanagari.rs` for other languages written in the
Devanagari script; issue #539):

| Code | Characters |
|------|------------|
| `"A"` | The letters, the vowel signs and the other signs of the script, and the zero-width joiner and non-joiner (U+200D, U+200C) |
| `"N"` | The digits `०` to `९` |
| `"P"` | The danda `।`, the double danda `॥` and the abbreviation sign `॰` |

Every other character is classified by French's function. See
[Hindi](../language-support/hindi.md#character-types).

## Arabic Character Types

Arabic (issue #540) has the character types of [Persian](#persian-character-types), the other language
written in the Arabic script (`arabic_char_type_id`). See
[Arabic](../language-support/arabic.md#character-types).

## Afrikaans Character Types

Afrikaans (issue #422) has the character types of [French](#french-character-types). The article `ŉ`, one
character, has the type of a lowercase letter. See
[Afrikaans](../language-support/afrikaans.md#character-types).

## Marathi Character Types

Marathi (issue #455) has the character types of [Hindi](#hindi-character-types), since it is written in
the same script (`devanagari_char_type_id`). See
[Marathi](../language-support/marathi.md#character-types).

## Polish Character Types

Polish (issue #464) has the character types of [French](#french-character-types)
(`latin_char_type_id`), in which `ą`, `ł` and `ż` are lowercase letters. See
[Polish](../language-support/polish.md#character-types).

## Classical Tibetan Character Types

Classical Tibetan (`classical_tibetan_char_type_id`) has seven types:

| Code | Name | Pattern / Range | Examples |
|------|------|-----------------|----------|
| **C** | Letters and the signs on them | U+0F00, U+0F35, U+0F37, U+0F39, U+0F40--U+0F84, U+0F86--U+0FBC | consonants, subjoined letters, vowel signs |
| **T** | Tsheg | U+0F0B, U+0F0C | the mark between syllables |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **P** | Punctuation | Head marks, shads and brackets of the Tibetan block, ASCII punctuation, General Punctuation U+2010--U+2027, CJK/full-width | `།`, `༄`, `.` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | U+0F20--U+0F33, `[0-9０-９]` | ༣, 5 |
| **O** | Other | Fallback, including the other signs of the Tibetan block | astrological signs, € |

Finer classes for the letters made no difference (within 0.05 points of
Word F1 on texts held out of training, issue #416): the syllable features
([`SY`](feature-extraction.md#language-specific-features)) read the letters
themselves. See
[Classical Tibetan](../language-support/classical-tibetan.md#character-types).

## Cross-Language Comparison

| Language | Total types | Unique types | Shared types |
|----------|-------------|--------------|--------------|
| `japanese` | 8 | M, H, I, K | P, A, N, O |
| `chinese` | 9 | F, C, X, R, B | P, A, N, O |
| `korean` | 10 | E, SN, SF, J, G | P, A, N, O (H shared with JP) |
| `english` | 7 | U, W, Q | P, A, N, O (P widened to all ASCII punct) |
| `thai` | 9 | C, L, F, M (W shared with EN) | P, A, N, O (P widened as for English, plus Thai signs; N adds Thai digits) |
| `classical_chinese` | 9 | none | all nine of Chinese's |
| `vietnamese` | 7 | none | all seven of English's |
| `cantonese` | 9 | none | all nine of Chinese's (F lists Cantonese characters) |
| `lao` | 9 | none | all nine of Thai's (with Lao letters, signs and digits) |
| `french` | 7 | none | all seven of English's (A and U with accented letters, P with guillemets, W with U+202F) |
| `classical_tibetan` | 7 | T | C, W, P, A, N, O (C holds every letter and sign, W shared with EN; P adds Tibetan marks, N Tibetan digits) |
| `spanish` | 7 | none | all seven of French's |
| `portuguese` | 7 | none | all seven of French's |
| `russian` | 7 | none | all seven of French's (A and U with Cyrillic letters) |
| `german` | 7 | none | all seven of French's |
| `persian` | 7 | none | all seven of French's (A with the letters, N the digits and P the marks of the Arabic script) |
| `indonesian` | 7 | none | all seven of French's |
| `hebrew` | 7 | none | all seven of French's (A with the letters and P with the marks of the Hebrew script) |
| `turkish` | 7 | none | all seven of French's |
| `romanian` | 7 | none | all seven of French's |
| `dutch` | 7 | none | all seven of French's |
| `czech` | 8 | D | all seven of French's (A without the letters of D) |
| `italian` | 7 | -- | all seven of French's |
| `hindi` | 7 | -- | all seven of French's, with the characters of the Devanagari script |
| `arabic` | 7 | -- | all seven of French's, with the characters of the Arabic script |
| `afrikaans` | 7 | -- | all seven of French's |
| `marathi` | 7 | -- | all seven of Hindi's |
| `polish` | 7 | -- | all seven of French's |

For how each language matches its characters and which feature templates it uses, see [How Languages Differ](../language-support/overview.md#how-languages-differ).
