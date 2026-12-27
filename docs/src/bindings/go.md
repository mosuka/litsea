# Go

`litsea-go` is a Go module over the [C API](c.md) of Litsea, which it calls through cgo. It requires **Go 1.26 or later**, a C compiler (on Windows, a MinGW-w64 gcc) and, on Linux and macOS, pkg-config.

The binding is experimental, as the C API is: it can change in a minor version of Litsea.

## Installation

A Go module is source code alone, so the library of the C API is installed beside it, at the same version: the archive of the release for the system, extracted to `dist/` as the [C page](c.md#installation) shows. On Linux x86_64:

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
```

Then add the module of the same version:

```sh
go get github.com/mosuka/litsea/litsea-go@v0.20.0
```

The tags of the module are `litsea-go/v<version>`, and a release of Litsea makes the one of its version. On a system without an archive, build the library from the sources ([C](c.md#from-the-sources)), with `scripts/write_litsea_static_pc.sh dist` on Linux and macOS, and add the module from the same commit.

The go command then finds the library through these settings:

| System | Settings |
|--------|----------|
| Linux, macOS | `PKG_CONFIG_PATH` is `dist/lib/pkgconfig`. The program links the static library, and runs by itself |
| Linux, macOS, with the build tag `litsea_dynamic` | The same. The program links the shared library, which the loader has to find when it starts (`LD_LIBRARY_PATH`, or a run path) |
| Windows | `CGO_CFLAGS` is `-I<dist>/include` and `CGO_LDFLAGS` is `-L<dist>/bin`. The program links `litsea.dll`, which has to be on `PATH` when it runs |
| Any, with the build tag `litsea_flags` | The package adds no flags of its own: `CGO_CFLAGS` and `CGO_LDFLAGS` have all of them |

The paths are absolute. The go command does not notice that the library has changed: after another build of it, run `go build -a` once.

## Getting a model

The module contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model identifies its own kind, so `HasPOS` reports what was loaded and no flag is needed.

## Segmentation and POS tagging

`litsea-go/examples/segment` segments a text, and tags its tokens when the model is one for tagging:

```go
// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//	segment <language> <model> <text>
//
// Prints a token per line: where it is in the text, in bytes, the token and
// its tag.
package main

import (
	"fmt"
	"os"

	litsea "github.com/mosuka/litsea/litsea-go"
)

func main() {
	if len(os.Args) != 4 {
		fmt.Fprintln(os.Stderr, "usage: segment <language> <model> <text>")
		os.Exit(2)
	}
	if err := run(os.Args[1], os.Args[2], os.Args[3]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(languageName, model, text string) error {
	language, err := litsea.ParseLanguage(languageName)
	if err != nil {
		return err
	}
	segmenter, err := litsea.Open(language, model)
	if err != nil {
		return err
	}
	defer segmenter.Close()

	segment := segmenter.SegmentTokens
	if segmenter.HasPOS() {
		segment = segmenter.SegmentWithPOS
	}
	tokens, err := segment(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		tag := "-"
		if token.POS != litsea.UPOSNone {
			tag = token.POS.String()
		}
		fmt.Printf("%d-%d\t%s\t%s\n", token.Start, token.End, token.Surface, tag)
	}
	return nil
}
```

With the settings of the installation, in `litsea-go/`:

```sh
go run ./examples/segment japanese ../models/japanese_pos.model "これはテストです。"
```

```text
0-6	これ	PRON
6-9	は	ADP
9-18	テスト	NOUN
18-24	です	AUX
24-27	。	PUNCT
```

The offsets are **byte** offsets, as Go indexes a string. The tokens cover the text without gaps, and for space-delimited languages the whitespace is a token of its own, so the tokens always reconstruct the input. Each surface is a slice of the text that was passed: it is not copied, and keeps the memory of the text in use.

| Method | What it returns |
|--------|-----------------|
| `Segment(text)` | The words: `[]string` |
| `SegmentTokens(text)` | The words with their offsets: `[]Token`, without tags |
| `SegmentWithPOS(text)` | The words with their offsets and tags |
| `SegmentBatch(texts)`, `SegmentWithPOSBatch(texts)` | The same for several texts in one call |

`OpenBytes` loads a model from its bytes, and `OpenURI` from a path, a `file://` path or an `http(s)://` URL.

## User dictionary

Words that are to be single tokens are options of the functions that load a model:

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model",
	litsea.WithUserWords("雪だるま", "新幹線"))
```

`雪だるまを作る` is then `雪だるま` / `を` / `作る`; without the words it is `雪` / `だる` / `ま` / `を` / `作る`. `WithUserWordTags` also fixes the tag `SegmentWithPOS` gives a word:

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese_pos.model",
	litsea.WithUserWordTags(map[string]litsea.UPOS{"チャットGPT": litsea.UPOSPropn}))
```

`WithUserWordsGate` sets a flip ratio in `0.0`–`1.0`, which applies a word only where the model's margin against it is small enough. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## Training

`TrainSegmentation` reads corpora, writes a finished model, and returns how well it fits the corpora:

```go
metrics, err := litsea.TrainSegmentation(context.Background(), litsea.Japanese, corpora, model)
if err != nil {
	return err
}
```

There are three trainings:

| Function | Trains | Options and their defaults |
|----------|--------|----------------------------|
| `TrainSegmentation` | A segmentation model, as the bundled ones | `WithEpochs` (10), `WithPrune` (0, which keeps every feature), `WithTagFree` |
| `TrainPOS` | A model that segments and tags. Every word of the corpora needs a UPOS tag | `WithEpochs` (10), `WithFeatureSet` (`FeatureSetFast`), `WithDominance` (0.99) |
| `TrainAdaBoost` | A segmentation model of a few kilobytes, by boosting | `WithIterations` (100), `WithThreshold` (0.01), `WithTagFree`, `WithBaseModel` for a model to go on from |

All three read from each corpus whether spaces or tabs separate its words; `WithCorpusFormat` says it instead.

The options are those of [`litsea train`](../litsea-cli/train.md), and the same corpora and options give the same model. [Training Models](../training-guide/training-models.md) says how to choose them.

### Stopping a training

A training blocks the goroutine that calls it, and stops when its context is done:

```go
// After a minute the training stops, and the model is written as far as
// it was trained.
ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
defer cancel()
metrics, err := litsea.TrainPOS(ctx, litsea.Japanese, corpora, model, litsea.WithEpochs(20))
if err != nil {
	return err
}
if ctx.Err() != nil {
	fmt.Println("the training was cut short")
}
```

Stopping is **not** an error: training stops at its next check point, still writes the partially trained model, and returns its metrics; `ctx.Err()` tells that it was cut short. Only a training that its context ends before it has learned anything has no model to write, and fails with an error that is `ctx.Err()` for `errors.Is`.

## Errors

An error of the library is a `*litsea.Error` with a `Kind` and a `Message`, and `errors.Is` tells its kind:

```go
_, err := litsea.Open(litsea.Japanese, "no/such.model")
fmt.Println(errors.Is(err, litsea.ErrIO))

var failure *litsea.Error
if errors.As(err, &failure) {
	fmt.Println(failure.Kind)
}
```

| Error | Returned when |
|-------|---------------|
| `ErrInvalidArgument` | Text or a path that is not UTF-8, an unknown language, tag or feature set, a gate outside `0.0`–`1.0`, an option or a corpus that a training cannot use |
| `ErrModel` | Download failed, or the file is a legacy joint POS model |
| `ErrIO` | A file could not be read or written |
| `ErrParse` | The model or the corpus is malformed |
| `ErrUnsupported` | The operation is unavailable in this build of the library |
| `ErrPOSUnavailable` | POS tagging requested from a segmentation-only model |
| `ErrRuntime` | A failure that fits none of the above |
| `ErrPanic` | A bug in the library |
| `ErrClosed` | The object was closed |
| `ErrIncompatibleLibrary` | The shared library the program found has another interface than the one it was built with |

The last two are not a `*litsea.Error`.

## Lifetimes and goroutines

A `Segmenter` holds memory the garbage collector does not see, so `Close` it when it is no longer needed. One that is no longer reachable is freed too, at some time after a collection. `Close` may come while other goroutines use the segmenter: their calls go on to their end, and the last one frees it.

Goroutines may use one `Segmenter` at the same time. Their calls run in parallel, and none waits for another. Trainings run at the same time too, each with a model file of its own.

## Development

```sh
make setup-litsea-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make test-litsea-go         # go vet and the tests, against the library cargo-c installs
make lint-litsea-go         # gofmt
```

The tests run under the race detector and, on Linux and macOS, with the checks of cgo on pointers and with the shared library too. A function or a constant the C API gains fails a test until the package uses it or lists why it does not.
