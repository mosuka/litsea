# model

Show what a model file holds, or prune it.

## model info

```sh
litsea model info <MODEL>
```

`MODEL` is a path or a URL. A segmentation model:

```sh
litsea model info models/japanese.model
```

```text
Language: japanese
Kind: segmentation
Features: 39501
Tag-free: no
Bias: 0
```

The model of a language with [`KW`
features](../algorithm/feature-extraction.md#language-specific-features) (Hebrew, Turkish and Arabic)
also has a line `Known words:`, with the number of its words.

`Tag-free: yes` is a model that decides every boundary without the ones
before it (see [Tag-Free (Pointwise)
Models](../pre-trained-models.md#tag-free-pointwise-models)).

A POS model:

```sh
litsea model info models/japanese_pos.model
```

```text
Language: japanese
Kind: pos
Stage 1 features: 139931
Stage 2 features: 36196
Tags: ADJ ADP ADV AUX CCONJ DET INTJ NOUN NUM PART PRON PROPN PUNCT SCONJ SYM VERB
Lexicon entries: 20177
Dominance: 0.99
```

## model prune

```sh
litsea model prune -n <N> <MODEL> <OUTPUT>
```

Keeps only the `N` features of a segmentation model with the largest
weights, by absolute value, and writes the result to `OUTPUT`:

```sh
litsea model prune -n 100000 whole.model pruned.model
```

This needs no corpus. If you have the corpus, use [`litsea train
--prune`](train.md#options) instead: it keeps the same features but trains
again with these alone, and the model can then be much smaller at the same
quality (see [Pruning](../training-guide/training-models.md#pruning)). A POS
model cannot be pruned.
