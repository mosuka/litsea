# extract

Extract features from a corpus file for model training.

## Usage

```sh
litsea extract [OPTIONS] <CORPUS_FILE> <FEATURES_FILE>
```

## Arguments

| Argument | Description |
|----------|------------|
| `CORPUS_FILE` | Path to the input corpus file (words separated by spaces, one sentence per line) |
| `FEATURES_FILE` | Path to the output features file |

## Options

| Option | Default | Description |
|--------|---------|------------|
| `-l`, `--language <LANGUAGE>` | `japanese` | Language for character type classification. Accepts the name or the code of a [supported language](../language-support/overview.md#supported-languages), such as `japanese` / `ja`; `--help` lists them |
| `--format <FORMAT>` | `space` | Corpus format: `space` (space-separated words) or `tsv` (tab-separated tokens; a token may be a literal space, preserving the original spacing). Combines with `--pos` (issue #198) to extract two-stage features from a space-preserving `word/POS` corpus |
| `--pos` | off | Extract [two-stage](../advanced/model-file-format.md#two-stage-model-format-litsea-two-stage) training features. Requires a POS corpus as input |
| `--stage2-features <SET>` | `fast` | Stage-2 word-feature set for `--pos`: `full` (best quality), `balanced`, or `fast` (best throughput) |
| `--tag-free` | off | Exclude the 16 tag-dependent feature templates (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`) so the trained model is pointwise and `segment()` skips its sequential scoring pass (issue #183; used for the bundled `korean.model`/`english.model` -- see [Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models) for the per-language quality/speed trade-off). Composable with `--format tsv`; cannot be combined with `--pos` |

## Corpus Format

The input corpus must have words separated by spaces, one sentence per line:

```text
Litsea は TinySegmenter を 参考 に 開発 さ れ た 。
Rust で 実装 さ れ た コンパクト な 単語 分割 ソフトウェア です 。
```

In every corpus format, including the TSV and POS formats below, a byte
order mark at the start of the file is ignored (issue #281).

### TSV Corpus Format (`--format tsv`)

With `--format tsv`, tokens are separated by tab characters and a token may
be a literal space `" "`. This preserves the original spacing of the
sentence in the training text, which is essential for languages like Korean
and English where spaces mark most word boundaries, and for Thai, whose text
has spaces between phrases (see
[Korean](../language-support/korean.md),
[English](../language-support/english.md) and
[Thai](../language-support/thai.md)). Generate such a corpus from a UD
Treebank with `corpus_udtreebank.sh -s`:

```sh
litsea extract -l korean --format tsv ./ko_corpus.tsv ./ko_features.txt
litsea extract -l english --format tsv --tag-free ./en_corpus.tsv ./en_features.txt
litsea extract -l thai --format tsv ./th_corpus.tsv ./th_features.txt
```

## Output Format

The features file contains one line per character position. For the corpus line `これ は テスト です 。`, the first two lines are:

```text
-1	BC1:OI	BC2:II	BC3:II	BP1:UU	BP2:UU	BQ1:UOI	BQ2:UII	BQ3:UOI	BQ4:UII	BW1:B1こ	BW2:これ	...
1	BC1:II	BC2:II	BC3:IK	BP1:UU	BP2:UO	BQ1:UII	BQ2:UII	BQ3:OII	BQ4:OII	BW1:これ	BW2:れは	...
```

- `1` = word boundary
- `-1` = non-boundary
- Features are written tab-separated in alphabetically sorted order, so each line starts with the `BC1:` feature rather than following the template definition order

## Examples

```sh
# Japanese
litsea extract -l japanese ./corpus.txt ./features.txt

# Chinese
litsea extract -l zh ./corpus_zh.txt ./features_zh.txt

# Korean
litsea extract -l ko ./corpus_ko.txt ./features_ko.txt

# English
litsea extract -l en ./corpus_en.txt ./features_en.txt

# Thai
litsea extract -l th ./corpus_th.txt ./features_th.txt

# Classical Chinese (the bundled model is tag-free)
litsea extract -l lzh --tag-free ./corpus_lzh.txt ./features_lzh.txt

# Vietnamese (space-preserving TSV, since words contain spaces; the
# bundled model is tag-free)
litsea extract -l vi --format tsv --tag-free ./corpus_vi.tsv ./features_vi.txt

# Cantonese (the bundled model is tag-free)
litsea extract -l yue --tag-free ./corpus_yue.txt ./features_yue.txt

# Lao (space-preserving TSV; the bundled model is tag-free)
litsea extract -l lo --format tsv --tag-free ./corpus_lo.tsv ./features_lo.txt

# French (space-preserving TSV; the bundled model is tag-free)
litsea extract -l fr --format tsv --tag-free ./corpus_fr.tsv ./features_fr.txt

# Classical Tibetan (space-preserving TSV; the bundled model is tag-free)
litsea extract -l xct --format tsv --tag-free ./corpus_xct.tsv ./features_xct.txt

# Spanish (space-preserving TSV; the bundled model is tag-free)
litsea extract -l es --format tsv --tag-free ./corpus_es.tsv ./features_es.txt

# Portuguese (space-preserving TSV; the bundled model is tag-free)
litsea extract -l pt --format tsv --tag-free ./corpus_pt.tsv ./features_pt.txt
```

Output to stderr on success:

```text
Feature extraction completed successfully.
```

## Two-Stage Feature Extraction

When the `--pos` flag is specified, `extract` expects a **POS
corpus** instead of a plain word-separated corpus. Each line contains
words annotated with UPOS tags in the format `word/POS`:

### POS Corpus Format

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

`extract --pos` writes **three** files derived from `FEATURES_FILE`
as a prefix, for the [two-stage segmentation + POS tagging
architecture](../advanced/model-file-format.md#two-stage-model-format-litsea-two-stage):

| File | Content |
|------|---------|
| `{FEATURES_FILE}.stage1` | Boundary features, one row per character position, label `B` or `O` (the same character-level feature templates as plain extraction, emitted at every position including the first) |
| `{FEATURES_FILE}.stage2` | Word-level features, one row per word, label a UPOS tag; which templates are written is controlled by `--stage2-features` |
| `{FEATURES_FILE}.lexicon` | The candidate-tag lexicon: `surface\tTAG:count[,TAG:count...]`, most-frequent-first |

Pass the same prefix to `litsea train --pos`:

```sh
litsea extract --pos -l japanese ./pos_corpus.txt ./pos_features
# writes ./pos_features.stage1, .stage2, .lexicon
```

### Space-Preserving POS Corpus (`--pos --format tsv`)

For a space-delimited language, combine `--pos` with `--format tsv`
(issue #198). The corpus is then a tab-separated list of `word/POS`
tokens in which a token may be a literal space carrying no `/POS` suffix
— the format `corpus_udtreebank.sh -p -s` emits:

```text
I/PRON	 	do/AUX	n't/PART	 	know/VERB	./PUNCT
```

```sh
bash scripts/corpus_udtreebank.sh -p -s "$conllu_file" ./pos_corpus.tsv
litsea extract --pos --format tsv -l english --stage2-features full ./pos_corpus.tsv ./pos_features
```

This is how the bundled `korean_pos.model` and `english_pos.model` are
trained. Training on the unspaced corpus instead costs Korean ~5.9pt and
English ~20.8pt of held-out Word F1, because stage 1 never sees the spaces
that mark most word boundaries and stage 2's context features see different
neighbours than they will at inference.

Whitespace tokens get no stage-2 row — they are ~43% of tokens in a
spaced corpus and would train one degenerate `X` class — but they do get a
lexicon entry, which makes them single-candidate and therefore tagged
deterministically through the model's fixed-tag path, skipping the
classifier entirely.

Japanese and Chinese should use plain `--pos`: their text has no spaces,
so there is no spacing to preserve.
