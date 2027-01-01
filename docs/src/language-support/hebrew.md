# Hebrew

Litsea supports Hebrew (עברית) word segmentation and POS tagging, trained on two
treebanks of Universal Dependencies r2.19 (issue #442). The language is
`Language::Hebrew`, named `hebrew` or, by its ISO 639-1 code, `he`.

Modern Hebrew is written from right to left, with spaces between words, but short
words such as the article and many prepositions are written together with the next
word: `ובבית` (and in a house) is `ו` (and), `ב` (in) and `בית` (house). So
spaces and punctuation give only a part of the boundaries, and the model decides
the others.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD Hebrew-IAHLTwiki | Wikipedia | 4,298 | 120,832 |
| UD Hebrew-IAHLTknesset | Records of the Israeli parliament, the Knesset: its sessions and its committees | 2,362 | 54,209 |

## What Is a Word

The models follow the treebanks:

- The **article** `ה`, the **prepositions** `ב`, `ל`, `מ` and `כ`, and the
  **conjunctions** `ו`, `ש` and `כש` are words of their own: `הספר` (the book) is
  `ה` and `ספר`, and `וכשהגיעו` (and when they arrived) is `ו`, `כש` and `הגיעו`.
- An article that is not written has no word: `בבית` (in a house, or in the house)
  is `ב` and `בית` in both cases.
- A **pronoun attached to a word** is a word too: `שלו` (his) is `של` and `ו`,
  `אותו` (him) is `אות` and `ו`, and `ביתו` (his house) is `בית` and `ו`. The letters
  stay as they are written.
- The **endings** of verbs and nouns stay in their word: `ילדים`, `הלכו`.
- An **abbreviation** with a quotation mark and a word with an apostrophe are one
  word: `צה"ל`, `ד"ר`, `פרופ'`, `ג'ון`. A prefix before them is cut:
  `האו"ם` (the UN) is `ה` and `או"ם`.
- A **hyphen** and the **maqaf** (`־`) are words of their own, also in names:
  `אביב-יפו` is `אביב`, `-` and `יפו`.
- A **range** is three words (`1939–1945`), a **number** is one word with its
  separators (`7.3`, `1,200`), and the percent sign after it is another.

## Words That Are Written Together

In the training data, 42,048 of the 108,548 strings between two spaces or marks are
two words or more: 38,850 are two, 3,067 three, 129 four and two of them six. These
are the most frequent words that another one is written after, and the most
frequent pronouns that are written after another word:

| Before another word | Places | After another word | Places |
|---------------------|-------:|--------------------|-------:|
| `ה` (the) | 16,258 | `ו` (him, his) | 1,709 |
| `ב` (in) | 8,506 | `ה` (her) | 851 |
| `ו` (and) | 5,065 | `הם` (them) | 501 |
| `ל` (to) | 4,581 | `ם` (their) | 443 |
| `ש` (that) | 4,013 | `י` (me, my) | 408 |
| `מ` (from) | 1,777 | `נו` (us, our) | 298 |
| `כ` (as) | 542 | `ך` (you, your) | 137 |

### Known Words

Whether a prefix is cut depends on whether the rest is a word: `לעיר` (to a city)
is `ל` and `עיר`, but `לשון` (language) is one word. The usual templates read three
characters to each side of a gap, and `WD1`, made for Persian, the whole string, so
they know this only for the strings of the training data.

So Hebrew has two more templates, `KW1` and `KW2`, and its models carry the words of
their training data: the 15,585 of `hebrew.model` are in the section `[words]` of the
[model file](../advanced/model-file-format.md), and `hebrew_pos.model` uses its
lexicon. For every gap inside a string, the templates say whether the part after it,
the part before it and the whole string are known words, or how many letters have to
go until they are, with the letters on the other side of the gap (see [Feature
Extraction](../algorithm/feature-extraction.md#language-specific-features)). In
training, the words of the string itself do not count as known, so that the model
also learns what to do with a word that it does not know. Neither do those of other
copies of its sentence, as in a corpus that is given twice.

On the sentences [held out](#how-the-settings-were-chosen) for the choice of the
settings, the two templates raised the Word F1 from 95.19% to 96.98% on the
Wikipedia and from 95.91% to 96.74% on the Knesset. Three ways to do it that were
worse, measured in issue #442 on the Wikipedia sentences with an earlier corpus and
20 epochs:

| Change | Word F1 |
|--------|--------:|
| The words of the string itself count as known in training | -1.24 points |
| The templates do not say whether the whole string is a known word | -1.11 points |
| Words that the training data have only once are not known | -0.61 points |

A longer list of words did not help either: with the words of a part of the Hebrew
Wikipedia, which also has the forms with their prefixes, the Word F1 fell by 0.4 to
1.1 points.

### Errors That Are Left

- Some strings can be read in both ways, and only the sentence tells which one is
  meant. `בשר` is `בשר` (meat) or `ב` and `שר` (in a minister), and both models cut
  it in `הוא אכל בשר.` (he ate meat).
- 357 strings are cut in some places of the training data and whole in others:
  `היום` is one word (today) in 96 places and `ה` and `יום` (the day) in 41, `אותה`
  is whole in 29 places and cut in 50.
- A word that the training data do not have can keep a part of its prefixes, or lose
  a letter that looks like one.
- **Vowel points** (niqqud), as in poems, prayers and books for children, are in 38
  sentences of the training data only. The models cut pointed words badly:
  `בְּרֵאשִׁית` (in the beginning) becomes `ב` and the rest of the word, whose first
  character is then a point.

## Quotation Marks and Abbreviations

The treebanks write the ASCII quotation mark and apostrophe in `צה"ל` and `ג'ון`.
Other text has the Hebrew marks for this, the gershayim `״` and the geresh `׳`, or
curly quotation marks. The segmenter reads all of them as the ASCII ones, and
returns the words with the marks that they have in the text. Without this, the Word
F1 on the held-out sentences of the Wikipedia was 0.39 points lower with the Hebrew
marks in their abbreviations, and 0.19 lower with curly ones.

A mark between two letters is a part of the string that `WD1`, `KW1` and `KW2` read,
so `צה"ל` can be a known word. In [running text](#running-text), a prefix before an
abbreviation of the training data was then cut off in 99.6% of 279 different
strings, and in 72.4% without it.

No sentences are added for abbreviations, as for other languages: most have their
mark inside, and only few a period.

## Numbers

The training data have 74 numbers with a comma before the thousands and 46 with a
decimal point, but far more numbers with a comma or a period after them, and 13 of
the 61 ranges of the Wikipedia sentences are one word instead of three. `litsea
corpus augment -l hebrew` changes both:

- The 13 ranges are cut into three words (`--no-mend` leaves them as they are).
- A quarter of the integers that stand alone, 294, get a decimal point (`7.3`) or a
  comma and three more digits (`7,315`), or become a range (`7–9`). Numbers of four
  digits, which are mostly years, only become ranges (`--numbers`).

These are shares of the places that are cut right in paragraphs of the Hebrew
Wikipedia, for segmentation models trained without the held-out sentences, as means
over three seeds of the random choices. The last step is [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join), which puts some of the sentences into
one line:

| Corpus | 1,425 ranges | 894 decimals | 1,107 with thousands | 68,533 sentence ends |
|--------|-------------:|-------------:|---------------------:|---------------------:|
| Joined only | 62.3% | 99.7% | 99.0% | 99.9% |
| Ranges mended, joined | 88.4% | 98.9% | 96.9% | 99.9% |
| **Ranges mended, numbers changed, joined** | 97.5% | 100.0% | 99.9% | 99.9% |
| The same, not joined | 96.9% | 100.0% | 99.9% | 97.1% |

The scores on the held-out sentences were level for all four: the means were within
0.1 points of each other.

## Character Types

Hebrew (`hebrew_char_type_id`) uses the seven codes of French, with the letters of
the Hebrew script, which has no upper case, in `A`, and its marks, among them the
maqaf `־`, the geresh `׳` and the gershayim `״`, in `P`. The vowel points and the
accents are in `O`. A type of their own for the final forms of letters (`ם`, `ן`,
`ץ`, `ף`, `ך`) or for the letters of the prefixes, or English's types, where the
Hebrew letters are in `O`, changed the scores on held-out sentences by less than two
standard errors.

## User Dictionary

A word of the [user
dictionary](../litsea-cli/segment.md#user-dictionary---user-words) is kept whole where
it is the whole string between two spaces or marks, as in English. A mark inside a
string does not count: `צה` changes nothing in `צה"ל`. In Hebrew, half of
the nouns come after a prefix, so its words are also known words for `KW1` and `KW2`:
the model then mostly cuts the prefix before them, but decides this itself.

269 nouns and names of the held-out Wikipedia sentences are not in the training data.
They occur there 397 times:

| User dictionary | Found | Word F1 |
|-----------------|------:|--------:|
| None | 344 | 96.98% |
| **With the 269 words** | 389 | 97.70% |
| With the 269 words, kept whole inside longer strings too | 397 | 95.43% |

The last row is not an option of Litsea: it shows why the words are not forced
everywhere.

## How the Settings Were Chosen

The settings were chosen on the dev splits of the two treebanks, with models trained
on the train splits: 348 sentences of IAHLTwiki, and 253 of IAHLTknesset, 155 from
the sessions of the Knesset and 98 from its committees. Paragraphs of the Hebrew
Wikipedia were used for the settings as well. The test splits were used only to score
the bundled models. A difference is given with the standard error of the paired
difference over the sentences (SE).

The figures below are for one seed of the random choices in the corpus, the one of
the bundled models. With three seeds, the Word F1 of the settings chosen was 96.98%
to 97.14% on IAHLTwiki and 96.74% to 96.92% on IAHLTknesset.

### Segmentation

Word F1, and "No space", the F1 of the boundaries between two characters of a string
that is not cut by spaces or marks (2,471 places in IAHLTwiki, 1,623 in
IAHLTknesset):

| Templates | Epochs | IAHLTwiki | IAHLTknesset | No space, IAHLTwiki | No space, IAHLTknesset | Size |
|-----------|-------:|----------:|-------------:|--------------------:|-----------------------:|-----:|
| `TW` | 40 | 93.48% | 94.03% | 91.8% | 91.8% | 0.57 MB |
| `TW` and `WD1` | 40 | 95.19% | 95.91% | 94.1% | 94.4% | 1.20 MB |
| `TW`, `WD1` and `KW` | 10 | 96.88% | 96.64% | 96.2% | 95.5% | 1.13 MB |
| `TW`, `WD1` and `KW` | 20 | 96.96% | 96.66% | 96.2% | 95.4% | 1.20 MB |
| **`TW`, `WD1` and `KW`** | **40** | 96.98% | 96.74% | 96.3% | 95.6% | 1.26 MB |
| `TW`, `WD1` and `KW` | 80 | 96.94% | 96.89% | 96.2% | 95.8% | 1.30 MB |
| `WD1` and `KW` | 40 | 96.72% | 96.37% | 96.0% | 95.1% | 0.93 MB |
| `TW` and `KW` | 40 | 96.70% | 96.27% | 96.0% | 95.0% | 0.82 MB |
| `TW`, `WD1`, `KW` and `QW` | 40 | 96.84% | 96.78% | 96.2% | 95.6% | 1.90 MB |
| `TW`, `WD1`, `KW` and `WC` | 40 | 97.01% | 96.73% | 96.3% | 95.7% | 1.27 MB |
| `TW`, `WD1` and `KW`, no marks in the strings | 40 | 96.99% | 96.63% | 96.3% | 95.5% | 1.26 MB |

- `WD1` gained 1.72 points on IAHLTwiki (SE 0.21) and 1.88 on IAHLTknesset (SE 0.27)
  on top of `TW`, and `KW1` and `KW2` 1.79 (SE 0.24) and 0.83 (SE 0.24) on top of both.
- Without `WD1`, the model with `KW1` and `KW2` lost 0.29 (SE 0.10) and 0.47 points (SE
  0.17), and without `TW` 0.26 (SE 0.16) and 0.37 (SE 0.16).
- `QW` and `WC` changed nothing beyond two standard errors.
- The epochs from 10 to 80 were level within two standard errors.

### POS Tagging

Tagged Word F1. "Sessions" and "Committees" are the two parts of IAHLTknesset:

| Stage-2 features | Epochs | IAHLTwiki | Sessions | Committees | Size |
|------------------|-------:|----------:|---------:|-----------:|-----:|
| `balanced` | 40 | 89.55% | 91.07% | 93.21% | 3.49 MB |
| `full` | 10 | 89.75% | 90.72% | 93.15% | 3.41 MB |
| `full` | 20 | 89.92% | 90.91% | 93.52% | 3.64 MB |
| **`full`** | **40** | 89.91% | 91.04% | 93.37% | 3.81 MB |
| `full`, `TW` and `WD1` only | 40 | 88.13% | 90.10% | 92.00% | 3.92 MB |
| `full`, `TW` only | 40 | 86.58% | 88.99% | 90.47% | 3.25 MB |

`full` was 0.36 points above `balanced` on IAHLTwiki (SE 0.14) and level with it on
IAHLTknesset. 20 and 40 epochs were level. `KW1` and `KW2` raised the Tagged Word F1 by
1.79 points on IAHLTwiki (SE 0.22) and 1.11 on IAHLTknesset (SE 0.23).

### Treebanks

Tagged Word F1 with 40 epochs of `full`, trained on some of the data:

| Trained on | IAHLTwiki | Sessions | Committees |
|------------|----------:|---------:|-----------:|
| IAHLTwiki | 88.92% | 85.38% | 87.95% |
| IAHLTwiki and the sessions | 89.69% | 89.86% | 92.16% |
| **All** | 89.91% | 91.04% | 93.37% |

The sessions gained 0.77 points on IAHLTwiki too (SE 0.19), and the committees 1.18 on
the sessions (SE 0.32).

## Running Text

How the bundled models cut paragraphs of the Hebrew Wikipedia that were not used to
choose the settings. The places are found with patterns in the text itself, and were
not checked by hand:

| Places | Number | `hebrew.model` | `hebrew_pos.model` |
|--------|-------:|---------------:|-------------------:|
| The end of a sentence inside a paragraph: the mark is cut from the word | 84,955 | 99.9% | 99.9% |
| An abbreviation such as `צה"ל`: no cut around its mark | 8,751 | 99.6% | 99.7% |
| An apostrophe inside a word such as `ג'ון`: no cut around it | 12,228 | 99.3% | 99.6% |
| A quotation mark after a prefix, as in `ה"חזון"`: cut on both sides | 3,410 | 99.6% | 99.9% |
| A prefix before an abbreviation of the training data: cut there and nowhere else | 1,701 | 99.6% | 99.4% |
| A range such as `1939–1945`: three words | 2,740 | 97.3% | 95.5% |
| A decimal such as `7.3`: one word | 991 | 99.6% | 100.0% |
| A number such as `1,200`: one word | 1,246 | 99.8% | 99.9% |

## Pre-trained Models

Both models are trained on the train splits of the two treebanks (6,660 sentences),
with the ranges and the numbers changed as [above](#numbers) and some of the sentences
joined into one line (5,052 lines), and scored on the test splits with `litsea
evaluate`, space tokens excluded from scoring. "Rule" splits at spaces and around each
punctuation or symbol character, without a model. "Joined" is the Word F1 of
`hebrew.model` with up to five sentences per line.

| Test split | Sentences | Rule | `hebrew.model` Word F1 | Joined | `hebrew_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|-----------------------:|-------:|---------------------------:|---------------:|
| IAHLTwiki | 393 | 55.04% | 96.53% | 96.50% | 96.63% | 89.75% |
| IAHLTwiki, the file in `resources/eval/` | 312 | 55.10% | 96.74% | 96.66% | 96.88% | 89.87% |
| IAHLTknesset | 268 | 59.21% | 96.85% | 96.87% | 97.02% | 91.48% |
| UD Hebrew-PostRab | 296 | 42.20% | 87.87% | 87.87% | 87.66% | 76.66% |

The models are not trained on anything like UD Hebrew-PostRab, which has religious,
legal and other texts written before modern Hebrew.

"No space" for them, the boundaries between two characters of a string that is not cut
by spaces or marks:

| Test split | Places | `hebrew.model` F1 | `hebrew_pos.model` F1 |
|------------|-------:|------------------:|----------------------:|
| IAHLTwiki | 2,776 | 95.6% | 95.7% |
| IAHLTknesset | 1,566 | 96.0% | 96.2% |
| UD Hebrew-PostRab | 2,735 | 86.8% | 86.6% |

The file in `resources/eval/` (`hebrew_iahltwiki_test.tsv`) leaves out the 81
sentences of one article, on a case of embezzlement at a bank, which name many
private persons. These commands rebuild the whole test split and score the models on
it:

```sh
wiki=$(bash scripts/corpus/download_udtreebank.sh -l he -o /tmp)
litsea corpus convert "${wiki%-train.conllu}-test.conllu" /tmp/hebrew_test.tsv
litsea evaluate models/hebrew.model /tmp/hebrew_test.tsv
litsea evaluate models/hebrew_pos.model /tmp/hebrew_test.tsv
```

And these that of IAHLTknesset:

```sh
knesset=$(bash scripts/corpus/download_udtreebank.sh -l he-knesset -o /tmp)
litsea corpus convert "${knesset%-train.conllu}-test.conllu" /tmp/hebrew_knesset_test.tsv
litsea evaluate models/hebrew.model /tmp/hebrew_knesset_test.tsv
litsea evaluate models/hebrew_pos.model /tmp/hebrew_knesset_test.tsv
```

### hebrew.model

- **Training corpus**: the train splits of UD Hebrew-IAHLTwiki and
  Hebrew-IAHLTknesset, the ranges mended, some of the numbers changed, some
  sentences joined (5,052 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates, `TW`, `WD1`, `KW1` and
  `KW2`, 40 epochs of Averaged Perceptron training, collapsed to one weight per
  feature, not pruned (33,846 features and 15,585 known words) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 96.53% on IAHLTwiki (precision 96.51%, recall
  96.54%), 96.85% on IAHLTknesset
- **Boundary F1 (held-out)**: 98.75% on IAHLTwiki, 98.86% on IAHLTknesset
- **File size**: ~1.3 MB

### hebrew_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, `WD1`, `KW1` and `KW2`, 40
  epochs
- **Word F1 (held-out)**: 96.63% on IAHLTwiki, 97.02% on IAHLTknesset
- **Tagged Word F1 (held-out)**: 89.75% on IAHLTwiki, 91.48% on
  IAHLTknesset
- **File size**: ~3.8 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#hebrew_posmodel)

Looking the known words up takes time. On `resources/tel_aviv.txt`, and without
loading the model, `hebrew.model` takes 1.38 times the instructions of the same model
without its `KW1` and `KW2` features, and `hebrew_pos.model` 1.22 times.

## Build the Models

These steps make `hebrew.model` and `hebrew_pos.model` from the treebanks, the same
files as the bundled ones. Paste the commands into one shell, from the top: later ones
use the variables that earlier ones set. All the files they make go to `data/hebrew`,
which git ignores. The two trainings of step 4 use about 130 MB and 200 MB of memory.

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

This fetches UD Hebrew-IAHLTwiki and UD Hebrew-IAHLTknesset, from UD release r2.19:

```sh
wiki=$(bash scripts/corpus/download_udtreebank.sh -l he -o data/hebrew)
knesset=$(bash scripts/corpus/download_udtreebank.sh -l he-knesset -o data/hebrew)
```

### 3. Make the Corpus

The corpus is the train splits of both. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) mends the ranges and changes some of
the numbers (see [Numbers](#numbers)), and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one line:

```sh
litsea corpus convert "$wiki" "$knesset" data/hebrew/converted.tsv
litsea corpus augment -l hebrew data/hebrew/converted.tsv data/hebrew/augmented.tsv
litsea corpus join data/hebrew/augmented.tsv data/hebrew/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l hebrew --epochs 40 --tag-free data/hebrew/corpus.tsv data/hebrew/hebrew.model
litsea train -l hebrew --pos --epochs 40 --stage2-features full data/hebrew/corpus.tsv data/hebrew/hebrew_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo 'צה"ל הוקם בשנת 1948.' | litsea segment data/hebrew/hebrew.model
echo 'הילדים הלכו לבית הספר.' | litsea segment data/hebrew/hebrew_pos.model
```

## License of the Training Data

UD Hebrew-IAHLTwiki and UD Hebrew-IAHLTknesset are both licensed under CC BY-SA 4.0.
The sentences of the first come from Wikipedia, those of the second from the records of
the Knesset, whose own rights are not equally clear for all of them, so only sentences
of the first are in this repository. See
[License](../license.md#hebrew-training-data-cc-by-sa-40).

## Example

```sh
echo 'צה"ל הוקם בשנת 1948.' | litsea segment ./models/hebrew.model
# צה"ל   הוקם   ב שנת   1948 .

echo 'הילדים הלכו לבית הספר.' | litsea segment ./models/hebrew_pos.model
# ה/DET ילדים/NOUN  /X הלכו/VERB  /X ל/ADP בית/NOUN  /X ה/DET ספר/NOUN ./PUNCT
```
