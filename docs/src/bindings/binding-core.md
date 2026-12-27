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
    C["litsea_binding_core::dictionary"] --- D["build_user_dictionary, build_user_dictionary_with_tags"]
    E["litsea_binding_core::token"] --- F["TokenView"]
    G["litsea_binding_core::language"] --- H["parse_language, language_name, supported_language_names"]
    I["litsea_binding_core::train"] --- J["TrainingFiles, train_segmentation, train_pos, train_adaboost, parse_corpus_format, parse_feature_set"]
    K["litsea_binding_core::cancel"] --- L["CancelToken"]
    M["litsea_binding_core::error"] --- N["CoreError, ErrorKind, CoreResult"]
    O["litsea_binding_core::runtime"] --- P["block_on"]
```

| Module | Primary Types | Purpose |
|--------|--------------|---------|
| `segmenter` | `CoreSegmenter` | Loading a model; segmentation and POS tagging, single and batch, with a reusable buffer |
| `dictionary` | `build_user_dictionary`, `build_user_dictionary_with_tags` | The user dictionary the bindings attach |
| `token` | `TokenView` | Token with surface, byte offsets, and optional UPOS tag |
| `language` | `parse_language`, `language_name`, `supported_language_names` | Language-name parsing and enumeration |
| `train` | `TrainingFiles`, `train_segmentation`, `train_pos`, `train_adaboost`, `parse_corpus_format`, `parse_feature_set` | Training from corpora to a model file (native targets only). `parse_corpus_format` accepts `"space"` or `"tsv"`, and `parse_feature_set` `"full"`, `"balanced"`, or `"fast"` |
| `cancel` | `CancelToken` | Cooperative cancellation of training |
| `error` | `CoreError`, `ErrorKind`, `CoreResult` | Error categories the bindings map to exceptions |
| `runtime` | `block_on` | Runs the async model loader from synchronous hosts (native targets only) |

The crate root also provides `version()`, which returns the `litsea-binding-core` version.

## Segmentation

```rust
use litsea_binding_core::CoreSegmenter;

let segmenter = CoreSegmenter::from_path("models/japanese.model".as_ref())?;

assert_eq!(
    segmenter.segment("これはテストです。"),
    vec!["これ", "は", "テスト", "です", "。"]
);
```

For space-delimited languages the whitespace is returned as its own token, so the tokens still reconstruct the input exactly — `korean.model` splits `"안녕하세요 반갑습니다"` into `["안녕하세요", " ", "반갑습니다"]`.

`CoreSegmenter` holds an `Arc<Segmenter>` plus a `Mutex<SegmentBuffer>`. `Segmenter` is `Send + Sync` and never changes while it segments, so concurrent `segment` calls take no lock. The buffer only saves allocations: a call uses it when no other call holds it and otherwise runs on a fresh buffer, so calls never wait for each other. One instance can therefore be shared across threads and reused indefinitely, which is what the bindings do.

| Method | Returns |
|--------|---------|
| `segment(text)` | `Vec<String>` |
| `segment_batch(texts)` | `Vec<Vec<String>>`, reusing one buffer |
| `segment_tokens(text)` | `Vec<TokenView>` with byte offsets, `pos` unset |
| `segment_with_pos(text)` | `CoreResult<Vec<TokenView>>` with byte offsets and UPOS tags |
| `segment_with_pos_batch(texts)` | `CoreResult<Vec<Vec<TokenView>>>`, reusing one buffer |
| `visit_tokens(texts, with_pos, visit)` | `CoreResult<()>`; lends the byte ranges and the tags of each sentence to a closure, without making a string per token |
| `language()` | `Language`, the language of the model |
| `has_pos()` | `bool`, whether the loaded model supports POS tagging |
| `segmenter()` | `&Arc<Segmenter>`, the wrapped `litsea` segmenter, for the parts of the `litsea` API this facade does not wrap |

Byte offsets are exact: tokens tile the input without gaps or overlaps, so `&text[token.byte_start..token.byte_end] == token.surface` holds for every token, including for space-preserving languages such as Korean and English.

## Model loading

| Constructor | Availability |
|-------------|--------------|
| `CoreSegmenter::new(model, dictionary)` | Everywhere, from a `litsea::Model` that is loaded already |
| `CoreSegmenter::from_bytes(bytes)` | Everywhere, including wasm32 |
| `CoreSegmenter::from_path(path)` | Native targets |
| `CoreSegmenter::from_uri(uri).await` | Everywhere but wasm32, which has no files and on which the `remote_model` feature, needed for `http(s)://`, does not build |
| `CoreSegmenter::from_uri_blocking(uri)` | Native targets |
| `CoreSegmenter::from_bytes_with(bytes, dictionary)` | Everywhere, including wasm32 |
| `CoreSegmenter::from_path_with(path, dictionary)` | Native targets |
| `CoreSegmenter::from_uri_with(uri, dictionary).await` | Everywhere but wasm32, which has no files and on which the `remote_model` feature, needed for `http(s)://`, does not build |
| `CoreSegmenter::from_uri_blocking_with(uri, dictionary)` | Native targets |

