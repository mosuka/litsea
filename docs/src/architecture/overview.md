# Architecture Overview

Litsea is designed as a compact word segmentation system that needs no dictionary. It treats word segmentation as a **binary classification problem** and learns word boundary patterns from character-level features, with one weight per feature.

## High-Level Data Flow

Litsea has two main workflows: **training** and **segmentation**. POS tagging runs both with a two-stage model, described at the end of this section.

### Training Pipeline

```mermaid
flowchart LR
    A["Corpus (text)"] --> B["Features of every position"]
    B --> C["Averaged Perceptron"]
    C --> D["One weight per feature"]
    D --> E["Model File (.model)"]
```

1. **Corpus preparation** -- Prepare text whose words are separated by spaces or tabs
2. **Feature extraction** -- `train::segmentation` (`litsea train`) classifies the characters by type and builds the features of every position between two characters
3. **Model training** -- An averaged perceptron with the classes "boundary" and "no boundary" goes through the corpus several times
4. **Collapse** -- The two weights of a feature become one, their difference, which decides the same way. [AdaBoost](../algorithm/adaboost.md) (`litsea train --adaboost`) trains such a model directly

See [Pre-trained Models](../pre-trained-models.md#training-procedure) for how the bundled models were trained. The segmentation pipeline below is the same for all of them.

### Segmentation Pipeline

```mermaid
flowchart LR
    F["Raw text"] --> G["Segmenter"]
    H["Model file"] --> G
    G --> I["Segmented words"]
```

1. **Model loading** -- Load a pre-trained model (from file or URL)
2. **Character classification** -- For each character in the input, determine its type code based on language-specific patterns
3. **Feature extraction** -- Stream character n-gram features for each position through a reused buffer using a sliding window
4. **Prediction** -- The sum of the weights of these features and the bias decides whether a word starts there

### POS Tagging Pipeline

POS tags come from the two-stage model: stage 1 is a binary boundary classifier that labels each character position `B` (a word starts here) or `O` (continuation), and stage 2 tags each resulting word with one of the 17 UPOS tags. `litsea train --pos` (`train::pos`) builds a POS model from a `word/POS` corpus, and `segment_with_pos()` (`litsea segment`) segments and tags the input with it (see [Two-Stage Tagging](../algorithm/two-stage-tagging.md)).

## Design Principles

- **No dictionary required** -- Unlike MeCab or Lindera, Litsea segments with a statistical model learned from character patterns alone; an optional user dictionary can force specific words into single tokens on top of it (`segment --user-words`, issue #263)
- **Compact models** -- the word-segmentation models (`<language>.model`) are ~86 KB-3.7 MB (see [Pre-trained Models](../pre-trained-models.md) for their accuracy); two-stage POS models are ~2.4-16 MB -- all still small enough to embed directly in applications, containing only the feature weights that matter
- **Language-agnostic framework** -- The core algorithm is the same for all languages; only the character type patterns and the feature-template set differ (all use the 38 base templates, and a language can add the `WC`, `TW`, `QW` and `SY` groups; see [How Languages Differ](../language-support/overview.md#how-languages-differ))
- **Simple extensibility** -- Adding a new language means adding a `Language` variant with its character type patterns, deciding whether it uses the `WC`, `TW`, `QW` and `SY` templates, and training a model (see [Adding a New Language](../language-support/adding-a-new-language.md))
