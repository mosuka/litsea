# Library API Overview

The `litsea` crate provides a Rust API for word segmentation, POS tagging, and model training.

## Installation

```toml
[dependencies]
litsea = "0.20.0"
```

`Model::open` and `Model::from_bytes` read a model without an async runtime. `Model::load` also takes a `file://` path or an `http(s)://` URL, and is async, so calling it needs a runtime such as `tokio`.

URLs need the `remote_model` feature, which is off by default; without it, they fail with `LitseaError::Unsupported` (see [Remote Model Loading](advanced/remote-model-loading.md)):

```toml
[dependencies]
litsea = { version = "0.20.0", features = ["remote_model"] }
```

## Module Map

```mermaid
graph LR
    C["Corpus"] --> T["train"]
    T --> M["Model"]
    F["model file"] --> M
    M --> S["Segmenter"]
    U["UserDictionary"] --> S
    S --> W["words and UPOS tags"]
    S --> E["evaluation"]
    C --> E
```

| Module | Primary Types | Purpose |
|--------|--------------|---------|
| `litsea::model` | `Model`, `ModelKind` | A trained model: reading, writing and looking into it (see [Model](litsea/model.md)) |
| `litsea::segmenter` | `Segmenter`, `SegmentBuffer` | Finding the words and their UPOS tags, as owned strings or without allocations (see [Segmenter](litsea/segmenter.md)) |
| `litsea::user_dictionary` | `UserDictionary` | Words that are to be single tokens, optionally with a UPOS tag (see [User Dictionary](litsea/segmenter.md#user-dictionary)) |
| `litsea::language` | `Language` | The languages and their character types (see [Language](litsea/language.md)) |
| `litsea::upos` | `Upos` | The UPOS tags (see [UPOS](litsea/upos.md)) |
| `litsea::corpus` | `Corpus`, `CorpusFormat` | Corpora of segmented sentences (see [Corpus and Training](litsea/train.md)) |
| `litsea::train` | `segmentation`, `pos`, `adaboost` | Training a model from a corpus |
| `litsea::evaluation` | `SegmentationMetrics`, `PosMetrics` | Scoring a segmenter on a gold corpus (see [Evaluation](litsea/evaluation.md)) |
| `litsea::metrics` | `BinaryMetrics`, `MulticlassMetrics`, `TwoStageMetrics` | How well a training fits its corpus |
| `litsea::error` | `LitseaError`, `Result` | Error type and result alias |

All primary types are also re-exported at the crate root, so `use litsea::Segmenter;` works as a shorthand for `use litsea::segmenter::Segmenter;`. The crate root also provides `litsea::version()`, which returns the crate version (for example `"0.20.0"`).

## Quick Example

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

## Quick Example (POS Tagging)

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

Full API documentation is available on [docs.rs/litsea](https://docs.rs/litsea).
