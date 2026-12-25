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
    Korean,
    English,
    Thai,
    ClassicalChinese,
    Vietnamese,
    Cantonese,
    Lao,
    French,
}
```

この列挙型に `#[non_exhaustive]` が付いているのは、新しい言語が破壊的変更なしに追加されることを想定しているためです。したがって、外部クレートで `Language` に対する `match` 式を書く場合はワイルドカードアーム（`_ => ...`）が必要です。

### 定数

- `Language::ALL` -- サポートするすべての言語。バリアントの順に並んだスライスで、新しい言語は末尾に追加される

### トレイト

- `Default` -- `Language::Japanese` を返す
- `Display` -- 小文字の名前を返す（`"japanese"`、`"chinese"`、`"korean"`、`"english"`、`"thai"`、`"classical_chinese"`、`"vietnamese"`、`"cantonese"`、`"lao"`、`"french"`）
- `FromStr` -- 完全名または言語コードから解析（大文字・小文字を区別しない）。言語コードは ISO 639-1 コードで、ISO 639-1 コードを持たない古典中国語と広東語は ISO 639-3 コード（`lzh`、`yue`）

### パース

```rust
use litsea::language::Language;

// Full names
let ja: Language = "japanese".parse().unwrap();
let zh: Language = "chinese".parse().unwrap();
let ko: Language = "korean".parse().unwrap();
let en: Language = "english".parse().unwrap();
let th: Language = "thai".parse().unwrap();
let lzh: Language = "classical_chinese".parse().unwrap();
let vi: Language = "vietnamese".parse().unwrap();
let yue: Language = "cantonese".parse().unwrap();
let lo: Language = "lao".parse().unwrap();
let fr: Language = "french".parse().unwrap();

// Language codes (ISO 639-1; ISO 639-3 for Classical Chinese and Cantonese)
let ja: Language = "ja".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let ko: Language = "ko".parse().unwrap();
let en: Language = "en".parse().unwrap();
let th: Language = "th".parse().unwrap();
let lzh: Language = "lzh".parse().unwrap();
let vi: Language = "vi".parse().unwrap();
let yue: Language = "yue".parse().unwrap();
let lo: Language = "lo".parse().unwrap();
let fr: Language = "fr".parse().unwrap();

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

内部的には、`char_type` は言語ごとの非公開関数（`japanese_char_type_id`、`chinese_char_type_id`、`korean_char_type_id`、`english_char_type_id`、`thai_char_type_id`、`cantonese_char_type_id`（機能語の一覧にない文字は `chinese_char_type_id` に任せる）、`lao_char_type_id`、`latin_char_type_id`（アクセント付きのラテン文字、ギユメ、U+202F 以外の文字は `english_char_type_id` に任せる）。古典中国語は `chinese_char_type_id` を、ベトナム語は `english_char_type_id` を、フランス語は `latin_char_type_id` を使う）が返す数値の type id に対するテーブル参照になっており、文字列コードと数値 id が食い違うことはありません。全言語に共通のクラス -- `"P"`（句読点）、`"A"`（ラテン文字）、`"N"`（数字） -- は、言語固有のクラスの後にチェックされる共通ヘルパーで処理されます（英語・タイ語・ベトナム語・ラオ語・フランス語では `"P"` を ASCII の句読点全般まで広げ、フランス語ではさらにギユメ `«` と `»` まで広げ、タイ語とラオ語では `"N"` をそれぞれの数字まで広げています。詳細は[英語](../language-support/english.md)、[タイ語](../language-support/thai.md)、[ベトナム語](../language-support/vietnamese.md#文字タイプ)、[ラオ語](../language-support/lao.md#文字タイプ)、[フランス語](../language-support/french.md#文字タイプ)を参照）。

## ParseLanguageError

文字列からの `Language` のパースに失敗すると `ParseLanguageError` が返されます。この型はクレートルートから再エクスポートされています（`litsea::ParseLanguageError`）:

```rust
use litsea::language::{Language, ParseLanguageError};

let err: ParseLanguageError = "klingon".parse::<Language>().unwrap_err();
assert_eq!(err.input(), "klingon");
```

- `input()` -- パースに失敗した文字列を返す
- エラーメッセージにはサポートされている言語が列挙されます: `Unsupported language: 'klingon'. Supported: japanese (ja), chinese (zh), korean (ko), english (en), thai (th), classical_chinese (lzh), vietnamese (vi), cantonese (yue), lao (lo), french (fr)`
