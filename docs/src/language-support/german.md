# German

Litsea supports German (Deutsch) word segmentation and POS tagging, trained
on UD German-GSD of Universal Dependencies r2.19 (issue #439). The language is
`Language::German`, named `german` or, by its ISO 639-1 code, `de`.

German is written with spaces between words, so most boundaries are given.
The model decides the others, around punctuation: which periods belong to an
abbreviation or an ordinal (`bzw.`, `am 3. Oktober`), and which marks are
inside a word (`1.200,50`, `1990–1995`).

| Part of UD German-GSD | Train sentences | Train words | |
|-----------------------|----------------:|------------:|-|
| Reviews | 1,496 | 18,683 | |
| Web (Wikipedia and other sites) | 11,622 | 228,550 | |
| News | 695 | 11,934 | Left out |

The news are from the TIGER Corpus, whose own terms allow non-commercial
research only, so the models are not trained on them (see
[below](#license-of-the-training-data)).

## What Is a Word

The models follow the treebank:

- A **compound with hyphens** is cut at them: `US-Präsident` is `US`, `-` and
  `Präsident`. So are `E-Mail` and `Karl-Marx-Straße`, and words with a slash or
  an asterisk inside (`und/oder`, `Schüler*innen`).
- A compound without a hyphen is **not split into its parts**:
  `Donaudampfschifffahrt` is one word.
- The **contractions** of a preposition and an article (`im`, `zum`, `zur`,
  `am`, `vom`, `beim`, `ins`) stay whole. The treebank reads them as two words
  (`in` and `dem`); the model gives the tag of the first one, `ADP`.
- **Abbreviations of two words** are two words if there is a space
  (`z. B.`), and one if there is none (`z.B.`).
- The `s` of `geht's` is a word of its own, with its apostrophe.

The models do not always do so: `Wie geht's?` keeps `geht's` whole, and web and
e-mail addresses, one word in the treebank, can be cut at their marks
(`info@example.de` around `@`).

## The Text of the Treebank

The text of UD German-GSD is not written as its source was. `litsea corpus
augment -l german` therefore mends it before anything else:

| In the treebank | In running text | In the training data | What is done |
|-----------------|-----------------|---------------------:|--------------|
| `Paul - Löbe - Haus` | `Paul-Löbe-Haus` | 3,135 hyphens | The spaces are closed, but for 14 |
| `2004 / 05` | `2004/05` | 250 slashes | The spaces are closed, but for 2 |
| `am 3.` and `Oktober 1990 ...` as two sentences | One sentence | 210 sentences | The halves are left out |
| `bzw` and `.` as two words, inside a sentence | `bzw.` | 20 places | The period is put back |
| `usw` and `.` as two words, at the end of one | | 97 sentences | The sentence is left out |

A hyphen that stands for a part of a compound keeps its one space: `Nord- und
Ostsee`. The halves of the sentences, and those that end with an abbreviation,
would teach that the period of an ordinal or an abbreviation is a word of its
own.

In other text, a hyphen with spaces is a dash. `--no-mend` leaves the text as it
is, and should be used for any corpus but this one.

What this mending brings was measured on an earlier version of the corpus, on
the held-out web sentences below in the `low` style. Without closing the
spaces, the Word F1 was 99.46% instead of 99.87%. Without leaving out the halves
and putting back the periods, the models lost 2 to 3 points of the periods that
belong to a word (see the next section).

## Abbreviations and Ordinals

The period that ends a sentence inside a line is cut from its word, and
ordinals (`3.`), Roman numerals (`Friedrich II.`), initials and abbreviations
such as `Dr.`, `St.`, `ca.`, `bzw.`, `z. B.`, `u. a.`, `n. Chr.` and `v. Chr.` keep
theirs. Sentences for 151 of them, 31 of which are ordinals and 26 initials, are added
to the training corpus (see [Preparing a
Corpus](../training-guide/preparing-corpus.md#abbreviations)). The ones with an
ordinal are all copies of five sentences: the training data have no others with
one before a capitalized word, since the treebank cuts most of them in two.
Another 1,200 sentences end with a [short
name](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence).

In articles of the German Wikipedia, up to 300 places of each of 83 kinds were
looked at, 11,734 in all:

| Places | `german.model` | `german_pos.model` |
|--------|---------------:|-------------------:|
| The period belongs to the word: it is kept | 9,556 of 9,806 | 9,547 of 9,806 |
| It ends a sentence inside the line: it is cut | 1,923 of 1,928 | 1,917 of 1,928 |

A model sees only the three characters before the period, which leaves these
errors:

- `franz.`, `gest.` and `min.` lose their period, and so does `Art.` in 159 of its
  190 places with `german.model` and in 158 with `german_pos.model`. `Art` is also a noun, which ends sentences, and common
  words end like `franz.` and `gest.` (`Bilanz.`, `fest.`), so no sentences are
  added for them.
- Inside a line, a number of one or two digits at the end of a sentence is mostly
  taken for an ordinal: `Er ist 30. Sie ...` keeps its period.
- After a unit, the end of a sentence is sometimes taken for an abbreviation:
  `700 m. Sie ...` is cut, and `950 kg. Sie ...` is not. In the places above,
  `german.model` cut the period after a unit in 297 of 300, and
  `german_pos.model` in 290.
- Words that end like `griech.` keep their period: `Blech.`, `Pech.` and, with
  `german.model`, `frech.`
- A single capital letter is an initial, so `Vitamin C.` keeps its period inside
  a line.
- `11.–13. Juni` is `11.–13`, `.` and `Juni`.

A [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with
`Art.` keeps it whole.

## Typography

The reviews and the web text of the treebank write the quotation marks as `"`,
and dashes as `--`. Running text has other marks, so `litsea corpus augment`
rewrites those of half of the training sentences, chosen at random, each in one
of four styles. 497 of the sentences chosen have any:

| Style | Quotation marks | Dash | |
|-------|-----------------|------|-|
| `low` | `„` `“` | `–` | |
| `nbsp` | `„` `“` | `–` | A no-break space (U+00A0) after an ordinal or an abbreviation, and before a unit |
| `angle` | `»` `«` | `–` | |
| `straight` | `"` `"` | `-` | |
| `swiss` | `«` `»` | `–` | For scoring only |

All of them write `…` for `...`, and the ones with an en dash also write it
between two numbers (`1990–1995`).

## Character Types

German uses the character types of French, English's seven codes with accented
letters as letters (`latin_char_type_id`), so `ä`, `ö`, `ü` and `ß` are
lowercase letters. English's types, where they are in `O`, gave the same scores
within two standard errors.

## How the Settings Were Chosen

The settings were chosen on the dev split, which has reviews and news, on the
last tenth of the web sentences of the train split, which was held out for
this, and on places in the German Wikipedia. The test splits were used only to
score the bundled models. Everything is scored on mended text in the `low`
style. A difference is given with the standard error of the paired difference
over the sentences (SE). The figures are from before the sentences with short
names were added (issue #536).

### Segmentation

Word F1. "Joined" is the web text with some sentences in one line. "Kept" is the
mean over 70 kinds of places in Wikipedia where the period belongs to the word,
and "Cut" that over 7 kinds where it ends a sentence:

| Templates | Epochs | Reviews | News | Web | Web, joined | Kept | Cut | Size |
|-----------|-------:|--------:|-----:|----:|------------:|-----:|----:|-----:|
| Base only | 20 | 99.87% | 99.92% | 99.82% | 99.77% | 91.8% | 97.6% | 0.08 MB |
| With `TW` | 5 | 99.81% | 99.95% | 99.82% | 99.79% | 94.2% | 97.6% | 0.17 MB |
| With `TW` | 10 | 99.81% | 99.95% | 99.82% | 99.81% | 94.1% | 98.9% | 0.18 MB |
| **With `TW`** | **20** | 99.87% | 99.95% | 99.85% | 99.84% | 94.2% | 99.1% | 0.18 MB |
| With `TW` | 40 | 99.87% | 99.95% | 99.85% | 99.84% | 94.2% | 99.1% | 0.19 MB |
| With `TW` and `QW` | 20 | 99.90% | 99.95% | 99.85% | 99.83% | 93.7% | 99.3% | 0.30 MB |
| With `TW` and `WC` | 20 | 99.86% | 99.91% | 99.85% | 99.83% | 94.2% | 98.8% | 0.19 MB |

`TW` gained 0.07 points on the joined web sentences (SE 0.02), and 0.04 (SE
0.02) with another seed, and 2 points of the periods to keep. `QW` and `WC`
changed no Word F1 by more than two standard errors with either seed.

### POS Tagging

Tagged Word F1:

| Stage-2 features | Epochs | Reviews | News | Web | Web, joined | Size |
|------------------|-------:|--------:|-----:|----:|------------:|-----:|
| `balanced` | 20 | 91.02% | 92.56% | 92.20% | 92.11% | 4.36 MB |
| `full` | 10 | 92.74% | 93.62% | 93.80% | 93.75% | 4.14 MB |
| **`full`** | **20** | 92.80% | 93.50% | 93.82% | 93.78% | 4.43 MB |
| `full` | 40 | 92.81% | 93.43% | 93.78% | 93.73% | 4.65 MB |

`full` was 0.9 to 1.8 points above `balanced` (SE 0.13 to 0.26). The epochs
made no difference beyond two standard errors.

Leaving out the news lowered the Tagged Word F1 on the news of the dev split
from 94.5% to between 93.7% and 93.8%, on an earlier version of the corpus, and
left the other scores as they were.

## Pre-trained Models

Both models are trained on the reviews and the web text of the train split
(13,118 sentences), mended, with 308 sentences left out, 5,300 added for
abbreviations and ordinals and 1,200 that end with a short name, and some joined
into one line (14,596 lines), and
scored on the test splits with `litsea evaluate`, space tokens excluded from
scoring. "Rule" splits at spaces and around each punctuation or symbol
character, without a model. "Joined" is the Word F1 of `german.model` with up to
five sentences per line. UD German-PUD (news and Wikipedia) has only a test
split, and the models are not trained on it.

| Test split | Sentences | Rule | `german.model` Word F1 | Joined | `german_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|-----------------------:|-------:|---------------------------:|---------------:|
| PUD, Wikipedia | 500 | 98.74% | 99.84% | 99.83% | 99.84% | 91.16% |
| PUD, news | 500 | 98.99% | 99.70% | 99.70% | 99.66% | 90.98% |
| GSD, mended, `low` style | 976 | 99.34% | 99.90% | 99.90% | 99.88% | 93.25% |
| Its reviews | 300 | 99.03% | 99.77% | 99.73% | 99.65% | 92.35% |
| Its news | 676 | 99.44% | 99.95% | 99.96% | 99.95% | 93.56% |
| GSD, as in the treebank | 977 | 96.24% | 97.67% | | 97.46% | 90.79% |

The last row is lower for the quotation marks of the news, which the treebank
writes as two grave accents and two apostrophes. The training data have none of
the former and one of the latter. With the marks alone rewritten (`--no-mend`),
`german.model` scores 99.87%.

The Tagged Word F1 is lower on PUD since it is tagged differently. Of the words
that modify like an adverb (`advmod`) and that GSD mostly tags as adjectives,
2,838 of 2,949 are `ADJ` in the training data, and 223 of 229 are `ADV` in PUD.
`als` is mostly `ADP` in GSD (1,268 of 1,533) and never in PUD.

The Wikipedia sentences of PUD are in `resources/eval/`
(`german_pud_wiki_test.tsv`). The others are not (see
[below](#license-of-the-training-data)). These commands rebuild the test split
of GSD and score the models on it:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l de -o /tmp)
litsea corpus convert "${train%-train.conllu}-test.conllu" /tmp/de_test.tsv
litsea corpus augment -l german --typeset 1 --style low --abbreviations 0 --short-names 0 \
  /tmp/de_test.tsv /tmp/german_test.tsv
litsea evaluate models/german.model /tmp/german_test.tsv
litsea evaluate models/german_pos.model /tmp/german_test.tsv
```

And these the news of PUD:

```sh
pud=$(bash scripts/corpus/download_udtreebank.sh -l de-pud -o /tmp)
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > /tmp/de_pud_news.conllu
litsea corpus convert /tmp/de_pud_news.conllu /tmp/de_pud_news.tsv
litsea evaluate models/german.model /tmp/de_pud_news.tsv
litsea evaluate models/german_pos.model /tmp/de_pud_news.tsv
```

### german.model

- **Training corpus**: the train split of UD German-GSD without the news,
  mended, half of the sentences rewritten, sentences added for abbreviations and
  ordinals and with short names, some sentences joined (14,596 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and `TW`, 20 epochs
  of Averaged Perceptron training, collapsed to one weight per feature, not
  pruned (7,559 features) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.84% on the Wikipedia sentences of PUD (precision
  99.85%, recall 99.84%), 99.90% on GSD
- **Boundary F1 (held-out)**: 99.94% on the Wikipedia sentences of PUD, 99.96%
  on GSD
- **File size**: ~202 KB

### german_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 20 epochs
- **Word F1 (held-out)**: 99.84% on the Wikipedia sentences of PUD, 99.88% on
  GSD
- **Tagged Word F1 (held-out)**: 91.16% on the Wikipedia sentences of PUD,
  93.25% on GSD
- **File size**: ~4.8 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#german_posmodel)

## Build the Models

These steps make `german.model` and `german_pos.model` from the treebank, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/german`, which git ignores. The two trainings of step 4 use about 280
MB and 510 MB of memory.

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

This fetches UD German-GSD from UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l de -o data/german)
```

### 3. Make the Corpus

The corpus is the train split. The `awk` command leaves out the news, the
sentences 1501 to 2200 (see [License of the Training
Data](#license-of-the-training-data)). [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) mends the text (see [The Text
of the Treebank](#the-text-of-the-treebank)), rewrites half of the sentences in
a typeset style and adds sentences for abbreviations and ordinals and with short
names at the end, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences
into one line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } { n = substr($4, 8) + 0 } n <= 1500 || n > 2200' \
  "$gsd" > data/german/train.conllu
litsea corpus convert data/german/train.conllu data/german/converted.tsv
litsea corpus augment -l german data/german/converted.tsv data/german/augmented.tsv
litsea corpus join data/german/augmented.tsv data/german/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l german --epochs 20 --tag-free data/german/corpus.tsv data/german/german.model
litsea train -l german --pos --epochs 20 --stage2-features full data/german/corpus.tsv data/german/german_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Dr. Müller kam am 3. Mai mit der U-Bahn. Sie wohnt z. B. in Köln." | litsea segment data/german/german.model
echo "„Ja“, sagte sie im Haus." | litsea segment data/german/german_pos.model
```

## License of the Training Data

UD German-GSD is licensed under CC BY-SA 4.0. Its news are from the TIGER
Corpus, whose own terms allow non-commercial research only. The treebank has a
permission to use them, which says nothing on models, so they are not in the
training data. Most of its test split is from there too, so the gold file in
this repository has the Wikipedia sentences of UD German-PUD instead, which are
licensed under CC BY-SA 3.0. See
[License](../license.md#german-training-data-cc-by-sa-40).

## Example

```sh
echo "Dr. Müller kam am 3. Mai mit der U-Bahn. Sie wohnt z. B. in Köln." | litsea segment ./models/german.model
# Dr.   Müller   kam   am   3.   Mai   mit   der   U - Bahn .   Sie   wohnt   z.   B.   in   Köln .

echo "„Ja“, sagte sie im Haus." | litsea segment ./models/german_pos.model
# „/PUNCT Ja/PROPN “/PUNCT ,/PUNCT  /X sagte/VERB  /X sie/PRON  /X im/ADP  /X Haus/NOUN ./PUNCT
```
