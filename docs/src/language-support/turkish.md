# Turkish

Litsea supports Turkish (Türkçe) word segmentation and POS tagging, trained on four
treebanks of Universal Dependencies r2.19 (issue #476). The language is
`Language::Turkish`, named `turkish` or, by its ISO 639-1 code, `tr`.

Turkish is written with spaces between words, and most of its endings are a part of
their word: `evlerimizde` (in our houses) is one. But the forms of "to be" and the
`ki` of `evdeki` (the one in the house) are words of their own, and are written
together with the word before them: `güzeldi` (was beautiful) is `güzel` and `di`.
Many other words end with the same letters, and the model decides where they are a
word.

| Treebank | Text | Used | Sentences | Words |
|----------|------|------|----------:|------:|
| UD Turkish-BOUN | News, biographies, essays, magazines, instructions | Train split | 7,803 | 99,589 |
| UD Turkish-Tourism | Reviews of hotels and restaurants by customers | Train split | 15,422 | 77,278 |
| UD Turkish-FrameNet | Example sentences written by native speakers | All splits | 2,696 | 19,397 |
| UD Turkish-PUD | News, translated from other languages | The news (`sent_id` starting with `n`) | 500 | 8,212 |

The numbers are those after the words are cut [in one way](#one-way-to-cut).

## What Is a Word

- A form of the **copula** ("to be") after a noun, an adjective, `var` or `yok` is a
  word: `güzel` and `di` (was beautiful), `başarılı` and `ydı` (was successful), `yok`
  and `muş` (it is said that there was none), `memnun` and `um` (I am pleased). So it is
  after a verb that is used as a noun: `yapmak` and `tır` (is to do). But `yoksa`
  (otherwise), `öyleyse` (then), `nedense` (somehow) and `neredeyse` (almost) are one word.
- After the tense of a **verb**, it is an ending: `geliyordu` (was coming), `gelirken`
  (while coming), `olsaydı` (if it had been), `gelmiştir` (has come). The words for "not"
  and for a question keep it too: `değildi` (was not), `mıydı` (was it?).
- After a **time**, `-dır` is an ending that means "for": `yıllardır` (for years).
- **`ki`** after a place, a time or an owner is a word, with its own endings: `evde` and
  `ki` (the one in the house), `önce` and `ki` (the previous one), `evde` and `kiler`
  (those in the house). `öteki` (other) and `çünkü` (because) are one word.
- All **other endings** stay in their word: `evlerimizde`, `yapamadım`. So do those
  after an apostrophe: `Türkiye'nin`, `1453'te`.
- **`de`** and **`da`** (too), and the question word **`mi`**, are written after a space,
  and are words: `sen de`, `geldi mi`.
- An **ordinal** and an **abbreviation** keep their period: `19. yüzyıl`, `II. Mehmed`,
  `Dr. Ali`, `vb.`
- A **number** is one word with its marks, its percent sign and its ending: `1,5`,
  `1.250`, `%50`, `%50'si`.
- A **hyphen** is a word of its own, and so is the mark of a range: `İstanbul`, `-`,
  `Ankara`; `1939`, `-`, `1945`.

## One Way to Cut

The treebanks do not agree on the first three points. UD Turkish-BOUN itself cuts the
same form in its train split and mostly not in the others:

| Form | Cut in the train split | Dev split | Test split |
|------|-----------------------:|----------:|-----------:|
| `-ken` after a verb (`gelirken`) | 86% | 14% | 11% |
| `-sa` after a verb (`olsa`) | 84% | 18% | 0% |
| `-ki` (`evdeki`) | 91% | 56% | 40% |

UD Turkish-FrameNet and UD Turkish-Tourism cut none of them: `güzeldi` is one word
there. So `litsea corpus convert` takes `-l turkish`, which cuts all of them as
[above](#what-is-a-word). That is what the guidelines of Universal Dependencies for
Turkish say about the copula, and what UD Turkish-PUD does.

The spelling does not tell the forms apart: `fiyatı` (its price) ends like a noun with a
copula. The command reads the features of each word in the CoNLL-U file for this, which
a corpus no longer has, so it has to be done here and not in a later step. It also

- joins an ordinal, an abbreviation or a number that a treebank cuts at its mark, and
  cuts compounds with a hyphen
- attaches the punctuation of FrameNet and Tourism, which have a space around each mark
- gives `de`, `ki`, `ise`, `olarak`, `var` and `yok` the tag that they mostly have in BOUN
- leaves out sentences with a word such as `gibiydi` that the treebank has not analyzed,
  or for which it has the analysis of another word: 51 of Tourism and two of FrameNet

In the train split of BOUN, 1,675 boundaries between two letters or digits go away and
506 are new. In Tourism 6,677 are new, and in FrameNet 190.

Two segmentation models trained on BOUN alone show what this changes, on the 979
sentences of its dev split:

| Trained on | Word F1, cut in one way | Word F1, as released |
|------------|------------------------:|---------------------:|
| The train split as released | 96.13% | 96.64% |
| **The train split cut in one way** | 99.19% | 97.23% |

## Words That Are Written Together

In the training data, 8,761 of the 161,758 strings of letters and digits between two
spaces or marks are two words or more. This is what is written after another word:

| Ending | Places | Most frequent |
|--------|-------:|---------------|
| `-dı`, `-ydı` (was) | 6,910 | `güzel`+`di`, `iyi`+`ydi`, `yok`+`tu` |
| `-ki` (the one in, of) | 796 | `arasında`+`ki`, `önce`+`ki`, `bugün`+`kü` |
| `-dır` (is) | 603 | `var`+`dır`, `yok`+`tur`, `önemli`+`dir` |
| `-ım`, `-sın`, `-ız` (am, are) | 258 | `memnun`+`um`, `memnun`+`uz`, `kararsız`+`ım` |
| `-mış`, `-ymış` (is said to be) | 56 | `var`+`mış`, `yeri`+`ymiş` |
| `-sa`, `-ysa` (if it is) | 50 | `var`+`sa`, `caiz`+`se`, `yerinde`+`yse` |
| `-ken`, `-yken` (while it is) | 34 | `yok`+`ken`, `çocuk`+`ken` |

Most of the first are from the reviews of Tourism.

### Known Words

Whether `di` is a word depends on what is before it: `güzeldi` is `güzel` and `di`, and
`geldi` (came) is one word. The templates of most languages read three letters to each
side of a gap. `KW1` and `KW2`, made for Hebrew, look the parts of the whole string up in
the words of the training data, which the models carry: the 40,412 of `turkish.model`
are in the section `[words]` of the [model file](../advanced/model-file-format.md), and
`turkish_pos.model` uses its lexicon (see [Feature
Extraction](../algorithm/feature-extraction.md#language-specific-features)).

On [held-out sentences](#how-the-settings-were-chosen), the two templates raised the
share of the boundaries between two letters that the model finds from 81% to 85% in UD
Turkish-BOUN, from 85% to 90% in the news of UD Turkish-PUD, and from 72% to 78% in UD
Turkish-Kenet, which is not in the training data.

### Errors That Are Left

- After a word that is not in the training data, a copula is often left at the word:
  `manastırdır` (is a monastery) stays whole in `Burası bir manastırdır.`
- Some forms of verbs look like a noun with a copula: `almaktaydı` (was buying) is cut
  into `almakta` and `ydı`.
- After a noun, an ending of a person can also mean its owner. `öğretmenim` is "my
  teacher" or "I am a teacher", and stays whole in `Ben öğretmenim.`
- A copula after an apostrophe, as in `Hanım'dı`, is not cut off.
- `vardı` is mostly `var` and `dı` (there was), and is cut so where it is one word, too:
  in `Eve vardı.` (arrived at home) as in `Evde su vardı.` (there was water at home).
- An adjective that looks like a verb with its copula is left whole, even if the training
  data cut it: `sıcaktı` (was hot) in `Hava sıcaktı.` ends as `olacaktı` (would be) does,
  and `yakındı` (was near) in `Merkeze yakındı.` as `bulundu` (was found) does.
- Two words that lost the space between them stay one word if the second starts with a
  capital: `vererekTürkiye`. The models used to cut most of them, and with them names such as
  `PlayStation`, which are far more frequent (issue #599; see [Capitals Inside a
  Word](overview.md#capitals-inside-a-word)).

## Quotation Marks and Apostrophes

The treebanks mostly write the ASCII apostrophe before the ending of a name
(`Ankara'da`) and the ASCII quotation mark. Other text has curly ones (`Ankara’da`,
`“Evet”`). The segmenter reads both as the ASCII ones, and returns the words with the
marks that they have in the text. Without this, the Word F1 on held-out sentences with
curly marks was 0.2 to 0.4 points lower.

## Abbreviations, Ordinals and Numbers

Turkish writes a period after an ordinal, a comma before the decimals, a period before
the thousands, and the percent sign before the number. The treebanks have few of these:
UD Turkish-BOUN has six percentages in its train split and one decimal with a comma, and
its ordinals stand mostly before a word in lower case. A model that is trained on several
sentences per line then takes the period of `Prof.` for the end of a sentence. `litsea
corpus augment -l turkish` adds what is missing, to the corpus of BOUN alone:

- 20 sentences for each abbreviation of a table, 4,920 in all with those that show the
  end of a sentence: ordinals (`1.`, `II.`), initials (`A.`), titles (`Prof.`, `Doç.`),
  units (`km.`), companies (`A.Ş.`), and words such as `vb.` (and so on), `örn.` (for
  example) and `bkz.` (see). For `d.` (born), `ö.` (died), `M.Ö.` (BC) and a few others,
  half of them are in brackets before a number: `(d. 1923)`.
- Half of the integers that stand alone, 322, are written in another form (`--numbers`):
  as a decimal (`7,3`), with thousands (`7.315`), as a percentage (`%7`, `%7,3`), also in
  brackets, as a time (`7:31`, `7.31`) or as a range (`7-9`). Numbers of four digits, which
  are mostly years, become ranges or dates (`12.05.1923`).

These are shares of the places that are cut right in paragraphs of the Turkish
Wikipedia. "Without" is a segmentation model whose corpus was only joined with [`litsea
corpus join`](../litsea-cli/corpus.md#corpus-join). Both are means for three seeds of the
random choices. Up to 200 places of each kind were read, three times:

| Places | Without | With |
|--------|--------:|-----:|
| An ordinal before a word in lower case: `19. yüzyıl` | 86.4% | 98.9% |
| An ordinal before a capital letter: `1. Dünya Savaşı` | 21.9% | 92.9% |
| A Roman ordinal: `II. Mehmed` | 7.8% | 99.6% |
| An initial: `A. Kaya` | 2.8% | 93.4% |
| `M.Ö.`, `A.Ş.`, `T.C.` | 30.4% | 98.1% |
| `Prof.`, `örn.`, `bkz.`, `km.` | 0.3% | 100.0% |
| `vb.` | 23.7% | 100.0% |
| `(d. 1923)` | 5.8% | 100.0% |
| A decimal with a comma: `1,5` | 66.4% | 92.3% |
| A percentage: `%50` | 76.3% | 99.2% |
| The end of a sentence inside a line | 100.0% | 100.0% |

On the [held-out sentences](#how-the-settings-were-chosen), which have few of these forms,
the Word F1 of the models "With" was 0.03 points lower on UD Turkish-BOUN and 0.05 on UD
Turkish-Kenet, and 0.01 higher on the news of UD Turkish-PUD (means for the three seeds).

## Character Types

Turkish uses the seven codes of French (`latin_char_type_id`): the dotted and the
dotless i are letters by their case, as are `ç`, `ğ`, `ö`, `ş` and `ü`, and those with a
circumflex. English's types, or a code of its own for the vowels, which the forms of the
endings depend on, changed the scores on held-out sentences by less than the noise.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words)
applies where it is the whole string between two spaces or marks, as in English. The
words also count as known for `KW1` and `KW2`, so the model finds a copula after them more
often, but not always: in `Bu bir podcastti.` (this was a podcast), `turkish_pos.model`
cuts `podcastti` into `podcast` and `ti` only if `podcast` is registered, and in `Bu bir
vlogdu.`, both models leave `vlogdu` whole even if `vlog` is.

The apostrophe before the ending of a name is a mark, so a registered name is cut off
from its ending: `Litsea'nin` (of Litsea) becomes `Litsea` and `'nin`, while the model
alone keeps such a word whole, as the treebanks do. On the held-out sentences of BOUN,
with the 346 names registered that the training data do not have, this happened in 146
places, and the Word F1 fell from 99.15% to 97.42%. Register names where you want to find
them without their endings, or register the forms with an ending too: the longest one
that fits is used.

## How the Settings Were Chosen

The settings were chosen on three sets of sentences that the models had not been
trained on, cut in one way as the training data:

- the dev split of UD Turkish-BOUN: 979 sentences, 12,220 words, 187 boundaries between
  two letters
- half of the news of UD Turkish-PUD: 250 sentences, 4,186 words, 72 such boundaries. The
  other half was in the training data for this, and the bundled models are trained on
  both
- every third sentence of UD Turkish-Kenet, the examples of a dictionary: 6,163 sentences,
  59,636 words, 1,172 such boundaries. No model is trained on this treebank

Paragraphs of the Turkish Wikipedia were used as well. The test split of BOUN and the
Wikipedia half of PUD were used only to score the bundled models. SE is the standard
error of the paired difference over the sentences.

### Segmentation

Word F1 and "Found", the share of the boundaries between two letters that the model
finds, as means over three seeds of the random choices in the corpus:

| Templates | Epochs | BOUN | Found | PUD news | Found | Kenet | Found | Size |
|-----------|-------:|-----:|------:|---------:|------:|------:|------:|-----:|
| `TW` | 10 | 99.07% | 81% | 99.36% | 85% | 98.91% | 72% | 0.25 MB |
| `TW` and `WD1` | 10 | 99.11% | 82% | 99.36% | 85% | 98.97% | 72% | 0.35 MB |
| `TW` and `KW` | 5 | 99.13% | 84% | 99.39% | 90% | 99.05% | 76% | 0.65 MB |
| **`TW` and `KW`** | **10** | 99.13% | 85% | 99.38% | 90% | 99.10% | 78% | 0.67 MB |
| `TW` and `KW` | 20 | 99.14% | 87% | 99.45% | 90% | 99.11% | 79% | 0.69 MB |
| `TW`, `KW` and `QW` | 10 | 99.16% | 87% | 99.48% | 90% | 99.12% | 79% | 0.86 MB |

- `KW1` and `KW2` find more of the boundaries on all three sets. In the Word F1 this
  hardly shows, since there are so few of them: it was level on BOUN (three seeds, +0.01 to
  +0.14 points, SE 0.08 to 0.09) and 0.16 to 0.22 points higher on Kenet (SE 0.04).
- `WD1` alone, which Persian and Indonesian use, gained much less than `KW1` and `KW2`.
- `QW` and 20 epochs were at most 0.10 points higher than the settings in bold, and `QW` makes
  the model a quarter larger.
- Of the boundaries that the model sets between two letters, 90% are right on BOUN, 93% on
  PUD and 90% on Kenet. Without `KW1` and `KW2`, 92%, 98% and 90% of a smaller number are.

### POS Tagging

Tagged Word F1, for one seed:

| Templates | Stage-2 features | Epochs | BOUN | PUD news | Kenet | Size |
|-----------|------------------|-------:|-----:|---------:|------:|-----:|
| `TW` and `KW` | `fast` | 10 | 89.01% | 83.19% | 84.33% | 4.30 MB |
| `TW` and `KW` | `balanced` | 10 | 89.17% | 83.04% | 84.62% | 4.21 MB |
| `TW` and `KW` | `full` | 5 | 89.73% | 83.14% | 84.89% | 4.07 MB |
| **`TW` and `KW`** | **`full`** | **10** | 89.91% | 83.33% | 85.07% | 4.45 MB |
| `TW` and `KW` | `full` | 20 | 89.96% | 83.21% | 85.18% | 4.77 MB |
| `TW` | `full` | 10 | 89.86% | 83.32% | 84.85% | 4.42 MB |
| `TW` and `WD1` | `full` | 10 | 89.91% | 83.30% | 84.93% | 4.54 MB |

`full` was 0.74 points above `balanced` on BOUN (SE 0.17) and 0.44 on Kenet (SE 0.07), and
level with it on the news of PUD. 20 epochs gained 0.12 points on Kenet (SE 0.04) and nothing
on the other two. `KW1` and `KW2` gained 0.22 points on Kenet (SE 0.04), and were level on
the other two.

PUD and Kenet have the lower scores of texts that the training data have little of, or
nothing. Kenet, like Tourism and FrameNet, was also tagged by another team than BOUN and PUD.

### Treebanks

Tagged Word F1 with less of the training data, as means over two seeds:

| Trained on | BOUN | PUD news | Kenet |
|------------|-----:|---------:|------:|
| BOUN | 89.76% | 82.84% | 83.61% |
| BOUN and FrameNet | 89.88% | 82.78% | 84.37% |
| BOUN, FrameNet and PUD | 89.89% | 83.41% | 84.46% |
| BOUN, FrameNet and Tourism | 89.99% | 82.54% | 85.05% |
| **All four** | 89.90% | 83.29% | 85.09% |

UD Turkish-Penn, the largest treebank, is not used, and neither are Kenet, UD Turkish-GB
and UD Turkish-Atis, since it is not clear that their texts may be used in this way (see
[License](../license.md#turkish-training-data-cc-by-sa-40-and-cc-by-sa-30)). Without Penn, the
training data have few words and forms of business news.

## Running Text

How the bundled models cut paragraphs of the Turkish Wikipedia that were not used to
choose the settings. The places are found with patterns in the text itself, and were
not checked by hand:

| Places | Number | `turkish.model` | `turkish_pos.model` |
|--------|-------:|----------------:|--------------------:|
| The end of a sentence inside a paragraph: the mark is cut from the word | 83,259 | 100.0% | 100.0% |
| An ordinal before a word in lower case: one word | 2,812 | 98.4% | 99.1% |
| An ordinal before `Dünya`, `Lig` and other names: one word | 225 | 96.4% | 97.8% |
| A Roman ordinal: one word | 1,713 | 100.0% | 100.0% |
| An initial: one word | 937 | 98.1% | 90.7% |
| An abbreviation of the table, such as `vb.`: one word | 8,081 | 100.0% | 99.8% |
| A decimal with a comma: one word | 556 | 93.7% | 95.5% |
| A percentage: one word | 1,143 | 97.7% | 98.4% |
| A range such as `1939-1945`: three words | 4,246 | 98.1% | 98.2% |
| A name with an ending such as `Ankara'dan`: one word | 68,595 | 99.7% | 99.7% |
| `ki` after a name, as in `Ankara'daki`: cut before `ki` and nowhere else | 2,878 | 100.0% | 100.0% |

## Pre-trained Models

Both models are trained on the four treebanks: BOUN with the sentences and the numbers
[above](#abbreviations-ordinals-and-numbers) (12,723 sentences, some of them joined into
10,035 lines), and the others without them (18,618 sentences, 13,993 lines). They are
scored with `litsea evaluate`, space tokens excluded from scoring. "Rule" splits at spaces
and around each punctuation or symbol character, but for an apostrophe inside a word and
the marks inside a number, without a model. "Joined" is the Word F1 of `turkish.model` with
up to five sentences per line.

| Test sentences | Sentences | Rule | `turkish.model` Word F1 | Joined | `turkish_pos.model` Word F1 | Tagged Word F1 |
|----------------|----------:|-----:|------------------------:|-------:|----------------------------:|---------------:|
| PUD, Wikipedia (the file in `resources/eval/`) | 500 | 95.75% | 99.43% | 99.45% | 99.57% | 83.88% |
| BOUN, test split | 979 | 96.37% | 99.27% | 99.25% | 99.33% | 90.26% |
| BOUN, test split as released | 979 | 96.16% | 97.60% | 97.57% | 97.65% | 88.17% |

The first two are cut in one way, as the training data are. The last one is not, and
counts every word against the models that the treebank cuts in another way there.

The boundaries between two letters, which neither a space nor a mark shows:

| Test sentences | Places | `turkish.model` found | Right | `turkish_pos.model` found | Right |
|----------------|-------:|----------------------:|------:|--------------------------:|------:|
| PUD, Wikipedia | 180 | 94% | 93% | 94% | 96% |
| BOUN, test split | 195 | 89% | 91% | 89% | 93% |

"Found" is the share of these places that the model cuts, and "Right" the share of its cuts
between two letters that are such a place.

The file in `resources/eval/` (`turkish_pud_wiki_test.tsv`) has the sentences of UD
Turkish-PUD that are from Wikipedia. These commands rebuild the test split of BOUN and score
the models on it:

```sh
boun=$(bash scripts/corpus/download_udtreebank.sh -l tr -o /tmp)
litsea corpus convert -l turkish "${boun%-train.conllu}-test.conllu" /tmp/turkish_test.tsv
litsea evaluate models/turkish.model /tmp/turkish_test.tsv
litsea evaluate models/turkish_pos.model /tmp/turkish_test.tsv
```

### turkish.model

- **Training corpus**: the train splits of UD Turkish-BOUN and UD Turkish-Tourism, UD
  Turkish-FrameNet and the news of UD Turkish-PUD, cut in one way, with sentences added for
  abbreviations, some numbers changed and some sentences joined (24,028 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates, `TW`, `KW1` and `KW2`, 10 epochs
  of Averaged Perceptron training, collapsed to one weight per feature, not pruned (9,798
  features and 40,412 known words) -- see [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.43% on the Wikipedia sentences of PUD (precision 99.40%,
  recall 99.46%), 99.27% on BOUN
- **Boundary F1 (held-out)**: 99.79% on the Wikipedia sentences of PUD, 99.72% on BOUN
- **File size**: ~682 KB

### turkish_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, `KW1` and `KW2`, 10 epochs
- **Word F1 (held-out)**: 99.57% on the Wikipedia sentences of PUD, 99.33% on BOUN
- **Tagged Word F1 (held-out)**: 83.88% on the Wikipedia sentences of PUD, 90.26%
  on BOUN
- **File size**: ~4.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#turkish_posmodel)

Looking the known words up takes time. On `resources/kutuk.txt`, and without loading the
model, `turkish.model` takes 1.45 times the instructions of the same model without its `KW1`
and `KW2` features, and `turkish_pos.model` 1.26 times.

## Build the Models

These steps make `turkish.model` and `turkish_pos.model` from the treebanks, the same
files as the bundled ones. Paste the commands into one shell, from the top: later ones
use the variables that earlier ones set. All the files they make go to `data/turkish`,
which git ignores. The two trainings of step 4 use about 250 MB and 440 MB of memory.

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

This fetches the four treebanks, from UD release r2.19:

```sh
boun=$(bash scripts/corpus/download_udtreebank.sh -l tr -o data/turkish)
framenet=$(bash scripts/corpus/download_udtreebank.sh -l tr-framenet -o data/turkish)
tourism=$(bash scripts/corpus/download_udtreebank.sh -l tr-tourism -o data/turkish)
pud=$(bash scripts/corpus/download_udtreebank.sh -l tr-pud -o data/turkish)
```

### 3. Make the Corpus

[`litsea corpus convert -l turkish`](../litsea-cli/corpus.md#corpus-convert) cuts the words
[in one way](#one-way-to-cut). For BOUN, [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) adds sentences for abbreviations and
changes some of the numbers (see [Abbreviations, Ordinals and
Numbers](#abbreviations-ordinals-and-numbers)), and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one line. Of
the others, FrameNet is used with all its splits, Tourism with its train split, and PUD
with its news, without the Wikipedia sentences that the models are scored on:

```sh
litsea corpus convert -l turkish "$boun" data/turkish/boun.tsv
litsea corpus augment -l turkish data/turkish/boun.tsv data/turkish/augmented.tsv
litsea corpus join data/turkish/augmented.tsv data/turkish/corpus1.tsv
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > data/turkish/pud_news.conllu
litsea corpus convert -l turkish "$(dirname "$framenet")"/*.conllu "$tourism" data/turkish/pud_news.conllu data/turkish/others.tsv
litsea corpus join data/turkish/others.tsv data/turkish/corpus2.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l turkish --epochs 10 --tag-free data/turkish/corpus1.tsv data/turkish/corpus2.tsv data/turkish/turkish.model
litsea train -l turkish --pos --epochs 10 --stage2-features full data/turkish/corpus1.tsv data/turkish/corpus2.tsv data/turkish/turkish_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment data/turkish/turkish.model
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment data/turkish/turkish_pos.model
```

## License of the Training Data

UD Turkish-BOUN, UD Turkish-FrameNet and UD Turkish-Tourism are licensed under CC BY-SA 4.0,
and UD Turkish-PUD under CC BY-SA 3.0. The texts of BOUN are from the Turkish National
Corpus, whose own terms were not read. Only the Wikipedia sentences of PUD are in this
repository. See [License](../license.md#turkish-training-data-cc-by-sa-40-and-cc-by-sa-30).

## Example

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
# Dün   evde ki   kitabı   okuyordum ,   çok   güzel di .

echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish_pos.model
# Dün/NOUN  /X evde/NOUN ki/PART  /X kitabı/NOUN  /X okuyordum/VERB ,/PUNCT  /X çok/ADV  /X güzel/ADJ di/AUX ./PUNCT
```

`güzeldi` (was beautiful) is two words, and `okuyordum` (I was reading) is one.
