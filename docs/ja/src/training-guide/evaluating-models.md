# モデルの評価

モデルの品質を理解することは、良好な分割結果を得るために不可欠です。

## メトリクス

`train` コマンドは学習後に3つの主要なメトリクスを出力します。これらは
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
| japanese.model | 97.20% | 98.79% | UD Japanese-GSD |
| korean.model | 99.88% | 99.95% | UD Korean-GSD |
| chinese.model（GSD、繁体字で評価） | 90.46% | 95.52% | UD Chinese-GSD + Chinese-GSDSimp |
| chinese.model（GSDSimp、簡体字で評価） | 90.33% | 95.50% | UD Chinese-GSD + Chinese-GSDSimp |
| english.model | 98.55% | 99.26% | UD English-EWT |
| thai.model | 89.05% | 95.82% | UD Thai-TUD |
| classical_chinese.model | 98.31% | 99.28% | UD Classical_Chinese-Kyoto |
| vietnamese.model | 90.88% | 96.48% | UD Vietnamese-VTB（train と dev） |
| french.model（GSD で評価） | 99.79% | 99.90% | UD French-GSD + French-ParisStories + French-Rhapsodie |
| spanish.model（GSD で評価） | 99.81% | 99.93% | UD Spanish-AnCora + Spanish-GSD |
| spanish.model（AnCora で評価） | 99.94% | 99.98% | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model（Alienista で評価） | 99.80% | 99.93% | UD Portuguese の 6 つのツリーバンク（下を参照） |

