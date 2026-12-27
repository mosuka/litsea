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
Features: 80000
Tag-free: no
Bias: 0
```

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
weights, by absolute value, and writes the result to `OUTPUT`. This is what
`litsea train --prune <N>` does after training, so several sizes can be
compared without training again:

```sh
litsea train -l japanese --epochs 100 corpus.txt whole.model
for n in 160000 80000 40000; do
  litsea model prune -n $n whole.model pruned_$n.model
  litsea evaluate pruned_$n.model dev.txt
done
```

A smaller model is faster to load and to run. Its quality falls slowly at
first, and then fast. A POS model cannot be pruned.
