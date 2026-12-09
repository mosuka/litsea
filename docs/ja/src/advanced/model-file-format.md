# モデルファイル形式

Litsea のモデルは、シンプルなプレーンテキストファイルとして保存されます。

## 形式の仕様

```text
<feature_name>\t<weight>
<feature_name>\t<weight>
...
<bias>
```

- 最終行を除く各行は、タブ文字で区切られた**特徴量名**と**重み**を含む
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

Averaged Perceptron モデルのローダーも同様に、クラス数ヘッダーを検証し、非有限な
重みを拒否します。

予測時:

```text
bias = -sum(all_model_weights) / 2.0    (cached; read once per sentence)
score = bias + sum(model[feature] for feature in input_attributes)
```

ディスク上の形式は文字列キーのまま変わっていませんが、セグメンタは文字列に対して
直接スコアリングしません: ロード時に各特徴量行がパースされ、ホットループ用の
packed `u64` 整数キーへコンパイルされます
（[予測パイプライン](../algorithm/prediction-pipeline.md#コンパイル済みスコアリングテーブル)
を参照）。セグメンタの言語では生成し得ない特徴量（例: 他言語の文字種コード）は
このコンパイルで無視されます -- 従来も入力属性にマッチし得なかったものと完全に
同じ扱いです。一方、バイアスは常にファイル内のすべての重みから計算されます。

## 二段構成モデル形式（`litsea-two-stage v1`）

二段構成モデルは、stage-1 の境界分類器、候補タグ語彙表（lexicon）、stage-2 の
単語単位タガーを、マジック行とセクションマーカーを持つ 1 つのプレーンテキスト
ファイルにまとめたものです。セクションの順序は固定です:

```text
litsea-two-stage v1
[params]
dominance\t0.99
[stage1]
<AdaBoost モデル形式: "feature\tweight" 行 + バイアス行 1 行>
[lexicon]
<surface>\t<TAG>:<count>[,<TAG>:<count>...]
[stage2]
<Averaged Perceptron モデル形式: クラス数、クラス名、重み>
```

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
  lexicon 行がタブを含むことと合わせて、内容行がセクションマーカーと衝突しない
  ことが保証されます。

この形式は**純粋に追加的**です: マジック行は AdaBoost の weight/bias 行としても
Perceptron のクラス数としても解釈できないため、既存のローダーは二段構成ファイルを
明示的なエラーで拒否し、既存のモデルファイルはこれまでどおり読み込めます。
将来の形式改訂では別のマジック行（例: `litsea-two-stage v2`）を使用し、v1 の
ローダーはそれを未対応バージョンとして拒否します。ローダーはセクションの順序、
上記の lexicon 規則、パラメータの範囲を検証し、エラーにはセクション名を付けて
報告します（例: `[stage2] section: ...`）。

## Averaged Perceptron モデル形式

単独の Averaged Perceptron 形式（クラス数の行、ソート順のクラス名、続いて
`feature\tclass\tweight` の行。[Averaged Perceptron](../algorithm/averaged-perceptron.md#モデルファイル形式)
を参照）は、`litsea train --perceptron` が書き出す形式であり、二段構成モデルの
`[stage2]` セクションに埋め込まれる形式でもあります。この形式の単独のファイルは
品詞タグ付けのモデルとしては使えません。削除された joint POS モデルと同じ形式なので、
二段構成のローダーと言語バインディングは、`litsea train --pos` で学習し直すよう
求めるエラーでこれを拒否します。バインディングはモデルの種類を 1 行目から判定します:
`litsea-two-stage` のマジック行なら二段構成モデル、整数だけの行なら単独の
Averaged Perceptron ファイル、それ以外は AdaBoost 形式として読み込みます。

## ファイルサイズ

モデルファイルのサイズは、モデルの種類と言語によって大きく異なります:

| モデル | サイズ | 特徴量 |
|-------|------|----------|
| japanese.model | 約 1.1 MB | UD Japanese-GSD |
| chinese.model | 約 2.3 MB | UD Chinese-GSD + Chinese-GSDSimp |
| korean.model | 約 86 KB | UD Korean-GSD |
| english.model | 約 125 KB | UD English-EWT |
| thai.model | 約 178 KB | UD Thai-TUD |
| japanese_pos.model | 約 5.7 MB | UD Japanese-GSD（二段構成） |
| chinese_pos.model | 約 12 MB | UD Chinese-GSD + Chinese-GSDSimp（二段構成） |
| korean_pos.model | 約 4.1 MB | UD Korean-GSD（二段構成） |
| english_pos.model | 約 3.1 MB | UD English-EWT（二段構成） |
| thai_pos.model | 約 2.3 MB | UD Thai-TUD（二段構成） |

単語分割モデル `japanese.model`・`chinese.model`・`korean.model`・`english.model`・`thai.model`（[事前学習済みモデル](../pre-trained-models.md)を参照）は約 86 KB〜2.3 MB で、アプリケーションへの直接埋め込みや HTTP 配信に十分な小ささです。二段構成モデル（`*_pos.model`）の数メガバイトに比べても小さく、後者はクラスごと・ステージごとの重みを保持するためサイズが大きくなります。

## 互換性

- モデルファイルは **UTF-8** のテキストです。特徴量名はそのまま保存され（タブと改行以外の任意の文字）、有効な UTF-8 でないファイルは読み込みに失敗します
- 形式は、通常の学習ワークフローにおいては**決定的**です: `save_model` は学習器の特徴量順で特徴量を書き出します。特徴量ファイルから初期化された学習器やディスクから読み込まれた学習器では、この順序は（`BTreeMap` により）ソートされています。一方、`add_instance()` のみで構築された学習器は挿入順で書き出します
- モデルは**前方互換性**があります。入力に含まれるがモデルにない新しい特徴量は、予測時に単純に無視されます
