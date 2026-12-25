# litsea-go

Go bindings for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English and others ([supported languages](https://mosuka.github.io/litsea/en/language-support/overview.html)).

[日本語のREADME](README_ja.md)

The module calls the [C API](https://github.com/mosuka/litsea/tree/main/litsea-c) of Litsea through cgo. It loads models, segments and tags, takes a user dictionary, and trains. It is experimental, as the C API is.

## Install

Go 1.26 or later, a C compiler (on Windows, a MinGW-w64 gcc) and, on Linux and macOS, pkg-config are needed, and the library of the C API at the version of the module: the [archive of the release](https://github.com/mosuka/litsea/releases) for the system. On Linux x86_64:

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
```

In your module:

```sh
go get github.com/mosuka/litsea/litsea-go@v0.20.0
go build
```

The program links the static library, and runs by itself. The [documentation](https://mosuka.github.io/litsea/en/bindings/go.html) has the settings for Windows and for the shared library.

## Models are not bundled

The module ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and pass its path. The model file identifies itself, and `HasPOS` reports whether it tags.

## Usage

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model")
if err != nil {
	log.Fatal(err)
}
defer segmenter.Close()

words, err := segmenter.Segment("これはテストです。")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("%q\n", words)
```

With a model that tags, `SegmentWithPOS` gives each token its tag and where it is in the text:

```go
tokens, err := segmenter.SegmentWithPOS("これはテストです。")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Println(token.Start, token.End, token.Surface, token.POS)
}
```

The [documentation](https://mosuka.github.io/litsea/en/bindings/go.html) has the user dictionary, training, errors and the rules of `Close`.

## Development

```sh
make setup-litsea-c-tools   # cbindgen and cargo-c, at the versions the Makefile pins
make test-litsea-go         # go vet and the tests, against the library cargo-c installs
make lint-litsea-go         # gofmt
```

## License

MIT. See [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE).
