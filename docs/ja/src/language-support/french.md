# フランス語

Litseaは、Universal Dependencies r2.19 の 3 つのツリーバンクで学習した、
フランス語（français）の単語分割と品詞推定をサポートしています（issue #437）。
言語は `Language::French` で、名前は `french`、ISO 639-1 コードでは `fr` です。

フランス語は語の間に空白を入れて書くため、ほとんどの境界は与えられています。
残りはモデルが判定します: エリジオンした語の後（`l’école`、`qu’il`）、ハイフンで
つないだ代名詞の前（`Est-ce`、`demanda-t-il`）、句読点の前後です。組版した
フランス語は、句読点をノーブレークスペースで区切ります。

| ツリーバンク | テキスト | 学習用の文 | 学習用の語 |
|--------------|----------|-----------:|-----------:|
| UD French-GSD | 書き言葉: ニュース、ブログ、Wikipedia、レビュー | 14,450 | 354,486 |
| UD French-ParisStories | 話し言葉: パリ地域の話者の独話と対話 | 1,387 | 22,229 |
| UD French-Rhapsodie | フランス語の話し言葉 | 1,288 | 19,138 |

UD French-ALTS（`dudit` のような古い綴りの法律文）は使っておらず、UD French-PUD と
UD French-PoitevinDIVITAL には train split がありません。

## 縮約形

UD は縮約形を、それが表す語に分けます: `du` は `de` + `le`、`au` は `à` + `le`、
`des` は `de` + `les`、`aux` は `à` + `les` です。これらの語はトークンの綴りに
ならないため、トークンをこれらの語に切り分けることはできません。
`litsea corpus convert` は、そうしたトークンを分けずに、最初の語のタグを
付けて残します: `du/ADP`。GSD の train split にはこうしたトークンが 9,521 個あり、
どれも最初の語が `ADP` です（`ADP` + `DET` が 9,479 個、`ADP` + `PRON` が 42 個）。
2 つをつないだタグ（`ADP+DET`）は使えません: UPOS のタグは 17 個で、litsea の
モデルはそれだけでタグ付けします。

