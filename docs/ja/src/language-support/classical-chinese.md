# 古典中国語（漢文）

Litseaは、UD Classical_Chinese-Kyoto のアノテーションに従った古典中国語
（文言、漢文）の単語分割と品詞推定をサポートしています（issue #334）。言語は
`Language::ClassicalChinese` で、名前は `classical_chinese`、ISO 639-3 コードでは
`lzh` です。

Kyoto では、ほぼすべての語が 1 文字です。train split の 374,560 語のうち
361,465 語（96.50%）が 1 文字の語です。現代中国語のモデルはこのテキストに
合いません。Kyoto の test split で、`chinese.model` の単語 F1 は 43.86%、
`chinese_pos.model` の単語 F1 は 44.58%、タグ付き単語 F1 は 18.62% ですが、
すべての文字の後で区切るだけで 95.35% になります。

## 文字タイプ

古典中国語は、[中国語](chinese.md#文字タイプ)の 9 つの文字タイプをそのまま
使います。中国語の 36 個の現代語の機能語の文字を `F` とすることも同じです。
古典語の一覧は役に立ちませんでした。train split で `ADP`、`AUX`、`CCONJ`、
`PART`、`PRON`、`SCONJ` のいずれかと半分以上の回数タグ付けされた 1 文字の語の
うち、最も頻度の高い 36 個
（之也而者其於為是矣所與可自爲此乎何能兮欲吾我焉于敢哉或己爾彼耳斯孰某些予）
を `F` にすると、held-out の単語 F1 は +0.01 ポイント変わりました（標準誤差
0.03。[設定の選び方](#設定の選び方)を参照）。

中国語と同じく、U+FFFF を超える漢字は `O` です。U+FFFF を超える CJK
表意文字を `X` に分類することは試していません: dev split でそうした文字を含む
語は 9 語です。

## 特徴量テンプレート

モデルはベーステンプレート（38 個。tag-free の分割モデルはそのうちタグを読まない
22 個）だけを使い、`WC`、`TW`、`QW` は使いません
（[特徴量抽出](../algorithm/feature-extraction.md#言語固有の特徴量)を参照）。
どのグループも、tag-free のモデルのベーステンプレートに加えたときの最良の
held-out の単語 F1 の変化は、1 標準誤差未満でした:

| テンプレート | held-out の単語 F1 | ベーステンプレートとの差 |
|--------------|-------------------:|-------------------------:|
| ベース、tag-free | 95.21% | -- |
| ベース、タグ特徴量あり | 95.21% | -0.00（SE 0.02） |
| `WC` あり | 95.15% | -0.06（SE 0.06） |
| `TW` あり | 95.20% | -0.01（SE 0.02） |
| `QW` あり | 95.19% | -0.02（SE 0.02） |
| 3 つすべてあり | 95.17% | -0.04（SE 0.06） |

各行は、5〜100 エポックと、10,000 特徴量から剪定なしまでの剪定の範囲で、
その条件の最良の設定です。そのため `classical_chinese.model` は、`korean.model`
や `english.model` と同じく tag-free です。

## 設定の選び方

Kyoto の 3 つの split は、同じ作品から切り出されています。`sent_id` の
プレフィックスを作品とみなすと、train split には 8 作品があり、そのうち 6 作品は
dev split か test split にも現れます:

| ID | 作品 | Train | Dev | Test |
|----|------|:-----:|:---:|:----:|
| KR1h0004 | 論語 | あり | あり | あり |
| KR1h0001 | 孟子 | あり | あり | あり |
| KR1d0052 | 禮記 | あり | あり | あり |
| KR2b0041 | 十八史略 | あり | あり | あり |
| KR4a0001 | 楚辭 | あり | あり | あり |
| KR2e0003 | 戰國策 | あり | あり | あり |
| KR4h0169 | 唐詩三百首 | あり | -- | -- |
| KR6c0023 | 金剛般若波羅蜜經 | あり | -- | -- |
| KR6f0082 | 佛說阿彌陀經 | -- | あり | -- |
| KR6c0127 | 摩訶般若波羅蜜大明呪經 | -- | -- | あり |

作品名はツリーバンクの README から取り、README のリンクにある ID と、README が
split ごとに挙げる章の名前で対応付けました。README は 金剛般若波羅蜜經 を
dev split に、佛說阿彌陀經 を train split に置いていますが、r2.18 のファイルでは
表のとおり逆です。

そのため dev split と test split は、大半がモデルの学習で見た作品を測ることに
なります: dev の語のうち train split にない語は 3.61%、test の語では 1.41% です。
同梱モデルが実際に見るのは大半がほかの作品なので、どの設定も dev split では
なく、train split の 8 作品に対する **leave-one-document-out**（LODO）で
選びました: 7 作品で学習し、除いた 1 作品を段落ごとに採点し、8 つのスコアを
平均します。そのため各作品は 1 回ずつ数えられます。最良値から 1 標準誤差
（作品ごとの差を対にして求めた標準誤差）以内の設定のうち、最も小さいモデルを
残しました。

この規則で結果は変わります。dev split で選んでいれば、タグ特徴量ありで
30 エポック、30,000 特徴量に剪定したモデルが選ばれていました。このモデルは
dev split では、LODO で選んだモデル（40,000 特徴量）より 0.32 ポイント高いものの、
LODO では 0.68 ポイント低く、8 作品すべてで劣ります。

学習で見ていない作品での品質は、作品によって大きく異なります。同梱モデルの
設定で、除いた作品ごとの値は次のとおりです:

| 作品 | 語数 | 分割の単語 F1 | 品詞モデルの単語 F1 | 品詞モデルのタグ付き単語 F1 |
|------|-----:|--------------:|--------------------:|----------------------------:|
| 禮記 | 91,133 | 99.10% | 99.03% | 84.93% |
| 孟子 | 23,910 | 98.75% | 98.51% | 87.45% |
| 論語 | 10,460 | 98.28% | 98.04% | 86.04% |
| 十八史略 | 95,623 | 92.38% | 92.09% | 74.27% |
| 戰國策 | 117,263 | 97.43% | 97.23% | 85.86% |
| 楚辭 | 10,576 | 97.76% | 97.81% | 78.82% |
| 唐詩三百首 | 21,229 | 96.04% | 96.17% | 80.53% |
| 金剛般若波羅蜜經 | 4,366 | 81.81% | 81.66% | 67.54% |

8 作品の平均は、分割が 95.19%、品詞モデルが 95.07% と 80.68% です。ほかから
来たテキストでは、test のスコアではなく、この範囲の値を見込んでください。

## 文と段落

Kyoto の文は短く（train split で平均 5.21 文字）、実際のテキストは段落の形で
現れます。`litsea corpus convert --paragraphs` は、代わりに 1 行に 1 段落を出力します:
2 つの `# newpar` または `# newdoc` コメントの間の文をつないだもので、train
split では平均 96.70 文字です。dev の段落で、文だけで学習したモデルは単語 F1
94.66%、タグ付き単語 F1 81.65% で、文の後に段落をつないで学習したモデルは
95.07% と 83.56% でした（分割は 30 エポック、品詞は `full` で 20 エポック）。
そのため同梱のどちらのモデルも、train split の文の後にその段落をつないだ
コーパスで学習しています
（[コーパスの準備](../training-guide/preparing-corpus.md#1行1段落)を参照）。

## 句読点

Kyoto のテキストには句読点がありません: train split で `PUNCT` とタグ付け
された語は 5 語（すべて “）で、dev split と test split には 1 つもありません。
分割モデルは各記号をそれぞれ 1 語にし、`classical_chinese_pos.model` は
ほとんどの記号を語のようにタグ付けします。golden テストが固定している
句読点付きの文では、すべての記号が `VERB` になります:

```text
子/NOUN 曰/VERB ：/VERB 「/VERB 學/VERB 而/CCONJ 不/ADV 思/VERB 則/ADV 罔/VERB 。/VERB 」/VERB
```

ほかの記号やほかの文脈では別のタグになります。train split で `PUNCT` と
タグ付けされた唯一の記号 “ は `PUNCT` になります:

```text
子/NOUN 曰/VERB ，/VERB 學/VERB 而/CCONJ 時/NOUN 習/VERB 之/SCONJ ；/NOUN 不/ADV 亦/ADV 說/VERB 乎/PART ？/VERB
子/NOUN 曰/VERB “/PUNCT 學/VERB 而/CCONJ 時/NOUN 習/VERB 之/PRON ”/NOUN
```

## 別の文字の語

Kyoto のテキストには別の文字の字が無く、モデルはそうした語を 1 字ずつ切っていました。12 種類の
別の文字の語で試すと、1 語のまま残るものはありませんでした。そこで `litsea corpus augment` が、
名詞か名前の位置に `Ухнп` のような作った語を置いた文を 100 文足します。これで、試した語のうち
`classical_chinese.model` では 99.9%、`classical_chinese_pos.model` ではすべてが 1 語のまま残ります
（issue #591。[別の文字の語](overview.md#別の文字の語)を参照）。

Kyoto のテキストには空白もほとんど無く、モデルは空白を隣のラテン文字の語につなげていました。そこで、どの空白も
セグメンターが独立したトークンにします（issue #594。[空白を入れずに書く言語の空白](overview.md#空白を入れずに書く言語の空白)を
参照）。空白のあるラテン文字の名前のうち、`classical_chinese.model` が正しく切れたのは 5.2% でしたが、これで
89.4% になりました。残りのほとんどは、イニシャル（`K.`）のピリオドが別のトークンになるものです。

## 学習済みモデル

どちらのモデルも、UD Classical_Chinese-Kyoto r2.19 の train split（74,609 文、
4,020 段落）で学習しています。test split は、文ごとと段落ごとの形で
`resources/eval/` にあります。そのスコアが高いのは test split が train split と
作品を共有しているためで、ほかのテキストに対する見積もりは上の LODO の値です。

### classical_chinese.model

- **学習コーパス**: train split（文の後に段落をつないだもの）に、別の文字の語のある 100 文を
  足したもの（78,729 行）
- **学習オプション**: tag-free、ベーステンプレートのみ、Averaged Perceptron を
  20 エポック学習、特徴量ごとに 1 つの重みへ畳み込み、`|weight|` 上位 20,000
  特徴量に剪定した後、その特徴量だけで学習し直し -- 詳しい手順は
  [モデルを作る](#モデルを作る)を参照。2 回目の学習をせず
  40,000 特徴量だった issue #504 より前は、LODO の値は 95.21% でした
- **単語 F1（LODO）**: 95.19%（作品ごとに 81.81%〜99.10%）
- **単語 F1（dev）**: 文ごとに 95.17%、段落ごとに 95.07%
- **単語 F1（test）**: 文ごとに 98.32%、段落ごとに 98.21%
- **境界 F1（test）**: 文ごとに 99.29%、段落ごとに 99.39%
- **ファイルサイズ**: 約 567 KB

### classical_chinese_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定
- **stage-2 特徴量セット**: `balanced`、7 エポック
- **単語 F1 / タグ付き単語 F1（LODO）**: 95.07% / 80.68%（タグ付きは作品ごとに
  67.54%〜87.45%）
- **単語 F1 / タグ付き単語 F1（dev）**: 文ごとに 94.61% / 84.27%、段落ごとに
  94.47% / 83.03%
- **単語 F1 / タグ付き単語 F1（test）**: 文ごとに 98.03% / 87.72%、段落ごとに
  98.02% / 86.50%
- **ファイルサイズ**: 約 5.9 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#classical_chinese_posmodel)を参照

## モデルを作る

ツリーバンクから `classical_chinese.model` と `classical_chinese_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/classical_chinese` に入ります。
手順 4 の 2 つの学習は、それぞれ 170 MB と 300 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD Classical_Chinese-Kyoto のリリース r2.19 を取得します:

```sh
kyoto=$(bash scripts/corpus/download_udtreebank.sh -l lzh -o data/classical_chinese)
```

### 3. コーパスを作る

コーパスは、train 分割の文の後に、その段落をつないだものです
（[文と段落](#文と段落)を参照）。`litsea corpus augment` が、[別の文字の語](#別の文字の語)を含む文を
100 文足します:

```sh
litsea corpus convert "$kyoto" data/classical_chinese/sentences.tsv
litsea corpus convert --paragraphs "$kyoto" data/classical_chinese/paragraphs.tsv
cat data/classical_chinese/sentences.tsv data/classical_chinese/paragraphs.tsv > data/classical_chinese/converted.tsv
litsea corpus augment -l classical_chinese data/classical_chinese/converted.tsv data/classical_chinese/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l classical_chinese --epochs 20 --tag-free --prune 20000 data/classical_chinese/corpus.tsv data/classical_chinese/classical_chinese.model
litsea train -l classical_chinese --pos --epochs 7 --stage2-features balanced data/classical_chinese/corpus.tsv data/classical_chinese/classical_chinese_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "學而時習之不亦說乎" | litsea segment data/classical_chinese/classical_chinese.model
echo "子曰君子不器" | litsea segment data/classical_chinese/classical_chinese_pos.model
```

## 学習データのライセンス

ツリーバンクの `LICENSE.txt` は CC BY-SA 4.0 ですが、README のメタデータには
"License: PD" とあります。`resources/eval/` のゴールドファイルは、ほかの
ツリーバンクのものと同じく CC BY-SA 4.0 で配布しています
（[ライセンス](../license.md#評価データcc-by-sa-40)を参照）。

## 使用例

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
# 學 而 時 習 之 不 亦 說 乎

echo "子曰君子不器" | litsea segment ./models/classical_chinese_pos.model
# 子/NOUN 曰/VERB 君子/NOUN 不/ADV 器/NOUN
```
