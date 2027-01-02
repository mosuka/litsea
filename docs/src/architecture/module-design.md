# Module Design

The `litsea` library crate is organized into focused modules, each with a clear responsibility.

## Module Dependency Graph

An arrow `A --> B` means that module `B` uses module `A` in its non-test code. Modules marked (private) are not `pub` in `lib.rs`.

```mermaid
graph TD
    language["language.rs<br/>Character classification"]
    segmenter["segmenter.rs<br/>Segmentation + POS tagging"]
    model["model.rs<br/>Models and their file format"]
    corpus["corpus.rs<br/>Corpora of segmented sentences"]
    train["train.rs<br/>Training from a corpus"]
    evaluation["evaluation.rs<br/>Held-out quality metrics"]
    metrics["metrics.rs<br/>Evaluation metrics (in-sample)"]
    user_dictionary["user_dictionary.rs<br/>User dictionary"]
    upos["upos.rs<br/>UPOS tags"]
    error["error.rs<br/>LitseaError / Result"]
    adaboost["adaboost.rs (private)<br/>AdaBoost learner"]
    perceptron["perceptron.rs (private)<br/>Averaged Perceptron learner"]
    features["features.rs (private)<br/>Boundary features for training"]
    word_features["word_features.rs (private)<br/>Tagger features"]
    packed_model["packed_model.rs (private)<br/>Feature templates + packed boundary tables"]
    packed_two_stage["packed_two_stage.rs (private)<br/>Packed tagging tables"]
    model_io["model_io.rs (private)<br/>Reading a path or a URL"]
    model_file["model_file.rs (private)<br/>Writing model files"]
    normalize["normalize.rs (private)<br/>Input normalization"]
    syllable["syllable.rs (private)<br/>Syllables next to a boundary"]
    whole_word["whole_word.rs (private)<br/>The string a boundary is in"]
    known_words["known_words.rs (private)<br/>Whether the parts of that string are words"]
    trie["trie.rs (private)<br/>A set of words"]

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

- **`Segmenter`** -- The tables compiled from a `Model`, its language, and an optional `UserDictionary` (issue #263). It does not change while it segments, so threads can share it
  - `new(model)` -- Compiles the weights of the model into the tables of `packed_model.rs`, and with a POS model into those of `packed_two_stage.rs` too
  - `language()` / `kind()` -- What the model is for
  - `with_user_dictionary(dictionary)` / `set_user_dictionary(dictionary)` / `user_dictionary()` -- Attach a `UserDictionary` (builder style), set or clear it (`Option<UserDictionary>`), and read it back. Its words are emitted as single tokens by `segment()`, `segment_into()` and `segment_with_pos()`, and its tagged words get their registered tag in `segment_with_pos()`
  - `segment(sentence)` -- Segment text into words, returns `Vec<String>`
  - `segment_into(sentence, buf)` -- Allocation-free variant (#184): returns token byte ranges borrowed from a reusable `SegmentBuffer`
  - `segment_with_pos(sentence)` -- Segment and tag, returns `Result<Vec<(String, Upos)>>` (`PosUnavailable` with a segmentation model)
  - `char_type(ch)` -- Classify a single character into its type code

### `model.rs` -- Models and Their File Format

- **`Model`** -- What training gives and a `Segmenter` segments with: a language, the weights that decide where words start (`model/boundary.rs`), and for a POS model the tagger (`model/tagger.rs`). `open(path)`, `load(uri)` (async) and `from_bytes(bytes)` read one, `save(path)` and `write_to(writer)` write it, `pruned(count)` drops the smallest weights, and `language()`, `kind()`, `num_features()` and others say what is in it (see [Model](../litsea/model.md))
- **`ModelKind`** -- `Segmentation` or `Pos`

The module also reads and writes the [file format](../advanced/model-file-format.md). It refuses a feature that the language does not use, so that a model is never scored without a part of its weights.

### `user_dictionary.rs` -- User Dictionary

Words the segmenter must emit as single tokens (issue #263), optionally with a UPOS tag for POS tagging (issue #264).

- **`UserDictionary`** -- A set of registered words, stored in a trie. An occurrence of a registered word becomes exactly one token; overlapping occurrences are resolved leftmost-longest; words and text are matched in Unicode NFC, without case folding
  - `new()` / `from_words(words)` -- Create an empty dictionary, or one holding every word of two or more characters from an iterator
  - `add(word)` -- Register a word of two or more characters (a one-character word is not stored)
  - `add_with_pos(word, pos)` -- Register a word with the `Upos` tag that `segment_with_pos()` gives its tokens; a one-character word becomes a tag-only entry that changes no boundary (issue #276)
  - `contains(word)` / `pos(word)` / `len()` / `is_empty()` -- Query the dictionary
  - `set_gate(gate)` / `gate()` -- Optional flip-ratio gate in `0.0..=1.0`: an occurrence is applied only if the share of the model's margin it overturns is at most the gate (no gate: every occurrence is applied)

### `upos.rs` -- Universal POS Tags

- **`Upos`** -- The 17 Universal Dependencies POS tags (`NOUN`, `VERB`, ...)

### `corpus.rs` -- Corpora

- **`Corpus`** -- A text of segmented sentences, with or without UPOS tags. `read(paths, format)` reads files (not on wasm32), and `parse(text, format)` a string; they find out the separator of the words and whether they have tags; `append(other)`, `is_tagged()`, `sentences()`
- **`CorpusFormat`** -- What separates the words: `Space` or `Tsv`

### `train.rs` -- Training from a Corpus

One call from a `Corpus` to a finished model (issue #504; see [Corpus and Training](../litsea/train.md)). The corpus is first brought to the form in which the segmenter reads a sentence (issue #548). The features go to the learner without a file in between. Backs the CLI's `litsea train`.

- **`segmentation(...)`** -- Trains a 2-class averaged perceptron and collapses its two weights per feature to one
- **`pos(...)`** -- Trains the boundary weights and the tagger of a POS model
- **`adaboost(...)`** -- Trains a segmentation model by boosting, optionally going on from another model
- **`TwoStageFeatureSet`** -- Which features the tagger of a POS model is trained with (`Fast`, `Balanced`, `Full`)

### `error.rs` -- Error Handling

- **`LitseaError`** -- Error enum (`Io`, `InvalidData`, `InvalidInput`, `Unsupported`, `NothingLearned`, `PosUnavailable`, and `Download` with the `remote_model` feature). Marked `#[non_exhaustive]`, so downstream `match` expressions need a wildcard arm
- **`Result<T>`** -- Alias used by every fallible API

