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

    let segmenter = Segmenter::with_learner(Language::Japanese, model);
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
| `train::segmentation(language, corpus, options, running, after_epoch)` | `(AdaBoost, MulticlassMetrics)`: a segmentation model, trained as an averaged perceptron | `SegmentationOptions`: `epochs`, `tag_free`, `prune` |
| `train::pos(language, corpus, options, running, after_epoch)` | `(TwoStageLearner, TwoStageMetrics)`: a model that also gives the UPOS tags. The corpus must be tagged | `PosOptions`: `epochs`, `feature_set`, `dominance` |
| `train::adaboost(language, corpus, options, base, running)` | `(AdaBoost, BinaryMetrics)`: a segmentation model trained by boosting, from `base` on if there is one, which must be a model that boosting gave | `AdaBoostOptions`: `iterations`, `threshold`, `tag_free` |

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
- The metrics are those of the model on the corpus, before pruning

Save a model with its `save_model(path)` or `save_model_to_writer(writer)`.
The functions touch no files, so they work on `wasm32-unknown-unknown` too.

The module `litsea::model_file` (not on wasm32) is for a program that trains
for long, as `litsea train` does: `check(path)` finds out before the training
whether the model can be written, and `write(path, model)` keeps a model that
is already there until the new one is complete.

## Pruning

`AdaBoost::pruned(count)` gives a copy of a segmentation model that has only
the `count` features with the largest weights, by absolute value. This is
what `SegmentationOptions::prune` and [`litsea model
prune`](../litsea-cli/model.md#model-prune) do. `AdaBoost::num_features()`
and `AdaBoost::is_tag_free()` tell what a model holds.
