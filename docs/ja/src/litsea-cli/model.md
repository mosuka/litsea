# model

モデルファイルの中身を表示するか、モデルを剪定します。

## model info

```sh
litsea model info <MODEL>
```

`MODEL` はパスか URL です。分割モデルの場合:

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

`Tag-free: yes` は、前の境界判定を参照せずに、それぞれの境界を判定するモデルです
（[タグなし（pointwise）モデル](../pre-trained-models.md#タグなしpointwiseモデル)を参照）。

品詞モデルの場合:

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

分割モデルの特徴量のうち、重みの絶対値が大きい `N` 個だけを残し、`OUTPUT` に
書き出します。`litsea train --prune <N>` が学習の後にすることと同じなので、学習を
やり直さずに、いくつかの大きさを比べられます:

```sh
litsea train -l japanese --epochs 100 corpus.txt whole.model
for n in 160000 80000 40000; do
  litsea model prune -n $n whole.model pruned_$n.model
  litsea evaluate pruned_$n.model dev.txt
done
```

小さいモデルは、読み込みも実行も速くなります。品質は、はじめはゆっくり、ある大きさから
急に下がります。品詞モデルは剪定できません。
