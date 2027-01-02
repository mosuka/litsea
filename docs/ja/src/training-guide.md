# トレーニングガイド

このガイドでは、Litsea で独自の単語分割モデルと品詞推定モデルを学習する手順を説明します。

学習データには [Universal Dependencies (UD)](https://universaldependencies.org/) のツリーバンクを使います。

## 手順

1. [コーパスを準備する](training-guide/preparing-corpus.md)
2. `litsea train` で[モデルを学習する](training-guide/training-models.md)
3. 学習に使っていないテキストで、`litsea evaluate` を使って[評価する](training-guide/evaluating-models.md)

日本語の例:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)
litsea corpus convert --format space "$conllu_file" corpus.txt

# Word segmentation
litsea train -l japanese --epochs 50 corpus.txt my.model

# Word segmentation and POS tagging
litsea train -l japanese --pos --epochs 50 corpus.txt my_pos.model
```

コーパスのどの語にも UPOS タグが付き、1 つのコーパスから、どちらの種類のモデルも
学習できます。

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
   して残し、トークンをタブで区切ります。`litsea corpus convert` は、`--format space` を
   付けなければこの形式を書き出します。`litsea train` は、タブの有無からコーパスの形式を
   判定します

```sh
# Text without spaces, such as Japanese
litsea corpus convert --format space "$conllu_file" corpus.txt
litsea train -l japanese corpus.txt my.model

