# evaluate

学習済みモデルを held-out のゴールドコーパスに対して評価し、品質メトリクスを
stderr に出力します（stdout には何も出力しません）。`train` が出力する in-sample 指標とは異なり、モデルが学習で一度も
見ていないテキストに対する品質を測定します。

**ゴールドコーパス**とは、正解が書かれたテキストファイルです: 1 行 1 文で、
人手アノテーションにより正しいトークンへ分割済みのもの（学習用コーパスと同じ
ファイル形式 — 空白区切り・タブ区切り、`--pos` 時は `word/POS`）。ファイル先頭の
バイトオーダーマーク（BOM）は無視します（issue #281）。「ゴールド」は
モデル出力の採点基準となる正解（ゴールドスタンダード）を指します。意味のある
**held-out** 評価にするには、モデルの学習に使っていない文で構成されている必要が
あります — 同梱の `resources/eval/` は UD GSD（日本語・中国語・韓国語・フランス語・スペイン語）、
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
作りますが、ここでは再配布しておらず、`scripts/corpus_hvulao.py` が作り直します
（[ラオ語](../language-support/lao.md#ゴールドファイルの作り直し)を参照）。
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
| `-l`, `--language <LANGUAGE>` | `japanese` | モデルとゴールドコーパスの言語。[サポート言語](../language-support/overview.md#サポート言語)の名前かコード（`japanese` / `ja` など）を指定する。一覧は `--help` に表示される |
| `--pos` | off | 単語分割と品詞推定を同時に評価します。[二段構成](../advanced/model-file-format.md#二段構成モデル形式litsea-two-stage)モデル（`train --pos`）が必要です。ゴールド形式は下記の `--format` と組み合わせて選択します |
| `--format <FORMAT>` | `space` | ゴールドコーパスの形式。`--pos` なしの場合: `space`（スペース区切りトークン）または `tsv`（タブ区切りトークン。韓国語や英語の空白保持コーパスのように、トークンとして空白文字そのものを含められます）。`--pos` ありの場合: `space` は `"word/POS word/POS ..."`（二段構成の学習コーパス形式、無空白）を、`tsv` はタブ区切りの `"word/POS"` トークン（トークンは空白文字も可）を選択します（issue #196/#198。テキストに空白がある言語の二段構成モデルが学習に使っている空白保持形式であり、これらの言語（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）では学習時と実際の入力の双方に一致するプロトコルです） |
| `--user-words <FILE>` | なし | 評価時に適用するユーザー辞書（issue #263、#264）。ファイル形式と意味論は [`segment --user-words`](segment.md) と同じで、`--pos` ではタグも適用します |
| `--user-words-gate <RATIO>` | なし | `--user-words` の flip ratio による gate（`0.0..=1.0`。`segment --user-words-gate` 参照）。`--user-words` が必要です |

## メトリクス

各文について、次の 2 つのトークン列を比較します:

- **ゴールドトークン** -- ゴールドコーパスに記録された基準の分割。人手で
  アノテーションされた正解（ここでは UD GSD、UD English-EWT、UD Thai-TUD、
  UD Classical_Chinese-Kyoto、UD Vietnamese-VTB または UD Cantonese-HK ツリーバンク test 分割のトークン分割）です。評価対象の文テキストは、これらを連結して復元します
- **予測トークン** -- 復元した文テキストを `segment`（`--pos` 時は
  `segment --pos`）に与えたときにモデルが出力する分割。ユーザーが推論時に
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
| Tagged Word Precision / Recall / F1（`--pos`） | 単語メトリクスと同様だが、予測 POS タグの一致も必要 | スパンは正しいがタグが誤っている |

単語は**両端の境界がともに正しい**場合のみ正解と数えるため、単語メトリクスは
多くの場合、境界メトリクスより厳しくなります — 境界が 1 つずれるだけで、その
両側の 2 単語が不正解になります。境界メトリクスは各文の先頭（必ず単語の開始
位置）を数えないため、1 語だけの文が多いコーパスでは単語メトリクスのほうが
高くなることがあります。`Sentences` は評価対象（非空）のゴールド文数です。

## 使用例

同梱のゴールドデータ（`resources/eval/`、UD GSD、UD English-EWT、UD Thai-TUD、
UD Classical_Chinese-Kyoto、UD Vietnamese-VTB、UD French-GSD、UD Spanish-GSD、UD Portuguese-Alienista のテスト分割から変換）を使って、ドキュメントに記載の held-out の数値を再現します:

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
litsea evaluate --pos -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
```

各コマンドはメトリクスを stderr に出力します。最初のコマンドの出力は次のとおりです:

```text
Evaluation Metrics:
  Sentences: 543
  Word Precision: 97.20%
  Word Recall: 97.19%
  Word F1: 97.20%
  Boundary Precision: 98.79%
  Boundary Recall: 98.78%
  Boundary F1: 98.79%
```

`--pos`（最後のコマンド）では境界の行は出力されず、単語メトリクスの後に
タグ付き単語のメトリクスが続きます:

```text
Evaluation Metrics (POS):
  Sentences: 543
  Word Precision: 97.05%
  Word Recall: 97.18%
  Word F1: 97.11%
  Tagged Word Precision: 93.13%
  Tagged Word Recall: 93.26%
  Tagged Word F1: 93.20%
```

同じゴールドでユーザー辞書の効果を測ります — 辞書は `segment --user-words`
と全く同じように適用されるため、メトリクスはその辞書の利用者が得るものその
ものです:

```sh
litsea evaluate --user-words words.txt -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
litsea evaluate --user-words words.txt --user-words-gate 0.5 -l japanese models/japanese.model resources/eval/japanese_gsd_test.txt
```

`--pos` では、タグ付きの語（`語<TAB>UPOS`）のタグも適用されるため、タグ付きの
メトリクスでタグの効果が分かります:

```sh
litsea evaluate --pos --user-words words.txt -l japanese models/japanese_pos.model resources/eval/japanese_gsd_test_pos.txt
```

テキストに空白がある言語（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）の二段構成モデルは、空白保持コーパスで
学習しているため（issue #198）、`--pos --format tsv` を `*_pos_spaced.tsv` のゴールドに対して
実行して評価してください -- このプロトコルは、学習時と、`segment --pos` が実際に受け取る
スペース付きのテキストの双方に一致します:

```sh
litsea evaluate --pos --format tsv -l korean models/korean_pos.model resources/eval/korean_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l english models/english_pos.model resources/eval/english_ewt_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l thai models/thai_pos.model resources/eval/thai_tud_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l vietnamese models/vietnamese_pos.model resources/eval/vietnamese_vtb_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l french models/french_pos.model resources/eval/french_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l spanish models/spanish_pos.model resources/eval/spanish_gsd_test_pos_spaced.tsv
litsea evaluate --pos --format tsv -l portuguese models/portuguese_pos.model resources/eval/portuguese_alienista_test_pos_spaced.tsv
```

韓国語と英語の `*_pos.txt` のゴールドは、issue #198 以前に使っていた空白非保持の
プロトコルを測るもので、以前に公開した数値を再現するためだけに残しています
（[事前学習済みモデル](../pre-trained-models.md#english_posmodel) 参照）。
