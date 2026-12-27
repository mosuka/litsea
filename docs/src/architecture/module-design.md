# Module Design

The `litsea` library crate is organized into focused modules, each with a clear responsibility.

## Module Dependency Graph

An arrow `A --> B` means that module `B` uses module `A` in its non-test code. Modules marked (private) are not `pub` in `lib.rs`.

```mermaid
graph TD
    language["language.rs<br/>Character classification"]
    segmenter["segmenter.rs<br/>Segmentation + POS tagging"]
    adaboost["adaboost.rs<br/>AdaBoost (boundaries)"]
    perceptron["perceptron.rs<br/>Averaged Perceptron (POS)"]
    upos["upos.rs<br/>UPOS tags and labels"]
    corpus["corpus.rs<br/>Corpora of segmented sentences"]
    train["train.rs<br/>Training from a corpus"]
    model_file["model_file.rs<br/>Writing model files"]
    two_stage["two_stage.rs<br/>Two-stage model container"]
    user_dictionary["user_dictionary.rs<br/>User dictionary"]
    word_features["word_features.rs (private)<br/>Stage-2 word feature templates"]
    packed_model["packed_model.rs (private)<br/>Feature templates + packed AdaBoost tables"]
    packed_two_stage["packed_two_stage.rs (private)<br/>Packed two-stage tagging tables"]
    normalize["normalize.rs (private)<br/>Input normalization"]
    model_io["model_io.rs<br/>Model URI loading"]
    error["error.rs<br/>LitseaError / Result"]
    metrics["metrics.rs<br/>Evaluation metrics (in-sample)"]
    evaluation["evaluation.rs<br/>Held-out quality metrics"]

    language --> segmenter
    upos --> segmenter
    adaboost --> segmenter
    packed_model --> segmenter
    packed_two_stage --> segmenter
    two_stage --> segmenter
    user_dictionary --> segmenter
    normalize --> segmenter
    normalize --> user_dictionary
    normalize --> language
    corpus --> train
    segmenter --> train
    language --> train
    packed_model --> train
    word_features --> train
    adaboost --> train
    perceptron --> train
    two_stage --> train
    metrics --> train
    upos --> train
    error --> train
    upos --> corpus
    error --> corpus
    adaboost --> two_stage
    perceptron --> two_stage
    upos --> two_stage
    word_features --> two_stage
    model_io --> two_stage
    language --> word_features
    word_features --> packed_two_stage
    language --> packed_two_stage
    perceptron --> packed_two_stage
    upos --> packed_two_stage
    adaboost --> packed_model
    language --> packed_model
    upos --> user_dictionary
    model_io --> adaboost
    model_io --> perceptron
    metrics --> adaboost
    metrics --> perceptron
    segmenter --> evaluation
    upos --> evaluation
    error --> adaboost
    error --> perceptron
    error --> segmenter
    error --> evaluation
    adaboost --> model_file
    two_stage --> model_file
    error --> model_file
    error --> two_stage
    error --> model_io
    error --> user_dictionary
```

## Module Details

### `language.rs` -- Language Definitions

Defines the `Language` enum and character type classification.

