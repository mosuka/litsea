# Chinese

Litsea supports Chinese word segmentation covering both Simplified and Traditional Chinese. The bundled Chinese models are trained on both scripts: on UD Chinese-GSD (Traditional characters) and UD Chinese-GSDSimp (the same sentences in Simplified characters), and evaluated on the test split of each.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **F** | Function Words | High-frequency grammatical words | 的, 了, 在, 是, 和 |
| **C** | CJK Unified | U+4E00--U+9FFF | 中, 国, 人 |
| **X** | CJK Extension A | U+3400--U+4DBF | Rare characters |
| **R** | CJK Radicals | U+2E80--U+2FDF | Kangxi radicals |
| **P** | Punctuation | CJK Symbols + Full-width | 。, ，, 《, 》 |
| **B** | Bopomofo | U+3100--U+312F, U+31A0--U+31BF | Zhuyin symbols |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | `[0-9０-９]` | 0, 5, ５ |
| **O** | Other | Fallback | @, #, $ |

### Chinese Function Words (虚词)

The "F" type captures high-frequency grammatical words that are critical for segmentation:

| Category | Characters |
|----------|-----------|
| Structural particles | 的, 地, 得 |
| Aspect/modal particles | 了, 着, 过, 吗, 呢, 吧, 啊, 嘛 |
| Conjunctions | 和, 与, 或, 但, 而, 且, 及 |
| Prepositions | 在, 从, 到, 把, 被, 对, 向, 给 |
| Grammatical verbs/adverbs | 是, 有, 不, 也, 都, 就, 要, 会, 能, 可 |

These characters appear overwhelmingly in grammatical roles and signal word boundaries differently from content words.

## Pre-trained Models

### chinese.model

- **Training corpus**: UD Chinese-GSD followed by UD Chinese-GSDSimp
- **Training options**: 150 epochs of Averaged Perceptron training,
  collapsed to one weight per feature, pruned to the top 60,000
  features by `|weight|` and trained again with them -- see [Build
  the Models](#build-the-models) for the full recipe
- **Word F1 (held-out)**: 90.58% (GSD, Traditional) / 90.63% (GSDSimp, Simplified)
- **Boundary F1 (held-out)**: 95.52% / 95.59%
- **File size**: ~1.7 MB

### chinese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging (a binary boundary
  classifier plus a word-level tagger with a candidate-tag lexicon)
- **Details**: see [Pre-trained Models](../pre-trained-models.md#chinese_posmodel)

## Build the Models

These steps make `chinese.model` and `chinese_pos.model` from the treebanks, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/chinese`, which git ignores. The two trainings of step 4 use about 120
MB and 210 MB of memory.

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

This fetches UD Chinese-GSD and UD Chinese-GSDSimp, from UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o data/chinese)
gsdsimp=$(bash scripts/corpus/download_udtreebank.sh -l zh-hans -o data/chinese)
```

### 3. Make the Corpus

The corpus is the train split of GSD (Traditional characters) followed by that
of GSDSimp, the same sentences in Simplified characters (issue #331):

```sh
litsea corpus convert --format space "$gsd" "$gsdsimp" data/chinese/corpus.txt
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l chinese --epochs 150 --prune 60000 data/chinese/corpus.txt data/chinese/chinese.model
litsea train -l chinese --pos --epochs 50 --stage2-features balanced data/chinese/corpus.txt data/chinese/chinese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "他昨天去了北京。" | litsea segment data/chinese/chinese.model
echo "他昨天去了北京。" | litsea segment data/chinese/chinese_pos.model
```

## Example

```sh
echo "他昨天去了北京。" | litsea segment ./models/chinese.model
# 他 昨天 去 了 北京 。

echo "他昨天去了北京。" | litsea segment ./models/chinese_pos.model
# 他/PRON 昨天/NOUN 去/VERB 了/AUX 北京/PROPN 。/PUNCT
```
