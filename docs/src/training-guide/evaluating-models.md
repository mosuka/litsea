# Evaluating Models

Understanding model quality is essential for producing good segmentation results.

## Metrics

The `train` command outputs three key metrics after training. These are
**in-sample** metrics: they are measured on the training data itself, so
they overestimate how the model performs on unseen text. For a realistic
picture, always evaluate on a held-out corpus that was not used for
training (see the benchmarks below).

### Accuracy

```text
Accuracy = (TP + TN) / Total Instances
```

The percentage of all character positions that were correctly classified (both boundaries and non-boundaries). This is the broadest measure of model quality.

### Precision

```text
Precision = TP / (TP + FP)
```

Of the boundaries the model **predicted**, what fraction was **correct**. High precision means few false boundaries (over-segmentation).

### Recall

```text
Recall = TP / (TP + FN)
```

Of the **actual** boundaries, what fraction did the model **find**. High recall means few missed boundaries (under-segmentation).

## Confusion Matrix

| | Predicted Boundary (+1) | Predicted Non-boundary (-1) |
|---|---|---|
| **Actual Boundary** | True Positive (TP) | False Negative (FN) |
| **Actual Non-boundary** | False Positive (FP) | True Negative (TN) |

## Pre-trained Model Benchmarks

The bundled segmentation models (`<language>.model`) are trained with a
binary-perceptron-collapse procedure, not plain AdaBoost `-t`/`-i` training
-- see [Training Procedure](../pre-trained-models.md#training-procedure) for
the exact recipe. All but `cantonese.model` and `classical_tibetan.model` are evaluated on the held-out
test split of each treebank they are trained on. **Word F1** scores exact
word matches; **Boundary F1** scores individual boundary decisions.

| Model | Word F1 | Boundary F1 | Training Corpus |
|-------|---------|-------------|-----------------|
| japanese.model | 97.20% | 98.79% | UD Japanese-GSD |
| korean.model | 99.88% | 99.95% | UD Korean-GSD |
| chinese.model (on GSD, Traditional) | 90.46% | 95.52% | UD Chinese-GSD + Chinese-GSDSimp |
| chinese.model (on GSDSimp, Simplified) | 90.33% | 95.50% | UD Chinese-GSD + Chinese-GSDSimp |
| english.model | 98.55% | 99.26% | UD English-EWT |
| thai.model | 89.05% | 95.82% | UD Thai-TUD |
| classical_chinese.model | 98.31% | 99.28% | UD Classical_Chinese-Kyoto |
| vietnamese.model | 90.88% | 96.48% | UD Vietnamese-VTB (train and dev) |
| french.model (on GSD) | 99.79% | 99.90% | UD French-GSD + French-ParisStories + French-Rhapsodie |
| spanish.model (on GSD) | 99.81% | 99.93% | UD Spanish-AnCora + Spanish-GSD |
| spanish.model (on AnCora) | 99.94% | 99.98% | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model (on Alienista) | 99.80% | 99.93% | six UD Portuguese treebanks (see below) |

Korean and English are trained and evaluated on text that preserves the
original spaces (space-preserving TSV corpus; space tokens are excluded
from the F1 computation). Since spaces mark most word boundaries in these
two languages, this makes the task easier than for Japanese and Chinese,
which are written without spaces — the scores are not directly comparable
across languages. Korean's near-deterministic 99.88% and English's lower
98.55% both come from this same space-preserving protocol; the remaining
gap is residual ambiguity English keeps even with spaces present
(contractions, hyphenated compounds, abbreviations). Thai uses the same
protocol, but its text has spaces only between phrases (11.3% of the word
boundaries in the UD Thai-TUD train split), so the spaces settle few of its
boundaries. Its Word F1 rose from 83.54% to 88.40% when the feature
templates gained character triples (issue #336, see
[Thai](../language-support/thai.md#character-trigrams)), and to 89.05%
with character 4-grams (issue #343, see
[Thai](../language-support/thai.md#character-4-grams)). Of the languages
with a held-out test split, only Lao scores lower (85.36%, on the test
split of HVULao_NLP, whose segmentation is less consistent than UD
Thai-TUD's; see [Lao](../language-support/lao.md#pre-trained-models));
Cantonese, which has no train split, scores lower on documents held out
of training.

Vietnamese uses the same protocol too, but its spaces separate syllables,
inside words as well as between them, and segmenting it is mostly deciding
which spaces are boundaries: cutting at every space scores 75.25% Word F1
on the test split. `vietnamese.model` is trained on the train **and dev**
splits of UD Vietnamese-VTB, so its test split is the only held-out data
(see [Vietnamese](../language-support/vietnamese.md#training-on-train-and-dev)).

French uses the same protocol, and is trained on the train splits of
three treebanks, UD French-GSD, French-ParisStories and
French-Rhapsodie. The table scores it on the GSD test split, the only
one with gold files in `resources/eval/`; on the ParisStories and
Rhapsodie test splits `french.model` scores 99.73% and 99.61% Word F1
(see [French](../language-support/french.md#pre-trained-models)).

Spanish uses the same protocol too, and is trained on the train splits of
UD Spanish-AnCora and Spanish-GSD. Only the GSD test split has gold files
in `resources/eval/`; [Spanish](../language-support/spanish.md#pre-trained-models)
gives the commands that rebuild AnCora's.

Portuguese uses the same protocol too, and is trained on the train splits of
six treebanks: UD Portuguese-Bosque (the sentences from Folha de S. Paulo
only), -Porttinari, -PetroGold, -PortJur, -DANTEStocks and -Alienista. Only
the Alienista test split has gold files in `resources/eval/`;
[Portuguese](../language-support/portuguese.md#pre-trained-models) has the
scores on the others and the commands that rebuild their files.

Classical Chinese is scored per sentence here. Its test split shares its
works with the train split, so the score is that of works the model has
seen; on works held out of training, `classical_chinese.model` scores
95.21% on average, from 81.69% to 99.15% per work (see
[Classical Chinese](../language-support/classical-chinese.md#how-the-settings-were-chosen)).

Cantonese is not in the table. UD Cantonese-HK has only a test split, and
`cantonese.model` is trained on all of it (five times, followed by the UD
Chinese-GSD train split), so its gold files in `resources/eval/`
(`cantonese_hk_test.txt` and `cantonese_hk_test_pos.txt`) score text the
model has seen: 99.90% Word F1. On documents of the treebank held out of
training, models trained the same way score 86.76% Word F1 pooled over
three documents and 85.22% on a fourth, held out of every choice, below
Thai (see
[Cantonese](../language-support/cantonese.md#how-the-settings-were-chosen)).

Classical Tibetan is not in the table either. `classical_tibetan.model` is
trained on the whole of its corpus, so its gold files in `resources/eval/`
(`classical_tibetan_tidc_test.tsv` and
`classical_tibetan_tidc_test_pos_spaced.tsv`), the last fifth of the pages of
each text, score text the model has seen: 97.62% Word F1. Models trained the
same way without the texts they are scored on get 91.47% on these pages,
from 87.75% to 96.71% per group of texts (see
[Classical Tibetan](../language-support/classical-tibetan.md#pre-trained-models)).

### Reproducing the Benchmarks

Every figure in the table above but that of `spanish.model` on AnCora is reproducible with one command using the
bundled gold data (`resources/eval/`, converted from the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/Alienista **test**
splits — held-out for the bundled models, which are trained on the train
splits, the Vietnamese ones on the train and dev splits):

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
```

The Classical Chinese gold also comes per paragraph
(`classical_chinese_kyoto_test_par.txt` and
`classical_chinese_kyoto_test_par_pos.txt`), the shape of real text.

The other gold files have one sentence per line. For a language with a space
after the period, score lines of several sentences too, since a model can do
well on the first and leave the periods inside a line uncut (issue #501):

```sh
scripts/join_sentences.py --fraction 1 --max-sentences 5 resources/eval/english_ewt_test.tsv /tmp/english_joined.tsv
litsea evaluate -l english --format tsv models/english.model /tmp/english_joined.tsv
```

`english.model` scores 98.51% Word F1 there; [Preparing a
Corpus](preparing-corpus.md#several-sentences-per-line) has the figures of
the other languages.

See [evaluate](../litsea-cli/evaluate.md) for the command reference. POS
models are evaluated with `--pos`; their held-out figures are listed in
[Pre-trained Models](../pre-trained-models.md).

Which gold file to use depends on how the model was trained, and the two
groups differ:

```sh
# Text without spaces, such as Japanese and Classical Chinese: the
# space-separated `word/POS` gold is also the real-world protocol.
litsea evaluate --pos -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
litsea evaluate --pos -l classical_chinese models/classical_chinese_pos.model resources/eval/classical_chinese_kyoto_test_pos.txt

# Text with spaces, such as Korean and English: trained on the
# space-preserving corpus (issue #198), so evaluate against the
# space-preserving POS gold with --format tsv.
litsea evaluate --pos --format tsv -l korean models/korean_pos.model resources/eval/korean_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l english models/english_pos.model resources/eval/english_ewt_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l thai models/thai_pos.model resources/eval/thai_tud_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l vietnamese models/vietnamese_pos.model resources/eval/vietnamese_vtb_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l french models/french_pos.model resources/eval/french_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l spanish models/spanish_pos.model resources/eval/spanish_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l portuguese models/portuguese_pos.model resources/eval/portuguese_alienista_test_pos_spaced.tsv
```

The `*_test_pos.txt` files (no space tokens) are still present for Korean
and English. They measure the *unspaced* protocol those models were
trained on before #198, so they are useful only for reproducing the older
published numbers -- for current quality, use the `*_pos_spaced.tsv` gold
above, which matches both how the models train and what `segment --pos`
receives in practice.

## Improving Model Quality

If accuracy is unsatisfactory, consider:

1. **More training data** -- A larger and more diverse corpus
2. **Lower threshold** -- Try `-t 0.0001` to allow more boosting iterations
3. **More iterations** -- Try `-i 20000` or higher. AdaBoost selects one
   weak learner (feature) per iteration, so the number of iterations caps
   how many features the model can use; the CLI default (`-i 100`) produces
   very small models with much lower held-out accuracy
4. **Better corpus quality** -- Ensure consistent tokenization and clean text
5. **Retraining** -- Start from an existing model and train with additional data (see [Retraining Models](retraining-models.md))

The threshold/iteration tuning above applies to plain AdaBoost training
(`litsea train` without `--perceptron`/`--pos`). The bundled models' own
+5-13pt held-out quality gains over plain AdaBoost did not come from
tuning `-t`/`-i` -- they came from training a 2-class Averaged Perceptron
and collapsing it losslessly to AdaBoost weights instead. If you are
chasing bundled-model-level quality rather than incremental gains, see
[Training Procedure](../pre-trained-models.md#training-procedure) for that
recipe.
