# はじめに

**L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis（言語に依存しないテキストの分割と解析）

**Litsea** は、[TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) および [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker) に触発されて開発された、Rust で実装された極めてコンパクトな単語分割・品詞推定（POS Tagging）ライブラリです。大規模な辞書には依存しません。アルゴリズムはすべての言語に共通で、言語ごとにコンパクトな学習済みモデルを使います。

単語分割には、特徴量ごとに 1 つの重みを持つ**二値分類**モデルを使用します（同梱の単語分割モデルは 2 クラスの Averaged Perceptron として学習し、その形へ損失なしにまとめています）。品詞推定は [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) タグセットを用い、単語単位のタガーを加えた二段構成（two-stage）アーキテクチャで行います。

## Litsea と Lindera の違い

Litsea と [Lindera](https://github.com/lindera/lindera) は、方式の異なる姉妹プロジェクトです。

| | Litsea | Lindera |
|---|--------|---------|
| 方式 | コンパクトな学習済みモデル | 形態素解析用の辞書 |
| 出力 | 単語と UPOS タグ | 単語と、読みや基本形などの辞書の情報 |
| 向いている場合 | サイズを小さく抑えたく、単語と品詞が分かれば十分なとき | 詳しい形態素情報が必要なとき |

## 主な特徴

- **高速かつ安全な Rust 実装** -- Rust の安全性保証とパフォーマンスを活用
- **コンパクトな学習済みモデル** -- 単語分割モデル（`<language>.model`）は約 86 KB〜3.7 MB で、アプリケーションへの直接埋め込みや HTTP 経由の配信に十分な小ささ
- **辞書は不要** -- 統計モデルで分割を実行。任意のユーザー辞書（`UserDictionary`、`segment --user-words`）を使えば、再学習なしに指定した語を 1 トークンにできる
- **二段構成の品詞推定** -- 二値境界分類器での分割と、候補タグ語彙表 + 単語単位タガーによる各単語のタグ付けを組み合わせ、通常の単語分割にわずかなコストしか追加しない
- **多言語対応** -- 日本語、中国語（簡体字/繁体字）、韓国語、英語など（[サポート言語](language-support/overview.md#サポート言語)を参照）
- **モデル学習機能** -- AdaBoost または Averaged Perceptron を使用して独自のコーパスからカスタムモデルを学習可能
- **リモートモデル読み込み** -- HTTP/HTTPS URL（オプトインの `remote_model` フィーチャー）またはローカルファイルからモデルを読み込み
- **シンプルで拡張性の高い API** -- Rust プロジェクトへのライブラリとしての統合が容易

## 仕組み

Litsea は単語分割を**二値分類問題**として扱います。文中の各文字位置について、モデルがその位置が**単語境界**（+1）か**非境界**（-1）かを予測します。分類器は、各言語固有の文字 n-gram 特徴量と文字種情報を使用します。

```text
Input:  "これはテストです。"
         こ れ は テ ス ト で す 。
         B  O  B  B  O  O  B  O  B   ← word-start predictions (japanese.model)
Output: ["これ", "は", "テスト", "です", "。"]
```

### 品詞推定（POS Tagging）

Litsea は単語分割に加えて、**品詞推定**（Part-of-Speech Tagging）もサポートしています。二段構成アーキテクチャにより、まず二値境界分類器で文を分割し、次に候補タグ語彙表 + 単語単位タガーで各単語にタグを付与します。

stage 1 は各文字位置に `B`（ここで単語が始まる）か `O`（単語の続き）を付け、stage 2 は分割された各単語に 17 個の UPOS タグのどれかを付けます。

品詞タグには [Universal Dependencies](https://universaldependencies.org/) の **UPOS タグセット**（17 品詞）を採用しています。

```text
Input:  "今日はいい天気ですね。"
Output: 今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

## 名前の由来

Litsea の名前は、Lindera（クロモジ）と同じクスノキ科の小高木 *Litsea cubeba*（アオモジ）に由来します。**L**anguage-**I**ndependent **T**ext **SE**gmentation and **A**nalysis の略でもあります。

## 現在のバージョン

Litsea v0.20.0 -- Rust Edition 2024、最低 Rust バージョン 1.101。

## リンク

- [GitHub リポジトリ](https://github.com/mosuka/litsea)
- [crates.io](https://crates.io/crates/litsea)
- [API ドキュメント (docs.rs)](https://docs.rs/litsea)
- [English Documentation](../en/)
