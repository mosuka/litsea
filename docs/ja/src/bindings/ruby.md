# Ruby

`litsea-ruby` は [magnus](https://github.com/matsadler/magnus) と rb-sys を用いて Litsea を Ruby 3.1 以降へ公開するバインディングです。RubyGems では `litsea` として配布します。

## インストール

```sh
gem install litsea
```

gem はソース配布です。`gem install` の実行時に、同梱の Rust ソースからネイティブ拡張をコンパイルします（1〜2 分かかります）。次のものが必要です。

- Ruby 3.1 以降と、ネイティブ gem のビルドに使うツール（C コンパイラと `make`）
- Rust ツールチェーン 1.87 以降（[rustup](https://rustup.rs/) でインストール）
- libclang（rb-sys が Ruby のバインディング生成に使用）: Debian / Ubuntu は `libclang-dev`、macOS は Xcode Command Line Tools

gem は crates.io 上の同じバージョンの `litsea` と `litsea-binding-core` に対してコンパイルされます（この 2 つはバージョンを完全に固定しています）。そのため `Litsea.version` は常に gem のバージョンと一致します。gem には `Cargo.lock` が含まれないため、それ以外の Rust の依存はインストール時に互換性のある最新のリリースに解決されます。

> **Note:** 0.13.0 から [#247](https://github.com/mosuka/litsea/issues/247) の修正までにリリースされた gem は、インストール時のコンパイルに失敗します（[変更履歴](https://github.com/mosuka/litsea/blob/main/CHANGELOG.md)を参照）。`gem install litsea` は最新のリリースを選ぶため、影響があるのはそれらのバージョンを指定した場合だけです。

## モデルの入手

gem にモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) から取得してパスを渡してください（[事前学習済みモデル](../pre-trained-models.md)を参照）。モデル自身が種別を持つため、フラグの指定は不要で、読み込んだモデルで何ができるかは `has_pos?` が示します。

## 分割

```ruby
require "litsea"

seg = Litsea::Segmenter.open(:japanese, "models/japanese.model")

seg.segment("これはテストです。")
# => ["これ", "は", "テスト", "です", "。"]
```

言語は Symbol でも String でも指定でき、言語コードも使えます（`:ja` / `"japanese"`）。言語コードは ISO 639-1 コード（ベトナム語なら `:vi`）で、古典中国語と広東語は ISO 639-3 コード（`:lzh`、`:yue`）です。

空白区切りの言語では空白自体が 1 トークンとして返るため、トークンを連結すると常に入力が復元されます。

```ruby
Litsea::Segmenter.open(:korean, "models/korean.model").segment("안녕하세요 반갑습니다")
# => ["안녕하세요", " ", "반갑습니다"]
```

## POS タグ付け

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

## ユーザー辞書

すべてのコンストラクタは、キーワード引数を 3 つ受け取ります（[#263](https://github.com/mosuka/litsea/issues/263)、[#264](https://github.com/mosuka/litsea/issues/264)）。`user_words:` は、現れた場所で 1 トークンとして出力する語の配列、`user_words_gate:` は、モデルの margin が十分小さい場所にだけ語を適用する flip ratio（`0.0`〜`1.0`）、`user_word_tags:` は、さらに登録する語と、`segment_with_pos` がその語に付ける UPOS タグの Hash（キーと値は String）です。

```ruby
seg = Litsea::Segmenter.open(:japanese, "models/japanese.model", user_words: ["雪だるま", "新幹線"])

seg.segment("雪だるまを作る")
# => ["雪だるま", "を", "作る"]   （辞書なしでは ["雪", "だる", "ま", "を", "作る"]）
```

POS モデルでは、`user_word_tags:` でタガーが誤る語のタグを直せます:

```ruby
tagged = Litsea::Segmenter.open(:japanese, "models/japanese_pos.model", user_word_tags: { "チャットGPT" => "PROPN" })

tagged.segment_with_pos("チャットGPTに聞く").map { |t| "#{t.surface}/#{t.pos}" }
# => ["チャットGPT/PROPN", "に/ADP", "聞く/VERB"]   （user_words: に入れた場合は "チャットGPT/NOUN"）
```

登録語には両端に境界が置かれ、内側には置かれません。重なった出現箇所は leftmost-longest で解決し、タグのない 1 文字の語は無視します。POS モデルでは、`user_words:` の語は他の語と同じようにタグ付けされます（`japanese_pos.model` では `雪だるま/NOUN`）。`user_word_tags:` の語と一致するトークンには、モデルの語彙表とタガーより優先して、そのタグが付きます。`segment` はタグを無視します。`user_word_tags:` の 1 文字の語は境界を変えず、その 1 文字ちょうどのトークンのタグだけを置き換えます（issue #276）。英語や韓国語などの一部の言語では、出現は文字・数字・結合文字の連なりの端で始まり、端で終わる必要があります（issue #357。[言語間の違い](../language-support/overview.md#言語間の違い)を参照）。ほかの言語では照合は文脈を見ないため、短い断片を語として登録すると、それを含む他の語をすべて壊します。`user_words_gate: 0.0` は、モデルがすでに同意している場所だけに語を適用します。`0.0`〜`1.0` の外の gate と、17 個の UPOS タグ（大文字）以外のタグは `Litsea::InvalidArgumentError` を、未知のキーワードは `ArgumentError` を送出します。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## API

| 呼び出し | 戻り値 |
|---------|-------|
| `Litsea::Segmenter.open(language, path, user_words: nil, user_words_gate: nil, user_word_tags: nil)` | セグメンタ |
| `Litsea::Segmenter.from_bytes(language, data, user_words: nil, user_words_gate: nil, user_word_tags: nil)` | セグメンタ（バイナリ String も可） |
| `Litsea::Segmenter.from_uri(language, uri, user_words: nil, user_words_gate: nil, user_word_tags: nil)` | セグメンタ |
| `#language` | `String`（正規の言語名） |
| `#has_pos?` | `true` か `false` |
| `#segment(text)` | `Array<String>` |
| `#segment_batch(texts)` | `Array<Array<String>>` |
| `#segment_tokens(text)` | バイトオフセット付き `Array<Litsea::Token>` |
| `#segment_with_pos(text)` | タグとオフセット付き `Array<Litsea::Token>` |
| `#segment_with_pos_batch(texts)` | `Array<Array<Litsea::Token>>` |
| `Litsea.train_segmentation(language, corpus, model, epochs: 10, tag_free: false, prune: nil, format: nil, cancel: nil)` | `MulticlassMetrics` |
| `Litsea.train_pos(language, corpus, model, epochs: 10, feature_set: "fast", dominance: 0.99, format: nil, cancel: nil)` | `TwoStageMetrics` |
| `Litsea.train_adaboost(language, corpus, model, iterations: 100, threshold: 0.01, tag_free: false, base_model: nil, format: nil, cancel: nil)` | `BinaryMetrics` |
| `Litsea::CancelToken.new` / `#cancel` / `#reset` / `#cancelled?` | トークン / `nil` / `nil` / `true` か `false` |
| `Litsea.version` | `String`（`litsea` のバージョン） |
| `Litsea.supported_languages` | `Array<String>` |

## 学習

`Litsea.train_segmentation` はコーパスを読み、完成したモデルを書き出して、コーパスへの当てはまりの指標を返します。

```ruby
metrics = Litsea.train_segmentation(:japanese, "corpus.txt", "japanese.model")
puts format("accuracy: %.2f%%", metrics.accuracy)
```

学習のメソッドは 3 つあります。

| メソッド | 学習するモデル | オプションと既定値 |
|----------|----------------|--------------------|
| `train_segmentation` | 分割モデル。同梱のモデルと同じ方法 | `epochs:`（10）、`tag_free:`（`false`）、`prune:`（`nil`。すべての特徴量を残す） |
| `train_pos` | 分割と品詞タグ付けを行うモデル。コーパスの全単語に UPOS タグが必要 | `epochs:`（10）、`feature_set:`（`"fast"`。ほかに `"balanced"`・`"full"`）、`dominance:`（0.99） |
| `train_adaboost` | 数キロバイトの分割モデル。ブースティングで学習する | `iterations:`（100）、`threshold:`（0.01）、`tag_free:`（`false`）、続きから学習するモデルのパスか URL を渡す `base_model:` |

コーパスには、パスを 1 つか、パスの Array を渡します。どのメソッドも、単語の区切りが空白かタブかをコーパスごとに読み取ります。`format: "space"`・`format: "tsv"` で指定することもできます。名前は String でも Symbol でも渡せます。

オプションは [`litsea train`](../litsea-cli/train.md) と同じもので、コーパスとオプションが同じなら同じモデルができます。選び方は[モデルの学習](../training-guide/training-models.md)を参照してください。

## GVL の解放

`open`・`from_uri` によるモデルの読み込み、学習、バッチメソッドの `segment_batch` と `segment_with_pos_batch` といった時間のかかる処理は、GVL（Global VM Lock）を解放した状態で実行されます。そのため他の Ruby スレッドが動き続け、キャンセルが意味を持ちます。

```ruby
cancel = Litsea::CancelToken.new
Thread.new { sleep 60; cancel.cancel }

metrics = Litsea.train_segmentation(:japanese, "corpus.txt", "japanese.model", epochs: 20, cancel: cancel)
```

キャンセルは**エラーではありません**。次のチェックポイントで停止し、部分的に学習されたモデルを保存してメトリクスを返します。途中で止まったことは `cancel.cancelled?` で分かります。例外は、何も学習しないうちにキャンセルした場合です。書き出すモデルがないので、`Litsea::Error` を送出します。バインディングはシグナルハンドラを登録しません。

`rb_thread_call_without_gvl` は magnus も rb-sys もラップしていません（magnus は未バインドの C 関数一覧に挙げており、この関数は rb-sys が生成するバインディングの対象外ヘッダで宣言されています）。そのため本バインディングは `src/gvl.rs` で自ら宣言し、パニックが C フレームを越えて巻き戻らないよう `extern "C"` のトランポリンで捕捉しています。この主張はテストで担保しています。学習中に別の Ruby スレッドが動き続け、そのスレッドからのキャンセルが学習の実行中に届くことを確かめるテストで、GVL の解放を外すと失敗します。

1 文の分割は GVL を保持したままです。解放のコストの方が処理そのものより大きいためです。`from_bytes` も GVL を保持します。Ruby の String のバイト列をその場で読むためです。

## エラー

すべてのエラーは `Litsea::Error` を継承するため、1 つの `rescue` で捕捉できます（Python・PHP バインディングと同じ階層です）。下の表のどのエラーにも当たらない失敗は、`Litsea::Error` そのものとして送出されます。

| エラー | 発生条件 |
|-------|---------|
| `Litsea::InvalidArgumentError` | 未知の言語名、未知の feature set やコーパスの形式、`train_pos` に必要なタグがないコーパス、範囲外のオプション、`0.0`〜`1.0` の外の `user_words_gate:`、UPOS タグでない `user_word_tags:` の値、未知の URI スキーム |
| `Litsea::ModelError` | ダウンロード失敗、または旧 joint POS モデル |
| `Litsea::IoError` | ファイルの読み書き失敗 |
| `Litsea::ParseError` | モデルまたはコーパスの形式不正 |
| `Litsea::UnsupportedError` | このビルドでは利用できないスキームや操作 |
| `Litsea::PosUnavailableError` | 分割専用モデルに対する POS タグ付けの要求 |

## 開発

```sh
make test-litsea-ruby       # cargo test + rake compile + rake test
make lint-litsea-ruby       # clippy + rubocop
make build-litsea-ruby      # リリースビルド
make package-litsea-ruby    # ソース gem を litsea-ruby/pkg/ に出力
make test-litsea-ruby-gem   # その gem をクリーンなコンテナで gem install（Docker が必要）
```

有効な Ruby で `bundle` が使える必要があります。バージョン管理ツールの shim が存在していても、選択中のインタプリタに bundler が無い場合があるため、Makefile がその旨を検出して案内します。パリティテストは `litsea` CLI をビルドし、その出力とバインディングの出力を突き合わせます。

gem は `gem build` ではなく `make package-litsea-ruby`（`bundle exec rake build`）でビルドしてください。クレート自身の `Cargo.toml` は Cargo ワークスペースから設定を継承しており、このリポジトリの中でしか解決できません。このタスクは `cargo package` が正規化したクレートから gem をビルドします。gem とクレートのバージョンが異なる場合や、`litsea` と `litsea-binding-core` がそのバージョンに固定されていない場合は、ビルドを中止します。`make test-litsea-ruby-gem` は、素の `ruby:3.3` コンテナでその gem を `gem install` し、テキストを分割します。litsea のクレートはチェックアウトからコンパイルするため、crates.io に未公開のバージョンでも実行できます。
