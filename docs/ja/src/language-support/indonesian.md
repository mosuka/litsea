# インドネシア語

Litsea は、インドネシア語（Bahasa Indonesia）の単語分割と品詞推定に対応しています。モデルは、
Universal Dependencies r2.19 の 3 つのツリーバンクで学習しています（issue #444）。言語は
`Language::Indonesian` で、名前は `indonesian`、ISO 639-1 のコードでは `id` です。

インドネシア語は語の間に空白を入れて書くため、ほとんどの境界は空白で決まります。モデルが
判定するのは、句読点の周りと、2 つの語が続けて書かれた文字列の中の境界です。たとえば
`rumahnya`（彼の家）は `rumah` と `nya` の 2 語です。

| ツリーバンク | テキスト | train の文 | train の語 |
|--------------|----------|-----------:|-----------:|
| UD Indonesian-GSD の train split | 主に Wikipedia のような文章 | 4,482 | 97,602 |
| UD Indonesian-CSUI の train split | ニュース（多くは経済） | 656 | 18,222 |
| UD Indonesian-PUD のニュース | 翻訳されたニュース | 500 | 9,416 |

## 何を 1 語とするか

モデルはツリーバンクに従います:

- **語に付く代名詞**は 1 語です: `rumahnya` は `rumah` と `nya`（彼の、彼女の、その）、`ibumu` は
  `ibu` と `mu`（あなたの）で、`ku`（私の）も同じように切ります。
