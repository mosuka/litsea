# Evaluation

Held-out quality evaluation of segmentation and POS tagging
(`litsea::evaluation`). This is the library API behind the
[`litsea evaluate`](../litsea-cli/evaluate.md) subcommand. The gold corpus is a
[`Corpus`](train.md#corpus), as for training.

## Metrics Types

```rust
pub struct SegmentationMetrics {
    pub word_precision: f64,     // %
    pub word_recall: f64,        // %
    pub word_f1: f64,            // %
    pub boundary_precision: f64, // %
    pub boundary_recall: f64,    // %
    pub boundary_f1: f64,        // %
    pub sentences: usize,
    pub gold_words: usize,
    pub predicted_words: usize,
}

pub struct PosMetrics {
    pub segmentation: SegmentationMetrics,
    pub tagged_precision: f64, // %: span and tag both match
    pub tagged_recall: f64,    // %
    pub tagged_f1: f64,        // %
}
```

Both are re-exported at the crate root. Tokens are matched by exact
character-offset spans over the concatenation of the gold tokens;
pure-whitespace tokens are excluded from scoring (the space-preserving
protocol of languages whose text has spaces, such as Korean and English; a
no-op for languages written without spaces). The word metrics count exact
span matches; the boundary metrics score the start offset of each token
except the sentence start (offset 0). `gold_words` and `predicted_words`
count non-whitespace tokens only. A percentage whose denominator is zero is
`0.0`, and so is an F1 whose precision and recall are both zero.

## Functions

### `evaluate_segmentation`

```rust
pub fn evaluate_segmentation(segmenter: &Segmenter, gold: &Corpus) -> SegmentationMetrics
```

Segments the concatenation of each gold sentence's words with
[`Segmenter::segment`](segmenter.md#segment) and scores the result. The tags of
the corpus, if there are any, are not used.

### `evaluate_pos`

```rust
pub fn evaluate_pos(segmenter: &Segmenter, gold: &Corpus) -> litsea::Result<PosMetrics>
```

Like `evaluate_segmentation` but drives [`Segmenter::segment_with_pos`](segmenter.md#segment_with_pos)
and additionally scores tagged words. Returns `LitseaError::PosUnavailable` if
the model of the segmenter is a segmentation model, and
`LitseaError::InvalidInput` if the corpus has no tags.

## Example

```rust
use std::path::Path;

use litsea::evaluation::evaluate_segmentation;
use litsea::{Corpus, Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese.model"))?);
let gold = Corpus::read(&["./resources/eval/japanese_gsd_test.tsv"], None)?;
let metrics = evaluate_segmentation(&segmenter, &gold);
println!("word F1: {:.2}%", metrics.word_f1);
```
