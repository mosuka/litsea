# litsea-ruby

Ruby binding for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English, Thai, Classical Chinese, Vietnamese, Cantonese, Lao, and French.

[日本語のREADME](README_ja.md)

## Installation

```sh
gem install litsea
```

The gem compiles the native extension on install, which takes a minute or two. It needs:

- Ruby 3.1 or later, with a C compiler and `make` for building native gems
- a Rust toolchain, 1.87 or later
- libclang (`libclang-dev` on Debian and Ubuntu, the Xcode Command Line Tools on macOS)

It compiles against the crates.io releases of `litsea` and `litsea-binding-core` of its own version. The gems released from 0.13.0 until the fix for [#247](https://github.com/mosuka/litsea/issues/247) fail to compile during installation; `gem install litsea` picks the newest release, so this matters only when you pin one of them.

## Models are not bundled

The gem ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and point the segmenter at it:

| Model | Purpose | Size |
|-------|---------|------|
| `japanese.model`, `chinese.model`, `korean.model`, `english.model`, `thai.model`, `classical_chinese.model`, `vietnamese.model`, `cantonese.model`, `lao.model`, `french.model` | Segmentation | 86 KB – 3.7 MB |
| `japanese_pos.model`, `chinese_pos.model`, `korean_pos.model`, `english_pos.model`, `thai_pos.model`, `classical_chinese_pos.model`, `vietnamese_pos.model`, `cantonese_pos.model`, `lao_pos.model`, `french_pos.model` | Segmentation + POS | 2.4 – 16 MB |

You never have to say which kind you have: the model file identifies itself, and `has_pos?` reports what the loaded model can do.

## Usage

### Segmentation

```ruby
require "litsea"

seg = Litsea::Segmenter.open(:japanese, "models/japanese.model")

seg.segment("これはテストです。")
# => ["これ", "は", "テスト", "です", "。"]

seg.segment_batch(["これはテストです。", "東京都から神奈川県へ引っ越した"])
```

The language accepts a Symbol or a String, and the language code works too: `:ja`, `"japanese"`. The code is the ISO 639-1 code (`:vi` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`:lzh`) and Cantonese (`:yue`).

For space-delimited languages the whitespace comes back as its own token, so the tokens always reconstruct the input:

```ruby
Litsea::Segmenter.open(:korean, "models/korean.model").segment("안녕하세요 반갑습니다")
# => ["안녕하세요", " ", "반갑습니다"]
```

### POS tagging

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

`start` and `end` are **byte** offsets, so slice with `byteslice` — Ruby's `String#[]` counts characters:

```ruby
text.byteslice(token.start, token.end - token.start)   # == token.surface
```

Calling `segment_with_pos` on a segmentation-only model raises `Litsea::PosUnavailableError`.

### User dictionary

Words passed as `user_words:` are emitted as single tokens where they occur, without retraining; every constructor accepts the keyword.

```ruby
seg = Litsea::Segmenter.open(:japanese, "models/japanese.model", user_words: ["雪だるま", "新幹線"])

seg.segment("雪だるまを作る")
# => ["雪だるま", "を", "作る"]   (without the dictionary: ["雪", "だる", "ま", "を", "作る"])
```

In English, Vietnamese, Korean and French an occurrence must start and end at the edge of a run of letters, digits and combining marks; in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in. `user_words_gate:` (`0.0`-`1.0`) applies a word only where the model's margin against it is small enough: `0.0` only where the model already agrees with it.

With a POS model, `user_word_tags:` (a Hash of words and UPOS tags, as Strings) registers further words whose tokens `segment_with_pos` gives the registered tag, ahead of the model's own tagging:

```ruby
tagged = Litsea::Segmenter.open(:japanese, "models/japanese_pos.model", user_word_tags: { "チャットGPT" => "PROPN" })

tagged.segment_with_pos("チャットGPTに聞く").map { |t| "#{t.surface}/#{t.pos}" }
# => ["チャットGPT/PROPN", "に/ADP", "聞く/VERB"]   (in user_words: instead: "チャットGPT/NOUN")
```

### Other model sources

```ruby
Litsea::Segmenter.from_bytes(:korean, File.binread("korean.model"))
Litsea::Segmenter.from_uri(:chinese, "https://example.com/chinese.model")
```

### Training

```ruby
Litsea::Extractor.new(:japanese).extract("corpus.txt", "features.txt")

metrics = Litsea::Trainer.new(0.01, 10_000, "features.txt").train("japanese.model")
puts format("accuracy: %.2f%%", metrics.accuracy)
```

Two-stage (segmentation + POS) training:

```ruby
Litsea::Extractor.new(:japanese).extract_two_stage("corpus_pos.txt", "features", feature_set: "fast")

metrics = Litsea::TwoStageTrainer.new(10, "features").train("japanese_pos.model")
puts metrics.stage1.accuracy, metrics.stage2.accuracy
```

A `TwoStageTrainer` can only be used once — training collapses stage 1 into an AdaBoost model, which consumes it. `available?` reports whether it can still run, and a second `train` raises.

### Cancelling a training run

Training releases the GVL, so other Ruby threads keep running — which means one of them can stop a run that is already going:

```ruby
cancel = Litsea::CancelToken.new
Thread.new { sleep 60; cancel.cancel }

metrics = Litsea::Trainer.new(0.01, 100_000, "features.txt").train("japanese.model", cancel: cancel)
```

Cancelling is **not** an error: training stops at its next check point, still writes the partially trained model, and returns its metrics. The binding never installs a signal handler.

## Errors

Every error derives from `Litsea::Error`, so one `rescue` handles them all.

| Error | Raised when |
|-------|-------------|
| `Litsea::InvalidArgumentError` | Unknown language name, unknown feature set, reused trainer, `user_words_gate:` outside `0.0`-`1.0`, a `user_word_tags:` value that is not a UPOS tag |
| `Litsea::ModelError` | Download failed, or the file is a legacy joint POS model |
| `Litsea::IoError` | A file could not be read or written |
| `Litsea::ParseError` | The model or training data is malformed |
| `Litsea::UnsupportedError` | The scheme or operation is unavailable in this build |
| `Litsea::PosUnavailableError` | POS tagging requested from a segmentation-only model |

## Development

```sh
make test-litsea-ruby       # cargo test + rake compile + rake test
make build-litsea-ruby      # release build
make package-litsea-ruby    # source gem into pkg/
make test-litsea-ruby-gem   # gem install that gem in a clean container (needs Docker)
```

Build the gem with `make package-litsea-ruby` (`bundle exec rake build`), not `gem build`: this directory's `Cargo.toml` only resolves inside the Cargo workspace, so the task builds the gem from the crate as `cargo package` normalizes it.

The parity tests build the `litsea` CLI and compare the binding's output against it. Note that `bundle` must be available for the active Ruby; with rbenv, `rbenv local 3.4.9` (or any installed 3.1+) is enough.

## License

MIT. See [LICENSE](../LICENSE).
