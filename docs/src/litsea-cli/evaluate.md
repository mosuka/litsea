# evaluate

Evaluate a trained model against a held-out gold corpus and print quality
metrics to stderr (nothing is written to stdout). Unlike the in-sample metrics printed by `train`, this measures
quality on text the model has never seen.

A **gold corpus** is a text file containing the correct answers: one
sentence per line, already segmented into the correct tokens by human
annotation. It has one of the [forms of a training
corpus](train.md#corpus-format), and which one is read from the file: words
separated by spaces or by tabs, with or without tags. A POS model is scored on
its tags too if every word of the corpus has one. "Gold" refers to the
gold standard the model's output is judged against. For a meaningful
**held-out** evaluation it must contain sentences that were *not* used to
train the model — the bundled files in `resources/eval/` are the **test**
splits of UD GSD (Japanese, Chinese, Korean, French, Spanish, Russian), the Wikipedia halves of UD German-PUD (German), UD Indonesian-PUD (Indonesian), UD Turkish-PUD (Turkish), UD Czech-PUD (Czech), UD Italian-PUD (Italian), UD Hindi-PUD (Hindi), UD Arabic-PUD (Arabic) and UD Polish-PUD (Polish), UD Afrikaans-AfriBooms without two sentences (Afrikaans), UD Marathi-UFAL (Marathi), UD Hebrew-IAHLTwiki without one article (Hebrew), UD Romanian-RRT, some of its sources only (Romanian), UD Dutch-LassySmall (Dutch), UD English-EWT (English),
UD Thai-TUD (Thai), UD Classical_Chinese-Kyoto (Classical Chinese), UD
Vietnamese-VTB (Vietnamese) and UD Portuguese-Alienista (Portuguese), while the bundled models are trained on the
train splits (the Vietnamese ones on the train and dev splits). Kyoto's test split
shares its works with the train split, though, so it scores Classical
Chinese text the model has seen (see
[Classical Chinese](../language-support/classical-chinese.md#how-the-settings-were-chosen)).
The Cantonese file is the whole of UD Cantonese-HK, which has only a
test split, and the bundled Cantonese models are trained on it, so it
scores text the models have seen: 99.90% Word F1 for `cantonese.model`,
where documents held out of training score 86.76% (see
[Cantonese](../language-support/cantonese.md#how-the-settings-were-chosen)).
There is no Lao file: the Lao gold comes from the test split of
HVULao_NLP, which is not redistributed here, and
`scripts/corpus/corpus_hvulao.py` rebuilds it (see
[Lao](../language-support/lao.md#rebuilding-the-gold-files)).
There is no Persian file either: [Persian](../language-support/persian.md#pre-trained-models)
has the commands that rebuild it from UD Persian-PerDT.
The Classical Tibetan file is the last fifth of the pages of the corpus,
and the bundled models are trained on the whole of it, so it scores text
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
| `--format <FORMAT>` | from the file | What separates the words of the gold corpus: `space` or `tsv` (tabs). It is needed only for a corpus of tab-separated words without a tab in it, that is, with one word per line |
| `--user-words <FILE>` | none | User dictionary applied during evaluation (issues #263, #264); the same file format and semantics as [`segment --user-words`](segment.md), including the tags with a POS model |
| `--user-words-gate <RATIO>` | none | Flip-ratio gate for `--user-words`, in `0.0..=1.0` (see `segment --user-words-gate`). Requires `--user-words` |

## Metrics

Two token sequences are compared for every sentence:

- **Gold tokens** -- the reference segmentation from the gold corpus: the
  human-annotated correct answer (here, the tokenization of the UD GSD,
  UD English-EWT, UD Thai-TUD, UD Classical_Chinese-Kyoto, UD
  Vietnamese-VTB or UD Cantonese-HK treebank test split). The evaluated sentence text is reconstructed by
  concatenating them.
- **Predicted tokens** -- what the model produces when the reconstructed
  sentence text is fed to `segment`, exactly as a user would at inference
  time.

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
| Tagged Word Precision / Recall / F1 (a POS model and a tagged corpus) | Like the word metrics, but the predicted POS tag must also match | correct spans carrying wrong tags |

A word counts as correct only when **both** of its boundaries are correct,
so word metrics are usually stricter than boundary metrics — a single
misplaced boundary invalidates the two words on either side of it.
Boundary metrics leave out the start of each sentence, which is always a
word start, so on a corpus with many one-word sentences the word metrics
can come out higher. `Sentences` is the number of evaluated (non-empty) gold sentences.

## Examples

Reproduce the documented held-out figures with the bundled gold data
(`resources/eval/`, converted from the UD GSD, UD English-EWT, UD
Thai-TUD, UD Classical_Chinese-Kyoto, UD Vietnamese-VTB, UD French-GSD, UD Spanish-GSD,
UD Portuguese-Alienista, UD Russian-GSD, UD German-PUD, UD Indonesian-PUD, UD Hebrew-IAHLTwiki, UD Turkish-PUD, UD Romanian-RRT, UD Dutch-LassySmall, UD Czech-PUD, UD Italian-PUD, UD Hindi-PUD, UD Arabic-PUD, UD Afrikaans-AfriBooms, UD Marathi-UFAL and UD Polish-PUD
test splits):

```sh
litsea evaluate models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate models/chinese.model resources/eval/chinese_gsd_test.txt
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate models/portuguese.model resources/eval/portuguese_alienista_test.tsv
litsea evaluate models/russian.model resources/eval/russian_gsd_test.tsv
litsea evaluate models/german.model resources/eval/german_pud_wiki_test.tsv
litsea evaluate models/indonesian.model resources/eval/indonesian_pud_wiki_test.tsv
litsea evaluate models/hebrew.model resources/eval/hebrew_iahltwiki_test.tsv
litsea evaluate models/turkish.model resources/eval/turkish_pud_wiki_test.tsv
litsea evaluate models/romanian.model resources/eval/romanian_rrt_test.tsv
litsea evaluate models/dutch.model resources/eval/dutch_lassysmall_test.tsv
litsea evaluate models/czech.model resources/eval/czech_pud_wiki_test.tsv
litsea evaluate models/italian.model resources/eval/italian_pud_wiki_test.tsv
litsea evaluate models/hindi.model resources/eval/hindi_pud_wiki_test.tsv
litsea evaluate models/arabic.model resources/eval/arabic_pud_wiki_test.tsv
litsea evaluate models/afrikaans.model resources/eval/afrikaans_afribooms_test.tsv
litsea evaluate models/marathi.model resources/eval/marathi_ufal_test.tsv
litsea evaluate models/polish.model resources/eval/polish_pud_wiki_test.tsv
litsea evaluate models/japanese_pos.model resources/eval/japanese_gsd_test.txt
```

Each command writes its metrics to stderr. The first command prints:

```text
Evaluation Metrics:
  Sentences: 543
  Word Precision: 97.17%
  Word Recall: 97.16%
  Word F1: 97.16%
  Boundary Precision: 98.79%
  Boundary Recall: 98.78%
  Boundary F1: 98.79%
```

The gold files have tags, which are left out when a segmentation model is
scored. With a POS model (the last command), the boundary lines
are not printed; the tagged-word metrics follow the word metrics instead:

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
litsea evaluate --user-words words.txt models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate --user-words words.txt --user-words-gate 0.5 models/japanese.model resources/eval/japanese_gsd_test.txt
```

With a POS model, the tags of tagged entries (`word<TAB>UPOS`) are applied as
well, so the tagged metrics show what the tags change:

```sh
litsea evaluate --user-words words.txt models/japanese_pos.model resources/eval/japanese_gsd_test.txt
```
