# 言語サポート概要

Litseaは、`Language` 列挙型に基づく統一的なフレームワークを通じて、5つの言語の単語分割をサポートしています。

## サポート言語

| Language | Enum Variant | CLI Values | Feature Templates | 単語 F1（held-out） |
|----------|-------------|------------|-------------------|---------------------|
| 日本語 | `Language::Japanese` | `japanese`, `ja` | 46 | 97.20% |
| 中国語 | `Language::Chinese` | `chinese`, `zh` | 42 | 90.46%（繁体字）/ 90.33%（簡体字） |
| 韓国語 | `Language::Korean` | `korean`, `ko` | 38 | 99.91% |
| 英語 | `Language::English` | `english`, `en` | 42 | 98.59% |
| タイ語 | `Language::Thai` | `thai`, `th` | 42 | 88.40% |

「Feature Templates」は、その言語が使える特徴テンプレートの数（`packed_model.rs` の `templates_for()`）で、モデルに含まれる特徴量の数ではありません。同梱の `korean.model` と `english.model` は tag-free（`--tag-free`）で学習しているため、直前の境界判定を読まないテンプレートだけを使います: 韓国語は 38 テンプレートのうち 22、英語は 42 テンプレートのうち 26 です。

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
}
```

- **デフォルト**は `Japanese`
- `#[non_exhaustive]` 付き -- 新しい言語を破壊的変更なしに追加できるため、外部の `match` 式にはワイルドカードアームが必要
- `FromStr` を実装 -- 完全な言語名またはISO 639-1コードからパース可能（大文字小文字を区別しない）
- `Display` を実装 -- 小文字の完全な言語名を出力

### パース例

```rust
use litsea::language::Language;

let ja: Language = "japanese".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let ko: Language = "Korean".parse().unwrap();   // case-insensitive
let err = "french".parse::<Language>();          // Err(...)
```

## 言語間の違い

各言語は独自の**文字タイプパターン**を定義しており、文字をタイプコードに分類します。これらのタイプコードはAdaBoost分類器の特徴量として使用されます。

| Aspect | Japanese | Chinese | Korean | English | Thai |
|--------|----------|---------|--------|---------|------|
| 文字タイプ数 | 8 (M, H, I, K, P, A, N, O) | 9 (F, C, X, R, P, B, A, N, O) | 10 (E, SN, SF, J, G, H, P, A, N, O) | 7 (U, W, Q, P, A, N, O) | 9 (C, L, F, M, W, P, A, N, O) |
| WC特徴量 | あり（4個追加） | あり（4個追加） | なし | なし | なし |
| TW特徴量 | あり（4個追加） | なし | なし | あり（4個追加） | あり（4個追加） |
| 特徴テンプレート数 | 46 | 42 | 38 | 42 | 42 |
| マッチング方式 | `match`（文字範囲） | `match`（文字範囲） | `match`（文字範囲）+ コードポイント判定 | `match`（文字範囲） | `match`（文字範囲） |

### 韓国語・英語・タイ語にWC特徴量がない理由

韓国語のハングル音節は、**SN**（받침/終声なし）と**SF**（받침あり）の2種類にのみ分類されます。この二値的な区別では、WC特徴量（単語＋文字タイプの組み合わせ）は冗長な情報を生成し、識別力がほとんどありません。これらを除外することで、ノイズを低減し、モデルをコンパクトに保ちます。

英語も関連する理由で同じ結論に至りました。支配的な境界シグナルは空白であり、held-out
の dev split での比較では、WC を含まない38テンプレートの tag-free モデルが Word F1
98.68%、38テンプレートに `WC1`〜`WC4` を加えると98.65%という結果になりました
-- WC特徴量は「役に立たない」どころか「悪化させる」ことが実測で確認されています。
詳細は[英語](english.md#wc特徴量なし)を参照してください。

タイ語では、UD Thai-TUD の dev split で `WC` の有無による差が標準誤差の範囲内
でした（WC なしで Word F1 82.76%、ありで 82.61%）。そのため、読む特徴量が
少ない WC なしのモデルを採用しました。[タイ語](thai.md#wc特徴量なし)を参照してください。

### 日本語・英語・タイ語にTW特徴量がある理由

`TW` 文字 trigram（issue #336）は、UD r2.18 の dev split で全言語について
試し、TW の有無で同じエポック数と剪定の範囲をスイープしました。最良の
Word F1 が 1 標準誤差を超えて上がったのは日本語（96.56% から 96.82%）、
英語（98.68% から 98.86%）、タイ語（82.76% から 87.52%）で、中国語
（90.19% から 90.05%）と韓国語（99.88% から 99.87%）では効果がありません
でした。[特徴量抽出](../algorithm/feature-extraction.md#言語固有の特徴量)を
参照してください。
