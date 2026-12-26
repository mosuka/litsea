# Training Models

`litsea train` reads a corpus and writes a finished model.

## Command

```sh
litsea train -l <LANGUAGE> [OPTIONS] <CORPUS>... <MODEL>
```

[`train`](../litsea-cli/train.md) lists all options and the corpus formats.

## Word Segmentation

```sh
litsea train -l japanese --epochs 50 corpus.txt my.model
```

This trains an [Averaged Perceptron](../algorithm/averaged-perceptron.md)
that decides for every position between two characters whether a word starts
there, and writes its weights as a segmentation model. The bundled
segmentation models are made with this command; [Training
Procedure](../pre-trained-models.md#training-procedure) has the corpus and
the options of each.

```mermaid
flowchart TD
    A["Read the corpus"] --> B["Extract 38-46 features per position<br/>(22-30 with --tag-free)"]
    B --> C["Go through all positions<br/>--epochs times"]
    C --> D["Average the weights"]
    D --> E["One weight per feature<br/>(only the N largest with --prune)"]
    E --> F["Write the model"]
```

| Option | Guidance |
|--------|----------|
| `--epochs` | The default is 10. More epochs usually help up to some number, 10 to 150 for the bundled models; find it with [`--dev`](#choosing-the-number-of-epochs) |
| `--tag-free` | For a language written with spaces, start with it: the model is faster, and in our measurements as good. For Japanese, Chinese and Thai it costs quality (see [Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models)) |
| `--prune` | Makes the model smaller and faster. Compare several sizes with [`litsea model prune`](../litsea-cli/model.md#model-prune) |

## Word Segmentation and POS Tagging

With `--pos`, `litsea train` builds a [two-stage
model](../algorithm/two-stage-tagging.md) from a tagged corpus: the
boundaries as above (stage 1), and a tagger for the words between them
(stage 2), with a lexicon of the tags that each word had in the corpus.

```sh
litsea train -l japanese --pos --epochs 50 corpus.txt my_pos.model
```

| Option | Default | Guidance |
|--------|---------|----------|
| `--epochs` | 10 | The bundled models use 7 to 100 (see [the methodology note](../algorithm/two-stage-tagging.md#a-methodology-note-use-enough-training-epochs)) |
| `--stage2-features` | `fast` | The features that the tagger reads. See the table below |
| `--dominance` | 0.99 | A word that had the same tag in at least this share of its occurrences gets that tag without the classifier. A lower value is faster and relies more on the lexicon; the bundled models use the default |

| `--stage2-features` | Templates | Trade-off |
|-------|-----------|-----------|
| `full` | All 23 [word templates](../algorithm/feature-extraction.md#word-level-feature-templates-two-stage) | Most accurate, slowest |
| `balanced` | A subset of `full` | Middle ground |
| `fast` | The smallest subset | Fastest |

[Choosing a stage-2 feature
set](../algorithm/two-stage-tagging.md#choosing-a-stage-2-feature-set) has
the measurements for each language.

## Choosing the Number of Epochs

Give a corpus that is not trained on, such as the dev split of a treebank,
with `--dev`. The model is scored on it after every epoch:

```sh
litsea train -l japanese --epochs 100 --dev dev.txt corpus.txt my.model
```

Take the number of epochs from which on the score no longer rises, and train
again with it. The scores do not change the model. Do not choose on the
corpus that you will report results on: keep the test split for the end.

## The Output

`litsea train` prints how many positions, and with `--pos` how many words,
the model (before pruning) decides correctly in the training corpus. A model trained
for enough epochs decides nearly all of them correctly, so this tells you
that the training worked, not how good the model is. For that, see
[Evaluating Models](evaluating-models.md).

- **Accuracy** -- the share of correct decisions, and in parentheses the number of decisions
- **Macro Precision**, **Macro Recall** -- the precision and the recall of each class, averaged over the classes
- **Features** -- the number of features in the model

## Interruption

Press **Ctrl+C once** to end the training and write the model as it is by
then. Press it **twice** to end the command without a model.

## Very Small Models

`--adaboost` trains with [AdaBoost](../algorithm/adaboost.md) instead, which
adds one feature per round. Use it when a model may only have a few
kilobytes: at that size it is better than a perceptron that was pruned to
as many features. See [`train`](../litsea-cli/train.md#boosting).
