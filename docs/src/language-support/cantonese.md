# Cantonese

Litsea supports word segmentation and POS tagging of Cantonese (粵語),
written in Traditional characters, as annotated in UD Cantonese-HK
(issue #382). The language is `Language::Cantonese`, named `cantonese` or,
by its ISO 639-3 code, `yue`.

UD Cantonese-HK is spoken Cantonese: transcripts of three films and of
sessions of the Legislative Council of Hong Kong, 1,004 sentences and
13,918 words, released as a test split only. 70.89% of its words are one
character, and its most frequent words are Cantonese ones that written
Mandarin does not use (係, 嘅, 唔, 咗, 喺). The Chinese models do not fit
this text: on the whole treebank, `chinese.model` scores 67.48% Word F1
and `chinese_pos.model` 68.21% Word F1 and 50.27% Tagged Word F1. Cantonese
models trained the way the bundled ones are score 85.07% Word F1 and 73.38%
Tagged Word F1 on a document left out of their training (see
[How the Settings Were Chosen](#how-the-settings-were-chosen)).

## Character Types

Cantonese uses the nine character types of
[Chinese](chinese.md#character-types) with its own function-word class
`F`. Chinese's `F` lists 36 Mandarin function characters in Simplified
characters (的了在是…). Cantonese's lists 36 Cantonese ones, chosen by the
rule of [Classical Chinese](classical-chinese.md#character-types): the
most frequent one-character words tagged `ADP`, `AUX`, `CCONJ`, `PART`,
`PRON` or `SCONJ` at least half the time, in the three documents used for
choosing the settings:

```text
嘅我呢你呀佢咗㗎喺啦要會想到而囖嘞過先阿唧得喇喎咩由吖可所緊唻晒上住嘑嘛
```

Seven of them (呢而要到可嘛得) are in Chinese's list too; Chinese's other
29 are `C` in Cantonese. 㗎 is in CJK Extension A and is `F` too. 係 and
唔, the words `chinese.model` misses most, are not in the list: the
treebank tags 係 `VERB` or `AUX` and 唔 `ADV`.

| `F` list | Held-out Word F1 (Cantonese data) | With UD Chinese-GSD added |
|----------|----------------------------------:|--------------------------:|
| Chinese's | 80.43% | -0.60 (SE 0.23) |
| Cantonese's | 81.65% | 86.76% |
| Both | 80.36% | +0.13 (SE 0.20) |

The first column is the best of each list over 10 to 100 epochs, trained
on the Cantonese data alone; Cantonese's list was 0.89 points above
Chinese's at 50 epochs (SE 0.30). The second column is the difference from
Cantonese's list with UD Chinese-GSD in the training data, as for the
bundled models (see [Training Data](#training-data)). Both lists together
were within one standard error of Cantonese's list alone, so the smaller
list is kept.

As in Chinese, an ideograph above U+FFFF is `O`. The treebank has
5 words with such a character (𠿪, 𡃁 and 𢰸).

## Feature Templates

The models use Chinese's templates: the base templates and `WC`, without
`TW` or `QW` (see
[Feature Extraction](../algorithm/feature-extraction.md#language-specific-features)).
With UD Chinese-GSD in the training data, as for the bundled models:

| Change | Held-out Word F1, against the bundled settings |
|--------|-----------------------------------------------:|
| Without `WC` | +0.10 (SE 0.21) |
| With `TW` | -0.32 (SE 0.21) |
| With `QW` | -0.32 (SE 0.20) |
| With `TW` and `QW` | -0.81 (SE 0.23) |
| With the tag features (tagged) | +0.17 (SE 0.26) |
| Pruned to 80,000 features | -0.14 (SE 0.13) |
| Pruned to 50,000 features | -1.58 (SE 0.23) |

Two of the changes are within one standard error, and the bundled model
keeps neither:

- Without `WC`: on the Cantonese data alone, dropping `WC` lowered the
  held-out Word F1 by 0.79 points (SE 0.29), so the templates of Chinese
  are kept.
- Tagged: a model with the tag features was 0.17 points higher, within
  one standard error. `cantonese.model` is tag-free, like
  `classical_chinese.model`, so the segmenter skips the sequential pass.

`cantonese.model` is not pruned: pruning to 80,000 features lowered the
Word F1 by more than one standard error.

## How the Settings Were Chosen

The treebank holds four documents, in the order of its sentences:

| Document | Sentences | Words | Used for |
|----------|----------:|------:|----------|
| D1: the film "Missing days" | 1–410 | 2,941 | the one final score |
| D2: the film "Tempo in Temple" | 411–547 | 2,577 | choosing the settings |
| D3: the film "What day is today" | 548–650 | 746 | choosing the settings |
| D4: the Legislative Council | 651–1004 | 7,654 | choosing the settings |

There is no train or dev split, so every setting was chosen by
**leave-one-document-out** over D2, D3 and D4: train on two of them, score
the third, and pool the three scored documents into one Word F1 (594
sentences, 10,977 words). D1 was left out of every choice. Each comparison
comes with the standard error of the paired difference, from a bootstrap
over the 594 sentences (1,000 resamples). An addition (a character list,
a template group, more training data) was kept only if it raised the
pooled Word F1 by more than one standard error; within one, the smaller
model was kept.

Last, models trained on D2, D3 and D4 with the chosen settings scored D1
once:

| Model | D2 | D3 | D4 | Pooled | D1 |
|-------|---:|---:|---:|-------:|---:|
| `chinese.model` | 65.93% | 62.18% | 70.88% | 69.17% | 60.95% |
| Every character a word | | | | | 72.79% |
| Cantonese segmentation | 85.50% | 84.75% | 86.75% | 86.32% | 85.07% |
| Cantonese POS, Word F1 | 85.80% | 84.02% | 87.44% | 86.82% | 84.55% |
| Cantonese POS, Tagged Word F1 | 73.42% | 74.95% | 74.63% | 74.37% | 73.38% |
| `chinese_pos.model`, Tagged Word F1 | | | | 51.49% | 45.52% |

The columns D2 to D4 come from models trained without the document; D1
from models trained on D2, D3 and D4. Expect a figure in this range on
other spoken Cantonese. Text of other registers (news, the web, written
Cantonese) was not measured.

## Training Data

The bundled models are trained on the whole treebank, repeated five
times, followed by the train split of UD Chinese-GSD (written Mandarin in
Traditional characters, 3,997 sentences and 98,614 words):

| Added to the Cantonese data | Held-out Word F1, difference |
|-----------------------------|-----------------------------:|
| UD Chinese-HK, the Mandarin translations of the same sentences | -1.16 (SE 0.32) |
| UD Chinese-GSD train, the Cantonese data once | +5.03 (SE 0.52) |
| UD Chinese-GSD train, the Cantonese data five times | +5.11 (SE 0.51) |

The Chinese-HK row leaves out the translations of D1 and of the scored
document. GSD raised the Word F1 most on the Legislative Council (D4,
+6.98 points). Repeating the Cantonese data 1, 3 or 5 times made no difference
beyond the standard error; five times is the best of the three.

The spaces of the text are words of their own in the corpus (issue #594). There are 283, in
184 of its 9,017 lines, nearly all of them between two words in Latin letters in the sentences
of GSD. When the corpus was separated by spaces they were lost, and the models cut words such as
`Microsoft` (see [Chinese](chinese.md#training-corpus)).

Last, 200 sentences are added with a made-up word of Latin or other letters in the place of a noun
or a name, as for Chinese. In the corpus no such word follows `呢`, and without these sentences the
models cut some of them there. 182 words in Latin letters were put into the sentences of
Cantonese-HK: POS models of nine orders of the corpus kept 99.45% of them whole on average and
98.70% at least, and with the sentences 99.93% and 99.87%. Neither the spaces nor the sentences
changed the scores: over the nine orders, the means on D2 to D4 and on D1 were within two standard
errors of those of the corpus without both. The scores of one order are not that steady. On D1, the
Word F1 of the nine POS models went from 84.55%, that of the order of the bundled model, to 85.68%.

With GSD in their training data, the Cantonese models also segment written
Mandarin in Traditional characters nearly as well as the Chinese models.
On the UD Chinese-GSD test split, held out for both, `cantonese.model`
scores 90.08% Word F1 (`chinese.model` 90.94%) and `cantonese_pos.model`
90.65% Word F1 and 82.50% Tagged Word F1.

## Pre-trained Models

Both models are trained on UD Cantonese-HK r2.19, five times, followed by
the train split of UD Chinese-GSD r2.19, with 200 more sentences. The whole treebank is in
`resources/eval/` as `cantonese_hk_test.tsv`, but the bundled models are
trained on it:
their scores there (99.94% Word F1, 99.86% Tagged Word F1) are not an
estimate for other text. The held-out figures above are.

### cantonese.model

- **Training corpus**: UD Cantonese-HK five times, then the UD Chinese-GSD
  train split and 200 sentences with words of other scripts (9,217 lines,
  space-preserving TSV corpus)
- **Training options**: tag-free, the base templates and `WC`, 30 epochs
  of Averaged Perceptron training, collapsed to one weight per feature,
  not pruned (125,047 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 86.32% pooled over D2 to D4, 85.07% on D1
- **File size**: ~3.7 MB

### cantonese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 100 epochs
- **Word F1 / Tagged Word F1 (held-out)**: 86.82% / 74.37% pooled over D2
  to D4, 84.55% / 73.38% on D1
- **File size**: ~15.7 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#cantonese_posmodel)

## Build the Models

These steps make `cantonese.model` and `cantonese_pos.model` from the treebanks,
the same files as the bundled ones. Paste the commands into one shell, from the
top: later ones use the variables that earlier ones set. All the files they make
go to `data/cantonese`, which git ignores. The two trainings of step 4 use about
80 MB and 240 MB of memory.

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

This fetches UD Cantonese-HK and UD Chinese-GSD, from UD release r2.19:

```sh
hk=$(bash scripts/corpus/download_udtreebank.sh -l yue -o data/cantonese)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o data/cantonese)
```

### 3. Make the Corpus

The corpus is the whole of Cantonese-HK, which has only a test split, five
times, followed by the train split of Chinese-GSD. The second command adds 200
sentences with words of other scripts (see [Training Data](#training-data)):

```sh
litsea corpus convert "$hk" "$hk" "$hk" "$hk" "$hk" "$gsd" data/cantonese/train.tsv
litsea corpus augment -l cantonese data/cantonese/train.tsv data/cantonese/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l cantonese --epochs 30 --tag-free data/cantonese/corpus.tsv data/cantonese/cantonese.model
litsea train -l cantonese --pos --epochs 100 --stage2-features full data/cantonese/corpus.tsv data/cantonese/cantonese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "佢唔係我嘅朋友。" | litsea segment data/cantonese/cantonese.model
echo "你食咗飯未呀？" | litsea segment data/cantonese/cantonese_pos.model
```

## License of the Training Data

UD Cantonese-HK and UD Chinese-GSD are both licensed under CC BY-SA 4.0.
The gold file in `resources/eval/` is distributed under CC BY-SA 4.0,
like the other treebanks' (see
[License](../license.md#evaluation-data-cc-by-sa-40)).

## Example

```sh
echo "佢唔係我嘅朋友。" | litsea segment ./models/cantonese.model
# 佢 唔 係 我 嘅 朋友 。

echo "你食咗飯未呀？" | litsea segment ./models/cantonese_pos.model
# 你/PRON 食/VERB 咗/AUX 飯/NOUN 未/ADV 呀/PART ？/PUNCT
```
