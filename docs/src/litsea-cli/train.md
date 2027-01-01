# train

Train a model from a corpus.

## Usage

```sh
litsea train [OPTIONS] --language <LANGUAGE> <CORPUS>... <MODEL>
```

One command reads the corpus and writes the finished model, which
[`segment`](segment.md) and [`evaluate`](evaluate.md) take:

```sh
litsea train -l japanese corpus.txt my.model
echo "これはテストです。" | litsea segment my.model
```

## Arguments

| Argument | Description |
|----------|------------|
| `CORPUS` | The corpus files. Several are trained on in this order, as if they were one file |
| `MODEL` | Where to write the model. An existing model is replaced; any other file there is an error, so that a forgotten `MODEL` does not overwrite the last corpus |

## Options

| Option | Default | Description |
|--------|---------|------------|
| `-l`, `--language <LANGUAGE>` | required | Language of the corpus: the name or the code of a [supported language](../language-support/overview.md#supported-languages), such as `japanese` / `ja`; `--help` lists them |
| `--pos` | off | Train a [two-stage](../algorithm/two-stage-tagging.md) model, which also gives the UPOS tags of the words. Needs a tagged corpus |
| `--epochs <N>` | `10` | How many times to go through the corpus |
| `--tag-free` | off | Leave out the 16 templates that read the boundaries decided before, which makes the model faster (see [Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models)). Not with `--pos` |
| `--prune <N>` | off | Keep only the `N` features with the largest weights, and train a second time, for as many epochs, with these alone (see [Pruning](../training-guide/training-models.md#pruning)). Not with `--pos` |
| `--stage2-features <SET>` | `fast` | With `--pos`, the features of the tagger: `full` (best quality), `balanced`, or `fast` (best throughput). See [Choosing a stage-2 feature set](../algorithm/two-stage-tagging.md#choosing-a-stage-2-feature-set) |
| `--dominance <SHARE>` | `0.99` | With `--pos`, tag a word without the classifier if its most frequent tag has at least this share of its occurrences in the corpus, in `(0.5, 1.0]` |
| `--dev <GOLD>` | none | Score the model on this corpus after every epoch (see [Choosing the Number of Epochs](#choosing-the-number-of-epochs)) |
| `--format <FORMAT>` | from the file | What separates the words of the corpora, that of `--dev` included: `space` or `tsv` (tabs) |
| `--adaboost` | off | Train by boosting instead (see [Boosting](#boosting)) |
| `-i`, `--iterations <N>` | `100` | With `--adaboost`, the largest number of rounds |
| `-t`, `--threshold <THRESHOLD>` | `0.01` | With `--adaboost`, stop when no feature is better than chance by this much |
| `-m`, `--load-model <MODEL>` | none | With `--adaboost`, go on from this model (path or URL), itself trained with `--adaboost` |

## Corpus Format

A corpus is a UTF-8 text file with one sentence per line. Empty lines and a
byte order mark at the start of the file are ignored. What form it has is
read from the file:

- **Words separated by spaces**, for a language written without them:

  ```text
  これ は テスト です 。
  ```

- **Words separated by tabs**, if the file has a tab. A word may then be a
  literal space, which keeps the spacing of the sentence. Every language
  whose text has spaces needs this form (see [Preparing a
  Corpus](../training-guide/preparing-corpus.md)):

  ```text
  I	 	do	n't	 	know	.
  ```

- **Tagged**, if every word, spaces aside, ends with a slash and a
  [UPOS tag](../litsea/upos.md). A tagged corpus trains both kinds of model:
  without `--pos`, its tags are ignored.

  ```text
  これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
  ```

The characters may be in any Unicode normalization form: training reads them as
a segmenter does (see [Corpus
Format](../training-guide/preparing-corpus.md#corpus-format)).

A corpus whose lines disagree is an error that names the first such line: a
word without a tag where at least half of the words have one, or a tab
where most lines separate their words with spaces.

```text
Error: corpus corpus.txt: invalid data: line 2: '猫' has no UPOS tag, but 3 of the 4 words of the corpus have one ('word/NOUN')
```

## Output

The measures of the model on the corpus go to stderr. This
is the output for the bundled `japanese.model`:

```text
Result Metrics (on the corpus):
  Accuracy: 100.00% ( 270163 )
  Macro Precision: 100.00%
  Macro Recall: 100.00%
  Features: 39501
```

With `--pos` there are two parts, the boundaries and the tags:

```text
Result Metrics (on the corpus):
  Stage 1 (boundary) Accuracy: 100.00% ( 277213 )
  Stage 1 (boundary) Macro Precision: 100.00%
  Stage 1 (boundary) Macro Recall: 100.00%
  Stage 2 (tagging) Accuracy: 99.09% ( 168333 )
  Stage 2 (tagging) Macro Precision: 98.96%
  Stage 2 (tagging) Macro Recall: 98.77%
```

The model has seen this text, so they say little about its quality. Measure
that with [`litsea evaluate`](evaluate.md) on text that was not trained on.

## Choosing the Number of Epochs

With `--dev`, the model is scored on a gold corpus after every epoch, as
`litsea evaluate` would score a model trained for that many epochs:

```sh
litsea train -l japanese --epochs 5 --dev dev.txt corpus.txt my.model
```

```text
Epoch 1/5: Word F1 94.41%
Epoch 2/5: Word F1 95.22%
Epoch 3/5: Word F1 95.65%
Epoch 4/5: Word F1 96.01%
Epoch 5/5: Word F1 96.22%
```

Then train again with the `--epochs` that you chose. The scores do not
change the model: it is the one after the last epoch, not the best. With
`--prune`, the epochs of the second training are scored, not those of the
first; with `--pos`, the F1 of the tagged words is printed too.

## Ctrl+C

- **First Ctrl+C**: ends the training and writes the model as it is by then.
  With `--prune`, it has at most `N` features even then
- **Second Ctrl+C**: ends the command without writing a model

## Boosting

With `--adaboost`, the model is trained with
[AdaBoost](../algorithm/adaboost.md), which picks one feature per round. The
model has at most as many features as there were rounds, so this gives very
small models; a perceptron is much better where a model of megabytes is no
problem. On UD Japanese-GSD (`-i 500 -t 0.0001`), it gives a model of 115
features and 3 KB, whose Word F1 on the test split is 84.45%:

```sh
litsea train -l japanese --adaboost -i 500 -t 0.0001 corpus.txt small.model
```

```text
Result Metrics (on the corpus):
  Accuracy: 93.50% ( 270163 )
  Precision: 94.16%
  Recall: 95.01%
  Features: 115
```

The defaults of `-i` and `-t` end the training early; start with a
threshold such as `0.0001`, and let `-i` set the size of the model. `-m`
goes on from a model that was trained this way (see [Retraining
Models](../training-guide/retraining-models.md)).
