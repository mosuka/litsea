# evaluate

学習済みモデルを held-out のゴールドコーパスに対して評価し、品質メトリクスを
stderr に出力します（stdout には何も出力しません）。`train` が出力する in-sample 指標とは異なり、モデルが学習で一度も
見ていないテキストに対する品質を測定します。

**ゴールドコーパス**とは、正解が書かれたテキストファイルです: 1 行 1 文で、
人手アノテーションにより正しいトークンへ分割済みのもの。形式は
[学習用のコーパス](train.md#コーパスの形式)と同じで、語の区切り（スペースかタブ）と
タグの有無をファイルから判定します。すべての語にタグがあれば、品詞モデルはタグも
採点します。「ゴールド」は
モデル出力の採点基準となる正解（ゴールドスタンダード）を指します。意味のある
**held-out** 評価にするには、モデルの学習に使っていない文で構成されている必要が
あります — 同梱の `resources/eval/` は UD GSD（日本語・中国語・韓国語・フランス語・スペイン語・ロシア語）、
UD German-PUD（ドイツ語）、UD Indonesian-PUD（インドネシア語）、UD Turkish-PUD（トルコ語）、UD Czech-PUD（チェコ語）、
UD Italian-PUD（イタリア語）、UD Hindi-PUD（ヒンディー語）、UD Arabic-PUD（アラビア語）、UD Polish-PUD（ポーランド語）のうち Wikipedia の文、
1 つの記事を除いた UD Hebrew-IAHLTwiki（ヘブライ語）、2 文を除いた UD Afrikaans-AfriBooms（アフリカーンス語）、UD Marathi-UFAL（マラーティー語）、一部の出典だけの
UD Romanian-RRT（ルーマニア語）、UD Dutch-LassySmall（オランダ語）、
UD English-EWT（英語）、UD Thai-TUD（タイ語）、UD Classical_Chinese-Kyoto
（古典中国語）、UD Vietnamese-VTB（ベトナム語）、UD Portuguese-Alienista
（ポルトガル語）の **test** 分割で、同梱モデルは
train 分割（ベトナム語のモデルは train 分割と dev 分割）で学習されているため、
この条件を満たします。ただし Kyoto の test 分割は train 分割と作品を共有して
いるため、モデルが学習で見た古典中国語のテキストを採点することになります
（[古典中国語](../language-support/classical-chinese.md#設定の選び方)を参照）。
広東語のファイルは、test 分割しかない UD Cantonese-HK の全体で、同梱の広東語の
モデルはこれで学習しているため、モデルが学習で見たテキストを採点することに
なります: `cantonese.model` の単語 F1 はここでは 99.90% で、学習から除いた
文書では 86.76% です（[広東語](../language-support/cantonese.md#設定の選び方)を参照）。
ラオ語のファイルはありません: ラオ語のゴールドは HVULao_NLP の test 分割から
作りますが、ここでは再配布しておらず、`scripts/corpus/corpus_hvulao.py` が作り直します
（[ラオ語](../language-support/lao.md#ゴールドファイルの作り直し)を参照）。
ペルシア語のファイルもありません。UD Persian-PerDT から作り直すコマンドは
[ペルシア語](../language-support/persian.md#学習済みモデル)にあります。
古典チベット語のファイルは、コーパスの末尾 5 分の 1 のページです。同梱のモデルは
コーパスの全体で学習しているため、モデルが学習で見たテキストを採点することに
なります: `classical_tibetan.model` の単語 F1 はここでは 97.62% で、同じページを
学習から除くと 91.47% です
（[古典チベット語](../language-support/classical-tibetan.md#ゴールドファイル)を参照）。

## 使い方

```sh
litsea evaluate [OPTIONS] <MODEL_URI> <GOLD_FILE>
```

## 引数

| Argument | Description |
|----------|------------|
| `MODEL_URI` | 学習済みモデルファイルのパスまたはURL。サポート形式: ローカルファイルパス, `file://`, `http://`, `https://` |
| `GOLD_FILE` | ゴールドコーパスのパス（1行1文） |

## オプション

| Option | Default | Description |
|--------|---------|------------|
| `--format <FORMAT>` | ファイルから判定 | ゴールドコーパスの語の区切り: `space` か `tsv`（タブ）。指定が要るのは、タブ区切りのコーパスにタブが 1 つも無いとき、つまりどの行も 1 語のときだけです |
| `--user-words <FILE>` | なし | 評価時に適用するユーザー辞書（issue #263、#264）。ファイル形式と意味論は [`segment --user-words`](segment.md) と同じで、品詞モデルではタグも適用します |
| `--user-words-gate <RATIO>` | なし | `--user-words` の flip ratio による gate（`0.0..=1.0`。`segment --user-words-gate` 参照）。`--user-words` が必要です |

## メトリクス

各文について、次の 2 つのトークン列を比較します:

- **ゴールドトークン** -- ゴールドコーパスに記録された基準の分割。人手で
  アノテーションされた正解（ここでは UD GSD、UD English-EWT、UD Thai-TUD、
  UD Classical_Chinese-Kyoto、UD Vietnamese-VTB または UD Cantonese-HK ツリーバンク test 分割のトークン分割）です。評価対象の文テキストは、これらを連結して復元します
- **予測トークン** -- 復元した文テキストを `segment` に与えたときに
  モデルが出力する分割。ユーザーが推論時に
  得るものと完全に同じです

予測トークンとゴールドトークンは、復元した文上の文字オフセットスパンの
完全一致で対応付けます。空白のみのトークンはスコア計算から除外されるため、
空白保持プロトコルが数値を押し上げることはありません。

| メトリクス | 測るもの | 低い場合の意味 |
|--------|----------|-------------------|
| Word Precision（単語適合率） | **予測**した単語のうち、ゴールドの単語と完全一致（両端が正しい）した割合 | 余計な単語が多い: 過分割、または誤った結合 |
| Word Recall（単語再現率） | **ゴールド**の単語のうち、完全一致で復元できた割合 | 取りこぼしたゴールド単語が多い |
| Word F1（単語 F1） | 単語適合率と再現率の調和平均 | 分割品質の総合指標 |
| Boundary Precision（境界適合率） | **予測**した単語開始位置のうち、ゴールドの境界だった割合 | 誤った境界が多い（過分割） |
| Boundary Recall（境界再現率） | **ゴールド**の単語開始位置のうち、検出できた割合 | 見逃した境界が多い（分割不足） |
| Boundary F1（境界 F1） | 境界適合率と再現率の調和平均 | 境界判定の総合指標 |
| Tagged Word Precision / Recall / F1（品詞モデルとタグ付きのコーパス） | 単語メトリクスと同様だが、予測 POS タグの一致も必要 | スパンは正しいがタグが誤っている |

単語は**両端の境界がともに正しい**場合のみ正解と数えるため、単語メトリクスは
多くの場合、境界メトリクスより厳しくなります — 境界が 1 つずれるだけで、その
両側の 2 単語が不正解になります。境界メトリクスは各文の先頭（必ず単語の開始
位置）を数えないため、1 語だけの文が多いコーパスでは単語メトリクスのほうが
高くなることがあります。`Sentences` は評価対象（非空）のゴールド文数です。

## 使用例

同梱のゴールドデータ（`resources/eval/`、UD GSD、UD English-EWT、UD Thai-TUD、
UD Classical_Chinese-Kyoto、UD Vietnamese-VTB、UD French-GSD、UD Spanish-GSD、UD Portuguese-Alienista、UD Russian-GSD、UD German-PUD、UD Indonesian-PUD、UD Hebrew-IAHLTwiki、UD Turkish-PUD、UD Romanian-RRT、UD Dutch-LassySmall、UD Czech-PUD、UD Italian-PUD、UD Hindi-PUD、UD Arabic-PUD、UD Afrikaans-AfriBooms、UD Marathi-UFAL、UD Polish-PUD のテスト分割から変換）を使って、ドキュメントに記載の held-out の数値を再現します:

```sh
litsea evaluate models/japanese.model resources/eval/japanese_gsd_test.tsv
litsea evaluate models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate models/chinese.model resources/eval/chinese_gsd_test.txt
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate models/portuguese.model resources/eval/portuguese_alienista_test.tsv
litsea evaluate models/russian.model resources/eval/russian_gsd_test.tsv
litsea evaluate models/german.model resources/eval/german_pud_wiki_test.tsv
litsea evaluate models/indonesian.model resources/eval/indonesian_pud_wiki_test.tsv
litsea evaluate models/hebrew.model resources/eval/hebrew_iahltwiki_test.tsv
litsea evaluate models/turkish.model resources/eval/turkish_pud_wiki_test.tsv
litsea evaluate models/romanian.model resources/eval/romanian_rrt_test.tsv
litsea evaluate models/dutch.model resources/eval/dutch_lassysmall_test.tsv
litsea evaluate models/czech.model resources/eval/czech_pud_wiki_test.tsv
litsea evaluate models/italian.model resources/eval/italian_pud_wiki_test.tsv
litsea evaluate models/hindi.model resources/eval/hindi_pud_wiki_test.tsv
litsea evaluate models/arabic.model resources/eval/arabic_pud_wiki_test.tsv
litsea evaluate models/afrikaans.model resources/eval/afrikaans_afribooms_test.tsv
litsea evaluate models/marathi.model resources/eval/marathi_ufal_test.tsv
litsea evaluate models/polish.model resources/eval/polish_pud_wiki_test.tsv
litsea evaluate models/japanese_pos.model resources/eval/japanese_gsd_test.tsv
```

各コマンドはメトリクスを stderr に出力します。最初のコマンドの出力は次のとおりです:

```text
Evaluation Metrics:
  Sentences: 543
  Word Precision: 97.17%
  Word Recall: 97.18%
  Word F1: 97.18%
  Boundary Precision: 98.77%
  Boundary Recall: 98.78%
  Boundary F1: 98.78%
```

ゴールドファイルにはタグが付いていますが、分割モデルの採点では使いません。品詞モデル
（最後のコマンド）では境界の行は出力されず、単語メトリクスの後にタグ付き単語の
メトリクスが続きます:

```text
Evaluation Metrics (POS):
  Sentences: 543
  Word Precision: 97.16%
  Word Recall: 97.21%
  Word F1: 97.19%
  Tagged Word Precision: 93.13%
  Tagged Word Recall: 93.19%
  Tagged Word F1: 93.16%
```

同じゴールドでユーザー辞書の効果を測ります — 辞書は `segment --user-words`
と全く同じように適用されるため、メトリクスはその辞書の利用者が得るものその
ものです:

```sh
litsea evaluate --user-words words.txt models/japanese.model resources/eval/japanese_gsd_test.tsv
litsea evaluate --user-words words.txt --user-words-gate 0.5 models/japanese.model resources/eval/japanese_gsd_test.tsv
```

品詞モデルでは、タグ付きの語（`語<TAB>UPOS`）のタグも適用されるため、タグ付きの
メトリクスでタグの効果が分かります:

```sh
litsea evaluate --user-words words.txt models/japanese_pos.model resources/eval/japanese_gsd_test.tsv
```
