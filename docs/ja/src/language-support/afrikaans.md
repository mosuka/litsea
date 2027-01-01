# アフリカーンス語

Litsea はアフリカーンス語（Afrikaans）の単語分割と品詞推定に対応しています。学習データは、Universal
Dependencies r2.19 の UD Afrikaans-AfriBooms と、言語モデルで品詞を付けたアフリカーンス語版 Wikipedia と Tatoeba の
文です（issue #422）。言語は `Language::Afrikaans` で、名前は `afrikaans`、ISO 639-1 コードの `af` でも
指定できます。

アフリカーンス語は、語の間に空白を入れて書きます。句読点を除けば、空白と空白の間が 1 語です。空白から
分からないのは、記号が語の一部かどうかです。冠詞 `'n` のアポストロフィと、`ds.`（牧師）のピリオドは語の一部で、
文末のピリオドは違います。モデルの主な役割は、品詞を付けることです。

| 学習データ | 行 | 語 | 品詞 |
|---------------|------:|------:|------|
| UD Afrikaans-AfriBooms の train split（南アフリカ政府の文書） | 1,315 | 33,880 | 人手 |
| アフリカーンス語版 Wikipedia の 10,000 文と 1,000 個の見出し | 11,000 | 268,849 | [言語モデル](#品詞を付けた文) |
| Tatoeba の会話の文 | 4,781 | 34,313 | 同じ言語モデル |

## 何を 1 語とするか

- **冠詞**は、どの書き方でも 1 語です: `'n`、`’n`、`‘n` と、1 文字の `ŉ`
- 複数形や所有を表す**アポストロフィ**は、語に含めます: `foto's`（写真）、`s'n`（〜のもの）、`1980's`
- ハイフンの入った**複合語**は 1 語です: `Suid-Afrika`（南アフリカ）、`e-pos`（電子メール）、`15-jarige`（15 歳の）。
  後ろを省いた**複合語の前半**も、ハイフンを含めて 1 語です: `winter- en somermaande`（冬と夏の月）の `winter-`
- **略語**は、ピリオドを含めて 1 語です: `ds. Botha`、`bv.`（たとえば）、`v.C.`（紀元前）、`d.w.s.`（すなわち）、
  `J.H. Smit`。`B.A.-graad`（学士号）も 1 語です
- **数**は、中の記号や文字も含めて 1 語です: `1,5`、`08:30`、`1990-1995`、`19de`（19 番目）。**金額**と**割合**も同じです:
  `R50`、`£5`、`10%`。`R50 000` は、空白で 2 語になります
- ほかの**記号**は 1 語です。スラッシュも同じです: `en` `/` `of`（および、または）
- 所有を表す **`se`** は 1 語です: `Jan se boek`（ヤンの本）。`dis`（それは〜だ）は、書いてあるとおり 1 語です

## ツリーバンクの品詞

UD Afrikaans-AfriBooms は別の品詞の体系から変換したもので、一部の品詞が UD の定義と違います。
`litsea corpus convert -l afrikaans` は、そうした語の品詞を直します。train split の 33,878 語のうち、479 語が
変わります:

| 語 | ツリーバンク | 直した後 |
|-------|-----------------|------|
| 数（`1998`、`000`） | `SYM` | `NUM` |
| 序数（`18de`） | `SYM` | `ADJ` |
| 頭字語（`GCIS`、`Eskom`） | `X` | `PROPN`。普通名詞（`MIV`、HIV）は `NOUN` |
| 複合語の前半（`winter-`） | `X` | `NOUN` |
| 略語（`bv.`、`nr.`） | `X` | `ADV`、`NOUN` |

金額と割合（`10%`、`R50`）は `SYM` のまま、外国語は `X` のままです。このコマンドは、`3 500` と `3 000` も切ります。
この 2 か所だけは、空白を含む 1 語になっていて、ほかの箇所はすべて空白で切れています。

ツリーバンクのほかの選択はそのまま残し、モデルもそれに従います。所有の `se` と、文の終わりの `nie`（〜ない）は
`PART`、不定詞の前の `om` は `ADP` です。

## 品詞を付けた文

ツリーバンクには 1 種類の文章しかありません。これだけで学習したモデルのタグ付き単語 F1 は、政府のほかの文書では
94.9% ですが、小説では 86.3% です。そこで、`resources/train/` の 2 つのファイルを
`scripts/corpus/corpus_afrikaans.py` で、次の 3 段階で作りました:

1. **選ぶ**: 2026 年 12 月 1 日のアフリカーンス語版 Wikipedia の文を、規則で語に切ります。1,191,036 文から
   10,000 文を選びます。先に、略語、金額、冠詞の `ŉ` など、文章に少ない形ごとに文を選び、次に、まだ選んで
   いない語を含む文を選びます。1,000 個の見出しは、記号のない行末の例になります。Wikipedia には「私」と
   「あなた」がほとんど無いので、Tatoeba からは全部の文を取ります
2. **品詞を付けるモデルを学習する**: アフリカの言語のための言語モデル
   [AfroXLMR](https://huggingface.co/Davlan/afro-xlmr-base)（MIT）に、ツリーバンクと、雑誌、ニュース、小説、
   学習指導要領、博士論文の 2,995 文の品詞を、乱数を変えて 3 回学習させます。2,995 文は、SADiLaR-IV
   プロジェクトの[アフリカーンス語のコーパス](https://hdl.handle.net/20.500.12185/714)（CC BY 4.0）の文です
3. **品詞を付ける**: 3 つの平均で、最も確からしい品詞を付けます。記号、数、冠詞と、スクリプトが知っている略語の
   品詞は、規則で決めます

ツリーバンクの dev split では、3 つのモデルの平均は、98.7% の語にツリーバンクと同じ品詞を付けます。このモデルが
よく誤る所は、同梱モデルも誤ります。

SADiLaR のコーパスは、品詞を付けるモデルの学習だけに使っています。そのライセンスのファイルは、提供者がほかの人の
権利を侵害していないことを保証すると書いていますが、小説やニュースの著者が同意したかは書いていません。そのため、
文章はこのリポジトリに置かず、同梱モデルの学習にも直接は使っていません。

次の表は、モデルも、品詞を付けるモデルも見ていない文での、タグ付き単語 F1 です。文は、ツリーバンクの dev split と、
SADiLaR のコーパスの各部分です。値は、5 分割のうち 2 つの平均で、品詞を付けるモデルも別だった、前の回の測定です:

| 学習データ | ツリーバンク | 学習指導要領 | 雑誌 | ニュース | 小説 | 論文 | 平均 |
|---------------|---------:|-----------:|----------:|-----:|-------:|-------:|-----:|
| ツリーバンク | 94.9% | 87.6% | 91.4% | 90.6% | 86.3% | 91.7% | 90.4% |
| ツリーバンクと SADiLaR のコーパス | 95.9% | 94.5% | 94.7% | 94.4% | 93.0% | 94.8% | 94.5% |
| **ツリーバンクと品詞を付けた文** | 96.5% | 93.7% | 95.5% | 95.2% | 93.5% | 95.7% | 95.0% |
| 3 つすべて | 96.4% | 95.4% | 95.6% | 95.2% | 94.3% | 96.0% | 95.5% |

ツリーバンクは、コーパスに 3 回入れます。1 回より 0.1 ポイント高く、5 回とは同じでした。Wikipedia の文を 10,000 から
20,000 に増やすと 0.2 ポイント高くなりますが、モデルは 6.6 MB になります。

一部の行は、1 行につなぎます。つながないと、最大 4 文をつないだ行での単語 F1 は 95.6% で、つなぐと 99.9% です。

次の表は、ツリーバンクにほとんどない形が、このファイルでどう変わるかです。文を 1 つも選んでいない記事から取った
アフリカーンス語版 Wikipedia の 7,514 文で、[上](#何を-1-語とするか)のとおりに切れた箇所の割合です。箇所は、
学習データを切ったのと同じ規則で決めたもので、人手では確かめていません:

| 箇所 | 数 | ツリーバンクだけ | `afrikaans.model` | `afrikaans_pos.model` |
|-------|-------:|----------:|--------------:|------------------:|
| 曲がったアポストロフィの冠詞（`’n`） | 1,084 | 99.3% | 100.0% | 100.0% |
| 1 文字の冠詞（`ŉ`） | 165 | 100.0% | 100.0% | 100.0% |
| 冠詞 `'n` | 3,112 | 99.8% | 100.0% | 100.0% |
| 1 語の略語（`ds.`、`bv.`） | 1,152 | 9.5% | 97.7% | 97.0% |
| 2 語以上の略語（`v.C.`、`d.w.s.`、`B.A.-graad`） | 273 | 64.1% | 99.6% | 99.6% |
| 頭文字（`J.H.`） | 582 | 1.4% | 94.8% | 94.2% |
| アポストロフィの付く複数形・所有・年代（`foto's`、`1980's`） | 720 | 72.2% | 99.7% | 99.9% |
| ハイフンを含む語（`Suid-Afrika`） | 2,406 | 89.9% | 99.4% | 99.4% |
| 複合語の前半（`winter-`） | 466 | 73.8% | 98.9% | 98.7% |
| 金額（`R50`、`£5`） | 588 | 73.0% | 99.0% | 99.1% |
| 割合（`10%`） | 260 | 91.2% | 91.9% | 91.2% |
| 記号を含む数（`1,5`） | 388 | 95.9% | 99.5% | 99.5% |
| 時刻（`08:30`） | 180 | 98.3% | 99.4% | 99.4% |
| 範囲（`1990-1995`） | 334 | 95.5% | 97.0% | 97.0% |
| 文字の付く数（`19de`、`15-jarige`） | 571 | 94.6% | 99.3% | 99.3% |
| 引用符 | 2,038 | 82.6% | 99.2% | 99.5% |
| 3 つのピリオド | 126 | 61.1% | 95.2% | 98.4% |
| 行の途中のピリオド | 6 | 50.0% | 66.7% | 66.7% |
| 行末のピリオド | 7,177 | 100.0% | 100.0% | 100.0% |
| すべての語 | 179,635 | 97.2% | 99.8% | 99.8% |

## 残る誤り

ツリーバンクの dev split では、`afrikaans_pos.model` は、5,222 語のうち 194 語（3.7%）に、ツリーバンクと違う品詞を付けます。

- **`NOUN` と `VERB`** の取り違えが 46 語です。`gebruik` は「使用」とも「使う」とも読め、語尾では区別できません
- **`NOUN` と `PROPN`** の取り違えが 23 語、**`ADJ` と `NOUN`** の取り違えが 19 語です
- **`sodanige`**（そのような）が 11 語です。この語は、dev split では `DET` で、train split ではほとんどが `ADJ` です

次の箇所では、2 つのモデルの切り方が[上](#何を-1-語とするか)の規則と違います。数は、学習データに入っていない Wikipedia の
文で数えたものです。

- **`ens.`**（など）は、文末ではピリオドが切り離されます（84 か所すべて）。`mens.`（人）や `grens.`（境界）は最後の文字が
  同じで、文末にはるかに多く出るためです。大文字で始まる語の前では、62 か所のうち、`afrikaans.model` は 18 か所、
  `afrikaans_pos.model` は 61 か所でピリオドを残します。ほかの場所では、198 か所のうち、それぞれ 193 か所と
  196 か所で残します。
  [ユーザー辞書](#ユーザー辞書)に `ens.` を登録すると、どこでも 1 語になります
- **`Ltd.`・`Bpk.`・`Jr.`** などは、文末の 13 か所のうち、`afrikaans.model` では 5 か所、`afrikaans_pos.model` では
  8 か所で、ピリオドが切り離されます
- **学習データにない略語**は、`tel. 021` や `prok. Smit`（弁護士）のように、多くの場合ピリオドが切り離されます。
  これも、ユーザー辞書に登録すれば 1 語になります
- **頭文字と名前の間に空白がない**ときは、`C.J.Langenhoven` のように、全体が 1 語になります
- **複合語の前半**は、`of`（または）の前では、1,132 か所のうち、`afrikaans.model` では 10 か所、
  `afrikaans_pos.model` では 37 か所で、ハイフンが切り離されます。`en`（と）の前では、どちらも 10,930 か所のうち
  8 か所です
- **ウェブアドレス**は、`https` `:` `/` `/` のように記号で切れます

## 文字タイプ

アフリカーンス語は、フランス語の 7 つのコード（`latin_char_type_id`）を使います。`ê`、`ë` と、冠詞の `ŉ` は小文字の
分類です。[フランス語](french.md#文字タイプ)を参照してください。英語の文字タイプにすると、取り分けた文の 1 つの分割で
タグ付き単語 F1 が 0.07 ポイント高くなりましたが、偶然と区別できる差ではありません。

## ユーザー辞書

[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)の語は、英語と同じく、空白か記号で始まり、空白か記号で
終わる箇所に適用されます。`boek` は `boekwinkel` を切りません。ハイフンは記号なので、登録した名前は複合語の中でも
見つかります。`Afrika` を登録すると、`Suid-Afrika` は `Suid-` と `Afrika` になります。その複合語も登録すれば、最も長い語が
使われます。`Rooi Kruis`（赤十字）のような語句を登録すると、1 語になります。

## 設定の選び方

設定は、[上](#品詞を付けた文)の文の 1 つの分割で選びました。値は、6 種類の文章のタグ付き単語 F1 の平均です:

| テンプレート | stage-2 特徴量 | エポック | タグ付き単語 F1 |
|-----------|------------------|-------:|---------------:|
| **`TW`** | **`full`** | **10** | 95.29% |
| `TW` と `WD1` | `full` | 10 | 95.29% |
| `TW` と `KW` | `full` | 10 | 95.30% |
| `TW` | `full` | 5 | 95.13% |
| `TW` | `full` | 8 | 95.24% |
| `TW` | `full` | 15 | 95.34% |
| `TW` | `full` | 20 | 95.36% |
| `TW` | `balanced` | 10 | 94.29% |
| `TW` | `fast` | 10 | 94.19% |

[オランダ語](dutch.md)と同じ設定です。この値は、品詞を付けた文の `10%`、`£50`、`/` の品詞を直す前のもので、直した後の
最初の行は 95.54% です。

## 学習済みモデル

どちらのモデルも、[上](#品詞を付けた文)の文で学習しています。ツリーバンクを 3 回入れ、行の一部を 1 行につないでいます
（15,068 行）。採点は `litsea evaluate` で行い、空白のトークンは数えません。「規則」は、モデルを使わずに、空白と、
記号の前後で切ったものです。ただし、語の中のハイフンとアポストロフィ、数の中の記号と、数に続くパーセント記号では切りません。
「連結」は、1 行に最大 5 文をつないだテキストでの `afrikaans.model` の単語 F1 です。

| テストデータ | 文 | 規則 | `afrikaans.model` の単語 F1 | 連結 | `afrikaans_pos.model` の単語 F1 | タグ付き単語 F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| AfriBooms（政府の文書） | 423 | 96.91% | 99.92% | 99.92% | 99.94% | 96.46% |
| SADiLaR（学習指導要領） | 85 | 94.84% | 99.88% | 99.76% | 100.00% | 94.00% |
| SADiLaR（雑誌） | 62 | 95.69% | 100.00% | 100.00% | 100.00% | 95.58% |
| SADiLaR（ニュース） | 52 | 97.33% | 100.00% | 100.00% | 100.00% | 95.10% |
| SADiLaR（小説） | 86 | 97.49% | 100.00% | 100.00% | 100.00% | 94.56% |
| SADiLaR（博士論文） | 50 | 97.17% | 99.89% | 99.89% | 99.89% | 95.50% |

`resources/eval/` のファイル（`afrikaans_afribooms_test.tsv`）は、ツリーバンクの test split から、公人でない人の私事に
触れる 2 文を除いたものです。ほかの行は、SADiLaR のコーパスの各部分の最後の 1 割で、品詞を付けるモデルの学習にも使って
いません。これはこのリポジトリにはありません。次のコマンドで取得して採点できます:

```sh
sadilar=$(bash scripts/corpus/download_sadilar.sh -o /tmp)
python3 scripts/corpus/corpus_sadilar.py --held-out /tmp/held_out "$sadilar" /tmp/sadilar.tsv
for part in caps magazines news novels phd; do
  litsea evaluate models/afrikaans.model /tmp/held_out/$part.tsv
  litsea evaluate models/afrikaans_pos.model /tmp/held_out/$part.tsv
done
```

### afrikaans.model

- **学習コーパス**: UD Afrikaans-AfriBooms の train split を 3 回と、アフリカーンス語版 Wikipedia の 11,000 行、
  Tatoeba の 4,781 文。一部の行をつないだもの（15,068 行、空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベースのテンプレートと `TW`、平均化パーセプトロンの学習を 10 エポック、特徴量ごとに
  1 つの重みに集約、剪定なし（8,082 特徴量）。[モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: ツリーバンクの test split で 99.92%（適合率 99.93%、再現率 99.92%）
- **境界 F1（held-out）**: 99.97%
- **ファイルサイズ**: 約 218 KB

### afrikaans_pos.model

- **アルゴリズム**: 二段構成の分割と品詞推定
- **stage-2 特徴量セット**: `full`。stage 1 は `TW`、10 エポック
- **単語 F1（held-out）**: ツリーバンクの test split で 99.94%
- **タグ付き単語 F1（held-out）**: 96.46%
- **ファイルサイズ**: 約 4.5 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#afrikaans_posmodel)を参照

## モデルを作る

次の手順で、ツリーバンクと、このリポジトリにある品詞付きの文から `afrikaans.model` と `afrikaans_pos.model` を作ると、
同梱モデルと同じファイルになります。コマンドは、上から順に 1 つのシェルに貼り付けてください。前のコマンドで設定した変数を
後で使います。作るファイルはすべて `data/afrikaans` に入り、git の対象になりません。手順 4 の 2 つの学習は、
約 0.3 GB と約 0.5 GB のメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件) が必要です。ほかの言語でこの手順を済ませている
なら、飛ばして、クローンしたディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

ツリーバンクを、UD の r2.19 から取得します:

```sh
afribooms=$(bash scripts/corpus/download_udtreebank.sh -l af -o data/afrikaans)
```

### 3. コーパスを作る

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) は、ツリーバンクの語の品詞を[上](#ツリーバンクの品詞)のとおりに
直します。ツリーバンクをコーパスに 3 回入れ、その後に品詞を付けた文を入れます。[`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) は、文の一部を 1 行につなぎます:

```sh
litsea corpus convert -l afrikaans "$afribooms" data/afrikaans/treebank.tsv
for _ in 1 2 3; do cat data/afrikaans/treebank.tsv; done > data/afrikaans/sentences.tsv
cat resources/train/afrikaans_wikipedia.tsv resources/train/afrikaans_tatoeba.tsv >> data/afrikaans/sentences.tsv
litsea corpus join data/afrikaans/sentences.tsv data/afrikaans/corpus.tsv
```

### 4. モデルを学習する

最初のコマンドが単語分割のモデル、次が品詞も付けるモデルを作ります:

```sh
litsea train -l afrikaans --epochs 10 --tag-free data/afrikaans/corpus.tsv data/afrikaans/afrikaans.model
litsea train -l afrikaans --pos --epochs 10 --stage2-features full data/afrikaans/corpus.tsv data/afrikaans/afrikaans_pos.model
```

### 5. テキストを分割する

出力は、[使用例](#使用例)と同じです:

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment data/afrikaans/afrikaans.model
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment data/afrikaans/afrikaans_pos.model
```

## 品詞付きの文を作る

`resources/train/afrikaans_wikipedia.tsv` と `afrikaans_tatoeba.tsv` はリポジトリにあるので、上の手順には要りません。この
ファイルを作り直したり、別のテキストから作ったりするには、`scripts/corpus/corpus_afrikaans.py` のほかに、アフリカーンス語版
Wikipedia のダンプ、Tatoeba の書き出し、SADiLaR のコーパス、PyTorch、Transformers、AfroXLMR が必要です。GPU を使わず
32 スレッドの CPU で、品詞を付けるモデルの学習と品詞付けに、合わせて約 50 分 かかりました。別のマシンでは、一部の
品詞が変わることがあります。コマンドは
[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) にあります。

## 学習データのライセンス

UD Afrikaans-AfriBooms は CC BY-SA 4.0、アフリカーンス語版 Wikipedia のテキストは CC BY-SA 4.0、Tatoeba のテキストは
CC BY 2.0 FR で公開されています。品詞を付けるモデルの学習に使ったコーパスも含めて、
[ライセンス](../license.md#アフリカーンス語の学習データcc-by-sa-40cc-by-20-fr)を参照してください。

## 使用例

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
# Ds.   Botha   het   nie   'n   foto   van   die   Suid-Afrikaanse   skool   gekry   nie .

echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans_pos.model
# Ds./NOUN  /X Botha/PROPN  /X het/AUX  /X nie/ADV  /X 'n/DET  /X foto/NOUN  /X van/ADP  /X die/DET  /X Suid-Afrikaanse/ADJ  /X skool/NOUN  /X gekry/VERB  /X nie/PART ./PUNCT
```
