# スペイン語

Litseaは、Universal Dependencies r2.19 の 2 つのツリーバンクで学習した、
スペイン語（español）の単語分割と品詞推定をサポートしています（issue #474）。
言語は `Language::Spanish` で、名前は `spanish`、ISO 639-1 コードでは `es` です。

スペイン語は語の間に空白を入れて書くため、ほとんどの境界は与えられています。
残りはモデルが判定します: 動詞に続けて書く代名詞の前（`comprarlo` は `comprar` と
`lo`）と、句読点の前後です。句読点には、逆向きの記号 `¿` と `¡`、ギユメ、会話文の
ダッシュなどがあります。

| ツリーバンク | テキスト | 学習用の文 | 学習用の語 |
|--------------|----------|-----------:|-----------:|
| UD Spanish-AnCora | ニュース、一部は文学 | 14,287 | 453,040 |
| UD Spanish-GSD | ブログ、ニュース、レビュー、Wikipedia | 14,186 | 382,556 |

UD Spanish-PUD（ニュース、Wikipedia）と UD Spanish-COSER（農村部の話し言葉）には
test split しかないため、採点に使います。

## 縮約形と、動詞に付く代名詞

UD は、2 種類の書かれた語を、それが表す語に分けます: 縮約形の `del`（`de` + `el`）と
`al`（`a` + `el`）、そして代名詞を付けた動詞（`hacerse` = `hacer` + `se`、
`decírselo` = `decir` + `se` + `lo`）です。`litsea corpus convert` は、
これらを次のように扱います:

