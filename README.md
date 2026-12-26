# Litsea

Litsea is an extremely compact word segmentation and POS (Part-of-Speech) tagging software implemented in Rust, inspired by [TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) and [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker). Unlike traditional morphological analyzers such as [MeCab](https://taku910.github.io/mecab/) and [Lindera](https://github.com/lindera/lindera), Litsea does not rely on large-scale dictionaries but instead performs segmentation and POS tagging using compact pre-trained models. It features a fast and safe Rust implementation along with learners designed to be simple and highly extensible.

## Documentation

- [English Documentation](https://mosuka.github.io/litsea/en/)
- [Japanese Documentation (日本語ドキュメント)](https://mosuka.github.io/litsea/ja/)

## Key Features

- **Word Segmentation** using AdaBoost binary classification on character n-gram features
- **POS Tagging** with the UPOS (Universal POS) tagset from [Universal Dependencies](https://universaldependencies.org/u/pos/) (17 tags), via a two-stage architecture: a binary boundary classifier plus a word-level tagger with a candidate-tag lexicon (`--pos`)
- **Multilingual Support** for Japanese, Chinese, Korean, English and others (see [Supported Languages](docs/src/language-support/overview.md#supported-languages))
- **User Dictionary** — force words of your choice into single tokens at runtime, without retraining, and optionally fix their POS tags (`--user-words`, with an optional confidence gate)
- **Backward Compatible** — existing segmentation-only workflows continue to work as before

## Language bindings

Litsea is usable from other languages through bindings that live in this repository:

| Package | Language | Status |
|---------|----------|--------|
| [`litsea-python`](litsea-python/README.md) (PyPI: `litsea`) | Python 3.10+ | Available |
| [`litsea-nodejs`](litsea-nodejs/README.md) (npm: `litsea`) | Node.js 20+ | Available |
| [`litsea-php`](litsea-php/README.md) (Packagist: `mosuka/litsea`, installed with PIE) | PHP 8.3+ | Available |
| [`litsea-ruby`](litsea-ruby/README.md) (RubyGems: `litsea`) | Ruby 3.1+ | Available |
| [`litsea-wasm`](litsea-wasm/README.md) (npm: `litsea-wasm`) | Browser / Deno | Available |
| [`litsea-c`](litsea-c/README.md) (archives on the GitHub releases) | C / C++ | Available |
| [`litsea-go`](litsea-go/README.md) (Go: `github.com/mosuka/litsea/litsea-go`, with `litsea-c`) | Go 1.26+ | Available |
| [`litsea-dotnet`](litsea-dotnet/README.md) (NuGet: `Litsea`) | .NET 10+ | Available |
| [`litsea-java`](litsea-java/README.md) (Maven Central: `io.github.mosuka:litsea`) | Java 21+ | Available |
| [`litsea-android`](litsea-android/README.md) (Maven Central: `io.github.mosuka:litsea-android`) | Android 8.0+ | Available |

Bindings ship code only; models are supplied by the caller as a path, bytes, or URL. `litsea-binding-core` holds the logic they share.

```python
from litsea import Language, Segmenter

seg = Segmenter.open(Language.JAPANESE, "models/japanese.model")
seg.segment("これはテストです。")
# ['これ', 'は', 'テスト', 'です', '。']
```

Every binding also takes a user dictionary when it loads a model — `Segmenter.open(..., user_words=["雪だるま"])` in Python; see each package's README for its spelling.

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

Extract the information and features from the corpus. Use the `-l` flag to specify the language (`japanese` or its code `ja`, for example; [Supported Languages](docs/src/language-support/overview.md#supported-languages) has the values):

```sh
./target/release/litsea extract -l japanese ./corpus.txt ./features.txt
```

The output from the `extract` command is similar to:

```text
Feature extraction completed successfully.
```

Train the features output by the above command using AdaBoost. Use `-t` to set the weak classifier accuracy threshold and `-i` to set the maximum number of iterations:

```sh
./target/release/litsea train -t 0.0001 -i 20000 ./features.txt ./models/my_model.model
```

(The bundled segmentation models (`<language>.model`) are *not* produced this way — see [Pre-trained models](#pre-trained-models) below for their actual training procedure.)

The `train` command reports metrics computed on the training data (with enough iterations the model can fit the training corpus almost perfectly; evaluate on held-out text for a realistic quality estimate):

```text
Result Metrics:
  Accuracy: 100.00% ( 1075868 / 1075869 )
  Precision: 100.00% ( 161283 / 161284 )
  Recall: 100.00% ( 161283 / 161283 )
  Confusion Matrix:
    True Positives: 161283
    False Positives: 1
    False Negatives: 0
    True Negatives: 914585
```

## How to segment sentences into words

Use a trained model to segment sentences. Specify the language with `-l` and the model file. Here we use the bundled `japanese.model`:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | ./target/release/litsea segment -l japanese ./models/japanese.model
```

The output is:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

For another language, name the language and its model:

```sh
echo "한국어 단어 분할 테스트입니다." | ./target/release/litsea segment -l korean ./models/korean.model
echo "中文分词测试。" | ./target/release/litsea segment -l chinese ./models/chinese.model
echo "I don't know." | ./target/release/litsea segment -l english ./models/english.model
```

The tokens are separated by spaces, so with the model of a language whose text has spaces, such as Korean or English, a space token between two words prints as three spaces, and a space inside a Vietnamese word as one. Add `--format tsv` to separate the tokens with tabs instead (see [segment](https://mosuka.github.io/litsea/en/litsea-cli/segment.html#tab-separated-output---format-tsv)).

To keep specific words together without retraining, pass a user dictionary (a UTF-8 file with one word per line) with `--user-words`:

```sh
printf '雪だるま\n新幹線\n' > words.txt
printf '雪だるまを作る\n新幹線で帰る\n' | ./target/release/litsea segment --user-words words.txt -l japanese ./models/japanese.model
```

```text
雪だるま を 作る
新幹線 で 帰る
```

Without the dictionary, `japanese.model` splits these as `雪 だる ま を 作る` and `新 幹線 で 帰る`. With `--pos`, a word may also carry a UPOS tag after a TAB (`チャットGPT<TAB>PROPN`), which its tokens then get instead of the tagger's. See the [segment](https://mosuka.github.io/litsea/en/litsea-cli/segment.html) documentation for the semantics, the tags and the optional `--user-words-gate`.

## How to segment sentences with POS tagging

Litsea supports word segmentation and POS tagging using the `--pos` flag with a two-stage model (`*_pos.model`). POS tags follow the [UPOS tagset](https://universaldependencies.org/u/pos/) from Universal Dependencies (17 tags).

Use the pre-trained two-stage model to segment sentences with POS tags:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | ./target/release/litsea segment --pos -l japanese ./models/japanese_pos.model
```

The output is:

```text
Litsea/PROPN は/ADP Tiny/PROPN Segmenter/NOUN を/ADP 参考/NOUN に/ADP 開発/VERB さ/AUX れ/AUX た/AUX 、/PUNCT Rust/NOUN で/ADP 実装/VERB さ/AUX れ/AUX た/AUX 極めて/ADV コンパクト/ADJ な/AUX 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

## How to train two-stage POS models

POS model training uses [Universal Dependencies](https://universaldependencies.org/) Treebanks as training data. The workflow consists of three steps: prepare corpus, extract features, and train.

### Step 1: Prepare corpus from UD Treebank

Use `scripts/download_udtreebank.sh` to download a UD Treebank and `scripts/corpus_udtreebank.sh` to convert it to Litsea corpus format:

```sh
# Download UD Treebank and get CoNLL-U file path
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)

# Generate word segmentation corpus
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt

# Generate POS corpus
bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt
```

`-l` takes the code of a language, such as `ja` (the default) or `en`; [Preparing a Corpus](docs/src/training-guide/preparing-corpus.md) has the codes and the treebanks. The Lao corpora come from HVULao_NLP instead, through `scripts/download_hvulao.sh` and `scripts/corpus_hvulao.py` (see [Lao](docs/src/language-support/lao.md)), and the Classical Tibetan ones from Tibetan in Digital Communication, through `scripts/download_tibetan.sh` and `scripts/corpus_tibetan.py` (see [Classical Tibetan](docs/src/language-support/classical-tibetan.md)). The script clones UD release r2.19, the release the bundled POS models (`models/*_pos.model`) were trained on; pass `-r` to clone another release tag.

For a language whose text has spaces, such as Korean or English, add `-s` when generating the POS corpus so it keeps a literal space token wherever the original text had one. The bundled models of these languages are trained on this space-preserving corpus (issue #198; [How Languages Differ](docs/src/language-support/overview.md#how-languages-differ) lists them):

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l en -o /tmp)
bash scripts/corpus_udtreebank.sh -p -s "$conllu_file" pos_corpus.tsv
```

### Step 2: Extract two-stage features

Use the `--pos` flag with the `extract` command to extract the three feature files (stage-1 boundary features, stage-2 word-level features, and the candidate-tag lexicon) from the POS corpus:

```sh
./target/release/litsea extract --pos -l japanese ./pos_corpus.txt ./pos_features
```

For the space-preserving corpus, add `--format tsv` so `extract --pos` reads its tab-separated `word/POS` tokens. The bundled `english_pos.model` also uses the `full` stage-2 feature set (see [Extracting Features](docs/src/training-guide/extracting-features.md#two-stage-feature-extraction)):

```sh
./target/release/litsea extract --pos --format tsv --stage2-features full -l english ./pos_corpus.tsv ./pos_features
```

### Step 3: Train the two-stage model

Use the `--pos` flag with the `train` command to train a binary boundary classifier (stage 1) plus a word-level tagger (stage 2), assembled with the candidate-tag lexicon into a single `litsea-two-stage` model file (its first line declares format `v1` to `v4`, the version its stage-1 features need). Use `--num-epochs` to set the number of training epochs (the bundled `japanese_pos.model` uses 50; for the others, see [Pre-trained Models](docs/src/pre-trained-models.md#two-stage-pos-tagging-models)):

```sh
./target/release/litsea train --pos --num-epochs 50 ./pos_features ./models/japanese_pos.model
```

See [Two-Stage Tagging](docs/src/algorithm/two-stage-tagging.md) for the architecture and measured quality/speed figures.

## How to split text into sentences

Use the `scripts/split_sentences.sh` shell script to split text into sentences using regex-based rules. Each input line is treated as a paragraph and split into individual sentences:

```sh
echo "これはテストです。次の文です。" | bash scripts/split_sentences.sh -l ja
```

The `-l` flag is currently accepted but unused; the splitting rules are language-independent.

The output will look like:

```text
これはテストです。
次の文です。
```

## Pre-trained models

- **japanese.model**
  Trained on the [UD Japanese-GSD](https://github.com/UniversalDependencies/UD_Japanese-GSD) Treebank as a 2-class Averaged Perceptron, losslessly collapsed to AdaBoost-format scalar weights (see [Pre-trained Models](docs/src/pre-trained-models.md) for the procedure), with the character trigram templates (issue #336). Held-out word F1: 97.20%.

- **korean.model**
  Trained on the [UD Korean-GSD](https://github.com/UniversalDependencies/UD_Korean-GSD) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free (`extract --tag-free`), making it pointwise so `segment` skips its sequential scoring pass, and with some sentences joined into one line (issue #501). Held-out word F1: 99.88%.

- **chinese.model**
  Trained on the [UD Chinese-GSD](https://github.com/UniversalDependencies/UD_Chinese-GSD) Treebank (Traditional characters) and the [UD Chinese-GSDSimp](https://github.com/UniversalDependencies/UD_Chinese-GSDSimp) Treebank (the same sentences in Simplified characters), same collapsed-perceptron procedure as above. Held-out word F1: 90.46% on GSD, 90.33% on GSDSimp.

- **english.model**
  Trained on the [UD English-EWT](https://github.com/UniversalDependencies/UD_English-EWT) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free (`extract --tag-free`), with the character trigram templates (issue #336) and some sentences joined into one line (issue #501). Held-out word F1: 98.55%, and 98.51% on lines of up to five sentences.

- **thai.model**
  Trained on the [UD Thai-TUD](https://github.com/UniversalDependencies/UD_Thai-TUD) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above, keeping the tag-dependent templates, with the character trigram (issue #336) and 4-gram (issue #343) templates. Held-out word F1: 89.05%, up from 83.54% without either (see [Thai](docs/src/language-support/thai.md)).

- **classical_chinese.model**
  Trained on the [UD Classical_Chinese-Kyoto](https://github.com/UniversalDependencies/UD_Classical_Chinese-Kyoto) Treebank, as its sentences followed by its paragraphs, same collapsed-perceptron procedure as above but tag-free, with the base templates only (no `WC`, `TW` or `QW`). Kyoto's test split shares its works with the train split: held-out word F1 is 98.31% on it, and 95.21% on average over the train split's 8 works, each held out of training in turn (81.69% to 99.15% per work; see [Classical Chinese](docs/src/language-support/classical-chinese.md)).

- **vietnamese.model**
  Trained on the train and dev splits of the [UD Vietnamese-VTB](https://github.com/UniversalDependencies/UD_Vietnamese-VTB) Treebank with a space-preserving corpus, a quarter of its sentences with the punctuation attached and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with the syllable templates (issue #333). Vietnamese words can contain spaces (`sinh viên`), and the segmenter decides the two gaps around a space together. Held-out word F1: 90.88% on the test split (see [Vietnamese](docs/src/language-support/vietnamese.md)).

- **cantonese.model**
  Trained on the [UD Cantonese-HK](https://github.com/UniversalDependencies/UD_Cantonese-HK) Treebank, which has only a test split, five times, followed by the train split of UD Chinese-GSD, same collapsed-perceptron procedure as above but tag-free, with Chinese's templates (the base templates and `WC`) and a function-word class `F` of Cantonese words. Held-out word F1: 86.76% pooled over three of the treebank's four documents, each held out of training in turn, and 85.22% on the fourth, held out of every choice (see [Cantonese](docs/src/language-support/cantonese.md)).

- **lao.model**
  Trained on the training split of [HVULao_NLP](https://github.com/HaHVU/HVULao_NLP) (CC BY 4.0) with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free, with Thai's character types and templates (the character trigram and 4-gram templates, no `WC`). As for Vietnamese, the segmenter decides the two gaps around a space together. Held-out word F1: 85.36% on the test split of HVULao_NLP, which is not redistributed here (see [Lao](docs/src/language-support/lao.md) for the commands that rebuild it).

- **french.model**
  Trained on the train splits of the [UD French-GSD](https://github.com/UniversalDependencies/UD_French-GSD), [UD French-ParisStories](https://github.com/UniversalDependencies/UD_French-ParisStories) and [UD French-Rhapsodie](https://github.com/UniversalDependencies/UD_French-Rhapsodie) Treebanks with a space-preserving corpus, half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with English's seven character types and its templates (the character trigram templates, no `WC`). Held-out word F1: 99.77% on GSD, 99.73% on ParisStories, 99.61% on Rhapsodie (see [French](docs/src/language-support/french.md)).

- **classical_tibetan.model**
  Trained on the four texts of the [Classical Tibetan corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) of the project Tibetan in Digital Communication (CC BY 4.0) with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free, with the character trigram templates and syllable templates that read two syllables on each side of a tsheg (issue #416). The corpus has no test split: models trained the same way score word F1 91.47% on texts held out of training, 96.71%, 87.75% and 88.75% on its three groups of texts. For Classical, not modern, Tibetan (see [Classical Tibetan](docs/src/language-support/classical-tibetan.md)).

- **spanish.model**
  Trained on the train splits of the [UD Spanish-AnCora](https://github.com/UniversalDependencies/UD_Spanish-AnCora) and [UD Spanish-GSD](https://github.com/UniversalDependencies/UD_Spanish-GSD) Treebanks with a space-preserving corpus, half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.81% on GSD, 99.94% on AnCora (see [Spanish](docs/src/language-support/spanish.md)).

- **portuguese.model**
  Trained on the train splits of the UD Portuguese-[Bosque](https://github.com/UniversalDependencies/UD_Portuguese-Bosque) (the sentences from Folha de S. Paulo only), [Porttinari](https://github.com/UniversalDependencies/UD_Portuguese-Porttinari), [PetroGold](https://github.com/UniversalDependencies/UD_Portuguese-PetroGold), [PortJur](https://github.com/UniversalDependencies/UD_Portuguese-PortJur), [DANTEStocks](https://github.com/UniversalDependencies/UD_Portuguese-DANTEStocks) and [Alienista](https://github.com/UniversalDependencies/UD_Portuguese-Alienista) Treebanks with a space-preserving corpus, some of its sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.80% on Alienista, 99.92% on Porttinari (see [Portuguese](docs/src/language-support/portuguese.md)).

- **`<language>_pos.model`**, one for each language
  Two-stage word segmentation and POS tagging models trained on the UD GSD/EWT/TUD/Kyoto/VTB/HK Treebanks, for Chinese also on UD Chinese-GSDSimp, for Cantonese also on UD Chinese-GSD, for Lao on HVULao_NLP, its tags mapped to UPOS, for French on UD French-GSD, French-ParisStories and French-Rhapsodie, for Spanish on UD Spanish-AnCora and Spanish-GSD, for Portuguese on the six treebanks of its segmentation model, and for Classical Tibetan on the corpus of its segmentation model (see [How to train two-stage POS models](#how-to-train-two-stage-pos-models)). Held-out word/tagged-word F1: Japanese 97.11% / 93.20%, Chinese 90.70% / 81.99% on GSD and 90.79% / 82.04% on GSDSimp, Korean 99.84% / 93.89%, English 98.58% / 90.78%, Thai 89.09% / 77.79%, Classical Chinese 98.04% / 87.83% (95.10% / 80.71% on works held out of training), Vietnamese 90.69% / 80.17%, Cantonese 87.12% / 74.40% (pooled over three documents of UD Cantonese-HK, each held out of training in turn; 85.11% / 73.25% on the fourth), Lao 85.12% / 77.52%, French 99.79% / 94.78% on GSD, Classical Tibetan 91.67% / 87.01% (on texts held out of training), Spanish 99.81% / 93.25% on GSD and 99.94% / 96.13% on AnCora, Portuguese 99.80% / 92.47% on Alienista and 99.93% / 94.91% on Porttinari. The models of languages whose text has spaces are trained and evaluated on the same space-preserving corpus as their segmentation models above (issue #198), so their word F1 is directly comparable to those models' — see [docs/src/pre-trained-models.md](docs/src/pre-trained-models.md#two-stage-pos-tagging-models) for the protocol notes and the pre-#198 history.

## How to retrain existing models

You can further improve performance by resuming training from an existing model with new corpora:

```sh
./target/release/litsea train -t 0.0001 -i 20000 -m ./models/my_model.model ./new_features.txt ./models/my_model.model
```

(This incremental-retraining path applies to plain AdaBoost models. The bundled segmentation models (`<language>.model`) are retrained from scratch via the collapsed-perceptron procedure instead, not incrementally. `train --pos` does not support `-m`/incremental training at all.)

## License

This project is distributed under the MIT License.  
It also contains code originally developed by Taku Kudo and released under the BSD 3-Clause License.  
See the LICENSE file for details.
