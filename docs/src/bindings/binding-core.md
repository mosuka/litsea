# litsea-binding-core

`litsea-binding-core` holds the FFI-independent logic shared by every Litsea language binding. It depends only on `litsea` and `thiserror` (plus Tokio on native targets, for the blocking wrappers) and never on PyO3, napi, ext-php-rs, magnus, or wasm-bindgen, so it can be unit-tested without any host-language toolchain.

## Installation

```toml
[dependencies]
litsea-binding-core = "0.20.0"
```

## Module Map

```mermaid
graph LR
    A["litsea_binding_core::segmenter"] --- B["CoreSegmenter"]
    C["litsea_binding_core::model"] --- D["build_segmenter, build_segmenter_with, build_user_dictionary, build_user_dictionary_with_tags, read_model_file, read_model_uri"]
    E["litsea_binding_core::token"] --- F["TokenView"]
    G["litsea_binding_core::language"] --- H["parse_language, language_name, supported_language_names"]
    I["litsea_binding_core::train"] --- J["TrainingFiles, train_segmentation, train_pos, train_adaboost, parse_corpus_format, parse_feature_set"]
    K["litsea_binding_core::cancel"] --- L["CancelToken"]
    M["litsea_binding_core::error"] --- N["CoreError, ErrorKind, CoreResult"]
    O["litsea_binding_core::runtime"] --- P["block_on"]
```

| Module | Primary Types | Purpose |
|--------|--------------|---------|
| `segmenter` | `CoreSegmenter` | Segmentation and POS tagging, single and batch, with a reusable buffer |
| `model` | `BuiltSegmenter`, `build_segmenter`, `build_segmenter_with`, `build_user_dictionary`, `build_user_dictionary_with_tags` | Model loading, model-kind detection, and the user dictionary the bindings attach |
| `token` | `TokenView` | Token with surface, byte offsets, and optional UPOS tag |
| `language` | `parse_language`, `language_name`, `supported_language_names` | Language-name parsing and enumeration |
| `train` | `TrainingFiles`, `train_segmentation`, `train_pos`, `train_adaboost`, `parse_corpus_format`, `parse_feature_set` | Training from corpora to a model file (native targets only). `parse_corpus_format` accepts `"space"` or `"tsv"`, and `parse_feature_set` `"full"`, `"balanced"`, or `"fast"` |
| `cancel` | `CancelToken` | Cooperative cancellation of training |
| `error` | `CoreError`, `ErrorKind`, `CoreResult` | Error categories the bindings map to exceptions |
| `runtime` | `block_on` | Runs the async model loader from synchronous hosts (native targets only) |

The crate root also provides `version()`, which returns the `litsea-binding-core` version.

## Segmentation

```rust
use litsea::Language;
use litsea_binding_core::CoreSegmenter;

let segmenter = CoreSegmenter::from_path(Language::Japanese, "models/japanese.model".as_ref())?;

assert_eq!(
    segmenter.segment("これはテストです。"),
    vec!["これ", "は", "テスト", "です", "。"]
);
```

For space-delimited languages the whitespace is returned as its own token, so the tokens still reconstruct the input exactly — `korean.model` splits `"안녕하세요 반갑습니다"` into `["안녕하세요", " ", "반갑습니다"]`.

`CoreSegmenter` holds an `Arc<Segmenter>` plus a `Mutex<SegmentBuffer>`. `Segmenter` is `Send + Sync` and a segmenter built from a loaded model has its packed tables already compiled, so concurrent `segment` calls take only an internal read lock. The buffer only saves allocations: a call uses it when no other call holds it and otherwise runs on a fresh buffer, so calls never wait for each other. One instance can therefore be shared across threads and reused indefinitely, which is what the bindings do.

| Method | Returns |
|--------|---------|
| `segment(text)` | `Vec<String>` |
| `segment_batch(texts)` | `Vec<Vec<String>>`, reusing one buffer |
| `segment_tokens(text)` | `Vec<TokenView>` with byte offsets, `pos` unset |
| `segment_with_pos(text)` | `CoreResult<Vec<TokenView>>` with byte offsets and UPOS tags |
| `segment_with_pos_batch(texts)` | `CoreResult<Vec<Vec<TokenView>>>`, reusing one buffer |
| `visit_tokens(texts, with_pos, visit)` | `CoreResult<()>`; lends the byte ranges and the tags of each sentence to a closure, without making a string per token |
| `language()` | `Language`, the language the segmenter was built for |
| `has_pos()` | `bool`, whether the loaded model supports POS tagging |
| `segmenter()` | `&Arc<Segmenter>`, the wrapped `litsea` segmenter, for the parts of the `litsea` API this facade does not wrap |

Byte offsets are exact: tokens tile the input without gaps or overlaps, so `&text[token.byte_start..token.byte_end] == token.surface` holds for every token, including for space-preserving languages such as Korean and English.

## Model loading

| Constructor | Availability |
|-------------|--------------|
| `CoreSegmenter::from_bytes(language, bytes)` | Everywhere, including wasm32 |
| `CoreSegmenter::from_path(language, path)` | Native targets |
| `CoreSegmenter::from_uri(language, uri).await` | Everywhere (`http(s)://` needs the `remote_model` feature; on wasm32 only `http(s)://` works, and a path or `file://` is an `ErrorKind::Unsupported` error) |
| `CoreSegmenter::from_uri_blocking(language, uri)` | Native targets |
| `CoreSegmenter::from_bytes_with(language, bytes, dictionary)` | Everywhere, including wasm32 |
| `CoreSegmenter::from_path_with(language, path, dictionary)` | Native targets |
| `CoreSegmenter::from_uri_with(language, uri, dictionary).await` | Everywhere (`http(s)://` needs the `remote_model` feature; on wasm32 only `http(s)://` works, and a path or `file://` is an `ErrorKind::Unsupported` error) |
| `CoreSegmenter::from_uri_blocking_with(language, uri, dictionary)` | Native targets |