The `*_with` constructors take an `Option<UserDictionary>` (issue #263) and attach it to the built segmenter; the plain constructors are the `None` case. `build_user_dictionary(words, gate)` is the shared helper that turns a host's word list and optional gate into that dictionary: an empty list yields `None` (so the segmenter's hot path stays untouched), and a gate outside `0.0..=1.0` is an `ErrorKind::InvalidArgument` error — also with an empty list, so a bad gate is never ignored. `build_user_dictionary_with_tags(words, word_tags, gate)` (issue #264) also takes `(word, UPOS tag)` pairs, a host's word-to-tag mapping, and registers those words with their tag (a word of one character becomes a tag-only entry, issue #276): a tag that is not one of the 17 UPOS tags is an `ErrorKind::InvalidArgument` error naming the word, the pairs are applied in sorted order so neither the result nor the error depends on the order a host map iterates in, and only two empty lists yield `None`. `build_user_dictionary` is the case without pairs. See [Segmenter](../litsea/segmenter.md) ("User Dictionary") for the semantics.

None of them takes a language or a kind: the model says both (see [Model File Format](../advanced/model-file-format.md)), and `language()` and `has_pos()` give them. A model of Litsea 0.20 or earlier, which does not name its language, is an `ErrorKind::Parse` error that says what to do.

## Errors

`CoreError` carries an `ErrorKind` plus a message. The kinds are stable strings intended to be surfaced to the host language.

| Kind | `as_str()` | Raised when |
|------|-----------|-------------|
| `InvalidArgument` | `invalid_argument` | Unknown language name, unknown feature set or corpus format, a corpus or an option a training cannot use, user-dictionary gate outside `0.0..=1.0`, user-dictionary tag that is not one of the 17 UPOS tags, unknown model URI scheme |
| `Model` | `model` | Failed download of a model |
| `Io` | `io` | A file could not be read or written |
| `Parse` | `parse` | Malformed model or corpus, or a model of Litsea 0.20 or earlier |
| `Unsupported` | `unsupported` | The scheme or operation is unavailable in this build |
| `PosUnavailable` | `pos_unavailable` | POS tagging requested from a segmentation model |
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

On `wasm32-unknown-unknown`, `train`, `runtime`, and the `CoreSegmenter` constructors `from_path`, `from_path_with`, `from_uri_blocking`, and `from_uri_blocking_with` are compiled out — wasm32 has no filesystem and no blocking runtime. WASM callers fetch the model bytes in JavaScript and use `CoreSegmenter::from_bytes`.

## Features

| Feature | Default | Effect |
|---------|---------|--------|
| `remote_model` | off | Enables `litsea/remote_model`, so `http(s)://` model URIs resolve |
