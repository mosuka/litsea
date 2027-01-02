# Quick Start

## CLI Quick Start

### Segmenting Text

Litsea ships with pre-trained models in the `models/` directory. Pipe text into the `segment` command:

**Japanese** (using the bundled `japanese.model`):

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" \
  | litsea segment ./models/japanese.model
```

Output:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

**Chinese:**

```sh
echo "中文分词测试。" | litsea segment ./models/chinese.model
```

**Korean:**

```sh
echo "한국어 단어 분할 테스트입니다." | litsea segment ./models/korean.model
```

**English:**

```sh
echo "I don't know." | litsea segment ./models/english.model
```

**Thai:**

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai.model
```

**Classical Chinese:**

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
```

**Vietnamese:**

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment ./models/vietnamese.model
```

**Cantonese:**

```sh
echo "佢唔係我嘅朋友。" | litsea segment ./models/cantonese.model
```

**Lao:**

```sh
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment ./models/lao.model
```

**French:**

```sh
echo "Je suis allé au marché." | litsea segment ./models/french.model
```

**Classical Tibetan:**

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment ./models/classical_tibetan.model
```

**Spanish:**

```sh
echo "Voy a comprarlo mañana." | litsea segment ./models/spanish.model
```

**Portuguese:**

```sh
echo "Ela tornou-se médica em 2010." | litsea segment ./models/portuguese.model
```

**Russian:**

```sh
echo "Он родился в 1990 году в Москве." | litsea segment ./models/russian.model
```

**German:**

```sh
echo "Sie kam am 3. Mai 1990 nach Köln." | litsea segment ./models/german.model
```

**Persian:**

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment ./models/persian.model
```

**Indonesian:**

```sh
echo "Rumahnya terletak di Jakarta." | litsea segment ./models/indonesian.model
```

**Hebrew:**

```sh
echo "הילדים הלכו לבית הספר." | litsea segment ./models/hebrew.model
```

**Turkish:**

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
```

**Romanian:**

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian.model
```

**Dutch:**

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
```

**Czech:**

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech.model
```

**Italian:**

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian.model
```

**Hindi:**

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi.model
```

**Arabic:**

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic.model
```

**Afrikaans:**

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
```

**Marathi:**

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi.model
```

**Polish:**

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish.model
```

### POS Tagging

With a [POS model](../algorithm/two-stage-tagging.md) (`<language>_pos.model`), `segment` gives each word its POS tag too:

```sh
echo "今日はいい天気ですね。" \
  | litsea segment ./models/japanese_pos.model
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

use litsea::{Model, Segmenter};

fn main() -> litsea::Result<()> {
    // Load the pre-trained model
    let model = Model::open(Path::new("./models/japanese.model"))?;

    // Create a segmenter
    let segmenter = Segmenter::new(model);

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

use litsea::{Model, Segmenter};

fn main() -> litsea::Result<()> {
    // Load the pre-trained POS model
    let model = Model::open(Path::new("./models/japanese_pos.model"))?;

    // Create a segmenter
    let segmenter = Segmenter::new(model);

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
