# Language

`Language` 列挙型は、文字種分類を含む言語固有の動作を定義します。

## Language 列挙型

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Language {
    #[default]
    Japanese,
    Chinese,
    // ... サポート言語ごとに 1 つのバリアント
}
```

バリアントの一覧と、`FromStr` が受け付ける名前とコードは、[サポート言語](../language-support/overview.md#サポート言語)にあります。

この列挙型に `#[non_exhaustive]` が付いているのは、新しい言語が破壊的変更なしに追加されることを想定しているためです。したがって、外部クレートで `Language` に対する `match` 式を書く場合はワイルドカードアーム（`_ => ...`）が必要です。

### 定数

- `Language::ALL` -- サポートするすべての言語。バリアントの順に並んだスライスで、新しい言語は末尾に追加される

### トレイト

- `Default` -- `Language::Japanese` を返す
- `Display` -- 小文字の名前を返す（`"japanese"`、`"classical_chinese"` など）
- `FromStr` -- 完全名または言語コードから解析（大文字・小文字を区別しない）。言語コードは ISO 639-1 コードで、ISO 639-1 コードを持たない古典中国語と広東語は ISO 639-3 コード（`lzh`、`yue`）

### パース

```rust
use litsea::language::Language;

// Full names
let ja: Language = "japanese".parse().unwrap();
let zh: Language = "chinese".parse().unwrap();
let lzh: Language = "classical_chinese".parse().unwrap();

// Language codes (ISO 639-1; ISO 639-3 for Classical Chinese and Cantonese)
let ja: Language = "ja".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let lzh: Language = "lzh".parse().unwrap();
let yue: Language = "yue".parse().unwrap();

// Case-insensitive
let ko: Language = "KOREAN".parse().unwrap();

// Invalid
assert!("klingon".parse::<Language>().is_err());
```

### `char_type`

```rust
pub fn char_type(&self, c: char) -> &'static str
```

文字をその言語固有の文字種コードに分類します。どのクラスにも属さない文字には `"O"`（その他）を返します。

分類は文字範囲に対する `match` で定義され、正規表現は使用しません。U+FFFF 以下の文字は、言語ごとに 64 KiB の表（その言語の最初の参照のときに `match` から作る）で引き、U+FFFF を超える文字は `match` で直接分類します。どちらも O(1) で、表を作った後はアロケーションしません。

```rust
use litsea::language::Language;

let lang = Language::Japanese;
assert_eq!(lang.char_type('あ'), "I");
assert_eq!(lang.char_type('漢'), "H");
assert_eq!(lang.char_type('@'), "O");
```

内部的には、`char_type` は言語ごとの非公開関数（日本語なら `japanese_char_type_id`。古典中国語が `chinese_char_type_id` を使うように、ほかの言語の関数を使うこともできる）が返す数値の type id に対するテーブル参照になっており、文字列コードと数値 id が食い違うことはありません。全言語に共通のクラス -- `"P"`（句読点）、`"A"`（ラテン文字）、`"N"`（数字） -- は、言語固有のクラスの後にチェックされる共通ヘルパーで処理されます（一部の言語はこれを広げています。たとえば英語は `"P"` を ASCII の句読点全般まで、タイ語は `"N"` をタイ数字まで広げています。[文字種分類](../algorithm/character-type-classification.md)を参照）。

## ParseLanguageError

文字列からの `Language` のパースに失敗すると `ParseLanguageError` が返されます。この型はクレートルートから再エクスポートされています（`litsea::ParseLanguageError`）:

```rust
use litsea::language::{Language, ParseLanguageError};

let err: ParseLanguageError = "klingon".parse::<Language>().unwrap_err();
assert_eq!(err.input(), "klingon");
```

- `input()` -- パースに失敗した文字列を返す
- エラーメッセージにはサポートされている言語が列挙されます: `Unsupported language: 'klingon'. Supported: japanese (ja), chinese (zh), ...`
