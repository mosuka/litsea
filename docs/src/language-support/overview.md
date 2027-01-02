# Language Support Overview

Litsea supports word segmentation and POS tagging for the languages below through a unified framework based on the `Language` enum. This page is the reference for what is supported: the other pages and the READMEs name a few languages and link here.

## Supported Languages

| Language | Enum Variant | CLI Values | Feature Templates | Word F1 (held-out) |
|----------|-------------|------------|-------------------|--------------------|
| Japanese | `Language::Japanese` | `japanese`, `ja` | 46 | 97.18% |
| Chinese | `Language::Chinese` | `chinese`, `zh` | 42 | 90.94% (Traditional) / 91.05% (Simplified) |
| Korean | `Language::Korean` | `korean`, `ko` | 38 | 99.91% |
| English | `Language::English` | `english`, `en` | 42 | 98.52% |
| Thai | `Language::Thai` | `thai`, `th` | 45 | 88.63% |
| Classical Chinese | `Language::ClassicalChinese` | `classical_chinese`, `lzh` | 38 | 98.32% (95.19% on works held out of training) |
| Vietnamese | `Language::Vietnamese` | `vietnamese`, `vi` | 41 | 91.05% |
| Cantonese | `Language::Cantonese` | `cantonese`, `yue` | 42 | 86.32% on documents held out of training (85.07% on a document held out of every choice) |
| Lao | `Language::Lao` | `lao`, `lo` | 45 | 85.94% (HVULao_NLP) |
| French | `Language::French` | `french`, `fr` | 42 | 99.79% (GSD); 99.62% (ParisStories), 99.62% (Rhapsodie) |
| Classical Tibetan | `Language::ClassicalTibetan` | `classical_tibetan`, `xct` | 49 | 91.47% on parts of the texts held out of training |
| Spanish | `Language::Spanish` | `spanish`, `es` | 42 | 99.81% (GSD); 99.94% (AnCora) |
| Portuguese | `Language::Portuguese` | `portuguese`, `pt` | 42 | 99.81% (Alienista); 99.93% (Porttinari) |
| Russian | `Language::Russian` | `russian`, `ru` | 42 | 99.25% (GSD); 99.22% (Taiga) |
| German | `Language::German` | `german`, `de` | 42 | 99.84% (PUD, Wikipedia); 99.90% (GSD) |
| Persian | `Language::Persian` | `persian`, `fa` | 43 | 99.76% |
| Indonesian | `Language::Indonesian` | `indonesian`, `id` | 43 | 99.61% (PUD, Wikipedia); 99.53% (GSD), 99.38% (CSUI) |
| Hebrew | `Language::Hebrew` | `hebrew`, `he` | 45 | 96.47% (IAHLTwiki); 96.83% (IAHLTknesset) |
| Turkish | `Language::Turkish` | `turkish`, `tr` | 44 | 99.43% (PUD, Wikipedia); 99.27% (BOUN) |
| Romanian | `Language::Romanian` | `romanian`, `ro` | 42 | 99.72% (RRT); 99.93% (SiMoNERo) |
| Dutch | `Language::Dutch` | `dutch`, `nl` | 42 | 99.95% (LassySmall); 99.92% (Alpino) |
| Czech | `Language::Czech` | `czech`, `cs` | 38 | 99.83% (PUD, Wikipedia); 100.00% (CAC) |
| Italian | `Language::Italian` | `italian`, `it` | 43 | 99.86% (PUD, Wikipedia); 99.48% (TWITTIRO) |
| Hindi | `Language::Hindi` | `hindi`, `hi` | 38 | 100.00% (PUD, Wikipedia) |
| Arabic | `Language::Arabic` | `arabic`, `ar` | 45 | 99.47% (PUD, Wikipedia) |
| Afrikaans | `Language::Afrikaans` | `afrikaans`, `af` | 42 | 99.92% (AfriBooms) |
| Marathi | `Language::Marathi` | `marathi`, `mr` | 38 | 100.00% (UFAL) |
| Polish | `Language::Polish` | `polish`, `pl` | 43 | 99.87% (PUD, Wikipedia); 99.90% (NKJP1M-SGJP) |

