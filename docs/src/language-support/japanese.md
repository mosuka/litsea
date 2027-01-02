# Japanese

Japanese is the default language in Litsea.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **M** | Kanji Numbers | `[一二三四五六七八九十百千万億兆]` | 一, 三, 千, 億 |
| **H** | Kanji / CJK | U+4E00--U+9FFF, plus 々〆ヵヶ | 漢, 字, 学, 々 |
| **I** | Hiragana | `[ぁ-ん]` | あ, い, う, を |
| **K** | Katakana | `[ァ-ヴーｱ-ﾝﾞﾟ]` | ア, カ, ー, ﾊ |
| **P** | Punctuation | CJK Symbols + Full-width | 。, 、, 「, 」 |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]`, and the [letters of other scripts](../algorithm/character-type-classification.md#letters-of-other-scripts) | A, z, Ｂ, С, é |
| **N** | Digits | `[0-9０-９]` | 0, 5, ５ |
| **O** | Other | Fallback | @, #, $ |

### Pattern Priority

Patterns are evaluated in order. Notably:

- **M before H**: Characters like 一 and 百 are classified as "Kanji Numbers" (M), not generic "Kanji" (H)
- This distinction helps the model learn number-specific boundary patterns

## Training Corpus

The corpus is the train split of UD Japanese-GSD, 7,050 sentences, with two things
that matter for other text (issue #591):

- **The spaces of the text are words of their own**, separated from the others by tabs.
  There are 220 of them in 115 sentences, most of them between words in Latin letters
  or digits.
  When the corpus was separated by spaces they were lost, so the two words of
  `DEATH NOTE` stood next to each other like one that is cut, and the models cut
  `Shakespeare` into `Shakes` and `peare`. A space also gets the tag `X` now, as in the other languages.
  At inference, every space is a token of its own, whatever the model says (issue #594; see
  [Spaces in Languages Written without Them](overview.md#spaces-in-languages-written-without-them)).
- **100 sentences are there again without their full stop.** All but 16 sentences of the
  treebank end with a mark or a symbol, and titles, search queries and messages do not.
  In sentences such as `これは辞書です`, models of nine orders of the corpus cut `です`
  into `で` and `す` after 19% of 3,000 nouns, and after 0.7% with these sentences.
  `litsea corpus augment` adds them.

Neither changed the scores on the dev split by more than the noise.

## Pre-trained Models

### japanese.model

- **Training corpus**: UD Japanese-GSD and 100 of its sentences without their full
  stop (7,150 lines, space-preserving TSV corpus)
- **Training options**: all 46 templates, including the `TW` character
  trigrams (issue #336), 100 epochs of Averaged Perceptron training,
  collapsed to one weight per feature, pruned to the top 40,000
  features by `|weight|` and trained again with them -- see [Build
  the Models](#build-the-models) for the full recipe
- **Word F1 (held-out)**: 97.18% (96.70% before `TW`; 97.20% with 80,000
  features, before issue #504)
- **Boundary F1 (held-out)**: 98.78%
- **File size**: ~1.2 MB

### japanese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging (a binary boundary
  classifier plus a word-level tagger with a candidate-tag lexicon)
- **Details**: see [Pre-trained Models](../pre-trained-models.md#japanese_posmodel)

## Build the Models

These steps make `japanese.model` and `japanese_pos.model` from the treebank,
the same files as the bundled ones. Paste the commands into one shell, from the
top: later ones use the variables that earlier ones set. All the files they make
go to `data/japanese`, which git ignores. The two trainings of step 4 use about
180 MB and 230 MB of memory.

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

This fetches UD Japanese-GSD from UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l ja -o data/japanese)
```

### 3. Make the Corpus

The corpus is the train split, with 100 of its sentences again [without their full
stop](#training-corpus):

```sh
litsea corpus convert "$gsd" data/japanese/converted.tsv
litsea corpus augment -l japanese data/japanese/converted.tsv data/japanese/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l japanese --epochs 100 --prune 40000 data/japanese/corpus.tsv data/japanese/japanese.model
litsea train -l japanese --pos --epochs 50 --stage2-features fast data/japanese/corpus.tsv data/japanese/japanese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment data/japanese/japanese.model
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment data/japanese/japanese_pos.model
```

## Example

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment ./models/japanese.model
# Litsea は TinySegmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。

echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment ./models/japanese_pos.model
# Litsea/NOUN は/ADP TinySegmenter/NOUN を/ADP 参考/NOUN に/ADP 開発/VERB さ/AUX れ/AUX た/AUX 、/PUNCT Rust/NOUN で/ADP 実装/VERB さ/AUX れ/AUX た/AUX 極めて/ADV コンパクト/ADJ な/AUX 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```
