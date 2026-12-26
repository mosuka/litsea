# アーキテクチャ概要

Litsea は、辞書を必要としないコンパクトな単語分割システムとして設計されています。単語分割を**二値分類問題**として扱い、文字レベルの特徴量から単語境界パターンを学習するために **AdaBoost** を使用します。

## 高レベルデータフロー

Litsea には**学習**と**分割**の 2 つの主要なワークフローがあります。品詞付与は、二段構成モデルでこの 2 つを行います（この節の最後で説明します）。

### 学習パイプライン

```mermaid
flowchart LR
    A["Corpus (text)"] --> B["Features of every position"]
    B --> C["Averaged Perceptron"]
    C --> D["One weight per feature"]
    D --> E["Model File (.model)"]
```

1. **コーパスの準備** -- 語をスペースかタブで区切ったテキストを準備
2. **特徴量抽出** -- `train::segmentation`（`litsea train`）が文字を種別に分類し、文字と文字の間のすべての位置の特徴量を作る
3. **モデル学習** -- 「境界」と「境界ではない」の 2 クラスの Averaged Perceptron が、コーパスを何度か通して学習
4. **畳み込み** -- 特徴量ごとの 2 つの重みを、その差の 1 つにまとめる。判定は変わらない。できるモデルは、`litsea train --adaboost` が直接学習する [AdaBoost](../algorithm/adaboost.md) のモデルと同じ形式になる

同梱モデルの学習の方法は[事前学習済みモデル](../pre-trained-models.md#学習手順)を参照してください。下の分割パイプラインは、どのモデルでも同じです。

### 分割パイプライン

```mermaid
flowchart LR
    F["Raw text"] --> G["Segmenter (AdaBoost)"]
    H["Model file"] --> G
    G --> I["Segmented words"]
```

1. **モデル読み込み** -- 学習済みモデルを読み込み（ファイルまたは URL から）
2. **文字分類** -- 入力の各文字について、言語固有のパターンに基づいて文字種コードを決定
3. **特徴量抽出** -- スライディングウィンドウを使用し、再利用するバッファを通して各文字位置の文字 n-gram 特徴量をストリーム処理
4. **予測** -- AdaBoost が各位置が単語境界かどうかを予測

### 品詞付与パイプライン

品詞タグは二段構成モデルが付けます。stage 1 は二値の境界分類器で、各文字位置に `B`（ここで単語が始まる）か `O`（単語の続き）を付けます。stage 2 は、分割された各単語に 17 個の UPOS タグのどれかを付けます。`litsea train --pos`（`train::pos`）が `word/POS` コーパスから `litsea-two-stage` モデルを作り、`Segmenter::with_two_stage_learner` と `segment_with_pos()`（`litsea segment --pos`）が入力を分割して品詞を付けます（[二段構成タグ付け](../algorithm/two-stage-tagging.md)を参照）。文字ごとに 18 個の `B-<UPOS>` / `O` ラベルのどれかを予測していた以前の joint モデルは削除されました。そのモデルファイルを読み込むと、`litsea train --pos` で学習し直すよう求めるエラーになります。

## 設計原則

- **辞書は不要** -- MeCab や Lindera とは異なり、Litsea は文字パターンから学習した統計モデルだけで分割する。その上に、任意のユーザー辞書で特定の語を 1 トークンに強制できる（`segment --user-words`、issue #263）
- **コンパクトなモデル** -- 単語分割モデル（`<language>.model`）は約 86 KB〜3.7 MB（精度は[事前学習済みモデル](../pre-trained-models.md)を参照）。二段構成の品詞モデルは約 2.4-16 MB -- いずれもアプリケーションに直接埋め込める程度に小さく、重要な特徴量の重みのみを含む
- **言語非依存のフレームワーク** -- コアアルゴリズムはすべての言語で共通であり、異なるのは文字種パターンと特徴テンプレートの集合のみ（どの言語も 38 個のベーステンプレートを使い、言語によって `WC`・`TW`・`QW`・`SY` のグループを加える。[言語間の違い](../language-support/overview.md#言語間の違い)を参照）
- **簡単な拡張性** -- 新しい言語の追加では、文字種パターンを持つ `Language` のバリアントを追加し、`WC`・`TW`・`QW`・`SY` のテンプレートを使うかを決め、モデルを学習する（[新しい言語の追加](../language-support/adding-a-new-language.md)を参照）