The `*_with` constructors take an `Option<UserDictionary>` (issue #263) and attach it to the built segmenter; the plain constructors are the `None` case. `build_user_dictionary(words, gate)` is the shared helper that turns a host's word list and optional gate into that dictionary: an empty list yields `None` (so the segmenter's hot path stays untouched), and a gate outside `0.0..=1.0` is an `ErrorKind::InvalidArgument` error — also with an empty list, so a bad gate is never ignored. `build_user_dictionary_with_tags(words, word_tags, gate)` (issue #264) also takes `(word, UPOS tag)` pairs, a host's word-to-tag mapping, and registers those words with their tag (a word of one character becomes a tag-only entry, issue #276): a tag that is not one of the 17 UPOS tags is an `ErrorKind::InvalidArgument` error naming the word, the pairs are applied in sorted order so neither the result nor the error depends on the order a host map iterates in, and only two empty lists yield `None`. `build_user_dictionary` is the case without pairs. See [Segmenter](../litsea/segmenter.md) ("User Dictionary") for the semantics.

All of them go through `build_segmenter_with` (`build_segmenter` is its `None` case), which decides what to build from the model file itself:

| Detected kind | Result |
|---------------|--------|
| Two-stage model (`litsea-two-stage`) | POS-capable segmenter, `has_pos() == true` |
| AdaBoost-format model | Segmentation-only segmenter, `has_pos() == false` |
| Joint POS model (legacy, removed) | `ErrorKind::Model` error saying that joint POS models are no longer supported and asking you to retrain with `litsea train --pos` |

Because the bytes are read once and then dispatched, a remote model is downloaded a single time.

## Errors

`CoreError` carries an `ErrorKind` plus a message. The kinds are stable strings intended to be surfaced to the host language.

| Kind | `as_str()` | Raised when |
|------|-----------|-------------|
| `InvalidArgument` | `invalid_argument` | Unknown language name, unknown feature set or corpus format, a corpus or an option a training cannot use, user-dictionary gate outside `0.0..=1.0`, user-dictionary tag that is not one of the 17 UPOS tags, unknown model URI scheme |
| `Model` | `model` | Failed download, or a model of the wrong kind |
| `Io` | `io` | A file could not be read or written |
| `Parse` | `parse` | Malformed model or corpus |
| `Unsupported` | `unsupported` | The scheme or operation is unavailable in this build |
| `PosUnavailable` | `pos_unavailable` | POS tagging requested from a segmentation-only model |
| `Runtime` | `runtime` | Anything else, such as a training that was cancelled before it had learned anything |

The set does not change when the `remote_model` feature is toggled, so a binding's exception hierarchy stays fixed.

## Training

Available on native targets only. A training reads corpora from files and writes a finished model:

```rust
use litsea::Language;
use litsea::train::SegmentationOptions;
use litsea_binding_core::{CancelToken, TrainingFiles, train_segmentation};

let files = TrainingFiles {
    language: Language::Japanese,
    corpora: &["corpus.txt"],
    format: None, // read from each corpus
    model: "japanese.model".as_ref(),
};
let metrics = train_segmentation(&files, &SegmentationOptions::default(), &CancelToken::new())?;
println!("accuracy: {:.2}%", metrics.accuracy);
```

| Function | Trains | Options | Returns |
|----------|--------|---------|---------|
| `train_segmentation(files, options, cancel)` | A segmentation model | `SegmentationOptions` | `MulticlassMetrics` |
| `train_pos(files, options, cancel)` | A model that segments and tags | `PosOptions` | `TwoStageMetrics` |
| `train_adaboost(files, options, base_model, cancel)` | A segmentation model by boosting, going on from the model at the URI `base_model` if there is one | `AdaBoostOptions` | `BinaryMetrics` |

They call the functions of [`litsea::train`](../litsea/train.md), with its options. A model file that is already there stays until the new model is complete, and a file that is no model is not replaced.

### Cancellation semantics

Cancelling is cooperative and is **not** an error:

- the training stops at its next check point,
- the partially trained model is still written to the destination path,
- and its metrics are returned normally.

The exception is a training that has learned nothing yet, which has no model to write: it fails with an `ErrorKind::Runtime` error, and a model that is already there stays.

Checks happen once per boosting iteration for AdaBoost training, and once per epoch and per instance for perceptron training, so perceptron training reacts far faster. `CancelToken` clones share one flag, so a token handed to a background thread can stop training that another thread is driving. `cancel()` requests the stop, `is_cancelled()` reports whether it was requested, and `reset()` returns the token to the running state so it can drive another run.

## Platform support

On `wasm32-unknown-unknown`, `train`, `runtime`, `read_model_file`, and the `CoreSegmenter` constructors `from_path`, `from_path_with`, `from_uri_blocking`, and `from_uri_blocking_with` are compiled out — wasm32 has no filesystem and no blocking runtime. WASM callers fetch the model bytes in JavaScript and use `CoreSegmenter::from_bytes`.

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `remote_model` | off | Enables `litsea/remote_model`, so `http(s)://` model URIs resolve |
