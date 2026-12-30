# ポルトガル語

Litseaは、Universal Dependencies r2.19 の 6 つのツリーバンクで学習した、
ポルトガル語（português）の単語分割と品詞推定をサポートしています（issue #465）。
言語は `Language::Portuguese` で、名前は `portuguese`、ISO 639-1 コードでは `pt` です。

ポルトガル語は語の間に空白を入れて書くため、ほとんどの境界は与えられています。
残りはモデルが判定します: 動詞の後にハイフンで続く代名詞の前（`tornou-se` は
`tornou` と `-se`）、`ao`（`a` + `o`）の中、句読点の前後です。

| ツリーバンク | テキスト | 学習用の文 | 学習用の語 |
|--------------|----------|-----------:|-----------:|
| UD Portuguese-Bosque のうち、Folha de S. Paulo 紙の文 | ニュース | 3,163 | 64,746 |
| UD Portuguese-Porttinari | ニュース | 5,893 | 117,972 |
| UD Portuguese-PetroGold | 石油・ガスの学位論文 | 7,170 | 198,771 |
| UD Portuguese-PortJur | 法令、判決 | 1,403 | 71,518 |
| UD Portuguese-DANTEStocks | 株式市場についての Twitter の投稿 | 3,040 | 60,933 |
| UD Portuguese-Alienista | 1882 年の中編小説 | 401 | 10,629 |

