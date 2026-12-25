# litsea-dotnet

.NET bindings for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English and others ([supported languages](https://mosuka.github.io/litsea/en/language-support/overview.html)).

[日本語のREADME](README_ja.md)

The package calls the [C API](https://github.com/mosuka/litsea/tree/main/litsea-c) of Litsea through P/Invoke. It loads models, segments and tags, takes a user dictionary, and trains. It is experimental, as the C API is.

## Install

.NET 10 or later is needed. The package `Litsea` holds the library of the C API for each system it supports. Add it from nuget.org:

```sh
dotnet add package Litsea
```

The [documentation](https://mosuka.github.io/litsea/en/bindings/dotnet.html) shows how to make the package from a checkout of the repository.

## Models are not bundled

The package ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and pass its path. The model file identifies itself, and `HasPos` reports whether it tags.

## Usage

```csharp
using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model");
Console.WriteLine(string.Join(" / ", segmenter.Segment("これはテストです。")));
```

```text
これ / は / テスト / です / 。
```

With a model that tags, `SegmentWithPos` gives each token its tag and where it is in the string:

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

The [documentation](https://mosuka.github.io/litsea/en/bindings/dotnet.html) has the offsets in UTF-8, the user dictionary, training, errors and the rules of `Dispose`.

## Development

```sh
make setup-litsea-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make test-litsea-dotnet     # the build, the tests and the package, against the library cargo-c installs
make lint-litsea-dotnet     # dotnet format --verify-no-changes
```

## License

MIT. See [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE).
