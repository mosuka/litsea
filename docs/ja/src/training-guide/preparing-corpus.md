# コーパスの準備

良質な学習コーパスは、モデルの精度にとって不可欠です。このガイドでは、[Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks を使用したコーパスの準備方法を説明します。

## データソース: UD Treebanks

Litsea は単語分割と品詞推定の両方のデータソースとして UD Treebanks を使用します。UD Treebanks は、多くの言語に対して CoNLL-U 形式の高品質な手動アノテーション済みデータを提供しています。

### 利用可能な Treebanks

| 言語 | ツリーバンク | リポジトリ |
|----------|----------|------------|
| 日本語 | UD Japanese-GSD | `UD_Japanese-GSD` |
| 中国語（繁体字） | UD Chinese-GSD | `UD_Chinese-GSD` |
| 中国語（簡体字） | UD Chinese-GSDSimp（GSD の文を簡体字にしたもの） | `UD_Chinese-GSDSimp` |
| 韓国語 | UD Korean-GSD | `UD_Korean-GSD` |
| 英語 | UD English-EWT | `UD_English-EWT` |
| タイ語 | UD Thai-TUD | `UD_Thai-TUD` |
| 古典中国語 | UD Classical_Chinese-Kyoto | `UD_Classical_Chinese-Kyoto` |
| ベトナム語 | UD Vietnamese-VTB | `UD_Vietnamese-VTB` |
| 広東語 | UD Cantonese-HK（test 分割だけ） | `UD_Cantonese-HK` |
| フランス語 | UD French-GSD、UD French-ParisStories、UD French-Rhapsodie | `UD_French-GSD`, `UD_French-ParisStories`, `UD_French-Rhapsodie` |
| スペイン語 | UD Spanish-AnCora、UD Spanish-GSD | `UD_Spanish-AnCora`, `UD_Spanish-GSD` |
| ポルトガル語 | UD Portuguese-Bosque、-Porttinari、-PetroGold、-PortJur、-DANTEStocks、-Alienista | `UD_Portuguese-Bosque`, `UD_Portuguese-Porttinari`, `UD_Portuguese-PetroGold`, `UD_Portuguese-PortJur`, `UD_Portuguese-DANTEStocks`, `UD_Portuguese-Alienista` |

ラオ語には、このような UD ツリーバンクがありません。ラオ語のモデルは代わりに
HVULao_NLP で学習しています（[UD ツリーバンクではないデータセット](#ud-ツリーバンクではないデータセット)を参照）。
古典チベット語にもなく、Tibetan in Digital Communication というプロジェクトの
コーパスで学習しています（同じ節を参照）。

### ステップ 1: UD Treebank のダウンロード

`scripts/download_udtreebank.sh` を使用して UD Treebank をダウンロードします。スクリプトは学習用 CoNLL-U ファイルのパスを標準出力に出力します（test 分割しかない `yue` では、test のファイルのパス）:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
```

対応言語: `ja`（日本語、デフォルト）、`ko`（韓国語）、`zh`（中国語、UD Chinese-GSD）、`zh-hans`（中国語、UD Chinese-GSDSimp）、`en`（英語）、`th`（タイ語、UD Thai-TUD）、`lzh`（古典中国語、UD Classical_Chinese-Kyoto）、`vi`（ベトナム語、UD Vietnamese-VTB）、`yue`（広東語、UD Cantonese-HK）、`fr`（フランス語、UD French-GSD）、`fr-parisstories`（フランス語、UD French-ParisStories）、`fr-rhapsodie`（フランス語、UD French-Rhapsodie）、`es`（スペイン語、UD Spanish-AnCora）、`es-gsd`（スペイン語、UD Spanish-GSD）、`pt`（ポルトガル語、UD Portuguese-Porttinari）、`pt-bosque`（ポルトガル語、UD Portuguese-Bosque）、`pt-petrogold`（ポルトガル語、UD Portuguese-PetroGold）、`pt-portjur`（ポルトガル語、UD Portuguese-PortJur）、`pt-dantestocks`（ポルトガル語、UD Portuguese-DANTEStocks）、`pt-alienista`（ポルトガル語、UD Portuguese-Alienista）。`-l` を指定しない場合、環境変数 `LANG_CODE` が設定されていれば、その値がデフォルトの `ja` に代わります。`-o` で出力ディレクトリを指定できます（デフォルト: カレントディレクトリ）。

スクリプトは、ツリーバンクの UD リリース r2.19 を clone します。同梱の品詞のモデル（`models/*_pos.model`）、`models/chinese.model`、`models/thai.model`、`models/classical_chinese.model`、`models/vietnamese.model`、`models/cantonese.model`、`models/french.model`、`models/spanish.model`、`models/portuguese.model`、`resources/eval/` の gold ファイルを作ったリリースです。ツリーバンクのデフォルトブランチはリリースのたびに進み、リリースどうしでも中身が違います。たとえば r2.18 では Korean-GSD の test split で 3 語の品詞が違っていて、そこから作った韓国語の品詞の gold は `resources/eval/` と一致しません。別のリリースのタグを clone するには、`-r r2.18` のように `-r` を指定します。出力ディレクトリにツリーバンクのディレクトリがすでにある場合、スクリプトはそれがそのリリースの checkout のときだけ使い回します。そうでなければ、ディレクトリに手を加えずにエラーで止まります。そのリリースをダウンロードするには、ディレクトリを削除するか、別の `-o` を指定してください。

## 単語分割用コーパス

単語分割（AdaBoost）用のコーパスは以下の条件を満たすプレーンテキストファイルである必要があります:

- **1行1文**（複数の文があってもよい: [1 行に複数の文](#1-行に複数の文)を参照）
- **単語をスペースで区切る**

```text
太郎 は 走っ た 。
Litsea は コンパクト な 単語 分割 ソフトウェア です 。
```

ファイル先頭のバイトオーダーマーク（BOM。エディタで「UTF-8 (BOM 付き)」として保存すると付く）は無視します。この形式だけでなく、以下の TSV 形式や品詞付きの形式でも同じです（issue #281）。

### CoNLL-U から単語分割用コーパスに変換

`scripts/corpus_udtreebank.sh` を使用して、CoNLL-U ファイルからスペース区切りの単語を抽出します:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt
```

これにより、CoNLL-U データがスペース区切りの単語（1行1文）に変換されます。

### 空白保持 TSV コーパス

上記のスペース区切り形式では、元の文の空白情報は失われます（学習時には単語が空白なしで連結されます）。韓国語、英語、フランス語、スペイン語、ポルトガル語ではこれにより最も強力な境界シグナル（韓国語の語節間の空白、ほかの 4 言語の単語間の空白）が失われ、タイ語では句と句の間の空白（UD Thai-TUD の train split の語境界の 11.3%）が失われ、ベトナム語では語と語の間だけでなく語の中にもある音節間の空白が失われてしまう（スペース区切り形式では `sinh viên` が 2 語に分かれてしまいます）ため、テキストに空白がある言語（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）では、代わりに `-s` フラグを使用します。このフラグは、（ツリーバンクの `SpaceAfter` アノテーションから復元した）元の各空白を独立したトークンとして保持する **タブ区切りコーパス** を出力します:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ko -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" ko_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l en -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" en_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l th -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" th_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l vi -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" vi_corpus.tsv
```

英語に特有の点として、`-s` は複合語トークン（`don't` のような短縮形。CoNLL-U では 2 つの単語行にまたがる範囲行として表現されます）も処理します: 範囲に属する単語同士は間に空白トークンを挟まずに連結され、範囲自体の `SpaceAfter` アノテーションは最後の構成単語の後に適用されます。詳細は[英語](../language-support/english.md#空白保持学習space-preserving-training)を参照してください。語を連結しても綴りにならない複数語トークン（フランス語の `du`（`de` + `le`）など）は、分けずに 1 トークンとして残し、`-p` では最初の語のタグを付けます（issue #437。[フランス語](../language-support/french.md#縮約形)を参照）。これは `-s` なしでも同じです。

TSV コーパスからの特徴量抽出には `litsea extract --format tsv` を使用します。`-s` は `-p` と併用でき、`単語/品詞` トークンの空白保持 TSV を出力します -- これがスペース区切りの言語における二段構成 POS の学習コーパスであり（issue #198）、`litsea extract --pos --format tsv` で読み込みます。

### 句読点を語に付ける

UD Vietnamese-VTB のテキストはトークン化されていて、すべての句読点の両側に空白があります（`... 40 gia đình .`）。一方、実際の文章では句読点を隣の語に付けて書きます（`gia đình.`）。`scripts/attach_punctuation.py` は、空白保持 TSV コーパスを実際の文章の書き方に書き換えます: `,` `.` `:` `;` `?` `!` `...` `)` の前と `(` の後の空白トークンを取り除き、ストレートの二重引用符は、1 行の中で開きと閉じが交互に現れるものとして、内側の空白を取り除きます（引用符の数が奇数の行は、引用符をそのまま残します）。`--fraction` は各行をその確率で書き換え（乱数生成器のシードは `--seed` で指定します）、ほかの行は変えずに写します。`--pos` を付けると `word/POS` トークン（`-p -s` の出力）を読みます。ベトナム語のモデルは、VTB の行の 4 分の 1 を書き換えたコーパスで学習しています（issue #333。[ベトナム語](../language-support/vietnamese.md#句読点)を参照）:

```sh
scripts/attach_punctuation.py --fraction 0.25 --seed 1 vi_corpus.tsv vi_corpus_attached.tsv
```

### 組版のアポストロフィと空白（フランス語）

UD のフランス語のツリーバンクは、アポストロフィをすべて U+0027 で、空白をすべて U+0020 で書いています。一方、組版したフランス語は、アポストロフィに U+2019 を使い、`:` `;` `!` `?` `%` の前、ギユメの内側、数の中にノーブレークスペース（U+00A0 か U+202F）を入れます。`scripts/typeset_french.py` は、空白保持 TSV コーパスをそれらのスタイルで書き換えます: `--style` はすべての行を 1 つのスタイルで書き換え、`--fraction` は各行をその確率で、等しい確率で選んだ `curly`、`nbsp`、`nnbsp` のどれかのスタイルで書き換えます（乱数生成器のシードは `--seed` で指定します）。`--pos` を付けると `word/POS` トークン（`-p -s` の出力）を読みます。フランス語のモデルは、GSD、ParisStories、Rhapsodie の行の半分を書き換えたもので学習しています（issue #437。[フランス語](../language-support/french.md#組版)を参照）:

```sh
fr=$(bash scripts/download_udtreebank.sh -l fr -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$fr" fr_corpus.tsv
scripts/typeset_french.py --fraction 0.5 --seed 1 fr_corpus.tsv fr_corpus_typeset.tsv
```

3 つのツリーバンクすべてのコマンドは[事前学習済みモデル](../pre-trained-models.md#学習手順)にあります。

### 組版の引用符とダッシュ（スペイン語）

`scripts/typeset_spanish.py` は、スペイン語で同じことをします。スペイン語のツリーバンクには、組版したテキストの記号がほとんど、またはまったくないためです: `"` をギユメか曲がった引用符で、空白の隣にあるハイフンをエムダッシュで、`...` を `…` で書き、`%` の前と数の桁の区切りに空白を入れます。スタイルは `curly`、`angle`、`thin` で、オプションは `typeset_french.py` と同じです。スペイン語のモデルは、AnCora と GSD の行の半分を書き換えたもので学習しています（issue #474。[スペイン語](../language-support/spanish.md#組版)を参照）:

```sh
es=$(bash scripts/download_udtreebank.sh -l es -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$es" es_corpus.tsv
scripts/typeset_spanish.py --fraction 0.5 --seed 1 es_corpus.tsv es_corpus_typeset.tsv
```

### 1 行に複数の文

ツリーバンクのコーパスは 1 行 1 文なので、文末のピリオドはほとんどが行の終わりに
あり、空白の前のピリオドはほとんどが略語のもの（`Mrs.`）です。そのまま学習した
モデルは、行の途中にある文末のピリオドを前の語に付けたままにします
（`I went home. She stayed.` の `home.`）。`scripts/join_sentences.py` は、前の行が
文末の記号（`.` `?` `!` `…` とその全角の形。後ろに閉じ引用符や閉じ括弧があっても
よい）で終わるとき、空白トークンを挟んで文を前の行につなぎます。`--fraction` は
各文をつなぐ確率で、乱数生成器のシードは `--seed` で指定します。`--pos` は
`word/POS` トークン（`-p -s` の出力）を読み、`--max-sentences` は 1 行の文の数を
制限します。上のスクリプトとツリーバンクの連結の後、最後に実行してください。

こうして学習したモデルは、略語だと分かる例がコーパスにない限り、空白の前の
ピリオドを文末とみなします。ところが、ツリーバンクにはよく使う敬称もほとんど
出てきません。名前の前にある敬称は、UD English-EWT では `Mr.` が 46 回、`Mrs.` が
1 回で、`Prof.` は 1 回もありません。

`scripts/add_abbreviations.py` は、文をつなぐ前に実行し、表にある略語ごとに文を
足します。表にあるのは、英語、フランス語、スペイン語、ポルトガル語、
ベトナム語の敬称、英語、フランス語、ポルトガル語のイニシャル（`J.`）、英語の `a.m.` と `p.m.` です。足す文のうち 10 文
（`--copies`）は、よく出てくる敬称のある文を写し、敬称と後ろの名前を置き換えたもの
で、半分は敬称から始まります。さらに同じ数だけ、略語に似た語で終わる文を足します。
`Prof.` なら `of` や `proof`、`TS.` なら `TV` です。モデルに見えるのはピリオドの前の
3 文字だけなので、敬称の文だけを足すと、`made of. She` のピリオドまで前の語に付いた
ままになりました。学習はコーパスを順に読んで重みを平均するため、末尾にまとめて
置いた文はほとんど効きません。そのため、足す文はコーパス全体に散らします。

韓国語、英語、ベトナム語、フランス語、スペイン語のモデルは、こうしてつないだ
コーパスで学習しています（issue #501）。韓国語以外は敬称も足しています:

```sh
scripts/add_abbreviations.py -l english --seed 1 en_corpus.tsv en_corpus_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 en_corpus_abbr.tsv en_corpus_joined.tsv
```

後から加えたポルトガル語のモデル（issue #465）も、こうしたコーパスで学習しています。
下の数字には含まれていません
（[ポルトガル語](../language-support/portuguese.md#略語)を参照）。

次の表は、2 つのスクリプトを使わない場合と使った場合（韓国語は文をつなぐだけ）の、
分割モデルの test 分割での単語 F1 です。「つないだ行」は、同じ test 分割を 1 行に
最大 5 文までつないだもの（`--fraction 1 --max-sentences 5`）です。最後の 2 列は、
そこで空白の前にある文末のピリオドのうち、前の語から切れたものの数です:

| test 分割 | 1 行 1 文: 使わない | 使う | つないだ行: 使わない | 使う | 切れたピリオド: 使わない | 使う |
|-----------|------:|------:|------:|------:|------:|------:|
| 英語、EWT | 98.59% | 98.55% | 94.54% | 98.51% | 965 個のうち 303 | 958 |
| 韓国語、GSD | 99.91% | 99.88% | 99.82% | 99.88% | 620 個のうち 615 | 620 |
| ベトナム語、VTB（つないだ行では句読点を語に付ける） | 91.07% | 90.88% | 90.42% | 90.83% | 563 個のうち 513 | 561 |
| フランス語、GSD | 99.77% | 99.77% | 97.79% | 99.76% | 285 個のうち 157 | 285 |
| スペイン語、GSD | 99.81% | 99.81% | 99.03% | 99.80% | 320 個のうち 259 | 319 |

1 行 1 文では、10 本のモデルの点のうち 5 つが、標準誤差（SE）を超えて下がりました。
単語 F1 で、`korean.model`（0.03 ポイント、SE 0.03）、`korean_pos.model`（0.04、
SE 0.03）、ParisStories での `french_pos.model`（0.06、SE 0.05）、UD Spanish-PUD での
`spanish.model`（0.09、SE 0.03）、`vietnamese_pos.model`（0.39、SE 0.26）です。
タグ付き単語 F1 で標準誤差を超えて下がったものはありません。

つなぐ確率は、敬称を足す前に dev 分割で選びました。英語では、10% から 90% までの点の
差は標準誤差の 2 倍ほどに収まりました（1 行 1 文で 98.65%〜98.79%）。比べた 3 つの
言語（英語、フランス語、スペイン語）のすべてでピリオドの 99% 以上を切る確率のうち、
コーパスを変える量が最も少ないのが 25% でした。モデルが読む特徴量の種類は変わらず、
ベンチマークのコーパスを分割する命令数の増加は最大で 1.0% です。

敬称を足さないと、`Prof.`、`Capt.`、`Sra.`、`Mme.` は名前の前でピリオドが切れました。
足した後も、次の 2 つの制限が残ります:

- 表になく、学習コーパスで大文字の語の前にほとんど出てこない略語は、そこで
  ピリオドが切れることがあります。英語の `Inc.`（`Google Inc. CEO`）、`Blvd.`、
  `Wed.`、ベトナム語のイニシャル（`N. V. Linh`）、スペイン語の `a. C.` と `Srta.`、
  ポルトガル語の `Srta.`、`dra.`、`Ltda.` がその例です。`Srta.` は、最後の 3 文字が
  `puerta.` や `aberta.` と同じなので、表に入れていません。スペイン語のモデルの学習に使っていないツリーバンクの PUD は `a. C.` と
  空白を入れて書くため、点が下がりました。そうした略語を登録したユーザー辞書
  （[`--user-words`](../litsea-cli/segment.md#ユーザー辞書--user-words)）を使えば、
  1 語のまま残ります。
- 文末のピリオドが、語に付いたまま残ることがあります。イニシャルに見える大文字 1 字の
  後（`vitamin C. It helped.`、`So did I. They left.`）と、敬称と同じ終わり方をする、
  あまり出てこない語の後（`Capt.` に似た `Hard to adapt. She left.`）です。

文末の記号の後に空白を置かない言語では不要です。日本語、中国語、タイ語、古典中国語の
分割モデルでは、dev 分割の文をつないでも、単語 F1 の変化は最大で 0.13 ポイントでした。

### 1行1段落

`-j` フラグを付けると、1行1文ではなく1行1段落で出力します: 段落の文をつなぎ、段落は CoNLL-U ファイルの `# newpar` か `# newdoc` コメントで始まります。文と文はスペースでつなぐため、単語は区切られたままです。`-s` と併用すると、空白トークンは元のテキストに空白があった箇所にだけ出力されます。`-j` は `-p` とも `-s` とも併用できます。

このフラグは、文がモデルの実際の入力よりずっと短いツリーバンクのためのものです。UD Classical_Chinese-Kyoto の文は平均 5.21 文字、段落は平均 96.70 文字（train split）なので、同梱の古典中国語のモデルは、文の後に段落をつないだコーパスで学習しています（issue #334。[古典中国語](../language-support/classical-chinese.md#文と段落)を参照）:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l lzh -o /tmp)
bash scripts/corpus_udtreebank.sh "$conllu_file" lzh_sentences.txt
bash scripts/corpus_udtreebank.sh -j "$conllu_file" lzh_paragraphs.txt
cat lzh_sentences.txt lzh_paragraphs.txt > lzh_corpus.txt
```

### test 分割しかないツリーバンク

UD Cantonese-HK には test 分割しかない（1,004 文、13,918 語）ため、
`download_udtreebank.sh -l yue` は test のファイルのパスを出力します。同梱の
広東語のモデルは、このツリーバンク全体を 5 回繰り返した後に UD Chinese-GSD の
train 分割を続けたもので学習しています。GSD を加えると、学習から除いた文書での
単語 F1 は 5.11 ポイント上がりました（issue #382。[広東語](../language-support/cantonese.md#学習データ)を参照）:

```sh
hk=$(bash scripts/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/download_udtreebank.sh -l zh -o /tmp)
bash scripts/corpus_udtreebank.sh "$hk" hk.txt
bash scripts/corpus_udtreebank.sh "$gsd" gsd.txt
cat hk.txt hk.txt hk.txt hk.txt hk.txt gsd.txt > yue_corpus.txt
```

### UD ツリーバンクではないデータセット

ラオ語のモデルは [HVULao_NLP](https://github.com/HaHVU/HVULao_NLP)（issue #388）で
学習しています。このデータセットは、10,000 文の学習用の分割と 1,000 文の test 分割を
持ち、それぞれを生の文、分割した文、タグ付きの文として別々のファイルで、独自の
28 個のタグとともに提供しています。`scripts/download_hvulao.sh` は同梱のモデルを
作った commit を取得し、`scripts/corpus_hvulao.py` は空白保持 TSV コーパスを
書き出します（`--pos` を付けると、タグを UPOS に対応付けた `word/POS` の形）:

```sh
hvu=$(bash scripts/download_hvulao.sh -o /tmp)
scripts/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
scripts/corpus_hvulao.py --split test "$hvu" lao_test.tsv
```

スクリプトは、分割した各文をその生の文と組にし、生のテキストの空白を写します。
生の文が見つからない文（学習用の分割で 27 文）は除き、書き出した文の数を標準
エラー出力に報告します。[ラオ語](../language-support/lao.md#学習コーパス)を参照
してください。

古典チベット語のモデルは
[classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus)
（issue #416）で学習しています。UPOS タグの付いた 4 つのテキストを CoNLL-U で
収めたものです。CoNLL-U のファイルにはテキストの空白が欠けているため、
`scripts/corpus_tibetan.py` が、同じリポジトリの生のテキストから空白を写します。
`scripts/download_tibetan.sh` は、同梱のモデルを作った commit を取得します:

```sh
tib=$(bash scripts/download_tibetan.sh -o /tmp)
scripts/corpus_tibetan.py "$tib" tibetan_corpus.tsv
scripts/corpus_tibetan.py --pos "$tib" tibetan_corpus_pos.tsv
```

コーパスは各テキストを 2 回含みます: shad の後の空白で切ったものと、ページ全体
です。`--part head` と `--part tail` は各テキストの最初の 5 分の 4 と最後の 5 分の 1 の
ページを、`--lines units` と `--lines pages` は 2 つの形の片方を、`--text` は 1 つの
テキストだけを書き出します。
[古典チベット語](../language-support/classical-tibetan.md#学習コーパス)を参照して
ください。

## 品詞推定用コーパス

品詞推定を行う場合、各単語に品詞タグを付与した形式のコーパスを使用します。品詞タグは二段構成モデルが付けます。stage 1 は二値の境界分類器で、各文字位置に `B`（ここで単語が始まる）か `O`（単語の続き）を付けます。stage 2 は、分割された各単語に 17 個の UPOS タグのどれかを付けます。文字ごとに 18 個の `B-<UPOS>` / `O` ラベルのどれかを予測していた以前の joint モデルは削除されました。そのモデルファイルを品詞モデルとして読み込むと、`litsea train --pos` で学習し直すよう求めるエラーになります。

### 品詞付きコーパスの形式

1行1文で、各単語を `単語/品詞` の形式でスペース区切りに記述します:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
Litsea/PROPN は/ADP 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

品詞タグは [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) タグセットに準拠し、17カテゴリで構成されます: ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X。

### CoNLL-U から品詞付きコーパスに変換

`scripts/corpus_udtreebank.sh` に `-p` オプションを指定して、CoNLL-U ファイルを `単語/品詞` 形式に変換します:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt
```

複合語トークンや空ノードは変換時に自動的に処理されます。

## コーパスの自動作成

Litsea には、UD Treebank のダウンロードと変換を自動化するヘルパースクリプトが `scripts/` ディレクトリに用意されています:

- **`scripts/download_udtreebank.sh`** -- UD Treebank のリリース（`-r` で指定しなければ r2.19）をダウンロードし、学習用 CoNLL-U ファイルのパスを出力します
- **`scripts/corpus_udtreebank.sh`** -- CoNLL-U ファイルを Litsea のコーパス形式に変換します

```sh
# UD Treebank をダウンロードして CoNLL-U ファイルのパスを取得
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)

# 単語分割用コーパスを生成
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt

# 品詞付きコーパスを生成
bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt
```

`download_udtreebank.sh` に指定できる言語コードは、[ステップ 1](#ステップ-1-ud-treebank-のダウンロード)にあります。同梱の中国語のモデルは、`zh` のコーパスの後に `zh-hans` のコーパスをつないで、広東語のモデルは `yue` のコーパスを 5 回繰り返した後に `zh` のコーパスをつないで学習しています（[学習手順](../pre-trained-models.md#学習手順)を参照）。

## Wikipedia ダンプからのコーパス作成

大規模な学習データが必要な場合、Wikipedia の全文ダンプから `scripts/corpus_wikidump.sh` を使ってコーパスを作成できます。このスクリプトは [wicket](https://github.com/mosuka/wicket) でプレーンテキストを抽出し、文章のみをフィルタリングした後、[lindera](https://github.com/lindera/lindera) でトークナイズします。

### 使い方

ダンプは `scripts/download_wikidump.sh` でダウンロードできます（`-l lang`: `ja`、`ko`、`zh`。デフォルトは `ja` で、`LANG_CODE` が設定されていればその値。`-o output_dir`: デフォルトはカレントディレクトリ）。このスクリプトは `dumps.wikimedia.org` から `<lang>wiki-latest-pages-articles.xml.bz2` を保存し、そのファイルが既にあればダウンロードを省略して、ファイルのパスを出力します:

```sh
dump_file=$(bash scripts/download_wikidump.sh -l ja -o /tmp)
bash scripts/corpus_wikidump.sh "$dump_file" corpus_ja.txt
```

手元にあるダンプファイルを渡すこともできます:

```sh
# 日本語（デフォルト）
bash scripts/corpus_wikidump.sh jawiki-latest-pages-articles.xml.bz2 corpus_ja.txt

# 韓国語
bash scripts/corpus_wikidump.sh -l ko kowiki-latest-pages-articles.xml.bz2 corpus_ko.txt

# 中国語
bash scripts/corpus_wikidump.sh -l zh zhwiki-latest-pages-articles.xml.bz2 corpus_zh.txt
```

### オプション

| オプション | 説明 | デフォルト |
|--------|-------------|---------|
| `-l lang` | 言語コード: `ja`, `ko`, `zh` | `ja` |
| `-n max_lines` | 処理する最大文数（0 = 無制限） | `100000` |

このスクリプトには、`wicket`、`shuf`、bash 4 以降と、言語の辞書（下の表）を埋め込んだ `lindera` が `PATH` 上に必要です。`cargo install lindera-cli` だけでは辞書が埋め込まれないため、`ja` なら `--features embed-unidic`、`ko` なら `embed-ko-dic`、`zh` なら `embed-cc-cedict` を付けてインストールしてください。wicket の出力ファイルは、フィルタと `-n` の上限を適用する前にランダムな順序（`shuf`）で連結されます。そのため上限を付けたコーパスはダンプからのランダムな抽出になり、実行のたびに変わります。

### 文章フィルタリング

スクリプトは以下の2つのフィルタを適用し、整形された文章のみを抽出します:

1. **文末記号** -- 行が `。`、`.`、`!`、`?` で終わる必要があります。これにより、セクション見出し（例: 「参考文献」）、箇条書き項目、メタデータが除外されます。
2. **最小文字数** -- 行は20文字以上である必要があります。長さは `awk` の `length` で測ります: マルチバイト対応の awk（UTF-8 ロケールの gawk など）では文字数ですが、マルチバイトに対応していない awk ではバイト数になり、20 バイトは CJK の文字でおよそ 7 文字です。これにより、短い断片や孤立したラベルが除外されます。

### トークナイザー辞書

| 言語 | 辞書 | トークンフィルタ |
|----------|------------|-------------|
| 日本語 (`ja`) | `embedded://unidic` | `japanese_compound_word`（数詞複合語） |
| 韓国語 (`ko`) | `embedded://ko-dic` | なし |
| 中国語 (`zh`) | `embedded://cc-cedict` | なし |

## コーパスサイズのガイドライン

推奨されるコーパスサイズは用途によって異なります:

| サイズ（文数） | 用途 |
|------------------------|----------|
| ~10,000 | プロトタイピングや動作確認の最小限 |
| 50,000 -- 100,000 | モデル学習の実用的な範囲 |
| 100,000 -- 500,000 | 高品質でロバストなモデル |
| 無制限 | 最大精度を目指す場合は全量使用 |

`corpus_wikidump.sh` のデフォルト `max_lines=100000` は、実用〜高品質の範囲を想定しています。

## コーパスの品質に関するヒント

- **多様性** -- さまざまな分野のテキストを含める（ニュース、文学、ウェブなど）
- **データ量** -- 推奨サイズは[コーパスサイズのガイドライン](#コーパスサイズのガイドライン)を参照
- **一貫性** -- コーパス全体で一貫したトークン化を確保する
- **重複排除** -- 偏りを避けるために重複文を除去する
- **クリーニング** -- HTML タグ、特殊なフォーマット、非テキストコンテンツを除去する
