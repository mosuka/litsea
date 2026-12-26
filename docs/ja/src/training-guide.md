# トレーニングガイド

このガイドでは、Litsea で独自の単語分割モデルと品詞推定モデルを学習する手順を説明します。

学習データには [Universal Dependencies (UD)](https://universaldependencies.org/) のツリーバンクを使います。

## 手順

1. [コーパスを準備する](training-guide/preparing-corpus.md)
2. `litsea train` で[モデルを学習する](training-guide/training-models.md)
3. 学習に使っていないテキストで、`litsea evaluate` を使って[評価する](training-guide/evaluating-models.md)

日本語の例:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
bash scripts/corpus_udtreebank.sh -p "$conllu_file" corpus.txt

# Word segmentation
litsea train -l japanese --epochs 50 corpus.txt my.model

# Word segmentation and POS tagging
litsea train -l japanese --pos --epochs 50 corpus.txt my_pos.model
```

`-p` は、コーパスの各語に UPOS タグを付けます。タグ付きのコーパス 1 つから、どちらの
種類のモデルも学習できます。

## 言語ごとの違い

手順はどの言語でも同じです。違うのは次の 2 点です:

1. **`-l`** で、言語ごとの文字種の分類と特徴量テンプレートを選びます（たとえば日本語は、
   8 種の文字種と、`WC` と `TW` のテンプレートを使います。
   [言語間の違い](language-support/overview.md#言語間の違い)を参照）。そのため、モデルは
   その言語にしか使えません
2. **テキストに空白がある言語は、空白を保持するコーパスの形式を使います**
   （[言語間の違い](language-support/overview.md#言語間の違い)に一覧があります）。
   たとえば韓国語と英語は語と語の間に空白を入れて書くので、空白が最も強い境界の手がかりに
   なります。タイ語は句と句の間に空白を入れます。ベトナム語は音節と音節の間に空白を入れ、
   その空白は語と語の間だけでなく語の中にもあります。これらのコーパスは、空白をトークンと
   して残し（`corpus_udtreebank.sh -s`）、トークンをタブで区切ります。`litsea train` は、
   タブの有無からコーパスの形式を判定します

```sh
# Text without spaces, such as Japanese
bash scripts/corpus_udtreebank.sh -p "$conllu_file" corpus.txt
litsea train -l japanese corpus.txt my.model

# Text with spaces, such as Korean
bash scripts/corpus_udtreebank.sh -p -s "$conllu_file" corpus.tsv
litsea train -l korean corpus.tsv my.model
```

同梱モデルのコーパスには、さらに手順を加えたものがあります:

- 古典中国語のコーパスには、文の後に同じテキストを段落にしたものを加えます
  （`corpus_udtreebank.sh -j`。[コーパスの準備](training-guide/preparing-corpus.md#1行1段落)を参照）
- ベトナム語のコーパスは、文の 4 分の 1 を、句読点を語に付けた形に書き換えます
  （`attach_punctuation.py`。[コーパスの準備](training-guide/preparing-corpus.md#句読点を語に付ける)を参照）
- 広東語のコーパスは、UD Cantonese-HK を 5 回繰り返した後に、UD Chinese-GSD の train
  分割を続けたものです
- ラオ語のコーパスは `scripts/corpus_hvulao.py` で HVULao_NLP から、古典チベット語の
  コーパスは `scripts/corpus_tibetan.py` で Tibetan in Digital Communication から作ります。
  どちらもツリーバンクではありません
- フランス語のコーパスは、3 つのツリーバンクをつなぎ、文の半分を組版のスタイルで
  書き換えます（`scripts/typeset_french.py`。[フランス語](language-support/french.md#組版)を参照）。
  スペイン語のコーパスも、2 つのツリーバンクで同じことをします
  （`scripts/typeset_spanish.py`）。ポルトガル語のコーパスは、6 つのツリーバンクを
  書き換えずにつなぎます

同梱モデルそれぞれのコマンドと設定は、[学習手順](pre-trained-models.md#学習手順)に
あります。

## その他のトピック

- [モデルの評価](training-guide/evaluating-models.md) -- モデル品質の評価
- [モデルの再学習](training-guide/retraining-models.md) -- 新しいデータでのモデルの更新
