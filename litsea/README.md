# Litsea

Litsea is an extremely compact word segmentation and POS (Part-of-Speech) tagging software implemented in Rust, inspired by [TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) and [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker). Unlike traditional morphological analyzers such as [MeCab](https://taku910.github.io/mecab/) and [Lindera](https://github.com/lindera/lindera), Litsea does not rely on large-scale dictionaries but instead performs segmentation and POS tagging using compact pre-trained models. It features a fast and safe Rust implementation along with learners designed to be simple and highly extensible.

The library provides the following key modules:

- `segmenter` — Word segmentation (AdaBoost) and two-stage segmentation + POS tagging
- `corpus` — Corpora of segmented sentences, with or without POS tags
- `train` — Training a model from a corpus
- `extractor` — Feature extraction from corpora (with or without POS annotations)
- `adaboost` — AdaBoost binary classifier for word boundary detection
- `two_stage` — Two-stage POS model: boundary classifier + candidate-tag lexicon + word-level tagger
- `perceptron` — Averaged Perceptron, the training-side learner behind both two-stage stages
- `upos` — UPOS (Universal POS) tagset enum (17 tags from [Universal Dependencies](https://universaldependencies.org/u/pos/))
- `language` — Language enum, with every supported language

There is a small plant called Litsea cubeba (Aomoji) in the same camphoraceae family as Lindera (Kuromoji). This is the origin of the name Litsea.

## How to build Litsea

Litsea is implemented in Rust. To build it, follow these steps:

### Prerequisites

- Install Rust (stable channel) from [rust-lang.org](https://www.rust-lang.org/).
- Ensure Cargo (Rust’s package manager) is available.

### Build Instructions

1. **Clone the Repository**

   If you haven't already cloned the repository, run:

   ```sh
   git clone https://github.com/mosuka/litsea.git
   cd litsea
   ```

2. **Obtain Dependencies and Build**

   In the project's root directory, run:

   ```sh
   cargo build --release
   ```

   The `--release` flag produces an optimized build.

3. **Verify the Build**

   Once complete, the executable will be in the `target/release` folder. Verify by running:

   ```sh
   ./target/release/litsea --help
   ```

### Additional Notes

- Using the latest stable Rust ensures compatibility with dependencies and allows use of modern features.
- Run `cargo update` to refresh your dependencies if needed.

## How to train models

Prepare a corpus with words separated by spaces in advance.

- corpus.txt

    ```text
    Litsea は TinySegmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。

    ```

Train a model from the corpus. `-l` names the language, and `--epochs` sets how many times to go through the corpus:

```sh
./target/release/litsea train -l japanese --epochs 50 ./corpus.txt ./my.model
```

See [Training Guide](https://mosuka.github.io/litsea/en/training-guide.html) for how to prepare a corpus from a treebank.

## How to segment sentences into words

Use a trained model to segment sentences, here the bundled `japanese.model`:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | ./target/release/litsea segment -l japanese ./models/japanese.model
```

The output will look like:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

## How to segment sentences with POS tagging

Use `Segmenter::with_two_stage_learner()` and `segment_with_pos()` for word segmentation and POS tagging with a two-stage model (trained with `litsea train --pos`):

```rust
use litsea::language::Language;
use litsea::segmenter::Segmenter;
use litsea::two_stage::TwoStageLearner;

// Load a two-stage POS model
let mut learner = TwoStageLearner::new();
// learner.load_model("./models/japanese_pos.model").await?;

let segmenter = Segmenter::with_two_stage_learner(Language::Japanese, learner);

let tokens = segmenter.segment_with_pos("これはテストです。")?;
for (word, pos) in &tokens {
    println!("{}/{}", word, pos);
}
```

The result is a `Vec<(String, Upos)>` where each element is a word paired with its UPOS tag (e.g., `NOUN`, `VERB`, `ADP`, `PUNCT`).

## Pre-trained models

The repository's `models/` directory holds the bundled segmentation models (`<language>.model`) and two-stage POS models (`<language>_pos.model`). See [Pre-trained Models](https://mosuka.github.io/litsea/en/pre-trained-models.html) for their training corpora and held-out accuracy.

## How to retrain existing models

To add data, train again on the old corpus and the new one; `train` takes several files:

```sh
./target/release/litsea train -l japanese --epochs 50 ./corpus.txt ./new_corpus.txt ./my.model
```

## License

This project is distributed under the MIT License.  
It also contains code originally developed by Taku Kudo and released under the BSD 3-Clause License.  
See the LICENSE file for details.
