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

    let segmenter = Segmenter::new(model);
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
| `train::segmentation(language, corpus, options, running, after_epoch)` | `(Model, MulticlassMetrics)`: 分割モデル。Averaged Perceptron で学習します | `SegmentationOptions`: `epochs`、`tag_free`、`prune` |
| `train::pos(language, corpus, options, running, after_epoch)` | `(Model, TwoStageMetrics)`: UPOS タグも付けるモデル。タグ付きのコーパスが必要です | `PosOptions`: `epochs`、`feature_set`、`dominance` |
| `train::adaboost(language, corpus, options, base, running)` | `(Model, BinaryMetrics)`: ブースティングで学習した分割モデル。`base`（同じ方法で学習したモデル）があれば、その続きから学習します | `AdaBoostOptions`: `iterations`、`threshold`、`tag_free` |

オプションの既定値は、コマンドラインと同じです。

- `running` は `AtomicBool` です。別のスレッドやシグナルハンドラーが `false` にすると、
  学習を終え、その時点のモデルを返します。まだ何も学習していなければ、
  `LitseaError::NothingLearned` を返します。`train::pos` のモデルでは、2 つの段の
  両方が何かを学習している必要があります
- `after_epoch` は、エポックごとに、1 から数えたエポックの番号と、そのエポック数で学習した
  ときにできるモデルを受け取ります。学習に使わないコーパスで採点すれば、`epochs` を選べます。
  時間がかかるので、要らなければ `None` を渡してください。エラーを返すと、学習を終えます
- `SegmentationOptions::prune` を指定すると、残した特徴量だけで、同じエポック数の 2 回目の
  学習をします。`after_epoch` は、2 回目の学習のエポックでだけ呼ばれます
- 指標は、モデルの、コーパスに対する値です

これらの関数はファイルに触れないので、`wasm32-unknown-unknown` でも使えます。モデルは
`Model::save` でファイルに書きます。長い学習の前に、書けるかどうかを
`Model::check_destination` で確かめられます（[Model](model.md#読み書き)を参照）。

## タガーの特徴量

`PosOptions::feature_set` は `TwoStageFeatureSet` で、23 個の
[テンプレート](../algorithm/feature-extraction.md)のうち、品詞モデルのタガーの学習に
どれを使うかを選びます。語の始まりはタガーが決めるのではないので、分割の結果は 3 つとも
同じです。変わるのは、タグの質と速さだけです
（[stage-2 特徴量セットの選び方](../algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)を参照）。

| 特徴量セット | 特徴量 |
|-------------|----------|
| `Fast`（既定値） | 語、その長さ、先頭と末尾の文字の文字種、前後の文字とその文字種、2 文字の接頭辞と接尾辞 |
| `Balanced` | `Fast` の特徴量に、先頭と末尾の文字と、語全体の文字種の並びを加えたもの |
| `Full` | 23 個すべて |

名前は大文字と小文字を区別せずに読めます（`"full".parse()?`）。ほかの名前は
`ParseTwoStageFeatureSetError` になります。列挙型には `#[non_exhaustive]` が付いているので、
`match` にはワイルドカードの腕が必要です。
