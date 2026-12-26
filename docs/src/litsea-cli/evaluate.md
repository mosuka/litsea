# evaluate

Evaluate a trained model against a held-out gold corpus and print quality
metrics to stderr (nothing is written to stdout). Unlike the in-sample metrics printed by `train`, this measures
quality on text the model has never seen.

A **gold corpus** is a text file containing the correct answers: one
sentence per line, already segmented into the correct tokens by human
annotation (the same file formats used for training corpora — space- or
tab-separated tokens, or `word/POS` with `--pos`). A byte order mark at
the start of the file is ignored (issue #281). "Gold" refers to the
gold standard the model's output is judged against. For a meaningful
**held-out** evaluation it must contain sentences that were *not* used to
train the model — the bundled files in `resources/eval/` are the **test**
splits of UD GSD (Japanese, Chinese, Korean, French, Spanish), UD English-EWT (English),
UD Thai-TUD (Thai), UD Classical_Chinese-Kyoto (Classical Chinese), UD
Vietnamese-VTB (Vietnamese) and UD Portuguese-Alienista (Portuguese), while the bundled models are trained on the
train splits (the Vietnamese ones on the train and dev splits). Kyoto's test split
shares its works with the train split, though, so it scores Classical
Chinese text the model has seen (see
[Classical Chinese](../language-support/classical-chinese.md#how-the-settings-were-chosen)).
The Cantonese files are the whole of UD Cantonese-HK, which has only a
test split, and the bundled Cantonese models are trained on it, so they
score text the models have seen: 99.90% Word F1 for `cantonese.model`,
where documents held out of training score 86.76% (see
[Cantonese](../language-support/cantonese.md#how-the-settings-were-chosen)).
There are no Lao files: the Lao gold comes from the test split of
HVULao_NLP, which is not redistributed here, and
`scripts/corpus_hvulao.py` rebuilds it (see
[Lao](../language-support/lao.md#rebuilding-the-gold-files)).
The Classical Tibetan files are the last fifth of the pages of the corpus,
and the bundled models are trained on the whole of it, so they score text
the models have seen: 97.62% Word F1 for `classical_tibetan.model`, where
the same pages held out of training score 91.47% (see
[Classical Tibetan](../language-support/classical-tibetan.md#the-gold-files)).

## Usage

```sh
litsea evaluate [OPTIONS] <MODEL_URI> <GOLD_FILE>
```

## Arguments

| Argument | Description |
|----------|------------|
| `MODEL_URI` | Path or URL to the trained model file. Supports: local file paths, `file://`, `http://`, `https://` |
| `GOLD_FILE` | Path to the gold corpus (one sentence per line) |

## Options

| Option | Default | Description |
|--------|---------|------------|
| `-l`, `--language <LANGUAGE>` | `japanese` | Language of the model and gold corpus. Accepts the name or the code of a [supported language](../language-support/overview.md#supported-languages), such as `japanese` / `ja`; `--help` lists them |
| `--pos` | off | Evaluate segmentation + POS tagging. Requires a [two-stage](../advanced/model-file-format.md#two-stage-model-format-litsea-two-stage) model (`train --pos`). Combines with `--format` below to select the gold format |
| `--format <FORMAT>` | `space` | Gold corpus format. Without `--pos`: `space` (space-separated tokens) or `tsv` (tab-separated tokens; a token may be a literal space, as in the space-preserving corpus of Korean or English). With `--pos`: `space` selects `"word/POS word/POS ..."` (the two-stage training corpus format, unspaced) and `tsv` selects tab-separated `"word/POS"` tokens where a token may also be a literal space (issues #196/#198; the space-preserving format that the two-stage models of languages whose text has spaces are trained on, so for those languages, listed in [How Languages Differ](../language-support/overview.md#how-languages-differ), this is the protocol that matches both training and real input) |
| `--user-words <FILE>` | none | User dictionary applied during evaluation (issues #263, #264); the same file format and semantics as [`segment --user-words`](segment.md), including the tags with `--pos` |
| `--user-words-gate <RATIO>` | none | Flip-ratio gate for `--user-words`, in `0.0..=1.0` (see `segment --user-words-gate`). Requires `--user-words` |

## Metrics

Two token sequences are compared for every sentence:

- **Gold tokens** -- the reference segmentation from the gold corpus: the
  human-annotated correct answer (here, the tokenization of the UD GSD,
  UD English-EWT, UD Thai-TUD, UD Classical_Chinese-Kyoto, UD
  Vietnamese-VTB or UD Cantonese-HK treebank test split). The evaluated sentence text is reconstructed by
  concatenating them.
- **Predicted tokens** -- what the model produces when the reconstructed
  sentence text is fed to `segment` (or `segment --pos`), exactly as a
  user would at inference time.

Predicted and gold tokens are matched by exact character-offset spans over
the reconstructed sentence. Pure-whitespace tokens are excluded from
scoring, so the space-preserving protocol does not inflate the numbers.

| Metric | Measures | A low value means |
|--------|----------|-------------------|
| Word Precision | Of the **predicted** words, the fraction that exactly matches a gold word (both ends correct) | many spurious words: over-segmentation or wrongly merged words |
| Word Recall | Of the **gold** words, the fraction recovered exactly | many gold words missed |
| Word F1 | Harmonic mean of word precision and recall | overall segmentation quality |
| Boundary Precision | Of the **predicted** word-start positions, the fraction that is a gold boundary | many false boundaries (over-segmentation) |
| Boundary Recall | Of the **gold** word-start positions, the fraction found | many missed boundaries (under-segmentation) |
| Boundary F1 | Harmonic mean of boundary precision and recall | overall boundary quality |
| Tagged Word Precision / Recall / F1 (`--pos`) | Like the word metrics, but the predicted POS tag must also match | correct spans carrying wrong tags |

A word counts as correct only when **both** of its boundaries are correct,
so word metrics are usually stricter than boundary metrics — a single
misplaced boundary invalidates the two words on either side of it.
Boundary metrics leave out the start of each sentence, which is always a
word start, so on a corpus with many one-word sentences the word metrics
can come out higher. `Sentences` is the number of evaluated (non-empty) gold sentences.

## Examples

Reproduce the documented held-out figures with the bundled gold data
(`resources/eval/`, converted from the UD GSD, UD English-EWT, UD
Thai-TUD, UD Classical_Chinese-Kyoto, UD Vietnamese-VTB, UD French-GSD, UD Spanish-GSD and
UD Portuguese-Alienista test splits):

```sh
litsea evaluate -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate -l korean --format tsv models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate -l chinese models/chinese.model resources/eval/chinese_gsd_test.txt
litsea evaluate -l english --format tsv models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate -l thai --format tsv models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate -l classical_chinese models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate -l vietnamese --format tsv models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate -l french --format tsv models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate -l spanish --format tsv models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate -l portuguese --format tsv models/portuguese.model resources/eval/portuguese_alienista_test.tsv
litsea evaluate --pos -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
```

Each command writes its metrics to stderr. The first command prints:

```text
Evaluation Metrics:
  Sentences: 543
  Word Precision: 97.20%
  Word Recall: 97.19%
  Word F1: 97.20%
  Boundary Precision: 98.79%
  Boundary Recall: 98.78%
  Boundary F1: 98.79%
```

With `--pos` (the last command), the boundary lines are not printed; the
tagged-word metrics follow the word metrics instead:

```text
Evaluation Metrics (POS):
  Sentences: 543
  Word Precision: 97.05%
  Word Recall: 97.18%
  Word F1: 97.11%
  Tagged Word Precision: 93.13%
  Tagged Word Recall: 93.26%
  Tagged Word F1: 93.20%
```

Measure what a user dictionary does on the same gold — it is applied
exactly as `segment --user-words` applies it, so the metrics are what a
user of that dictionary would get:

```sh
litsea evaluate --user-words words.txt -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate --user-words words.txt --user-words-gate 0.5 -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
```

With `--pos`, the tags of tagged entries (`word<TAB>UPOS`) are applied as
well, so the tagged metrics show what the tags change:

```sh
litsea evaluate --pos --user-words words.txt -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
```

The two-stage models of languages whose text has spaces are trained on the
space-preserving corpus (issue #198; [How Languages
Differ](../language-support/overview.md#how-languages-differ) lists them),
so evaluate them with `--pos --format tsv` against the `*_pos_spaced.tsv`
gold -- that protocol matches both their training and the spaced text
`segment --pos` receives in practice:

```sh
litsea evaluate --pos --format tsv -l korean models/korean_pos.model resources/eval/korean_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l english models/english_pos.model resources/eval/english_ewt_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l thai models/thai_pos.model resources/eval/thai_tud_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l vietnamese models/vietnamese_pos.model resources/eval/vietnamese_vtb_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l french models/french_pos.model resources/eval/french_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l spanish models/spanish_pos.model resources/eval/spanish_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l portuguese models/portuguese_pos.model resources/eval/portuguese_alienista_test_pos_spaced.tsv
```

The `*_pos.txt` gold for Korean and English measures the unspaced
protocol they used before #198; it is kept only for reproducing the older
published numbers (see
[Pre-trained Models](../pre-trained-models.md#english_posmodel)).
