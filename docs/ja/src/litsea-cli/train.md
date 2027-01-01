# train

コーパスからモデルを学習します。

## 使い方

```sh
litsea train [OPTIONS] --language <LANGUAGE> <CORPUS>... <MODEL>
```

1 つのコマンドがコーパスを読み、完成したモデルを書き出します。モデルは
[`segment`](segment.md) と [`evaluate`](evaluate.md) でそのまま使えます:

```sh
litsea train -l japanese corpus.txt my.model
echo "これはテストです。" | litsea segment my.model
```

## 引数

| Argument | Description |
|----------|------------|
| `CORPUS` | コーパスのファイル。複数を指定すると、1 つのファイルであるかのように、この順で学習します |
| `MODEL` | モデルの書き出し先。すでにあるモデルは置き換えます。モデルではないファイルがあるときはエラーになるので、`MODEL` を書き忘れても、最後のコーパスは上書きされません |

## オプション

| Option | Default | Description |
|--------|---------|------------|
| `-l`, `--language <LANGUAGE>` | 必須 | コーパスの言語。[サポート言語](../language-support/overview.md#サポート言語)の名前かコード（`japanese` / `ja` など）を指定します。一覧は `--help` に表示されます |
| `--pos` | off | 語の UPOS タグも付ける[二段構成](../algorithm/two-stage-tagging.md)のモデルを学習します。タグ付きのコーパスが必要です |
| `--epochs <N>` | `10` | コーパスを通して学習する回数 |
| `--tag-free` | off | 直前の境界判定を参照する 16 個のテンプレートを使わずに学習します。モデルは速くなります（[タグなし（pointwise）モデル](../pre-trained-models.md#タグなしpointwiseモデル)を参照）。`--pos` とは併用できません |
| `--prune <N>` | off | 重みの大きい `N` 個の特徴量だけを残し、それだけで、同じエポック数の 2 回目の学習をします（[剪定](../training-guide/training-models.md#剪定)を参照）。`--pos` とは併用できません |
| `--stage2-features <SET>` | `fast` | `--pos` のときの、タガーの特徴量。`full`（品質重視）、`balanced`、`fast`（速度重視）。[stage-2 特徴量セットの選び方](../algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)を参照 |
| `--dominance <SHARE>` | `0.99` | `--pos` のとき、最も多いタグがコーパスでの出現のこの割合以上を占める語は、分類器を使わずにそのタグを付けます。範囲は `(0.5, 1.0]` |
| `--dev <GOLD>` | なし | エポックごとに、このコーパスでモデルを採点します（[エポック数の選び方](#エポック数の選び方)を参照） |
| `--format <FORMAT>` | ファイルから判定 | コーパス（`--dev` のものを含む）の語の区切り: `space` か `tsv`（タブ） |
| `--adaboost` | off | 代わりにブースティングで学習します（[ブースティング](#ブースティング)を参照） |
| `-i`, `--iterations <N>` | `100` | `--adaboost` のときの、ブースティングの最大の回数 |
| `-t`, `--threshold <THRESHOLD>` | `0.01` | `--adaboost` のとき、偶然をこの値以上に上回る特徴量がなくなったら終えます |
| `-m`, `--load-model <MODEL>` | なし | `--adaboost` のとき、このモデル（パスか URL）の続きから学習します。`--adaboost` で学習したモデルを指定してください |

## コーパスの形式

コーパスは、1 行に 1 文を書いた UTF-8 のテキストファイルです。空行と、ファイルの
先頭のバイトオーダーマーク（BOM）は無視します。形式はファイルの中身から判定します:

- **語をスペースで区切ったもの**。空白を使わずに書く言語に使います:

  ```text
  これ は テスト です 。
  ```

- **語をタブで区切ったもの**。ファイルにタブがあれば、この形式とみなします。
  スペースそのものを 1 つの語にできるので、文の空白が残ります。テキストに空白がある
  言語では、この形式が必要です（[コーパスの準備](../training-guide/preparing-corpus.md)を参照）:

  ```text
  I	 	do	n't	 	know	.
  ```

- **タグ付き**。スペースを除くすべての語が、スラッシュと [UPOS タグ](../litsea/upos.md)で
  終わるものです。タグ付きのコーパスからは、どちらの種類のモデルも学習できます。
  `--pos` を付けなければ、タグは無視します。

  ```text
  これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
  ```

文字は、どの Unicode 正規化形式でもかまいません。学習は、Segmenter と同じ形にして
読みます（[コーパスの形式](../training-guide/preparing-corpus.md#コーパスの形式)を参照）。

行によって形式が食い違うコーパスは、最初の行を示すエラーになります。半分以上の語に
タグがあるのにタグのない語がある場合と、ほとんどの行がスペース区切りなのにタブが
ある場合です。

```text
Error: corpus corpus.txt: invalid data: line 2: '猫' has no UPOS tag, but 3 of the 4 words of the corpus have one ('word/NOUN')
```

## 出力

コーパスに対するモデルの指標を stderr に出力します。次は、同梱の
`japanese.model` を学習したときの出力です:

```text
Result Metrics (on the corpus):
  Accuracy: 100.00% ( 270163 )
  Macro Precision: 100.00%
  Macro Recall: 100.00%
  Features: 39501
```

`--pos` では、境界とタグの 2 つに分かれます:

```text
Result Metrics (on the corpus):
  Stage 1 (boundary) Accuracy: 100.00% ( 277213 )
  Stage 1 (boundary) Macro Precision: 100.00%
  Stage 1 (boundary) Macro Recall: 100.00%
  Stage 2 (tagging) Accuracy: 99.09% ( 168333 )
  Stage 2 (tagging) Macro Precision: 98.96%
  Stage 2 (tagging) Macro Recall: 98.77%
```

モデルはこのテキストを学習しているので、これらの値から品質はほとんど分かりません。
品質は、学習に使っていないテキストで [`litsea evaluate`](evaluate.md) を使って
測ってください。

## エポック数の選び方

`--dev` を付けると、エポックごとに正解のコーパスでモデルを採点します。点は、その
エポック数で学習したモデルを `litsea evaluate` で採点した値と同じです:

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

選んだ `--epochs` で、もう一度学習してください。点はモデルに影響しません。書き出すのは
最も点の高いモデルではなく、最後のエポックの後のモデルです。`--prune` を付けると、
1 回目ではなく 2 回目の学習のエポックを採点します。`--pos` を付けるとタグ付きの語の
F1 も出力します。

## Ctrl+C

- **1 回目の Ctrl+C**: 学習を終え、その時点のモデルを書き出します。`--prune` を付けた
  ときは、その場合も特徴量は `N` 個以下です
- **2 回目の Ctrl+C**: モデルを書き出さずにコマンドを終えます

## ブースティング

`--adaboost` を付けると、[AdaBoost](../algorithm/adaboost.md) で学習します。1 回の
ブースティングで特徴量を 1 つ選ぶので、特徴量の数はその回数を超えず、非常に小さい
モデルになります。数メガバイトのモデルを使えるなら、パーセプトロンのほうがずっと
良い品質になります。UD Japanese-GSD で `-i 500 -t 0.0001` とすると、特徴量 115 個、
3 KB のモデルになり、test 分割での単語 F1 は 84.45% です:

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

`-i` と `-t` の既定値では、学習が早く終わります。`0.0001` のような閾値から始めて、
モデルの大きさを `-i` で決めてください。`-m` は、この方法で学習したモデルの続きから
学習します（[モデルの再学習](../training-guide/retraining-models.md)を参照）。
