# Thai

Litsea supports Thai word segmentation and POS tagging (issue #332). Thai
is written without spaces between most words; spaces separate phrases and
sentences. In the UD Thai-TUD train split, 6,676 of the 59,109 word
boundaries inside a sentence (11.3%) carry a space. The character types
therefore encode where a Thai character can sit in a word, and the models
are trained on text that keeps its spaces.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **C** | Consonants | U+0E01--U+0E2E | ก, ข, น, ฮ |
| **L** | Leading vowels | U+0E40--U+0E44 | เ, แ, โ, ใ, ไ |
| **F** | Following vowels | U+0E30, U+0E32, U+0E33, U+0E45 | ะ, า, ำ, ๅ |
| **M** | Combining marks | U+0E31, U+0E34--U+0E3A, U+0E47--U+0E4E | above and below vowels, maitaikhu, tone marks, thanthakhat, nikhahit, yamakkan |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **P** | Punctuation | U+0E2F, U+0E3F, U+0E46, U+0E4F, U+0E5A, U+0E5B, ASCII punctuation, General Punctuation U+2010--U+2027, CJK/full-width | ฯ, ๆ, ฿, `.`, `"`, `@`, `“` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | Thai digits U+0E50--U+0E59, `[0-9０-９]` | ๕, 5, ５ |
| **O** | Other | Fallback | Symbols, unassigned code points of the Thai block |

### Where a Character Sits in a Word

The four Thai classes follow the position constraints of Thai spelling.
In the UD Thai-TUD train split:

| Characters | Word-initial | Word-final | Whole word |
|------------|-------------:|-----------:|-----------:|
| Leading vowels (U+0E40--U+0E44) | 16,618 | 0 | 0 |
| Following vowels (U+0E30, U+0E32, U+0E33, U+0E45) | 0 | 7,117 | 0 |
| Above and below vowels (U+0E31, U+0E34--U+0E3A) | 0 | 2,939 | 0 |
| Maitaikhu and tone marks (U+0E47--U+0E4B) | 0 | 7,700 | 0 |
| Thanthakhat, nikhahit, yamakkan (U+0E4C--U+0E4E) | 0 | 1,184 | 0 |
| Maiyamok (U+0E46) | 0 | 0 | 346 |

A leading vowel never ends a word, and no following vowel or combining
mark ever starts one, so a boundary is ruled out after an `L` and before an
`F` or `M`. Maiyamok (ๆ, the repetition mark) is always a word of its own,
tagged `PUNCT`, and is classified as `P` with the other Thai signs that are
written apart from a syllable.

The classes were chosen on the TUD dev split (Word F1, 30 epochs, with the
tag features and `WC`): no Thai classes 81.85%, two classes splitting the
Thai block at U+0E3A/U+0E40 82.16%, these four classes 82.61%, and a 12-code
variant that splits `M` three ways and gives maiyamok a class of its own
82.79%. The 12-code variant is within one standard error of the 9 codes
above (about 0.43 points on this split), so the simpler table was kept.

### Whitespace and Punctuation

As for English, whitespace gets its own class (`W`), because a space in
Thai text marks a boundary, and ASCII punctuation is `P` rather than `O`:
Thai text uses ASCII periods, commas and quotation marks as punctuation.
The General Punctuation range (dashes, curly quotes, ellipsis) is `P` for
the same reason. `char_type('@')` therefore returns `"P"` for Thai and
English, and `"O"` for Japanese, Chinese and Korean.

### No WC Features

Thai does **not** use WC (word + character-type) features, the same
choice as Korean and English. On the TUD dev split the difference was
within the standard error (82.76% without `WC` and 82.61% with it, at 30
epochs; issue #332, before the `TW` character trigrams), and the model
without them reads fewer features. Thai does use the `TW` and `QW`
templates (see [Character Trigrams](#character-trigrams) and
[Character 4-Grams](#character-4-grams)).

### Space-Preserving Training

Real Thai text has spaces at about one boundary in nine, and a model can
use them only if it saw them in training. The Thai models are therefore
trained on the **space-preserving TSV corpus**, like
[Korean](korean.md#space-preserving-training) and
[English](english.md#space-preserving-training): generate it with
`litsea corpus convert`. On the TUD dev split, with the
12-code variant, tag features and `WC` (30 epochs):

| Training corpus | Dev text with spaces | Dev words without spaces |
|-----------------|---------------------:|-------------------------:|
| Space-preserving TSV | **82.79%** | 81.56% |
| Space-separated words | 76.25% | 82.11% |

The space-separated corpus wins only on input that has no spaces at all,
which is not what Thai text looks like; on the real text it loses 6.5
points. At inference, `segment()` receives the text as-is and emits each
space as its own token. The segmenter makes sure of that itself, since no
word of TUD has a space inside (issue #594; see [Spaces in Languages
Written without
Them](overview.md#spaces-in-languages-written-without-them)).

### Words of Other Scripts

The treebank has next to no letters of other scripts, and the models cut such words: in a
test with 12 other scripts, 71.7% of them stayed whole with `thai.model` and 34.9% with
`thai_pos.model`. `litsea corpus augment` therefore adds 100 sentences with a made-up word,
such as `Ухнп`, in the place of a noun or a name. With them, `thai.model` keeps 99.8% of
the words of the test whole, and `thai_pos.model` all of them (issue #591; see [Words of
Other Scripts](overview.md#words-of-other-scripts)).

## Pre-trained Models

Both models are trained on the train split of UD Thai-TUD r2.19 (2,902
sentences, CC BY-SA 4.0) and evaluated on its test split (363 sentences)
with `litsea evaluate`, space tokens excluded from scoring. The
test split shares source documents with the train split (160 of its 187
files also have sentences in the train split), so the
[PUD](#other-test-sets) values below are the ones for text from elsewhere.

### thai.model

- **Training corpus**: UD Thai-TUD and 100 sentences with a word of another
  script (3,002 lines, space-preserving TSV corpus)
- **Training options**: with the tag features, the `TW`
  character trigrams (issue #336) and the `QW` character 4-grams (issue
  #343), 10 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, pruned to the top 17,500 features by `|weight|`
  (62,846 before pruning) and trained again with them -- see
  [Build the Models](#build-the-models). The
  epochs were chosen before the second training: pruned to 35,000 features,
  the dev Word F1 was 87.52%, 88.20%,
  88.09%, 88.24%, 88.22%, 88.00% and 87.84% at 5, 10, 20, 30, 50, 100 and
  150 epochs, and 35,000 features at 10 epochs was the smallest model within
  one standard error (0.37 points) of the best. Trained again, 17,500
  features score 88.13% (issue #504)
- **Word F1 (held-out)**: 88.63% (precision 88.36%, recall 88.91%; 89.05%
  with 35,000 features, 88.40% before `QW`, 83.54% before `TW`). It was 89.00%
  before the sentences with words of other scripts (issue #591). That is within
  what the order of the training sentences changes: over 16 orders, the mean
  on the dev split was the same with these sentences and without them, and one model
  differed from another by 0.17 points (standard deviation)
- **Boundary F1 (held-out)**: 95.63%
- **File size**: ~580 KB

The model keeps the 16 tag-dependent templates. Before `TW` (issue #332),
a tag-free model scored 81.90% on the dev split (30 epochs) against 82.76%
with them, a loss of twice the standard error, for 1.22 times the
throughput (42.2M against 34.6M characters per second with `litsea
segment` pinned to one core, 30-epoch models); as
for Japanese and Chinese, quality is the default. See
[Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models).

### thai_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 20 epochs (chosen before `TW`: dev
  Tagged Word F1 70.76% with `fast`, 70.79% with `balanced` and 71.82%
  with `full`, all at 20 epochs). Retrained with the same settings and
  the `TW` character trigrams (issue #336) and `QW` character 4-grams
  (issue #343) in stage 1, it scores 88.39% dev Word F1 and 76.90% dev
  Tagged Word F1 (87.37% and 76.01% with `TW` alone)
- **Word F1 (held-out)**: 89.12% (88.46% before `QW`, 83.65% before `TW`)
- **Tagged Word F1 (held-out)**: 78.06% (77.31% before `QW`, 72.82%
  before `TW`)
- **File size**: ~4.4 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#thai_posmodel)

About 88% of the correctly segmented words also get the right tag
(78.06 / 89.12); segmentation is what holds the tagged score down. Spaces
come back as their own tokens, tagged `X`.

### Other Test Sets

The test split of UD Thai-PUD r2.19 (1,000 sentences of news and
Wikipedia text translated into Thai, CC BY-SA 3.0) is not in the
repository. Rebuild its gold file with:

```sh
git clone --depth 1 --branch r2.19 https://github.com/UniversalDependencies/UD_Thai-PUD.git
litsea corpus convert UD_Thai-PUD/th_pud-ud-test.conllu thai_pud_test.tsv
```

| Model | Word F1 | Boundary F1 | Tagged Word F1 |
|-------|--------:|------------:|---------------:|
| thai.model | 80.08% | 92.19% | -- |
| thai_pos.model | 80.52% | -- | 60.87% |

Before `QW` (issue #343), the values were 79.50% and 91.96% for
`thai.model` and 79.44% and 60.20% for `thai_pos.model`; before `TW`
(issue #336), 75.94% and 90.13%, and 76.02% and 57.36%. The models split
more often than the PUD gold standard does (word precision 77.74%, recall
82.56% for `thai.model`).

### Comparison with Intl.Segmenter

`Intl.Segmenter("th", { granularity: "word" })` segments Thai with ICU's
dictionary but assigns no parts of speech. Scored with the same rules as
`litsea evaluate` (Node.js 24.19.0, ICU 78.3):

| Gold | Intl.Segmenter Word F1 | thai.model Word F1 |
|------|-----------------------:|-------------------:|
| UD Thai-TUD test | 82.34% | 88.63% |
| UD Thai-PUD test | 75.87% | 80.08% |

### Character Trigrams

Before issue #336, the models stopped improving at about 83% Word F1 on
TUD whatever the character types, the epochs or the `WC` setting: the
feature templates read single characters and character pairs, but no
character triples, and Thai words (about four characters on average in
TUD) need more context than a pair. The `TW` character trigram templates
raised the best dev Word F1 from 82.76% to 87.52%, and the held-out Word F1
from 83.54% to 88.40% on TUD and from 75.94% to 79.50% on PUD.

### Character 4-Grams

The `QW` character 4-gram templates (issue #343) read the three
four-character windows that span a boundary. On the TUD dev split they
raised the best Word F1 from 87.54% to 88.44%, and the held-out Word F1
from 88.40% to 89.05% on TUD and from 79.50% to 79.82% on PUD. The gain
needs a larger model: at 20,000 features, the size of the model before
them, the best dev Word F1 was 87.09% with them against 87.52% without,
so `thai.model` grew from 20,000 to 35,000 features. Since `--prune` trains
a second time, it has 17,500 (issue #504). Of the languages
with a held-out test split, only [Lao](lao.md) scores lower (85.30%, on
another dataset); Cantonese, which has no train split, scores lower on
documents held out of training.

## Build the Models

These steps make `thai.model` and `thai_pos.model` from the treebank, the same
files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/thai`, which git ignores. The two trainings of step 4 use about 100 MB
and 120 MB of memory.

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

This fetches UD Thai-TUD from UD release r2.19:

```sh
tud=$(bash scripts/corpus/download_udtreebank.sh -l th -o data/thai)
```

### 3. Make the Corpus

The corpus is the train split with the spaces of its text (issue #332).
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) adds 100 sentences
with [words of other scripts](#words-of-other-scripts):

```sh
litsea corpus convert "$tud" data/thai/converted.tsv
litsea corpus augment -l thai data/thai/converted.tsv data/thai/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l thai --epochs 10 --prune 17500 data/thai/corpus.tsv data/thai/thai.model
litsea train -l thai --pos --epochs 20 --stage2-features full data/thai/corpus.tsv data/thai/thai_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment data/thai/thai.model
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment data/thai/thai_pos.model
```

## Example

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai.model
# วัน นี้ อากาศ ดี มาก   ฉัน จะ ไป เดิน เล่น

echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai_pos.model
# วัน/NOUN นี้/DET อากาศ/NOUN ดี/VERB มาก/ADV  /X ฉัน/PRON จะ/AUX ไป/VERB เดิน/VERB เล่น/VERB
```
