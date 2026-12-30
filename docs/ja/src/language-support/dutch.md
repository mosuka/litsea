# オランダ語

Litsea は、オランダ語（Nederlands）の単語分割と品詞推定に対応しています。モデルは、Universal
Dependencies r2.19 の 2 つのツリーバンクで学習しています（issue #432）。言語は `Language::Dutch` で、
名前は `dutch`、ISO 639-1 のコードでは `nl` です。

オランダ語は語の間に空白を入れて書き、空白で区切られた文字列は、記号を除けば 1 語です。モデルが決めるのは、
どの記号が独立した語かです。文末のピリオドは独立した語で、`blz.`（ページ）や `12 okt.`（10 月 12 日）の
ピリオドは語の一部です。引用符は独立した語で、`'s avonds`（晩に）のアポストロフィは語の一部です。

| ツリーバンク | テキスト | 使う部分 | 文 | 語 |
|--------------|----------|----------|---:|---:|
| UD Dutch-LassySmall | Wikipedia | train split | 13,817 | 239,941 |
| UD Dutch-Alpino | 1969〜1970 年の新聞（7,121 文）、質問文、テスト用の例文、文法書の例文 | train split から [60 文](#学習データのライセンス)を除いたもの | 12,229 | 184,992 |

## 何を 1 語とするか

2 つのツリーバンクの切り方は、括弧の中の 10 個ほどの数を除いて同じです。そのため、`litsea corpus convert` に
オランダ語の規則はありません。どちらも次のように切ります:

- **アポストロフィ**は語に含めます: `zo'n`（そのような）、`foto's`（写真の複数形）、`z'n`（彼の）、`'s`、`'t`、
  `'90`
- **略語**は、ピリオドも含めて 1 語です: `dr. Bos`、`blz. 12`、`ca. 1850`、`o.a.`（…など）、`d.w.z.`
  （つまり）
- ハイフンのある**複合語**は 1 語です: `Zuid-Holland`、`21-jarige`（21 歳の）
- **数**は、区切りの記号とパーセント記号も含めて 1 語です: `1.250`、`2,5`、`9%`、`1914-1918`。`9 %` のように
  空白があれば、2 語です
- 一部を**括弧に入れた**語は 1 語です: `(her)opening`（（再）開場）

学習データでは、空白で区切られた文字列 379,806 のうち、（記号を数えずに）2 語以上のものは 2 つだけです。2 か所に
分けて書く動詞は、2 語のままです: `belde ... op`（電話した）。

## 略語と文末

ツリーバンクは 1 行 1 文なので、行末のピリオドは必ず切れます。行の途中では、文末と略語を見分ける必要があり
ます。モデルに見えるのは、ピリオドの前の 3 文字と、その後の文字です。`litsea corpus augment -l dutch` は、
ツリーバンクに少ないものを加えます:

- 76 の略語ごとに 10 文（`--abbreviations`）と、略語に似た語の後の文末のための 400 文。合わせて 1,160 文です。
  敬称（`dr.`、`mevr.`、`St.`）は名前の前に置きます。`blz.`、`art.`、`ca.` と月の名前（`okt.`）は数の前にだけ
  置きます。名前の前にも置くと、`concept.` や `sept.` のように同じ終わり方をする語のピリオドまで残ることを
  教えてしまうためです。そのほか（`bijv.`、`vgl.`、`jr.`）も、名前の前に置きます。
  ピリオドの後ろが大文字だと、新しい文の始まりに見えるためです。
- 3 つの形の文を、それぞれ 600 文（`--attached-words`）: 文の終わりの単位（`300 m.`）、文の終わりの 2〜3 文字の
  名前（`de Aa.`、`World Cup.`）、コンマか閉じ括弧の前の大文字 1 字（`Karel V,`）。略語の文には、ピリオドの
  残る短い語が多いので、それと釣り合わせるためのものです。

次の表は、オランダ語版 Wikipedia の 81,875 段落で、正しく切れた箇所の割合です。「なし」は、[`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) で文をつないだだけのコーパスの分割モデルです。どちらも、コーパスの
無作為な選択の、3 つのシードの平均です:

| 箇所 | 数 | なし | あり |
|------|---:|-----:|-----:|
| 名前の前の敬称: `dr. Bos` | 471 | 98.4% | 100.0% |
| 数の前の `blz.`、`art.`、`ca.` など | 727 | 88.3% | 99.4% |
| `o.a.`、`vgl.`、`enz.` など | 787 | 97.1% | 99.2% |
| `12 okt. 1990` のような日付（作った文） | 280 | 28.6% | 100.0% |
| 単位の後の文末: `300 m.` | 344 | 73.4% | 99.9% |
| コンマの前の大文字 1 字: `Karel V,` | 265 | 95.1% | 100.0% |
| 一重の引用符に入れた語: `‘boek’` | 231 | 76.3% | 98.3% |
| 段落の途中の文末 | 143,677 | 99.92% | 99.95% |

「作った文」には、ピリオドを付けて縮める 7 つの月の名前があります。Wikipedia は、月の名前を縮めずに書きます。

文を加えると、悪くなる形が 3 つあります。1 語のまま残る割合は、名前の前のイニシャルで 99.9% から 99.2% に（686
か所）、`zanger(es)` のような語で 36.3% から 27.0% に（159 か所）下がりました。三点が語から切れる割合は、100% から
95.5% に（37 か所）下がりました。

## 組版

ツリーバンクには曲がった引用符とアポストロフィがなく、Alpino はパーセントをいつも `procent` と書いています。
`litsea corpus augment -l dutch` は、書き換える所のある文の半分を、次の 4 つの書き方のどれかに書き換えます:

| 書き方 | 引用符 | アポストロフィ | |
|--------|--------|----------------|-|
| `curly` | `“` `”` | `’s avonds`、`zo’n` | |
| `single` | `‘` `’` | `’s avonds`、`zo’n` | 略語の後と、数と単位の間を、改行しない空白（U+00A0）にする |
| `low` | `„` `”` | `‘s avonds`、`zo’n` | |
| `comma` | `,,` `''` | `'s avonds`、`zo'n` | 新聞の書き方 |

ワープロは、語の先頭のアポストロフィを開く引用符に変えてしまいます。`low` は、その形も示します。どの書き方でも、
`10 procent` は 1 語の `10%` になります。

セグメンターに、オランダ語だけの読み替えはありません。ほかの言語と同じく、判定は Unicode の NFC にした文字で行い、
返す語の文字は入力のままです。

## 残る誤り

- **語の中の括弧**: `(inter)nationale` は、ほとんどの箇所で、開く括弧だけが切れて `(` と `inter)nationale` に
  なります。`zanger(es)` は、半分以上の箇所で、閉じる括弧が切れます。ツリーバンクではどちらも 1 語ですが、学習データ
  には、前の形が 12 個、後の形が 9 個しかありません。
- **略語と同じ終わり方をする語**: 段落の途中の文末で、`prof.` と同じ終わり方をする `trof.`、`betrof.`、`overtrof.`、
  `aantrof.` のピリオドは、どちらのモデルでも語に残ります（Wikipedia の 163,754 段落にある 59 か所すべて）。
  `dutch_pos.model` では、`hof.`（裁判所。64 か所のうち 13 か所）、`rug.`（背中。30 か所のうち 9 か所）、`dvd.`（12
  か所のうち 9 か所）でも残ることがあります。
- **大文字の前の `art.`、`min.`、`gem.`** では、ほとんどの箇所でピリオドが切れます。文末なら正しく（`min` は 1 つの
  語でもあります）、`gem. Haarlem`（ハールレム市）では誤りです。数の前では語に残ります。
- **語の前の月の名前**: `Op 12 okt. kocht hij` では、`okt.` のピリオドを切ります。Wikipedia の段落に、この形は
  ありませんでした。
- **`US$`** は、空白の前では、たいてい `US` と `$` の 2 語になります。改行しない空白の前と、`US$20` の形では切れません。
  ツリーバンクにはありません。
- **行の先頭の `''`** は、語に付いたままになることがあります: `''Buitenhof''` では、閉じる方だけが切れます。
  行の途中か、`,,Buitenhof''` の形なら、正しく切れます。

[ユーザー辞書](#ユーザー辞書)に登録すると、`US$` などを 1 語にできます。

## 文字タイプ

フランス語の 7 つのコード（`latin_char_type_id`）を使います。`ë` は `e` と同じ小文字、`Ë` は大文字として扱い、
1 文字で書いた `ĳ` も同じです。英語の文字タイプに替えても、dev split の値の変化は誤差より小さいものでした。

## ユーザー辞書

[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)の語は、英語と同じく、空白か記号で
区切られた文字列の全体と一致する所にだけ適用されます。`boek` を登録しても、`boekenkast` は切れません。ハイフンは
記号なので、登録した名前は複合語の中でも見つかります。`Holland` を登録すると、`Zuid-Holland` は `Zuid-` と
`Holland` になります。複合語も登録してください。当てはまる語のうち、いちばん長いものが使われます。`Rode Kruis` の
ような句を登録すると、1 語になります。

## 設定の選び方

設定は、モデルの学習に使っていない次の文で選びました:

- UD Dutch-LassySmall の dev split（Wikipedia）。1,542 文、28,129 語
- UD Dutch-Alpino の dev split（新聞）。718 文、11,541 語

オランダ語版 Wikipedia の段落も使いました。test split で選んだ設定はありません。SE は、同じ文どうしの
差から求めた標準誤差です。値は、コーパスの無作為な選択の、3 つのシードの平均です。

### 分割

単語 F1:

| テンプレート | エポック | Wikipedia | 新聞 | サイズ |
|--------------|---------:|----------:|-----:|-------:|
| ベース | 10 | 99.82% | 99.81% | 0.07 MB |
| **`TW`** | **10** | 99.81% | 99.83% | 0.16 MB |
| `TW` | 5 | 99.82% | 99.83% | 0.15 MB |
| `TW` | 20 | 99.80% | 99.83% | 0.17 MB |
| `TW` と `WC` | 10 | 99.81% | 99.86% | 0.17 MB |
| `TW` と `QW` | 10 | 99.82% | 99.83% | 0.26 MB |
| `TW` と `WD1` | 10 | 99.82% | 99.83% | 0.16 MB |
| `TW` と `KW` | 10 | 99.81% | 99.83% | 0.59 MB |

どれも互角です。`TW` は、Wikipedia の段落で選びました。段落の途中で `hof.` の後が文末になる 64 か所のうち、
品詞モデルがピリオドを残したのは、`TW` なしで 64 か所すべて、ありで 3〜13 か所です。文を加えないコーパスでは、新聞での単語 F1 が 98.90% から
99.10% に上がりました。

### 品詞推定

タグ付き単語 F1:

| テンプレート | stage-2 特徴量 | エポック | Wikipedia | 新聞 | サイズ |
|--------------|-----------------|---------:|----------:|-----:|-------:|
| `TW` | `fast` | 10 | 92.96% | 93.49% | 4.62 MB |
| `TW` | `balanced` | 10 | 93.09% | 93.63% | 4.59 MB |
| `TW` | `full` | 5 | 93.79% | 94.25% | 4.40 MB |
| **`TW`** | **`full`** | **10** | 93.87% | 94.49% | 4.80 MB |
| `TW` | `full` | 20 | 93.89% | 94.61% | 5.16 MB |
| ベース | `full` | 10 | 93.86% | 94.49% | 4.70 MB |
| `TW` と `QW` | `full` | 10 | 93.87% | 94.48% | 4.91 MB |

`full` は `balanced` より、Wikipedia で 0.76〜0.80 ポイント（SE 0.10）、新聞で 0.75〜0.95 ポイント（SE
0.14〜0.16）高い値でした。

### ツリーバンクと、加える文

分割モデルの単語 F1 と、品詞モデルのタグ付き単語 F1 です。最後の行のほかは、[`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) の文を加えています:

| 学習に使ったもの | Wikipedia | 新聞 |
|------------------|----------:|-----:|
| LassySmall | 99.84% / 93.52% | 99.39% / 92.65% |
| Alpino | 99.75% / 92.25% | 99.58% / 93.58% |
| **両方** | 99.81% / 93.87% | 99.83% / 94.49% |
| 両方。組版の書き換えなし | 99.84% / 93.87% | 99.06% / 93.88% |
| 両方。略語の文なし | 99.83% / 93.94% | 99.85% / 94.49% |
| 両方。`--attached-words` の文なし | 99.83% / 93.88% | 99.85% / 94.59% |
| 両方。書き換えも加える文もなし | 99.85% / 93.89% | 99.10% / 93.78% |

- Alpino を加えると、タグ付き単語 F1 が Wikipedia で 0.29〜0.39 ポイント（SE 0.08〜0.09）、新聞で 1.8〜2.0 ポイント
  （SE 0.16〜0.18）上がります。片方のツリーバンクを 2 回使ったときの差は、0.1 ポイント以内でした。
- 新聞での組版の書き換えの効果は、ほとんどが引用符 `,,` によるものです。dev split にはありますが、学習データには
  ありません。ほかの引用符を使う新聞での効果は、この値からは分かりません。
- dev split には、ほかの加える文が対象にする略語や文末がほとんどありません。それらは [Wikipedia の
  段落](#略語と文末)で選びました。

## 実際の文章

設定の選択に使っていないオランダ語版 Wikipedia の段落（120,551 段落）を、同梱のモデルがどう切るかを
示します。箇所は文章そのものからパターンで探したもので、人の目では確かめていません:

| 箇所 | 数 | `dutch.model` | `dutch_pos.model` |
|------|---:|--------------:|------------------:|
| 段落の途中の文末: ピリオドを語から切る | 146,034 | 99.9% | 99.9% |
| 単位の後の文末 `300 m.`: 同上 | 1,022 | 100.0% | 99.9% |
| 2〜3 文字の名前の後の段落の終わり `de Aa.`: 同上 | 579 | 100.0% | 100.0% |
| `Karel V,`: コンマを文字から切る | 271 | 100.0% | 100.0% |
| 名前の前の敬称 `dr. Bos`: 1 語 | 965 | 99.9% | 99.9% |
| 数の前の略語 `blz. 12`: 1 語 | 1,137 | 99.9% | 99.9% |
| `o.a.`、`vgl.`、`enz.` など: 1 語 | 723 | 99.7% | 99.7% |
| イニシャル: 1 語 | 1,436 | 99.7% | 99.7% |
| `'s`、`'t`: 1 語 | 809 | 99.4% | 99.1% |
| `foto's`: 1 語 | 5,792 | 100.0% | 100.0% |
| `Zuid-Holland`、`21-jarige`: 1 語 | 24,912 | 99.5% | 99.6% |
| `9%`、`2,5%`: 1 語 | 1,485 | 99.6% | 99.7% |
| `1.250`、`2,5`: 1 語 | 7,252 | 99.9% | 99.8% |
| `1914-1918`: 1 語 | 7,068 | 99.7% | 99.7% |
| ‘ ’ に入れた語: 引用符を語から切る | 319 | 99.4% | 98.7% |
| `"` `"`、“ ”、„ ” に入れた語: 同上 | 3,109 | 99.9% | 99.9% |
| 語の後の三点: 語から切る | 117 | 97.4% | 97.4% |
| `(her)opening`: 1 語 | 376 | 2.7% | 1.3% |
| `zanger(es)`: 1 語 | 115 | 38.3% | 45.2% |

## 学習済みモデル

どちらのモデルも、UD Dutch-LassySmall の train split と、60 文を除いた UD Dutch-Alpino の train split で学習して
います。[上の文](#略語と文末)を加え（29,006 文）、一部の文をつないで 23,250 行にしています。`litsea
evaluate` で採点し、空白のトークンは採点から除いています。「規則」は、モデルを使わずに、空白と記号の前後で
切ったものです。ただし、語の中のハイフンとアポストロフィ、数の中の記号、数の後のパーセント記号では切りません。「つないだ行」は、1 行に 5 文までを入れたときの
`dutch.model` の単語 F1 です。

| test split | 文 | 規則 | `dutch.model` の単語 F1 | つないだ行 | `dutch_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|------------------------:|-----------:|----------------------------:|----------------:|
| LassySmall（Wikipedia） | 1,761 | 98.63% | 99.95% | 99.93% | 99.93% | 94.05% |
| Alpino（新聞と報告書） | 596 | 98.22% | 99.92% | 99.89% | 99.96% | 93.22% |

`resources/eval/` のファイル（`dutch_lassysmall_test.tsv`）は、LassySmall の test split です。Alpino の test split は、
新聞と報告書が半分ずつで、このリポジトリには置いていません。Lassy Small コーパスの [Wikipedia 以外の
部分](#学習データのライセンス)から来た文だからです。次のコマンドで作り直し、モデルを採点できます:

```sh
alpino=$(bash scripts/corpus/download_udtreebank.sh -l nl-alpino -o /tmp)
litsea corpus convert "${alpino%-train.conllu}-test.conllu" /tmp/dutch_alpino_test.tsv
litsea evaluate models/dutch.model /tmp/dutch_alpino_test.tsv
litsea evaluate models/dutch_pos.model /tmp/dutch_alpino_test.tsv
```

### dutch.model

- **学習コーパス**: UD Dutch-LassySmall と、60 文を除いた UD Dutch-Alpino の train split。書き換える所のある文の
  半分を組版の書き方に変え、略語と文末のための文を加え、一部の文をつないだもの（23,250 行、空白保持
  TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`、平均化パーセプトロンの学習を 10 エポック、特徴量ごとに
  1 つの重みに集約、剪定なし（6,103 特徴量）。[モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: LassySmall の test split で 99.95%（適合率 99.94%、再現率 99.96%）、
  Alpino の test split で 99.92%
- **境界 F1（held-out）**: LassySmall で 99.98%、Alpino で 99.97%
- **ファイルサイズ**: 約 164 KB

### dutch_pos.model

- **アルゴリズム**: 二段構成の分割と品詞推定
- **stage-2 特徴量セット**: `full`。stage 1 は `TW` あり、10 エポック
- **単語 F1（held-out）**: LassySmall の test split で 99.93%、Alpino の test split で 99.96%
- **タグ付き単語 F1（held-out）**: LassySmall で 94.05%、Alpino で 93.22%
- **ファイルサイズ**: 約 4.8 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#dutch_posmodel)を参照

## モデルを作る

次の手順で、ツリーバンクから `dutch.model` と `dutch_pos.model` を作ると、同梱モデルと同じファイルに
なります。コマンドは、上から順に 1 つのシェルに貼り付けてください。前のコマンドで設定した変数を後で使います。
作るファイルはすべて `data/dutch` に入り、git の対象になりません。手順 4 の 2 つの学習は、約 350 MB と約
630 MB のメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件) が必要です。ほかの言語でこの手順を済ませている
なら、飛ばして、クローンしたディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

2 つのツリーバンクを、UD の r2.19 から取得します:

```sh
lassysmall=$(bash scripts/corpus/download_udtreebank.sh -l nl -o data/dutch)
alpino=$(bash scripts/corpus/download_udtreebank.sh -l nl-alpino -o data/dutch)
```

### 3. コーパスを作る

最初のコマンドは、Alpino から [60 文](#学習データのライセンス)を除きます。[`litsea corpus
convert`](../litsea-cli/corpus.md#corpus-convert) は、2 つのツリーバンクを 1 つのコーパスにします。[`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) は、一部の文を組版の書き方に変え、略語と文末のための文を加え、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) は、一部の文を 1 行につなぎます:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# sent_id = WR-/' "$alpino" > data/dutch/alpino.conllu
litsea corpus convert "$lassysmall" data/dutch/alpino.conllu data/dutch/converted.tsv
litsea corpus augment -l dutch data/dutch/converted.tsv data/dutch/augmented.tsv
litsea corpus join data/dutch/augmented.tsv data/dutch/corpus.tsv
```

### 4. モデルを学習する

最初のコマンドが単語分割のモデル、次が品詞も付けるモデルを作ります:

```sh
litsea train -l dutch --epochs 10 --tag-free data/dutch/corpus.tsv data/dutch/dutch.model
litsea train -l dutch --pos --epochs 10 --stage2-features full data/dutch/corpus.tsv data/dutch/dutch_pos.model
```

### 5. テキストを分割する

出力は、[使用例](#使用例)と同じです:

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment data/dutch/dutch.model
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment data/dutch/dutch_pos.model
```

## 学習データのライセンス

UD Dutch-LassySmall と UD Dutch-Alpino は、CC BY-SA 4.0 で公開されています。Alpino の train split のうち、`sent_id` が
`WR-` で始まる 60 文は、学習データに入れていません。Lassy Small コーパスの新聞の文章で、このコーパスは非商用の
条件で配られているためです。LassySmall にあるのは、そのコーパスの Wikipedia の文章だけで、`resources/eval/` の
ファイルも同じです。LassySmall の `LICENSE.txt` のリンクと、Alpino の文章の権利について分かっていないことも含めて、
[ライセンス](../license.md#オランダ語の学習データcc-by-sa-40)を参照してください。

## 使用例

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
# 's   Avonds   las   dr.   Bos   zo'n   boek .   Hij   vond   het   mooi .

echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch_pos.model
# 's/DET  /X Avonds/NOUN  /X las/VERB  /X dr./PROPN  /X Bos/PROPN  /X zo'n/DET  /X boek/NOUN ./PUNCT  /X Hij/PRON  /X vond/VERB  /X het/DET  /X mooi/ADJ ./PUNCT
```
