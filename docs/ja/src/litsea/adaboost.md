# AdaBoost

`AdaBoost` 構造体は、単語境界検出のための二値分類を実装しています。

## 定義

```rust
pub struct AdaBoost {
    // private: threshold: f64, num_iterations: usize
    // (read via threshold() / num_iterations())
    // internal fields: model weights, features, instances, etc.
}
```

## コンストラクタ

### `AdaBoost::new`

```rust
pub fn new(threshold: f64, num_iterations: usize) -> Self
```

指定したハイパーパラメータで新しい AdaBoost インスタンスを作成します。

```rust
use litsea::adaboost::AdaBoost;

let mut learner = AdaBoost::new(0.01, 100);
```

### `AdaBoost::default`

`AdaBoost` は `Default` も実装しており、`AdaBoost::new(0.01, 100)` と等価です -- これはライブラリと CLI 全体で使われるデフォルトのハイパーパラメータです。

## アクセサ

### `threshold`

```rust
pub fn threshold(&self) -> f64
```

この学習器の作成時に指定した早期停止の閾値を返します。

### `num_iterations`

```rust
pub fn num_iterations(&self) -> usize
```

ブースティング反復の最大回数を返します。

## モデルの読み込み

### `load_model_from_path`

```rust
pub fn load_model_from_path(&mut self, path: &Path) -> litsea::Result<()>
```

ローカルファイルからモデルの重みを同期的に読み込みます。不正な形式のファイル（空、bias 行の欠落、bias 行や特徴量の重複、bias 行の後の重み行、非有限の重み、位置・形式が不正なまたは新しすぎる `litsea-segmentation v<N>` のバージョン行、ファイルが宣言するより新しい形式バージョンを必要とする特徴量）は `LitseaError::InvalidData` で拒否されます。ローカルファイルにはこのメソッドが推奨されます -- 非同期ランタイムは不要です。

```rust
use std::path::Path;

learner.load_model_from_path(Path::new("./models/japanese.model"))?;
```

### `load_model_from_reader`

```rust
pub fn load_model_from_reader<R: BufRead>(&mut self, reader: R) -> litsea::Result<()>
```

メモリ上のバッファや既に開いているファイルなど、任意の `BufRead` ソースからモデルの重みを読み込みます。

新規の学習器では、読み込んだモデルが現在のモデルを置き換えます。学習器がすでに特徴量やインスタンスを持っている場合（`initialize_features` や `add_instance` の後）は、読み込んだ重みを特徴名をキーとしてマージし、未知の特徴量は末尾に追加します。そのため既存のインスタンスは増分学習にそのまま使えます。インスタンスのブースティング重みは計算し直しません。エラーのときは学習器を変更しません。`load_model_from_path` と `load_model` も同じように読み込みます。

### `load_model`

```rust
pub async fn load_model(&mut self, uri: &str) -> litsea::Result<()>
```

URI からモデルの重みを読み込みます。以下の形式に対応しています:

- ローカルファイルパス: `./models/japanese.model`
- File URI: `file:///path/to/model`
- HTTP: `http://example.com/model`（`remote_model` フィーチャーが必要）
- HTTPS: `https://example.com/model`（`remote_model` フィーチャーが必要）

```rust
learner.load_model("https://example.com/model").await?;
```

### `save_model`

```rust
pub fn save_model(&self, filename: &Path) -> litsea::Result<()>
```

モデルの重みをファイルに保存します。モデルが空の場合はエラーを返します。
ファイルがバージョン行 `litsea-segmentation v<N>` で始まるのは、重みがゼロでない
特徴量のどれかが形式バージョン 2 以上を必要とするとき（`TW*` の文字 trigram、
issue #336 は 2、`QW*` の文字 4-gram、issue #343 は 3）だけで、そのときは
特徴量が必要とする最も高いバージョンを書きます。それ以外の出力はバージョン 1
の形式で、以前とバイト単位で同じです。[モデルファイル形式](../advanced/model-file-format.md#形式の仕様)を
参照してください。

### `save_model_to_writer`

```rust
pub fn save_model_to_writer<W: Write>(&self, writer: &mut W) -> litsea::Result<()>
```

`save_model` と同じテキスト形式で、任意のライターへモデルを書き込みます。`save_model` はこのメソッドに処理を委譲しています。ファイルパスを経由せずにモデルをより大きなファイルの一部として埋め込めるよう公開されています -- [二段構成モデル形式](../advanced/model-file-format.md#二段構成モデル形式litsea-two-stage)は、これを使って stage-1 の `AdaBoost` モデルを直接埋め込んでいます。ライターはフラッシュされません。モデルが空の場合はエラーを返します。

## 学習メソッド

### `initialize_features`

```rust
pub fn initialize_features(&mut self, filename: &Path) -> litsea::Result<()>
```

特徴量ファイルを読み込み、特徴量インデックスを構築します。`initialize_instances` の前に呼び出す必要があります。

### `initialize_instances`

```rust
pub fn initialize_instances(&mut self, filename: &Path) -> litsea::Result<()>
```

同じ特徴量ファイルを読み込み、ラベル付きインスタンスとその重みを初期化します。

### `initialize_features_from_str` / `initialize_instances_from_str`

```rust
pub fn initialize_features_from_str(&mut self, features: &str) -> litsea::Result<()>
pub fn initialize_instances_from_str(&mut self, features: &str) -> litsea::Result<()>
```

`initialize_features` / `initialize_instances` の in-memory 版で、特徴量ファイルの内容を受け取ります。同じ内容に対して同じ順序で呼び出してください（内容を 2 回走査します）。`Trainer::from_features` はこれらを使っています。パス版の `initialize_features`・`initialize_instances`・`load_model_from_path` は `wasm32` ではコンパイル対象外なので、そこではこれらと `load_model_from_reader` を使ってください。

### `train`

```rust
pub fn train(&mut self, running: &AtomicBool)
```

AdaBoost の学習ループを実行します。`running` を `false` に設定すると早期終了します。

### `add_instance`

```rust
pub fn add_instance(&mut self, attributes: HashSet<String>, label: i8)
```

特徴量セットとラベルを持つ単一の学習インスタンスを追加します。

## 予測

### `predict`

```rust
pub fn predict(&self, attributes: &HashSet<String>) -> i8
```

与えられた特徴量セットに対してラベルを予測します。`+1`（境界）または `-1`（非境界）を返します。

```rust
use std::collections::HashSet;

let mut attrs = HashSet::new();
attrs.insert("UW4:は".to_string());
attrs.insert("UC4:I".to_string());
// ... more features

let label = learner.predict(&attrs);
// label == 1 (boundary) or -1 (non-boundary)
```

### `bias`

```rust
pub fn bias(&self) -> f64
```

バイアス項を返します。読み込んだモデルではファイルのバイアスで、学習中は `-sum(all model weights) / 2.0` です。この値はキャッシュされるので、この呼び出しは O(1) です。

## 評価

### `metrics`

```rust
pub fn metrics(&self) -> BinaryMetrics
```

学習データに対する評価メトリクスを算出します。

## BinaryMetrics

`litsea::metrics` で定義されています（`litsea::BinaryMetrics` としても再エクスポートされます）:

```rust
pub struct BinaryMetrics {
    pub accuracy: f64,          // Accuracy in percentage
    pub precision: f64,         // Precision in percentage
    pub recall: f64,            // Recall in percentage
    pub num_instances: usize,
    pub true_positives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
    pub true_negatives: usize,
}
```
