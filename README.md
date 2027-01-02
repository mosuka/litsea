# Litsea

**L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis

Litsea is an extremely compact word segmentation and POS (Part-of-Speech) tagging software implemented in Rust, inspired by [TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) and [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker). It does not rely on large-scale dictionaries: one algorithm serves every language, with a compact pre-trained model for each.

## Litsea or Lindera?

Litsea and [Lindera](https://github.com/lindera/lindera) are sister projects with different approaches:

| | Litsea | Lindera |
|---|--------|---------|
| Approach | Compact pre-trained models | Morphological dictionaries |
| Output | Words and UPOS tags | Words and the details in the dictionary, such as readings and base forms |
| Choose it when | You want a small footprint, and words and POS tags are enough | You need detailed morphological information |

## Documentation

- [English Documentation](https://mosuka.github.io/litsea/en/)
- [Japanese Documentation (日本語ドキュメント)](https://mosuka.github.io/litsea/ja/)

## Key Features

- **Word Segmentation** with a linear classifier on character n-gram features
- **POS Tagging** with the UPOS (Universal POS) tagset from [Universal Dependencies](https://universaldependencies.org/u/pos/) (17 tags), via a two-stage architecture: a binary boundary classifier plus a word-level tagger with a candidate-tag lexicon
- **Multilingual Support** for Japanese, Chinese, Korean, English and others (see [Supported Languages](docs/src/language-support/overview.md#supported-languages))
- **User Dictionary** — force words of your choice into single tokens at runtime, without retraining, and optionally fix their POS tags (`--user-words`, with an optional confidence gate)
- **Self-describing Models** — a model file names its language and says whether it tags, so the file is all you give

## Language bindings

Litsea is usable from other languages through bindings that live in this repository:

| Package | Language | Status |
|---------|----------|--------|
| [`litsea-python`](litsea-python/README.md) (PyPI: `litsea`) | Python 3.11+ | Available |
| [`litsea-nodejs`](litsea-nodejs/README.md) (npm: `litsea`) | Node.js 22+ | Available |
| [`litsea-php`](litsea-php/README.md) (Packagist: `mosuka/litsea`, installed with PIE) | PHP 8.3+ | Available |
| [`litsea-ruby`](litsea-ruby/README.md) (RubyGems: `litsea`) | Ruby 3.3+ | Available |
| [`litsea-wasm`](litsea-wasm/README.md) (npm: `litsea-wasm`) | Browser / Deno | Available |
| [`litsea-c`](litsea-c/README.md) (archives on the GitHub releases) | C / C++ | Available |
| [`litsea-go`](litsea-go/README.md) (Go: `github.com/mosuka/litsea/litsea-go`, with `litsea-c`) | Go 1.26+ | Available |
| [`litsea-dotnet`](litsea-dotnet/README.md) (NuGet: `Litsea`) | .NET 10+ | Available |
| [`litsea-java`](litsea-java/README.md) (Maven Central: `io.github.mosuka:litsea`) | Java 21+ | Available |
| [`litsea-android`](litsea-android/README.md) (Maven Central: `io.github.mosuka:litsea-android`) | Android 8.0+ | Available |

Bindings ship code only; models are supplied by the caller as a path, bytes, or URL. `litsea-binding-core` holds the logic they share.

```python
from litsea import Segmenter

seg = Segmenter.open("models/japanese.model")
seg.segment("これはテストです。")
# ['これ', 'は', 'テスト', 'です', '。']
```

Every binding also takes a user dictionary when it loads a model — `Segmenter.open(..., user_words=["雪だるま"])` in Python; see each package's README for its spelling.

## About the name

Litsea is named after *Litsea cubeba* (Aomoji), a small tree in the same laurel family (Lauraceae) as Lindera (Kuromoji). It also stands for **L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis.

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

Train a model from the corpus. Use the `-l` flag to specify the language (`japanese` or its code `ja`, for example; [Supported Languages](docs/src/language-support/overview.md#supported-languages) has the values), and `--epochs` to set how many times to go through the corpus:

```sh
./target/release/litsea train -l japanese --epochs 50 ./corpus.txt ./my.model
```

`train` prints how well the model fits the corpus. Evaluate it with `litsea evaluate` on text that was not trained on for a realistic quality estimate. The bundled models are made with this command too; the page of each language has the commands from the download to the models, to copy and run (see [Training Procedure](docs/src/pre-trained-models.md#training-procedure)), and [`train`](docs/src/litsea-cli/train.md) all options.

## How to segment sentences into words

Use a trained model to segment sentences, here the bundled `japanese.model`:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | ./target/release/litsea segment ./models/japanese.model
```

The output is:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

For another language, give its model:

```sh
echo "한국어 단어 분할 테스트입니다." | ./target/release/litsea segment ./models/korean.model
echo "中文分词测试。" | ./target/release/litsea segment ./models/chinese.model
echo "I don't know." | ./target/release/litsea segment ./models/english.model
```

The tokens are separated by spaces, so with the model of a language whose text has spaces, such as Korean or English, a space token between two words prints as three spaces, and a space inside a Vietnamese word as one. Add `--format tsv` to separate the tokens with tabs instead (see [segment](https://mosuka.github.io/litsea/en/litsea-cli/segment.html#tab-separated-output---format-tsv)).

To keep specific words together without retraining, pass a user dictionary (a UTF-8 file with one word per line) with `--user-words`:

```sh
printf '雪だるま\n新幹線\n' > words.txt
printf '雪だるまを作る\n新幹線で帰る\n' | ./target/release/litsea segment --user-words words.txt ./models/japanese.model
```

```text
雪だるま を 作る
新幹線 で 帰る
```

Without the dictionary, `japanese.model` splits these as `雪 だる ま を 作る` and `新 幹線 で 帰る`. With a model that tags, a word may also carry a UPOS tag after a TAB (`チャットGPT<TAB>PROPN`), which its tokens then get instead of the tagger's. See the [segment](https://mosuka.github.io/litsea/en/litsea-cli/segment.html) documentation for the semantics, the tags and the optional `--user-words-gate`.

## How to segment sentences with POS tagging

With a POS model (`*_pos.model`), `segment` tags the words too; `--no-pos` leaves the tags out. POS tags follow the [UPOS tagset](https://universaldependencies.org/u/pos/) from Universal Dependencies (17 tags).

Here with the bundled `japanese_pos.model`:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | ./target/release/litsea segment ./models/japanese_pos.model
```

The output is:

```text
Litsea/PROPN は/ADP Tiny/PROPN Segmenter/NOUN を/ADP 参考/NOUN に/ADP 開発/VERB さ/AUX れ/AUX た/AUX 、/PUNCT Rust/NOUN で/ADP 実装/VERB さ/AUX れ/AUX た/AUX 極めて/ADV コンパクト/ADJ な/AUX 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

## How to train two-stage POS models

POS model training uses [Universal Dependencies](https://universaldependencies.org/) Treebanks as training data. The workflow has two steps: prepare a corpus, and train.

### Step 1: Prepare corpus from UD Treebank

Use `scripts/corpus/download_udtreebank.sh` to download a UD Treebank and `litsea corpus convert` to make a corpus from it:

```sh
# Download UD Treebank and get CoNLL-U file path
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)

# Make a corpus
./target/release/litsea corpus convert --format space "$conllu_file" ./pos_corpus.txt
```

`-l` takes the code of a language, such as `ja` (the default) or `en`; [Preparing a Corpus](docs/src/training-guide/preparing-corpus.md) has the codes and the treebanks. The Lao corpora come from HVULao_NLP instead, through `scripts/corpus/download_hvulao.sh` and `scripts/corpus/corpus_hvulao.py` (see [Lao](docs/src/language-support/lao.md)), and the Classical Tibetan ones from Tibetan in Digital Communication, through `scripts/corpus/download_tibetan.sh` and `scripts/corpus/corpus_tibetan.py` (see [Classical Tibetan](docs/src/language-support/classical-tibetan.md)). The script clones UD release r2.19, the release the bundled POS models (`models/*_pos.model`) were trained on; pass `-r` to clone another release tag.

`--format space` is for a language written without spaces. For a language whose text has spaces, such as Korean or English, leave it out: the corpus then has tabs between the words, and a literal space token wherever the original text had one. The bundled models of these languages are trained on this space-preserving corpus (issue #198; [How Languages Differ](docs/src/language-support/overview.md#how-languages-differ) lists them):

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
./target/release/litsea corpus convert "$conllu_file" ./pos_corpus.tsv
```

`litsea corpus augment` and `litsea corpus join` then make such a corpus more like real text, with titles such as `Prof.` and several sentences per line (see [Preparing a Corpus](docs/src/training-guide/preparing-corpus.md#what-treebanks-do-not-show)).

### Step 2: Train the two-stage model

With the `--pos` flag, `train` trains a binary boundary classifier (stage 1) plus a word-level tagger (stage 2), and writes them with a lexicon of candidate tags as one model file:

```sh
./target/release/litsea train -l japanese --pos --epochs 50 ./pos_corpus.txt ./my_pos.model
```

The space-preserving corpus needs no option: `train` sees from its tabs what format it has. `--stage2-features full` gives a better but slower tagger, which most bundled models use (see [Training Models](docs/src/training-guide/training-models.md#word-segmentation-and-pos-tagging)):

```sh
./target/release/litsea train -l english --pos --stage2-features full --epochs 50 ./pos_corpus.tsv ./my_pos.model
```

A tagged corpus also trains a segmentation model, without `--pos`.

See [Two-Stage Tagging](docs/src/algorithm/two-stage-tagging.md) for the architecture and measured quality/speed figures.

## How to split text into sentences

Use the `scripts/corpus/split_sentences.sh` shell script to split text into sentences using regex-based rules. Each input line is treated as a paragraph and split into individual sentences:

```sh
echo "これはテストです。次の文です。" | bash scripts/corpus/split_sentences.sh -l ja
```

The `-l` flag is currently accepted but unused; the splitting rules are language-independent.

The output will look like:

```text
これはテストです。
次の文です。
```

## Pre-trained models

- **japanese.model**
  Trained on the [UD Japanese-GSD](https://github.com/UniversalDependencies/UD_Japanese-GSD) Treebank as a 2-class Averaged Perceptron, losslessly collapsed to one weight per feature (see [Pre-trained Models](docs/src/pre-trained-models.md) for the procedure), with the character trigram templates (issue #336). Held-out word F1: 97.16%.

- **korean.model**
  Trained on the [UD Korean-GSD](https://github.com/UniversalDependencies/UD_Korean-GSD) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free (`train --tag-free`), making it pointwise so `segment` skips its sequential scoring pass, and with some sentences joined into one line (issue #501). Held-out word F1: 99.90%.

- **chinese.model**
  Trained on the [UD Chinese-GSD](https://github.com/UniversalDependencies/UD_Chinese-GSD) Treebank (Traditional characters) and the [UD Chinese-GSDSimp](https://github.com/UniversalDependencies/UD_Chinese-GSDSimp) Treebank (the same sentences in Simplified characters), same collapsed-perceptron procedure as above. Held-out word F1: 90.73% on GSD, 90.62% on GSDSimp.

- **english.model**
  Trained on the [UD English-EWT](https://github.com/UniversalDependencies/UD_English-EWT) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free (`train --tag-free`), with the character trigram templates (issue #336) and some sentences joined into one line (issue #501). Held-out word F1: 98.52%, and 98.42% on lines of up to five sentences.

- **thai.model**
  Trained on the [UD Thai-TUD](https://github.com/UniversalDependencies/UD_Thai-TUD) Treebank with a space-preserving corpus, same collapsed-perceptron procedure as above, keeping the tag-dependent templates, with the character trigram (issue #336) and 4-gram (issue #343) templates. Held-out word F1: 89.00%, up from 83.54% without either (see [Thai](docs/src/language-support/thai.md)).

- **classical_chinese.model**
  Trained on the [UD Classical_Chinese-Kyoto](https://github.com/UniversalDependencies/UD_Classical_Chinese-Kyoto) Treebank, as its sentences followed by its paragraphs, same collapsed-perceptron procedure as above but tag-free, with the base templates only (no `WC`, `TW` or `QW`). Kyoto's test split shares its works with the train split: held-out word F1 is 98.25% on it, and 95.16% on average over the train split's 8 works, each held out of training in turn (81.59% to 99.07% per work; see [Classical Chinese](docs/src/language-support/classical-chinese.md)).

- **vietnamese.model**
  Trained on the train and dev splits of the [UD Vietnamese-VTB](https://github.com/UniversalDependencies/UD_Vietnamese-VTB) Treebank with a space-preserving corpus, a quarter of its sentences with the punctuation attached and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with the syllable templates (issue #333). Vietnamese words can contain spaces (`sinh viên`), and the segmenter decides the two gaps around a space together. Held-out word F1: 91.05% on the test split (see [Vietnamese](docs/src/language-support/vietnamese.md)).

- **cantonese.model**
  Trained on the [UD Cantonese-HK](https://github.com/UniversalDependencies/UD_Cantonese-HK) Treebank, which has only a test split, five times, followed by the train split of UD Chinese-GSD, same collapsed-perceptron procedure as above but tag-free, with Chinese's templates (the base templates and `WC`) and a function-word class `F` of Cantonese words. Held-out word F1: 86.76% pooled over three of the treebank's four documents, each held out of training in turn, and 85.22% on the fourth, held out of every choice (see [Cantonese](docs/src/language-support/cantonese.md)).

- **lao.model**
  Trained on the training split of [HVULao_NLP](https://github.com/HaHVU/HVULao_NLP) (CC BY 4.0) with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free, with Thai's character types and templates (the character trigram and 4-gram templates, no `WC`). As for Vietnamese, the segmenter decides the two gaps around a space together. Held-out word F1: 85.30% on the test split of HVULao_NLP, which is not redistributed here (see [Lao](docs/src/language-support/lao.md) for the commands that rebuild it).

- **french.model**
  Trained on the train splits of the [UD French-GSD](https://github.com/UniversalDependencies/UD_French-GSD), [UD French-ParisStories](https://github.com/UniversalDependencies/UD_French-ParisStories) and [UD French-Rhapsodie](https://github.com/UniversalDependencies/UD_French-Rhapsodie) Treebanks with a space-preserving corpus, half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with English's seven character types and its templates (the character trigram templates, no `WC`). Held-out word F1: 99.78% on GSD, 99.61% on ParisStories, 99.59% on Rhapsodie (see [French](docs/src/language-support/french.md)).

- **classical_tibetan.model**
  Trained on the four texts of the [Classical Tibetan corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) of the project Tibetan in Digital Communication (CC BY 4.0) with a space-preserving corpus, same collapsed-perceptron procedure as above but tag-free, with the character trigram templates and syllable templates that read two syllables on each side of a tsheg (issue #416). The corpus has no test split: models trained the same way score word F1 91.47% on texts held out of training, 96.71%, 87.75% and 88.75% on its three groups of texts. For Classical, not modern, Tibetan (see [Classical Tibetan](docs/src/language-support/classical-tibetan.md)).

- **spanish.model**
  Trained on the train splits of the [UD Spanish-AnCora](https://github.com/UniversalDependencies/UD_Spanish-AnCora) and [UD Spanish-GSD](https://github.com/UniversalDependencies/UD_Spanish-GSD) Treebanks with a space-preserving corpus, half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.80% on GSD, 99.94% on AnCora (see [Spanish](docs/src/language-support/spanish.md)).

- **portuguese.model**
  Trained on the train splits of the UD Portuguese-[Bosque](https://github.com/UniversalDependencies/UD_Portuguese-Bosque) (the sentences from Folha de S. Paulo only), [Porttinari](https://github.com/UniversalDependencies/UD_Portuguese-Porttinari), [PetroGold](https://github.com/UniversalDependencies/UD_Portuguese-PetroGold), [PortJur](https://github.com/UniversalDependencies/UD_Portuguese-PortJur), [DANTEStocks](https://github.com/UniversalDependencies/UD_Portuguese-DANTEStocks) and [Alienista](https://github.com/UniversalDependencies/UD_Portuguese-Alienista) Treebanks with a space-preserving corpus, some of its sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.80% on Alienista, 99.94% on Porttinari (see [Portuguese](docs/src/language-support/portuguese.md)).

- **russian.model**
  Trained on the train splits of the [UD Russian-GSD](https://github.com/UniversalDependencies/UD_Russian-GSD) and [UD Russian-Taiga](https://github.com/UniversalDependencies/UD_Russian-Taiga) (without its poems) Treebanks with a space-preserving corpus, half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types, the Cyrillic letters in the classes of the Latin ones, and French's templates. Held-out word F1: 99.28% on GSD, 99.23% on Taiga (see [Russian](docs/src/language-support/russian.md)).

- **german.model**
  Trained on the reviews and the web text of the train split of the [UD German-GSD](https://github.com/UniversalDependencies/UD_German-GSD) Treebank (without its news) with a space-preserving corpus, the text mended, the quotation marks and dashes of half of its sentences rewritten in typeset styles and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.84% on the Wikipedia sentences of [UD German-PUD](https://github.com/UniversalDependencies/UD_German-PUD), 99.89% on GSD (see [German](docs/src/language-support/german.md)).

- **persian.model**
  Trained on the train split of the [UD Persian-PerDT](https://github.com/UniversalDependencies/UD_Persian-PerDT) Treebank with a space-preserving corpus, some of its sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with the letters of the Arabic script as letters, and a template (`WD1`) that reads the whole string between two spaces or marks, for the words that meet without a space, such as `کتابش`. Held-out word F1: 99.76% (see [Persian](docs/src/language-support/persian.md)).

- **indonesian.model**
  Trained on the train splits of the [UD Indonesian-GSD](https://github.com/UniversalDependencies/UD_Indonesian-GSD) and [UD Indonesian-CSUI](https://github.com/UniversalDependencies/UD_Indonesian-CSUI) Treebanks and the news of [UD Indonesian-PUD](https://github.com/UniversalDependencies/UD_Indonesian-PUD) with a space-preserving corpus, the text of GSD mended, sentences added for attached words such as the `ku` of `rumahku`, and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and Persian's templates. Held-out word F1: 99.57% on the Wikipedia sentences of PUD, 99.55% on GSD, 99.38% on CSUI (see [Indonesian](docs/src/language-support/indonesian.md)).

- **hebrew.model**
  Trained on the train splits of the [UD Hebrew-IAHLTwiki](https://github.com/UniversalDependencies/UD_Hebrew-IAHLTwiki) and [UD Hebrew-IAHLTknesset](https://github.com/UniversalDependencies/UD_Hebrew-IAHLTknesset) Treebanks with a space-preserving corpus, some integers changed to decimals, larger numbers and ranges, and some sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types plus the Hebrew letters and marks, Persian's templates, and two that look up the words of the training data. Held-out word F1: 96.53% on IAHLTwiki, 96.85% on IAHLTknesset (see [Hebrew](docs/src/language-support/hebrew.md)).

- **turkish.model**
  Trained on the train splits of the [UD Turkish-BOUN](https://github.com/UniversalDependencies/UD_Turkish-BOUN) and [UD Turkish-Tourism](https://github.com/UniversalDependencies/UD_Turkish-Tourism) Treebanks, [UD Turkish-FrameNet](https://github.com/UniversalDependencies/UD_Turkish-FrameNet) and the news of [UD Turkish-PUD](https://github.com/UniversalDependencies/UD_Turkish-PUD) with a space-preserving corpus, the words of all four cut in one way, sentences added for abbreviations and other numbers, and some sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates and the two of Hebrew that look up the words of the training data. Held-out word F1: 99.43% on the Wikipedia sentences of PUD, 99.27% on BOUN (see [Turkish](docs/src/language-support/turkish.md)).

- **romanian.model**
  Trained on the train splits of the [UD Romanian-RRT](https://github.com/UniversalDependencies/UD_Romanian-RRT) (without three of its sources) and [UD Romanian-SiMoNERo](https://github.com/UniversalDependencies/UD_Romanian-SiMoNERo) Treebanks with a space-preserving corpus, the words of both cut in one way, sentences added for abbreviations and ordinals, each sentence again without its diacritics, and some sentences joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.67% on RRT, 99.94% on SiMoNERo (see [Romanian](docs/src/language-support/romanian.md)).

- **dutch.model**
  Trained on the train splits of the [UD Dutch-LassySmall](https://github.com/UniversalDependencies/UD_Dutch-LassySmall) and [UD Dutch-Alpino](https://github.com/UniversalDependencies/UD_Dutch-Alpino) (without 60 sentences) Treebanks with a space-preserving corpus, some sentences rewritten as typeset text, sentences added for abbreviations and the ends of sentences, and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates. Held-out word F1: 99.95% on LassySmall, 99.92% on Alpino (see [Dutch](docs/src/language-support/dutch.md)).

- **czech.model**
  Trained on the train split of the [UD Czech-CAC](https://github.com/UniversalDependencies/UD_Czech-CAC) Treebank and the news of [UD Czech-PUD](https://github.com/UniversalDependencies/UD_Czech-PUD) with a space-preserving corpus, numbers and units written for the wildcards of CAC, some sentences rewritten as typeset text, sentences added for abbreviations and other forms, each sentence again without its diacritics, and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and one more for small letters with a diacritic, and the base templates. Held-out word F1: 99.83% on the Wikipedia sentences of PUD, 100.00% on CAC (see [Czech](docs/src/language-support/czech.md)).

- **italian.model**
  Trained on the train and dev splits of the [UD Italian-TWITTIRO](https://github.com/UniversalDependencies/UD_Italian-TWITTIRO) and [UD Italian-MarkIT](https://github.com/UniversalDependencies/UD_Italian-MarkIT) Treebanks, the train split of [UD Italian-ParlaMint](https://github.com/UniversalDependencies/UD_Italian-ParlaMint) and the news of [UD Italian-PUD](https://github.com/UniversalDependencies/UD_Italian-PUD) with a space-preserving corpus, their words cut and tagged in one way, some sentences rewritten as typeset text, sentences added for abbreviations, verbs with pronouns and other forms, and some joined into one line, same collapsed-perceptron procedure as above but tag-free, with French's character types and templates and one template that reads the whole string between two spaces or marks. Held-out word F1: 99.86% on the Wikipedia sentences of PUD, 99.95% on ParlaMint, 99.89% on MarkIT and 99.48% on TWITTIRO (see [Italian](docs/src/language-support/italian.md)).

- **hindi.model**
  Trained on the news of the [UD Hindi-PUD](https://github.com/UniversalDependencies/UD_Hindi-PUD) Treebank and on 11,000 lines of the Hindi Wikipedia that a language model tagged ([resources/train](resources/train/README.md)), with a space-preserving corpus, some of the lines joined into one. Held-out word F1: 100.00% on the Wikipedia sentences of PUD (see [Hindi](docs/src/language-support/hindi.md)).

- **arabic.model**
  Trained on the news of the [UD Arabic-PUD](https://github.com/UniversalDependencies/UD_Arabic-PUD) Treebank and on 11,000 lines of the Arabic Wikipedia and 5,000 sentences of Tatoeba that a language model cut and tagged ([resources/train](resources/train/README.md)), with a space-preserving corpus, some of the lines joined into one. Held-out word F1: 99.55% on the Wikipedia sentences of PUD (see [Arabic](docs/src/language-support/arabic.md)).

- **afrikaans.model**
  Trained on the [UD Afrikaans-AfriBooms](https://github.com/UniversalDependencies/UD_Afrikaans-AfriBooms) Treebank and on 11,000 lines of the Afrikaans Wikipedia and 4,781 sentences of Tatoeba that a language model tagged ([resources/train](resources/train/README.md)), with a space-preserving corpus, some of the lines joined into one. Held-out word F1: 99.92% (see [Afrikaans](docs/src/language-support/afrikaans.md)).

- **marathi.model**
  Trained on the [UD Marathi-CMUPAN](https://github.com/UniversalDependencies/UD_Marathi-CMUPAN) and [UD Marathi-UFAL](https://github.com/UniversalDependencies/UD_Marathi-UFAL) Treebanks and on 21,000 lines of the Marathi Wikipedia and 5,000 sentences of Tatoeba that a language model tagged ([resources/train](resources/train/README.md)), with a space-preserving corpus, some of the lines joined into one. Held-out word F1: 100.00% on the 47 sentences of the UFAL test split (see [Marathi](docs/src/language-support/marathi.md)).

- **polish.model**
  Trained on [NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP) (CC BY 4.0), the part of the National Corpus of Polish that was tagged by hand, with a space-preserving corpus, sentences added for verbs with an ending and for words that look like one, and a copy of each paragraph without diacritics. Held-out word F1: 99.87% on the 500 Wikipedia sentences of UD Polish-PUD (see [Polish](docs/src/language-support/polish.md)).

- **`<language>_pos.model`**, one for each language
  Two-stage word segmentation and POS tagging models trained on the UD GSD/EWT/TUD/Kyoto/VTB/HK Treebanks, for Chinese also on UD Chinese-GSDSimp, for Cantonese also on UD Chinese-GSD, for Lao on HVULao_NLP, its tags mapped to UPOS, for French on UD French-GSD, French-ParisStories and French-Rhapsodie, for Spanish on UD Spanish-AnCora and Spanish-GSD, for Portuguese, Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech and Italian on the treebanks of their segmentation models, for Hindi, Arabic, Afrikaans, Marathi, Polish and Classical Tibetan on the corpora of their segmentation models (see [How to train two-stage POS models](#how-to-train-two-stage-pos-models)). Held-out word/tagged-word F1: Japanese 97.11% / 93.20%, Chinese 90.70% / 81.99% on GSD and 90.79% / 82.04% on GSDSimp, Korean 99.88% / 94.06%, English 98.57% / 90.78%, Thai 89.09% / 77.79%, Classical Chinese 98.04% / 87.83% (95.10% / 80.71% on works held out of training), Vietnamese 91.01% / 80.33%, Cantonese 87.12% / 74.40% (pooled over three documents of UD Cantonese-HK, each held out of training in turn; 85.11% / 73.25% on the fourth), Lao 85.32% / 77.60%, French 99.81% / 94.77% on GSD, Classical Tibetan 91.67% / 87.01% (on texts held out of training), Spanish 99.80% / 93.30% on GSD and 99.93% / 96.10% on AnCora, Portuguese 99.81% / 92.46% on Alienista and 99.92% / 94.91% on Porttinari, Russian 99.47% / 94.31% on GSD and 99.33% / 94.23% on Taiga, German 99.84% / 91.15% on the Wikipedia sentences of UD German-PUD and 99.90% / 93.18% on GSD, Persian 99.73% / 94.66%, Indonesian 99.58% / 92.56% on the Wikipedia sentences of UD Indonesian-PUD, 99.52% / 92.75% on GSD and 99.36% / 92.63% on CSUI, Hebrew 96.63% / 89.75% on UD Hebrew-IAHLTwiki and 97.02% / 91.48% on IAHLTknesset, Turkish 99.57% / 83.88% on the Wikipedia sentences of UD Turkish-PUD and 99.33% / 90.26% on UD Turkish-BOUN, Romanian 99.72% / 94.32% on UD Romanian-RRT and 99.90% / 95.74% on UD Romanian-SiMoNERo, Dutch 99.93% / 94.05% on UD Dutch-LassySmall and 99.96% / 93.22% on UD Dutch-Alpino, Czech 99.83% / 95.11% on the Wikipedia sentences of UD Czech-PUD and 100.00% / 97.14% on UD Czech-CAC, Italian 99.84% / 90.77% on the Wikipedia sentences of UD Italian-PUD, 99.95% / 93.96% on UD Italian-ParlaMint, 99.92% / 92.19% on UD Italian-MarkIT and 99.44% / 89.17% on UD Italian-TWITTIRO, Hindi 100.00% / 93.43% on the Wikipedia sentences of UD Hindi-PUD, Arabic 99.50% / 93.16% on those of UD Arabic-PUD, Afrikaans 99.94% / 96.46%, Marathi 100.00% / 87.77% on UD Marathi-UFAL and 99.89% / 90.88% on UD Marathi-CMUPAN, Polish 99.86% / 95.81% on the Wikipedia sentences of UD Polish-PUD and 99.88% / 96.72% on held-out texts of NKJP1M-SGJP. The models of languages whose text has spaces are trained and evaluated on the same space-preserving corpus as their segmentation models above (issue #198), so their word F1 is directly comparable to those models' — see [docs/src/pre-trained-models.md](docs/src/pre-trained-models.md#two-stage-pos-tagging-models) for the protocol notes and the pre-#198 history.

## How to retrain existing models

A model cannot be trained further. To add data, train again on the old corpus and the new one; `train` takes several files:

```sh
./target/release/litsea train -l japanese --epochs 50 ./corpus.txt ./new_corpus.txt ./my.model
```

Only a model trained by boosting (`--adaboost`) can go on from an existing one, with `-m` (see [Retraining Models](docs/src/training-guide/retraining-models.md)).

## License

This project is distributed under the MIT License.  
It also contains code originally developed by Taku Kudo and released under the BSD 3-Clause License.  
See the LICENSE file for details.
