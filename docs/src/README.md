# Introduction

**L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis

**Litsea** is an extremely compact word segmentation and POS (Part-of-Speech) tagging library implemented in Rust, inspired by [TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) and [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker). It does not rely on large-scale dictionaries: one algorithm serves every language, with a compact pre-trained model for each.

Word segmentation uses a **binary classification** model with one weight per feature (the bundled segmentation models are trained as 2-class Averaged Perceptrons and collapsed to that form without loss). POS tagging, with the [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) tagset, adds a word-level tagger in a two-stage architecture.

## Litsea or Lindera?

Litsea and [Lindera](https://github.com/lindera/lindera) are sister projects with different approaches:

| | Litsea | Lindera |
|---|--------|---------|
| Approach | Compact pre-trained models | Morphological dictionaries |
| Output | Words and UPOS tags | Words and the details in the dictionary, such as readings and base forms |
| Choose it when | You want a small footprint, and words and POS tags are enough | You need detailed morphological information |

## Key Features

- **Fast and safe Rust implementation** -- built with Rust's safety guarantees and performance
- **Compact pre-trained models** -- the segmentation models (`<language>.model`) are ~86 KB-3.7 MB, small enough to embed directly in applications or serve over HTTP
- **No dictionary required** -- segmentation is driven by a statistical model; an optional user dictionary (`UserDictionary`, `segment --user-words`) forces words of your choice into single tokens without retraining
- **Two-stage POS tagging** -- segments with a binary boundary classifier and tags each word via a candidate-tag lexicon plus a word-level tagger, adding little cost over plain segmentation
- **Multilingual support** -- Japanese, Chinese (Simplified/Traditional), Korean, English and others (see [Supported Languages](language-support/overview.md#supported-languages))
- **Model training capabilities** -- train custom models using AdaBoost or Averaged Perceptron with your own corpora
- **Remote model loading** -- load models from HTTP/HTTPS URLs (opt-in `remote_model` feature) or local files
- **Simple and extensible API** -- easy to integrate into Rust projects as a library

## How It Works

Litsea treats word segmentation as a **binary classification problem**: for each character position in a sentence, the model predicts whether it is a **word boundary** (+1) or **not a boundary** (-1). The classifier uses character n-gram features and character type information specific to each language.

```text
Input:  "これはテストです。"
         こ れ は テ ス ト で す 。
         B  O  B  B  O  O  B  O  B   ← word-start predictions (japanese.model)
Output: ["これ", "は", "テスト", "です", "。"]
```

### POS Tagging

Litsea also supports **POS (Part-of-Speech) tagging** in addition to word segmentation, through the two-stage architecture: the sentence is segmented by a binary boundary classifier, then each word is tagged through a candidate-tag lexicon plus a word-level tagger.

Stage 1 labels each character position `B` (a word starts here) or `O` (continuation), and stage 2 tags each resulting word with one of the 17 UPOS tags.

The POS tags follow the [Universal Dependencies](https://universaldependencies.org/) **UPOS tagset** (17 POS tags).

```text
Input:  "今日はいい天気ですね。"
Output: 今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

## Name Origin

Litsea is named after *Litsea cubeba* (Aomoji), a small tree in the same laurel family (Lauraceae) as Lindera (Kuromoji). It also stands for **L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis.

## Current Version

Litsea v0.20.0 -- Rust Edition 2024, minimum Rust version 1.101.

## Links

- [GitHub Repository](https://github.com/mosuka/litsea)
- [crates.io](https://crates.io/crates/litsea)
- [API Documentation (docs.rs)](https://docs.rs/litsea)
- [Japanese Documentation (日本語)](../ja/)
