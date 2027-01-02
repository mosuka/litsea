# Classical Tibetan

Litsea supports Classical Tibetan (ཆོས་སྐད།) word segmentation and POS
tagging, trained on the corpus of the project Tibetan in Digital
Communication (issue #416). The language is `Language::ClassicalTibetan`,
named `classical_tibetan` or, by its ISO 639-3 code, `xct`.

The models are for Classical Tibetan, not for modern Tibetan: the four
texts they are trained on date from about the 9th century to 1505.

Tibetan writes a mark after each syllable, the tsheg (`་`), and one or two
shads (`།`) with a space after each phrase. It does not mark words: in the
training texts, 71% of the gaps after a tsheg are word boundaries. A word
can also end inside a syllable, where a particle is written without a tsheg
before it: `རྒྱལ་པོའི་` ("of the king") is `རྒྱལ་པོ` + `འི་`. The texts have
30,580 such boundaries.

| Text | Genre | Pages | Words |
|------|-------|------:|------:|
| `mdzangs_blun` (མཛངས་བླུན་) | Canonical tales | 310 | 119,676 |
| `bu_ston` (བུ་སྟོན་ཆོས་འབྱུང་) | Religious history | 309 | 90,199 |
| `mila` (མི་ལའི་རྣམ་ཐར་) | Biography | 192 | 60,537 |
| `marpa` (མར་པའི་རྣམ་ཐར་) | Biography | 180 | 47,807 |

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **C** | Letters and the signs on them | U+0F00, U+0F35, U+0F37, U+0F39, U+0F40--U+0F84, U+0F86--U+0FBC | consonants, subjoined letters, vowel signs |
| **T** | Tsheg | U+0F0B, U+0F0C | `་` |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **P** | Punctuation | Head marks, shads and brackets of the Tibetan block, ASCII punctuation, General Punctuation U+2010--U+2027, CJK/full-width | `།`, `༄`, `༅`, `༔` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | Tibetan digits U+0F20--U+0F33, `[0-9０-９]` | ༣, 5, ５ |
| **O** | Other | Fallback | the other signs of the Tibetan block (such as the astrological ones), other symbols |

The classes make no difference that could be measured. With the tsheg
alone as a class, with consonants, subjoined letters and vowel signs as
three classes, or with every letter in `O`, the Word F1 of the held-out
texts stayed within 0.05 points, so the simple classes are used.

The tsheg that does not break a line (U+0F0C) has the type of the common
one. NFC changes nothing in the corpus. Older encodings of Tibetan text can
have the aspirated letters as one character, such as U+0F57 for `བྷ`; the
segmenter [normalizes](../litsea/segmenter.md#input-normalization) them, so
they segment as the two characters of NFC do.

## Syllable Features

The base templates read three characters on each side of a gap. A tsheg
takes one of them, which leaves two characters of the syllable before it.
Classical Tibetan therefore uses the `SY` templates, which read whole
syllables. For [Vietnamese](vietnamese.md) they work at the gaps around a
space; here they work at the gap after a tsheg, and four more of them read
the second syllable on each side. With `L2 L1` before the gap and `R1 R2`
after it:

| Template | Reads | At the gap in `ཐོས་པའི་` &#124; `དུས་གཅིག་` |
|----------|-------|------------------------------------|
| `SY1` | `L1` | `པའི` |
| `SY2` | `R1` | `དུས` |
| `SY3` | `L1 R1` | `པའི དུས` |
| `SY4` | `L2` | `ཐོས` |
| `SY5` | `R2` | `གཅིག` |
| `SY6` | `L2 L1` | `ཐོས པའི` |
| `SY7` | `R1 R2` | `དུས གཅིག` |

A syllable is a run of letters, signs and digits; a shad or another mark is
a unit of its own, and spaces are skipped. Past the start and the end of
the input, the features have `<s>` and `</s>`.

The features cost time. Without them, segmenting the benchmark corpus takes
153 million instructions (loading the model excluded); with `SY1` to `SY3`
297 million, and with all seven 362 million.

## How the Settings Were Chosen

The corpus has no train and test split. `mila` and `marpa` have one author,
so they form one group, and the settings were chosen on three folds: train
on two of `mdzangs_blun`, `bu_ston` and `mila` + `marpa`, score the pages of
the third. The last fifth of the pages of each text was left out of all of
this and scored once, at the end.

Segmentation, tag-free (mean Word F1 of the folds):

| Templates | Mean | `mdzangs_blun` | `bu_ston` | `mila` + `marpa` |
|-----------|-----:|---------------:|----------:|-----------------:|
| Base only | 85.26% | 88.34% | 85.48% | 81.96% |
| `TW` and `QW` | 90.03% | 93.94% | 90.08% | 86.07% |
| `TW`, `QW` and `SY1` to `SY3` | 91.61% | 95.47% | 91.52% | 87.85% |
| `TW` and `SY1` to `SY7` | **93.01%** | 96.74% | 92.69% | 89.61% |

These come from a prototype that treated a few marks differently; the
engine gives 93.02% with the last row. Against that row (paired bootstrap
over the pages; SE is the standard error):

- without `TW`: -0.35 (SE 0.04)
- with `QW` too: -0.06 (SE 0.03); with `WC` and `QW`: -0.04 (SE 0.04)
- without the pairs `SY6` and `SY7`: -0.42 (SE 0.03)
- features for the gaps inside a syllable: +0.13 (SE 0.03). They are not
  used, since they need a lookup at every such gap
- pruned from about 61,000 features to 40,000: -0.19; to 20,000: -1.92 (at
  30 epochs)

Deciding the two gaps around a space together (`joint_spaces`) made no
difference, so it is off. No word of the corpus has a space inside, so the
segmenter makes every space a token of its own (`separate_spaces`,
issue #594; see [Spaces in Languages Written without
Them](overview.md#spaces-in-languages-written-without-them)). The model
alone joined a third of the full-width spaces to a word.

By epoch count, with the engine:

| Epochs | 5 | 10 | 20 | 30 |
|--------|--:|---:|---:|---:|
| Mean Word F1 | 92.93% | 93.00% | **93.02%** | 93.01% |

POS (mean Tagged Word F1 of the folds):

| Stage-2 features | 5 | 10 | 20 | 30 | 50 |
|------------------|--:|---:|---:|---:|---:|
| `fast` | 86.46% | 86.67% | 86.73% | 86.70% | 86.67% |
| `balanced` | 86.70% | 86.84% | 86.93% | 86.91% | 86.86% |
| `full` | 88.04% | 88.21% | **88.36%** | 88.33% | 88.28% |

`full` was the best on every fold.

## Training Corpus

The corpus is
[classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus)
at commit ef1be0ab: CoNLL-U files with words and UPOS tags, and the raw text
of each page. `scripts/corpus/download_tibetan.sh` fetches it and
`scripts/corpus/corpus_tibetan.py` builds the corpora.

- **Spaces.** The CoNLL-U files say `SpaceAfter=No` between two shads where
  the text has a space. Without the spaces, all 991 pages are the same in the
  two, character for character, so the script copies the spaces from the raw
  text. The result is a space-preserving TSV corpus.
- **Units and pages.** The corpus holds the text twice: cut at the spaces
  after a shad (31,311 units), and as whole pages (991). Trained on the units
  alone, the Word F1 on pages was 0.71 points lower (measured without the
  syllable features).
- **`NOTAG`.** 294 words have no tag. They become `X`.
- **`taranatha`.** The repository has a fifth text, tagged by machine. The
  tagger was trained on the four other texts
  ([Meelen and Hill 2017](https://escholarship.org/uc/item/8b83z79n)), so a
  model trained on it has seen something of the text it is scored on. Adding
  it raised the Word F1 of the folds by 0.60 points, and how much of that is
  real cannot be told. It is not used.

### Words of Other Scripts

The four texts have no letter of another script, and the models cut such words at
arbitrary places: in a test with 13 other scripts, 10.1% of them stayed whole with
`classical_tibetan.model` and 4.3% with `classical_tibetan_pos.model`. `litsea corpus
augment` therefore adds 100 sentences with a made-up word, such as `Ухнп`, in the place
of a noun or a name. Half of these words end with a tsheg, as in `Microsoft་ཞེས་`. With
them, all the words of the test stay whole (issue #591; see [Words of Other
Scripts](overview.md#words-of-other-scripts)).

## Pre-trained Models

Both models are trained on the four texts in full. No text is left to score
them on, so the held-out numbers come from models trained the same way on
part of the data: for each group, a model trained on the other groups in
full, scored on the last fifth of the pages of that group, which had no part
in any choice.

| Scored on the last fifth of | Words | Word F1 | `_pos` Word F1 | Tagged Word F1 |
|-----------------------------|------:|--------:|---------------:|---------------:|
| `mdzangs_blun` | 23,253 | 96.71% | 96.99% | 92.92% |
| `bu_ston` | 16,690 | 87.83% | 87.97% | 83.09% |
| `mila` + `marpa` | 20,972 | 88.68% | 88.90% | 83.69% |
| The three, pooled | 60,915 | 91.47% | 91.69% | 87.00% |

How close a text is to the training texts matters more than any setting. The
last fifth of `bu_ston` tells the history of Buddhism in Tibet and is full of
the names of people and places: 9.0% of its words are proper nouns. The
segmentation model cuts out 43% of them as one word, and the POS model tags
16% of them as proper nouns. Other kinds of text, such as letters, medicine or
law, were not measured.

Neither model has learned to keep numbers whole: only 13 words of the training
texts have a digit. They come out cut at arbitrary places:
`classical_tibetan.model` splits `1505` into `150` and `5`, and `༡༩༥༩` into `༡༩༥`
and `༩`. Set numbers apart before segmenting a text that has them.

### classical_tibetan.model

- **Training corpus**: the four texts, units and pages, and 100 sentences with a
  word of another script (32,402 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates, `TW`
  and `SY1` to `SY7`, 20 epochs of Averaged Perceptron training, collapsed to
  one weight per feature, not pruned (91,663 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 91.47% pooled over the three groups, as above
- **File size**: ~3.7 MB

### classical_tibetan_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 20 epochs
- **Tagged Word F1 (held-out)**: 87.00% pooled over the three groups, as
  above
- **File size**: ~6.7 MB
- **Details**: see
  [Pre-trained Models](../pre-trained-models.md#classical_tibetan_posmodel)

### The Gold Files

`resources/eval/classical_tibetan_tidc_test.tsv` holds the last
fifth of the four texts, one page per line. The bundled models are trained on
these pages too, so their scores on them (97.62% Word F1, 95.05% Tagged Word
F1) say nothing about new text. The file is for scoring models trained on
other data, and the held-out numbers above can be measured again with it.
The scripts write it as follows:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o /tmp)
scripts/corpus/corpus_tibetan.py --pos --part tail --lines pages "$tib" classical_tibetan_tidc_test.tsv
```

## Build the Models

These steps make `classical_tibetan.model` and `classical_tibetan_pos.model`
from the data, the same files as the bundled ones. Paste the commands into one
shell, from the top: later ones use the variables that earlier ones set. All the
files they make go to `data/classical_tibetan`, which git ignores. The two
trainings of step 4 use about 380 MB and 630 MB of memory.

### 1. Get Litsea

You need git, bash, Python 3 and
[Rust](../getting-started/installation.md#prerequisites). If you have done this
for another language, skip it and go on in the directory of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches classical-tibetan-corpus at commit ef1be0ab:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o data/classical_tibetan)
```

### 3. Make the Corpus

The corpus is the four texts tagged by hand, with the spaces of the raw text
(see [Training Corpus](#training-corpus)).
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) adds 100 sentences
with [words of other scripts](#words-of-other-scripts):

```sh
scripts/corpus/corpus_tibetan.py --pos "$tib" data/classical_tibetan/converted.tsv
litsea corpus augment -l classical_tibetan data/classical_tibetan/converted.tsv data/classical_tibetan/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l classical_tibetan --epochs 20 --tag-free data/classical_tibetan/corpus.tsv data/classical_tibetan/classical_tibetan.model
litsea train -l classical_tibetan --pos --epochs 20 --stage2-features full data/classical_tibetan/corpus.tsv data/classical_tibetan/classical_tibetan_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment data/classical_tibetan/classical_tibetan.model
echo "སངས་རྒྱས་ལ་ཕྱག་འཚལ་ལོ། །" | litsea segment data/classical_tibetan/classical_tibetan_pos.model
```

## User Dictionary

A registered word applies wherever its characters occur (see
[User Dictionary](../litsea/segmenter.md#user-dictionary)), as in Thai and
Lao, because a particle can join the last syllable of a word. Register a word
in two forms, with and without the tsheg after it, such as `བླ་མ་` and `བླ་མ`:
the first keeps the tsheg in the word (`བླ་མ་` in `བླ་མ་ལ་`), and the second
applies where a particle or a shad follows directly (`བླ་མ` in `བླ་མས་`). With
the second form alone, the tsheg of `བླ་མ་ལ་` can come out as a token of its
own.

## License of the Training Data

The README of the repository gives each of the four texts under CC BY 4.0,
as does the record of an earlier release on
[Zenodo](https://doi.org/10.5281/zenodo.574878). The authors of the corpus
are Edward Garrett, Nathan Hill, Samyo Rode, Nikolai Solmsdorf and Sonam
Wangyal (see [License](../license.md)).

## Example

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment ./models/classical_tibetan.model
# འདི་ སྐད་ བདག་ གིས་ ཐོས་པ འི་ དུས་ གཅིག་ ན །

echo "སངས་རྒྱས་ལ་ཕྱག་འཚལ་ལོ། །" | litsea segment ./models/classical_tibetan_pos.model
# སངས་རྒྱས་/NOUN ལ་/ADP ཕྱག་/NOUN འཚལ་/VERB ལོ/PART །/PUNCT  /X །/PUNCT
```
