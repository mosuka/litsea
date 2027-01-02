# モジュール設計

`litsea` ライブラリクレートは、それぞれ明確な責務を持つモジュールで構成されています。

## モジュール依存関係グラフ

矢印 `A --> B` は、モジュール `B` がテスト以外のコードでモジュール `A` を使うことを表します。（非公開）と付いたモジュールは、`lib.rs` で `pub` になっていません。

```mermaid
graph TD
    language["language.rs<br/>文字種分類"]
    segmenter["segmenter.rs<br/>分割 + 品詞付与"]
    model["model.rs<br/>モデルとファイル形式"]
    corpus["corpus.rs<br/>分割済みの文のコーパス"]
    train["train.rs<br/>コーパスからの学習"]
    evaluation["evaluation.rs<br/>held-out 品質指標"]
    metrics["metrics.rs<br/>評価指標（in-sample）"]
    user_dictionary["user_dictionary.rs<br/>ユーザー辞書"]
    upos["upos.rs<br/>UPOS タグ"]
    error["error.rs<br/>LitseaError / Result"]
    adaboost["adaboost.rs（非公開）<br/>AdaBoost の学習器"]
    perceptron["perceptron.rs（非公開）<br/>Averaged Perceptron の学習器"]
    features["features.rs（非公開）<br/>学習用の境界の特徴量"]
    word_features["word_features.rs（非公開）<br/>タガーの特徴量"]
    packed_model["packed_model.rs（非公開）<br/>特徴テンプレート + packed 境界テーブル"]
    packed_two_stage["packed_two_stage.rs（非公開）<br/>packed タグ付けテーブル"]
    model_io["model_io.rs（非公開）<br/>パスや URL の読み込み"]
    model_file["model_file.rs（非公開）<br/>モデルファイルの書き出し"]
    normalize["normalize.rs（非公開）<br/>入力の正規化"]
    syllable["syllable.rs（非公開）<br/>境界の前後の音節"]
    whole_word["whole_word.rs（非公開）<br/>境界を中に含む文字列"]
    known_words["known_words.rs（非公開）<br/>その文字列の部分が語かどうか"]
    trie["trie.rs（非公開）<br/>語の集合"]

    metrics --> adaboost
    model --> adaboost
    error --> corpus
    language --> corpus
    normalize --> corpus
    upos --> corpus
    corpus --> evaluation
    error --> evaluation
    segmenter --> evaluation
    language --> features
    packed_model --> features
    syllable --> features
    whole_word --> features
    normalize --> language
    packed_model --> language
    syllable --> language
    error --> model
    language --> model
    model_file --> model
    model_io --> model
    packed_model --> model
    upos --> model
    word_features --> model
    error --> model_file
    model --> model_file
    error --> model_io
    syllable --> normalize
    language --> packed_model
    model --> packed_model
    syllable --> packed_model
    whole_word --> packed_model
    language --> packed_two_stage
    model --> packed_two_stage
    upos --> packed_two_stage
    word_features --> packed_two_stage
    metrics --> perceptron
    error --> segmenter
    features --> segmenter
    language --> segmenter
    model --> segmenter
    normalize --> segmenter
    packed_model --> segmenter
    packed_two_stage --> segmenter
    syllable --> segmenter
    upos --> segmenter
    user_dictionary --> segmenter
    packed_model --> syllable
    adaboost --> train
    corpus --> train
    error --> train
    features --> train
    language --> train
    metrics --> train
    model --> train
    packed_model --> train
    perceptron --> train
    upos --> train
    word_features --> train
    error --> user_dictionary
    normalize --> user_dictionary
    upos --> user_dictionary
    language --> whole_word
    syllable --> whole_word
    language --> word_features
```

## モジュール詳細

### `language.rs` -- 言語定義

`Language` enum と文字種分類を定義します。