### `metrics.rs` -- Evaluation Metrics

- **`BinaryMetrics`** -- Accuracy, precision, recall, confusion matrix (`train::adaboost`)
- **`MulticlassMetrics`** -- Accuracy and macro-averaged precision/recall (`train::segmentation`)
- **`TwoStageMetrics`** -- One `MulticlassMetrics` per stage of a POS model (`stage1`, `stage2`)

### `evaluation.rs` -- Held-Out Evaluation Metrics

While `metrics.rs` reports in-sample quality (measured on the training data itself, as printed by `train`), this module computes held-out quality: it compares a `Segmenter`'s output against a gold `Corpus` using character-offset spans, so predicted and gold tokens can be matched exactly regardless of tokenization differences elsewhere in the sentence.

- **`SegmentationMetrics`** -- Word and boundary precision/recall/F1 for word segmentation, produced by `evaluate_segmentation(segmenter, gold)`
- **`PosMetrics`** -- Wraps a `SegmentationMetrics` plus tagged-word precision/recall/F1, produced by `evaluate_pos(segmenter, gold)` (an error with a segmentation model or a corpus without tags)
- Backs the CLI's `litsea evaluate` subcommand

### `adaboost.rs` -- AdaBoost Learner (private)

Boosting over the features of the boundary model: each round picks the one feature that separates words best (see [AdaBoost](../algorithm/adaboost.md)). `train::adaboost` fills it with instances and takes its weights.

### `perceptron.rs` -- Averaged Perceptron Learner (private)

The multiclass learner behind `train::segmentation` and both stages of `train::pos` (see [Averaged Perceptron](../algorithm/averaged-perceptron.md)). Each distinct feature gets a number, by which the training instances and the weights, one per class, refer to it, so its text is in memory once.

