# モデルファイル形式

Litsea のモデルは、シンプルなプレーンテキストファイルとして保存されます。

## 形式の仕様

```text
litsea-segmentation v<N>      <- 省略可能。N >= 2 のときだけ
<feature_name>\t<weight>
<feature_name>\t<weight>
...
<bias>
```

- 省略可能な **1 行目** `litsea-segmentation v<N>` は、ファイルが必要とするモデル形式のバージョンを宣言する。この行が無いファイルはバージョン 1 になる。`save_model` がこの行を書くのは、重みがゼロでない特徴量のどれかがバージョン 2 以上を必要とするときだけで、そのときは特徴量が必要とする最も高いバージョンを書く: `TW*` の文字 trigram 特徴量（issue #336）は 2、`QW*` の文字 4-gram 特徴量（issue #343）は 3、`SY1`〜`SY3` の音節の特徴量（issue #333）は 4、`SY4`〜`SY7`（issue #416）は 5。同梱のモデルのバージョンは、言語が使うテンプレートで決まる（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）。たとえば `classical_tibetan.model` は `litsea-segmentation v5` で、`vietnamese.model` は `litsea-segmentation v4` で、`thai.model` は `litsea-segmentation v3` で、`japanese.model` は `litsea-segmentation v2` で始まり、`chinese.model` にはバージョン行が無い
- それ以外の各行（最終行を除く）は、タブ文字で区切られた**特徴量名**と**重み**を含む
- **重みがゼロの特徴量**は、ファイルをコンパクトに保つために省略される
- **最終行**はバイアス項を単一の数値として含む

## 例

```text
BC1:IK	0.3456
BC2:KI	-0.1234
UW4:は	0.5678
UC4:I	0.2345
...
-0.0891
```

## バイアスの復元

モデルの読み込み時に、バイアスは以下の式で復元されます:

```text
bias_bucket_weight = -bias_value * 2 - sum(feature_weights)
```

バイアス行は、`save_model` が書き出すとおりファイルの最終行でなければなりません。
これにより、バイアスバケットを復元する時点ですべての特徴量の重みを読み終えており、
モデルのバイアスはバイアス行の値と等しくなります。

## バリデーション

ローダーは、不正な形式のファイルを黙って読み込まず、明示的なエラーとして拒否します:

- **空のファイル**
- どこかに**空行**を含むファイル
- **バイアス行を持たない**ファイル（ダウンロードの途中切断やコピーの中断で
  典型的に発生する症状）
- バイアス行が **2 行以上**あるファイル
- **バイアス行の後に重み行**があるファイル（バイアス行は最終行でなければならない）
- **重複した**特徴量行
- **非有限（non-finite）**な重みまたはバイアス値（`NaN`、`inf`、`-inf`）。これらは
  放置するとすべてのスコア比較を汚染してしまいます
- 1 行目以外にある、形式が不正な（`N >= 1` を数字で書いた
  `litsea-segmentation v<N>` でなければならない）、またはこの litsea が読める
  より新しいバージョンを宣言する**バージョン行**。エラーはそのバージョンを示し、
  litsea の更新を求めます
- **ファイルが宣言するより新しい形式バージョン**を必要とする特徴量（例: バージョン
  行の無いファイルにある `TW*` 行や、`v2` を宣言するファイルにある `QW*` 行）。
  エラーはその特徴量と行を示します。バージョン行を書き忘れた書き手は、古い
  エンジンがそれらの特徴量なしで読み込んでしまうファイルを作る代わりに、ここで
  検出されます

Averaged Perceptron モデルのローダーも同様に、クラス数ヘッダーを検証し、非有限な
重みを拒否します。

予測時:

```text
bias = -sum(all_model_weights) / 2.0    (cached; read once per sentence)
score = bias + sum(model[feature] for feature in input_attributes)
```

