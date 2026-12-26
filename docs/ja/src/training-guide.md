# トレーニングガイド

このガイドでは、Litsea で独自の単語分割モデルと品詞推定モデルを学習する手順を説明します。

両方のワークフローとも、データソースとして [Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks を使用します。

## 単語分割（AdaBoost）

1. UD Treebank をダウンロードして[コーパスを準備](training-guide/preparing-corpus.md): `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp) && bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt`
2. コーパスから[特徴量を抽出](training-guide/extracting-features.md)する
3. AdaBoost で[モデルを訓練](training-guide/training-models.md)する

## 品詞推定（二段構成）

1. UD Treebank をダウンロードして[品詞付きコーパスを準備](training-guide/preparing-corpus.md): `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp) && bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt`
2. [二段構成の特徴量を抽出](training-guide/extracting-features.md): `litsea extract --pos -l japanese pos_corpus.txt features`
3. [二段構成の POS モデルを訓練](training-guide/training-models.md): `litsea train --pos --num-epochs 50 features model.model`

## 言語ごとの違い

パイプライン（準備 → 抽出 → 学習）とスクリプトは全言語で共通です。
言語固有なのは次の 2 点だけです:

1. **`extract` の `-l` フラグ** — 言語別の文字種分類と特徴テンプレートを選択します
   （たとえば日本語は、8 種の文字種と、`WC` と `TW` のテンプレートを使います。
   [言語間の違い](language-support/overview.md#言語間の違い)を参照）。このためモデルは
   言語専用になります
2. **テキストに空白がある言語は空白保持 TSV コーパス形式を使用**（[言語間の違い](language-support/overview.md#言語間の違い)を参照） — たとえば韓国語と英語は
   単語間に空白を持つ表記で、空白が最も強い境界シグナルです。タイ語は句と句の
   間に空白を持ちます。ベトナム語は音節と音節の間に空白を置き、その空白は語と語の
   間だけでなく語の中にもあります。そのためそれぞれのコーパスは空白をトークンとして保持します（`corpus_udtreebank.sh -s` +
   `litsea extract --format tsv`）。日本語や中国語のような言語は空白を使わない
   表記のため、従来の空白区切り形式を使います。古典中国語のコーパスには、文の
   後に同じテキストを段落にしたものを加えます（`corpus_udtreebank.sh -j`。
   [コーパスの準備](training-guide/preparing-corpus.md#1行1段落)を参照）。
   ベトナム語のコーパスは、文の 4 分の 1 について、句読点を語に付けた形に書き換えます
   （`attach_punctuation.py`。[コーパスの準備](training-guide/preparing-corpus.md#句読点を語に付ける)を参照）。
   広東語のコーパスは、UD Cantonese-HK を 5 回繰り返した後に UD Chinese-GSD の
   train 分割を続けたもので、ラオ語のコーパスは `corpus_udtreebank.sh` ではなく
   `scripts/corpus_hvulao.py` で HVULao_NLP から作り、古典チベット語のコーパスは
   `scripts/corpus_tibetan.py` で Tibetan in Digital Communication から作り、フランス語のコーパスは 3 つのツリーバンクを
   つないで、文の半分を組版のスタイルで書き換えます（`scripts/typeset_french.py`。
   [フランス語](language-support/french.md#組版)を参照）。スペイン語のコーパスも、2 つの
   ツリーバンクで同じことをします（`scripts/typeset_spanish.py`）。ポルトガル語の
   コーパスは、6 つのツリーバンクを書き換えずにつなぎます
   （[学習手順](pre-trained-models.md#学習手順)を参照）

```sh
# Text without spaces, such as Japanese: space-separated corpus
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt
litsea extract -l japanese corpus.txt features.txt

# Text with spaces, such as Korean: space-preserving TSV corpus
bash scripts/corpus_udtreebank.sh -s "$conllu_file" corpus.tsv
litsea extract -l korean --format tsv corpus.tsv features.txt
```

`train` ステップのコマンドの形はどの言語でも同一ですが、実際に使う
ハイパーパラメータは異なります。`litsea train` でゼロから通常の AdaBoost
モデルを学習する場合、`-t 0.0001 -i 20000`（[モデルの学習](training-guide/training-models.md)を参照）は
良い出発点ですが、これは同梱の単語分割モデル（`<language>.model`）が
使っている値ではありません。それらのモデルは、言語ごとに異なるエポック数を使い、
一部の言語では剪定も行う別の手順で学習されています。実際の手順は
[学習手順](pre-trained-models.md#学習手順)を参照してください。

## その他のトピック

- [モデルの評価](training-guide/evaluating-models.md) -- モデル品質の評価
- [モデルの再訓練](training-guide/retraining-models.md) -- 既存モデルの微調整
