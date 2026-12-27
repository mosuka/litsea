# ライブラリ API 概要

`litsea` クレートは、単語分割、品詞タグ付け、モデル学習のための Rust API を提供します。

## インストール

```toml
[dependencies]
litsea = "0.20.0"
```

`Model::open` と `Model::from_bytes` は、非同期ランタイムなしでモデルを読みます。`Model::load` は `file://` のパスや `http(s)://` の URL も読めますが、async なので、呼び出すには `tokio` などのランタイムが必要です。

URL を読むには、既定では無効な `remote_model` フィーチャーも必要です。無効のままでは `LitseaError::Unsupported` で失敗します（[リモートモデルの読み込み](advanced/remote-model-loading.md)を参照）:

```toml
[dependencies]
litsea = { version = "0.20.0", features = ["remote_model"] }
```

## モジュール構成

```mermaid
graph LR
    C["Corpus"] --> T["train"]
    T --> M["Model"]
    F["モデルファイル"] --> M
    M --> S["Segmenter"]
    U["UserDictionary"] --> S
    S --> W["語と UPOS タグ"]
    S --> E["evaluation"]
    C --> E
```

| モジュール | 主要な型 | 用途 |
|--------|--------------|---------|
| `litsea::model` | `Model`, `ModelKind` | 学習済みのモデル。読み書きと、中身の確認（[Model](litsea/model.md)を参照） |
| `litsea::segmenter` | `Segmenter`, `SegmentBuffer` | 語への分割と UPOS タグ付け。結果は所有する文字列か、アロケーションなしの範囲で返す（[Segmenter](litsea/segmenter.md)を参照） |
| `litsea::user_dictionary` | `UserDictionary` | 1 トークンとして出力する語。UPOS タグも付けられる（[ユーザー辞書](litsea/segmenter.md#ユーザー辞書)を参照） |
| `litsea::language` | `Language` | 言語と、その文字種（[Language](litsea/language.md)を参照） |
| `litsea::upos` | `Upos` | UPOS タグ（[UPOS](litsea/upos.md)を参照） |
| `litsea::corpus` | `Corpus`, `CorpusFormat` | 語に分割した文のコーパス（[コーパスと学習](litsea/train.md)を参照） |
| `litsea::train` | `segmentation`, `pos`, `adaboost` | コーパスからのモデルの学習 |
| `litsea::evaluation` | `SegmentationMetrics`, `PosMetrics` | gold コーパスによる Segmenter の採点（[評価](litsea/evaluation.md)を参照） |
| `litsea::metrics` | `BinaryMetrics`, `MulticlassMetrics`, `TwoStageMetrics` | 学習したコーパスへの当てはまりの指標 |
| `litsea::error` | `LitseaError`, `Result` | エラー型と `Result` エイリアス |

主要な型はすべてクレートルートから再エクスポートされているため、`use litsea::Segmenter;` は `use litsea::segmenter::Segmenter;` の短縮形として使えます。クレートルートには、クレートのバージョン（例: `"0.20.0"`）を返す `litsea::version()` もあります。

## クイックスタート

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

fn main() -> litsea::Result<()> {
    let model = Model::open(Path::new("./models/japanese.model"))?;
    let segmenter = Segmenter::new(model);
    let tokens = segmenter.segment("これはテストです。");

    assert_eq!(tokens, vec!["これ", "は", "テスト", "です", "。"]);
    Ok(())
}
```

## クイックスタート（品詞推定）

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

fn main() -> litsea::Result<()> {
    let model = Model::open(Path::new("./models/japanese_pos.model"))?;
    let segmenter = Segmenter::new(model);
    let tokens = segmenter.segment_with_pos("これはテストです。")?;

    for (word, pos) in &tokens {
        print!("{}/{} ", word, pos);
    }
    println!();

    Ok(())
}
```

完全な API ドキュメントは [docs.rs/litsea](https://docs.rs/litsea) で参照できます。