- 神を指す、**大文字で始まる** `Nya` も同じように切ります: `kepadaNya` は `kepada` と `Nya` です。この語が
  あるため、[語の途中の大文字](overview.md#語の途中の大文字)の前を切るかどうかは、モデルが判定します。
  `YouTube` は、それでも 1 語になります。
- **助詞** `lah`、`kah`、`pun` も 1 語です: `Apakah` は `Apa` と `kah`、`Itulah` は `Itu` と `lah`
  です。
- **動詞の前に付く** `ku`（私が）と `kau`（あなたが）も 1 語です: `kukatakan`（私が言う）は `ku` と
  `katakan` です。
- **接頭辞と接尾辞**は語の中に残ります: `membeli`、`diadakan`、`penjualan`、`ke-2`、`1990-an`。
- **繰り返して書く語**は 1 語です（`anak-anak`）。ハイフンのある複合語も 1 語です
  （`pro-Beijing`、`Asia-Afrika`）。
- **範囲**は 3 語で（`2008-2012`、`Januari-September`）、スラッシュはそれだけで 1 語です
  （`17/8/1945`）。
- **数**は、区切りの記号も含めて 1 語です: `50.000`、`7,3`。後に続くパーセント記号と、前に付く
  通貨の記号（`Rp50.000`）は、それぞれ別の 1 語です。
- `biasanya`、`akhirnya`、`misalnya`、`maupun`、`walaupun` は、ほとんどの場合 1 語のままです。

ツリーバンクの中で切り方がそろっていない語もあり、モデルの出力も揺れます。学習データでは、
`lainnya` は 66 か所で 1 語、8 か所で 2 語、`adanya` は 29 か所と 14 か所、`meskipun` は 33 か所と
5 か所です。

`nya` は、学習データの 1,507 か所で代名詞（`PRON`）、351 か所で冠詞（`DET`）です。

## 空白なしで続く語

学習データには、前の語の文字のすぐ後から始まる語が 2,248 あります。内訳は `nya` が 1,825、`kah` が
221、`lah` が 86、`pun` が 44、`mu` が 34、`ku` が 30、`ku` か `kau` の後の動詞が 6、ほかが 2 です。

ほかのテンプレートが読むのは、すき間の前後の 3 文字ずつで、これだけでは足りません: `rumahku` の
`ku` は 1 語で、`buku`（本）の `ku` は語の一部です。そこでインドネシア語も、ペルシア語のために
作ったテンプレート `WD1` を使います。空白や記号で区切られた文字列の全体と、その中でのすき間の
位置を読むものです（[特徴量抽出](../algorithm/feature-extraction.md#言語固有の特徴量)を参照）。

ニュースと百科事典には、一人称と二人称の語がほとんど出てきません。そのため `litsea corpus
augment -l indonesian` は、コーパスの文を写して語を 1 つだけ変えた文を、種類ごとに 60 文ずつ足します
（`--attached-words`）:

| 足すもの | もとにするもの |
|----------|----------------|
| `rumahku`、`rumahmu` | 名詞か前置詞の後の `nya`（`rumahnya`） |
| `kulihat`、`kaulihat`（私が見る、あなたが見る） | 受け身の動詞の `di`（`dilihat`、見られる） |
| `datanglah` | 空白の前にある動詞・形容詞・副詞か `nya` |

効果は、小説『Azab dan Sengsara』（1920 年）の最初の 5 章で測りました。`buku` や `adalah` のように、
続けて書いた語に見えるだけの語は、手で作った一覧で除いています。値は、付く語が切れる割合で、
[下](#設定の選び方)に書く取り分けた文を使わずに学習した分割モデルの、3 つのシードの平均です:

| 付く語 | 箇所 | 文を足さない | 文を足す |
|--------|-----:|-------------:|---------:|
| `nya` | 1,827 | 97.2% | 97.0% |
| `lah` | 743 | 74.8% | 80.0% |
| `kah` | 173 | 96.5% | 96.5% |
| `ku`（私の） | 230 | 60.0% | 80.1% |
| `mu` | 73 | 74.4% | 90.4% |
| 動詞の前の `ku`、`kau` | 78 | 3.9% | 47.9% |
| `nya` と `lah` が続くもの | 17 | 5.9% | 29.4% |
| 全体 | 3,141 | 85.8% | 90.0% |

一覧にある語の 455 か所では、誤って切れるものが 1 か所から 10 か所に増えます。取り分けた文での
スコアの差は、タグ付きでもタグなしでも 0.1 ポイント以内です。

次の誤りが残ります:

- 動詞の前の `ku` と `kau` は、半分以上が動詞に付いたままになることがあります: `Kulihat`（私が見る）は、どちらの
  モデルでも 1 語です。
- 学習データにない語では、`nya` が付いたままになることがあります。文学によく出る `tiadalah` や
  `bapaknya` のような形も、1 語のまま残ることがあります。`ibuku`（私の母）も、文脈によっては
  1 語です。
- 長い語の中に付く語と同じ文字の並びがあると、そこで切れることがあります: `penyalahgunaan`（乱用）は
  `penya` と `lahgunaan` になります。

[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)に `penyalahgunaan` を登録すると、
1 語のままになります。

## ツリーバンクのテキスト

UD Indonesian-CSUI と UD Indonesian-PUD のテキストは、書かれたとおりです。UD Indonesian-GSD は、
記号の前後に空白があり、略語のピリオドをいつも別の 1 語にしています。そのため `litsea corpus augment
-l indonesian` は、ほかの処理の前にテキストを直します:

| ツリーバンク | 実際の文章 | 学習データでの数 | 直し方 |
|--------------|------------|-----------------:|--------|
| `pro - Beijing`、`K - pop` | `pro-Beijing`、`K-pop` | 256 語 | 空白を詰め、ほかの 2 つのツリーバンクと同じく 1 語にする |
| `2008 - 2012`、`Februari - April` | `2008-2012`、`Februari-April` | 範囲 118 個 | 空白を詰める。両端は 2 語のまま |
| `jiwa / km2` | `jiwa/km2` | スラッシュ 122 個 | 空白を詰める |
| `95 %` | `95%` | 記号 52 個 | 空白を詰める |
| `Dr` と `.` の 2 語 | `Dr.` | 164 か所 | 表にある略語とイニシャルに、ピリオドを戻す |

ほかの語の間にある、両側に空白のあるハイフンは、ダッシュかもしれないので、201 個をそのまま残します。
ほかの 2 つのツリーバンクの 1,156 文のうち、この処理で変わるのは 1 文です。

ほかのテキストでは、両側に空白のあるハイフンはたいていダッシュです。`--no-mend` を付けるとテキストを
直しません。これらのツリーバンク以外のコーパスには、付けてください。

直さずに学習した分割モデルでは、インドネシア語版 Wikipedia の略語のうち 1 語に保たれるものは、
90% ではなく 70% でした（次の節を参照）。[下](#設定の選び方)に書く、GSD から取り分けて直した文での
単語 F1 は、99.14% ではなく 98.45% でした。

## 略語

行の途中にある文末のピリオドは語から切り、`Dr.`、`Prof.`、`Tn.`、`Ny.`、`H.`、`Jl.`、`No.`、`PT.` などの
略語と、人名のイニシャルのピリオドは残します。学習コーパスには、表にある略語ごとに 10 文と、コーパスに
似た語があれば、その語で文が終わる例を同じ数だけ足しています。合わせて 1,260 文です
（[コーパスの準備](../training-guide/preparing-corpus.md#略語)を参照）。[短い名前](../training-guide/preparing-corpus.md#文の終わりの短い名前)で
終わる文も 600 足しています。

インドネシア語版 Wikipedia の記事で、43 種類の略語と、文を終える短い語 1,083 種類を、それぞれ最大 60 か所調べました。値は、語ごとの割合の平均です:

| 箇所 | `indonesian.model` | `indonesian_pos.model` |
|------|-------------------:|-----------------------:|
| ピリオドが略語の一部: 残る | 91.1% | 92.6% |
| 行の途中で文を終える: 切れる | 99.4% | 99.7% |

モデルにできないこと:

- `dll.`（など）は、ツリーバンクと同じく `dll` と `.` の 2 語です。`hlm.`（ページ）と、`Rev.` や `Sgt.`
  のような外国の敬称も、ピリオドが切れます。
- `indonesian.model` は、スラッシュの片側だけを切ることがあります: `km/jam` は `km/` と `jam` に
  なります。Wikipedia の 5,000 か所のうち 647 か所で起きました。1 段目が直前の判定を見る
  `indonesian_pos.model` では、1 か所だけでした。
- 月の範囲は、1 語のままになることがよくあります。`Januari-Maret` は、どちらのモデルでも 1 語です。
  学習データに 7 か所しかないためです。Wikipedia の 172 か所のうち、両側を切ったのは `indonesian.model` で
  67 か所、`indonesian_pos.model` で 98 か所でした。

## パーセント記号

小数にはコンマを使い、ツリーバンクではその後にたいてい `persen` と書きます。学習データには、
`7,3 persen` の形が 154 か所、`7,3%` の形が 17 か所あります。そこで `litsea corpus augment` は、文の
半分を無作為に選び、`persen` を空白なしの `%` に書き換えます（`--typeset`）。変わるのは 79 文です。

書き換えないと、品詞推定モデルは、Wikipedia でパーセント記号の前にある小数 3,513 か所のうち 0.6% を
途中で切りました。書き換えると 0.02% です（12 のシードの平均。範囲は 0.0〜1.4% と 0.0〜0.1%）。同梱の
2 つのモデルは、別の 704 か所を 1 か所も切りませんでした。

## 文字タイプ

インドネシア語は、フランス語の文字タイプを使います。英語の 7 つのコードで、アクセント付きの文字も
文字に入れるもの（`latin_char_type_id`）です。これらが `O` になる英語の文字タイプでも、スコアの差は
標準誤差の 2 倍以内でした。

## 設定の選び方

設定は、そのために取り分けた文で選びました。GSD の dev split を直したもの（559 文）、dev split のない
CSUI の train split から 5 文ごとに 1 文（131 文）、PUD のニュースから 2 文ごとに 1 文（250 文）です。
下のモデルは残りの文で学習し、コーパスは 3 つのシードで作りました。値は 3 つの平均です。同梱のモデルは、
取り分けた CSUI と PUD の文も使って学習しています。設定の選択には、Wikipedia と小説の文章も使いました。
test split は、同梱のモデルの採点だけに使いました。差には、文に対する対にした差の標準誤差（SE）を付けて
います。この節の値と、上の付く語とテキストの直しの値は、短い名前の文（issue #536）を足す前に測ったものです。

### 分割

単語 F1 です。「つないだ行」は 3 つを合わせて一部の文を 1 行につないだもの、「空白なし」は GSD で文字か
数字にはさまれた境界（234 か所）の F1、「小説」は上の 3,141 か所のうち切れたものの割合です:

| テンプレート | エポック | GSD | CSUI | PUD | つないだ行 | 空白なし | 小説 | サイズ |
|--------------|---------:|----:|-----:|----:|-----------:|---------:|-----:|-------:|
| ベースのみ | 20 | 98.56% | 98.75% | 98.96% | 98.67% | 83.5% | 79.5% | 0.08 MB |
| `TW` あり | 20 | 99.02% | 99.42% | 99.30% | 99.14% | 90.5% | 87.2% | 0.22 MB |
| `TW` と `QW` | 20 | 99.06% | 99.43% | 99.29% | 99.18% | 91.1% | 87.9% | 0.37 MB |
| `TW` と `WD1` | 10 | 99.13% | 99.32% | 99.37% | 99.21% | 92.5% | 89.8% | 0.26 MB |
| **`TW` と `WD1`** | **20** | 99.14% | 99.51% | 99.36% | 99.26% | 92.6% | 90.0% | 0.27 MB |
| `TW` と `WD1` | 50 | 99.13% | 99.59% | 99.38% | 99.27% | 92.7% | 90.2% | 0.28 MB |
| `TW`、`WD1`、`QW` | 20 | 99.15% | 99.56% | 99.35% | 99.26% | 92.8% | 89.6% | 0.41 MB |
| `TW`、`WD1`、`WC` | 20 | 99.12% | 99.47% | 99.34% | 99.23% | 92.4% | 89.7% | 0.27 MB |

つないだ行では、`TW` で 0.43〜0.53 ポイント（SE 0.08）、`WD1` を加えてさらに 0.11〜0.12 ポイント
（SE 0.03〜0.05）上がりました（3 つのシードの範囲）。両方がある上に `QW` や `WC` を加えても、どのシードでも
標準誤差の 2 倍を超えては上がりませんでした。20 エポックは、CSUI で 10 エポックを 0.15〜0.24 ポイント
（SE 0.09〜0.14）上回り、50 エポックと同じ程度でした。

### 品詞推定

品詞のタグ付き単語 F1 です:

| stage-2 特徴量 | エポック | GSD | CSUI | PUD | つないだ行 | サイズ |
|----------------|---------:|----:|-----:|----:|-----------:|-------:|
| `balanced` | 20 | 92.02% | 90.35% | 90.71% | 91.32% | 2.32 MB |
| `full` | 10 | 92.44% | 91.48% | 91.23% | 91.97% | 2.46 MB |
| **`full`** | **20** | 92.39% | 91.69% | 91.35% | 92.02% | 2.63 MB |
| `full` | 50 | 92.31% | 91.73% | 91.37% | 91.97% | 2.79 MB |

つないだ行では、`full` が `balanced` を 0.70〜0.72 ポイント上回りました（SE 0.11〜0.12）。エポック数による差は、
標準誤差の 2 倍以内でした。

### ツリーバンク

一部のツリーバンクだけで、`full`、20 エポックで学習したときのタグ付き単語 F1 です:

| 学習に使ったもの | GSD | CSUI | PUD |
|------------------|----:|-----:|----:|
| GSD | 92.35% | 84.54% | 89.58% |
| GSD と PUD | 92.41% | 84.94% | 90.51% |
| GSD と CSUI | 92.36% | 91.53% | 90.53% |
| **3 つすべて** | 92.39% | 91.69% | 91.35% |

CSUI を加えると、PUD のニュースでも 0.8〜1.1 ポイント（SE 0.21〜0.22）上がり、その上に PUD を加えると
さらに 0.7〜0.9 ポイント（SE 0.19〜0.22）上がります。

## 学習済みモデル

どちらのモデルも、GSD と CSUI の train split と PUD のニュース（5,638 文）で学習しています。テキストを
直し、2,100 文を足し、一部の文を 1 行につないであります（5,821 行）。採点は、test split と PUD の
Wikipedia の文に対する `litsea evaluate` の値で、空白のトークンは採点に含みません。「規則」は、モデルを
使わずに、空白と、句読点や記号の 1 文字ごとに切ったものです。「つないだ行」は、1 行に最大 5 文まで
つないだときの `indonesian.model` の単語 F1 です。

| test split | 文 | 規則 | `indonesian.model` の単語 F1 | つないだ行 | `indonesian_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|-----------------------------:|-----------:|---------------------------------:|----------------:|
| PUD の Wikipedia | 500 | 93.84% | 99.61% | 99.61% | 99.60% | 92.47% |
| GSD、直したもの | 557 | 94.18% | 99.53% | 99.55% | 99.58% | 92.86% |
| CSUI | 374 | 91.14% | 99.38% | 99.35% | 99.34% | 92.59% |
| GSD、ツリーバンクのまま | 557 | 94.86% | 99.33% | | 99.38% | 92.58% |

このうち、文字か数字にはさまれた境界（空白なしで続く語）だけの F1 です:

| test split | 箇所 | `indonesian.model` の F1 | `indonesian_pos.model` の F1 |
|------------|-----:|-------------------------:|-----------------------------:|
| PUD の Wikipedia | 210 | 95.1% | 94.9% |
| GSD、直したもの | 214 | 95.4% | 95.4% |
| CSUI | 255 | 94.2% | 94.7% |

設定の選択に使っていない、小説の最後の 4 章で、付く語が切れる割合です:

| 付く語 | 箇所 | `indonesian.model` | `indonesian_pos.model` |
|--------|-----:|-------------------:|-----------------------:|
| `nya` | 831 | 95.4% | 94.5% |
| `lah`、`kah` | 467 | 81.4% | 81.6% |
| 語の後の `ku`、`mu` | 123 | 94.3% | 93.5% |
| 動詞の前の `ku`、`kau` | 48 | 43.8% | 31.3% |

PUD の Wikipedia の文は `resources/eval/` にあります（`indonesian_pud_wiki_test.tsv`）。次のコマンドで、
GSD の test split を作り直し、モデルを採点できます:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l id -o /tmp)
litsea corpus convert "${train%-train.conllu}-test.conllu" /tmp/id_test.tsv
litsea corpus augment -l indonesian --typeset 0 --abbreviations 0 --attached-words 0 \
  --short-names 0 /tmp/id_test.tsv /tmp/indonesian_test.tsv
litsea evaluate models/indonesian.model /tmp/indonesian_test.tsv
litsea evaluate models/indonesian_pos.model /tmp/indonesian_test.tsv
```

CSUI は直す必要がなく、次のコマンドで作り直せます:

```sh
csui=$(bash scripts/corpus/download_udtreebank.sh -l id-csui -o /tmp)
litsea corpus convert "${csui%-train.conllu}-test.conllu" /tmp/id_csui_test.tsv
litsea evaluate models/indonesian.model /tmp/id_csui_test.tsv
litsea evaluate models/indonesian_pos.model /tmp/id_csui_test.tsv
```

### indonesian.model

- **学習コーパス**: UD Indonesian-GSD と Indonesian-CSUI の train split と、UD Indonesian-PUD の
  ニュース。テキストを直し、一部の文の `persen` を `%` に書き換え、略語と付く語のための文と短い名前で終わる文を足し、
  一部の文をつないだもの（5,821 行、空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW` と `WD1`、平均化パーセプトロンの学習を
  20 エポック、特徴量ごとに 1 つの重みに集約、剪定なし（9,799 特徴量） --
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: PUD の Wikipedia の文で 99.61%（適合率 99.69%、再現率 99.53%）、
  GSD で 99.53%、CSUI で 99.38%
- **境界 F1（held-out）**: PUD の Wikipedia の文で 99.85%、GSD で 99.82%、CSUI で 99.77%
- **ファイルサイズ**: 約 274 KB

### indonesian_pos.model

- **アルゴリズム**: 二段構成の分割と品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW` と `WD1` あり、20 エポック
- **単語 F1（held-out）**: PUD の Wikipedia の文で 99.60%、GSD で 99.58%、CSUI で
  99.34%
- **タグ付き単語 F1（held-out）**: PUD の Wikipedia の文で 92.47%、GSD で 92.86%、CSUI で
  92.59%
- **ファイルサイズ**: 約 2.7 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#indonesian_posmodel)を参照

## モデルを作る

ツリーバンクから `indonesian.model` と `indonesian_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/indonesian` に入ります。
手順 4 の 2 つの学習は、それぞれ 170 MB と 280 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD Indonesian-GSD、UD Indonesian-CSUI、UD Indonesian-PUD のリリース r2.19 を取得します:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l id -o data/indonesian)
csui=$(bash scripts/corpus/download_udtreebank.sh -l id-csui -o data/indonesian)
pud=$(bash scripts/corpus/download_udtreebank.sh -l id-pud -o data/indonesian)
```

### 3. コーパスを作る

コーパスは、GSD と CSUI の train 分割と、`awk` のコマンドが取り出す PUD のニュースです。
PUD の残りの半分（Wikipedia）はゴールドファイルに使います。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が GSD のテキストを直し（[ツリーバンクのテキスト](#ツリーバンクのテキスト)を参照）、
一部の文の `persen` を `%` に書き換え、略語と付く語のための文と短い名前で終わる文を足し、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます:

```sh
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > data/indonesian/pud_news.conllu
litsea corpus convert "$gsd" "$csui" data/indonesian/pud_news.conllu data/indonesian/converted.tsv
litsea corpus augment -l indonesian data/indonesian/converted.tsv data/indonesian/augmented.tsv
litsea corpus join data/indonesian/augmented.tsv data/indonesian/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l indonesian --epochs 20 --tag-free data/indonesian/corpus.tsv data/indonesian/indonesian.model
litsea train -l indonesian --pos --epochs 20 --stage2-features full data/indonesian/corpus.tsv data/indonesian/indonesian_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "Harga beras naik 7,3% pada tahun 2008-2012." | litsea segment data/indonesian/indonesian.model
echo "Bukunya ada di rumah Prof. Budi." | litsea segment data/indonesian/indonesian_pos.model
```

## 学習データのライセンス

UD Indonesian-GSD と UD Indonesian-CSUI は CC BY-SA 4.0、UD Indonesian-PUD は CC BY-SA 3.0 で
ライセンスされています。CSUI のもとになったツリーバンクのライセンスは商用の利用を認めていないため、この
リポジトリに文を入れているのは PUD だけです。
[ライセンス](../license.md#インドネシア語の学習データcc-by-sa-40-と-cc-by-sa-30)を参照してください。

## 使用例

```sh
echo "Harga beras naik 7,3% pada tahun 2008-2012." | litsea segment ./models/indonesian.model
# Harga   beras   naik   7,3 %   pada   tahun   2008 - 2012 .

echo "Bukunya ada di rumah Prof. Budi." | litsea segment ./models/indonesian_pos.model
# Buku/NOUN nya/PRON  /X ada/VERB  /X di/ADP  /X rumah/NOUN  /X Prof./PROPN  /X Budi/PROPN ./PUNCT
```
