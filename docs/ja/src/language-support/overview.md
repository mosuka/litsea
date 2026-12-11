# 言語サポート概要

Litseaは、`Language` 列挙型に基づく統一的なフレームワークを通じて、7つの言語の単語分割をサポートしています。

## サポート言語

| Language | Enum Variant | CLI Values | Feature Templates | 単語 F1（held-out） |
|----------|-------------|------------|-------------------|---------------------|
| 日本語 | `Language::Japanese` | `japanese`, `ja` | 46 | 97.20% |
| 中国語 | `Language::Chinese` | `chinese`, `zh` | 42 | 90.46%（繁体字）/ 90.33%（簡体字） |
| 韓国語 | `Language::Korean` | `korean`, `ko` | 38 | 99.91% |
| 英語 | `Language::English` | `english`, `en` | 42 | 98.59% |
| タイ語 | `Language::Thai` | `thai`, `th` | 45 | 89.05% |
| 古典中国語 | `Language::ClassicalChinese` | `classical_chinese`, `lzh` | 38 | 98.31%（学習から除いた作品では 95.21%） |
| ベトナム語 | `Language::Vietnamese` | `vietnamese`, `vi` | 41 | 91.07% |

「Feature Templates」は、その言語が使える特徴テンプレートの数（`packed_model.rs` の `templates_for()`）で、モデルに含まれる特徴量の数ではありません。同梱の `korean.model`、`english.model`、`classical_chinese.model`、`vietnamese.model` は tag-free（`--tag-free`）で学習しているため、直前の境界判定を読まないテンプレートだけを使います: 韓国語は 38 テンプレートのうち 22、英語は 42 テンプレートのうち 26、古典中国語は 38 テンプレートのうち 22、ベトナム語は 41 テンプレートのうち 25 です。

古典中国語の test split は train split と作品を共有しているため、そのスコアは、ほかのテキストに対するモデルのスコアより高くなります。括弧内の値は、train split の 8 作品を 1 つずつ学習から除いて測った値の平均です（[古典中国語](classical-chinese.md#設定の選び方)を参照）。

ベトナム語のモデルは UD Vietnamese-VTB の train split と dev split で学習しているため、held-out のデータは VTB の test split だけです（[ベトナム語](vietnamese.md#train-と-dev-での学習)を参照）。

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
}
```

- **デフォルト**は `Japanese`
- `#[non_exhaustive]` 付き -- 新しい言語を破壊的変更なしに追加できるため、外部の `match` 式にはワイルドカードアームが必要
- `FromStr` を実装 -- 完全な言語名または言語コードからパース可能（大文字小文字を区別しない）。言語コードは ISO 639-1 コードで、ISO 639-1 コードを持たない古典中国語だけは ISO 639-3 コードの `lzh`
- `Display` を実装 -- 小文字の完全な言語名を出力

### パース例

```rust
use litsea::language::Language;

let ja: Language = "japanese".parse().unwrap();
let zh: Language = "zh".parse().unwrap();
let ko: Language = "Korean".parse().unwrap();   // case-insensitive
let lzh: Language = "lzh".parse().unwrap();     // Classical Chinese
let err = "french".parse::<Language>();          // Err(...)
```

## 言語間の違い

各言語は独自の**文字タイプパターン**を定義しており、文字をタイプコードに分類します。これらのタイプコードはAdaBoost分類器の特徴量として使用されます。

| Aspect | Japanese | Chinese | Korean | English | Thai | Classical Chinese | Vietnamese |
|--------|----------|---------|--------|---------|------|-------------------|------------|
| 文字タイプ数 | 8 (M, H, I, K, P, A, N, O) | 9 (F, C, X, R, P, B, A, N, O) | 10 (E, SN, SF, J, G, H, P, A, N, O) | 7 (U, W, Q, P, A, N, O) | 9 (C, L, F, M, W, P, A, N, O) | 中国語の 9 | 英語の 7 |
| WC特徴量 | あり（4個追加） | あり（4個追加） | なし | なし | なし | なし | なし |
| TW特徴量 | あり（4個追加） | なし | なし | あり（4個追加） | あり（4個追加） | なし | なし |
| QW特徴量 | なし | なし | なし | なし | あり（3個追加） | なし | なし |
| SY特徴量 | なし | なし | なし | なし | なし | なし | あり（3個追加） |
| 特徴テンプレート数 | 46 | 42 | 38 | 42 | 45 | 38 | 41 |
| マッチング方式 | `match`（文字範囲） | `match`（文字範囲） | `match`（文字範囲）+ コードポイント判定 | `match`（文字範囲） | `match`（文字範囲） | 中国語の関数 | 英語の関数 |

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

### タイ語だけにQW特徴量がある理由

`QW` 文字 4-gram（issue #343）も同じ方法で、各言語のほかのテンプレートに
加える形で試しました。dev の最良の Word F1 が 1 標準誤差を超えて上がったのは
タイ語（87.54% から 88.44%）と英語（98.86% から 98.95%）で、日本語（96.82%
から 96.71%）、中国語（90.25% から 90.09%）、韓国語（99.88% から 99.87%）
では効果がありませんでした。test split では、`QW` で学習し直したタイ語の
モデルは Word F1 が 88.40% から 89.05% に上がりましたが、英語のモデルは
98.59% から 98.60% にとどまり、分割の命令数が 14% 増え、ファイルの大きさが
2 倍になるため、英語は `QW` を使いません。[タイ語](thai.md#文字-4-gram)を
参照してください。

### 古典中国語がベーステンプレートだけを使う理由

古典中国語（issue #334）は、中国語と文字タイプを共有しますが、テンプレートは
共有しません。古典中国語の設定は dev split ではなく学習から除いた作品で
選びました。Kyoto の dev split の大半は train split にもある作品だからです。
そこでは `WC`、`TW`、`QW` のどれも、またタグ特徴量も、tag-free の
ベーステンプレートの Word F1（95.21%）を 1 標準誤差を超えて上げませんでした。
[古典中国語](classical-chinese.md#特徴量テンプレート)を参照してください。

### ベトナム語だけにSY特徴量がある理由

ベトナム語（issue #333）は音節と音節の間に空白を入れて書き、その単語分割は
大半が、どの空白が語境界かを判定することです。文字のテンプレートは、すき間の
両側それぞれ最大 3 文字しか見ないため、音節の一部しか覆えないことがあります。
そのためベトナム語では、空白の両側の音節全体を読む `SY` テンプレートを
加えます。`SY` により dev の Word F1 は 2.74 ポイント（標準誤差 0.18）上がり
ました。その上に加えると、`TW` は 0.44 ポイント（標準誤差 0.13）下げ、`QW` と
`WC` は、最終的な `SY` の設定の上では 1 標準誤差を超える差を生まなかったため、ベトナム語はこの 3 つのどれも
使いません。ほかの言語は音節を空白で区切らないため、`SY` は試していません。
[ベトナム語](vietnamese.md#設定の選び方)を参照してください。
