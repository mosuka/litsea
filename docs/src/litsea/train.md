# Corpus and Training

The modules `litsea::corpus` and `litsea::train` train a model from a corpus
in one call. They are what [`litsea train`](../litsea-cli/train.md) uses.

## Example

```rust
use std::sync::atomic::AtomicBool;

use litsea::train::{self, SegmentationOptions};
use litsea::{Corpus, Language, Segmenter};

fn main() -> litsea::Result<()> {
    let corpus = Corpus::parse("これ は テスト です\nそれ は ペン です\n", None)?;
    let options = SegmentationOptions {
        epochs: 20,
        ..SegmentationOptions::default()
    };
    let (model, metrics) = train::segmentation(
        Language::Japanese,
        &corpus,
        &options,
        &AtomicBool::new(true),
        None,
    )?;
    println!("Accuracy: {:.2}%", metrics.accuracy);

    let segmenter = Segmenter::new(model);
    assert_eq!(segmenter.segment("これはペンです"), ["これ", "は", "ペン", "です"]);
    Ok(())
}
```

## Corpus

A `Corpus` is a text of segmented sentences, one per line. [Corpus
Format](../litsea-cli/train.md#corpus-format) describes the forms.

| Method | Description |
|--------|-------------|
| `Corpus::parse(text, format)` | Reads a corpus. `format` is `Some(CorpusFormat::Space)`, `Some(CorpusFormat::Tsv)`, or `None` to read it from the text. An error names the line that does not fit |
| `Corpus::read(paths, format)` | Reads corpus files as one corpus. `format` is as for `parse`, for all files. An error names the file. Not available on wasm32 |
| `append(other)` | Adds the sentences of another corpus, which may have another form |
| `is_tagged()` | Whether every word has a UPOS tag |
| `sentences()` | The sentences, each as a `Vec<CorpusWord>`: pairs of the word and its tag, `(&str, Option<Upos>)` |

## Training Functions

| Function | Returns | Options |
|----------|---------|---------|
| `train::segmentation(language, corpus, options, running, after_epoch)` | `(Model, MulticlassMetrics)`: a segmentation model, trained as an averaged perceptron | `SegmentationOptions`: `epochs`, `tag_free`, `prune` |
| `train::pos(language, corpus, options, running, after_epoch)` | `(Model, TwoStageMetrics)`: a model that also gives the UPOS tags. The corpus must be tagged | `PosOptions`: `epochs`, `feature_set`, `dominance` |
| `train::adaboost(language, corpus, options, base, running)` | `(Model, BinaryMetrics)`: a segmentation model trained by boosting, from `base` on if there is one, which must be a model that boosting gave | `AdaBoostOptions`: `iterations`, `threshold`, `tag_free` |

The options have the defaults of the command line.

- `running` is an `AtomicBool`. When another thread, or a signal handler,
  sets it to `false`, the training ends and gives the model as it is by then.
  If it has learned nothing by then, the result is
  `LitseaError::NothingLearned`. A model of `train::pos` has two stages, and
  both must have learned something
- `after_epoch` is called after every epoch with the number of the epoch,
  from 1, and the model that training for that many epochs would give. Score
  it on a held-out corpus to choose `epochs`. It costs time, so pass `None`
  if you do not need it. An error that it returns ends the training
- With `SegmentationOptions::prune`, the model is trained a second time, for as
  many epochs, with the features that are kept alone. `after_epoch` is called
  for the epochs of that training only
- The metrics are those of the model on the corpus

The functions touch no files, so they work on `wasm32-unknown-unknown` too.
`Model::save` writes the model to a file, and `Model::check_destination` finds
out before a long training whether it can (see
[Model](model.md#reading-and-writing)).

## Features of the Tagger

`PosOptions::feature_set` is a `TwoStageFeatureSet`: which of the 23
[templates](../algorithm/feature-extraction.md) the tagger of a POS model is
trained with. The words are the same with all three, because the tagger does
not decide where they start; only the quality of the tags and the speed
differ (see [Choosing a stage-2 feature
set](../algorithm/two-stage-tagging.md#choosing-a-stage-2-feature-set)).

| Feature set | Features |
|-------------|----------|
| `Fast` (default) | The word, its length, the character types of its first and last character, the characters next to it and their types, and its prefix and suffix of two characters |
| `Balanced` | Those of `Fast`, the first and the last character, and the character types of the whole word |
| `Full` | All 23 |

Its names parse without regard to case (`"full".parse()?`), and any other name
is a `ParseTwoStageFeatureSetError`. The enum is `#[non_exhaustive]`, so a
`match` needs a wildcard arm.
