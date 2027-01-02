# クイックスタート

## CLI クイックスタート

### テキストの分割

Litsea には `models/` ディレクトリに学習済みモデルが同梱されています。テキストを `segment` コマンドにパイプで渡します:

**日本語**（同梱の `japanese.model` を使用）:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" \
  | litsea segment ./models/japanese.model
```

出力:

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。
```

**中国語:**

```sh
echo "中文分词测试。" | litsea segment ./models/chinese.model
```

**韓国語:**

```sh
echo "한국어 단어 분할 테스트입니다." | litsea segment ./models/korean.model
```

**英語:**

```sh
echo "I don't know." | litsea segment ./models/english.model
```

**タイ語:**

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai.model
```

**古典中国語:**

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
```

**ベトナム語:**

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment ./models/vietnamese.model
```

**広東語:**

```sh
echo "佢唔係我嘅朋友。" | litsea segment ./models/cantonese.model
```

**ラオ語:**

```sh
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment ./models/lao.model
```

**フランス語:**

```sh
echo "Je suis allé au marché." | litsea segment ./models/french.model
```

**古典チベット語:**

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment ./models/classical_tibetan.model
```

**スペイン語:**

```sh
echo "Voy a comprarlo mañana." | litsea segment ./models/spanish.model
```

**ポルトガル語:**

```sh
echo "Ela tornou-se médica em 2010." | litsea segment ./models/portuguese.model
```

**ロシア語:**

```sh
echo "Он родился в 1990 году в Москве." | litsea segment ./models/russian.model
```

**ドイツ語:**

```sh
echo "Sie kam am 3. Mai 1990 nach Köln." | litsea segment ./models/german.model
```

**ペルシア語:**

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment ./models/persian.model
```

**インドネシア語:**

```sh
echo "Rumahnya terletak di Jakarta." | litsea segment ./models/indonesian.model
```

**ヘブライ語:**

```sh
echo "הילדים הלכו לבית הספר." | litsea segment ./models/hebrew.model
```

**トルコ語:**

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
```

**ルーマニア語:**

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian.model
```

**オランダ語:**

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
```

**チェコ語:**

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech.model
```

**イタリア語:**

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian.model
```

**ヒンディー語:**

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi.model
```

**アラビア語:**

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic.model
```

**アフリカーンス語:**

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
```

**マラーティー語:**

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi.model
```

**ポーランド語:**

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish.model
```

### 品詞推定付き分割

[品詞モデル](../algorithm/two-stage-tagging.md)（`<language>_pos.model`）を使うと、`segment` は語に品詞タグも付けます:

```sh
echo "今日はいい天気ですね。" \
  | litsea segment ./models/japanese_pos.model
```

出力:

```text
今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

各トークンには [Universal POS（UPOS）](https://universaldependencies.org/u/pos/) タグが付与されます。

## ライブラリ クイックスタート

モデルを読み込みテキストを分割する最小限の Rust プログラムです:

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

### ライブラリでの品詞推定付き分割

POS モデルを読み込み、品詞タグ付きでテキストを分割する最小限の Rust プログラムです:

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

## 次のステップ

- [CLI リファレンス](../litsea-cli.md) -- すべての CLI コマンドとオプションの詳細
- [学習ガイド](../training-guide/preparing-corpus.md) -- 独自モデルの学習方法
- [アーキテクチャ](../architecture/overview.md) -- Litsea の内部動作の理解