ほとんどがブラジルのポルトガル語です。Bosque のうち、ポルトガルの新聞 PÚBLICO の文は
利用条件のために除き（[下](#学習データのライセンス)を参照）、UD Portuguese-GSD は
よく出る語の品詞の付け方が違うために使っていません
（[どのツリーバンクを使うか](#どのツリーバンクを使うか)を参照）。

## 縮約形と代名詞

UD は、2 種類の書かれた語を、それが表す語に分けます: `do`（`de` + `o`）のような
前置詞の縮約形と、ハイフンの後に代名詞が続く動詞（`tornou-se` = `tornou` + `se`、
`achá-la` = `achar` + `la`）です。`litsea corpus convert` は、これらを次の
ように扱います:

- 語がトークンの綴りにならない**縮約形**は、分けずに最初の語のタグを付けて残します:
  `do/ADP`、`na/ADP`、`à/ADP`、`pelo/ADP`。フランス語の `du` と同じです
  （[フランス語](french.md#縮約形)を参照）。
- `ao` と `aos` は、語がトークンの綴りになるので、その語に切ります: `a/ADP o/DET`。
- **ハイフンの後の代名詞**は、ハイフンを含めて 1 語です: `tornou/VERB -se/PRON`、
  `achá/VERB -la/PRON`。動詞は、テキストに書かれた形のまま残ります。
- 代名詞が中に入った動詞（`far-se-á`）は、分けずに `VERB` として残します。

ハイフンの規則は、どの言語でも同じです: 最初の語が動詞（`VERB` か `AUX`）で、2 語目
以降のそれぞれの前にハイフンを付けてつないだものがトークンの末尾と一致し、残りの最初の
文字が最初の語と同じなら、そのハイフンの前で切ります。UD が `norte` と `sul` に分ける
`norte-sul` のような複合語は、UD が分けない `sexta-feira` と同じく 1 語のままです。ほかの同梱のツリーバンクにはこうしたトークンがないため、
それらのコーパスは変わりません。

| train split の複数語トークン | |
|------------------------------|-------:|
| 分けずに残す | 32,500 |
| うち `ADP` + `DET` | 31,499 |
| 切る（語がトークンの綴りになる） | 2,291 |
| 切る（ハイフンの前） | 1,569 |

1 人称と 2 人称の代名詞は学習用のテキストに少なく、モデルが切らずに残すことが
あります: `Dá-me` は 1 語のままで、タグも誤ります。test split のハイフンの後の代名詞の
うち、`portuguese_pos.model` が切るのは、PetroGold で 223 個のうち 223 個、Porttinari で
50 個のうち 50 個、PortJur で 72 個のうち 70 個、Alienista で 129 個のうち 122 個です。
モデルの学習に使っていない UD Portuguese-PPrincipe では 207 個のうち 149 個で、残りの
58 個のうち 48 個は `-me` と `-te` です。

`ao` を切るため、同じ文字で始まり、学習用のテキストにない語も切れることがあります:
`aorta` は `a` と `orta` になります。その語を登録した
[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)を使えば、1 語のまま残り
ます。

## 略語

行の途中にある文末のピリオドは語から切り、`Sr.`、`Dra.`、`Prof.`、`dr.` のような敬称と、
`Av.`、`séc.`、イニシャルのピリオドは残します
（[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を参照）。
ほかの略語は、空白の前でピリオドが切れることがあります。`Srta.`、`dra.`、
`Ltda.` のほか、文脈によっては `a.C.` と `d.C.` もそうです。`Srta.` と `dra.` は、最後の
3 文字が `aberta` や `pedra` のようなよく出る語と同じなので、コーパスに足す敬称に入れていません。こうした略語を
登録した[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)を使えば、
1 語のまま残ります。

`Sol.` や `Pop.` のように、文末のピリオドが付いたまま残る名前もあります。ほかの短い名前の多くは、
[短い名前](../training-guide/preparing-corpus.md#文の終わりの短い名前)で終わる文を足してから、ピリオドが切れるように
なりました。

## 文字タイプ

ポルトガル語は、フランス語と同じ文字タイプを使います: 英語の 7 つのコードで、
アクセント付きのラテン文字（`ã`、`ç`、`ê`）を文字に、ギユメを句読点に、U+202F を
空白に入れます（[フランス語](french.md#文字タイプ)を参照）。序数の記号 `º` と `ª` は
`O` です。

## 設定の選び方

設定は dev split で選びました。Alienista には dev split がないため、この節では
train split の半分（201 文）を学習から除いて使っています。差には、文に対する対に
した差の標準誤差（SE）を付けています。test split は、同梱のモデルの採点だけに使い
ました。断りのない限り、この節の表は、PÚBLICO の文を除く前、文の一部を 1 行に
つなぐ前のものです。どの表も、短い名前の文（issue #536）を足す前で、後から行ったコーパスの 2 つの修正の前のものです:
`norte-sul` のような複合語をまだ切っていて、小文字の敬称（`dr.`）を足していません。
同梱のモデルの設定では、修正による dev の変化は、分割の単語 F1 で 0.06 ポイント以下、
タグ付き単語 F1 で -0.10〜+0.24 ポイントでした。

分割。6 つのツリーバンクで学習しています（単語 F1）:

| 文字タイプ | テンプレート | エポック | Bosque | Porttinari | PetroGold | PortJur | DANTEStocks | サイズ |
|------------|--------------|---------:|-------:|-----------:|----------:|--------:|------------:|-------:|
| フランス語のもの | ベーステンプレートのみ | 10 | 99.825% | 99.971% | 99.647% | 99.718% | 97.009% | 138 KB |
| フランス語のもの | `WC` あり | 10 | 99.825% | 99.923% | 99.582% | 99.683% | 97.090% | 160 KB |
| フランス語のもの | `TW` あり | 10 | 99.850% | 99.978% | 99.734% | 99.804% | 98.154% | 404 KB |
| フランス語のもの | `TW` と `QW` あり | 10 | 99.838% | 99.978% | 99.736% | 99.862% | 98.823% | 676 KB |
| 英語のもの | `TW` あり | 10 | 99.844% | 99.958% | 99.733% | 99.804% | 98.791% | 425 KB |
| **フランス語のもの** | **`TW` あり** | **20** | 99.829% | 99.968% | 99.707% | 99.879% | 98.996% | 433 KB |
| フランス語のもの | `TW` あり | 50 | 99.835% | 99.949% | 99.657% | 99.896% | 99.122% | 458 KB |

`TW` は、ベーステンプレートを PetroGold で 0.09 ポイント（SE 0.03）、DANTEStocks で
1.15 ポイント（SE 0.17）上回りました。`QW` を加えて上がったのは DANTEStocks だけ
（0.67 ポイント、SE 0.13）で、モデルは 67% 大きくなります。英語の文字タイプは、
10 エポックの DANTEStocks で 0.64 ポイント高く（SE 0.12）、ほかでは互角でした。組版した
テキストの記号のための分類があるフランス語の文字タイプを使います。空白の前後の
2 つのすき間をまとめて判定する（`joint_spaces`）と同じスコアになったため、使って
いません。

品詞。6 つのツリーバンクで学習しています（タグ付き単語 F1）:

| stage-2 特徴量 | エポック | Bosque | Porttinari | PetroGold | PortJur | DANTEStocks | サイズ |
|----------------|---------:|-------:|-----------:|----------:|--------:|------------:|-------:|
| `full` | 10 | 92.61% | 94.51% | 95.45% | 95.65% | 91.83% | 5.38 MB |
| **`full`** | **20** | 92.68% | 94.51% | 95.52% | 95.77% | 92.33% | 5.72 MB |
| `balanced` | 10 | 91.44% | 93.15% | 94.74% | 94.49% | 90.60% | 5.13 MB |
| `fast` | 10 | 91.40% | 93.22% | 94.67% | 94.43% | 90.57% | 5.16 MB |

20 エポックは、DANTEStocks で 10 エポックを 0.49 ポイント上回りました（SE 0.11）。
文をつないだコーパスでは、50 エポックにしても 20 エポックからはっきりした伸びは
ありませんでした。

フランス語やスペイン語のように学習用の文の半分を組版のスタイルで書き換えても、
単語 F1 の変化は、DANTEStocks（0.17 ポイント、SE 0.09）を除いて 0.04 ポイント以下
でした。Bosque にはギユメがすでにある（使った 3,163 文のうち 558 文）ため、
ポルトガル語のコーパスは書き換えていません。

### どのツリーバンクを使うか

UD Portuguese-GSD は、特によく出る語のいくつかに、ほかと違うタグを付けます: `que` を
`SCONJ` とするのは GSD では 7% ですが、Bosque、Porttinari、PetroGold、PortJur では
36%〜43% です。`pode` を `AUX` とするのは GSD では 86%、ほかでは 0% です。Bosque、
Porttinari、PetroGold、PortJur に GSD を加えると、タグ付き単語 F1 は GSD 自身の
dev split で 1.04 ポイント上がり（SE 0.10）、PetroGold で 0.24（SE 0.08）、PortJur で
0.55（SE 0.17）、DANTEStocks で 0.49 ポイント（SE 0.19）下がりました。

Bosque の train split の 7,018 文のうち、PÚBLICO の 3,855 文は、利用条件のために
除いています。それによる低下は次のとおりです。設定と文のつなぎ方は同梱のモデルと
同じです（タグ付き単語 F1、Alienista の半分は学習から除いています）:

| 学習データ | Bosque、Folha | Bosque、PÚBLICO | Porttinari | PetroGold | PortJur | DANTEStocks | Alienista |
|------------|--------------:|----------------:|-----------:|----------:|--------:|------------:|----------:|
| 6 つのツリーバンク | 93.62% | 92.12% | 94.55% | 95.55% | 96.05% | 92.85% | 92.15% |
| **PÚBLICO の文を除く** | 93.27% | 91.41% | 94.52% | 95.42% | 96.26% | 92.81% | 91.88% |

PÚBLICO の文で 0.71 ポイント（SE 0.11）、Folha の文で 0.35 ポイント（SE 0.10）下がり
ます。分割の単語 F1 の変化は 0.10 ポイント以下です。

## 学習済みモデル

どちらのモデルも、上の train split（21,070 文）に、敬称とイニシャルのための文を 1,020、
[短い名前](../training-guide/preparing-corpus.md#文の終わりの短い名前)で終わる文を 600 足し、一部の文を 1 行に
つないだもの（17,984 行。
[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を参照）で学習し、
test split に対して、空白トークンをスコアリングから除外した
`litsea evaluate` で採点しています。「規則」は、モデルを使わずに、空白と、
句読点・記号の各文字の前後で分割したものです。「連結」は、1 行に最大 5 文をつないだ
ときの `portuguese.model` の単語 F1 です。最後の 4 つは、モデルの学習に使って
いません。

| test split | 文 | 規則 | `portuguese.model` の単語 F1 | 連結 | `portuguese_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|-----------------------------:|-----:|---------------------------------:|----------------:|
| Alienista | 400 | 95.50% | 99.80% | 99.81% | 99.81% | 92.46% |
| Bosque、Folha | 521 | 96.55% | 99.80% | 99.77% | 99.83% | 92.97% |
| Porttinari | 1,683 | 97.54% | 99.94% | 99.94% | 99.92% | 94.91% |
| PetroGold | 1,039 | 94.04% | 99.62% | 99.61% | 99.66% | 95.75% |
| PortJur | 401 | 95.49% | 99.79% | 99.79% | 99.76% | 96.12% |
| DANTEStocks | 501 | 69.37% | 99.09% | 99.09% | 99.30% | 93.35% |
| Bosque、PÚBLICO | 646 | 95.85% | 99.85% | 99.83% | 99.85% | 91.25% |
| GSD | 1,200 | 97.56% | 99.87% | 99.86% | 99.85% | 91.63% |
| PUD | 1,000 | 98.06% | 99.48% | 99.46% | 99.49% | 89.59% |
| PPrincipe | 1,527 | 94.49% | 99.45% | 99.39% | 99.41% | 91.38% |

PUD は、学習データのツリーバンクと違い、`tornou-se` を 3 語（`tornou`、`-`、`se`）に
切ります。PUD で最も多い食い違いがこれです。

Alienista の test split は `resources/eval/` にあります
（`portuguese_alienista_test.tsv`）。
ほかのものはありません（[下](#学習データのライセンス)を参照）。次のコマンドで PortJur の
ものを作り直し、モデルを採点できます。`pt`、`pt-petrogold`、`pt-dantestocks` も同じ
手順です:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l pt-portjur -o /tmp)
test="${train%-train.conllu}-test.conllu"
litsea corpus convert "$test" /tmp/portuguese_test.tsv
litsea evaluate models/portuguese.model /tmp/portuguese_test.tsv
litsea evaluate models/portuguese_pos.model /tmp/portuguese_test.tsv
```

Bosque（`pt-bosque`）では、先に Folha の文を取り出し、そのファイルを変換します
（PÚBLICO の文なら `CP`）:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$test" > /tmp/bosque_folha_test.conllu
```

### portuguese.model

- **学習コーパス**: 6 つの train split に、敬称とイニシャルのための文と短い名前で終わる文を足し、
  一部の文をつないだもの（17,984 行、空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`、
  Averaged Perceptron を 20 エポック学習、特徴量ごとに 1 つの重みへ畳み込み、
  剪定なし（14,953 特徴量） -- 詳しい手順は
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: Alienista で 99.80%（適合率 99.82%、再現率 99.77%）、
  Porttinari で 99.94%
- **境界 F1（held-out）**: Alienista で 99.93%、Porttinari で 99.98%
- **ファイルサイズ**: 約 403 KB

### portuguese_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW` あり、20 エポック
- **単語 F1（held-out）**: Alienista で 99.81%、Porttinari で 99.92%
- **タグ付き単語 F1（held-out）**: Alienista で 92.46%、Porttinari で 94.91%
- **ファイルサイズ**: 約 5.2 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#portuguese_posmodel)を参照

## モデルを作る

ツリーバンクから `portuguese.model` と `portuguese_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/portuguese` に入ります。
手順 4 の 2 つの学習は、それぞれ 370 MB と 650 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

6 つのツリーバンク、UD Portuguese-Bosque、-Porttinari、-PetroGold、-PortJur、-DANTEStocks、-Alienista のリリース r2.19 を取得します:

```sh
bosque=$(bash scripts/corpus/download_udtreebank.sh -l pt-bosque -o data/portuguese)
porttinari=$(bash scripts/corpus/download_udtreebank.sh -l pt -o data/portuguese)
petrogold=$(bash scripts/corpus/download_udtreebank.sh -l pt-petrogold -o data/portuguese)
portjur=$(bash scripts/corpus/download_udtreebank.sh -l pt-portjur -o data/portuguese)
dantestocks=$(bash scripts/corpus/download_udtreebank.sh -l pt-dantestocks -o data/portuguese)
alienista=$(bash scripts/corpus/download_udtreebank.sh -l pt-alienista -o data/portuguese)
```

### 3. コーパスを作る

コーパスは 6 つのツリーバンクの train 分割です。
`awk` のコマンドは、Bosque から Folha de S. Paulo の文だけを残します
（[学習データのライセンス](#学習データのライセンス)を参照）。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が敬称とイニシャルのための文を足し、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$bosque" > data/portuguese/bosque_folha.conllu
litsea corpus convert data/portuguese/bosque_folha.conllu "$porttinari" "$petrogold" "$portjur" \
  "$dantestocks" "$alienista" data/portuguese/converted.tsv
litsea corpus augment -l portuguese data/portuguese/converted.tsv data/portuguese/augmented.tsv
litsea corpus join data/portuguese/augmented.tsv data/portuguese/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l portuguese --epochs 20 --tag-free data/portuguese/corpus.tsv data/portuguese/portuguese.model
litsea train -l portuguese --pos --epochs 20 --stage2-features full data/portuguese/corpus.tsv data/portuguese/portuguese_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "Os alunos sentaram-se. A aula do Dr. Costa começou." | litsea segment data/portuguese/portuguese.model
echo "Vou comprá-lo amanhã no mercado do bairro." | litsea segment data/portuguese/portuguese_pos.model
```

## 学習データのライセンス

UD Portuguese-Bosque、-PetroGold、-PortJur、-Alienista は CC BY-SA 4.0 で、
-Porttinari と -DANTEStocks は CC BY 4.0 でライセンスされています。テキストそのものの
権利について分かっていることはツリーバンクごとに違うため、PÚBLICO の文は学習データに
入れず、このリポジトリには、Machado de Assis（1839–1908）の中編小説である Alienista の
test split だけを入れています。
[ライセンス](../license.md#ポルトガル語の学習データcc-by-sa-40-と-cc-by-40)を参照して
ください。

## 使用例

```sh
echo "Os alunos sentaram-se. A aula do Dr. Costa começou." | litsea segment ./models/portuguese.model
# Os   alunos   sentaram -se .   A   aula   do   Dr.   Costa   começou .

echo "Vou comprá-lo amanhã no mercado do bairro." | litsea segment ./models/portuguese_pos.model
# Vou/AUX  /X comprá/VERB -lo/PRON  /X amanhã/NOUN  /X no/ADP  /X mercado/NOUN  /X do/ADP  /X bairro/NOUN ./PUNCT
```
