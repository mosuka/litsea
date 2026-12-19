# .NET

`litsea-dotnet` is a .NET package over the [C API](c.md) of Litsea, which it calls through P/Invoke (`LibraryImport`). It requires **.NET 10 or later**, and is trimming and Native AOT compatible.

The binding is experimental, as the C API is: it can change in a minor version of Litsea.

## Installation

The package is named `Litsea`, on nuget.org. It holds the library of the C API for each system it supports, in `runtimes/<rid>/native/`: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64`, `win-x64` and `win-arm64`, the systems of the [archives of the C API](c.md#installation). Add it to a project:

```sh
dotnet add package Litsea
```

.NET finds the library in the package, and a program that is published for a runtime has it next to it. The environment variable `LITSEA_LIBRARY_FILE` names a file of the library to load instead.

The assembly is `Litsea.DotNet.dll`, and its namespace is `Litsea`: on Windows, whose file names ignore case, an assembly `Litsea.dll` would be the file of the library `litsea.dll`.

### From the sources

To make the package in a checkout of the repository, with a Rust toolchain (1.87 or later) and [cargo-c](https://github.com/lu-zero/cargo-c) 0.10.28 or later; on Linux x64:

```sh
cargo install --locked cargo-c
cargo cinstall --release -p litsea-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
mkdir -p runtimes/linux-x64/native
cp dist/lib/liblitsea.so runtimes/linux-x64/native/
dotnet pack litsea-dotnet/src/Litsea/Litsea.csproj -c Release -o feed -p:LitseaRuntimesDir="$PWD/runtimes"
```

The library is `dist/lib/liblitsea.dylib` in `runtimes/osx-arm64/native/` on macOS (arm64), and `dist/bin/litsea.dll` in `runtimes/win-x64/native/` on Windows (x64). Then add the package from the directory `feed` to a project:

```sh
dotnet add package Litsea --source /path/to/litsea/feed
```

## Getting a model

The package contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model identifies its own kind, so `HasPos` reports what was loaded and no flag is needed.

## Segmentation and POS tagging

`litsea-dotnet/examples/Segment` segments a text, and tags its tokens when the model is one for tagging:

```csharp
// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//     Segment <language> <model> <text>
//
// Prints a token per line: where it is in the string, the token and its tag.

using Litsea;

if (args.Length != 3)
{
    Console.Error.WriteLine("usage: Segment <language> <model> <text>");
    return 2;
}

try
{
    Language language = Languages.Parse(args[0]);
    using Segmenter segmenter = Segmenter.Open(language, args[1]);

    // The tokens are .NET values: there is nothing to free after them.
    IReadOnlyList<Token> tokens = segmenter.HasPos
        ? segmenter.SegmentWithPos(args[2])
        : segmenter.SegmentTokens(args[2]);
    foreach (Token token in tokens)
    {
        string tag = UposTags.GetName(token.Pos) ?? "-";
        Console.WriteLine($"{token.Start}-{token.End}\t{token.Surface}\t{tag}");
    }
    return 0;
}
catch (LitseaException e)
{
    Console.Error.WriteLine($"{e.Kind}: {e.Message}");
    return 1;
}
```

The example refers to the project of the repository, which holds no library: run it from the root of the repository, with the library of the [C API](c.md#installation) in `dist/`:

```sh
LITSEA_LIBRARY_FILE="$PWD/dist/lib/liblitsea.so" dotnet run --project litsea-dotnet/examples/Segment -- japanese models/japanese_pos.model "これはテストです。"
```

```text
0-2	これ	PRON
2-3	は	ADP
3-6	テスト	NOUN
6-8	です	AUX
8-9	。	PUNCT
```

A `Token` has its `Surface`, its tag (`Pos`, `Upos.None` without tagging) and two ranges: `Start` and `End` are indexes of the string (UTF-16 code units), as `text[token.Start..token.End]` takes, and `ByteStart` and `ByteEnd` are offsets in its UTF-8. A character outside the Basic Multilingual Plane takes two code units and four bytes:

```csharp
using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese_pos.model");
foreach (Token token in segmenter.SegmentTokens("𠮷野家で食べた"))
{
    Console.WriteLine($"{token.Surface}\t{token.Start}-{token.End}\t{token.ByteStart}-{token.ByteEnd}");
}
```

```text
𠮷	0-2	0-4
野家	2-4	4-10
で	4-5	10-13
食べ	5-7	13-19
た	7-8	19-22
```

The tokens cover the text without gaps, and for space-delimited languages the whitespace is a token of its own, so the tokens always reconstruct the input.

| Method | What it returns |
|--------|-----------------|
| `Segment(text)` | The words: `IReadOnlyList<string>` |
| `SegmentTokens(text)` | The words with their offsets: `IReadOnlyList<Token>`, without tags |
| `SegmentWithPos(text)` | The words with their offsets and tags |
| `SegmentBatch(texts)`, `SegmentWithPosBatch(texts)` | The same for several texts in one call |

`Segmenter.OpenBytes` loads a model from its bytes, and `Segmenter.OpenUri` from a path, a `file://` path or an `http(s)://` URL.