- **`Language`** -- Enum with a variant for each language, such as `Japanese` (see [Supported Languages](../language-support/overview.md#supported-languages))
  - Implements `FromStr` (parses the name, such as `"japanese"`, or the code, such as `"ja"`)
  - Implements `Display` (outputs lowercase name)
  - `char_type(c: char) -> &'static str` -- Classifies a character as a table lookup over the numeric type id returned by the private `char_type_id()`, which reads a per-language 64 KiB table for characters up to U+FFFF and otherwise dispatches to a per-language function (`japanese_char_type_id`, etc.) implemented as a `match` on character ranges (no regex); the table is built from the same function on the language's first lookup. The language-specific functions share a `punct_latin_digit()` helper for the common `"P"`/`"A"`/`"N"` classes.

What differs between languages is in the private modules under `language/` (issue #484):

- `spec.rs` -- `LanguageSpec`, the settings of a language: name and code, type codes and classification function, template groups, and how it treats spaces and user words. It has no default values
- `char_class.rs` -- the classes all languages share
- one file for each language (`japanese.rs`, `chinese.rs`, ...) -- its `SPEC`, with the reasons for the choices, its classification function if it does not share another language's, and its tests

`Language::spec()` maps a variant to its settings with one exhaustive `match`, and `Language::ALL` lists the languages for `Display`, `FromStr` and the error message.

### `segmenter.rs` -- Word Segmentation and POS Tagging

The main user-facing module.

- **`Segmenter`** -- Holds a `Language` and an `AdaBoost` learner (fields are private; use `language()`, `learner()`, `learner_mut()`), plus an internal cache for the compiled scoring tables (`packed`) that back `segment()`, and an optional compiled two-stage tagging model (set by `with_two_stage_learner`, backing `segment_with_pos()`; unlike the cache it is the stage-2 model itself -- the raw learner parts are dropped after compilation), and an optional `UserDictionary` (issue #263)
  - `new(language)` -- Create a segmenter with a default (empty) AdaBoost learner
  - `with_learner(language, learner)` -- Create a segmenter with a pre-configured AdaBoost learner (e.g. one that has loaded a pre-trained model)
  - `with_two_stage_learner(language, learner)` -- Create a segmenter for two-stage segmentation + POS tagging from a `TwoStageLearner`
  - `with_user_dictionary(dictionary)` / `set_user_dictionary(dictionary)` / `user_dictionary()` -- Attach a `UserDictionary` (builder style), set or clear it (`Option<UserDictionary>`), and read it back. Its words are emitted as single tokens by `segment()`, `segment_into()` and `segment_with_pos()`, and its tagged words get their registered tag in `segment_with_pos()`
  - `segment(sentence)` -- Segment text into words, returns `Vec<String>`
  - `segment_into(sentence, buf)` -- Allocation-free variant (#184): returns token byte ranges borrowed from a reusable `SegmentBuffer`
  - `segment_with_pos(sentence)` -- Segment and tag, returns `Result<Vec<(String, Upos)>>` (`PosLearnerNotSet` unless a two-stage learner is set)
  - `char_type(ch)` -- Classify a single character into its type code
  - `add_corpus(corpus)` / `add_corpus_tsv(corpus)` -- Add training data (space-separated, or tab-separated/space-preserving; the latter is used for languages whose text has spaces, see issue #152)
  - `add_corpus_with_writer(corpus, callback)` / `add_corpus_with_pos_writer(corpus, callback)` / `add_corpus_tsv_with_writer(corpus, callback)` / `add_corpus_tsv_with_pos_writer(corpus, callback)` -- Process a corpus with a custom callback (the POS-writer variants read a `word/POS` corpus, the TSV one with its spaces preserved, issue #198)

### `user_dictionary.rs` -- User Dictionary

Words the segmenter must emit as single tokens (issue #263), optionally with a UPOS tag for POS tagging (issue #264).

- **`UserDictionary`** -- A set of registered words, stored in a trie. An occurrence of a registered word becomes exactly one token; overlapping occurrences are resolved leftmost-longest; words are matched as given (no case folding or normalization)
  - `new()` / `from_words(words)` -- Create an empty dictionary, or one holding every word of two or more characters from an iterator
  - `add(word)` -- Register a word of two or more characters (a one-character word is not stored)
  - `add_with_pos(word, pos)` -- Register a word with the `Upos` tag that `segment_with_pos()` gives its tokens; a one-character word becomes a tag-only entry that changes no boundary (issue #276)
  - `contains(word)` / `pos(word)` / `len()` / `is_empty()` -- Query the dictionary
  - `set_gate(gate)` / `gate()` -- Optional flip-ratio gate in `0.0..=1.0`: an occurrence is applied only if the share of the model's margin it overturns is at most the gate (no gate: every occurrence is applied)

### `adaboost.rs` -- AdaBoost Algorithm

The binary classifier used for word boundary decisions.

- **`AdaBoost`**
  - `new(threshold, num_iterations)` -- Create with training parameters
  - `add_instance(features, label)` -- Add a training instance
  - `train(running)` -- Run the AdaBoost training loop
  - `predict(&attributes)` -- Predict boundary (+1) or non-boundary (-1)
  - `load_model(uri)` (async) / `load_model_from_path(path)` / `load_model_from_reader(reader)` -- Load model weights
  - `save_model(path)` -- Save model weights to a file
  - `metrics()` -- Calculate accuracy, precision, and recall (`BinaryMetrics`)
  - `bias()` -- Get the model's bias term

### `perceptron.rs` -- Averaged Perceptron

The multiclass classifier behind two-stage training (both stages) and the bundled segmentation models' collapse recipe.

- **`AveragedPerceptron`**
  - `add_instance(features, label)` -- Add a training instance
  - `train(num_epochs, running)` -- Train with weight averaging (`running: &AtomicBool`)
  - `predict(&features)` -- Predict the best class label
  - `load_model(uri)` (async) / `load_model_from_path(path)` / `load_model_from_reader(reader)` -- Load model weights
  - `save_model(path)` -- Save model weights
  - `metrics()` -- Macro-averaged evaluation (`MulticlassMetrics`)
- Weights are stored in a feature → per-class vector layout for fast inference.

### `upos.rs` -- Universal POS Tags

- **`Upos`** -- The 17 Universal Dependencies POS tags (`NOUN`, `VERB`, ...)
- **`SegmentLabel`** -- Combined segmentation + POS label per character position (`B(Upos)` or `O`), with `Display`/`FromStr` for the `"B-NOUN"` / `"O"` string form

### `corpus.rs` -- Corpora

- **`Corpus`** -- A text of segmented sentences, with or without UPOS tags. `read(paths, format)` reads files (not on wasm32), and `parse(text, format)` a string; they find out the separator of the words and whether they have tags; `append(other)`, `is_tagged()`, `sentences()`
- **`CorpusFormat`** -- What separates the words: `Space` or `Tsv`

### `train.rs` -- Training from a Corpus

One call from a `Corpus` to a finished model (issue #504; see [Corpus and Training](../litsea/train.md)). The features go to the learner without a file in between. Backs the CLI's `litsea train`.

- **`segmentation(...)`** -- Trains a 2-class averaged perceptron and collapses it to the `AdaBoost` model of a segmenter
- **`pos(...)`** -- Trains both stages of a `TwoStageLearner`
- **`adaboost(...)`** -- Trains an `AdaBoost` model by boosting, optionally going on from another model

### `model_file.rs` -- Writing Model Files

Used by the CLI's `litsea train` and by the language bindings. Not available on wasm32.

- **`check(path)`** -- Finds out before a training whether its model can be written. A file that is there and is not a model is refused: it is most likely a corpus, given in the wrong place
- **`write(path, model)`** -- Writes a model to a file next to `path`, which then takes its place, so that a model that is there already stays until the new one is complete

### `two_stage.rs` -- Two-Stage Model Container

Defines the `litsea-two-stage` file format (see [Model File Format](../advanced/model-file-format.md)) and the types that hold a two-stage model in memory (issue #147).

- **`TwoStageLearner`** -- Bundles a stage-1 boundary `AdaBoost` model, a stage-2 `AveragedPerceptron` word tagger, and a candidate-tag lexicon; `new()` / `from_parts(...)` / `load_model_from_path(path)` / `save_model(path)` mirror the single-learner types' API
- **`TwoStageFeatureSet`** -- Enum selecting the stage-2 word-level template subset (`Fast`, `Balanced`, `Full`)
- **`ModelKind`** -- Detect a model file's format from its first line (`AdaBoost`, standalone `AveragedPerceptron`, or `TwoStage`); used to give wrong-kind files precise loader errors

### `error.rs` -- Error Handling

- **`LitseaError`** -- Error enum (`Io`, `InvalidData`, `InvalidInput`, `Unsupported`, `NothingLearned`, `PosLearnerNotSet`, and `Download` with the `remote_model` feature). Marked `#[non_exhaustive]`, so downstream `match` expressions need a wildcard arm
- **`Result<T>`** -- Alias used by every fallible API

### `metrics.rs` -- Evaluation Metrics

- **`BinaryMetrics`** -- Accuracy, precision, recall, confusion matrix (AdaBoost)
- **`MulticlassMetrics`** -- Accuracy and macro-averaged precision/recall (Averaged Perceptron)
- **`TwoStageMetrics`** -- One `MulticlassMetrics` per stage of a two-stage model (`stage1`, `stage2`)

### `evaluation.rs` -- Held-Out Evaluation Metrics

While `metrics.rs` reports in-sample quality (measured on the training data itself, as printed by `train`), this module computes held-out quality: it compares a `Segmenter`'s output against a gold corpus using character-offset spans, so predicted and gold tokens can be matched exactly regardless of tokenization differences elsewhere in the sentence.

- **`SegmentationMetrics`** -- Word and boundary precision/recall/F1 for word segmentation, produced by `evaluate_segmentation(segmenter, gold)`
- **`PosMetrics`** -- Wraps a `SegmentationMetrics` plus tagged-word precision/recall/F1, produced by `evaluate_pos(segmenter, gold)` (fallible: propagates `segment_with_pos` errors)
- **`parse_gold_line(line, tsv)`** / **`parse_gold_pos_line(line, tsv)`** -- Parse a gold corpus line into tokens (plain or POS-tagged; `tsv` selects the tab-separated, space-preserving format)
- Backs the CLI's `litsea evaluate` subcommand

### `packed_model.rs` -- Feature Templates and Packed AdaBoost Tables (private)

Internal module holding the declarative feature-template table (`TEMPLATES`, the single source of truth for all feature consumers), the load-time parser that converts model feature strings into packed integer keys, and `PackedModel` -- the AdaBoost weights compiled into the merged/direct-indexed tables read by `segment()`'s two-pass scorer, with the tag-dependent templates folded into four sequential-pass tables. Not part of the public API.

### `packed_two_stage.rs` -- Packed Two-Stage Tagging Tables (private)

Internal module that compiles a `TwoStageLearner`'s stage-2 tagger and lexicon into the dense scoring tables `segment_with_pos()` reads, mirroring what `packed_model.rs` does for the AdaBoost learner: a surface map covering the lexicon and dominance-skip tags (surfaces of up to three characters keyed by their packed character codes), dense per-class rows in one arena for the word-surface weights and the char-valued word-feature templates (from `word_features.rs`), and dense tables for the type-valued and word-length templates. The tagger reads the sentence's characters and types from the `SegmentBuffer` the boundary pass filled. Not part of the public API.

### `normalize.rs` -- Input Normalization (private)

Internal module that brings a sentence to the form the bundled models were trained on (issue #359), without rewriting the caller's string: a table of the characters that are stable under NFC (NFC_QC=Yes with combining class 0), whose bit `language.rs` folds into its type table so the segmenter tests a whole sentence after reading it; the NFC quick check for the rest; normalization run by run, giving every character of the result the byte offset in the input that a word range should use; and the move of a Vietnamese tone mark from the second vowel of `oa`, `oe` or `uy` to the first. `segmenter.rs` applies them to each sentence and `user_dictionary.rs` to each word. Not part of the public API.

### `word_features.rs` -- Stage-2 Word Feature Templates (private)

Internal module defining the word-level feature templates used by the two-stage tagger's stage 2 (surface, word length, first/last char and type, context chars/types/bigrams, ...). It is the single source of truth for the template set: `train.rs` writes feature strings with `write_word_features`, and `packed_two_stage.rs` compiles the same strings back into integer keys with `parse_word_feature`, pinned against each other by a round-trip test. Not part of the public API.

### `model_io.rs` -- Model Loading I/O

Public module that resolves a model URI (plain path, `file://`, or `http(s)://` with the `remote_model` feature) and returns the raw model bytes through `read_model_bytes(uri)` (async). The learners' `load_model(uri)` methods use it; parsing the bytes is left to each learner.

## Public Exports

The library's `lib.rs` exposes the public modules and re-exports the main types:

```rust
pub mod adaboost;
pub mod corpus;
pub mod error;
pub mod evaluation;
pub mod language;
pub mod metrics;
pub mod model_file;
pub mod model_io;
mod normalize;
mod packed_model;
mod packed_two_stage;
pub mod perceptron;
pub mod segmenter;
mod syllable;
pub mod train;
pub mod two_stage;
pub mod upos;
pub mod user_dictionary;
mod word_features;

pub use adaboost::AdaBoost;
pub use corpus::{Corpus, CorpusFormat, CorpusWord, ParseCorpusFormatError};
pub use error::{LitseaError, Result};
pub use evaluation::{PosMetrics, SegmentationMetrics};
pub use language::{Language, ParseLanguageError};
pub use metrics::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
pub use perceptron::AveragedPerceptron;
pub use segmenter::{SegmentBuffer, Segmenter};
pub use two_stage::{
    ModelKind, ParseTwoStageFeatureSetError, TwoStageFeatureSet, TwoStageLearner,
};
pub use upos::{ParseSegmentLabelError, ParseUposError, SegmentLabel, Upos};
pub use user_dictionary::UserDictionary;

pub fn version() -> &'static str { ... }
```
