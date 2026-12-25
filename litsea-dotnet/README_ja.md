# litsea-dotnet

[Litsea](https://github.com/mosuka/litsea) の .NET バインディングです。Litsea は日本語・中国語・韓国語・英語など（[対応言語](https://mosuka.github.io/litsea/ja/language-support/overview.html)）に対応した、コンパクトな単語分割と品詞（POS）タグ付けのライブラリです。

[English README](README.md)

このパッケージは、Litsea の [C API](https://github.com/mosuka/litsea/tree/main/litsea-c) を P/Invoke で呼び出します。モデルの読み込み、分割と品詞タグ付け、ユーザー辞書、学習に対応します。C API と同じく実験的なものです。

## インストール

.NET 10 以降が必要です。パッケージ `Litsea` は、対応する各システムの C API のライブラリを含みます。nuget.org から次のように追加します。

```sh
dotnet add package Litsea
```

リポジトリのチェックアウトでパッケージを作る手順は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/dotnet.html)にあります。

## モデルは同梱していません

パッケージに含まれるのはコードだけです。事前学習済みモデルを [Litsea のリポジトリ](https://github.com/mosuka/litsea/tree/main/models)からダウンロードし、そのパスを渡してください。モデルの種別はファイルから判定し、タグ付けに対応するかは `HasPos` で分かります。

## 使い方

```csharp
using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model");
Console.WriteLine(string.Join(" / ", segmenter.Segment("これはテストです。")));
```

```text
これ / は / テスト / です / 。
```

タグ付けに対応するモデルでは、`SegmentWithPos` が各トークンのタグと、文字列の中の位置を返します。

```csharp
using Segmenter tagger = Segmenter.Open(Language.Japanese, "models/japanese_pos.model");
foreach (Token token in tagger.SegmentWithPos("これはテストです。"))
{
    Console.WriteLine($"{token.Start}-{token.End}\t{token.Surface}\t{UposTags.GetName(token.Pos)}");
}
```

```text
0-2	これ	PRON
2-3	は	ADP
3-6	テスト	NOUN
6-8	です	AUX
8-9	。	PUNCT
```

UTF-8 でのオフセット、ユーザー辞書、学習、エラー、`Dispose` の規則は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/dotnet.html)にあります。

## 開発

```sh
make setup-litsea-c-tools   # Makefile が固定するバージョンの cbindgen と cargo-c
make test-litsea-dotnet     # cargo-c がインストールしたライブラリに対するビルド・テスト・パッケージの確認
make lint-litsea-dotnet     # dotnet format --verify-no-changes
```

## ライセンス

MIT です。[LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) を参照してください。
