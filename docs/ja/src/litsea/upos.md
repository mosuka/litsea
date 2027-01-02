# UPOS

`upos` モジュールは、品詞タグ付けに使用する Universal POS (UPOS) タグセットを定義します。

## Upos

### 定義

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Upos {
    ADJ,    // Adjective
    ADP,    // Adposition
    ADV,    // Adverb
    AUX,    // Auxiliary
    CCONJ,  // Coordinating conjunction
    DET,    // Determiner
    INTJ,   // Interjection
    NOUN,   // Noun
    NUM,    // Numeral
    PART,   // Particle
    PRON,   // Pronoun
    PROPN,  // Proper noun
    PUNCT,  // Punctuation
    SCONJ,  // Subordinating conjunction
    SYM,    // Symbol
    VERB,   // Verb
    X,      // Other
}
```

Litsea は [Universal Dependencies](https://universaldependencies.org/u/pos/) プロジェクトの全 17 UPOS タグをサポートしています:

| タグ | 説明 | 例（日本語） |
|-----|------|-------------|
| `ADJ` | 形容詞 | いい, 大きい |
| `ADP` | 接置詞 | は, が, を, に |
| `ADV` | 副詞 | とても, まだ |
| `AUX` | 助動詞 | です, ます, た |
| `CCONJ` | 等位接続詞 | と, や |
| `DET` | 限定詞 | この, その |
| `INTJ` | 間投詞 | ああ, はい |
| `NOUN` | 名詞 | 天気, 本 |
| `NUM` | 数詞 | 一, 二, 100 |
| `PART` | 助詞・小辞 | ね, よ |
| `PRON` | 代名詞 | これ, それ |
| `PROPN` | 固有名詞 | 東京, 太郎 |
| `PUNCT` | 句読点 | 。, 、 |
| `SCONJ` | 従属接続詞 | ので, から |
| `SYM` | 記号 | %, $ |
| `VERB` | 動詞 | 読む, 書く |
| `X` | その他 | （未分類トークンと、空白だけのトークン） |

### 定数

#### `Upos::ALL`

```rust
pub const ALL: [Upos; 17]
```

全 17 品詞の配列を返します。

### トレイト実装

- `Display`: `"NOUN"`, `"VERB"` などの文字列に変換
- `FromStr`: 文字列から `Upos` にパース。大文字・小文字を区別する（大文字のみ。`"noun"` は拒否される）。不正な文字列には `ParseUposError` を返す

```rust
use litsea::upos::Upos;

let pos: Upos = "NOUN".parse().unwrap();
assert_eq!(pos.to_string(), "NOUN");
```

### ParseUposError

`ParseUposError`（クレートルートから `litsea::ParseUposError` として再エクスポート）は、文字列が有効な UPOS タグでない場合に返されます。`input()` アクセサはパースに失敗した文字列を返し、エラーメッセージは `Unknown UPOS tag: '<input>'` となります。

### `Upos` を使う API

- [`Segmenter::segment_with_pos`](segmenter.md#segment_with_pos) は `(String, Upos)` の組を返します。
- [`UserDictionary::add_with_pos(word, pos)`](segmenter.md#タグ) はユーザーの語を `Upos` のタグ付きで登録し、`UserDictionary::pos(word)` は登録されたタグ（`Option<Upos>`）を返します。