- **縮約形**は、分けずに最初の語のタグを付けて残します: `del/ADP`。語がトークンの
  綴りにならず、切り分けられないためです。フランス語の `du` と同じです
  （[フランス語](french.md#縮約形)を参照）。
- **動詞に付く代名詞**は、それだけで 1 語です: `hacer/VERB se/PRON`。敬意を表すために大文字で始めたものも
  同じですが（`decir` `Le`）、モデルは多くを切り離せません（[語の途中の大文字](overview.md#語の途中の大文字)を参照）。
- 代名詞が付いたときだけ動詞にアクセント記号が付く場合も同じです。UD が
  `situándose` に付けた語は `situando` と `se` で、つなぐと `situandose` になります。
  トークンは代名詞の前で切り、動詞はアクセント記号を残します:
  `situándo/VERB se/PRON`。この規則がないと、アクセント記号の有無によって、
  代名詞が切れたり切れなかったりします。

アクセント記号の規則は、どの言語でも同じです: 2 語目以降をつないだものがトークンの
末尾と一致し、残りと最初の語の違いがアキュートアクセント（`á` `é` `í` `ó` `ú`）だけ
なら、そこで切ります。ほかの同梱のツリーバンクにはこうしたトークンがないため、
それらのコーパスは変わりません。

| train split の複数語トークン | AnCora | GSD |
|------------------------------|-------:|----:|
| 分けずに残す | 8,603 | 6,331 |
| うち `ADP` + `DET` | 8,602 | 6,326 |
| 切る（語がトークンの綴りになる） | 1,375 | 938 |
| 切る（違いはアクセント記号だけ） | 152 | 215 |

分けずに残すほかの 6 個は、綴りが別の形で変わる動詞（`Sentaos` = `Sentad` + `os`）か、
綴りの誤りです。

命令形の後の代名詞は学習用のテキストに少なく、モデルは切らずに残すことがよくあり
ます: `Dámelo`（`da` + `me` + `lo`）は 1 語のままです。動詞全体では、同梱のモデルと
同じ設定の二段構成モデルが、AnCora の dev split にある、動詞に付く代名詞 175 個の
うち 172 個を、GSD の dev split では 106 個のうち 100 個を切ります。

## 組版

AnCora は、引用符をすべて U+0022 で書き、`«`、`»`、`“`、`”`、`—`、`…` を使いません。
また、`40%` や `19.100` と書きますが、ほかのテキストには `40 %` や `19 100` という
書き方もあり、間の空白はノーブレークスペースのことがよくあります。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) は、学習用の文の半分を
（各文を確率 0.5 で選びます）、等しい確率で選んだ次の 3 つのスタイルのどれかで
書き換えます:

| スタイル | 引用符 | `%` の前と数の中 |
|----------|--------|------------------|
| `curly` | `“` `”` | U+0020 |
| `angle` | `«` `»` | U+00A0 |
| `thin` | `«` `»` | U+202F |

どのスタイルも、アポストロフィを U+2019 で、`...` を `…` で、空白の隣にあるハイフンを
`—` で書きます。数の区切りを変えるのは、5 桁以上の数だけです。

桁の区切りが普通の空白で、先頭の区切りが 1 桁の数は、その後ろで切れることがあります:
`spanish.model` は `1 013 000` を `1` の後で切りますが、`1 500 000` は切りません。
ノーブレークスペースなら、どちらも 1 語のままです。

`Pero,¿vienes?` の `,¿` のように、記号どうしを空白なしで続けると、1 語のまま残る
ことがあります。学習用のテキストにこうした並びがほとんどないためです。

学習用のテキストにない略語は、空白の前でピリオドが切れることがあります: `a. C.`、
`d. C.`、`EE. UU.` は `a`、`d`、`EE` の後で、`Srta.` はピリオドの前で切れ、`Sr.`、
`Sra.`、`Av.`、`Vol. 2`、`EE.UU.` は 1 語のままです。`n.º` は `n` の後で切れます。`a. C.` と空白を入れて書く UD Spanish-PUD の test split では、
`spanish.model` が 1 語のまま残すのは、空白の前にある 22 個の略語のうち 5 個です。
`a.`、`d.`、`EE.`、`Srta.` を登録した[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)を
使えば残ります。`EE.UU.` も登録しないと、`EE.` のために切れます。これは、行の途中に
ある文末のピリオドを切るようにした代償です（[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を参照）。

## 文字タイプ

スペイン語は、フランス語と同じ文字タイプを使います: 英語の 7 つのコードで、
アクセント付きのラテン文字（`ñ`、`á`、`ü`）を文字に、ギユメを句読点に、U+202F を
空白に入れます（[フランス語](french.md#文字タイプ)を参照）。逆向きの記号 `¿` と `¡` は
`O` です。句読点に入れても、dev の単語 F1 の変化は 0.02 ポイント未満でした。

## 設定の選び方

設定は、2 つのツリーバンクの dev split を、書かれたとおりのものと、それぞれの
スタイルで書き換えたもので採点して選びました。差には、文に対する対にした差の標準
誤差（SE）を付けています。test split は、同梱のモデルの採点だけに使い
ました。

この節の表は、学習用の文の一部を 1 行につなぐ前（issue #501）で、さらに
書き換えの 2 つの修正の前のものです: `1.500.000` のような
数と、開く側が前の文にある閉じ引用符です。同梱のモデルは、修正の後に同じ設定で学習し
直しました。修正による dev の単語 F1 の変化は 0.02 ポイント以下、dev のタグ付き単語 F1 の変化は
0.04 ポイント以下でした。

分割。2 つのツリーバンクで文の半分を書き換えたもので 10 エポック学習しています
（単語 F1。「`¿` は `P`」は、`¿` と `¡` を句読点に数えたものです）:

| 文字タイプ | テンプレート | AnCora dev | AnCora dev、`angle` | GSD dev | サイズ |
|------------|--------------|-----------:|--------------------:|--------:|-------:|
| フランス語のもの、`¿` は `P` | ベーステンプレートのみ | 99.927% | 99.924% | 99.837% | 75 KB |
| フランス語のもの、`¿` は `P` | `WC` あり | 99.922% | 99.915% | 99.828% | 91 KB |
| フランス語のもの、`¿` は `P` | `TW` あり | 99.949% | 99.951% | 99.851% | 188 KB |
| フランス語のもの、`¿` は `P` | `TW` と `QW` あり | 99.947% | 99.947% | 99.845% | 302 KB |
| **フランス語のもの** | **`TW` あり** | 99.951% | 99.950% | 99.856% | 196 KB |
| 英語のもの | `TW` あり | 99.957% | 99.957% | 99.856% | 214 KB |

`TW` は、ベーステンプレートを AnCora dev で 0.02 ポイント（SE 0.01）、GSD dev で
0.01 ポイント（SE 0.01）上回りました。空白の前後の 2 つのすき間をまとめて判定する
（`joint_spaces`）と同じスコアになったため、使っていません。AnCora dev は 5 エポック
から 100 エポックまで 99.94%〜99.96% に収まります。

文の半分を書き換えると、英語の文字タイプでもフランス語のものと変わりません。ただし、
それは書き換えがあってのことです: AnCora を書かれたとおりに学習すると、`angle` の
スタイルの AnCora dev で、フランス語の文字タイプは英語のものを 2.01 ポイント
上回りました（SE 0.11）。実際のテキストには 3 つのスタイルが扱わない記号や空白も
あるため、フランス語の文字タイプを使います。

文の半分を書き換えると、`angle` の AnCora dev で、分割の単語 F1 が 0.13 ポイント
（SE 0.02）、タグ付き単語 F1 が 0.23 ポイント（SE 0.03）上がりました。書かれた
とおりの split での変化は 0.02 ポイント以内です。

品詞。2 つのツリーバンクで文の半分を書き換えたもので学習しています（タグ付き
単語 F1。\* の行は `¿` と `¡` を句読点に数えたもので、その差は 0.01 ポイント、
SE 0.02 です）:

| stage-2 特徴量 | テンプレート | エポック | AnCora dev | GSD dev | サイズ |
|----------------|--------------|---------:|-----------:|--------:|-------:|
| **`full`** | **`TW`** | **10** | 96.26% | 94.16% | 6.03 MB |
| `full` | `TW` | 20 | 96.28% | 94.13% | 6.45 MB |
| `full` | `TW` | 50 | 96.26% | 94.09% | 6.86 MB |
| `full` \* | ベーステンプレートのみ | 20 | 96.25% | 94.14% | 6.32 MB |
| `balanced` \* | `TW` | 20 | 94.81% | 93.29% | 6.26 MB |
| `fast` \* | `TW` | 20 | 94.71% | 93.28% | 6.23 MB |

`full` は `balanced` を、AnCora dev で 1.46 ポイント（SE 0.08）、GSD dev で
0.86 ポイント（SE 0.08）上回りました。20 エポックは 10 エポックと互角だった
（+0.01、SE 0.02 と -0.03、SE 0.03）ため、小さいほうのモデルを採りました。

### 2 つのツリーバンク

2 つのツリーバンクは、いくつかの語に違うタグを付けます: 形容詞のように使う過去分詞
（`situada`）は AnCora では `ADJ`、GSD では `VERB` で、西暦の年（`2010`）は `NOUN` の
ことも `NUM` のこともあります。片方だけで学習したモデルは、そのツリーバンクでだけ
良いスコアになります（タグ付き単語 F1、`full`、`TW`、10 エポック）:

| 学習データ | AnCora dev | GSD dev | サイズ |
|------------|-----------:|--------:|-------:|
| AnCora | 96.52% | 91.91% | 3.4 MB |
| GSD | 94.14% | 94.59% | 4.5 MB |
| **両方** | 96.28% | 94.13% | 6.0 MB |

両方で学習すると、そのツリーバンクだけで学習したモデルに比べて、AnCora dev で
0.24 ポイント（SE 0.05）、GSD dev で 0.46 ポイント（SE 0.09）下がり、もう一方だけで
学習したモデルに比べて、それぞれ 2.14 ポイント（SE 0.08）と 2.22 ポイント
（SE 0.11）上がります。その代わり、過去分詞と年のタグは文脈によって変わります。

## 学習済みモデル

どちらのモデルも、2 つのツリーバンクの train split で、それぞれの半分を上のように
書き換え（28,473 文）、敬称（`Sra.`）のための文を 300、[短い名前](../training-guide/preparing-corpus.md#文の終わりの短い名前)で終わる文を
600 足し、一部の文を 1 行につないだもの（22,176 行。issue #501。
[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を参照）で学習し、test split に対して、空白トークンを
スコアリングから除外した `litsea evaluate` で採点しています。
「規則」は、モデルを使わずに、空白と、句読点・記号の各文字の前後で分割したもの
です。スタイルを書いた行は、同じ test split をそのスタイルで書き換えたものです。
PUD と COSER は、モデルの学習に使っていないツリーバンクです。

| test split | 文 | 規則 | `spanish.model` の単語 F1 | `spanish_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|--------------------------:|------------------------------:|----------------:|
| GSD | 427 | 98.22% | 99.81% | 99.80% | 93.29% |
| GSD、`curly` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| GSD、`angle` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| GSD、`thin` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| AnCora | 1,721 | 98.16% | 99.94% | 99.94% | 96.17% |
| AnCora、`curly` | 1,721 | 98.26% | 99.93% | 99.94% | 96.16% |
| AnCora、`angle` | 1,721 | 98.26% | 99.94% | 99.94% | 96.16% |
| AnCora、`thin` | 1,721 | 98.26% | 99.94% | 99.94% | 96.16% |
| PUD | 1,000 | 99.02% | 99.67% | 99.70% | 92.34% |
| COSER | 539 | 96.82% | 99.75% | 99.75% | 89.68% |

GSD の test split は `resources/eval/` にあります（`spanish_gsd_test.tsv`）。
AnCora のものはありません（[下](#学習データのライセンス)
を参照）。次のコマンドで作り直し、モデルを採点できます:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l es -o /tmp)
test="${train%-train.conllu}-test.conllu"
litsea corpus convert "$test" /tmp/spanish_ancora_test.tsv
litsea evaluate models/spanish.model /tmp/spanish_ancora_test.tsv
litsea evaluate models/spanish_pos.model /tmp/spanish_ancora_test.tsv
```

### spanish.model

- **学習コーパス**: 2 つの train split、半分を書き換え、一部の文を
  つないだもの（敬称のための文と短い名前で終わる文を含めて 22,176 行、
  空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`、
  Averaged Perceptron を 10 エポック学習、特徴量ごとに 1 つの重みへ畳み込み、
  剪定なし（7,596 特徴量） -- 詳しい手順は
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: GSD で 99.81%（適合率 99.85%、再現率 99.77%）、AnCora で
  99.94%
- **境界 F1（held-out）**: GSD で 99.93%、AnCora で 99.98%
- **ファイルサイズ**: 約 205 KB

### spanish_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW` あり、10 エポック
- **単語 F1（held-out）**: GSD で 99.80%、AnCora で 99.94%
- **タグ付き単語 F1（held-out）**: GSD で 93.29%、AnCora で 96.17%
- **ファイルサイズ**: 約 6.1 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#spanish_posmodel)を参照

## モデルを作る

ツリーバンクから `spanish.model` と `spanish_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/spanish` に入ります。
手順 4 の 2 つの学習は、それぞれ 540 MB と 970 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD Spanish-AnCora と UD Spanish-GSD のリリース r2.19 を取得します:

```sh
ancora=$(bash scripts/corpus/download_udtreebank.sh -l es -o data/spanish)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l es-gsd -o data/spanish)
```

### 3. コーパスを作る

コーパスは 2 つのツリーバンクの train 分割です。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が文の半分を組版のスタイルに書き換え（[組版](#組版)を参照）、
敬称のための文と、短い名前で終わる文を足し、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます:

```sh
litsea corpus convert "$ancora" "$gsd" data/spanish/converted.tsv
litsea corpus augment -l spanish data/spanish/converted.tsv data/spanish/augmented.tsv
litsea corpus join data/spanish/augmented.tsv data/spanish/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l spanish --epochs 10 --tag-free data/spanish/corpus.tsv data/spanish/spanish.model
litsea train -l spanish --pos --epochs 10 --stage2-features full data/spanish/corpus.tsv data/spanish/spanish_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "Ana quiere decírselo a su madre." | litsea segment data/spanish/spanish.model
echo "Voy a comprarlo mañana al mercado del barrio." | litsea segment data/spanish/spanish_pos.model
```

## 学習データのライセンス

UD Spanish-GSD は CC BY-SA 4.0 でライセンスされています。その README は、
UD French-GSD の README と同じく、Google は元の文について所有権も著作権も主張しない
と述べています。

UD Spanish-AnCora は CC BY 4.0 でライセンスされています。ニュースの文章は EFE 通信と
El Periódico 紙のもので、ライセンスにはっきりしない点があるため、そこから作った
ゴールドファイルはこのリポジトリに入れていません
（[ライセンス](../license.md#スペイン語の学習データcc-by-40-と-cc-by-sa-40)を参照）。

## 使用例

```sh
echo "Ana quiere decírselo a su madre." | litsea segment ./models/spanish.model
# Ana   quiere   decír se lo   a   su   madre .

echo "Voy a comprarlo mañana al mercado del barrio." | litsea segment ./models/spanish_pos.model
# Voy/VERB  /X a/ADP  /X comprar/VERB lo/PRON  /X mañana/NOUN  /X al/ADP  /X mercado/NOUN  /X del/ADP  /X barrio/NOUN ./PUNCT
```
