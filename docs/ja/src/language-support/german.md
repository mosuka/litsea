# ドイツ語

Litsea は、ドイツ語（Deutsch）の単語分割と品詞推定に対応しています。モデルは、Universal
Dependencies r2.19 の UD German-GSD で学習しています（issue #439）。言語は
`Language::German` で、名前は `german`、ISO 639-1 のコードでは `de` です。

ドイツ語は語の間に空白を入れて書くため、ほとんどの境界は空白で決まります。モデルが
判定するのは、句読点の周りの境界です: どのピリオドが略語や序数の一部か（`bzw.`、
`am 3. Oktober`）、どの記号が語の中のものか（`1.200,50`、`1990–1995`）を決めます。

| UD German-GSD の部分 | train の文 | train の語 | |
|----------------------|-----------:|-----------:|-|
| レビュー | 1,496 | 18,683 | |
| Web（Wikipedia などのサイト） | 11,622 | 228,550 | |
| 新聞 | 695 | 11,934 | 使わない |

新聞は TIGER コーパスのもので、そのコーパス自体の利用条件が非商用の研究に限られているため、
モデルの学習に使っていません（[下](#学習データのライセンス)を参照）。

## 何を 1 語とするか

モデルはツリーバンクに従います:

- **ハイフンのある複合語**は、ハイフンで切ります: `US-Präsident` は `US`、`-`、
  `Präsident` です。`E-Mail` や `Karl-Marx-Straße` も、中にスラッシュやアスタリスクのある語
  （`und/oder`、`Schüler*innen`）も同じです。
- ハイフンのない複合語は、**部分に分けません**: `Donaudampfschifffahrt` は 1 語です。
- 前置詞と冠詞の**縮約**（`im`、`zum`、`zur`、`am`、`vom`、`beim`、`ins`）は 1 語のまま
  です。ツリーバンクはこれを 2 語（`in` と `dem`）と読みます。モデルは、最初の語のタグ
  `ADP` を付けます。
- **2 語の略語**は、空白があれば 2 語（`z. B.`）、なければ 1 語（`z.B.`）です。
- `geht's` の `s` は、アポストロフィを含めて 1 語です。

モデルの出力は、いつもこのとおりではありません。`Wie geht's?` では `geht's` が 1 語のまま
残ります。Web とメールのアドレスは、ツリーバンクでは 1 語ですが、中の記号で切れることが
あります（`info@example.de` は `@` の前後で切れます）。

## ツリーバンクのテキスト

UD German-GSD のテキストは、出所の書き方のとおりではありません。そのため `litsea corpus
augment -l german` は、ほかの処理の前にテキストを直します:

| ツリーバンク | 実際の文章 | 学習データでの数 | 直し方 |
|--------------|------------|-----------------:|--------|
| `Paul - Löbe - Haus` | `Paul-Löbe-Haus` | ハイフン 3,135 個 | 空白を詰める（14 個は残る） |
| `2004 / 05` | `2004/05` | スラッシュ 250 個 | 空白を詰める（2 個は残る） |
| `am 3.` と `Oktober 1990 ...` の 2 文 | 1 つの文 | 210 文 | 切れた文を捨てる |
| 文の途中の `bzw` と `.` の 2 語 | `bzw.` | 20 か所 | ピリオドを戻す |
| 文末の `usw` と `.` の 2 語 | | 97 文 | 文を捨てる |

複合語の一部を省いた所のハイフンには、空白を 1 つ残します: `Nord- und Ostsee`。切れた文と、
略語で終わる文を残すと、序数や略語のピリオドは 1 つの語だと教えることになります。

ほかのテキストでは、両側に空白のあるハイフンはダッシュです。`--no-mend` を付けるとテキストを
直しません。このツリーバンク以外のコーパスには、付けてください。

直すことの効果は、少し前のコーパスで、下に書く取り分けた Web の文を `low` のスタイルにして
測りました。空白を詰めないと、単語 F1 は 99.87% ではなく 99.46% でした。切れた文を捨てず、
ピリオドも戻さないと、語の一部であるピリオド（次の節を参照）のうち、残るものが 2〜3 ポイント
減りました。

## 略語と序数

行の途中にある文末のピリオドは語から切り、序数（`3.`）、ローマ数字（`Friedrich II.`）、
イニシャルと、`Dr.`、`St.`、`ca.`、`bzw.`、`z. B.`、`u. a.`、`n. Chr.`、`v. Chr.` などの略語の
ピリオドは残します。学習コーパスには、そのうち 151 個（序数 31 個、イニシャル 26 個を含む）のための文を
足しています（[コーパスの準備](../training-guide/preparing-corpus.md#略語)を参照）。そのうち
序数のある文は、どれも 5 つの文の写しです。ツリーバンクはそうした文のほとんどを 2 つに切って
いて、大文字で始まる語の前に序数がある文は、学習データにほかにありません。このほかに、
[短い名前](../training-guide/preparing-corpus.md#文の終わりの短い名前)で終わる文を 1,200 足しています。

ドイツ語版 Wikipedia の記事で、83 種類の箇所をそれぞれ最大 300 か所、合わせて 11,734 か所
調べました:

| 箇所 | `german.model` | `german_pos.model` |
|------|---------------:|-------------------:|
| ピリオドが語の一部: 残る | 9,806 のうち 9,556 | 9,806 のうち 9,547 |
| 行の途中で文を終える: 切れる | 1,928 のうち 1,923 | 1,928 のうち 1,917 |

モデルに見えるのはピリオドの前の 3 文字だけなので、次の誤りが残ります:

- `franz.`、`gest.`、`min.` はピリオドが切れます。`Art.` も、190 か所のうち、
  `german.model` では 159 か所、`german_pos.model` では 158 か所で切れます。`Art` は文末にも来る名詞で、`franz.` と
  `gest.` は終わりの同じ語（`Bilanz.`、`fest.`）がよく使われるため、これらのための文は
  足していません。
- 行の途中では、文末にある 1〜2 桁の数は、ほとんどが序数とみなされます: `Er ist 30. Sie ...` では
  ピリオドが残ります。
- 単位の後の文末は、略語とみなされることがあります: `700 m. Sie ...` は切れ、
  `950 kg. Sie ...` は切れません。上の箇所では、単位の後のピリオドを、300 か所のうち、
  `german.model` は 297 か所、`german_pos.model` は 290 か所で切りました。
- `griech.` と終わりの同じ語は、ピリオドが残ります: `Blech.`、`Pech.`。`german.model` では
  `frech.` もそうです。
- 大文字 1 文字はイニシャルとみなすため、`Vitamin C.` は行の途中ではピリオドが残ります。
- `11.–13. Juni` は `11.–13`、`.`、`Juni` になります。

`Art.` を登録した[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)を使えば、
1 語のまま残ります。

## 組版

ツリーバンクのレビューと Web の文章は、引用符を `"` で、ダッシュを `--` で書いています。
実際の文章の記号は違うため、`litsea corpus augment` が、学習用の文の半分を無作為に選び、中の
記号を 4 つのスタイルのどれかに書き換えます。選んだ文のうち、記号があったのは 497 文です:

| スタイル | 引用符 | ダッシュ | |
|----------|--------|----------|-|
| `low` | `„` `“` | `–` | |
| `nbsp` | `„` `“` | `–` | 序数と略語の後、単位の前はノーブレークスペース（U+00A0） |
| `angle` | `»` `«` | `–` | |
| `straight` | `"` `"` | `-` | |
| `swiss` | `«` `»` | `–` | 採点用 |

どのスタイルも `...` を `…` にし、エンダッシュを使うスタイルは、2 つの数の間もエンダッシュに
します（`1990–1995`）。

## 文字タイプ

ドイツ語は、フランス語の文字タイプを使います。英語の 7 つのコードで、アクセント付きの文字も
文字に入れるもの（`latin_char_type_id`）なので、`ä`、`ö`、`ü`、`ß` は小文字です。これらが `O` に
なる英語の文字タイプでも、スコアの差は標準誤差の 2 倍以内でした。

## 設定の選び方

設定は、レビューと新聞からなる dev split と、train split の Web の文から取り分けた最後の
10 分の 1、ドイツ語版 Wikipedia の箇所で選びました。test split は、同梱のモデルの採点だけに
使いました。採点はどれも、テキストを直して `low` のスタイルにしたものに対する値で、短い名前の文
（issue #536）を足す前に測りました。差には、
文に対する対にした差の標準誤差（SE）を付けています。

### 分割

単語 F1 です。「つないだ行」は、Web の文の一部を 1 行につないだものです。「残る」は、
Wikipedia でピリオドが語の一部である 70 種類の箇所での割合の平均、「切れる」は、文を終える
7 種類の箇所での割合の平均です:

| テンプレート | エポック | レビュー | 新聞 | Web | Web、つないだ行 | 残る | 切れる | サイズ |
|--------------|---------:|---------:|-----:|----:|----------------:|-----:|-------:|-------:|
| ベースのみ | 20 | 99.87% | 99.92% | 99.82% | 99.77% | 91.8% | 97.6% | 0.08 MB |
| `TW` あり | 5 | 99.81% | 99.95% | 99.82% | 99.79% | 94.2% | 97.6% | 0.17 MB |
| `TW` あり | 10 | 99.81% | 99.95% | 99.82% | 99.81% | 94.1% | 98.9% | 0.18 MB |
| **`TW` あり** | **20** | 99.87% | 99.95% | 99.85% | 99.84% | 94.2% | 99.1% | 0.18 MB |
| `TW` あり | 40 | 99.87% | 99.95% | 99.85% | 99.84% | 94.2% | 99.1% | 0.19 MB |
| `TW` と `QW` | 20 | 99.90% | 99.95% | 99.85% | 99.83% | 93.7% | 99.3% | 0.30 MB |
| `TW` と `WC` | 20 | 99.86% | 99.91% | 99.85% | 99.83% | 94.2% | 98.8% | 0.19 MB |

`TW` を加えると、つないだ行で 0.07 ポイント（SE 0.02。別のシードでは 0.04、SE 0.02）、
残すべきピリオドで 2 ポイント上がりました。`QW` と `WC` による単語 F1 の差は、どちらのシードでも
標準誤差の 2 倍以内でした。

### 品詞推定

品詞のタグ付き単語 F1 です:

| stage-2 特徴量 | エポック | レビュー | 新聞 | Web | Web、つないだ行 | サイズ |
|----------------|---------:|---------:|-----:|----:|----------------:|-------:|
| `balanced` | 20 | 91.02% | 92.56% | 92.20% | 92.11% | 4.36 MB |
| `full` | 10 | 92.74% | 93.62% | 93.80% | 93.75% | 4.14 MB |
| **`full`** | **20** | 92.80% | 93.50% | 93.82% | 93.78% | 4.43 MB |
| `full` | 40 | 92.81% | 93.43% | 93.78% | 93.73% | 4.65 MB |

`full` は `balanced` を 0.9〜1.8 ポイント上回りました（SE 0.13〜0.26）。エポック数による差は、
標準誤差の 2 倍以内でした。

学習データから新聞を外すと、dev split の新聞でのタグ付き単語 F1 が 94.5% から 93.7〜93.8% に
下がり、ほかのスコアは変わりませんでした（少し前のコーパスで測った値）。

## 学習済みモデル

どちらのモデルも、train split のレビューと Web の文章（13,118 文）で学習しています。テキストを
直して 308 文を捨て、略語と序数のための文を 5,300、短い名前で終わる文を 1,200 足し、一部の文を 1 行に
つないであります（14,596 行）。採点は、test split に対する `litsea evaluate` の値で、空白のトークンは採点に
含みません。「規則」は、モデルを使わずに、空白と、句読点や記号の 1 文字ごとに切ったものです。
「つないだ行」は、1 行に最大 5 文までつないだときの `german.model` の単語 F1 です。UD
German-PUD（ニュースと Wikipedia）には test split しかなく、モデルの学習に使っていません。

| test split | 文 | 規則 | `german.model` の単語 F1 | つないだ行 | `german_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|-------------------------:|-----------:|-----------------------------:|----------------:|
| PUD の Wikipedia | 500 | 98.74% | 99.84% | 99.83% | 99.84% | 91.16% |
| PUD のニュース | 500 | 98.99% | 99.70% | 99.70% | 99.66% | 90.98% |
| GSD、直して `low` のスタイル | 976 | 99.34% | 99.90% | 99.90% | 99.88% | 93.25% |
| そのうちレビュー | 300 | 99.03% | 99.77% | 99.73% | 99.65% | 92.35% |
| そのうち新聞 | 676 | 99.44% | 99.95% | 99.96% | 99.95% | 93.56% |
| GSD、ツリーバンクのまま | 977 | 96.24% | 97.67% | | 97.46% | 90.79% |

最後の行が低いのは、新聞の引用符のためです。ツリーバンクは新聞の引用符を、グレーブアクセント
2 つと、アポストロフィ 2 つで書いています。学習データに前者はなく、後者も 1 つだけです。記号だけを
書き換えると（`--no-mend`）、`german.model` の単語 F1 は 99.87% です。

PUD でタグ付き単語 F1 が低いのは、タグの付け方が違うためです。副詞のように修飾する語
（`advmod`）のうち、GSD が主に形容詞とする語は、学習データでは 2,949 語のうち 2,838 語が `ADJ`、
PUD では 229 語のうち 223 語が `ADV` です。`als` は、GSD ではほとんどが `ADP`（1,533 語のうち 1,268 語）で、PUD では 1 つも `ADP` では
ありません。

PUD の Wikipedia の文は `resources/eval/` にあります（`german_pud_wiki_test.tsv`）。ほかは入れて
いません（[下](#学習データのライセンス)を参照）。次のコマンドで、GSD の test split を作り直し、
モデルを採点できます:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l de -o /tmp)
litsea corpus convert "${train%-train.conllu}-test.conllu" /tmp/de_test.tsv
litsea corpus augment -l german --typeset 1 --style low --abbreviations 0 --short-names 0 \
  /tmp/de_test.tsv /tmp/german_test.tsv
litsea evaluate models/german.model /tmp/german_test.tsv
litsea evaluate models/german_pos.model /tmp/german_test.tsv
```

PUD のニュースは、次のコマンドで作り直せます:

```sh
pud=$(bash scripts/corpus/download_udtreebank.sh -l de-pud -o /tmp)
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > /tmp/de_pud_news.conllu
litsea corpus convert /tmp/de_pud_news.conllu /tmp/de_pud_news.tsv
litsea evaluate models/german.model /tmp/de_pud_news.tsv
litsea evaluate models/german_pos.model /tmp/de_pud_news.tsv
```

### german.model

- **学習コーパス**: 新聞を除いた UD German-GSD の train split。テキストを直し、文の半分を
  書き換え、略語と序数のための文と短い名前で終わる文を足し、一部の文をつないだもの（14,596 行、
  空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`、平均化パーセプトロンの学習を
  20 エポック、特徴量ごとに 1 つの重みに集約、剪定なし（7,559 特徴量） --
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: PUD の Wikipedia の文で 99.84%（適合率 99.85%、再現率 99.84%）、
  GSD で 99.90%
- **境界 F1（held-out）**: PUD の Wikipedia の文で 99.94%、GSD で 99.96%
- **ファイルサイズ**: 約 202 KB

### german_pos.model

- **アルゴリズム**: 二段構成の分割と品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW` あり、20 エポック
- **単語 F1（held-out）**: PUD の Wikipedia の文で 99.84%、GSD で 99.88%
- **タグ付き単語 F1（held-out）**: PUD の Wikipedia の文で 91.16%、GSD で 93.25%
- **ファイルサイズ**: 約 4.8 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#german_posmodel)を参照

## モデルを作る

ツリーバンクから `german.model` と `german_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/german` に入ります。
手順 4 の 2 つの学習は、それぞれ 280 MB と 510 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD German-GSD のリリース r2.19 を取得します:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l de -o data/german)
```

### 3. コーパスを作る

コーパスは train 分割です。
`awk` のコマンドは、文 1501〜2200 のニュースを除きます
（[学習データのライセンス](#学習データのライセンス)を参照）。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) がテキストを直し（[ツリーバンクのテキスト](#ツリーバンクのテキスト)を参照）、
文の半分を組版のスタイルに書き換え、略語と序数のための文と短い名前で終わる文を足し、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } { n = substr($4, 8) + 0 } n <= 1500 || n > 2200' \
  "$gsd" > data/german/train.conllu
litsea corpus convert data/german/train.conllu data/german/converted.tsv
litsea corpus augment -l german data/german/converted.tsv data/german/augmented.tsv
litsea corpus join data/german/augmented.tsv data/german/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l german --epochs 20 --tag-free data/german/corpus.tsv data/german/german.model
litsea train -l german --pos --epochs 20 --stage2-features full data/german/corpus.tsv data/german/german_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "Dr. Müller kam am 3. Mai mit der U-Bahn. Sie wohnt z. B. in Köln." | litsea segment data/german/german.model
echo "„Ja“, sagte sie im Haus." | litsea segment data/german/german_pos.model
```

## 学習データのライセンス

UD German-GSD は CC BY-SA 4.0 でライセンスされています。そのうち新聞は TIGER コーパスのもので、
そのコーパス自体の利用条件は非商用の研究に限られています。ツリーバンクは使用の許可を得て
いますが、モデルについては何も書かれていないため、学習データに入れていません。test split の
ほとんども同じコーパスのものなので、このリポジトリのゴールドファイルは、代わりに UD
German-PUD の Wikipedia の文（CC BY-SA 3.0）です。
[ライセンス](../license.md#ドイツ語の学習データcc-by-sa-40)を参照してください。

## 使用例

```sh
echo "Dr. Müller kam am 3. Mai mit der U-Bahn. Sie wohnt z. B. in Köln." | litsea segment ./models/german.model
# Dr.   Müller   kam   am   3.   Mai   mit   der   U - Bahn .   Sie   wohnt   z.   B.   in   Köln .

echo "„Ja“, sagte sie im Haus." | litsea segment ./models/german_pos.model
# „/PUNCT Ja/PROPN “/PUNCT ,/PUNCT  /X sagte/VERB  /X sie/PRON  /X im/ADP  /X Haus/NOUN ./PUNCT
```
