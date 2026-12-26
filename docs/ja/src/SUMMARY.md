# Summary

[はじめに](README.md)

# 導入

- [導入](getting-started.md)
  - [インストール](getting-started/installation.md)
  - [クイックスタート](getting-started/quick-start.md)
- [アーキテクチャ概要](architecture/overview.md)
  - [モジュール設計](architecture/module-design.md)

# コアコンセプト

- [AdaBoost 二値分類](algorithm/adaboost.md)
- [Averaged Perceptron](algorithm/averaged-perceptron.md)
- [特徴量抽出](algorithm/feature-extraction.md)
- [文字種分類](algorithm/character-type-classification.md)
- [予測パイプライン](algorithm/prediction-pipeline.md)
- [二段構成タグ付け](algorithm/two-stage-tagging.md)

# 言語サポート

- [言語サポート](language-support/overview.md)
  - [日本語](language-support/japanese.md)
  - [中国語](language-support/chinese.md)
  - [韓国語](language-support/korean.md)
  - [英語](language-support/english.md)
  - [タイ語](language-support/thai.md)
  - [古典中国語（漢文）](language-support/classical-chinese.md)
  - [ベトナム語](language-support/vietnamese.md)
  - [広東語](language-support/cantonese.md)
  - [ラオ語](language-support/lao.md)
  - [フランス語](language-support/french.md)
  - [古典チベット語](language-support/classical-tibetan.md)
  - [スペイン語](language-support/spanish.md)
  - [ポルトガル語](language-support/portuguese.md)
  - [新しい言語の追加](language-support/adding-a-new-language.md)

# litsea (ライブラリ)

- [ライブラリ概要](litsea.md)
  - [Segmenter](litsea/segmenter.md)
  - [Extractor](litsea/extractor.md)
  - [Trainer](litsea/trainer.md)
  - [AdaBoost](litsea/adaboost.md)
  - [Averaged Perceptron](litsea/averaged-perceptron.md)
  - [UPOS](litsea/upos.md)
  - [Language](litsea/language.md)
  - [評価](litsea/evaluation.md)
  - [二段構成モデル](litsea/two-stage.md)

# litsea-cli (CLI)

- [CLI 概要](litsea-cli.md)
  - [extract](litsea-cli/extract.md)
  - [train](litsea-cli/train.md)
  - [segment](litsea-cli/segment.md)
  - [evaluate](litsea-cli/evaluate.md)

# バインディング

- [言語バインディング](bindings.md)
  - [litsea-binding-core](bindings/binding-core.md)
  - [Python](bindings/python.md)
  - [Node.js](bindings/nodejs.md)
  - [PHP](bindings/php.md)
  - [Ruby](bindings/ruby.md)
  - [WebAssembly](bindings/wasm.md)
  - [C](bindings/c.md)
  - [Go](bindings/go.md)
  - [.NET](bindings/dotnet.md)
  - [Java](bindings/java.md)
  - [Android](bindings/android.md)

# トレーニングガイド

- [トレーニングガイド](training-guide.md)
  - [コーパスの準備](training-guide/preparing-corpus.md)
  - [特徴量の抽出](training-guide/extracting-features.md)
  - [モデルの訓練](training-guide/training-models.md)
  - [モデルの評価](training-guide/evaluating-models.md)
  - [モデルの再訓練](training-guide/retraining-models.md)

# 上級トピック

- [モデルファイル形式](advanced/model-file-format.md)
- [リモートモデルの読み込み](advanced/remote-model-loading.md)
- [ベンチマーク](advanced/benchmarking.md)

# リファレンス

- [事前学習済みモデル](pre-trained-models.md)
- [ライセンス](license.md)