"Feature Templates" is the number of feature templates the language can use (the `templates` of its settings under `litsea/src/language/`), not the number of features in a model. A model trained tag-free uses 16 fewer, since it leaves out the templates that read previous boundary decisions; [How Languages Differ](#how-languages-differ) lists which bundled models are.

The Classical Chinese test split shares its works with the train split, so its score is higher than what the model gets on other text; the figure in parentheses is the mean over the train split's 8 works, each held out of training in turn (see [Classical Chinese](classical-chinese.md#how-the-settings-were-chosen)).

The Vietnamese models are trained on the train and dev splits of UD Vietnamese-VTB, so its test split is their only held-out data (see [Vietnamese](vietnamese.md#training-on-train-and-dev)).

UD Cantonese-HK has only a test split, and the bundled Cantonese models are trained on all of it, so the Cantonese figure comes from models trained the same way on part of it: pooled over three of its four documents, each held out of training in turn, and in parentheses on the fourth, held out of every choice (see [Cantonese](cantonese.md#how-the-settings-were-chosen)).

The Lao models are trained on HVULao_NLP, a segmented and tagged dataset rather than a UD treebank, and scored on its test split, whose segmentation is less consistent than that of the UD treebanks (see [Lao](lao.md#pre-trained-models)).

The French models are trained on three UD treebanks, one written (GSD) and two spoken (ParisStories and Rhapsodie), and scored on each test split (see [French](french.md#pre-trained-models)).

The Spanish models are trained on two UD treebanks and scored on the test split of each; those of two more, which they are not trained on, are in [Spanish](spanish.md#pre-trained-models).

The Portuguese models are trained on six UD treebanks, nearly all of them Brazilian; their scores on the test split of each, and on treebanks they are not trained on, are in [Portuguese](portuguese.md#pre-trained-models).

The Russian models are trained on two UD treebanks, mostly on books; their scores per kind of text, and on treebanks they are not trained on, are in [Russian](russian.md#pre-trained-models).

The German models are trained on the reviews and the web text of UD German-GSD, whose text is not that of its source and is mended first; the figure on GSD is on its test split, mended the same way (see [German](german.md#the-text-of-the-treebank)).

The Persian models are trained and scored on UD Persian-PerDT. Its test split is not in the repository; [Persian](persian.md#pre-trained-models) has the commands that rebuild it.

The Indonesian models are trained on two UD treebanks and the news of a third, and the text of the largest, UD Indonesian-GSD, is not that of its source and is mended first; the figure on GSD is on its test split, mended the same way (see [Indonesian](indonesian.md#the-text-of-the-treebanks)).

The Hebrew models are trained on two UD treebanks, one of Wikipedia text (IAHLTwiki) and one of the records of the Israeli parliament (IAHLTknesset), and scored on the test split of each. More than a third of the strings between two spaces are two words or more, so spaces alone do not give the words (see [Hebrew](hebrew.md#words-that-are-written-together)).

The Turkish models are trained on three UD treebanks and the news of a fourth. The treebanks do not cut words in one way, so `litsea corpus convert -l turkish` does this first, for the sentences they are scored on as well (see [Turkish](turkish.md#one-way-to-cut)).

The Romanian models are trained on two UD treebanks, one of mixed text (RRT, without three of its sources) and one of medical text (SiMoNERo), and scored on the test split of each. `litsea corpus convert -l romanian` cuts their words in one way first. Each training sentence is there a second time without its diacritics, as Romanian is often typed (see [Romanian](romanian.md#text-without-diacritics)).

The Dutch models are trained on two UD treebanks, one of Wikipedia text (LassySmall) and one mostly of newspapers and questions (Alpino, without 60 sentences), and scored on the test split of each. The test split of Alpino is not in the repository; [Dutch](dutch.md#pre-trained-models) has the commands that rebuild it.

The Czech models are trained on a treebank of texts from the 1970s and 1980s (CAC), which has a mark in place of every number, and on the news of another (PUD). Numbers, units and abbreviations are put into the sentences first, and each sentence is there a second time without its diacritics. They are scored on the Wikipedia half of PUD, and on the sentences of the test split of CAC that have all their numbers (see [Czech](czech.md#numbers-that-the-treebank-lacks)).

The Italian models are trained on four small UD treebanks: tweets (TWITTIRO), essays of students (MarkIT), speeches in the Senate (ParlaMint) and the news of PUD. The large treebanks of Italian allow no commercial use. `litsea corpus convert -l italian` makes the four alike first, and sentences are added for abbreviations, verbs with pronouns and other forms that they lack. The models are scored on the Wikipedia half of PUD and on the test splits of the other three (see [Italian](italian.md#pre-trained-models)).

The Hindi models are trained on the news of PUD, 500 sentences, and on 11,000 lines of the Hindi Wikipedia that a language model tagged, which are in the repository. No other tagged text of Hindi that was found allows any use. They are scored on the Wikipedia half of PUD (see [Hindi](hindi.md#tagged-text-of-the-wikipedia)).

The Arabic models are trained in the same way, on the news of PUD, on 11,000 lines of the Arabic Wikipedia and on 5,000 sentences of Tatoeba, which a language model cut and tagged. They are scored on the Wikipedia half of PUD (see [Arabic](arabic.md#tagged-text)).

The Afrikaans models are trained on UD Afrikaans-AfriBooms, 1,315 sentences of documents of the government, and on 11,000 lines of the Afrikaans Wikipedia and 4,781 sentences of Tatoeba, which rules cut and a language model tagged (see [Afrikaans](afrikaans.md#tagged-text)).

The Marathi models are trained on UD Marathi-CMUPAN and UD Marathi-UFAL, and on 21,000 lines of the Marathi Wikipedia and 5,000 sentences of Tatoeba, which rules cut and a language model tagged (see [Marathi](marathi.md#tagged-text)).

The Polish models are trained on NKJP1M-SGJP, the part of the National Corpus of Polish that was tagged by hand, rather than on a UD treebank. The large UD treebank of Polish allows no commercial use. Rules give its words the tags of UD, and each paragraph with a diacritic is there a second time without them. The models are scored on the Wikipedia half of PUD and on texts of the corpus held out of training (see [Polish](polish.md#tags)).

The Classical Tibetan models are trained on the whole of a corpus of four texts, so the figure comes from models trained the same way on part of it: each group of texts (three groups, two of the texts having one author) is scored by a model trained on the others, on the last fifth of its pages (see [Classical Tibetan](classical-tibetan.md#pre-trained-models)). The models are for Classical, not modern, Tibetan.

## The Language Enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Language {
    #[default]
    Japanese,
    Chinese,
    // ... the variants of the table above
}
```

- **Default** is `Japanese`
- Marked `#[non_exhaustive]` -- new languages can be added without a breaking change, so external `match` expressions need a wildcard arm
- Implements `FromStr` -- parses from the full name or the language code (case-insensitive): the ISO 639-1 code, or the ISO 639-3 code for Classical Chinese (`lzh`), Cantonese (`yue`) and Classical Tibetan (`xct`), which have no ISO 639-1 code
- Implements `Display` -- outputs the lowercase full name

### Parsing Examples

```rust
use litsea::language::Language;

let ja: Language = "japanese".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let ko: Language = "Korean".parse().unwrap();   // case-insensitive
let lzh: Language = "lzh".parse().unwrap();     // Classical Chinese
let yue: Language = "yue".parse().unwrap();     // Cantonese
let err = "klingon".parse::<Language>();         // Err(...)
```

## How Languages Differ

Each language defines its own **character type patterns** that classify characters into type codes. These type codes are used as features for the AdaBoost classifier.

| Language | Character types | Matching method |
|----------|-----------------|-----------------|
| `japanese` | 8 (M, H, I, K, P, A, N, O) | `match` on char ranges |
| `chinese` | 9 (F, C, X, R, P, B, A, N, O) | `match` on char ranges |
| `korean` | 10 (E, SN, SF, J, G, H, P, A, N, O) | `match` on char ranges + codepoint test |
| `english` | 7 (U, W, Q, P, A, N, O) | `match` on char ranges |
| `thai` | 9 (C, L, F, M, W, P, A, N, O) | `match` on char ranges |
| `classical_chinese` | 9 (Chinese's) | Chinese's function |
| `vietnamese` | 7 (English's) | English's function |
| `cantonese` | 9 (Chinese's, with its own `F`) | `match` on its `F` list, then Chinese's function |
| `lao` | 9 (Thai's, with Lao letters) | `match` on char ranges |
| `french` | 7 (English's, with accented letters, guillemets and U+202F) | `match` on its letters, guillemets and U+202F, then English's function |
| `classical_tibetan` | 7 (C, T, W, P, A, N, O) | `match` on char ranges |
| `spanish` | 7 (French's) | French's function |
| `portuguese` | 7 (French's) | French's function |
| `russian` | 7 (French's, with Cyrillic letters) | `match` on the Cyrillic letters, then French's function |
| `german` | 7 (French's) | French's function |
| `persian` | 7 (French's, with the letters, digits and marks of the Arabic script) | `match` on those, then French's function |
| `indonesian` | 7 (French's) | French's function |
| `hebrew` | 7 (French's, with the letters and marks of the Hebrew script) | `match` on those, then French's function |
| `turkish` | 7 (French's) | French's function |
| `romanian` | 7 (French's) | French's function |
| `dutch` | 7 (French's) | French's function |
| `czech` | 8 (French's, and `D` for small letters with a diacritic) | `match` on those letters, then French's function |
| `italian` | 7 (French's) | French's function |
| `hindi` | 7 (French's, with the Devanagari script) | `devanagari_char_type_id`, the letters, digits and marks of the script in the classes of the Latin ones |
| `arabic` | 7 (French's, with the Arabic script) | `arabic_char_type_id`, as for Persian |
| `afrikaans` | 7 (French's) | `latin_char_type_id`, as for French |
| `marathi` | 7 (Hindi's) | `devanagari_char_type_id`, as for Hindi |
| `polish` | 7 (French's) | `latin_char_type_id`, as for French |

The languages also differ in the feature templates they use, in how they apply a user dictionary, and in how their bundled models are trained:

| Language | `WC` | `TW` | `QW` | `SY` | `WD` | `KW` | User words at unit boundaries | A space is always a word | No cut before a capital inside a word | Tag-free `<language>.model` |
|---|---|---|---|---|---|---|---|---|---|---|
| `japanese` | Yes | Yes | No | No | No | No | No | Yes | Yes | No |
| `chinese` | Yes | No | No | No | No | No | No | Yes | Yes | No |
| `korean` | No | No | No | No | No | No | Yes | No | Yes | Yes |
| `english` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `thai` | No | Yes | Yes | No | No | No | No | Yes | Yes | No |
| `classical_chinese` | No | No | No | No | No | No | No | Yes | Yes | Yes |
| `vietnamese` | No | No | No | Yes | No | No | Yes | No | Yes | Yes |
| `cantonese` | Yes | No | No | No | No | No | No | Yes | Yes | Yes |
| `lao` | No | Yes | Yes | No | No | No | No | No | Yes | Yes |
| `french` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `classical_tibetan` | No | Yes | No | Yes | No | No | No | Yes | Yes | Yes |
| `spanish` | No | Yes | No | No | No | No | Yes | No | No | Yes |
| `portuguese` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `russian` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `german` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `persian` | No | Yes | No | No | Yes | No | Yes | No | Yes | Yes |
| `indonesian` | No | Yes | No | No | Yes | No | Yes | No | No | Yes |
| `hebrew` | No | Yes | No | No | Yes | Yes | Yes | No | Yes | Yes |
| `turkish` | No | Yes | No | No | No | Yes | Yes | No | Yes | Yes |
| `romanian` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `dutch` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `czech` | No | No | No | No | No | No | Yes | No | Yes | Yes |
| `italian` | No | Yes | No | No | Yes | No | Yes | No | No | Yes |
| `hindi` | No | No | No | No | No | No | Yes | No | Yes | Yes |
| `arabic` | No | Yes | No | No | Yes | Yes | Yes | No | Yes | Yes |
| `afrikaans` | No | Yes | No | No | No | No | Yes | No | Yes | Yes |
| `marathi` | No | No | No | No | No | No | Yes | No | Yes | Yes |
| `polish` | No | Yes | No | No | Yes | No | Yes | No | Yes | No |

- **`WC`, `TW`, `QW`, `SY`, `WD`, `KW`**: the groups of feature templates that the language adds to the 38 base templates: 4, 4, 3, 3, 1 and 2 templates, and 7 for the `SY` of Classical Tibetan (see [Feature Extraction](../algorithm/feature-extraction.md))
- **User words at unit boundaries**: a registered word applies only where it starts and ends at the edge of a run of letters, digits, combining marks and zero-width joiners and non-joiners (issue #357); in Hebrew, Turkish and Arabic, its words also help the model to cut the words written together with them (see [Hebrew](hebrew.md#user-dictionary), [Turkish](turkish.md#user-dictionary) and [Arabic](arabic.md#user-dictionary)). In the other languages it applies wherever its characters occur (see [User Dictionary](../litsea/segmenter.md#user-dictionary))
- **A space is always a word**: the segmenter puts a boundary on both sides of every space, whatever the model says (see [Spaces in Languages Written without Them](#spaces-in-languages-written-without-them)). In the other languages, the model decides
- **Tag-free `<language>.model`**: the bundled segmentation model is trained with `--tag-free`, without the 16 templates that read previous boundary decisions (see [Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models)). The `<language>_pos.model` of every language has them

### Why Korean, English and Thai Have No WC Features

Korean Hangul syllables are classified into only two types: **SN** (without 받침/final consonant) and **SF** (with 받침). This binary distinction means WC features (word + character-type combinations) would produce redundant information with little discriminative power. Excluding them reduces noise and keeps the model compact.

English shares the same conclusion for a related reason: the dominant
boundary signal is whitespace, and a dev-split comparison measured the
38-template (no WC) tag-free model at 98.68% Word F1 versus 98.65% with
the 38 plus `WC1`--`WC4` — WC features measured *worse*, not just unhelpful. See
[English](english.md#no-wc-features) for the full comparison.

For Thai, `WC` made no difference beyond the standard error on the UD
Thai-TUD dev split (82.76% Word F1 without it, 82.61% with it), so the
model without them, which reads fewer features, was kept. See
[Thai](thai.md#no-wc-features).

### Which Languages Have TW Features

The `TW` character trigrams (issue #336) were tried in every language of the time on
the UD r2.18 dev splits, with the same epoch and pruning grids with and
without them. They raised the best Word F1 by more than one standard
error for Japanese (96.56% to 96.82%), English (98.68% to 98.86%) and Thai
(82.76% to 87.52%), and did not help Chinese (90.19% to 90.05%) or Korean
(99.88% to 99.87%). Lao, added later, uses them as Thai does (see
[Why Lao Uses Thai's Templates](#why-lao-uses-thais-templates)), and so
do French (see [Why French Sorts Characters Differently](#why-french-sorts-characters-differently)), Spanish, Portuguese, Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Italian, Arabic, Afrikaans and Polish, but not Czech (issue #430; see [Czech](czech.md#segmentation)) nor Hindi (issue #539; see [Hindi](hindi.md#segmentation)) nor Marathi (issue #455; see [Marathi](marathi.md#segmentation)). For
Classical Tibetan they raised the Word F1 by 0.35 points on top of `SY`
(standard error 0.04). See [Feature
Extraction](../algorithm/feature-extraction.md#language-specific-features).

### Why Only Thai and Lao Have QW Features

The `QW` character 4-grams (issue #343) were tried the same way, on top
of each language's other templates. They raised the best dev Word F1 by
more than one standard error for Thai (87.54% to 88.44%) and English
(98.86% to 98.95%), and did not help Japanese (96.82% to 96.71%), Chinese
(90.25% to 90.09%) or Korean (99.88% to 99.87%). On the test split, the
Thai model retrained with them rose from 88.40% to 89.05% Word F1, but
the English one only from 98.59% to 98.60%, for 14% more segmentation
instructions and twice the file size, so English does not use them. See
[Thai](thai.md#character-4-grams).

### Why Classical Chinese Uses Only the Base Templates

Classical Chinese (issue #334) shares Chinese's character types but not
its templates. Its settings were chosen on works held out of training
rather than on the dev split, because Kyoto's dev split mostly holds
works the train split also has. There, none of `WC`, `TW` and `QW`, and
not the tag features either, raised the Word F1 of the tag-free base
templates (95.21%) by more than one standard error. See
[Classical Chinese](classical-chinese.md#feature-templates).

### Why Vietnamese and Classical Tibetan Have SY Features

Vietnamese (issue #333) puts a space between syllables, and segmenting it
is mostly deciding which spaces are word boundaries. A character template
sees at most three characters on each side of a gap, which can cover a
syllable only in part, so Vietnamese adds the `SY` templates, which read
the whole syllables on both sides of a space. They raised the dev Word F1
by 2.74 points (standard error 0.18). On top of them, `TW` lowered it by
0.44 points (standard error 0.13), and `QW` and `WC` made no difference
beyond one standard error with the final `SY` settings, so Vietnamese uses
none of the three.
See [Vietnamese](vietnamese.md#how-the-settings-were-chosen).

Classical Tibetan (issue #416) separates syllables too, with a mark, the
tsheg (`་`), and does not mark words at all. The mark takes one of the
three characters before the gap. There the `SY` templates fire at the gap
after a tsheg, and four more of them (`SY4` to `SY7`) read the second
syllable on each side. Of the best settings tried, those without `SY`
scored 90.03% Word F1 on texts held out of training, those with `SY1` to
`SY3` 91.61% and those with all seven 93.01%. See [Classical
Tibetan](classical-tibetan.md#syllable-features).

The other languages do not mark the ends of syllables and were not tried
with `SY`.

### Why Persian, Indonesian, Hebrew, Italian, Arabic and Polish Have a WD Feature

Persian (issue #463) is written with spaces between words, but some words are
attached to the one before them: `کتابش` (his book) is `کتاب` and `ش`, while the
`ش` of `دانش` (knowledge) is part of the word. The other templates read three
characters to each side of a gap, which do not tell the two apart. `WD1` reads
the whole string between two spaces or marks, and the place of the gap in it. On
the UD Persian-PerDT dev split it raised the F1 of the boundaries without a space
from 87.3% to 89.6% on top of `TW`, and the Word F1 from 99.47% to 99.58%. In
Wikipedia text, most of the frequent words that the model without it cut in the
wrong place stay whole. See
[Persian](persian.md#words-that-meet-without-a-space).

Indonesian (issue #444) attaches pronouns and particles in the same way:
`rumahku` (my house) is `rumah` and `ku`, while `buku` (book) is one word. On
held-out sentences, `WD1` raised the F1 of the boundaries without a space from
90.5% to 92.6% on UD Indonesian-GSD and from 91.5% to 92.6% on the news of UD
Indonesian-PUD. See
[Indonesian](indonesian.md#words-that-meet-without-a-space).

Italian (issue #446) attaches pronouns to the infinitive, the gerund and the imperative: `farlo` (do
it) is `far` and `lo`, while `parlo` (I speak) is one word. In paragraphs of the Italian Wikipedia,
`WD1` on top of `TW` lowered the number of whole words that are cut from 175 to 97 in a
million, and raised the share of the pronouns that are cut off from 91.7% to 94.9%. See
[Italian](italian.md#segmentation).

Polish (issue #464) writes the ending of a verb together with it: `wiedziałem` (I knew) is `wiedział` and `em`,
while `oddziałem` (by a department) is one word. In 1.7 million words of the Polish Wikipedia, `WD1` on top
of `TW` lowered the number of whole words that are cut from 761 to 474, and from 872 to 313 with sentences
added for such words. See [Polish](polish.md#verbs-with-an-ending-and-words-that-look-like-one).

Hebrew (issue #442) and Arabic (issue #540) use it together with `KW1` and `KW2` (see the next section).
The languages other than these six were not tried with it, but for Turkish, where it gained
much less than `KW1` and `KW2` (issue #476), and Romanian (issue #466), Dutch (issue
\#432) and Czech (issue #430), where it gained nothing.

### Why Hebrew, Turkish and Arabic Have KW Features

Hebrew (issue #442) writes the article, many prepositions and the conjunction "and"
together with the next word: `ובבית` (and in a house) is `ו`, `ב` and `בית`. In the
training data, 42,048 of the 108,548 strings between two spaces or marks are two words
or more. Whether a first letter is a word depends on whether the rest is one: `לעיר` (to
a city) is `ל` and `עיר`, and `לשון` (language) is one word. `KW1` and `KW2` look the
parts of the string up in the words of the training data, which the model carries. On
the dev splits, they raised the Word F1 from 95.19% to 96.98% on UD Hebrew-IAHLTwiki
and from 95.91% to 96.74% on UD Hebrew-IAHLTknesset, on top of `TW` and `WD1`. See
[Hebrew](hebrew.md#known-words).

Turkish (issue #476) writes the forms of "to be" together with the noun or adjective
before them: `güzeldi` (was beautiful) is `güzel` and `di`, while `geldi` (came) is one
word. In the training data, 8,761 of 161,758 such strings are two words or more. On
held-out sentences, `KW1` and `KW2` raised the share of the boundaries between two letters
that the model finds from 81% to 85% on UD Turkish-BOUN, from 85% to 90% on the news of UD
Turkish-PUD, and from 72% to 78% on UD Turkish-Kenet. See [Turkish](turkish.md#known-words).

Arabic (issue #540) writes "and", some prepositions and the pronouns together with a word: `وبكتابه` (and
with his book) is `و`, `ب`, `كتاب` and `ه`. On held-out news of UD Arabic-PUD, the Word F1 of the POS model
was 98.59% with `TW`, 98.76% with `WD1` as well, and 99.08% with `KW1` and `KW2` too. See
[Arabic](arabic.md#segmentation).

Romanian (issue #466), Dutch (issue #432) and Czech (issue #430) were tried with them, and gained at most 0.01
points of Word F1. With them, Italian models (issue #446) cut 2,277 whole words in a million, in
place of 97. Hindi (issue #539) was tried with them too, and does not need them (see
[Hindi](hindi.md#segmentation)). No other language was tried with them.

### Why Cantonese Has Its Own Function Words

Cantonese (issue #382) uses Chinese's character types and templates, but
its function-word class `F` lists 36 Cantonese characters (嘅, 咗, 喺, …)
in place of Chinese's 36 Mandarin ones. UD Cantonese-HK has only a test
split, so its settings were chosen by leave-one-document-out over three of
its four documents. On the Cantonese data alone, the Cantonese list raised
the held-out Word F1 by 0.89 points over Chinese's (standard error 0.30),
and dropping `WC` lowered it by 0.79 (standard error 0.29). With UD
Chinese-GSD in the training data, as for the bundled models, `TW` and `QW`
each lowered it by 0.32 points. See
[Cantonese](cantonese.md#character-types).

### Why Lao Uses Thai's Templates

Lao (issue #388) is written like Thai, without spaces between most words
and with spaces between phrases, so it has Thai's character types, with
the Lao letters in the classes of their Thai counterparts, and was tried
with each template group on a dev split of HVULao_NLP. Without any of
them the Word F1 was 8.47 points below the model with `TW` alone
(standard error 0.32), `QW` on top of `TW` raised it by 0.85 points
(standard error 0.16), and `WC` on top of both was within one standard
error. Like `vietnamese.model`, `lao.model` is tag-free and decides the
two gaps around a space together. See [Lao](lao.md#feature-templates).

### Why French Sorts Characters Differently

French (issue #437) is written like English, with spaces between words,
and uses English's type codes and templates, but English's types put
accented letters, the guillemets `«` `»` and the narrow no-break space
U+202F in `O`. Typeset French has all three, while the training
treebanks have none of the punctuation and spaces of typeset text. With
the accented letters as letters, the guillemets as punctuation and U+202F
as a space, and half the training sentences rewritten in a typeset style,
the Word F1 on typeset text matches that on the text as written. On top
of the base templates, `TW` raised the dev Word F1 by 0.04 points
(standard error 0.02), and `QW` and `WC` did not help. See
[French](french.md#character-types). Spanish (issue #474) and Portuguese
(issue #465) share the types and the templates; see
[Spanish](spanish.md#character-types) and
[Portuguese](portuguese.md#character-types). Russian (issue #467) has them
too, with the Cyrillic letters in the classes of the Latin ones, which
English's types put in `O`; see [Russian](russian.md#character-types). German
(issue #439) uses French's types as they are, which gave the same scores as
English's; see [German](german.md#character-types). Persian (issue #463) has them
with the letters, digits and marks of the Arabic script in the classes of the
Latin ones; see [Persian](persian.md#character-types). Indonesian (issue #444)
uses French's types as they are; see
[Indonesian](indonesian.md#character-types). Hebrew (issue #442) has them with the
letters and the marks of the Hebrew script in the classes of the Latin ones; see
[Hebrew](hebrew.md#character-types). Turkish (issue #476), Romanian (issue #466) and
Dutch (issue #432) use French's types as they are; see [Turkish](turkish.md#character-types),
[Romanian](romanian.md#character-types) and [Dutch](dutch.md#character-types). Czech (issue
\#430) has them with one more type, `D`, for small letters with a diacritic; see
[Czech](czech.md#character-types). Italian (issue #446) uses French's types as they are; see
[Italian](italian.md#character-types). So does Polish (issue #464); see
[Polish](polish.md#character-types).
Hindi (issue #539) has them with the letters, signs and digits of the Devanagari script in the
classes of the Latin ones; see [Hindi](hindi.md#character-types).
Marathi (issue #455) has the same types, since it is written in the same script; see
[Marathi](marathi.md#character-types).
Arabic (issue #540) has those of Persian, the other language written in the Arabic script; see
[Arabic](arabic.md#character-types).

### Words of Other Scripts

In every language, letters of another script that stand next to each other are one word
(issue #591): `Сергей` in a Japanese sentence, `서울` in a Czech one. This holds for the
languages written without spaces too, where two such words next to each other are one
token. The models that tag the words give them a tag of a word, mostly `PROPN` or `NOUN`,
and mostly `X` in Chinese and Cantonese.

The letters have the character types of Latin letters (see [Letters of Other
Scripts](../algorithm/character-type-classification.md#letters-of-other-scripts)), so what
a model learns from the Latin letters in its training data, or from those of its own
script, holds for them as well. That data has next to no letters of other scripts in Thai,
Classical Chinese and Classical Tibetan, and `litsea corpus augment` adds 100 sentences
with them. Each has a word of two to ten letters in no order in the place of a noun or a name.
The corpora of Chinese and Cantonese get 200, for another reason (see
[Chinese](chinese.md#training-corpus) and [Cantonese](cantonese.md#training-data)).

Put into the sentences of the gold data, words of 11 to 13 other scripts stay whole in at
least 98.1% of the places with every bundled model. Before, 35 of the 56 models
were below 95%, and 13 of them kept fewer than 1% whole.

One limit remains: the digits of other scripts (`१२`) have the type of symbols, and most models
cut them apart.

### Spaces in Languages Written without Them

Japanese, Chinese, Thai, Classical Chinese, Cantonese and Classical Tibetan are written
without spaces between most words, and no word of their training data has a space inside.
Their text has spaces in other places: between the words of a foreign name (`Michael
Jackson`), between phrases, or after a mark. In these languages, every space, be it a
full-width one, a tab or a no-break space, is a token of its own (issue #594):

```sh
echo "我喜欢Michael J. Fox。" | litsea segment --format tsv models/chinese.model | tr '\t' '|'
# 我|喜欢|Michael| |J.| |Fox|。
```

The segmenter puts the boundaries there itself, after the word of a user dictionary and before
the model: a word of the dictionary may have a space inside. Left to the models, some of the
spaces were joined to a word: next to words in Latin letters in Classical Chinese, next to a
mark such as `→` in Japanese, and where the space is a full-width one in Thai and Classical
Tibetan.

In every language, a token that is whitespace alone gets the tag `X`, whatever the space
character is (issue #597), unless a user dictionary gives it another tag:

```sh
echo "東京　大阪へ行く。" | litsea segment --format tsv models/japanese_pos.model | tr '\t' '|'
# 東京/PROPN|　/X|大阪/PROPN|へ/ADP|行く/VERB|。/PUNCT
```

Lao is written without spaces as well, but it has words with a space inside (`ສຳ ລັບ`, "for"),
so its model decides, as it does in the languages that are written with spaces. It has learned to
cut a name in Latin letters at its spaces too (see [Lao](lao.md#names-and-abbreviations-in-latin-letters)).

### Capitals Inside a Word

In every language but Indonesian, Italian and Spanish, a capital right behind a small letter is
inside the word: `YouTube`, `iPad` and `кВт` are one word each (issue #599), also in a text in
another script.

```sh
echo "私はYouTubeとJavaScriptが好きです。" | litsea segment --format tsv models/japanese.model | tr '\t' '|'
# 私|は|YouTube|と|JavaScript|が|好き|です|。
```

The segmenter decides this itself, before the model and after the user dictionary: a Japanese
segmenter with the word `Tube` cuts `YouTube` in front of it. Training data has few words with such
a capital, and models decided them by what they had learned from other words: `turkish_pos.model`
cut `JavaScript` and `PlayStation` in two, `english.model` cut `ChatGPT`, and the Japanese models
`YouTube`. Of 39 such words, in the places of nouns and names in sentences of each language,
at least 99.6% stay whole now with every bundled model. Before, 14 models were below 98%, and
`turkish_pos.model` was at 66.4%.

Two words that have lost the space between them are not cut either if the second starts with a
capital (`worldThis`). Such places are rare: of the 113 that `turkish_pos.model` used to cut in
21,443 lines of the Turkish Wikipedia, three were clearly two words.

Three languages attach pronouns to a word, and some texts write these with a capital out of
respect: `kepadaNya` in Indonesian, where `Nya` stands for God, `incontrarLa` in a formal letter
in Italian, and `decirLe` in Spanish. Each is two words, as it is without the capital. In these
languages the models decide. They keep all of the 39 words whole. With a capital put on the
pronouns of their training data, the Indonesian models cut off 99% of them, and the Italian and
Spanish ones, which have seen none, 24% to 39%.

The rule is only about these gaps. The model decides between two capitals (`UNICEF`), in
front of a mark (`AT&T`), and in front of a Roman numeral or a symbol with the form of a letter
(`Ⅶ`, `🅿️`), and it cuts the words that the treebanks cut, such as `don't`
into `do` and `n't`.
