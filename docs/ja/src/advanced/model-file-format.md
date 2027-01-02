# モデルファイル形式

Litsea のモデルは、1 つの UTF-8 のテキストファイルです。モデルが言語名と種類を持つので、使うときにほかの情報は要りません。

## 形式の仕様

ヘッダーの後にセクションが続きます。各セクションは、名前だけの行で始まります。`\t` はタブです:

```text
litsea-model v1
language\tjapanese
kind\tpos
dominance\t0.99
tags\tADJ ADP ADV ...
[boundary]
<feature>\t<weight>
...
<bias>
[lexicon]
<word>\t<TAG>:<count>[,<TAG>:<count>...]
...
[tagger]
<feature>\t<TAG>\t<weight>
...
[end]
```

| 部分 | 意味 |
|------|---------|
| `litsea-model v1` | このファイルがモデルで、形式のバージョンが 1 であること |
| `language` | [言語](../language-support/overview.md#サポート言語)の名前 |
| `kind` | `segmentation`（分割モデル）か、UPOS タグも付ける `pos`（品詞モデル） |
| `dominance` | 最も多いタグが出現のこの割合以上を占める語には、分類器を使わずにそのタグを付ける。範囲は `(0.5, 1.0]` |
| `tags` | 語彙表に無い語に付けられるタグ。空白で区切る |
| `[boundary]` | [特徴量](../algorithm/feature-extraction.md)ごとの重みと、最後の行にバイアス |
| `[words]` | [`KW` 特徴量](../algorithm/feature-extraction.md#言語固有の特徴量)を使う言語（ヘブライ語、トルコ語、アラビア語）の分割モデルにある、知っている語。1 行に 1 語 |
| `[lexicon]` | 学習コーパスの語と、それぞれのタグが付いた回数。多いタグから並ぶ |
| `[tagger]` | 語彙表だけでは決まらない語のタグを決める重み |
| `[end]` | どのモデルにもある最後の行。これが無いファイルは、途中で切れている |

`dominance`、`tags`、`[lexicon]`、`[tagger]` は `pos` のモデルだけにあります。順番は上のとおりで、どれも省略できません。

言語が `KW` 特徴量を使うとき、`segmentation` のモデルには `[words]` があります。`[boundary]` の後のセクションは、これだけです:

```text
...
<bias>
[words]
<word>
...
[end]
```

そうした言語の `pos` のモデルは、代わりに `[lexicon]` の語を使います。

- セクションの中の行は、特徴量か語のバイト順に並び、同じものは 2 度出ません
- 重みがゼロの行は書きません
- 語には、タブと改行を除くどの文字も使えます。テキストに空白がある言語のモデルでは、空白も 1 つの語です

## 例

`japanese_pos.model` の先頭と、`[lexicon]` の行の前後です:

```text
litsea-model v1
language	japanese
kind	pos
dominance	0.99
tags	ADJ ADP ADV AUX CCONJ DET INTJ NOUN NUM PART PRON PROPN PUNCT SCONJ SYM VERB
[boundary]
BC1:AA	8.174654435398052
```

```text
WC4:～P	-5.665660268457828
-0.000000000003680167282027469
[lexicon]
!	PUNCT:125
%	NOUN:80
```

## 採点

次の値がゼロ以上なら、その位置で語が始まります:

```text
bias + sum(weights of the features of the position)
```

モデルにはほかのパラメータが無く、ファイルの中身がすべてです。Segmenter は、特徴量を文字列のまま引くのではなく、モデルを読み込むときに数値の表へ変換します（[予測パイプライン](../algorithm/prediction-pipeline.md#コンパイル済みスコアリングテーブル)を参照）。

## 読み込みを拒むファイル

完全なモデルでないファイルは、行番号付きのエラーになります。質の悪い分割をするモデルとして読み込まれることはありません:

- 途中で切れたファイル。どこで切れていても、`[end]` が無いことで分かります
- 上の形に合わない行、有限でない重み、UPOS に無いタグ
- 2 度出る、または順番の違う特徴量や語
- **その言語が使わない特徴量**。[特徴量](../language-support/overview.md#言語間の違い)は言語ごとに違います。この版の Litsea が知らない特徴量は、新しい版のものです。それを無視すると分割の質が下がるので、モデルごと拒みます。このため、言語に特徴量を足しても、形式のバージョンは変わりません
- 形式のバージョンが違うモデル

## ファイルサイズ

モデルファイルのサイズは、モデルの種類と言語によって大きく異なります:

| モデル | サイズ | コーパス |
|-------|------|----------|
| japanese.model | 約 1.2 MB | UD Japanese-GSD |
| chinese.model | 約 1.7 MB | UD Chinese-GSD + Chinese-GSDSimp |
| korean.model | 約 86 KB | UD Korean-GSD |
| english.model | 約 196 KB | UD English-EWT |
| thai.model | 約 581 KB | UD Thai-TUD |
| classical_chinese.model | 約 564 KB | UD Classical_Chinese-Kyoto |
| vietnamese.model | 約 731 KB | UD Vietnamese-VTB |
| cantonese.model | 約 3.7 MB | UD Cantonese-HK + Chinese-GSD |
| lao.model | 約 2.9 MB | HVULao_NLP |
| french.model | 約 255 KB | UD French-GSD + French-ParisStories + French-Rhapsodie |
| classical_tibetan.model | 約 3.7 MB | Tibetan in Digital Communication |
| spanish.model | 約 212 KB | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model | 約 403 KB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista |
| russian.model | 約 675 KB | UD Russian-GSD + Russian-Taiga（詩を除く） |
| german.model | 約 201 KB | UD German-GSD（新聞を除く） |
| persian.model | 約 390 KB | UD Persian-PerDT |
| indonesian.model | 約 279 KB | UD Indonesian-GSD + Indonesian-CSUI + Indonesian-PUD（ニュース） |
| hebrew.model | 約 1.3 MB | UD Hebrew-IAHLTwiki + Hebrew-IAHLTknesset |
| turkish.model | 約 682 KB | UD Turkish-BOUN + Turkish-Tourism + Turkish-FrameNet + Turkish-PUD（ニュース） |
| romanian.model | 約 193 KB | UD Romanian-RRT（3 つの出典を除く） + Romanian-SiMoNERo |
| dutch.model | 約 164 KB | UD Dutch-LassySmall + Dutch-Alpino（60 文を除く） |
| czech.model | 約 52 KB | UD Czech-CAC + UD Czech-PUD のニュース |
| italian.model | 約 235 KB | UD Italian-TWITTIRO + Italian-MarkIT + Italian-ParlaMint + Italian-PUD のニュース |
| hindi.model | 約 147 KB | UD Hindi-PUD のニュース + 品詞を付けたヒンディー語版 Wikipedia の文 |
| arabic.model | 約 2.0 MB | UD Arabic-PUD のニュース + 品詞を付けたアラビア語版 Wikipedia と Tatoeba の文 |
| afrikaans.model | 約 218 KB | UD Afrikaans-AfriBooms + 品詞を付けたアフリカーンス語版 Wikipedia と Tatoeba の文 |
| marathi.model | 約 93 KB | UD Marathi-CMUPAN と UD Marathi-UFAL + 品詞を付けたマラーティー語版 Wikipedia と Tatoeba の文 |
| polish.model | 約 982 KB | NKJP1M-SGJP |
| japanese_pos.model | 約 8.2 MB | UD Japanese-GSD（品詞） |
| chinese_pos.model | 約 12 MB | UD Chinese-GSD + Chinese-GSDSimp（品詞） |
| korean_pos.model | 約 4.1 MB | UD Korean-GSD（品詞） |
| english_pos.model | 約 3.4 MB | UD English-EWT（品詞） |
| thai_pos.model | 約 4.3 MB | UD Thai-TUD（品詞） |
| classical_chinese_pos.model | 約 5.8 MB | UD Classical_Chinese-Kyoto（品詞） |
| vietnamese_pos.model | 約 2.5 MB | UD Vietnamese-VTB（品詞） |
| cantonese_pos.model | 約 15.6 MB | UD Cantonese-HK + Chinese-GSD（品詞） |
| lao_pos.model | 約 5.5 MB | HVULao_NLP（品詞） |
| french_pos.model | 約 4.8 MB | UD French-GSD + French-ParisStories + French-Rhapsodie（品詞） |
| classical_tibetan_pos.model | 約 6.7 MB | Tibetan in Digital Communication（品詞） |
| spanish_pos.model | 約 6.1 MB | UD Spanish-AnCora + Spanish-GSD（品詞） |
| portuguese_pos.model | 約 5.2 MB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista（品詞） |
| russian_pos.model | 約 18.6 MB | UD Russian-GSD + Russian-Taiga（詩を除く）（品詞） |
| german_pos.model | 約 4.8 MB | UD German-GSD（新聞を除く）（品詞） |
| persian_pos.model | 約 4.5 MB | UD Persian-PerDT（品詞） |
| indonesian_pos.model | 約 2.7 MB | UD Indonesian-GSD + Indonesian-CSUI + Indonesian-PUD（ニュース）（品詞） |
| hebrew_pos.model | 約 3.8 MB | UD Hebrew-IAHLTwiki + Hebrew-IAHLTknesset（品詞） |
| turkish_pos.model | 約 4.5 MB | UD Turkish-BOUN + Turkish-Tourism + Turkish-FrameNet + Turkish-PUD（ニュース）（品詞） |
| romanian_pos.model | 約 5.6 MB | UD Romanian-RRT（3 つの出典を除く） + Romanian-SiMoNERo（品詞） |
| dutch_pos.model | 約 4.8 MB | UD Dutch-LassySmall + Dutch-Alpino（60 文を除く）（品詞） |
| czech_pos.model | 約 9.1 MB | UD Czech-CAC + UD Czech-PUD のニュース（品詞） |
| italian_pos.model | 約 2.5 MB | UD Italian-TWITTIRO + Italian-MarkIT + Italian-ParlaMint + Italian-PUD のニュース（品詞） |
| hindi_pos.model | 約 6.3 MB | UD Hindi-PUD のニュース + 品詞を付けたヒンディー語版 Wikipedia の文（品詞） |
| arabic_pos.model | 約 7.5 MB | UD Arabic-PUD のニュース + 品詞を付けたアラビア語版 Wikipedia と Tatoeba の文（品詞） |
| afrikaans_pos.model | 約 4.5 MB | UD Afrikaans-AfriBooms + 品詞を付けたアフリカーンス語版 Wikipedia と Tatoeba の文（品詞） |
| marathi_pos.model | 約 14.8 MB | UD Marathi-CMUPAN と UD Marathi-UFAL + 品詞を付けたマラーティー語版 Wikipedia と Tatoeba の文（品詞） |
| polish_pos.model | 約 17.2 MB | NKJP1M-SGJP（品詞） |

単語分割モデル（`<language>.model`。[事前学習済みモデル](../pre-trained-models.md)を参照）は約 86 KB〜3.7 MB で、アプリケーションへの直接埋め込みや HTTP 配信に十分な小ささです。品詞モデル（`*_pos.model`）は、語彙表とタグごとの重みも持つので、数メガバイト以上になります。

## 互換性

**使っている Litsea と同じ版のリリースにあるモデルを使ってください**。それより新しい版のモデルも、形式のバージョンが同じで、Litsea がその特徴量をすべて知っていれば読み込めます。

Litsea 0.20 以前のモデルは別の形式（`litsea-segmentation`、`litsea-two-stage`、または 1 行目の宣言が無いもの）で、言語名を持っていません。これらは読み込めません:

```text
invalid data: the model is one of litsea 0.20 or earlier, which does not name its language; use the model that was released with this version of litsea, or train it again with `litsea train`
```

逆に、Litsea 0.20 以前では、今のモデルを読み込めません。自分で学習したモデルは、コーパスから[学習し直してください](../training-guide/training-models.md)。