## User dictionary

Words that are to be single tokens are options of the methods that load a model:

```csharp
var options = new SegmenterOptions { UserWords = { "雪だるま", "新幹線" } };
using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model", options);
Console.WriteLine(string.Join(" / ", segmenter.Segment("雪だるまを作る")));
```

```text
雪だるま / を / 作る
```

Without the words the text is `雪 / だる / ま / を / 作る`. `UserWordTags` also fixes the tag `SegmentWithPos` gives a word:

```csharp
var options = new SegmenterOptions { UserWordTags = { ["チャットGPT"] = Upos.Propn } };
```

`UserWordsGate` sets a flip ratio in `0.0`–`1.0`, which applies a word only where the model's margin against it is small enough. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## Training

`FeatureExtractor.Extract` writes the features of a corpus, and a `Trainer` trains a segmentation model from them:

```csharp
FeatureExtractor.Extract(Language.Japanese, corpus, features);
// At most 100 rounds.
using var trainer = new Trainer(0.01, 100, features);
BinaryMetrics metrics = trainer.Train(model);
Console.WriteLine($"Accuracy: {metrics.Accuracy:F2}%");
```

`FeatureExtractor.ExtractTwoStage` and a `TwoStageTrainer` do the same for a model that segments and tags. A two-stage trainer trains once; `IsAvailable` tells whether it still can. `PerceptronTrainer` trains a multiclass model. `LoadModel` of a `Trainer` and of a `PerceptronTrainer` loads a model for the training to go on from.

The other arguments are `CorpusFormat.Tsv` for a corpus with tabs between its words, `tagFree` for a smaller and faster segmentation model, `featureSet` for the features of the second stage, and `dominance` for the share at which a word always gets one tag.

### Stopping a training

A training blocks the thread that calls it, and stops when its `CancellationToken` is cancelled. A `CancellationTokenSource` made with a `TimeSpan` gives a token for a time limit:

```csharp
// When the token is cancelled, the training stops, and the model is
// written as far as it was trained.
var metrics = trainer.Train(model, cancellationToken);
if (cancellationToken.IsCancellationRequested)
{
    Console.WriteLine("The training was cut short.");
}
```

Stopping is **not** an exception: training stops at its next check point, still writes the partially trained model, and returns its metrics; the token tells that it was cut short. Only a training whose token is cancelled before it has learned anything has no model to write, and throws `OperationCanceledException`.

## Errors

A failure of the library is a `LitseaException`, whose `Kind` tells what failed:

```csharp
try
{
    using Segmenter segmenter = Segmenter.Open(Language.Japanese, "no/such.model");
}
catch (LitseaException e)
{
    Console.WriteLine(e.Kind);
}
```

| `LitseaErrorKind` | Thrown when |
|-------------------|-------------|
| `InvalidArgument` | An unknown language, tag or feature set, a gate outside `0.0`–`1.0`, a two-stage trainer that has trained |
| `Model` | Download failed, or the file is a legacy joint POS model |
| `IO` | A file could not be read or written |
| `Parse` | The model or training data is malformed |
| `Unsupported` | The operation is unavailable in this build of the library |
| `PosUnavailable` | POS tagging requested from a segmentation-only model |
| `Runtime` | A failure that fits none of the above |
| `Panic` | A bug in the library |
| `IncompatibleLibrary` | The library that was loaded has another interface than the one the package is written for |

The arguments are checked by .NET's own exceptions: `ArgumentNullException` for a null, `ArgumentException` for a string with a lone surrogate, which has no UTF-8, and `ArgumentOutOfRangeException` for a negative number of rounds or epochs. A call on an object that was disposed throws `ObjectDisposedException`.

## Lifetimes and threads

A `Segmenter` and the trainers hold memory the garbage collector does not see, so `Dispose` them (`using`) when they are no longer needed. One that is no longer reachable is freed too, by its finalizer. `Dispose` may come while other threads use the object: their calls go on to their end, and the last one frees it.

Threads may use one `Segmenter` at the same time. Their calls run in parallel, and none waits for another. The calls on one trainer take turns.

## Development

```sh
make setup-litsea-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make test-litsea-dotnet     # the build, the tests and the package, against the library cargo-c installs
make lint-litsea-dotnet     # dotnet format --verify-no-changes
```

The build treats the warnings of the analyzers as errors. The tests run against the library of the C API built with the feature `test-hooks`, and then a project of its own adds the package and runs the example. A function or a constant the C API gains fails a test until the package uses it or lists why it does not.
