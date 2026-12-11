# CLI Reference Overview

The `litsea` CLI provides commands for word segmentation, model training, and text processing.

The CLI binary is built with the library's `remote_model` feature enabled, so `http(s)://` model URIs work out of the box -- unlike the `litsea` library itself, whose default features do not include remote loading.

## Usage

```sh
litsea <COMMAND> [OPTIONS] [ARGS]
```

## Commands

| Command | Description |
|---------|------------|
| [`extract`](litsea-cli/extract.md) | Extract features from a corpus for training |
| [`train`](litsea-cli/train.md) | Train a word segmentation model |
| [`segment`](litsea-cli/segment.md) | Segment text into words using a trained model |
| [`evaluate`](litsea-cli/evaluate.md) | Evaluate a model against a held-out gold corpus |

## Global Options

| Option | Description |
|--------|------------|
| `-h`, `--help` | Show help information |
| `-V`, `--version` | Show version number |

## Exit Status

| Status | Meaning |
|--------|---------|
| `0` | Success, including `--help`, `--version`, and a downstream pipe that closes early while `segment` is writing |
| `1` | The command failed while running; the message is printed to stderr as `Error: <message>` (for example a missing model file, an invalid `--user-words` file, a `--user-words-gate` outside `0.0..=1.0`, `--pos` combined with `--perceptron`, or an input line with a tab inside for `segment --format tsv`) |
| `2` | The arguments could not be parsed (for example an unknown option, an unsupported `--language`, `--threads 0`, or `--user-words-gate` without `--user-words`); the parser prints the error to stderr |

## Typical Workflow

### AdaBoost Workflow (Word Segmentation Only)

```mermaid
flowchart LR
    A["1. scripts/download_udtreebank.sh"] --> B["2. scripts/corpus_udtreebank.sh"]
    B --> C["3. litsea extract"]
    C --> D["4. litsea train"]
    D --> E["5. litsea segment"]
```

1. Download a UD Treebank: `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)`
2. Convert to corpus format: `bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt`
3. Extract features: `litsea extract -l japanese corpus.txt features.txt`
4. Train a model: `litsea train -t 0.0001 -i 20000 features.txt model.model`
5. Segment text: `echo "text" | litsea segment -l japanese model.model`

### Two-Stage Workflow (Word Segmentation with POS Tagging)

```mermaid
flowchart LR
    A["1. scripts/download_udtreebank.sh"] --> B["2. scripts/corpus_udtreebank.sh -p"]
    B --> C["3. litsea extract --pos"]
    C --> D["4. litsea train --pos"]
    D --> E["5. litsea segment --pos"]
```

1. Download a UD Treebank: `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)`
2. Convert to POS corpus format: `bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt`
3. Extract two-stage features: `litsea extract --pos -l japanese pos_corpus.txt features_prefix`
4. Train a two-stage model: `litsea train --pos --num-epochs 50 features_prefix model.model`
5. Segment with POS tags: `echo "text" | litsea segment --pos -l japanese model.model`

See [Two-Stage Tagging](algorithm/two-stage-tagging.md) for the
architecture, and [Training
Models](training-guide/training-models.md#two-stage-model-training) or
[`train`](litsea-cli/train.md#two-stage-model-training) for the full flag
reference.
