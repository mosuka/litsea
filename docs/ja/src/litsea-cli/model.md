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
Features: 39501
Tag-free: no
Bias: 0
```

[`KW` 特徴量](../algorithm/feature-extraction.md#言語固有の特徴量)を使う言語（ヘブライ語、
トルコ語、アラビア語）のモデルには、知っている語の数を示す `Known words:` の行もあります。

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
書き出します:

```sh
litsea model prune -n 100000 whole.model pruned.model
```

コーパスは要りません。コーパスがあるなら、代わりに
[`litsea train --prune`](train.md#オプション)を使ってください。同じ特徴量を残しますが、
その特徴量だけで学習し直すので、同じ品質のまま、ずっと小さいモデルにできます
（[剪定](../training-guide/training-models.md#剪定)を参照）。品詞モデルは剪定できません。
