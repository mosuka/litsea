# モデルの評価

モデルの品質を理解することは、良好な分割結果を得るために不可欠です。

## メトリクス

`litsea train` は、学習の後に正解率・適合率・再現率を出力します。これらは
**in-sample** 指標（学習データ自身で測った値）であり、未知のテキストに対する
性能を過大評価します。実際の品質を知るには、必ず学習に使用していない held-out
コーパスで評価してください（後述のベンチマークを参照）。

### Accuracy（正解率）

```text
Accuracy = (TP + TN) / Total Instances
```

すべての文字位置のうち、正しく分類された割合（境界と非境界の両方を含む）です。モデル品質の最も広範な指標です。

### Precision（適合率）

```text
Precision = TP / (TP + FP)
```

モデルが**予測した**境界のうち、**正しかった**割合です。高い適合率は、誤った境界（過分割）が少ないことを意味します。

### Recall（再現率）

```text
Recall = TP / (TP + FN)
```

**実際の**境界のうち、モデルが**検出した**割合です。高い再現率は、見逃された境界（不足分割）が少ないことを意味します。

## 混同行列

| | 境界と予測 (+1) | 非境界と予測 (-1) |
|---|---|---|
| **実際の境界** | True Positive (TP) | False Negative (FN) |
| **実際の非境界** | False Positive (FP) | True Negative (TN) |

## 事前学習済みモデルのベンチマーク

