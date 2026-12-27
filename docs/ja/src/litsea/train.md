# コーパスと学習

モジュール `litsea::corpus` と `litsea::train` は、1 回の呼び出しでコーパスからモデルを
学習します。[`litsea train`](../litsea-cli/train.md) も、これを使っています。

## 使用例

```rust
use std::sync::atomic::AtomicBool;

use litsea::train::{self, SegmentationOptions};
use litsea::{Corpus, Language, Segmenter};

fn main() -> litsea::Result<()> {
    let corpus = Corpus::parse("これ は テスト です\nそれ は ペン です\n", None)?;
    let options = SegmentationOptions {
        epochs: 20,
        ..SegmentationOptions::default()
    };
    let (model, metrics) = train::segmentation(
        Language::Japanese,
        &corpus,
        &options,
        &AtomicBool::new(true),
        None,
    )?;
    println!("Accuracy: {:.2}%", metrics.accuracy);

    let segmenter = Segmenter::with_learner(Language::Japanese, model);
    assert_eq!(segmenter.segment("これはペンです"), ["これ", "は", "ペン", "です"]);
    Ok(())
}
```

## Corpus

`Corpus` は、語に分割した文を 1 行に 1 つずつ並べたテキストです。形式は
[コーパスの形式](../litsea-cli/train.md#コーパスの形式)を参照してください。

| メソッド | 説明 |
|--------|-------------|
| `Corpus::parse(text, format)` | コーパスを読みます。`format` は `Some(CorpusFormat::Space)`、`Some(CorpusFormat::Tsv)`、またはテキストから判定する `None` です。形式に合わない行があれば、その行を示すエラーになります |
| `Corpus::read(paths, format)` | コーパスのファイルを 1 つのコーパスとして読みます。`format` は `parse` と同じで、すべてのファイルに効きます。エラーはファイル名を示します。wasm32 では使えません |
| `append(other)` | 別のコーパスの文を後ろに加えます。形式は違っていてもかまいません |
| `is_tagged()` | すべての語に UPOS タグがあるかどうか |
| `sentences()` | 文を順に返します。1 文は `Vec<CorpusWord>`、つまり語とタグの組 `(&str, Option<Upos>)` の並びです |

## 学習の関数

| 関数 | 戻り値 | オプション |
|----------|---------|---------|
| `train::segmentation(language, corpus, options, running, after_epoch)` | `(AdaBoost, MulticlassMetrics)`: 分割モデル。Averaged Perceptron で学習します | `SegmentationOptions`: `epochs`、`tag_free`、`prune` |
| `train::pos(language, corpus, options, running, after_epoch)` | `(TwoStageLearner, TwoStageMetrics)`: UPOS タグも付けるモデル。タグ付きのコーパスが必要です | `PosOptions`: `epochs`、`feature_set`、`dominance` |
| `train::adaboost(language, corpus, options, base, running)` | `(AdaBoost, BinaryMetrics)`: ブースティングで学習した分割モデル。`base`（同じ方法で学習したモデル）があれば、その続きから学習します | `AdaBoostOptions`: `iterations`、`threshold`、`tag_free` |

オプションの既定値は、コマンドラインと同じです。

- `running` は `AtomicBool` です。別のスレッドやシグナルハンドラーが `false` にすると、
  学習を終え、その時点のモデルを返します。まだ何も学習していなければ、
  `LitseaError::NothingLearned` を返します。`train::pos` のモデルでは、2 つの段の
  両方が何かを学習している必要があります
- `after_epoch` は、エポックごとに、1 から数えたエポックの番号と、そのエポック数で学習した
  ときにできるモデルを受け取ります。学習に使わないコーパスで採点すれば、`epochs` を選べます。
  時間がかかるので、要らなければ `None` を渡してください。エラーを返すと、学習を終えます
- 指標は、剪定の前のモデルの、コーパスに対する値です

モデルは `save_model(path)` か `save_model_to_writer(writer)` で保存します。これらの関数は
ファイルに触れないので、`wasm32-unknown-unknown` でも使えます。

モジュール `litsea::model_file`（wasm32 では使えません）は、`litsea train` のように長い学習を
行うプログラムのためのものです。`check(path)` は、モデルを書き出せるかを学習の前に確かめます。
`write(path, model)` は、すでにあるモデルを、新しいモデルが書き終わるまで残します。

## 剪定

`AdaBoost::pruned(count)` は、分割モデルの特徴量のうち、重みの絶対値が大きい `count` 個だけを
持つ写しを返します。`SegmentationOptions::prune` と
[`litsea model prune`](../litsea-cli/model.md#model-prune) も同じことをします。
`AdaBoost::num_features()` と `AdaBoost::is_tag_free()` で、モデルの中身を調べられます。
