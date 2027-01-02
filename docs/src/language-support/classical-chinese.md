# Classical Chinese

Litsea supports word segmentation and POS tagging of Classical Chinese
(文言, literary Chinese) as annotated in UD Classical_Chinese-Kyoto
(issue #334). The language is `Language::ClassicalChinese`, named
`classical_chinese` or, by its ISO 639-3 code, `lzh`.

In Kyoto nearly every word is one character: 361,465 of the 374,560 words
of the train split (96.50%). The modern Chinese models do not fit this
text. On the Kyoto test split, `chinese.model` scores 43.86% Word F1 and
`chinese_pos.model` 44.58% Word F1 and 18.62% Tagged Word F1, while
cutting after every character scores 95.35%.

## Character Types

Classical Chinese uses the nine character types of
[Chinese](chinese.md#character-types) unchanged, including Chinese's 36
modern function characters as `F`. A classical list did not help. As `F`,
the 36 most frequent one-character words of the train split tagged
`ADP`, `AUX`, `CCONJ`, `PART`, `PRON` or `SCONJ` at least half the time
(之也而者其於為是矣所與可自爲此乎何能兮欲吾我焉于敢哉或己爾彼耳斯孰某些予)
changed the held-out Word F1 by +0.01 points (standard error 0.03; see
[How the Settings Were Chosen](#how-the-settings-were-chosen)).

As in Chinese, an ideograph above U+FFFF is `O`. Classifying these as
`X` was not tried: the dev split has 9
words with such a character.

## Feature Templates

The models use the base templates only (38; the tag-free segmentation model
uses the 22 of them that do not read tags): no `WC`, `TW` or `QW` (see
[Feature Extraction](../algorithm/feature-extraction.md#language-specific-features)).
Each group, added to the base templates of a tag-free model, changed the
best held-out Word F1 by less than one standard error:

| Templates | Held-out Word F1 | Against the base templates |
|-----------|-----------------:|---------------------------:|
| Base, tag-free | 95.21% | -- |
| Base, with the tag features | 95.21% | -0.00 (SE 0.02) |
| With `WC` | 95.15% | -0.06 (SE 0.06) |
| With `TW` | 95.20% | -0.01 (SE 0.02) |
| With `QW` | 95.19% | -0.02 (SE 0.02) |
| With all three | 95.17% | -0.04 (SE 0.06) |

Each row is the best setting of its arm over 5 to 100 epochs and pruning
from 10,000 features to none. `classical_chinese.model` is therefore
tag-free, like `korean.model` and `english.model`.

## How the Settings Were Chosen

Kyoto's three splits are cut from the same works. Taking the prefix of the
`sent_id` as the work, the train split holds 8 works, and 6 of them also
appear in the dev or the test split:

| ID | Work | Train | Dev | Test |
|----|------|:-----:|:---:|:----:|
| KR1h0004 | 論語 | yes | yes | yes |
| KR1h0001 | 孟子 | yes | yes | yes |
| KR1d0052 | 禮記 | yes | yes | yes |
| KR2b0041 | 十八史略 | yes | yes | yes |
| KR4a0001 | 楚辭 | yes | yes | yes |
| KR2e0003 | 戰國策 | yes | yes | yes |
| KR4h0169 | 唐詩三百首 | yes | -- | -- |
| KR6c0023 | 金剛般若波羅蜜經 | yes | -- | -- |
| KR6f0082 | 佛說阿彌陀經 | -- | yes | -- |
| KR6c0127 | 摩訶般若波羅蜜大明呪經 | -- | -- | yes |

The names come from the treebank's README, matched by the IDs in its links
and by the chapter names it lists for each split. The README puts
金剛般若波羅蜜經 in the dev split and 佛說阿彌陀經 in the train split;
the r2.18 files have them the other way round, as in the table.

The dev and test splits therefore mostly measure works the model has
seen: 3.61% of the dev words and 1.41% of the test words are not in the
train split. The bundled models will mostly see other works, so every
setting was chosen by **leave-one-document-out** (LODO) over the 8 train
works instead of on the dev split: train on 7 works, score the left-out
one per paragraph, and average the 8 scores, so each work counts once. Of the settings
within one standard error of the best (the SE of the paired per-work
differences), the smallest model was kept.

The rule matters. Choosing on the dev split would have picked a model
with the tag features, 30 epochs pruned to 30,000 features: 0.32 points
above the model that LODO chose (40,000 features) on the dev split, but 0.68
points below it on LODO, and worse on all 8 works.

Quality on a work the model has not seen varies widely. Per left-out work,
for the settings of the bundled models:

| Work | Words | Segmentation Word F1 | POS Word F1 | POS Tagged Word F1 |
|------|------:|---------------------:|------------:|-------------------:|
| 禮記 | 91,133 | 99.10% | 99.03% | 84.93% |
| 孟子 | 23,910 | 98.75% | 98.51% | 87.45% |
| 論語 | 10,460 | 98.28% | 98.04% | 86.04% |
| 十八史略 | 95,623 | 92.38% | 92.09% | 74.27% |
| 戰國策 | 117,263 | 97.43% | 97.23% | 85.86% |
| 楚辭 | 10,576 | 97.76% | 97.81% | 78.82% |
| 唐詩三百首 | 21,229 | 96.04% | 96.17% | 80.53% |
| 金剛般若波羅蜜經 | 4,366 | 81.81% | 81.66% | 67.54% |

The means over the 8 works are 95.19% (segmentation), 95.07% and 80.68%
(POS). Expect a figure in this range, not the test score, on text from
elsewhere.

## Sentences and Paragraphs

Kyoto's sentences are short (5.21 characters on average in the train
split), while real text comes in paragraphs. `litsea corpus convert
--paragraphs` writes one paragraph per line instead: the sentences between two
`# newpar` or `# newdoc` comments, 96.70 characters on average in the
train split. On the dev paragraphs, models trained on the sentences
alone scored 94.66% Word F1 and 81.65% Tagged Word F1, and models trained
on the sentences followed by the paragraphs 95.07% and 83.56% (30 epochs
for segmentation, `full` at 20 epochs for POS). Both bundled models are
therefore trained on the train split's sentences followed by its
paragraphs (see
[Preparing a Corpus](../training-guide/preparing-corpus.md#one-paragraph-per-line)).

## Punctuation

Kyoto's text has no punctuation: 5 words of the train split (all “) are
tagged `PUNCT`, and the dev and test splits have none. The segmentation
model makes each mark a word of its own, and `classical_chinese_pos.model`
tags most marks as if they were words. In the punctuated sentence the
golden tests pin, every mark is tagged `VERB`:

```text
子/NOUN 曰/VERB ：/VERB 「/VERB 學/VERB 而/CCONJ 不/ADV 思/VERB 則/ADV 罔/VERB 。/VERB 」/VERB
```

Other marks and contexts give other tags, and “, the one mark tagged
`PUNCT` in the train split, is tagged `PUNCT`:

```text
子/NOUN 曰/VERB ，/VERB 學/VERB 而/CCONJ 時/NOUN 習/VERB 之/SCONJ ；/NOUN 不/ADV 亦/ADV 說/VERB 乎/PART ？/VERB
子/NOUN 曰/VERB “/PUNCT 學/VERB 而/CCONJ 時/NOUN 習/VERB 之/PRON ”/NOUN
```

## Words of Other Scripts

Kyoto's text has no letter of another script, and the models cut such words into single
letters: in a test with 12 other scripts, none of them stayed whole. `litsea corpus
augment` therefore adds 100 sentences with a made-up word, such as `Ухнп`, in the place of
a noun or a name. With them, `classical_chinese.model` keeps 99.9% of the words of the
test whole, and `classical_chinese_pos.model` all of them (issue #591; see [Words of Other
Scripts](overview.md#words-of-other-scripts)).

The text has next to no spaces either, so the models joined a space to the Latin word next to it.
The segmenter therefore makes every space a token of its own (issue #594; see [Spaces in
Languages Written without
Them](overview.md#spaces-in-languages-written-without-them)). Of Latin names with a space,
`classical_chinese.model` cut 5.2% right before and 89.4% with it. What is left is mostly the period
of an initial (`K.`), which becomes a token of its own.

## Pre-trained Models

Both models are trained on the train split of UD Classical_Chinese-Kyoto
r2.19 (74,609 sentences, 4,020 paragraphs). The test split is in
`resources/eval/` per sentence and per paragraph. Its scores are high
because it shares works with the train split; the LODO figures above are
the estimate for other text.

### classical_chinese.model

- **Training corpus**: the train split, as sentences followed by
  paragraphs, and 100 sentences with a word of another script (78,729 lines)
- **Training options**: tag-free, the base templates only, 20 epochs of
  Averaged Perceptron training, collapsed to one weight per feature,
  pruned to the top 20,000 features by `|weight|` and trained again with
  them -- see
  [Build the Models](#build-the-models). With
  40,000 features and no second training, before issue #504, the LODO score
  was 95.21%
- **Word F1 (LODO)**: 95.19% (81.81% to 99.10% per work)
- **Word F1 (dev)**: 95.17% per sentence, 95.07% per paragraph
- **Word F1 (test)**: 98.32% per sentence, 98.21% per paragraph
- **Boundary F1 (test)**: 99.29% per sentence, 99.39% per paragraph
- **File size**: ~567 KB

### classical_chinese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `balanced`, 7 epochs
- **Word F1 / Tagged Word F1 (LODO)**: 95.07% / 80.68% (67.54% to 87.45%
  tagged per work)
- **Word F1 / Tagged Word F1 (dev)**: 94.61% / 84.27% per sentence,
  94.47% / 83.03% per paragraph
- **Word F1 / Tagged Word F1 (test)**: 98.03% / 87.72% per sentence,
  98.02% / 86.50% per paragraph
- **File size**: ~5.9 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#classical_chinese_posmodel)

## Build the Models

These steps make `classical_chinese.model` and `classical_chinese_pos.model`
from the treebank, the same files as the bundled ones. Paste the commands into
one shell, from the top: later ones use the variables that earlier ones set. All
the files they make go to `data/classical_chinese`, which git ignores. The two
trainings of step 4 use about 170 MB and 300 MB of memory.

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

This fetches UD Classical_Chinese-Kyoto from UD release r2.19:

```sh
kyoto=$(bash scripts/corpus/download_udtreebank.sh -l lzh -o data/classical_chinese)
```

### 3. Make the Corpus

The corpus is the sentences of the train split followed by its paragraphs (see
[Sentences and Paragraphs](#sentences-and-paragraphs)).
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) adds 100 sentences
with [words of other scripts](#words-of-other-scripts):

```sh
litsea corpus convert "$kyoto" data/classical_chinese/sentences.tsv
litsea corpus convert --paragraphs "$kyoto" data/classical_chinese/paragraphs.tsv
cat data/classical_chinese/sentences.tsv data/classical_chinese/paragraphs.tsv > data/classical_chinese/converted.tsv
litsea corpus augment -l classical_chinese data/classical_chinese/converted.tsv data/classical_chinese/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l classical_chinese --epochs 20 --tag-free --prune 20000 data/classical_chinese/corpus.tsv data/classical_chinese/classical_chinese.model
litsea train -l classical_chinese --pos --epochs 7 --stage2-features balanced data/classical_chinese/corpus.tsv data/classical_chinese/classical_chinese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "學而時習之不亦說乎" | litsea segment data/classical_chinese/classical_chinese.model
echo "子曰君子不器" | litsea segment data/classical_chinese/classical_chinese_pos.model
```

## License of the Training Data

The treebank's `LICENSE.txt` is CC BY-SA 4.0, while the metadata in its
README says "License: PD". The gold files in `resources/eval/` are
distributed under CC BY-SA 4.0, like the other treebanks' (see
[License](../license.md#evaluation-data-cc-by-sa-40)).

## Example

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
# 學 而 時 習 之 不 亦 說 乎

echo "子曰君子不器" | litsea segment ./models/classical_chinese_pos.model
# 子/NOUN 曰/VERB 君子/NOUN 不/ADV 器/NOUN
```