同梱の単語分割モデル（`<language>.model`）は、
通常の AdaBoost `-t`/`-i` 学習ではなく binary-perceptron 畳み込み手順で
学習しています -- 正確な手順は[学習手順](../pre-trained-models.md#学習手順)を参照してください。
`cantonese.model` 以外は、学習に使った各ツリーバンクの held-out テスト分割で評価しています。**単語 F1** は
単語の完全一致、**境界 F1** は個々の境界判定のスコアです。

| モデル | 単語 F1 | 境界 F1 | 学習コーパス |
|-------|---------|---------|-----------------|
| japanese.model | 97.18% | 98.78% | UD Japanese-GSD |
| korean.model | 99.91% | 99.96% | UD Korean-GSD |
| chinese.model（GSD、繁体字で評価） | 90.94% | 95.71% | UD Chinese-GSD + Chinese-GSDSimp |
| chinese.model（GSDSimp、簡体字で評価） | 91.05% | 95.82% | UD Chinese-GSD + Chinese-GSDSimp |
| english.model | 98.52% | 99.25% | UD English-EWT |
| thai.model | 88.63% | 95.63% | UD Thai-TUD |
| classical_chinese.model | 98.32% | 99.29% | UD Classical_Chinese-Kyoto |
| vietnamese.model | 91.05% | 96.54% | UD Vietnamese-VTB（train と dev） |
| french.model（GSD で評価） | 99.79% | 99.90% | UD French-GSD + French-ParisStories + French-Rhapsodie |
| spanish.model（GSD で評価） | 99.81% | 99.93% | UD Spanish-AnCora + Spanish-GSD |
| spanish.model（AnCora で評価） | 99.94% | 99.98% | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model（Alienista で評価） | 99.81% | 99.93% | UD Portuguese の 6 つのツリーバンク（下を参照） |
| russian.model（GSD で評価） | 99.25% | 99.67% | UD Russian-GSD + Russian-Taiga（詩を除く） |
| german.model（PUD の Wikipedia で評価） | 99.84% | 99.94% | UD German-GSD（新聞を除く） |

韓国語と英語は、元の空白を保持したテキスト（空白保持 TSV コーパス。空白
トークンは F1 の計算から除外）で学習・評価しています。この 2 言語では空白が
ほとんどの語境界を示すため、語の間に空白を使わずに表記される日本語・中国語に比べて
タスクが容易になります — このスコアは言語間で直接比較できません。韓国語の
ほぼ決定論的な 99.91% と、それより低い英語の 98.52% はどちらもこの同じ
空白保持プロトコルによるものですが、両者の差は空白があってもなお英語に残る
曖昧性（短縮形、ハイフン付き複合語、省略語）に由来します。タイ語も同じ
プロトコルを使いますが、テキストの空白は句と句の間にしかなく（UD Thai-TUD の
train 分割では語境界の 11.3%）、空白で決まる境界は多くありません。単語 F1 は、
特徴量テンプレートが文字の 3 つ組を読むようになって 83.54% から 88.40% に
（issue #336。[タイ語](../language-support/thai.md#文字-trigram)を参照）、
文字の 4-gram を読むようになって 89.05% に上がりました（issue #343。
[タイ語](../language-support/thai.md#文字-4-gram)を参照）。held-out の test 分割を持つ
言語のうち、これより低いのはラオ語だけです（85.31%、HVULao_NLP の test 分割での値で、
その分割は UD Thai-TUD より一貫性が低いものです。[ラオ語](../language-support/lao.md#学習済みモデル)を参照）。
train 分割のない広東語は、学習から除いた文書でこれより低い値です。

ベトナム語も同じプロトコルを使いますが、その空白は音節を区切るもので、語と語の
間だけでなく語の中にもあります。ベトナム語の単語分割は、ほとんどがどの空白を
境界にするかの判定です: すべての空白で切ると、test 分割での単語 F1 は 75.25% に
なります。`vietnamese.model` は UD Vietnamese-VTB の train 分割**と dev 分割**で
学習しているため、held-out のデータは test 分割だけです
（[ベトナム語](../language-support/vietnamese.md#train-と-dev-での学習)を参照）。

フランス語も同じプロトコルを使い、UD French-GSD、French-ParisStories、
French-Rhapsodie の 3 つのツリーバンクの train 分割で学習しています。表では、
`resources/eval/` にゴールドファイルがある唯一の分割である GSD の test 分割で
採点しています。ParisStories と Rhapsodie の test 分割では、`french.model` の
単語 F1 は 99.61% と 99.59% です
（[フランス語](../language-support/french.md#学習済みモデル)を参照）。

スペイン語も同じプロトコルを使い、UD Spanish-AnCora と Spanish-GSD の train 分割で
学習しています。`resources/eval/` にゴールドファイルがあるのは GSD の test 分割だけ
です。AnCora のものを作り直すコマンドは
[スペイン語](../language-support/spanish.md#学習済みモデル)にあります。

ポルトガル語も同じプロトコルを使い、6 つのツリーバンクの train 分割で学習しています:
UD Portuguese-Bosque（Folha de S. Paulo 紙の文だけ）、-Porttinari、-PetroGold、
-PortJur、-DANTEStocks、-Alienista です。`resources/eval/` にゴールドファイルがあるのは
Alienista の test 分割だけです。ほかのツリーバンクでのスコアと、ファイルを作り直す
コマンドは[ポルトガル語](../language-support/portuguese.md#学習済みモデル)にあります。

ロシア語も同じプロトコルを使い、UD Russian-GSD と、詩を除いた UD Russian-Taiga の
train 分割で学習しています。`resources/eval/` にゴールドファイルがあるのは GSD の test
分割だけです。Taiga の test 分割での `russian.model` の単語 F1 は 99.22% です
（[ロシア語](../language-support/russian.md#学習済みモデル)を参照）。

ドイツ語も同じプロトコルを使い、UD German-GSD の train 分割のうち、レビューと Web の
文章で学習しています。ゴールドファイルは GSD の test 分割ではなく、UD German-PUD のうち
Wikipedia の文です。GSD の test 分割は、ほとんどが研究用に限られたコーパスの新聞だからです。学習データと
同じように直した GSD の test 分割での `german.model` の単語 F1 は 99.90% です
（[ドイツ語](../language-support/german.md#学習済みモデル)を参照）。

ペルシア語も同じプロトコルを使いますが、表にはありません。UD Persian-PerDT の test 分割が
`resources/eval/` にないためです。その test 分割での `persian.model` の単語 F1 は 99.76%、
境界 F1 は 99.91% で、空白と句読点の前後で切るだけの規則の単語 F1 は 98.10% です
（コマンドは[ペルシア語](../language-support/persian.md#学習済みモデル)を参照）。

インドネシア語も同じプロトコルを使い、UD Indonesian-GSD と Indonesian-CSUI の train 分割と、UD
Indonesian-PUD のニュースで学習しています。ゴールドファイルは PUD の残り半分、Wikipedia の文です。学習
データと同じように直した GSD の test 分割での `indonesian.model` の単語 F1 は 99.53%、CSUI の test 分割
では 99.38% です（[インドネシア語](../language-support/indonesian.md#学習済みモデル)を参照）。

ヘブライ語も同じプロトコルを使い、UD Hebrew-IAHLTwiki と Hebrew-IAHLTknesset の train 分割で学習しています。
ゴールドファイルは、前者の test 分割から 1 つの記事を除いたものです。`hebrew.model` の単語 F1 は、この
ファイルで 96.74%、test 分割の全体で 96.53%、後者の test 分割で 96.85% です。短い語を次の語に
続けて書くため、空白と句読点の前後で切るだけの規則では、test 分割の全体で 55.04% です
（[ヘブライ語](../language-support/hebrew.md#学習済みモデル)を参照）。

トルコ語も同じプロトコルを使い、UD Turkish-BOUN、Turkish-Tourism、Turkish-FrameNet と、UD Turkish-PUD の
ニュースで学習しています。ゴールドファイルは PUD の残り半分、Wikipedia の文です。`turkish.model` の単語 F1 は、
このファイルで 99.43%、BOUN の test 分割で 99.27% です。トルコ語のゴールドデータは、学習データと同じく
`litsea corpus convert -l turkish` で変換してください。語の切り方が揃っていない、公開されたままの BOUN の test 分割
では、同じモデルの単語 F1 は 97.60% です（[トルコ語](../language-support/turkish.md#学習済みモデル)を参照）。

ルーマニア語も同じプロトコルを使い、3 つの出典を除いた UD Romanian-RRT と、UD Romanian-SiMoNERo で学習しています。
ゴールドファイルは、RRT の test 分割のうち、利用条件の開かれた出典の文です。`romanian.model` の単語 F1 は、
このファイルで 99.64%、test 分割の全体で 99.67%、SiMoNERo の test 分割で 99.94% です。ルーマニア語の
ゴールドデータは、学習データと同じく `litsea corpus convert -l romanian` で変換してください。公開されたままの RRT の
test 分割では、同じモデルの単語 F1 は 99.21% です
（[ルーマニア語](../language-support/romanian.md#学習済みモデル)を参照）。

オランダ語も同じプロトコルを使い、UD Dutch-LassySmall と、60 文を除いた UD Dutch-Alpino で学習しています。
ゴールドファイルは、LassySmall の test 分割です。`dutch.model` の単語 F1 は、このファイルで 99.95%、
Alpino の test 分割で 99.92% です。Alpino の test 分割はリポジトリにありません
（[オランダ語](../language-support/dutch.md#学習済みモデル)を参照）。オランダ語のゴールドデータの変換に、
`litsea corpus convert` のオプションは要りません。

チェコ語も同じプロトコルを使い、UD Czech-CAC と、UD Czech-PUD のニュースで学習しています。ゴールドファイルは
PUD の残りの半分、Wikipedia の文で、`czech.model` の単語 F1 は 99.83% です。CAC の test 分割では、数がすべて
`#` に置き換えられているので、その目印のない 575 文で採点しており、100.00% です
（[チェコ語](../language-support/czech.md#学習済みモデル)を参照）。CAC のゴールドデータは、空白の位置を直すため、
`litsea corpus convert -l czech` で変換してください。

イタリア語も同じプロトコルを使い、UD Italian-TWITTIRO、-MarkIT、-ParlaMint と、UD Italian-PUD のニュースで学習して
います。ゴールドファイルは PUD の残りの半分、Wikipedia の文です。`italian.model` の単語 F1 は、このファイルで
99.86%、test 分割では、ParlaMint で 99.95%、MarkIT で 99.89%、TWITTIRO で 99.48% です
（[イタリア語](../language-support/italian.md#学習済みモデル)を参照）。イタリア語のゴールドデータは、学習データと同じく
`litsea corpus convert -l italian` で変換してください。

ヒンディー語も同じプロトコルを使い、UD Hindi-PUD のニュースと、品詞を付けたヒンディー語版 Wikipedia の文で学習しています。
ゴールドファイルは PUD の残りの半分、Wikipedia の文で、`hindi.model` の単語 F1 は 100.00% です
（[ヒンディー語](../language-support/hindi.md#学習済みモデル)を参照）。ヒンディー語のゴールドデータは、学習データと同じく
`litsea corpus convert -l hindi` で変換してください。

アラビア語も同じプロトコルを使い、UD Arabic-PUD のニュースと、品詞を付けたアラビア語版 Wikipedia と Tatoeba の文で
学習しています。ゴールドファイルは PUD の残りの半分、Wikipedia の文で、`arabic.model` の単語 F1 は 99.47% です
（[アラビア語](../language-support/arabic.md#学習済みモデル)を参照）。アラビア語のゴールドデータは、学習データと同じく
`litsea corpus convert -l arabic` で変換してください。

アフリカーンス語も同じプロトコルを使い、UD Afrikaans-AfriBooms と、品詞を付けたアフリカーンス語版 Wikipedia と Tatoeba の文で
学習しています。ゴールドファイルは AfriBooms の test split から 2 文を除いたもので、`afrikaans.model` の単語 F1 は 99.92% です
（[アフリカーンス語](../language-support/afrikaans.md#学習済みモデル)を参照）。アフリカーンス語のゴールドデータは、学習データと同じく
`litsea corpus convert -l afrikaans` で変換してください。

マラーティー語も同じプロトコルを使い、UD Marathi-CMUPAN、UD Marathi-UFAL と、品詞を付けたマラーティー語版 Wikipedia と
Tatoeba の文で学習しています。ゴールドファイルは UFAL の test split（47 文）で、`marathi.model` の単語 F1 は 100.00% です
（[マラーティー語](../language-support/marathi.md#学習済みモデル)を参照）。マラーティー語のゴールドデータは、学習データと同じく
`litsea corpus convert -l marathi` で変換してください。

ポーランド語も同じプロトコルを使い、UD のツリーバンクではない NKJP1M-SGJP で学習しています。ゴールドファイルは UD Polish-PUD の
Wikipedia の 500 文で、`polish.model` の単語 F1 は 99.87% です（[ポーランド語](../language-support/polish.md#学習済みモデル)を
参照）。UD Polish-PUD のゴールドデータは `litsea corpus convert -l polish` で変換してください。数の品詞が、学習データと同じになります。

古典中国語はここでは文ごとに採点しています。その test 分割は train 分割と作品を
共有しているため、このスコアはモデルが学習で見た作品に対するものです。学習から
除いた作品では、`classical_chinese.model` は平均 95.19%、作品ごとには 81.81% から
99.07% です（[古典中国語](../language-support/classical-chinese.md#設定の選び方)を参照）。

広東語は表にありません。UD Cantonese-HK には test 分割しかなく、`cantonese.model`
はその全体で学習している（5 回繰り返した後に UD Chinese-GSD の train 分割を
続ける）ため、`resources/eval/` のゴールドファイル（`cantonese_hk_test.tsv`）は、
モデルが学習で見たテキストを採点します: 単語 F1 は
99.90% です。ツリーバンクの文書を学習から除くと、同じ方法で学習したモデルの単語
F1 は、3 つの文書を合わせて 86.32%、どの選択にも使わなかった 4 つ目の文書で
85.07% で、タイ語より低い値です
（[広東語](../language-support/cantonese.md#設定の選び方)を参照）。

古典チベット語も表にありません。`classical_tibetan.model` はコーパスの全体で学習
しているため、`resources/eval/` のゴールドファイル
（`classical_tibetan_tidc_test.tsv`。各テキストの末尾 5 分の 1 のページ）は、
モデルが学習で見たテキストを採点します: 単語 F1 は 97.62% です。採点するテキストを
除いて同じ方法で学習したモデルの単語 F1 は、これらのページで 91.47%、テキストの組
ごとには 87.75% から 96.71% です
（[古典チベット語](../language-support/classical-tibetan.md#学習済みモデル)を参照）。

### ベンチマークの再現

上の表の、AnCora での `spanish.model` を除くすべての数値は、同梱のゴールドデータ（`resources/eval/`、UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/Alienista の
**test** 分割から変換。同梱モデルは train 分割（ベトナム語のモデルは train 分割と
dev 分割）で学習しているため held-out にあたります）を使って、それぞれ 1 コマンドで
再現できます:

```sh
litsea evaluate models/japanese.model resources/eval/japanese_gsd_test.tsv
litsea evaluate models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate models/chinese.model resources/eval/chinese_gsd_test.tsv
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate models/portuguese.model resources/eval/portuguese_alienista_test.tsv
litsea evaluate models/russian.model resources/eval/russian_gsd_test.tsv
litsea evaluate models/german.model resources/eval/german_pud_wiki_test.tsv
```

古典中国語のゴールドは、実際のテキストの形である段落ごとのものもあります
（`classical_chinese_kyoto_test_par.txt`）。

ほかのゴールドファイルは 1 行 1 文です。ピリオドの後に空白を置く言語では、1 行に
複数の文がある行でも採点してください。1 行 1 文の点が高くても、行の途中の文末の
ピリオドを切らないモデルがありうるためです（issue #501）:

```sh
litsea corpus join --fraction 1 --max-sentences 5 resources/eval/english_ewt_test.tsv /tmp/english_joined.tsv
litsea evaluate models/english.model /tmp/english_joined.tsv
```

この行での `english.model` の単語 F1 は 98.42% です。ほかの言語の値は
[コーパスの準備](preparing-corpus.md#1-行に複数の文)にあります。

ゴールドファイルにはタグが付いているので、同じファイルで品詞モデルも、タグを含めて
採点できます:

```sh
litsea evaluate models/japanese_pos.model resources/eval/japanese_gsd_test.tsv
litsea evaluate models/english_pos.model resources/eval/english_ewt_test.tsv
```

品詞モデルの held-out の数値は
[事前学習済みモデル](../pre-trained-models.md#二段構成の品詞推定モデル)にあります。
コマンドの説明は [evaluate](../litsea-cli/evaluate.md) を参照してください。

テキストに空白がある言語のゴールドファイル（`.tsv`）は、同梱モデルのコーパスと同じく、
空白を残しています。モデルが実際に分割するテキストの形だからです。空白を除いたコーパスで
学習した韓国語と英語の品詞モデルは、これらのファイルでの単語 F1 が 5.9 ポイントと
20.8 ポイント低くなりました（issue #198）。

## モデル品質の改善

品質が足りないときは、次を検討してください:

1. **エポック数を増やす** -- 最も良い数を `litsea train --dev` で探す
   （[エポック数の選び方](training-models.md#エポック数の選び方)を参照）
2. **学習データを増やす** -- モデルが扱うテキストに近い、より大規模で多様なコーパスを用意する
3. **コーパスを良くする** -- 語の区切り方を揃え、テキストに空白がある言語では、元の空白を
   残す（[コーパスの準備](preparing-corpus.md)を参照）
4. **剪定をやめるか、弱める** -- `--prune` は品質を下げます
5. **`--adaboost` を使わない** -- 同梱モデルは、AdaBoost からパーセプトロンに変えて
   5〜13 ポイント良くなりました
