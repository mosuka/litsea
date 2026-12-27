# .NET

`litsea-dotnet` は、Litsea の [C API](c.md) を P/Invoke（`LibraryImport`）で呼び出す .NET のパッケージです。**.NET 10 以降**が必要です。トリミングと Native AOT に対応しています。

C API と同じく実験的なもので、Litsea のマイナーバージョンで変わることがあります。

## インストール

パッケージの名前は `Litsea` で、nuget.org にあります。対応する各システムの C API のライブラリを `runtimes/<rid>/native/` に含みます。システムは `linux-x64`、`linux-arm64`、`osx-x64`、`osx-arm64`、`win-x64`、`win-arm64` で、[C API のアーカイブ](c.md#インストール)と同じです。プロジェクトに追加します。

```sh
dotnet add package Litsea
```

.NET はパッケージの中のライブラリを見つけます。ランタイムを指定して publish したプログラムでは、ライブラリはプログラムの隣に置かれます。環境変数 `LITSEA_LIBRARY_FILE` にファイルを指定すると、代わりにそのライブラリを読み込みます。

アセンブリは `Litsea.DotNet.dll` で、名前空間は `Litsea` です。Windows のファイル名は大文字と小文字を区別しないので、アセンブリを `Litsea.dll` にすると、ライブラリの `litsea.dll` と同じファイルになるためです。

### ソースから

リポジトリのチェックアウトでパッケージを作ることもできます。Rust ツールチェーン（1.87 以降）と [cargo-c](https://github.com/lu-zero/cargo-c) 0.10.28 以降が必要です。Linux x64 では次のとおりです。

```sh
cargo install --locked cargo-c
cargo cinstall --release -p litsea-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
mkdir -p runtimes/linux-x64/native
cp dist/lib/liblitsea.so runtimes/linux-x64/native/
dotnet pack litsea-dotnet/src/Litsea/Litsea.csproj -c Release -o feed -p:LitseaRuntimesDir="$PWD/runtimes"
```

ライブラリは、macOS（arm64）では `dist/lib/liblitsea.dylib` を `runtimes/osx-arm64/native/` に、Windows（x64）では `dist/bin/litsea.dll` を `runtimes/win-x64/native/` に置きます。できたパッケージを、ディレクトリ `feed` からプロジェクトに追加します。

```sh
dotnet add package Litsea --source /path/to/litsea/feed
```

## モデルの入手

パッケージにモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリからダウンロードし、そのパスを渡してください（[事前学習済みモデル](../pre-trained-models.md)を参照）。モデルの種別はファイルから判定するので、フラグは不要です。読み込んだモデルの種別は `HasPos` で分かります。

## 分割と品詞タグ付け

`litsea-dotnet/examples/Segment` はテキストを分割し、モデルがタグ付けに対応していればトークンに品詞を付けます。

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

この例はリポジトリのプロジェクトを参照していて、そのプロジェクトはライブラリを含みません。[C API](c.md#インストール) のライブラリを `dist/` に置き、リポジトリのルートで次を実行します。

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

`Token` は、表層形（`Surface`）、タグ（`Pos`。タグ付けしないときは `Upos.None`）、2 種類の範囲を持ちます。`Start` と `End` は文字列のインデックス（UTF-16 のコード単位）で、`text[token.Start..token.End]` で切り出せます。`ByteStart` と `ByteEnd` は UTF-8 でのオフセットです。基本多言語面の外の文字は、2 コード単位・4 バイトになります。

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

トークンはテキストを隙間なく覆います。空白で区切る言語では空白も 1 つのトークンになるので、トークンをつなげると常に入力に戻ります。

| メソッド | 返す値 |
|---------|-------|
| `Segment(text)` | 単語（`IReadOnlyList<string>`） |
| `SegmentTokens(text)` | 単語とオフセット（`IReadOnlyList<Token>`。タグなし） |
| `SegmentWithPos(text)` | 単語とオフセットとタグ |
| `SegmentBatch(texts)`、`SegmentWithPosBatch(texts)` | 複数のテキストを 1 回の呼び出しで処理した結果 |

`Segmenter.OpenBytes` はモデルのバイト列から、`Segmenter.OpenUri` はパス・`file://` パス・`http(s)://` URL からモデルを読み込みます。

## ユーザー辞書

1 つのトークンにしたい語は、モデルを読み込むメソッドのオプションで渡します。

```csharp
var options = new SegmenterOptions { UserWords = { "雪だるま", "新幹線" } };
using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model", options);
Console.WriteLine(string.Join(" / ", segmenter.Segment("雪だるまを作る")));
```

```text
雪だるま / を / 作る
```

語を渡さなければ `雪 / だる / ま / を / 作る` です。`UserWordTags` は、`SegmentWithPos` がその語に付けるタグも固定します。

```csharp
var options = new SegmenterOptions { UserWordTags = { ["チャットGPT"] = Upos.Propn } };
```

`UserWordsGate` は flip ratio（`0.0`〜`1.0`）を設定し、モデルの margin が十分小さい場所にだけ語を適用します。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## 学習

`Trainer.TrainSegmentation` はコーパスを読み、完成したモデルを書き出して、コーパスへの当てはまりの指標を返します。

```csharp
MulticlassMetrics metrics = Trainer.TrainSegmentation(Language.Japanese, [corpus], model);
Console.WriteLine($"Accuracy: {metrics.Accuracy:F2}%");
```

学習のメソッドは 3 つあり、どれも `Trainer` の静的メソッドです。

| メソッド | 学習するモデル | オプションと既定値 |
|----------|----------------|--------------------|
| `TrainSegmentation` | 分割モデル。同梱のモデルと同じ方法 | `epochs`（10）、`prune`（0。すべての特徴量を残す）、`tagFree`（`false`） |
| `TrainPos` | 分割と品詞タグ付けを行うモデル。コーパスの全単語に UPOS タグが必要 | `epochs`（10）、`featureSet`（`FeatureSet.Fast`）、`dominance`（0.99） |
| `TrainAdaBoost` | 数キロバイトの分割モデル。ブースティングで学習する | `iterations`（100）、`threshold`（0.01）、`tagFree`（`false`）、続きから学習するモデルを渡す `baseModel` |

どのメソッドも、単語の区切りが空白かタブかをコーパスごとに読み取ります。`format` で指定することもできます。

オプションは [`litsea train`](../litsea-cli/train.md) と同じもので、コーパスとオプションが同じなら同じモデルができます。選び方は[モデルの学習](../training-guide/training-models.md)を参照してください。

### 学習を止める

学習は呼び出したスレッドをブロックし、`CancellationToken` が取り消されると止まります。時間の上限には、`TimeSpan` を渡して作った `CancellationTokenSource` のトークンを使います。

```csharp
// When the token is cancelled, the training stops, and the model is
// written as far as it was trained.
var metrics = Trainer.TrainSegmentation(
    Language.Japanese, [corpus], model, epochs: epochs, cancellationToken: cancellationToken);
if (cancellationToken.IsCancellationRequested)
{
    Console.WriteLine("The training was cut short.");
}
```

途中で止めることは例外では**ありません**。学習は次のチェックポイントで止まり、そこまでのモデルを書き出して指標を返します。途中で止まったことはトークンで分かります。例外は、何も学習しないうちにトークンが取り消された場合です。書き出すモデルがないので、`OperationCanceledException` を投げます。

## エラー

ライブラリの失敗は `LitseaException` で、何が失敗したかは `Kind` で分かります。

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

| `LitseaErrorKind` | 投げる場合 |
|-------------------|-----------|
| `InvalidArgument` | 未知の言語・タグ・特徴量セット、`0.0`〜`1.0` の範囲外の gate、学習に使えないオプションやコーパス |
| `Model` | ダウンロードに失敗した、またはファイルが旧形式の joint POS モデル |
| `IO` | ファイルを読み書きできない |
| `Parse` | モデルまたはコーパスの形式が不正 |
| `Unsupported` | このビルドのライブラリでは使えない操作 |
| `PosUnavailable` | 分割専用モデルで品詞タグ付けを要求した |
| `Runtime` | 上のどれにも当てはまらない失敗 |
| `Panic` | ライブラリの不具合 |
| `IncompatibleLibrary` | 読み込んだライブラリのインターフェースが、パッケージの前提と違う |

引数は .NET の例外で検査します。null には `ArgumentNullException`、対にならないサロゲートを含む文字列（UTF-8 にできない）には `ArgumentException`、負のラウンド数やエポック数には `ArgumentOutOfRangeException` を投げます。Dispose したオブジェクトの呼び出しは `ObjectDisposedException` を投げます。

## 寿命とスレッド

`Segmenter` は、ガベージコレクターから見えないメモリを持つので、使い終わったら `Dispose`（`using`）してください。参照されなくなったものも、ファイナライザーが解放します。ほかのスレッドが使っている間に `Dispose` しても構いません。実行中の呼び出しは最後まで動き、最後の 1 つが終わると解放されます。

1 つの `Segmenter` を複数のスレッドから同時に使えます。呼び出しは並列に動き、互いに待ちません。学習も、書き出すモデルのファイルが別なら、同時に動かせます。

## 開発

```sh
make setup-litsea-c-tools   # Makefile が固定するバージョンの cbindgen と cargo-c
make test-litsea-dotnet     # cargo-c がインストールしたライブラリに対するビルド・テスト・パッケージの確認
make lint-litsea-dotnet     # dotnet format --verify-no-changes
```

ビルドでは、アナライザーの警告をエラーとして扱います。テストは、feature `test-hooks` を付けてビルドした C API のライブラリに対して動かし、その後、独立したプロジェクトにパッケージを追加して例を実行します。C API に関数や定数を追加すると、パッケージがそれを使うか、使わない理由を一覧に書くまで、テストが失敗します。