英語の `don't`（`do` と `n't`）のように、語がトークンの綴りになる複数語トークンは、
これまでどおり語に分けます（[英語](english.md#空白保持学習space-preserving-training)を
参照）。規則はどの言語でも同じです。フランス語より前に同梱したツリーバンクには、
語がトークンの綴りにならない複数語トークンはありませんでした。語との違いが
アクセント記号だけのトークンも分けますが、これがあるのは
[スペイン語](spanish.md#縮約形と動詞に付く代名詞)だけです。ハイフンの後に代名詞が続く
トークンも分けますが、これがあるのは
[ポルトガル語](portuguese.md#縮約形と代名詞)だけです。

## 組版

ツリーバンクは、アポストロフィをすべて U+0027 で、空白をすべて U+0020 で書いて
います。組版したフランス語は、アポストロフィに U+2019 を使い、`:` `;` `!` `?` `%`
の前、ギユメの内側（`« Bonjour »`）、数の桁の区切り（`10 000`）にノーブレーク
スペースを入れます: ワードプロセッサでは U+00A0 で、組版したテキストでは、
`;` `!` `?` `%` の前と数の中に U+202F（幅の狭いノーブレークスペース、narrow
no-break space）を使います。記号の隣に空白をまったく入れないテキストもあります
（`Bonjour!`）。学習用のテキストにはこのどれも現れないため、
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) は学習用の文の半分を
（各文を確率 0.5 で選びます）、等しい確率で選んだ次の 3 つのスタイルのどれかで
書き換えます:

| スタイル | アポストロフィ | `:` の前 | `;` `!` `?` `%` の前 | ギユメの内側 | 数の中 |
|----------|----------------|----------|------------------------|--------------|--------|
| `curly` | U+2019 | U+0020 | U+0020 | U+0020 | U+0020 |
| `nbsp` | U+2019 | U+00A0 | U+00A0 | U+00A0 | U+00A0 |
| `nnbsp` | U+2019 | U+00A0 | U+202F | U+00A0 | U+202F |

4 つ目のスタイル `tight`（`%` の前を除き、記号の隣に空白を入れない）は、採点に
だけ使います（`--typeset 1 --style tight`）。学習データに加えても効果はありませんでした。

## 文字タイプ

フランス語は英語の 7 つのコード（[英語](english.md#文字タイプ)を参照）を使い、
3 つの点を変えています:

| Code | 変更 | 文字 |
|------|------|------|
| **A** / **U** | アクセント付きのラテン文字を文字とし、`char::is_uppercase` で小文字と大文字に分ける | U+00C0--U+024F（`×` と `÷` を除く）、U+1E00--U+1EFF |
| **P** | ギユメを句読点とする | `«`, `»` |
| **W** | 幅の狭いノーブレークスペースを空白とする | U+202F |

英語はこれらをすべて `O` に入れます。分類は `litsea/src/language/latin.rs` にあり、
ほかのラテン文字の言語でも使えます。GSD だけで 10 エポック学習したときの、
dev split での分割の単語 F1 です:

| 文字タイプ | GSD dev | GSD dev、`nnbsp` | GSD dev、`tight` | ParisStories dev |
|------------|--------:|-----------------:|-----------------:|-----------------:|
| 英語のもの | 99.81% | 99.50% | 99.38% | 99.45% |
| アクセント付きの文字だけ | 99.82% | 99.55% | 99.58% | 99.38% |
| 3 つの変更すべて | 99.81% | 99.79% | 99.81% | 99.41% |

アクセント付きの文字だけではほとんど変わりません。組版したテキストでの値を
取り戻すのは、句読点と空白のクラスです。

## 設定の選び方

設定は、3 つのツリーバンクの dev split と、それぞれのスタイルで書き換えた GSD の
dev split で選びました。差には、文に対する対にした差の標準誤差（SE）を付けて
います。test split は、同梱のモデルを採点するために 1 回だけ使いました。

分割。3 つのツリーバンクすべてで文の半分を書き換えたもので学習しています
（単語 F1）:

| テンプレート | エポック | GSD dev | `nnbsp` | `tight` | ParisStories | Rhapsodie | サイズ |
|--------------|---------:|--------:|--------:|--------:|-------------:|----------:|-------:|
| ベーステンプレートのみ | 10 | 99.80% | 99.82% | 99.79% | 99.75% | 99.73% | 89 KB |
| `WC` あり | 10 | 99.79% | 99.82% | 99.77% | 99.76% | 99.78% | 108 KB |
| `TW` あり | 20 | **99.84%** | 99.84% | 99.82% | 99.81% | 99.80% | 246 KB |
| `TW` と `QW` あり | 20 | 99.84% | 99.85% | 99.84% | 99.81% | 99.84% | 390 KB |

`TW` は GSD dev で、ベーステンプレートを 0.04 ポイント（SE 0.02）、`WC` を
0.05 ポイント（SE 0.02）上回りました。その上に `QW` を加えた差は 0.00（SE 0.01）
で、モデルは 58% 大きくなりました。空白の前後の 2 つのすき間をまとめて判定する
（`joint_spaces`）と同じスコアになったため、使っていません。`TW` ありでは、
GSD dev は 5 エポックから 100 エポックまで 99.82%〜99.84% に収まります。

品詞。3 つのツリーバンクすべてで文の半分を書き換えたもので学習しています
（タグ付き単語 F1）:

| stage-2 特徴量 | テンプレート | エポック | GSD dev | `nnbsp` | ParisStories | Rhapsodie | サイズ |
|----------------|--------------|---------:|--------:|--------:|-------------:|----------:|-------:|
| `full` | `TW` | 10 | 95.23% | 95.21% | 95.21% | 95.53% | 4.39 MB |
| `full` | `TW` | 20 | **95.29%** | 95.26% | 95.41% | 95.71% | 4.70 MB |
| `full` | `TW` | 50 | 95.26% | 95.24% | 95.53% | 95.72% | 5.00 MB |
| `full` | ベーステンプレートのみ | 20 | 95.24% | 95.25% | 95.36% | 95.67% | 4.56 MB |
| `balanced` | `TW` | 20 | 94.17% | 94.17% | 92.76% | 93.48% | 4.57 MB |
| `fast` | `TW` | 20 | 94.12% | 94.12% | 92.80% | 93.33% | 4.52 MB |

`full` は GSD dev で `balanced` を 1.12 ポイント上回りました（SE 0.09）。
20 エポックは 10 エポックを、GSD dev で 0.06 ポイント（SE 0.03）、ParisStories で
0.20 ポイント（SE 0.07）上回りました。50 エポックは GSD dev と Rhapsodie では
互角で、ParisStories では 20 エポックを 0.12 ポイント上回りましたが（SE 0.06）、
モデルが 6% 大きくなります。

話し言葉のツリーバンクも学習に加えると、タグ付き単語 F1 は ParisStories dev で
5.42 ポイント（SE 0.25）、Rhapsodie dev で 5.23 ポイント（SE 0.24）上がり、
GSD dev では -0.02 ポイント（SE 0.04）変わりました。

## 学習済みモデル

どちらのモデルも、3 つのツリーバンクの train split で、それぞれの半分を上のように
書き換え（17,125 文）、敬称（`Mme.`）とイニシャルのための文を 580 足し、一部の文を
1 行につないだもの（13,421 行。issue #501。
[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を参照）で学習し、test split に対して、空白トークンを
スコアリングから除外した `litsea evaluate` で採点しています。
「規則」は、モデルを使わずに、空白と、句読点・記号の各文字の前後で分割したもの
です。GSD の 2 行目以降は、同じ test split をそれぞれのスタイルで書き換えたもの
です。

| test split | 文 | 規則 | `french.model` の単語 F1 | `french_pos.model` の単語 F1 | タグ付き単語 F1 |
|------------|---:|-----:|-------------------------:|-----------------------------:|----------------:|
| GSD | 416 | 90.22% | 99.78% | 99.81% | 94.77% |
| GSD、`curly` | 416 | 90.22% | 99.78% | 99.81% | 94.78% |
| GSD、`nbsp` | 416 | 90.22% | 99.77% | 99.81% | 94.77% |
| GSD、`nnbsp` | 416 | 90.22% | 99.78% | 99.81% | 94.77% |
| GSD、`tight` | 416 | 90.22% | 99.75% | 99.79% | 94.71% |
| ParisStories | 697 | 91.58% | 99.61% | 99.66% | 94.98% |
| Rhapsodie | 840 | 88.94% | 99.59% | 99.62% | 94.88% |

コーパスの無作為な選択のシードを変えると（0〜7）、`french.model` の単語 F1 は GSD で
99.74%〜99.79%、ParisStories で 99.61%〜99.74% です。

GSD の test split は `resources/eval/` にあります（`french_gsd_test.tsv`）。

### french.model

- **学習コーパス**: 3 つの train split、半分を書き換え、一部の文を
  つないだもの（敬称のための文を含めて 13,421 行、空白保持 TSV コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`、
  Averaged Perceptron を 20 エポック学習、特徴量ごとに 1 つの重みへ畳み込み、
  剪定なし（9,458 特徴量） -- 詳しい手順は
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: GSD で 99.78%（適合率 99.76%、再現率 99.80%）
- **境界 F1（held-out）**: GSD で 99.89%
- **ファイルサイズ**: 約 255 KB

### french_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW` あり、20 エポック
- **単語 F1（held-out）**: GSD で 99.81%
- **タグ付き単語 F1（held-out）**: GSD で 94.77%
- **ファイルサイズ**: 約 4.8 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#french_posmodel)を参照

## モデルを作る

ツリーバンクから `french.model` と `french_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/french` に入ります。
手順 4 の 2 つの学習は、それぞれ 270 MB と 490 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD French-GSD、UD French-ParisStories、UD French-Rhapsodie のリリース r2.19 を取得します:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l fr -o data/french)
parisstories=$(bash scripts/corpus/download_udtreebank.sh -l fr-parisstories -o data/french)
rhapsodie=$(bash scripts/corpus/download_udtreebank.sh -l fr-rhapsodie -o data/french)
```

### 3. コーパスを作る

コーパスは 3 つのツリーバンクの train 分割です。
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が文の半分を組版のスタイルに書き換え（[組版](#組版)を参照）、
敬称とイニシャルのための文を足し、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます:

```sh
litsea corpus convert "$gsd" "$parisstories" "$rhapsodie" data/french/converted.tsv
litsea corpus augment -l french data/french/converted.tsv data/french/augmented.tsv
litsea corpus join data/french/augmented.tsv data/french/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l french --epochs 20 --tag-free data/french/corpus.tsv data/french/french.model
litsea train -l french --pos --epochs 20 --stage2-features full data/french/corpus.tsv data/french/french_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "L’école est fermée aujourd’hui, mais le marché du samedi reste ouvert." | litsea segment data/french/french.model
echo "Je suis allé au marché avec des amis." | litsea segment data/french/french_pos.model
```

## 学習データのライセンス

3 つのツリーバンクは CC BY-SA 4.0 でライセンスされています。UD French-GSD の
README は、UD Japanese-GSD や UD Korean-GSD の README と同じく、Google が
ライセンスするのは注釈だけで、元の文については所有権も著作権も主張しないと
述べています（[ライセンス](../license.md)を参照）。

## 使用例

```sh
echo "L’école est fermée aujourd’hui, mais le marché du samedi reste ouvert." | litsea segment ./models/french.model
# L’ école   est   fermée   aujourd’hui ,   mais   le   marché   du   samedi   reste   ouvert .

echo "Je suis allé au marché avec des amis." | litsea segment ./models/french_pos.model
# Je/PRON  /X suis/AUX  /X allé/VERB  /X au/ADP  /X marché/NOUN  /X avec/ADP  /X des/DET  /X amis/NOUN ./PUNCT
```
