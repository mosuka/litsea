# 評価

セグメンテーションおよび品詞タグ付けの held-out 品質評価
（`litsea::evaluation`）です。
[`litsea evaluate`](../litsea-cli/evaluate.md) サブコマンドの背後にある
ライブラリ API です。gold コーパスは、学習と同じ [`Corpus`](train.md#corpus) です。

## メトリクス型

```rust
pub struct SegmentationMetrics {
    pub word_precision: f64,     // %
    pub word_recall: f64,        // %
    pub word_f1: f64,            // %
    pub boundary_precision: f64, // %
    pub boundary_recall: f64,    // %
    pub boundary_f1: f64,        // %
    pub sentences: usize,
    pub gold_words: usize,
    pub predicted_words: usize,
}

pub struct PosMetrics {
    pub segmentation: SegmentationMetrics,
    pub tagged_precision: f64, // %: span and tag both match
    pub tagged_recall: f64,    // %
    pub tagged_f1: f64,        // %
}
```

いずれの型もクレートルートで再エクスポートされています。トークンは、
ゴールドトークンを連結した文字列上の文字オフセットスパンの完全一致で
対応付けます。空白のみのトークンはスコア計算から除外されます（韓国語や英語のように
テキストに空白がある言語の空白保持プロトコル。空白を使わずに表記される言語では no-op です）。
単語のメトリクスはスパンの完全一致を数えます。境界のメトリクスは、文頭
（オフセット 0）を除く各トークンの開始オフセットをスコアリングします。
`gold_words` と `predicted_words` は空白以外のトークンだけを数えます。分母が
0 の百分率は `0.0` になり、適合率と再現率がともに 0 の F1 も `0.0` になります。

## 関数

### `evaluate_segmentation`

```rust
pub fn evaluate_segmentation(segmenter: &Segmenter, gold: &Corpus) -> SegmentationMetrics
```

gold の各文の語をつなげたものを [`Segmenter::segment`](segmenter.md#segment) で分割し、
その結果を採点します。コーパスにタグがあっても使いません。

### `evaluate_pos`

```rust
pub fn evaluate_pos(segmenter: &Segmenter, gold: &Corpus) -> litsea::Result<PosMetrics>
```

`evaluate_segmentation` と同様ですが、[`Segmenter::segment_with_pos`](segmenter.md#segment_with_pos) を
実行し、タグ付き単語も追加でスコアリングします。Segmenter のモデルが分割モデルなら
`LitseaError::PosUnavailable` を、コーパスにタグが無ければ `LitseaError::InvalidInput` を
返します。

## 使用例

```rust
use std::path::Path;

use litsea::evaluation::evaluate_segmentation;
use litsea::{Corpus, Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese.model"))?);
let gold = Corpus::read(&["./resources/eval/japanese_gsd_test.tsv"], None)?;
let metrics = evaluate_segmentation(&segmenter, &gold);
println!("word F1: {:.2}%", metrics.word_f1);
```
