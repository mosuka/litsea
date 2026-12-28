# Persian

Litsea supports Persian (فارسی) word segmentation and POS tagging, trained on
UD Persian-PerDT of Universal Dependencies r2.19 (issue #463). The language is
`Language::Persian`, named `persian` or, by its ISO 639-1 code, `fa`.

Persian is written in the Arabic script, from right to left, with spaces
between words, so most boundaries are given. The model decides the others:
around punctuation, and inside the strings that are two words, such as
`کتابش` (his book), which is `کتاب` and `ش`.

| UD Persian-PerDT | Sentences | Words |
|------------------|----------:|------:|
| Train | 26,196 | 452,496 |
| Dev | 1,456 | 25,147 |
| Test | 1,455 | 24,133 |

## What Is a Word

The models follow the treebank. The examples are words of a sentence: on a line of
its own, a word such as `کتابش` can stay whole.

- A **pronoun attached to a word** is a word of its own: `کتابش` is `کتاب` and
  `ش` (his), `خواهرت` is `خواهر` and `ت` (your).
- So is an **attached form of the copula**: `چیست` (what is) is `چی` and `ست`,
  and `کجاست` (where is) is `کجا` and `ست`.
- A **preposition or a particle written together with a pronoun** is cut from
  it: `مرا` (me) is `م` and `را`, and `بدین` (to this) is `بد` and `ین`.
- What is joined with a **zero-width non-joiner** (U+200C) stays whole:
  `کتاب‌ها` (books), `می‌کند` (does), `رفته‌اند` (have gone, where `اند` is a part of
  the verb). Only a pronoun or a form of the copula is cut there too, and the
  non-joiner stays with the word before it: `خانه‌اش` (his house) is `خانه‌` and
  `اش`.
- **Verb forms with a space** are two words: `خواهد رفت` (will go).
- A **number** is one word, with its separators: `۱۲٫۵`, `۱٬۰۰۰`. The percent
  sign after it is another.

## Words That Meet Without a Space

In the train split, there are 6,511 places where one word ends and the next
begins with a letter, a digit or a non-joiner, with nothing between them. The
second word is a pronoun in 5,599 of them. The dev split has 370 such places.

The usual templates read three characters to each side of a gap, which are not
enough here: the `ش` of `کتابش` is a word, and that of `دانش` (knowledge) is
not. So Persian has a template of its own, `WD1`, which reads the whole string
between two spaces or marks, and the place of the gap in it: `WD1:چی ست` for `چیست` (see
[Feature Extraction](../algorithm/feature-extraction.md#language-specific-features)).
With it, `persian.model` finds 316 of the 370 places instead of 309, and cuts 19
that are not one instead of 29.

The difference is larger in words that are frequent in other text. In 12,000
paragraphs of the Persian Wikipedia that were not used to choose the settings,
the model without `WD1` cut `شورش` (rebellion) in 45 of 60 places, `گرایش`
(tendency) in 28 of 29, `ویرایش` (edition) in 25 of 29 and `دانش` in 13 of 73.
With it, none of them is cut. Over all the text, 403 such cuts went, and 211 came:
some of them right, such as those of `باورند` (are of the belief) in all 18 places,
and some wrong (below).

The template knows only the strings of the training data, and little of those
that are rare there. For the others the model has the three characters. That
leaves these errors:

- About one place in seven is missed. Of the pronouns, `یش` (his, after a
  vowel) is missed in 6 of 8 places of the dev split, `ت` (your) in 9 of 18 and `م`
  (my) in 13 of 76, against 6 of 116 for `ش`: `کشورت` (your country) stays whole, and
  so does `شهرم` (my city) in some sentences.
- A word can lose its ending: `گرانش` (gravity) is cut into `گران` and `ش`. In the
  Wikipedia paragraphs, a few such words did worse with `WD1`: `تالش` (Talysh) was
  cut in 47 of 152 places, against 9 without it, the name `کانت` (Kant) in 19 of
  141, against none, and `سرمایش` (cooling) in all 15, against none. The training
  data has each of them once or twice, `سرمایش` as `سرما` and `یش`, and `کانت` once
  as `کان` and `ت`.

A [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with
`گرانش` keeps it whole.

## Arabic Letters

Some text has the Arabic letters `ي` (U+064A) or `ى` (U+0649) for the Persian
`ی` (U+06CC), and `ك` (U+0643) for `ک` (U+06A9), from the keyboard or the
encoding it was written with. The treebank has none of them, so to a model they
are other letters: with those of the dev split replaced in that way, the Tagged
Word F1 fell from 94.5% to 81%.

The segmenter therefore reads the Arabic letters as the Persian ones, and gives
`كتابش` the same words and tags as `کتابش`. The words it returns are those of the
input, with its letters. The words of a user dictionary are read in the same way
(see [Input Normalization](../litsea/segmenter.md#input-normalization)).

| | Dev split | With Arabic letters |
|-|----------:|--------------------:|
| Nothing done | 94.48% | 81.24% |
| A quarter of the training lines written with them | 94.36% | 93.81% |
| **The letters read as the Persian ones** | 94.48% | 94.48% |

A corpus to train a model on is not rewritten: `litsea train` reads it as it is.
Replace the letters in it first, or the model learns features that the segmenter
never asks for.

## Character Types

Persian uses English's seven codes, for the classes that they have in the Latin
script (`arabic_char_type_id`, in `litsea/src/language/arabic.rs` for other
languages written in the Arabic script):

| Code | Characters | Examples |
|------|------------|----------|
| **A** | Letters of the Arabic script (blocks Arabic and Arabic Supplement), and the tatweel | ک, ی, پ, ـ |
| **N** | Digits of both forms, U+0660-U+0669 and U+06F0-U+06F9 | ۵, ٥ |
| **P** | The marks of the script | ، ؛ ؟ ۔ ٪ ٫ ٬ ٭ |
| **O** | The vowel signs and other marks on letters, and the zero-width non-joiner | U+064B, U+0654, U+200C |

Everything else is as in [French](french.md#character-types), so `«`, `»` and
`…` are `P`, and Latin letters are `A` and `U`. Types of their own for the
letters of the script, for the marks on them and for the non-joiner raised the Word
F1 on the dev split by 0.03 points at most (standard error 0.01), and changed the
Tagged Word F1 by less than its standard error.

## How the Settings Were Chosen

The settings were chosen on the dev split and on places in the Persian
Wikipedia. The test split was used once, to score the bundled models. A
difference is given with the standard error of the paired difference over the
sentences (SE).

### Segmentation

"No space" is the F1 of the boundaries of the 370 places above:

| Templates | Epochs | Word F1 | No space | Size |
|-----------|-------:|--------:|---------:|-----:|
| Base only | 20 | 98.81% | 67.9% | 0.06 MB |
| With `TW` | 20 | 99.47% | 87.3% | 0.21 MB |
| With `TW` and `QW` | 20 | 99.46% | 86.9% | 0.44 MB |
| With `TW` and `WC` | 20 | 99.44% | 86.6% | 0.22 MB |
| With `WD1` | 20 | 99.38% | 84.3% | 0.31 MB |
| With `TW` and `WD1` | 10 | 99.56% | 89.3% | 0.37 MB |
| **With `TW` and `WD1`** | **20** | 99.58% | 89.6% | 0.39 MB |
| With `TW` and `WD1` | 40 | 99.59% | 90.0% | 0.41 MB |
| With `TW`, `WD1` and `QW` | 20 | 99.59% | 89.9% | 0.60 MB |
| With `TW`, `WD1` and `WC` | 20 | 99.58% | 89.8% | 0.40 MB |

`TW` gained 0.66 points of Word F1 (SE 0.08), and `WD1` 0.11 more (SE 0.03).
Neither `QW` nor `WC` raised it by more than the standard error, with `WD1` or
without.
Templates for only the part of the string before the gap, or only the part after
it, added nothing to `WD1` either.

### POS Tagging

| Templates | Stage-2 features | Epochs | Word F1 | Tagged Word F1 | Size |
|-----------|------------------|-------:|--------:|---------------:|-----:|
| Base only | `full` | 20 | 98.87% | 93.80% | 4.15 MB |
| With `TW` | `full` | 20 | 99.44% | 94.34% | 4.32 MB |
| With `TW` and `WD1` | `fast` | 20 | 99.57% | 93.43% | 4.25 MB |
| With `TW` and `WD1` | `balanced` | 20 | 99.57% | 93.48% | 4.29 MB |
| With `TW` and `WD1` | `full` | 10 | 99.53% | 94.31% | 4.27 MB |
| **With `TW` and `WD1`** | **`full`** | **20** | 99.57% | 94.48% | 4.51 MB |
| With `TW` and `WD1` | `full` | 40 | 99.59% | 94.51% | 4.70 MB |

`full` was 1.0 points above `balanced` (SE 0.10), and 20 epochs 0.17 above 10 (SE
0.05). With 40 epochs, the Tagged Word F1 was the same within the standard error
(+0.03, SE 0.04). `WD1` raised it by 0.14 points (SE 0.03).

UD Persian-Seraji, the other large Persian treebank, is not used. Its tags are
others: it has no `PROPN`, and `را` is `PART` there and `ADP` in PerDT. With both
in the training data, the Tagged Word F1 on the dev split of PerDT fell from 94.3%
to 93.6%.

## Marks and Numbers in Real Text

The training data are the sentences of the treebank, some of them [joined into one
line](../litsea-cli/corpus.md#corpus-join), with no other change. It has its
digits as `0` to `9`, and no `٪`. To see how the models do on other text, up to 300
places of each of 34 kinds were looked at in paragraphs of the Persian Wikipedia
that were not used to choose the settings, 8,108 in all:

| Places | `persian.model` | `persian_pos.model` |
|--------|----------------:|--------------------:|
| Words with a mark, a digit or a non-joiner inside, verbs written without the non-joiner (`میکند`), words with `ۀ`, and names in Latin letters: one word | 4,336 of 4,366 | 4,329 of 4,366 |
| A mark at the end or the start of a word: cut | 3,731 of 3,742 | 3,730 of 3,742 |

What they do not do:

- The period of an abbreviation is cut: `پ. م.` (BC) is four words, and so are the
  initials of a name (`ج. ک.`).
- A verb written with a space for the non-joiner is two words: `می کند`.
- A year is mostly tagged as a `NOUN`, as in the treebank (302 of the 380 numbers of
  four digits in the train split, against 75 `NUM`), and so is a number with a
  separator, such as `۱۲٫۵`. Shorter numbers are mostly `NUM`.

## Pre-trained Models

Both models are trained on the train split (26,196 sentences), some of its
sentences joined into one line (19,667 lines), and scored on the test split with
`litsea evaluate`, space tokens excluded from scoring. "Rule" splits at spaces
and around each punctuation or symbol character, without a model. "Joined" is the
Word F1 with up to five sentences per line.

| Test split | Sentences | Rule | `persian.model` Word F1 | Joined | `persian_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|------------------------:|-------:|----------------------------:|---------------:|
| PerDT | 1,455 | 98.10% | 99.76% | 99.76% | 99.73% | 94.66% |

Of the 296 places of the test split where two words meet without a space,
`persian.model` finds 265 and cuts 7 that are not one (F1 93.3%).

The gold file is not in the repository (see [below](#license-of-the-training-data)).
These commands rebuild it and score the models on it:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l fa -o /tmp)
litsea corpus convert "${train%-train.conllu}-test.conllu" /tmp/persian_test.tsv
litsea evaluate models/persian.model /tmp/persian_test.tsv
litsea evaluate models/persian_pos.model /tmp/persian_test.tsv
```

### persian.model

- **Training corpus**: the train split of UD Persian-PerDT, some sentences joined
  (19,667 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates, `TW` and `WD1`, 20
  epochs of Averaged Perceptron training, collapsed to one weight per feature, not
  pruned (11,867 features, 4,775 of them `WD1`) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.76% (precision 99.81%, recall 99.71%)
- **Boundary F1 (held-out)**: 99.91%
- **File size**: ~390 KB

### persian_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW` and `WD1`, 20 epochs
- **Word F1 (held-out)**: 99.73%
- **Tagged Word F1 (held-out)**: 94.66%
- **File size**: ~4.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#persian_posmodel)

## Build the Models

These steps make `persian.model` and `persian_pos.model` from the treebank, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/persian`, which git ignores. The two trainings of step 4 use about 3.2
GB and 5.8 GB of memory.

### 1. Get Litsea

You need git, bash and [Rust](../getting-started/installation.md#prerequisites).
If you have done this for another language, skip it and go on in the directory
of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches UD Persian-PerDT from UD release r2.19:

```sh
perdt=$(bash scripts/corpus/download_udtreebank.sh -l fa -o data/persian)
```

### 3. Make the Corpus

The corpus is the train split with the spaces of its text. [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
litsea corpus convert "$perdt" data/persian/converted.tsv
litsea corpus join data/persian/converted.tsv data/persian/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l persian --epochs 20 --tag-free data/persian/corpus.tsv data/persian/persian.model
litsea train -l persian --pos --epochs 20 --stage2-features full data/persian/corpus.tsv data/persian/persian_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment data/persian/persian.model
echo "کتابش را به من داد." | litsea segment data/persian/persian_pos.model
```

## License of the Training Data

UD Persian-PerDT is licensed under CC BY-SA 4.0. It is made from the Persian
Dependency Treebank, whose own terms allow only scientific and non-commercial
use, and no redistribution without permission. Its sentences are from news,
magazines, academic papers and fiction, and some name persons in the news, so
they are not in this repository. See
[License](../license.md#persian-training-data-cc-by-sa-40).

## Example

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment ./models/persian.model
# این   چی ست ؟   آن   کتاب   من   است .

echo "کتابش را به من داد." | litsea segment ./models/persian_pos.model
# کتاب/NOUN ش/PRON  /X را/ADP  /X به/ADP  /X من/PRON  /X داد/VERB ./PUNCT
```