ディスク上の形式は文字列キーのまま変わっていませんが、セグメンタは文字列に対して
直接スコアリングしません: ロード時に各特徴量行がパースされて packed 整数キー
（テンプレート ID とスロットの値）になり、ホットループのテーブルへコンパイル
されます（[予測パイプライン](../algorithm/prediction-pipeline.md#コンパイル済みスコアリングテーブル)
を参照）。セグメンタの言語では生成し得ない特徴量（例: 他言語の文字種コード）は
このコンパイルで無視されます -- 従来も入力属性にマッチし得なかったものと完全に
同じ扱いです。一方、バイアスは常にファイル内のすべての重みから計算されます。

## 二段構成モデル形式（`litsea-two-stage`）

二段構成モデルは、stage-1 の境界分類器、候補タグ語彙表（lexicon）、stage-2 の
単語単位タガーを、マジック行とセクションマーカーを持つ 1 つのプレーンテキスト
ファイルにまとめたものです。セクションの順序は固定です:

```text
litsea-two-stage v<N>
[params]
dominance\t0.99
[stage1]
<AdaBoost モデル形式: 省略可能な "litsea-segmentation v<N>" 行、
 "feature\tweight" 行 + バイアス行 1 行>
[lexicon]
<surface>\t<TAG>:<count>[,<TAG>:<count>...]
[stage2]
<Averaged Perceptron モデル形式: クラス数、クラス名、重み>
```

- マジック行の `<N>` は、`[stage1]` セクションが必要とする形式バージョンです:
  stage 1 に `SY4`〜`SY7` 特徴量があるとき（同梱の `classical_tibetan_pos.model` が
  そうです）は `v5`、それらが無く `SY*` 特徴量があるとき（`vietnamese_pos.model` がそうです）は
  `v4`、`SY*` 特徴量が無く `QW*` 特徴量があるとき（`thai_pos.model` がそうです）は
  `v3`、そのどちらも無く `TW*` 特徴量があるとき（`japanese_pos.model` が
  そうです）は `v2`、それ以外（`chinese_pos.model` がそうです）は `v1` です。これは `[stage1]` セクションのバージョン行と等しく、バージョン行は
  1 より大きいバージョンのときだけ書かれます。
- `[stage1]` と `[stage2]` セクションには、上で説明した既存の形式がそのまま
  埋め込まれ、既存のローダーで解析されます。
- `[lexicon]` の各行は、単語表層を学習コーパスで観測された UPOS タグと出現数に
  対応付けます。出現数の多い順（同数はタグ名の昇順）に並びます。表層はタブと
  改行を除く任意の文字を含むことができ、trim されないため、空白トークンも
  表現できます。
- `[params]` セクションは省略可能です。唯一のキー `dominance` は分類器スキップの
  閾値で、範囲は `(0.5, 1.0]` です: 既知の表層のうち最頻タグが学習時の出現の
  この割合以上を占めるものは、stage-2 分類器を呼ばずにタグ付けされます。
  セクションが無い場合の既定値は `0.99` です。
- stage-2 のクラス名は有効な UPOS タグでなければなりません。すべての重み行と
  lexicon 行がタブを含むこと、stage-1 のバージョン行が `litsea-segmentation`
  で始まることと合わせて、内容行がセクションマーカーと衝突しないことが
  保証されます。

この形式は**純粋に追加的**です: マジック行は AdaBoost の weight/bias 行としても
Perceptron のクラス数としても解釈できないため、既存のローダーは二段構成ファイルを
明示的なエラーで拒否し、既存のモデルファイルはこれまでどおり読み込めます。
ローダーは、読める最新のバージョンまでのマジック行を受け付け、それより新しい
ものは未対応バージョンとして拒否します。litsea 0.16.0 以前が読めるのは `v1`
だけです。マジック行が宣言するより新しいバージョンを必要とする `[stage1]`
セクションも拒否します。ローダーはセクションの順序、上記の lexicon 規則、
パラメータの範囲を検証し、エラーにはセクション名を付けて報告します
（例: `[stage2] section: ...`）。

## Averaged Perceptron モデル形式

単独の Averaged Perceptron 形式（クラス数の行、ソート順のクラス名、続いて
`feature\tclass\tweight` の行。[Averaged Perceptron](../algorithm/averaged-perceptron.md#モデルファイル形式)
を参照）は、`litsea train --perceptron` が書き出す形式であり、二段構成モデルの
`[stage2]` セクションに埋め込まれる形式でもあります。この形式の単独のファイルは
品詞タグ付けのモデルとしては使えません。削除された joint POS モデルと同じ形式なので、
二段構成のローダーと言語バインディングは、`litsea train --pos` で学習し直すよう
求めるエラーでこれを拒否します。バインディングはモデルの種類を 1 行目から判定します:
`litsea-two-stage` のマジック行なら二段構成モデル、整数だけの行なら単独の
Averaged Perceptron ファイル、それ以外（`litsea-segmentation` のバージョン行を
含む）は AdaBoost 形式として読み込みます。

## ファイルサイズ

モデルファイルのサイズは、モデルの種類と言語によって大きく異なります:

| モデル | サイズ | 特徴量 |
|-------|------|----------|
| japanese.model | 約 2.5 MB | UD Japanese-GSD |
| chinese.model | 約 2.3 MB | UD Chinese-GSD + Chinese-GSDSimp |
| korean.model | 約 85 KB | UD Korean-GSD |
| english.model | 約 265 KB | UD English-EWT |
| thai.model | 約 1.2 MB | UD Thai-TUD |
| classical_chinese.model | 約 1.2 MB | UD Classical_Chinese-Kyoto |
| vietnamese.model | 約 729 KB | UD Vietnamese-VTB |
| cantonese.model | 約 3.7 MB | UD Cantonese-HK + Chinese-GSD |
| lao.model | 約 3.1 MB | HVULao_NLP |
| french.model | 約 263 KB | UD French-GSD + French-ParisStories + French-Rhapsodie |
| classical_tibetan.model | 約 3.7 MB | Tibetan in Digital Communication |
| spanish.model | 約 206 KB | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model | 約 402 KB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista |
| japanese_pos.model | 約 8.2 MB | UD Japanese-GSD（二段構成） |
| chinese_pos.model | 約 12 MB | UD Chinese-GSD + Chinese-GSDSimp（二段構成） |
| korean_pos.model | 約 4.1 MB | UD Korean-GSD（二段構成） |
| english_pos.model | 約 3.4 MB | UD English-EWT（二段構成） |
| thai_pos.model | 約 4.3 MB | UD Thai-TUD（二段構成） |
| classical_chinese_pos.model | 約 5.8 MB | UD Classical_Chinese-Kyoto（二段構成） |
| vietnamese_pos.model | 約 2.5 MB | UD Vietnamese-VTB（二段構成） |
| cantonese_pos.model | 約 15.6 MB | UD Cantonese-HK + Chinese-GSD（二段構成） |
| lao_pos.model | 約 5.7 MB | HVULao_NLP（二段構成） |
| french_pos.model | 約 4.8 MB | UD French-GSD + French-ParisStories + French-Rhapsodie（二段構成） |
| classical_tibetan_pos.model | 約 6.7 MB | Tibetan in Digital Communication（二段構成） |
| spanish_pos.model | 約 6.1 MB | UD Spanish-AnCora + Spanish-GSD（二段構成） |
| portuguese_pos.model | 約 5.2 MB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista（二段構成） |

単語分割モデル（`<language>.model`。[事前学習済みモデル](../pre-trained-models.md)を参照）は約 85 KB〜3.7 MB で、アプリケーションへの直接埋め込みや HTTP 配信に十分な小ささです。二段構成モデル（`*_pos.model`）の数メガバイトに比べても小さく、後者はクラスごと・ステージごとの重みを保持するためサイズが大きくなります。

## 互換性

- モデルファイルは **UTF-8** のテキストです。特徴量名はそのまま保存され（タブと改行以外の任意の文字）、有効な UTF-8 でないファイルは読み込みに失敗します
- 形式は、通常の学習ワークフローにおいては**決定的**です: `save_model` は学習器の特徴量順で特徴量を書き出します。特徴量ファイルから初期化された学習器やディスクから読み込まれた学習器では、この順序は（`BTreeMap` により）ソートされています。一方、`add_instance()` のみで構築された学習器は挿入順で書き出します
- モデルは**前方互換性**があります。入力に含まれるがモデルにない新しい特徴量は、予測時に単純に無視されます
- `TW*` 特徴量（形式バージョン 2、issue #336）、`QW*` 特徴量（形式バージョン 3、issue #343）、`SY*` 特徴量（形式バージョン 4、issue #333）を持つモデルは、0.16.0 より新しい litsea を必要とします。litsea 0.16.0 以前は、それらの特徴量なしで読み込むのではなく拒否します: 単語分割モデルは `Invalid bias at line 1`（バージョン行が数値でないため）、二段構成モデルは `unsupported two-stage model version: 'litsea-two-stage v2'`（または `v3`、`v4`）で失敗します。同梱の `chinese.model` や `korean.model` のようにいずれも持たないモデルはバージョン 1 のままで、どちらでも読み込めます
- `SY4`〜`SY7` 特徴量（形式バージョン 5、issue #416）を持つモデル（同梱の `classical_tibetan.model` など）は、0.20.0 より新しい litsea を必要とします。0.17.0〜0.20.0 はバージョンを示すエラーで拒否し、それより前は上と同じように拒否します
