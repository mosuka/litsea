# モデルの学習

`litsea train` は、コーパスを読み、完成したモデルを書き出します。

## コマンド

```sh
litsea train -l <LANGUAGE> [OPTIONS] <CORPUS>... <MODEL>
```

すべてのオプションとコーパスの形式は、[`train`](../litsea-cli/train.md) にあります。

## 単語分割

```sh
litsea train -l japanese --epochs 50 corpus.txt my.model
```

文字と文字の間のすべての位置について、そこから語が始まるかどうかを判定する
[Averaged Perceptron](../algorithm/averaged-perceptron.md) を学習し、その重みを分割モデルと
して書き出します。同梱の分割モデルも、このコマンドで作ります。それぞれのコーパスと
オプションは[学習手順](../pre-trained-models.md#学習手順)にあります。

```mermaid
flowchart TD
    A["Read the corpus"] --> B["Extract 38-46 features per position<br/>(22-30 with --tag-free)"]
    B --> C["Go through all positions<br/>--epochs times"]
    C --> D["Average the weights"]
    D --> E["One weight per feature<br/>(only the N largest with --prune)"]
    E --> F["Write the model"]
```

| オプション | ガイダンス |
|-----------|----------|
| `--epochs` | 既定値は 10 です。ある回数までは、多いほど良くなるのがふつうです（同梱モデルでは 10〜150）。[`--dev`](#エポック数の選び方) で探してください |
| `--tag-free` | 空白を入れて書く言語では、付けて始めてください。モデルが速くなり、測った範囲では品質も変わりません。日本語・中国語・タイ語では品質が下がります（[タグなし（pointwise）モデル](../pre-trained-models.md#タグなしpointwiseモデル)を参照） |
| `--prune` | モデルが小さく、速くなります。[`litsea model prune`](../litsea-cli/model.md#model-prune) でいくつかの大きさを比べてください |

## 単語分割と品詞推定

`--pos` を付けると、タグ付きのコーパスから[二段構成のモデル](../algorithm/two-stage-tagging.md)を
学習します。上と同じ境界の判定（stage 1）と、その間の語にタグを付けるタガー（stage 2）、
それぞれの語がコーパスで持っていたタグの語彙表からなるモデルです。

```sh
litsea train -l japanese --pos --epochs 50 corpus.txt my_pos.model
```

| オプション | 既定値 | ガイダンス |
|-----------|--------|----------|
| `--epochs` | 10 | 同梱モデルは 7〜100 を使います（[方法論についての注記](../algorithm/two-stage-tagging.md#方法論についての注記-十分な学習エポック数を使う)を参照） |
| `--stage2-features` | `fast` | タガーが読む特徴量です。下の表を参照してください |
| `--dominance` | 0.99 | 出現のこの割合以上で同じタグだった語には、分類器を使わずにそのタグを付けます。小さくすると速くなり、語彙表に頼る度合いが増えます。同梱モデルは既定値を使います |

| `--stage2-features` | テンプレート | トレードオフ |
|-------|-----------|-----------|
| `full` | 23 個の[単語単位のテンプレート](../algorithm/feature-extraction.md#単語単位の特徴量テンプレート二段構成)すべて | 最も正確で、最も遅い |
| `balanced` | `full` の一部 | 中間 |
| `fast` | 最も小さい組 | 最も速い |

言語ごとの測定値は、[stage-2 特徴量セットの選び方](../algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)に
あります。

## エポック数の選び方

ツリーバンクの dev 分割のような、学習に使わないコーパスを `--dev` で渡します。エポック
ごとに、そのコーパスでモデルを採点します:

```sh
litsea train -l japanese --epochs 100 --dev dev.txt corpus.txt my.model
```

点が上がらなくなるエポック数を選び、その数でもう一度学習してください。点はモデルに影響
しません。結果を報告するコーパスでは選ばないでください。test 分割は最後まで取っておきます。

## 出力の読み方

`litsea train` は、学習に使ったコーパスで、モデル（剪定の前）がいくつの位置を正しく判定
するかを出力します。`--pos` では、語のタグについても出力します。十分なエポック数で学習した
モデルは、ほとんどを正しく判定します。そのため、この値から分かるのは学習がうまくいった
ことだけで、モデルの良さは分かりません。モデルの良さは
[モデルの評価](evaluating-models.md)で測ってください。

- **Accuracy（正解率）** -- 正しい判定の割合。括弧の中は判定の数です
- **Macro Precision（マクロ適合率）**、**Macro Recall（マクロ再現率）** -- クラスごとの適合率と再現率を、全クラスで平均したもの
- **Features** -- モデルの特徴量の数

## 途中停止

**Ctrl+C を 1 回**押すと、学習を終え、その時点のモデルを書き出します。**2 回**押すと、
モデルを書き出さずにコマンドを終えます。

## 非常に小さいモデル

`--adaboost` を付けると、代わりに [AdaBoost](../algorithm/adaboost.md) で学習します。1 回の
ブースティングで特徴量を 1 つずつ加えます。モデルを数キロバイトに収めたいときに使って
ください。その大きさでは、同じ数の特徴量に剪定したパーセプトロンより良い品質になります。
[`train`](../litsea-cli/train.md#ブースティング)を参照してください。
