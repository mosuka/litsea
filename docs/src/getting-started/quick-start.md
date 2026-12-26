# Quick Start

## CLI Quick Start

### Segmenting Text

Litsea ships with pre-trained models in the `models/` directory. Pipe text into the `segment` command:

**Japanese** (using the bundled `japanese.model`):

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" \
  | litsea segment -l japanese ./models/japanese.model
```

Output:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

**Chinese:**

```sh
echo "中文分词测试。" | litsea segment -l chinese ./models/chinese.model
```

**Korean:**

```sh
echo "한국어 단어 분할 테스트입니다." | litsea segment -l korean ./models/korean.model
```

**English:**

```sh
echo "I don't know." | litsea segment -l english ./models/english.model
```

**Thai:**

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment -l thai ./models/thai.model
```

**Classical Chinese:**

```sh
echo "學而時習之不亦說乎" | litsea segment -l classical_chinese ./models/classical_chinese.model
```

**Vietnamese:**

```sh
echo "Tôi là sinh viên trường Đại học Bách khoa Hà Nội." | litsea segment -l vietnamese ./models/vietnamese.model
```

**Cantonese:**

```sh
echo "佢唔係我嘅朋友。" | litsea segment -l cantonese ./models/cantonese.model
```

**Lao:**

```sh
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment -l lao ./models/lao.model
```

**French:**

```sh
echo "Je suis allé au marché." | litsea segment -l french ./models/french.model
```

**Classical Tibetan:**

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment -l classical_tibetan ./models/classical_tibetan.model
```

**Spanish:**

```sh
echo "Voy a comprarlo mañana." | litsea segment -l spanish ./models/spanish.model
```

**Portuguese:**

```sh
echo "Ela tornou-se médica em 2010." | litsea segment -l portuguese ./models/portuguese.model
```

### POS Tagging

Litsea can perform word segmentation and POS tagging using a [two-stage](../algorithm/two-stage-tagging.md) model. Add the `--pos` flag to the `segment` command:

```sh
echo "今日はいい天気ですね。" \
  | litsea segment --pos -l japanese ./models/japanese_pos.model
```

Output:

```text
今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

Each token is annotated with a [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) tag.

## Library Quick Start

Here is a minimal Rust program that loads a model and segments text:

```rust
use std::path::Path;

use litsea::adaboost::AdaBoost;
use litsea::language::Language;
use litsea::segmenter::Segmenter;

fn main() -> litsea::Result<()> {
    // Load the pre-trained model
    let mut learner = AdaBoost::new(0.01, 100);
    learner.load_model_from_path(Path::new("./models/japanese.model"))?;

    // Create a segmenter
    let segmenter = Segmenter::with_learner(Language::Japanese, learner);

    // Segment text
    let tokens = segmenter.segment("これはテストです。");
    println!("{}", tokens.join(" "));
    // Output: これ は テスト です 。

    Ok(())
}
```

### POS Tagging with the Library

Here is a minimal Rust program that loads a POS model and segments text with POS tags:

```rust
use std::path::Path;

use litsea::language::Language;
use litsea::segmenter::Segmenter;
use litsea::two_stage::TwoStageLearner;

fn main() -> litsea::Result<()> {
    // Load the pre-trained two-stage POS model
    let mut learner = TwoStageLearner::new();
    learner.load_model_from_path(Path::new("./models/japanese_pos.model"))?;

    // Create a segmenter with POS support
    let segmenter = Segmenter::with_two_stage_learner(Language::Japanese, learner);

    // Segment text with POS tags
    let tokens = segmenter.segment_with_pos("今日はいい天気ですね。")?;
    for (word, pos) in &tokens {
        print!("{}/{} ", word, pos);
    }
    // Output: 今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT

    Ok(())
}
```

## What's Next

- [CLI Reference](../litsea-cli.md) -- learn all CLI commands and options
- [Training Guide](../training-guide/preparing-corpus.md) -- train your own models
- [Architecture](../architecture/overview.md) -- understand how Litsea works internally
