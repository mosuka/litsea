# litsea-ruby

[Litsea](https://github.com/mosuka/litsea) の Ruby バインディングです。Litsea は日本語・中国語・韓国語・英語・タイ語・古典中国語（漢文）・ベトナム語・広東語・ラオ語・フランス語に対応した、コンパクトな単語分割と品詞（POS）タグ付けのライブラリです。

[English README](README.md)

## インストール

```sh
gem install litsea
```

インストール時にネイティブ拡張をコンパイルします（1〜2 分かかります）。次のものが必要です。

- Ruby 3.1 以降と、ネイティブ gem のビルドに使う C コンパイラと `make`
- Rust ツールチェーン 1.87 以降
- libclang（Debian / Ubuntu は `libclang-dev`、macOS は Xcode Command Line Tools）

gem は crates.io 上の同じバージョンの `litsea` と `litsea-binding-core` に対してコンパイルされます。0.13.0 から [#247](https://github.com/mosuka/litsea/issues/247) の修正までにリリースされた gem は、インストール時のコンパイルに失敗します。`gem install litsea` は最新のリリースを選ぶため、影響があるのはそれらのバージョンを指定した場合だけです。

## モデルは同梱されません

gem にはコードのみが含まれます。事前学習済みモデルは [Litsea リポジトリ](https://github.com/mosuka/litsea/tree/main/models)から取得し、パスを指定して読み込んでください。

| モデル | 用途 | サイズ |
|-------|------|-------|
| `japanese.model`, `chinese.model`, `korean.model`, `english.model`, `thai.model`, `classical_chinese.model`, `vietnamese.model`, `cantonese.model`, `lao.model`, `french.model` | 分割 | 86KB〜3.7MB |
| `japanese_pos.model`, `chinese_pos.model`, `korean_pos.model`, `english_pos.model`, `thai_pos.model`, `classical_chinese_pos.model`, `vietnamese_pos.model`, `cantonese_pos.model`, `lao_pos.model`, `french_pos.model` | 分割 + POS | 2.4〜16MB |

どちらの種別かを指定する必要はありません。モデルファイル自身が種別を持っており、読み込んだモデルで何ができるかは `has_pos?` が示します。

## 使い方

### 分割

```ruby
require "litsea"

seg = Litsea::Segmenter.open(:japanese, "models/japanese.model")

seg.segment("これはテストです。")
# => ["これ", "は", "テスト", "です", "。"]

seg.segment_batch(["これはテストです。", "東京都から神奈川県へ引っ越した"])
```

言語は Symbol でも String でも指定でき、言語コードも使えます（`:ja` / `"japanese"`）。言語コードは ISO 639-1 のコード（ベトナム語は `:vi`）で、古典中国語と広東語は ISO 639-3 のコード（`:lzh`、`:yue`）です。

空白区切りの言語では空白自体が 1 トークンとして返るため、トークンを連結すると常に入力が復元されます。

```ruby
Litsea::Segmenter.open(:korean, "models/korean.model").segment("안녕하세요 반갑습니다")
# => ["안녕하세요", " ", "반갑습니다"]
```

### POS タグ付け

```ruby
seg = Litsea::Segmenter.open(:japanese, "models/japanese_pos.model")

seg.segment_with_pos("これはテストです。").each do |token|
  puts "#{token.surface}\t#{token.pos}\t[#{token.start}..#{token.end}]"
end
# これ    PRON    [0..6]
# は      ADP     [6..9]
# テスト  NOUN    [9..18]
# です    AUX     [18..24]
# 。      PUNCT   [24..27]
```

`start` と `end` は**バイト**オフセットです。Ruby の `String#[]` は文字単位なので、切り出しには `byteslice` を使ってください。

```ruby
text.byteslice(token.start, token.end - token.start)   # == token.surface
```

分割専用モデルに対して `segment_with_pos` を呼ぶと `Litsea::PosUnavailableError` が発生します。

### ユーザー辞書

`user_words:` に渡した語は、再学習なしで、現れた場所で 1 トークンとして出力されます。すべてのコンストラクタがこのキーワードを受け取ります。

```ruby
seg = Litsea::Segmenter.open(:japanese, "models/japanese.model", user_words: ["雪だるま", "新幹線"])

seg.segment("雪だるまを作る")
# => ["雪だるま", "を", "作る"]   （辞書なしでは ["雪", "だる", "ま", "を", "作る"]）
```

英語・ベトナム語・韓国語・フランス語では、出現は文字・数字・結合文字の連なりの端で始まり、端で終わる必要があります。ほかの言語では照合は文脈を見ないため、短い断片を語として登録すると、それを含む他の語をすべて壊します。`user_words_gate:`（`0.0`〜`1.0`）は、モデルの margin が十分小さい場所にだけ語を適用します。`0.0` では、モデルがすでに同意している場所だけに適用します。

POS モデルでは、`user_word_tags:`（語と UPOS タグの Hash。キーと値は String）で、さらに語を登録できます。`segment_with_pos` は、その語のトークンに、モデル自身のタグ付けより優先して、登録したタグを付けます:

```ruby
tagged = Litsea::Segmenter.open(:japanese, "models/japanese_pos.model", user_word_tags: { "チャットGPT" => "PROPN" })

tagged.segment_with_pos("チャットGPTに聞く").map { |t| "#{t.surface}/#{t.pos}" }
# => ["チャットGPT/PROPN", "に/ADP", "聞く/VERB"]   （user_words: に入れた場合は "チャットGPT/NOUN"）
```

### その他のモデル読み込み方法

```ruby
Litsea::Segmenter.from_bytes(:korean, File.binread("korean.model"))
Litsea::Segmenter.from_uri(:chinese, "https://example.com/chinese.model")
```

### 学習

```ruby
Litsea::Extractor.new(:japanese).extract("corpus.txt", "features.txt")

metrics = Litsea::Trainer.new(0.01, 10_000, "features.txt").train("japanese.model")
puts format("accuracy: %.2f%%", metrics.accuracy)
```

二段構成（分割 + POS）の学習:

```ruby
Litsea::Extractor.new(:japanese).extract_two_stage("corpus_pos.txt", "features", feature_set: "fast")

metrics = Litsea::TwoStageTrainer.new(10, "features").train("japanese_pos.model")
puts metrics.stage1.accuracy, metrics.stage2.accuracy
```

`TwoStageTrainer` は 1 度しか使えません。学習時に stage 1 が AdaBoost モデルへ collapse され、トレーナが消費されるためです。再利用可能かどうかは `available?` が示し、2 回目の `train` は例外を発生させます。

### 学習のキャンセル

学習は GVL を解放するため、他の Ruby スレッドが動き続けます。つまり、実行中の学習を別スレッドから停止できます。

```ruby
cancel = Litsea::CancelToken.new
Thread.new { sleep 60; cancel.cancel }

metrics = Litsea::Trainer.new(0.01, 100_000, "features.txt").train("japanese.model", cancel: cancel)
```

キャンセルは**エラーではありません**。次のチェックポイントで停止し、部分的に学習されたモデルを保存してメトリクスを返します。バインディングはシグナルハンドラを登録しません。

## エラー

すべてのエラーは `Litsea::Error` を継承するため、1 つの `rescue` で捕捉できます。

| エラー | 発生条件 |
|-------|---------|
| `Litsea::InvalidArgumentError` | 未知の言語名、未知の feature set、使用済みトレーナ、`0.0`〜`1.0` の外の `user_words_gate:`、UPOS タグでない `user_word_tags:` の値 |
| `Litsea::ModelError` | ダウンロード失敗、または旧 joint POS モデル |
| `Litsea::IoError` | ファイルの読み書き失敗 |
| `Litsea::ParseError` | モデルまたは学習データの形式不正 |
| `Litsea::UnsupportedError` | このビルドでは利用できないスキームや操作 |
| `Litsea::PosUnavailableError` | 分割専用モデルに対する POS タグ付けの要求 |

## 開発

```sh
make test-litsea-ruby       # cargo test + rake compile + rake test
make build-litsea-ruby      # リリースビルド
make package-litsea-ruby    # ソース gem を pkg/ に出力
make test-litsea-ruby-gem   # その gem をクリーンなコンテナで gem install（Docker が必要）
```

gem は `gem build` ではなく `make package-litsea-ruby`（`bundle exec rake build`）でビルドしてください。このディレクトリの `Cargo.toml` は Cargo ワークスペースの中でしか解決できないため、このタスクは `cargo package` が正規化したクレートから gem をビルドします。

パリティテストは `litsea` CLI をビルドし、その出力とバインディングの出力を突き合わせます。なお、有効な Ruby に `bundle` が入っている必要があります（rbenv なら `rbenv local 3.4.9` などで 3.1 以降を選択してください）。

## ライセンス

MIT。[LICENSE](../LICENSE) を参照してください。