韓国語と英語は、元の空白を保持したテキスト（空白保持 TSV コーパス。空白
トークンは F1 の計算から除外）で学習・評価しています。この 2 言語では空白が
ほとんどの語境界を示すため、空白を使わずに表記される日本語・中国語に比べて
タスクが容易になります — このスコアは言語間で直接比較できません。韓国語の
ほぼ決定論的な 99.88% と、それより低い英語の 98.55% はどちらもこの同じ
空白保持プロトコルによるものですが、両者の差は空白があってもなお英語に残る
曖昧性（短縮形、ハイフン付き複合語、省略語）に由来します。タイ語も同じ
プロトコルを使いますが、テキストの空白は句と句の間にしかなく（UD Thai-TUD の
train 分割では語境界の 11.3%）、空白で決まる境界は多くありません。単語 F1 は、
特徴量テンプレートが文字の 3 つ組を読むようになって 83.54% から 88.40% に
（issue #336。[タイ語](../language-support/thai.md#文字-trigram)を参照）、
文字の 4-gram を読むようになって 89.05% に上がりました（issue #343。
[タイ語](../language-support/thai.md#文字-4-gram)を参照）。held-out の test 分割を持つ
言語のうち、これより低いのはラオ語だけです（85.36%、HVULao_NLP の test 分割での値で、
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
単語 F1 は 99.73% と 99.61% です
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

古典中国語はここでは文ごとに採点しています。その test 分割は train 分割と作品を
共有しているため、このスコアはモデルが学習で見た作品に対するものです。学習から
除いた作品では、`classical_chinese.model` は平均 95.21%、作品ごとには 81.69% から
99.15% です（[古典中国語](../language-support/classical-chinese.md#設定の選び方)を参照）。

広東語は表にありません。UD Cantonese-HK には test 分割しかなく、`cantonese.model`
はその全体で学習している（5 回繰り返した後に UD Chinese-GSD の train 分割を
続ける）ため、`resources/eval/` のゴールドファイル（`cantonese_hk_test.txt` と
`cantonese_hk_test_pos.txt`）は、モデルが学習で見たテキストを採点します: 単語 F1 は
99.90% です。ツリーバンクの文書を学習から除くと、同じ方法で学習したモデルの単語
F1 は、3 つの文書を合わせて 86.76%、どの選択にも使わなかった 4 つ目の文書で
85.22% で、タイ語より低い値です
（[広東語](../language-support/cantonese.md#設定の選び方)を参照）。

古典チベット語も表にありません。`classical_tibetan.model` はコーパスの全体で学習
しているため、`resources/eval/` のゴールドファイル
（`classical_tibetan_tidc_test.tsv` と
`classical_tibetan_tidc_test_pos_spaced.tsv`。各テキストの末尾 5 分の 1 のページ）は、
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
litsea evaluate -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate -l korean --format tsv models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate -l chinese models/chinese.model resources/eval/chinese_gsd_test.txt
litsea evaluate -l english --format tsv models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate -l thai --format tsv models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate -l classical_chinese models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate -l vietnamese --format tsv models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate -l french --format tsv models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate -l spanish --format tsv models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate -l portuguese --format tsv models/portuguese.model resources/eval/portuguese_alienista_test.tsv
```

古典中国語のゴールドは、実際のテキストの形である段落ごとのものもあります
（`classical_chinese_kyoto_test_par.txt` と
`classical_chinese_kyoto_test_par_pos.txt`）。

ほかのゴールドファイルは 1 行 1 文です。ピリオドの後に空白を置く言語では、1 行に
複数の文がある行でも採点してください。1 行 1 文の点が高くても、行の途中の文末の
ピリオドを切らないモデルがありうるためです（issue #501）:

```sh
scripts/join_sentences.py --fraction 1 --max-sentences 5 resources/eval/english_ewt_test.tsv /tmp/english_joined.tsv
litsea evaluate -l english --format tsv models/english.model /tmp/english_joined.tsv
```

この行での `english.model` の単語 F1 は 98.51% です。ほかの言語の値は
[コーパスの準備](preparing-corpus.md#1-行に複数の文)にあります。

コマンドリファレンスは [evaluate](../litsea-cli/evaluate.md) を参照して
ください。POS モデルは `--pos` で評価し、その held-out の数値は
[事前学習済みモデル](../pre-trained-models.md)に記載しています。

どのゴールドファイルを使うかはモデルの学習方法によって決まり、2 つの
グループで異なります:

```sh
# 日本語や古典中国語のような言語: 実際のテキストにスペースがないため、スペース
# 区切りの `word/POS` ゴールドがそのまま実運用のプロトコルになります。
litsea evaluate --pos -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
litsea evaluate --pos -l classical_chinese models/classical_chinese_pos.model resources/eval/classical_chinese_kyoto_test_pos.txt

# 韓国語や英語のようにテキストに空白がある言語: 空白保持コーパスで
# 学習しているため（issue #198）、--format tsv で空白保持の POS ゴールドに対して
# 評価します。
litsea evaluate --pos --format tsv -l korean models/korean_pos.model resources/eval/korean_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l english models/english_pos.model resources/eval/english_ewt_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l thai models/thai_pos.model resources/eval/thai_tud_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l vietnamese models/vietnamese_pos.model resources/eval/vietnamese_vtb_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l french models/french_pos.model resources/eval/french_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l spanish models/spanish_pos.model resources/eval/spanish_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l portuguese models/portuguese_pos.model resources/eval/portuguese_alienista_test_pos_spaced.tsv
```

韓国語・英語向けの `*_test_pos.txt` ファイル（空白トークンなし）も引き続き
同梱しています。これらは #198 以前にこれらのモデルが学習していた*空白非保持*
プロトコルを測定するものなので、以前公開していた数値を再現する用途にのみ
有用です -- 現在の品質を測るには、上記の `*_pos_spaced.tsv` ゴールドを
使用してください。こちらはモデルの学習方法と、`segment --pos` が実際に
受け取る入力の双方に一致します。

## モデル品質の改善

精度が不十分な場合は、以下を検討してください:

1. **より多くの学習データ** -- より大規模で多様なコーパスを用意する
2. **閾値を下げる** -- `-t 0.0001` を試して、より多くのブースティング反復を許可する
3. **反復回数を増やす** -- `-i 20000` 以上を試す。AdaBoost は 1 反復につき弱学習器
   （特徴）を 1 つ選択するため、反復回数がモデルの特徴数の上限になります。CLI の
   デフォルト（`-i 100`）では非常に小さいモデルになり、held-out 精度が大幅に
   低くなります
4. **コーパスの品質向上** -- 一貫したトークン化とクリーンなテキストを確保する
5. **再学習** -- 既存のモデルから開始し、追加データで学習する（[モデルの再学習](retraining-models.md)を参照）

上記の閾値・反復回数のチューニングは、通常の AdaBoost 学習
（`--perceptron`/`--pos` を付けない `litsea train`）に適用されるものです。
同梱モデル自身が通常の AdaBoost に対して達成している +5〜13pt の held-out
品質向上は、`-t`/`-i` のチューニングによるものではなく、2 クラスの
Averaged Perceptron を学習してから無損失に AdaBoost の重みへ畳み込む手順に
よるものです。段階的な改善ではなく同梱モデルと同水準の品質を目指す場合は、
[学習手順](../pre-trained-models.md#学習手順)のレシピを参照してください。
