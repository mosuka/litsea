# Korean

Litsea supports Korean word segmentation with specialized Hangul character type detection.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **E** | Particles/Endings | `[은는을를의에]` | 은, 는, 을, 를, 의, 에 |
| **SN** | Hangul (no 받침) | Codepoint arithmetic | 가, 나, 하, 모 |
| **SF** | Hangul (with 받침) | Codepoint arithmetic | 한, 글, 각, 붙 |
| **J** | Hangul Jamo | U+1100--U+11FF | Individual consonants/vowels |
| **G** | Compatibility Jamo | U+3130--U+318F | ㄱ, ㅏ, ㅎ |
| **H** | Hanja | U+4E00--U+9FFF | CJK Ideographs |
| **P** | Punctuation | CJK Symbols + Full-width | 。, ， |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | `[0-9０-９]` | 0, 5, ５ |
| **O** | Other | Fallback | @, #, $ |

### Korean Particles (조사)

The "E" type captures six high-frequency grammatical particles:

| Character | Role | Name |
|-----------|------|------|
| 은/는 | Topic marker | 주격 조사 |
| 을/를 | Object marker | 목적격 조사 |
| 의 | Possessive | 관형격 조사 |
| 에 | Locative | 부사격 조사 |

These particles frequently appear at word boundaries and are given a distinct type code to improve segmentation accuracy.

### Hangul Syllable Structure (받침 Detection)

Korean uses a **range arm with a codepoint test in its body** for the SN and SF types. This exploits the systematic Unicode Hangul encoding:

- Hangul Syllables: U+AC00--U+D7AF (11,172 syllables)
- Each syllable = `(initial * 21 + medial) * 28 + final + 0xAC00`
- **SN** (no 받침): `(codepoint - 0xAC00) % 28 == 0`
- **SF** (with 받침): `(codepoint - 0xAC00) % 28 != 0`

The 받침 (final consonant) distinction is linguistically significant because it affects how particles attach to words and where boundaries occur.

### No WC Features

Korean does **not** use WC (word + character-type) features. Since most Hangul syllables fall into only two types (SN and SF), WC features would produce low-entropy, noisy combinations that hurt model accuracy.

### Space-Preserving Training

Korean is written with spaces between eojeol (word phrases), and those
spaces mark most word boundaries. The Korean model is therefore trained on
a **space-preserving TSV corpus**: tokens are tab-separated and each
inter-eojeol space is kept as its own token, so the training text contains
the space characters of the original sentence and the model can use them as
boundary context. Generate the corpus with `litsea corpus convert`
(which reconstructs spacing from the treebank's `SpaceAfter` annotations).
At inference no
special handling is needed: `segment()` receives the spaced text as-is and
emits each space as its own token.

Because each space is its own single-character token, the character-level
labeling (see [AdaBoost](../algorithm/adaboost.md)) marks two separate
boundaries around it: the space itself starts a new token (label `B`), and
the character immediately following the space starts the next token (also
label `B`). Both are deterministic given the corpus construction -- a space
is always exactly one token, and whatever follows it always begins the next
token -- so the model learns them as a near-trivial rule. Only the second of
these (the boundary that starts the following real word) affects the
held-out Word F1 score, since pure-whitespace tokens are excluded from
scoring (see [Evaluation](../litsea/evaluation.md)).

## Pre-trained Models

### korean.model

- **Training corpus**: UD Korean-GSD (space-preserving TSV corpus), some
  sentences joined into one line (issue #501, see [Preparing a
  Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line))
- **Training options**: `--tag-free`, 30 epochs of Averaged
  Perceptron training, collapsed to one weight per feature, not pruned
  (3,133 features) -- see [Build
  the Models](#build-the-models) for the full recipe
- **Word F1 (held-out)**: 99.90%
- **Boundary F1 (held-out)**: 99.96%

The model is trained without the 16 tag-dependent feature templates
(`--tag-free`, issue #183): with the space signal available they measured
as contributing nothing, and a pointwise model lets `segment()` skip its
sequential scoring pass entirely. See [Tag-Free (Pointwise)
Models](../pre-trained-models.md#tag-free-pointwise-models).

Held-out metrics are computed on the original spaced text with space tokens
excluded from scoring.

### korean_pos.model

- **Algorithm**: two-stage segmentation + POS tagging (a binary boundary
  classifier plus a word-level tagger with a candidate-tag lexicon)
- **Stage-2 feature set**: `full` (chosen by a dev-split sweep over
  fast/balanced/full on the space-preserving corpus in issue #198,
  replacing `balanced`), 20 epochs (from the same issue's dev-split epoch
  sweep, replacing 50)
- **Word F1 (held-out)**: 99.88%
- **Tagged Word F1 (held-out)**: 94.06%
- **Note**: this model is trained on the **same space-preserving corpus**
  as `korean.model` (issue #198), so its Word F1 sits 0.02pt from
  `korean.model`'s 99.90%. Until #198 the two-stage pipeline trained on
  the unspaced `word/POS` corpus and scored 94.01% on real spaced input;
  switching protocols gained +5.9pt Word F1 and +10.8pt tagged-word F1.
  Spaces are re-emitted as their own tokens tagged `X`, deterministically,
  via a single-candidate lexicon entry rather than a classifier guess.
  See [English](english.md#english_posmodel), where the same change was
  worth over 20pt because English orthography carries far less boundary
  signal without spaces
- **Details**: see [Pre-trained Models](../pre-trained-models.md#korean_posmodel)

## Build the Models

These steps make `korean.model` and `korean_pos.model` from the treebank, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/korean`, which git ignores. The two trainings of step 4 use about 0.3
GB and 0.6 GB of memory.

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

This fetches UD Korean-GSD from UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l ko -o data/korean)
```

### 3. Make the Corpus

The corpus is the train split with the spaces of its text. [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
litsea corpus convert "$gsd" data/korean/converted.tsv
litsea corpus join data/korean/converted.tsv data/korean/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l korean --epochs 30 --tag-free data/korean/corpus.tsv data/korean/korean.model
litsea train -l korean --pos --epochs 20 --stage2-features full data/korean/corpus.tsv data/korean/korean_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "이 책은 매우 재미있다." | litsea segment data/korean/korean.model
echo "이 책은 매우 재미있다." | litsea segment data/korean/korean_pos.model
```

## Example

```sh
echo "이 책은 매우 재미있다." | litsea segment ./models/korean.model
# 이   책은   매우   재미있다 .

echo "이 책은 매우 재미있다." | litsea segment ./models/korean_pos.model
# 이/DET  /X 책은/NOUN  /X 매우/ADV  /X 재미있다/ADJ ./PUNCT
```
