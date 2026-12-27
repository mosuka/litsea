# AdaBoost 二値分類

Litsea は、単語境界を判定するために **AdaBoost**（Adaptive Boosting）アルゴリズムによる二値分類を使用します。本章では、Litsea に実装されているアルゴリズムについて説明します。

## 概要

AdaBoost は、多数の**弱学習器**（単純な分類器）を組み合わせて強力なアンサンブル分類器を構築します。Litsea では:

- **正ラベル（+1）** = 単語境界
- **負ラベル（-1）** = 非境界（現在の単語の継続）
- **弱学習器** = 個々の特徴量（各特徴量は二値の「切り株」-- 存在するか否か）

## 学習アルゴリズム

[`train::adaboost`](../litsea/train.md) は以下のように動作します:

### 初期化

1. 学習コーパスから特徴量とインスタンスを集める
2. 各インスタンスの重みを、そのインスタンスの初期スコアから `D[i] = exp(-2 * y[i] * score[i])` として初期化（`score[i]` はバイアスとそのインスタンスの特徴量の重みの和。モデルがゼロから始まる場合は全インスタンスで 1.0。正規化はしない）
3. すべてのモデルの重みをゼロで初期化

### 反復ブースティング

各イテレーション *t*（最大 `iterations` 回）について:

#### ステップ 1: 重み付き誤差の計算

各特徴量 *h* について、全インスタンスに対する重み付き誤差を計算します:

```text
error[h] -= D[i] * y[i]   (for each instance i that has feature h)
```

ここで *D[i]* はインスタンスの重み、*y[i]* は真のラベルです。

#### ステップ 2: 最良の弱学習器の選択

重み付き誤差率が 0.5 から最も離れている特徴量を選択します（誤差率が 0.5 を超える特徴量も選ばれることがあり、その場合はステップ 4 の alpha が負になります）:

```text
error_rate(h) = (error[h] + positive_weight_sum) / instance_weight_sum
h_best = argmax_h |0.5 - error_rate(h)|
```

基準となる競合対象は「全て負」分類器（常に -1 を予測）であり、その誤差率は正のインスタンスの割合に等しくなります。実際の特徴量はこの基準を上回る必要があります。

#### ステップ 3: 収束判定

`|0.5 - best_error_rate| < threshold` の場合、早期停止します -- どの特徴量もモデルを大幅に改善できないためです。

#### ステップ 4: 弱学習器の重みの計算

```text
alpha = 0.5 * ln((1 - error_rate) / error_rate)
model[h_best] += alpha
```

誤差率が低いほど alpha が高くなり、より良い特徴量により大きな影響力を与えます。

#### ステップ 5: インスタンスの重みの更新

```text
For each instance i:
    prediction = +1 if h_best in features(i), else -1

    if y[i] * prediction < 0:  (misclassified)
        D[i] *= exp(alpha)     (increase weight)
    else:                       (correctly classified)
        D[i] /= exp(alpha)     (decrease weight)

Normalize: D[i] /= sum(D)
```

これにより、後続のイテレーションは分類が困難なインスタンスに集中するようになります。

## 予測

入力された特徴量（属性）のセットに対して、予測は以下のように行われます:

```text
score = bias + sum(model[feature] for each feature in attributes)
prediction = +1 if score >= 0, else -1
```

### バイアス項

バイアスは以下のように計算されます:

```text
bias = -sum(all model weights) / 2.0
```

これにより決定境界が中心化されます。バイアスは、[モデルファイル](../advanced/model-file-format.md#形式の仕様)の
`[boundary]` の節の最後の行です。バイアスがこの和にならない別のモデルの続きから学習するときは、
その差を 1 つの重みとして持ち続けます。

> **同梱の分割モデルは、この方法では学習していません。** issue #165 以降は、2 クラスの
> [Averaged Perceptron](averaged-perceptron.md) として学習し、特徴量ごとの 2 つの重みを 1 つへ
> 無損失で畳み込んでいます（[事前学習済みモデル](../pre-trained-models.md#学習手順)を参照）。どちらで
> 学習しても、分割モデルの形は同じです。

## ハイパーパラメータ

| Parameter | Default | 説明 |
|-----------|---------|------|
| `threshold` | 0.01 | 早期停止の閾値。低い値はより多くのイテレーションを許可し、精度が向上する可能性がある |
| `iterations` | 100 | ブースティングの最大ラウンド数。高い値は学習時間とモデルサイズを犠牲にして精度を向上させる可能性がある |