- **`Language`** -- `Japanese` など、言語ごとのバリアントを持つ enum（[サポート言語](../language-support/overview.md#サポート言語)を参照）
  - `FromStr` を実装（`"japanese"` のような名前か、`"ja"` のようなコードをパース）
  - `Display` を実装（小文字名を出力）
  - `char_type(c: char) -> &'static str` -- 非公開の `char_type_id()` が返す数値の type id に対するテーブル参照として文字を分類します。`char_type_id()` は、U+FFFF 以下の文字では言語ごとの 64 KiB の表を読み、それ以外では言語別関数（`japanese_char_type_id` など）にディスパッチします。各関数は文字範囲に対する `match` として実装されています（正規表現不使用）。表は、その言語の最初の参照のときに同じ関数から作ります。言語別関数は、共通の `"P"`/`"A"`/`"N"` クラス用の `punct_latin_digit()` ヘルパーを共有します。

言語ごとに違うものは、`language/` の下の非公開モジュールにあります（issue #484）。

- `spec.rs` -- 言語の設定の型 `LanguageSpec`: 名前とコード、種別コードと分類関数、テンプレートのグループ、空白とユーザー辞書の語の扱い。既定値はありません
- `char_class.rs` -- 全言語に共通のクラス
- 1 言語につき 1 ファイル（`japanese.rs`・`chinese.rs` など） -- その言語の `SPEC` と選んだ理由、（ほかの言語と共有しない場合は）分類関数、テスト

`Language::spec()` は網羅的な `match` 1 つでバリアントを設定に対応付け、`Language::ALL` は `Display`・`FromStr`・エラーメッセージのために言語を並べます。

### `segmenter.rs` -- 単語分割と品詞付与

主要なユーザー向けモジュールです。

- **`Segmenter`** -- `Model` からコンパイルしたテーブルと、その言語、オプションの `UserDictionary`（issue #263）を保持する。分割しても変化しないので、スレッド間で共有できる
  - `new(model)` -- モデルの重みを `packed_model.rs` のテーブルへコンパイルする。品詞モデルなら `packed_two_stage.rs` のテーブルも作る
  - `language()` / `kind()` -- モデルの言語と種類
  - `with_user_dictionary(dictionary)` / `set_user_dictionary(dictionary)` / `user_dictionary()` -- `UserDictionary` を付ける（ビルダー形式）、設定・解除する（`Option<UserDictionary>`）、取り出す。辞書の語は `segment()`・`segment_into()`・`segment_with_pos()` で 1 トークンとして出力され、タグ付きの語は `segment_with_pos()` で登録したタグになる
  - `segment(sentence)` -- テキストを単語に分割し `Vec<String>` を返す
  - `segment_into(sentence, buf)` -- アロケーションフリー版（#184）: 再利用可能な `SegmentBuffer` から借用したトークンのバイト範囲を返す
  - `segment_with_pos(sentence)` -- 分割と品詞付与を行い `Result<Vec<(String, Upos)>>` を返す（分割モデルでは `PosUnavailable`）
  - `char_type(ch)` -- 1文字を種別コードに分類

### `model.rs` -- モデルとファイル形式

- **`Model`** -- 学習で得られ、`Segmenter` が分割に使うもの。言語、語の始まりを決める重み（`model/boundary.rs`）、品詞モデルならタガー（`model/tagger.rs`）を持つ。`open(path)`・`load(uri)`（async）・`from_bytes(bytes)` で読み、`save(path)`・`write_to(writer)` で書く。`pruned(count)` は小さい重みを除き、`language()`・`kind()`・`num_features()` などは中身を返す（[Model](../litsea/model.md)を参照）
- **`ModelKind`** -- `Segmentation` か `Pos`

[ファイル形式](../advanced/model-file-format.md)の読み書きも、このモジュールが行います。言語が使わない特徴量があれば読み込みを拒むので、重みの一部を欠いたまま採点することはありません。

### `user_dictionary.rs` -- ユーザー辞書

セグメンターが必ず 1 トークンとして出力する語（issue #263）を保持します。語には品詞付与用の UPOS タグを付けることもできます（issue #264）。

- **`UserDictionary`** -- 登録語の集合（トライで保持）。登録語の出現はちょうど 1 トークンになる。重なる出現は最左最長で解決する。語とテキストは Unicode の NFC で照合し、大文字と小文字は区別する
  - `new()` / `from_words(words)` -- 空の辞書を作成する、またはイテレーターの 2 文字以上の語をすべて持つ辞書を作成する
  - `add(word)` -- 2 文字以上の語を登録する（1 文字の語は保存しない）
  - `add_with_pos(word, pos)` -- `segment_with_pos()` がその語のトークンに付ける `Upos` タグとともに登録する。1 文字の語は、境界を変えないタグ専用のエントリになる（issue #276）
  - `contains(word)` / `pos(word)` / `len()` / `is_empty()` -- 辞書を照会する
  - `set_gate(gate)` / `gate()` -- `0.0..=1.0` の任意の flip-ratio ゲート。出現が覆すモデルのマージンの割合がゲート以下のときだけ、その出現を適用する（ゲートなしでは、すべての出現を適用する）

### `upos.rs` -- Universal POS タグ

- **`Upos`** -- Universal Dependencies の17品詞タグ（`NOUN`、`VERB`、...）

### `corpus.rs` -- コーパス

- **`Corpus`** -- 語に分割した文のテキスト。UPOS タグの有無はどちらでもよい。`read(paths, format)` がファイルから（wasm32 では使えない）、`parse(text, format)` が文字列から読み、語の区切りとタグの有無を判定する。ほかに `append(other)`、`is_tagged()`、`sentences()`
- **`CorpusFormat`** -- 語の区切り: `Space` か `Tsv`

### `train.rs` -- コーパスからの学習

1 回の呼び出しで、`Corpus` から完成したモデルを作る（issue #504。[コーパスと学習](../litsea/train.md)を参照）。はじめに、コーパスを Segmenter が文を読むときの形にする（issue #548）。特徴量はファイルを経ずに学習器へ渡す。CLI の `litsea train` の実体。

- **`segmentation(...)`** -- 2 クラスの Averaged Perceptron を学習し、特徴量ごとの 2 つの重みを 1 つに畳み込む
- **`pos(...)`** -- 品詞モデルの境界の重みとタガーを学習する
- **`adaboost(...)`** -- ブースティングで分割モデルを学習する。別のモデルの続きからも学習できる
- **`TwoStageFeatureSet`** -- 品詞モデルのタガーの学習に使う特徴量（`Fast`・`Balanced`・`Full`）

### `error.rs` -- エラー処理

- **`LitseaError`** -- エラー enum（`Io`・`InvalidData`・`InvalidInput`・`Unsupported`・`NothingLearned`・`PosUnavailable`、`remote_model` フィーチャー時は `Download` も）。`#[non_exhaustive]` が付与されているため、外部の `match` 式にはワイルドカードアームが必要です
- **`Result<T>`** -- すべての失敗しうるAPIが使うエイリアス

### `metrics.rs` -- 評価指標

- **`BinaryMetrics`** -- 正解率・適合率・再現率・混同行列（`train::adaboost`）
- **`MulticlassMetrics`** -- 正解率とマクロ平均適合率/再現率（`train::segmentation`）
- **`TwoStageMetrics`** -- 品詞モデルのステージごとの `MulticlassMetrics`（`stage1`・`stage2`）

### `evaluation.rs` -- held-out 評価指標

`metrics.rs` が in-sample 品質（`train` が出力する、学習データそのもので測った指標）を報告するのに対し、このモジュールは held-out 品質を計算します: 文字オフセットのスパンを使って `Segmenter` の出力を gold の `Corpus` と比較するため、文中の他の箇所のトークン化の違いに関わらず、予測トークンと gold トークンを正確に対応付けられます。

- **`SegmentationMetrics`** -- 単語分割の単語/境界の適合率・再現率・F1。`evaluate_segmentation(segmenter, gold)` が生成
- **`PosMetrics`** -- `SegmentationMetrics` に加え、タグ付き単語の適合率・再現率・F1 を保持。`evaluate_pos(segmenter, gold)` が生成（分割モデルやタグの無いコーパスではエラー）
- CLI の `litsea evaluate` サブコマンドを支える

### `adaboost.rs` -- AdaBoost の学習器（非公開）

境界モデルの特徴量に対するブースティングです。ラウンドごとに、語を最もよく分ける特徴量を 1 つ選びます（[AdaBoost](../algorithm/adaboost.md)を参照）。`train::adaboost` がインスタンスを渡し、重みを受け取ります。

### `perceptron.rs` -- Averaged Perceptron の学習器（非公開）

`train::segmentation` と、`train::pos` の両方のステージが使う多クラスの学習器です（[Averaged Perceptron](../algorithm/averaged-perceptron.md)を参照）。特徴量には種類ごとに番号を付け、学習のインスタンスも、クラスごとの重みも、その番号で引きます。文字列は 1 つの特徴量につき 1 回だけメモリに置かれます。

### `features.rs` -- 学習用の境界の特徴量（非公開）

`FeatureWriter` が、`packed_model.rs` のテンプレートから、文の各位置の特徴量を文字列で書き出します。

### `packed_model.rs` -- 特徴テンプレートと packed 境界テーブル（非公開）

宣言的な特徴テンプレートテーブル（`TEMPLATES`。全特徴量コンシューマの単一の真実の源）、モデルの特徴量文字列を packed 整数キーへ変換するロード時パーサ、そして `segment()` の 2 パススコアラーが読むマージ/直接インデックステーブルへ境界の重みをコンパイルした `PackedModel`（タグ依存のテンプレートは逐次パス用の 4 つの表に畳み込む）を保持する内部モジュールです。公開APIには含まれません。

### `packed_two_stage.rs` -- packed 二段構成タグ付けテーブル（非公開）

品詞モデルのタガーと語彙表を、`segment_with_pos()` が読む密なスコアリングテーブルへコンパイルする内部モジュールです。`packed_model.rs` が境界の重みに対して行うことに相当します: 語彙表とドミナンススキップ対象タグをカバーするサーフェスマップ（3 文字以下の表層は文字のコードを詰めたキーで引く）、表層の重みと `word_features.rs` 由来の文字を含む単語特徴テンプレート用の、1 つの領域に並べたクラス別の密な行、文字種・単語長テンプレート用の密テーブル、から構成されます。タガーは、境界検出のパスが埋めた `SegmentBuffer` から文の文字と文字種を読みます。公開APIには含まれません。

### `normalize.rs` -- 入力の正規化（非公開）

文を、同梱のモデルが学習した形にそろえる内部モジュールです（issue #359）。呼び出し元の文字列は書き換えません。NFC で安定な文字（NFC_QC=Yes で結合クラス 0）の表を持ち、`language.rs` がその bit を文字種の表に入れるので、Segmenter は文を読んだ後に文全体をまとめて調べます。残りの文には NFC の quick check を使います。NFC への正規化は連なりごとに行い、結果の各文字に、語の範囲が使うべき入力の byte offset を与えます。ベトナム語の `oa`・`oe`・`uy` の 2 つ目の母音の声調記号を 1 つ目に移す処理と、アラビア語用の文字をペルシア語の文字に置き換える処理、ヘブライ語の記号と曲がった引用符を ASCII の引用符とアポストロフィに置き換える処理、セディーユの付いた文字をルーマニア語のコンマの付いた文字に置き換える処理もここにあります（どれを使うかは、各言語が設定で指定します）。`segmenter.rs` が各文に、`user_dictionary.rs` が各語に、`corpus.rs` が学習用のコーパスの文に使います。コーパスの文では、`normalize_words` が語の区切りを保ちます（issue #548）。公開APIには含まれません。

### `whole_word.rs` -- 境界を中に含む文字列（非公開）

ペルシア語、インドネシア語、ヘブライ語、イタリア語、アラビア語、ポーランド語が使う `WD1` テンプレート（issue #463）の内部モジュールです。すき間を中に含む単位を見つけ、学習と参照用のスコアラーのために特徴量文字列を書き出し、モデルの重みを単位ごとに保持します。そのため packed のスコアラーは、文の単位ごとに 1 回引くだけで、その中のすべてのすき間の重みを得ます。公開APIには含まれません。

### `known_words.rs` -- その文字列の部分が語かどうか（非公開）

ヘブライ語、トルコ語、アラビア語が使う `KW1`・`KW2` テンプレート（issue #442）の内部モジュールです。`KnownWords` が学習コーパスの語を集め、ある単位の特徴量を書き出すときは、その単位の中の語を除きます。モデルでは、モデルの語のトライとユーザー辞書のトライを使って、単位ごとに知っている語を 1 回だけ探し、重みをすき間の隣の文字ごとに保持します。公開APIには含まれません。

### `trie.rs` -- 語の集合（非公開）

`user_dictionary.rs` と `known_words.rs` が、文のある文字から始まる語を探すのに使うトライの内部モジュールです。公開APIには含まれません。

### `word_features.rs` -- stage-2 単語特徴テンプレート（非公開）

二段構成タガーの stage-2 が使う単語レベルの特徴テンプレート（表層、単語長、先頭/末尾文字とその文字種、文脈文字/文字種/バイグラムなど）を定義する内部モジュールです。テンプレート集合の単一の真実の源であり、`train.rs` が `write_word_features` で特徴量文字列を書き出し、`packed_two_stage.rs` が `parse_word_feature` で同じ文字列を整数キーへ逆変換します。両者はラウンドトリップテストで整合性が固定されています。公開APIには含まれません。

### `model_io.rs` -- パスや URL の読み込み（非公開）

`Model::load` が受け取る URI（プレーンパス、`file://`、`remote_model` フィーチャー時の `http(s)://`）からバイト列を読みます。

### `model_file.rs` -- モデルファイルの書き出し（非公開）

モデルを出力先の隣のファイルに書き出してから置き換えます。すでにあるモデルは、新しいモデルが書き終わるまで残ります。モデルでないファイルは置き換えません。コーパスを間違った位置に指定した可能性が高いためです。

## 公開エクスポート

ライブラリの `lib.rs` にある公開モジュールと、主要な型の再エクスポートです:

```rust
pub mod corpus;
pub mod error;
pub mod evaluation;
pub mod language;
pub mod metrics;
pub mod model;
pub mod segmenter;
pub mod train;
pub mod upos;
pub mod user_dictionary;

pub use corpus::{Corpus, CorpusFormat, CorpusWord, ParseCorpusFormatError};
pub use error::{LitseaError, Result};
pub use evaluation::{PosMetrics, SegmentationMetrics};
pub use language::{Language, ParseLanguageError};
pub use metrics::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
pub use model::{Model, ModelKind};
pub use segmenter::{SegmentBuffer, Segmenter};
pub use train::{ParseTwoStageFeatureSetError, TwoStageFeatureSet};
pub use upos::{ParseUposError, Upos};
pub use user_dictionary::UserDictionary;

pub fn version() -> &'static str { ... }
```
