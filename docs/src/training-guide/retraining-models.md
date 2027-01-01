# Retraining Models

## With More Data

A model trained with `litsea train` cannot be trained further. To add data,
train again on the old corpus and the new one:

```sh
litsea train -l japanese --epochs 50 corpus.txt new_corpus.txt my.model
```

The corpora are read in this order, as if they were one file, and may have
different formats. To give a small corpus more weight, name it several
times; the bundled Cantonese models are trained this way on a corpus that
has the Cantonese treebank five times. In Hebrew, Turkish and Arabic, whose features look [words
of the corpus](../language-support/hebrew.md#known-words) up, repeat the finished
corpus: a sentence that `litsea corpus join` put into another line in each copy
counts as several, and its words as known. The corpora of the bundled models can
be rebuilt with the commands on the pages of the languages (see [Training
Procedure](../pre-trained-models.md#training-procedure)).

If a few words are cut wrongly, a [user
dictionary](../litsea-cli/segment.md#user-dictionary---user-words) fixes them
without training.

## Going On from an AdaBoost Model

Boosting can go on from a model with `-m`:

```sh
litsea train -l japanese --adaboost -t 0.0001 -i 1000 \
    -m small.model new_corpus.txt larger.model
```

```mermaid
flowchart LR
    A["Existing model<br/>(weights)"] --> C["litsea train --adaboost -m"]
    B["Corpus"] --> C
    C --> D["New model<br/>(updated weights)"]
```

1. The weights of the model are loaded, and every position of the corpus
   gets the weight that these rounds would have left it with: more if the
   model decides it wrongly
2. Boosting goes on from there, for at most `-i` more rounds

Notes:

- The output may be the same path as the input
- `-m` takes a path, a `file://` path, or an `http://` or `https://` URL
- `-m` is for models that were trained with `--adaboost`. Any other
  segmentation model, such as the bundled ones, loads as well, but gets
  worse, even on the corpus it goes on with: 50 rounds on the gold file of
  its language took `japanese.model` from 97.16% to 95.45% Word F1 on that
  file, and `vietnamese.model` from 91.05% to 84.59%. The scores of a
  perceptron are so large that the few positions it gets wrong outweigh all
  others
- `--pos` has no counterpart to `-m`