# Text with spaces, such as Korean
litsea corpus convert "$conllu_file" corpus.tsv
litsea train -l korean corpus.tsv my.model
```

同梱モデルのコーパスには、さらに手順を加えたものがあります:

- 英語、ベトナム語、フランス語、スペイン語、ポルトガル語、ロシア語、ドイツ語、インドネシア語、オランダ語、
  チェコ語、イタリア語のコーパスは `litsea corpus augment` を通します。ベトナム語の文の 4 分の 1 を句読点を語に付けた形に、
  フランス語、スペイン語、ロシア語、ドイツ語、オランダ語、チェコ語の文の半分と、イタリア語の文の 6 割を
  組版のスタイルに書き換え、インドネシア語の一部の文の `persen` を `%` に書き換え、ドイツ語、インドネシア語、チェコ語の
  テキストを直します。11 言語のすべてに `Prof.` などの略語のための文を、インドネシア語には `rumahku` の
  `ku` のような付く語のための文も、オランダ語には `300 m.` のような文末のための文も、
  イタリア語には動詞の後の代名詞、金額、複合語のための文も足します
  （[コーパスの準備](training-guide/preparing-corpus.md#ツリーバンクにないもの)を参照）。
  ヘブライ語のコーパスも通し、一部の数を変えます。UD Turkish-BOUN のコーパスも通し、略語のための文を足して、
  一部の数を変えます。ルーマニア語のコーパスも通し、略語と付く語のための文を足します。
  ルーマニア語とチェコ語では、どの文も記号を外してもう一度加えます
- トルコ語、ルーマニア語、イタリア語、ヒンディー語、アラビア語のツリーバンクは、先に `litsea corpus convert` の
  `-l turkish`、`-l romanian`、`-l italian`、`-l hindi`、`-l arabic` で語の切り方を揃えます
  （[コーパスの準備](training-guide/preparing-corpus.md#切り方の揃っていない語トルコ語ルーマニア語イタリア語ヒンディー語アラビア語)を参照）。
  UD Czech-CAC は、`-l czech` で空白の位置を直します
- この 14 言語と、韓国語、ペルシア語、ヒンディー語、アラビア語、アフリカーンス語、マラーティー語のコーパスは、その後 `litsea corpus join` を通し、一部の文を 1 行に
  つなぎます（[コーパスの準備](training-guide/preparing-corpus.md#1-行に複数の文)を参照）
- 古典中国語のコーパスには、文の後に同じテキストを段落にしたものを加えます
  （`litsea corpus convert --paragraphs`。[コーパスの準備](training-guide/preparing-corpus.md#1行1段落)を参照）
- いくつかのツリーバンクをつないだコーパスもあります。中国語、スペイン語、
  ロシア語、ヘブライ語、ルーマニア語、オランダ語、チェコ語は 2 つ、フランス語とインドネシア語は 3 つ、トルコ語とイタリア語は 4 つ、ポルトガル語は
  6 つです
- ヒンディー語のコーパスは、UD Hindi-PUD のニュースの 500 文を 5 回繰り返した後に、言語モデルで品詞を付けた
  ヒンディー語版 Wikipedia の 11,000 行（`resources/train/`）を続けたものです
  （[ヒンディー語](language-support/hindi.md#品詞を付けた-wikipedia-の文)を参照）
- アラビア語のコーパスは、UD Arabic-PUD のニュースの 500 文を 10 回繰り返した後に、言語モデルで語に切って品詞を
  付けたアラビア語版 Wikipedia の 11,000 行と Tatoeba の 5,000 文（`resources/train/`）を続けたものです
  （[アラビア語](language-support/arabic.md#品詞を付けた文)を参照）
- アフリカーンス語のツリーバンクは、先に `litsea corpus convert -l afrikaans` で品詞を直します。コーパスは、ツリーバンクを 3 回
  繰り返した後に、言語モデルで品詞を付けたアフリカーンス語版 Wikipedia の 11,000 行と Tatoeba の 4,781 文（`resources/train/`）を
  続けたものです（[アフリカーンス語](language-support/afrikaans.md#品詞を付けた文)を参照）
- マラーティー語の 2 つのツリーバンクは、先に `litsea corpus convert -l marathi` で語の切り方と品詞を揃えます。コーパスは、
  2 つのツリーバンクを 3 回繰り返した後に、言語モデルで品詞を付けたマラーティー語版 Wikipedia の 21,000 行と Tatoeba の 5,000 文
  （`resources/train/`）を続けたものです（[マラーティー語](language-support/marathi.md#品詞を付けた文)を参照）
- ポーランド語のコーパスは UD のツリーバンクではなく、`scripts/corpus/corpus_nkjp.py` が NKJP1M-SGJP の語に UD の品詞を
  付けたものです。`litsea corpus augment` を通し、語尾の付いた動詞と、それに見える語の文を足し、一部の数を変え、どの段落も記号を
  外してもう一度加えます。`litsea corpus join` は通しません（[ポーランド語](language-support/polish.md#加える文)を参照）
- ロシア語のコーパスには、UD Russian-Taiga の本の後に、Taiga の短い文章と UD Russian-GSD を
  3 回ずつ入れます
- ドイツ語のコーパスからは、UD German-GSD の新聞を除きます。ルーマニア語のコーパスからは、
  UD Romanian-RRT の 3 つの出典を除き、残りは 2 回入れます。オランダ語のコーパスからは、
  UD Dutch-Alpino の 60 文を除きます。チェコ語のコーパスからは、目印が何を表すか分からない
  UD Czech-CAC の 1,403 文を除きます
- 広東語のコーパスは、UD Cantonese-HK を 5 回繰り返した後に、UD Chinese-GSD の train
  分割を続けたものです
- ラオ語のコーパスは `scripts/corpus/corpus_hvulao.py` で HVULao_NLP から、古典チベット語の
  コーパスは `scripts/corpus/corpus_tibetan.py` で Tibetan in Digital Communication から作ります。
  どちらもツリーバンクではありません
- ヒンディー語のコーパスは、UD Hindi-PUD のニュースを 5 回繰り返した後に、
  `resources/train/hindi_wikipedia.tsv` にある品詞付きのヒンディー語版 Wikipedia の文を続けたものです

各言語のページに、同梱モデルを作るコマンドがあり、コピーして流せます。全モデルの設定と
各ページへのリンクは、[学習手順](pre-trained-models.md#学習手順)にあります。

## その他のトピック

- [モデルの評価](training-guide/evaluating-models.md) -- モデル品質の評価
- [モデルの再学習](training-guide/retraining-models.md) -- 新しいデータでのモデルの更新