### `features.rs` -- Boundary Features for Training (private)

`FeatureWriter` writes the features of every position of a sentence as strings, from the templates of `packed_model.rs`.

### `packed_model.rs` -- Feature Templates and Packed Boundary Tables (private)

Internal module holding the declarative feature-template table (`TEMPLATES`, the single source of truth for all feature consumers), the load-time parser that converts model feature strings into packed integer keys, and `PackedModel` -- the boundary weights compiled into the merged/direct-indexed tables read by `segment()`'s two-pass scorer, with the tag-dependent templates folded into four sequential-pass tables. Not part of the public API.

### `packed_two_stage.rs` -- Packed Two-Stage Tagging Tables (private)

Internal module that compiles the tagger and the lexicon of a POS model into the dense scoring tables `segment_with_pos()` reads, mirroring what `packed_model.rs` does for the boundary weights: a surface map covering the lexicon and dominance-skip tags (surfaces of up to three characters keyed by their packed character codes), dense per-class rows in one arena for the word-surface weights and the char-valued word-feature templates (from `word_features.rs`), and dense tables for the type-valued and word-length templates. The tagger reads the sentence's characters and types from the `SegmentBuffer` the boundary pass filled. Not part of the public API.

### `normalize.rs` -- Input Normalization (private)

Internal module that brings a sentence to the form the bundled models were trained on (issue #359), without rewriting the caller's string: a table of the characters that are stable under NFC (NFC_QC=Yes with combining class 0), whose bit `language.rs` folds into its type table so the segmenter tests a whole sentence after reading it; the NFC quick check for the rest; normalization run by run, giving every character of the result the byte offset in the input that a word range should use; and the move of a Vietnamese tone mark from the second vowel of `oa`, `oe` or `uy` to the first, the Persian letters for the Arabic ones that stand for them, the ASCII quotation mark and apostrophe for the Hebrew and the curly ones, and the Romanian letters with a comma below for those with a cedilla (each language names its own rewrite in its settings). `segmenter.rs` applies them to each sentence, `user_dictionary.rs` to each word, and `corpus.rs` to the sentences of a training corpus, whose words `normalize_words` keeps apart (issue #548). Not part of the public API.

### `whole_word.rs` -- The String a Boundary Is In (private)

Internal module of the `WD1` template (issue #463), which Persian, Indonesian, Hebrew, Italian, Arabic and Polish use: it finds the unit that a gap is inside of, writes the feature string for training and for the reference scorer, and keeps the weights of a model by unit, so that the packed scorer looks each unit of a sentence up once for all of its gaps. Not part of the public API.

### `known_words.rs` -- Whether the Parts of That String Are Words (private)

Internal module of the `KW1` and `KW2` templates (issue #442), which Hebrew, Turkish and Arabic use: `KnownWords` collects the words of a training corpus, and leaves those of a unit itself out when the features of the unit are written. For a model, it finds the known words of each unit once, in a trie of the words of the model and in that of the user dictionary, and keeps the weights by the letters next to the gap. Not part of the public API.

### `trie.rs` -- A Set of Words (private)

Internal module with the trie that `user_dictionary.rs` and `known_words.rs` look words up in, from a character of a sentence on. Not part of the public API.

### `word_features.rs` -- Stage-2 Word Feature Templates (private)

Internal module defining the word-level feature templates used by the two-stage tagger's stage 2 (surface, word length, first/last char and type, context chars/types/bigrams, ...). It is the single source of truth for the template set: `train.rs` writes feature strings with `write_word_features`, and `packed_two_stage.rs` compiles the same strings back into integer keys with `parse_word_feature`, pinned against each other by a round-trip test. Not part of the public API.

### `model_io.rs` -- Reading a Path or a URL (private)

The bytes behind the URI that `Model::load` takes: a plain path, `file://`, or `http(s)://` with the `remote_model` feature.

### `model_file.rs` -- Writing Model Files (private)

Writes a model to a file next to its destination, which then takes its place, so that a model that is there already stays until the new one is complete. It refuses to replace a file that is not a model: it is most likely a corpus, given in the wrong place.

## Public Exports

The library's `lib.rs` has these public modules, and re-exports the main types:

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
