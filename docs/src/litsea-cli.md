# CLI Reference Overview

The `litsea` CLI segments text into words, trains and scores models, and makes the corpora to train them on.

The CLI binary is built with the library's `remote_model` feature enabled, so `http(s)://` model URIs work out of the box -- unlike the `litsea` library itself, whose default features do not include remote loading.

## Usage

```sh
litsea <COMMAND> [OPTIONS] [ARGS]
```

## Commands

| Command | Description |
|---------|------------|
| [`train`](litsea-cli/train.md) | Train a model from a corpus |
| [`segment`](litsea-cli/segment.md) | Segment text into words using a trained model |
| [`evaluate`](litsea-cli/evaluate.md) | Evaluate a model against a held-out gold corpus |
| [`model`](litsea-cli/model.md) | Show what a model file holds, or prune it |
| [`corpus`](litsea-cli/corpus.md) | Make a training corpus from a treebank |

## Global Options

| Option | Description |
|--------|------------|
| `-h`, `--help` | Show help information |
| `-V`, `--version` | Show version number |

## Exit Status

| Status | Meaning |
|--------|---------|
| `0` | Success, including `--help`, `--version`, and a downstream pipe that closes early while `segment` is writing |
| `1` | The command failed while running; the message is printed to stderr as `Error: <message>` (for example a missing model file, a model of Litsea 0.20 or earlier, an invalid `--user-words` file, a `--user-words-gate` outside `0.0..=1.0`, a corpus or a treebank with a broken line, or an input line with a tab inside for `segment --format tsv`) |
| `2` | The arguments could not be parsed (for example an unknown option, an unsupported `--language`, `train` without `--language`, `--threads 0`, or `--user-words-gate` without `--user-words`); the parser prints the error to stderr |

## Typical Workflow

```mermaid
flowchart LR
    A["1. scripts/corpus/download_udtreebank.sh"] --> B["2. litsea corpus convert"]
    B --> C["3. litsea train"]
    C --> D["4. litsea evaluate"]
    D --> E["5. litsea segment"]
```

1. Download a UD treebank: `conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)`
2. Convert it to a corpus: `litsea corpus convert --format space "$conllu_file" corpus.txt` (without `--format space` for a language written with spaces)
3. Train a model: `litsea train -l japanese --epochs 50 corpus.txt my.model`
4. Score it on text that was not trained on: `litsea evaluate my.model gold.txt`
5. Segment text: `echo "text" | litsea segment my.model`

For a model that also tags the words, add `--pos` to step 3. Step 4 scores the
tags too, since `corpus convert` writes them, and step 5 prints them. See [Two-Stage Tagging](algorithm/two-stage-tagging.md) for the
architecture, and the [Training Guide](training-guide.md) for more about
every step.
