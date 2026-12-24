# はじめに

**Litsea** は、[TinySegmenter](http://chasen.org/~taku/software/TinySegmenter/) および [TinySegmenterMaker](https://github.com/shogo82148/TinySegmenterMaker) に触発されて開発された、Rust で実装された極めてコンパクトな単語分割ライブラリです。

[MeCab](https://taku910.github.io/mecab/) や [Lindera](https://github.com/lindera/lindera) などの従来の形態素解析器とは異なり、Litsea は大規模な辞書に依存しません。代わりに、AdaBoost のモデル形式で保存したコンパクトな学習済みの**二値分類**モデルを使用して単語分割を行います（同梱の単語分割モデルは 2 クラスの Averaged Perceptron として学習し、その形式へ損失なしに変換しています）。また、二段構成（two-stage）アーキテクチャにより、[Universal POS (UPOS)](https://universaldependencies.org/u/pos/) タグセットを用いた**単語分割と品詞推定（POS Tagging）**もサポートしています。

## 主な特徴

- **高速かつ安全な Rust 実装** -- Rust の安全性保証とパフォーマンスを活用
- **コンパクトな学習済みモデル** -- 単語分割モデル `japanese`/`chinese`/`korean`/`english`/`thai`/`classical_chinese`/`vietnamese`/`cantonese`/`lao`/`french.model` は約 86 KB〜3.7 MB で、アプリケーションへの直接埋め込みや HTTP 経由の配信に十分な小ささ
- **辞書は不要** -- 統計モデルで分割を実行。任意のユーザー辞書（`UserDictionary`、`segment --user-words`）を使えば、再学習なしに指定した語を 1 トークンにできる
- **二段構成の品詞推定** -- 二値境界分類器での分割と、候補タグ語彙表 + 単語単位タガーによる各単語のタグ付けを組み合わせ、通常の単語分割にわずかなコストしか追加しない
- **多言語対応** -- 日本語、中国語（簡体字/繁体字）、韓国語、英語、タイ語、古典中国語、ベトナム語、広東語、ラオ語、フランス語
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

stage 1 は各文字位置に `B`（ここで単語が始まる）か `O`（単語の続き）を付け、stage 2 は分割された各単語に 17 個の UPOS タグのどれかを付けます。文字ごとに 18 個の `B-<UPOS>` / `O` ラベルのどれかを予測していた以前の joint モデルは削除されました。そのモデルファイルを読み込むと、`litsea train --pos` で学習し直すよう求めるエラーになります。

品詞タグには [Universal Dependencies](https://universaldependencies.org/) の **UPOS タグセット**（17 品詞）を採用しています。

```text
Input:  "今日はいい天気ですね。"
Output: 今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

## 名前の由来

クスノキ科には *Lindera*（クロモジ）と同じ科に属する *Litsea cubeba*（アオモジ）という小さな植物があります。これが **Litsea** という名前の由来です。

## 現在のバージョン

Litsea v0.20.0 -- Rust Edition 2024、最低 Rust バージョン 1.87。

## リンク

- [GitHub リポジトリ](https://github.com/mosuka/litsea)
- [crates.io](https://crates.io/crates/litsea)
- [API ドキュメント (docs.rs)](https://docs.rs/litsea)
- [English Documentation](../../)
