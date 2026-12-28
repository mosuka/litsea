# Russian

Litsea supports Russian (русский) word segmentation and POS tagging, trained
on two treebanks of Universal Dependencies r2.19 (issue #467). The language
is `Language::Russian`, named `russian` or, by its ISO 639-1 code, `ru`. It
is the first language of Litsea written in the Cyrillic script.

Russian is written with spaces between words, so most boundaries are given.
The model decides the others, around punctuation: which periods belong to an
abbreviation (`ул.`, `г.`), and which hyphens and commas are inside a word
(`кто-то`, `из-за`, `1,5`). No token of the treebanks is a contraction of
several words.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD Russian-GSD | Wikipedia | 3,850 | 74,900 |
| UD Russian-Taiga, books | Encyclopedias, books on language and literature | 46,826 | 888,475 |
| UD Russian-Taiga, children's books | Fiction | 56,619 | 662,767 |
| UD Russian-Taiga, short texts | Reviews, questions and answers, social media, news, stories | 15,477 | 168,209 |

The poems of Taiga are left out for their terms of use, and so is UD
Russian-Poetry (see [below](#license-of-the-training-data)). UD Russian-PUD
(news, Wikipedia) has only a test split, which is used for scoring.

## Where the Treebanks Differ

GSD and Taiga do not cut and tag alike. Most of the training text is from
Taiga, so the models mostly follow it:

| | GSD | Taiga |
|-|-----|-------|
| Period of an abbreviation that ends a sentence (`1990 г.`) | Cut off | Kept in the word |
| Ranges (`10-15`) | Mostly one word | Mostly three words |
| `который` | `PRON` | `DET` |
| `как`, most frequent tag | `ADP` | `SCONJ` |

The [Russian guidelines of UD](https://universaldependencies.org/ru/index.html)
cut the period off, as GSD does. The models mostly keep it, as Taiga does: of
37 sentences that end with an abbreviation in the test splits of GSD, Taiga
and PUD and the dev splits of GSD and the books, `russian.model` keeps the
period in the word in 32.

`т.е.` and `т.д.` are two words in the treebanks, also without a space: `т.`
and `е.`. The training corpus has 786 of them, all cut after `т.`.

## Abbreviations

The period that ends a sentence inside a line is cut from its word, and
initials and abbreviations of places, addresses, titles and currencies, such
as `г.`, `о.`, `ул.`, `просп.`, `проф.` and `руб.`, keep theirs. Sentences for
23 of them are added to the training corpus (see [Preparing a
Corpus](../training-guide/preparing-corpus.md#abbreviations)). In articles of
the Russian Wikipedia, 654 places with one of them between a word and a name
were looked at: `russian.model` keeps the period in all of them and
`russian_pos.model` in 652.

A model sees only the three characters before the period, so some words that
end like one of these abbreviations keep their period too when they end a
sentence inside a line: `груб.` and `труб.` (`руб.`), `эпос.` (`пос.`),
`катастроф.` (`проф.`), `каскад.` (`акад.`). `russian_pos.model` cuts it in the
first two. In 10,011 articles of the Russian Wikipedia, `пос.` stands before a
capitalized word 136 times and a word such as `эпос` ends a sentence 9 times;
for `проф.` it is 104 against 22, for `руб.` 52 against 12, for `долл.` 234
against 71 and for `акад.` 32 against 29.

Counted the same way, the words are more frequent than `стр.`, `рис.` and
`ген.` (`оркестр`, `Борис`, `Карфаген`; 63 against 27, 40 against 17 and 99
against 4), and `тел.` is a word itself ("of bodies"). No sentences are added
for these four, and they lose their period before a name. `стр.` loses it
before a number too (`стр. 5`), and `рис.` mostly keeps it there. `им.`
(`имени`, "named after") is also the pronoun "to them", which ends sentences.
Of 331 places in those articles where it stands between a word and a name,
`russian.model` keeps the period in 189 and `russian_pos.model` in 254. A
[user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with
those abbreviations keeps them whole.

## Hyphens and Numbers

Most of the other errors are at hyphens, which the treebanks treat
differently: `Кто-то` and `из-за` are kept whole, and `russian.model` cuts
`рок-группа` into three words, which `russian_pos.model` keeps as one. Numbers
with a sign inside can be cut too, such as `20:7` and `2011/12`, and so can a
number from its unit: `180см` is cut and `5кг` is not. The treebanks have both
forms of each.

Of 1,691 numbers with a decimal comma or a point (`1,5`, `205,1`, `31.52`) in
articles of the Russian Wikipedia, `russian.model` keeps 1,649 whole and
`russian_pos.model` 1,668. Of those with a comma that the test splits write as
one word, `russian.model` keeps 6 of 7 in GSD, 9 of 9 in Taiga and 9 of 9 in
PUD.

## Typography

GSD writes the quotation marks as two grave accents and as `&#39;&#39;`, the
character references of two apostrophes, both left over from a conversion, and
both treebanks write most dashes as `--`. Running text has guillemets, or `"`,
and a dash. So `litsea corpus augment` rewrites half of the training
sentences, each in one of three styles:

| Style | Quotation marks | Dash | |
|-------|-----------------|------|-|
| `angle` | `«` `»` | `—` | |
| `nbsp` | `«` `»` | `—` | A no-break space (U+00A0) before the dash |
| `straight` | `"` `"` | `–` | |
| `curly` | `“` `”` | `—` | For scoring only |
| `low` | `„` `“` | `—` | For scoring only |

All of them write `…` for `...`. A segmentation model trained on GSD alone
scores 98.62% on its dev split in the `angle` style, and 99.61% with the
rewriting (10 epochs). With both treebanks the score is 99.12% to 99.14%, on
the split as it is and in each of the five styles.

`№` and the combining stress mark (U+0301) are in no class of their own.

## Character Types

Russian uses English's seven codes and the character types of French, with
the Cyrillic letters in the classes of the Latin ones: uppercase in `U`,
lowercase in `A` (`cyrillic_char_type_id` in
`litsea/src/language/cyrillic.rs`). The ranges are those of the Unicode
blocks Cyrillic and Cyrillic Supplement, so they have the letters of the
other languages written in Cyrillic too.

With English's types, where every Cyrillic letter is in `O`, the Word F1 was
0.50 points lower on social media (standard error 0.27) and 0.10 on the
reviews (0.05), and level elsewhere, and the initials before a name stayed
whole in 796 of 864 cases instead of all. Classes that tell Cyrillic letters
from Latin ones gained 0.09 points on GSD (0.05) and 0.22 on social media
(0.13), and lost 0.07 on the reviews (0.05).

## How the Settings Were Chosen

The settings were chosen on the dev splits of GSD and Taiga and on sentences
held out of the train split of Taiga, whose dev split has no stories,
reviews, or questions and answers. A difference is given with the standard
error of the paired difference over the sentences (SE). The test splits were
used only to score the bundled models.

### Which Texts

POS, Tagged Word F1, with the `full` feature set and 20 epochs. Half of the
sentences of these corpora are rewritten as in the final one, but no text is
repeated, no sentences are added for abbreviations and none are joined. The
dev split of Poetry is used for scoring only:

| Trained on | GSD | Stories | Reviews | Questions | Social media | Poetry | Size |
|------------|----:|--------:|--------:|----------:|-------------:|-------:|-----:|
| GSD | 94.36% | 87.95% | 83.77% | 84.51% | 69.50% | 80.11% | 3.0 MB |
| and the short texts of Taiga | 93.49% | 93.31% | 93.81% | 93.02% | 87.43% | 88.47% | 6.0 MB |
| and the children's books of one author, Lidia Charskaya | 93.04% | 94.46% | 93.93% | 93.52% | 88.07% | 90.81% | 8.1 MB |
| **and all books** | 93.64% | 95.78% | 94.40% | 93.97% | 86.35% | 92.92% | 17.9 MB |

Taiga lowers the score on GSD, whose tags differ, and raises it on every
other text. All books against those of one author gain 1.32 points on the
stories (SE 0.29), 0.48 on the reviews (0.16) and 0.44 on the questions
(0.16), and lose 1.72 on social media (0.54).

The books have few numbers: 38 with a decimal comma or point in 1.55 million
words, against 122 in the 74,900 words of GSD. So the corpus has the books
once, the short texts three times and GSD three times. At 10 epochs, this gains
0.29 points on GSD (SE 0.09), 0.27 on the reviews (0.09) and 3.89 on social
media (0.94), changes the stories, the questions and Poetry by 0.12 or less,
and loses 0.65 on 79 sentences of news (0.30). The model keeps 1,649 of the
1,691 decimals of Wikipedia whole instead of 1,570.

The children's books come before the other books. With the two the other way
round, a segmentation model trained for 10 epochs on the whole corpus kept
1,411 of those decimals whole instead of 1,635.

### Segmentation

Word F1, on the final corpus without the held-out sentences. The books,
stories, reviews and questions are scored with up to five sentences per line:

| Templates | Epochs | GSD | Books | Children's books | Stories | Reviews | Questions | Social media | Poetry | Size |
|-----------|-------:|----:|------:|-----------------:|--------:|--------:|----------:|-------------:|-------:|-----:|
| Base only | 10 | 98.95% | 99.95% | 99.65% | 99.57% | 99.25% | 99.35% | 93.63% | 99.81% | 174 KB |
| With `TW` | 5 | 99.13% | 99.89% | 99.73% | 99.57% | 99.51% | 99.32% | 91.90% | 99.86% | 574 KB |
| With `TW` | 10 | 99.12% | 99.96% | 99.73% | 99.64% | 99.57% | 99.39% | 93.54% | 99.86% | 615 KB |
| **With `TW`** | **20** | 99.14% | 99.96% | 99.73% | 99.72% | 99.59% | 99.44% | 93.70% | 99.89% | 645 KB |
| With `TW` and `QW` | 10 | 99.16% | 99.96% | 99.88% | 99.64% | 99.56% | 99.49% | 93.84% | 99.87% | 1.18 MB |
| With `TW` and `WC` | 10 | 99.15% | 99.96% | 99.73% | 99.57% | 99.47% | 99.40% | 93.93% | 99.89% | 620 KB |

`TW` was 0.32 points above the base templates on the reviews (SE 0.09) and
0.16 on GSD (0.06), and kept more of the abbreviations (326 of 384 titles
before a name, against 244). `QW` on top of it gained 0.09 points on the
questions (SE 0.04) and 0.30 on social media (0.17), for a model twice as
large. `WC` gained 0.38 points on social media (0.14) and lost 0.10 on the
reviews (0.05). 20 epochs were chosen on an earlier version of the corpus,
with fewer sentences for abbreviations, where they gained 0.14 points on the
reviews (SE 0.06). On this one they are 0.15 points above 10 on social media
(0.12) and 0.08 or less elsewhere.

### POS Tagging

Tagged Word F1, on the final corpus without the held-out sentences:

| Stage-2 features | Epochs | GSD | Books | Children's books | Stories | Reviews | Questions | Social media | Poetry | Size |
|------------------|-------:|----:|------:|-----------------:|--------:|--------:|----------:|-------------:|-------:|-----:|
| `balanced` | 10 | 93.22% | 96.51% | 96.59% | 94.79% | 94.08% | 93.23% | 85.66% | 92.80% | 16.9 MB |
| `full` | 10 | 93.86% | 97.69% | 96.75% | 95.70% | 94.51% | 94.01% | 86.41% | 92.88% | 17.1 MB |
| **`full`** | **20** | 93.78% | 97.64% | 96.83% | 95.75% | 94.51% | 94.12% | 87.55% | 92.95% | 18.3 MB |

`full` was above `balanced` by 0.63 points on GSD (SE 0.13), 0.91 on the
stories (0.26) and 0.77 on the questions (0.14), and 20 epochs above 10 by
1.14 on social media (0.40). On 79 sentences of news, which are not in the
table, 20 epochs were 0.57 points below 10 (0.29).

## Pre-trained Models

Both models are trained on the train splits above (122,772 sentences), the
short texts and GSD three times, with 780 sentences added for abbreviations
and some sentences joined into one line (124,421 lines), and scored on the
test splits with `litsea evaluate`, space tokens excluded from scoring.
"Rule" splits at spaces and around each punctuation or symbol character,
without a model. "Joined" is the Word F1 of `russian.model` with up to five
sentences per line. The models are not trained on the last three sets.

| Test split | Sentences | Rule | `russian.model` Word F1 | Joined | `russian_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|------------------------:|-------:|----------------------------:|---------------:|
| GSD | 601 | 89.69% | 99.28% | 99.25% | 99.47% | 94.31% |
| GSD, `angle` style | 601 | 97.83% | 99.28% | 99.25% | 99.47% | 94.32% |
| Taiga | 1,217 | 92.58% | 99.23% | 99.24% | 99.33% | 94.23% |
| Taiga, books | 336 | 91.16% | 99.71% | 99.71% | 99.82% | 96.00% |
| Taiga, social media | 805 | 92.69% | 98.88% | 98.90% | 98.99% | 93.37% |
| Taiga, poems | 68 | 97.85% | 99.86% | 99.86% | 100.00% | 92.81% |
| PUD | 1,000 | 97.99% | 99.56% | 99.55% | 99.62% | 95.50% |
| Poetry | 728 | 94.44% | 99.76% | 99.78% | 99.82% | 93.87% |

The books of the Taiga test split are other chapters and articles of books
that its train split has too, so their row does not tell how the models do on
a new book.

The GSD test split is in `resources/eval/` (`russian_gsd_test.tsv`). The
others are not (see [below](#license-of-the-training-data)). These commands
rebuild that of Taiga and score the models on it:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l ru-taiga -o /tmp)
test="${train%-train-a.conllu}-test.conllu"
litsea corpus convert "$test" /tmp/russian_test.tsv
litsea evaluate models/russian.model /tmp/russian_test.tsv
litsea evaluate models/russian_pos.model /tmp/russian_test.tsv
```

### russian.model

- **Training corpus**: the two train splits without the poems, half of the
  sentences rewritten, sentences added for abbreviations, some sentences
  joined (124,421 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and `TW`, 20 epochs
  of Averaged Perceptron training, collapsed to one weight per feature, not
  pruned (23,964 features) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.28% on GSD (precision 99.25%, recall 99.30%),
  99.23% on Taiga
- **Boundary F1 (held-out)**: 99.68% on GSD, 99.67% on Taiga
- **File size**: ~675 KB

### russian_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 20 epochs
- **Word F1 (held-out)**: 99.47% on GSD, 99.33% on Taiga
- **Tagged Word F1 (held-out)**: 94.31% on GSD, 94.23% on Taiga
- **File size**: ~18.6 MB, the largest of the bundled models, for the words of
  the books: its lexicon has 174,718 entries. Training it took 33.6 GB of
  memory
- **Details**: see [Pre-trained Models](../pre-trained-models.md#russian_posmodel)

## Build the Models

These steps make `russian.model` and `russian_pos.model` from the treebanks, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/russian`, which git ignores. The two trainings of step 4 use about 18.8
GB and 33.6 GB of memory.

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

This fetches UD Russian-GSD and UD Russian-Taiga, from UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l ru -o data/russian)
taiga=$(bash scripts/corpus/download_udtreebank.sh -l ru-taiga -o data/russian)
```

### 3. Make the Corpus

The corpus is the train splits of the two treebanks. The three `awk` commands
take from Taiga the children's books, the other books, and the short texts
without the poems (see [License of the Training
Data](#license-of-the-training-data)). The books come once, and then the short
texts and GSD three times each, since the books have few numbers. [`litsea
corpus augment`](../litsea-cli/corpus.md#corpus-augment) rewrites half of the
sentences in a typeset style (see [Typography](#typography)) and adds sentences
for abbreviations, and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# genre = fiction-kids/' \
  "${taiga%a.conllu}"[a-e].conllu > data/russian/kids.conllu
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# genre = nonfiction-academic-encycl/' \
  "${taiga%a.conllu}"[a-e].conllu > data/russian/books.conllu
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# genre = (fiction-kids|nonfiction-academic-encycl|poetry)/' \
  "${taiga%a.conllu}"[a-e].conllu > data/russian/short.conllu
litsea corpus convert data/russian/kids.conllu data/russian/books.conllu data/russian/short.conllu \
  data/russian/short.conllu data/russian/short.conllu "$gsd" "$gsd" "$gsd" data/russian/converted.tsv
litsea corpus augment -l russian data/russian/converted.tsv data/russian/augmented.tsv
litsea corpus join data/russian/augmented.tsv data/russian/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l russian --epochs 20 --tag-free data/russian/corpus.tsv data/russian/russian.model
litsea train -l russian --pos --epochs 20 --stage2-features full data/russian/corpus.tsv data/russian/russian_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Кто-то пришёл из-за угла. Она жила на ул. Ленина." | litsea segment data/russian/russian.model
echo "«Да», — сказал он." | litsea segment data/russian/russian_pos.model
```

## License of the Training Data

UD Russian-GSD and UD Russian-Taiga are licensed under CC BY-SA 4.0. Most of
the books of Taiga are by authors of the 20th and 21st centuries, and no
statement on their permission was found. The poems of Taiga and UD
Russian-Poetry are from the Russian National Corpus, whose texts are for
non-commercial use only, so they are not in the training data. Only the test
split of GSD, whose text is from Wikipedia, is in this repository. See
[License](../license.md#russian-training-data-cc-by-sa-40).

## Example

```sh
echo "Кто-то пришёл из-за угла. Она жила на ул. Ленина." | litsea segment ./models/russian.model
# Кто-то   пришёл   из-за   угла .   Она   жила   на   ул.   Ленина .

echo "«Да», — сказал он." | litsea segment ./models/russian_pos.model
# «/PUNCT Да/PART »/PUNCT ,/PUNCT  /X —/PUNCT  /X сказал/VERB  /X он/PRON ./PUNCT
```
