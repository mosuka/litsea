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

パイプライン（準備 → 抽出 → 学習）とスクリプトは 10 言語で共通です。
言語固有なのは次の 2 点だけです:

1. **`extract` の `-l` フラグ** — 言語別の文字種分類と特徴テンプレートを選択します
   （日本語 8 種、中国語 9 種、韓国語 10 種、英語 7 種、タイ語 9 種、古典中国語は
   中国語と同じ 9 種、ベトナム語は英語と同じ 7 種、広東語は中国語と同じ 9 種で
   機能語だけが独自、ラオ語はタイ語と同じ 9 種でラオ文字を含む、フランス語は英語と同じ 7 種でアクセント付きの
   ラテン文字を含む。韓国語・英語・タイ語・古典中国語・ベトナム語・ラオ語・フランス語は
   WC 特徴を使わず、ベトナム語だけが音節の `SY` 特徴を
   使います — [言語サポート概要](language-support/overview.md)を参照）。このためモデルは
   言語専用になります
2. **韓国語・英語・タイ語・ベトナム語・ラオ語・フランス語は空白保持 TSV コーパス形式を使用** — 韓国語・英語・フランス語は
   単語間に空白を持つ表記で、空白が最も強い境界シグナルです。タイ語とラオ語は句と句の
   間に空白を持ちます。ベトナム語は音節と音節の間に空白を置き、その空白は語と語の
   間だけでなく語の中にもあります。そのためそれぞれのコーパスは空白をトークンとして保持します（`corpus_udtreebank.sh -s` +
   `litsea extract --format tsv`）。日本語・中国語・古典中国語・広東語は空白を使わない
   表記のため、従来の空白区切り形式を使います。古典中国語のコーパスには、文の
   後に同じテキストを段落にしたものを加えます（`corpus_udtreebank.sh -j`。
   [コーパスの準備](training-guide/preparing-corpus.md#1行1段落)を参照）。
   ベトナム語のコーパスは、文の 4 分の 1 について、句読点を語に付けた形に書き換えます
   （`attach_punctuation.py`。[コーパスの準備](training-guide/preparing-corpus.md#句読点を語に付ける)を参照）。
   広東語のコーパスは、UD Cantonese-HK を 5 回繰り返した後に UD Chinese-GSD の
   train 分割を続けたもので、ラオ語のコーパスは `corpus_udtreebank.sh` ではなく
   `scripts/corpus_hvulao.py` で HVULao_NLP から作り、フランス語のコーパスは 3 つのツリーバンクを
   つないで、文の半分を組版のスタイルで書き換えます（`scripts/typeset_french.py`。
   [フランス語](language-support/french.md#組版)と[学習手順](pre-trained-models.md#学習手順)を参照）

```sh
# Japanese / Chinese / Classical Chinese / Cantonese: space-separated corpus
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt
litsea extract -l japanese corpus.txt features.txt

# Korean / English / Thai / Vietnamese / Lao / French: space-preserving TSV corpus
bash scripts/corpus_udtreebank.sh -s "$conllu_file" corpus.tsv
litsea extract -l korean --format tsv corpus.tsv features.txt
```

`train` ステップのコマンドの形は 10 言語とも同一ですが、実際に使う
ハイパーパラメータは異なります。`litsea train` でゼロから通常の AdaBoost
モデルを学習する場合、`-t 0.0001 -i 20000`（[モデルの学習](training-guide/training-models.md)を参照）は
良い出発点ですが、これは同梱の `japanese`/`chinese`/`korean`/`english`/`thai`/`classical_chinese`/`vietnamese`/`cantonese`/`lao`/`french` モデルが
使っている値ではありません。それらのモデルは、言語ごとに異なるエポック数を使い、
韓国語・ベトナム語・広東語・ラオ語・フランス語以外では剪定も行う別の手順で学習されています。実際の手順は
[学習手順](pre-trained-models.md#学習手順)を参照してください。

## その他のトピック

- [モデルの評価](training-guide/evaluating-models.md) -- モデル品質の評価
- [モデルの再訓練](training-guide/retraining-models.md) -- 既存モデルの微調整
