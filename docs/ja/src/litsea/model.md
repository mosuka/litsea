# Model

`Model` は、学習で得られるモデルで、[`Segmenter`](segmenter.md) が分割に使います。
モデルが言語と種類を持つので、使うときにほかの情報は要りません。ファイルの中身は
[モデルファイル形式](../advanced/model-file-format.md)を参照してください。

## 読み書き

| 関数 | 説明 |
|----------|-------------|
| `Model::open(path)` | モデルファイルを読みます。wasm32 では使えません |
| `Model::from_bytes(bytes)` | ファイルの中身のバイト列からモデルを読みます |
| `Model::load(uri).await` | パス、`file://` のパス、`http(s)://` の URL からモデルを読みます。URL には `remote_model` フィーチャーが必要です（[リモートモデルの読み込み](../advanced/remote-model-loading.md)を参照） |
| `save(path)` | モデルファイルを書きます。すでにあるモデルは、新しいモデルが書き終わるまで残ります。wasm32 では使えません |
| `write_to(writer)` | モデルファイルの中身をライターに書きます。同じモデルからは、いつも同じバイト列ができます |
| `Model::check_destination(path)` | モデルを保存できるかを、長い学習の前に確かめます。モデルでないファイルがあればエラーになります。コーパスを間違った位置に指定した場合がほとんどだからです。wasm32 では使えません |

完全なモデルでないファイルはエラーになります（[読み込みを拒むファイル](../advanced/model-file-format.md#読み込みを拒むファイル)を参照）。
言語名を持たない Litsea 0.20 以前のモデルもエラーになります。

```rust
use std::path::Path;

use litsea::{Language, Model, ModelKind, Segmenter};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;
assert_eq!(model.language(), Language::Japanese);
assert_eq!(model.kind(), ModelKind::Pos);

let segmenter = Segmenter::new(model);
```

## モデルの中身を調べる

| メソッド | 戻り値 |
|--------|---------|
| `language()` | モデルの言語（`Language`） |
| `kind()` | `ModelKind::Segmentation`、または UPOS タグも付けるモデルなら `ModelKind::Pos` |
| `num_features()` | 語の始まりを決める特徴量の数 |
| `bias()` | その特徴量が 1 つも無い位置の点数。点数がゼロ以上の位置で語が始まる |
| `is_tag_free()` | それまでに決めた境界を読む特徴量が無いかどうか（[タグなし（pointwise）モデル](../pre-trained-models.md#タグなしpointwiseモデル)を参照） |
| `num_words()` | 品詞モデルがタグを知っている語の数 |
| `num_tagger_features()` | 語のタグを決める特徴量の数 |
| `tags()` | 学習データに無い語に、品詞モデルが付けるタグ |
| `dominance()` | 最も多いタグがこの割合以上を占める語には、分類器を使わずにそのタグを付ける。分割モデルでは `None` |

[`litsea model info`](../litsea-cli/model.md#model-info) は、これらを表示します。

## 剪定

`pruned(count)` は、分割モデルの特徴量のうち、重みの絶対値が大きい `count` 個だけを持つ
写しを返します。[`litsea model prune`](../litsea-cli/model.md#model-prune) も同じことを
します。`SegmentationOptions::prune` は、同じ特徴量を残し、それだけで学習し直します
（[剪定](../training-guide/training-models.md#剪定)を参照）。品詞モデルは剪定できません。
