# Model

A `Model` is what training gives and what a [`Segmenter`](segmenter.md)
segments with. It knows its language and its kind, so nothing else has to be
told to use it. [Model File Format](../advanced/model-file-format.md)
describes the file.

## Reading and Writing

| Function | Description |
|----------|-------------|
| `Model::open(path)` | Reads a model file. Not available on wasm32 |
| `Model::from_bytes(bytes)` | Reads a model from the content of a file |
| `Model::load(uri).await` | Reads a model from a path, a `file://` path or an `http(s)://` URL. A URL needs the `remote_model` feature (see [Remote Model Loading](../advanced/remote-model-loading.md)) |
| `save(path)` | Writes a model file. A model that is already there stays until the new one is complete. Not available on wasm32 |
| `write_to(writer)` | Writes the content of a model file to a writer. The same model always gives the same bytes |
| `Model::check_destination(path)` | Checks before a long training that the model can be saved there. A file that is not a model is an error, because it is most likely a corpus given in the wrong place. Not available on wasm32 |

A file that is not a complete model is an error (see [What Is
Refused](../advanced/model-file-format.md#what-is-refused)), and so is a model
of Litsea 0.20 or earlier, which does not name its language.

```rust
use std::path::Path;

use litsea::{Language, Model, ModelKind, Segmenter};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;
assert_eq!(model.language(), Language::Japanese);
assert_eq!(model.kind(), ModelKind::Pos);

let segmenter = Segmenter::new(model);
```

## Looking Into a Model

| Method | Returns |
|--------|---------|
| `language()` | The `Language` the model is for |
| `kind()` | `ModelKind::Segmentation`, or `ModelKind::Pos` for a model that also gives the UPOS tags |
| `num_features()` | How many features decide where words start |
| `bias()` | The score of a position without any of these features. A position of a score of zero or more starts a word |
| `is_tag_free()` | Whether no feature reads the boundaries decided before it (see [Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models)) |
| `num_words()` | How many words a POS model knows the tags of |
| `num_tagger_features()` | How many features decide which tag a word gets |
| `tags()` | The tags that a POS model gives to words it has not seen |
| `dominance()` | The share of its occurrences that the most frequent tag of a word needs, for the word to get that tag without the classifier. `None` for a segmentation model |

[`litsea model info`](../litsea-cli/model.md#model-info) prints them.

## Pruning

`pruned(count)` gives a copy of a segmentation model that has only the `count`
features with the largest weights, by absolute value, as [`litsea model
prune`](../litsea-cli/model.md#model-prune) does. `SegmentationOptions::prune`
keeps the same features, but trains again with these alone (see
[Pruning](../training-guide/training-models.md#pruning)). A POS model cannot
be pruned.
