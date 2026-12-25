# litsea-c

A C API for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English and others ([supported languages](https://mosuka.github.io/litsea/en/language-support/overview.html)).

[日本語のREADME](README_ja.md)

A header (`litsea.h`) and a library, for C and C++ programs and for the languages that call C. It loads models, segments and tags, takes a user dictionary, and trains. The interface is experimental: it can change in a minor version of Litsea, and `LITSEA_ABI_VERSION` changes with it.

## Install

Each [release](https://github.com/mosuka/litsea/releases) has an archive of the library for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (x64, arm64). On Linux x86_64, extract it to `dist/`:

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
```

`dist/` then has `include/litsea.h`, the shared and the static library in `lib/`, and `lib/pkgconfig/litsea.pc`. On Windows, `litsea.dll` is in `bin/`. The [documentation](https://mosuka.github.io/litsea/en/bindings/c.html) has the names of the archives, and how to build the library from the sources.

## Models are not bundled

The library ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and pass its path. The model file identifies itself, and `litsea_segmenter_has_pos` reports whether it tags.

## Usage

[`examples/segment.c`](https://github.com/mosuka/litsea/blob/main/litsea-c/examples/segment.c) segments and tags a text:

```sh
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o segment litsea-c/examples/segment.c $(pkg-config --cflags --libs litsea)
LD_LIBRARY_PATH="$PWD/dist/lib" ./segment japanese models/japanese_pos.model "これはテストです。"
```

```text
0-6	これ	PRON
6-9	は	ADP
9-18	テスト	NOUN
18-24	です	AUX
24-27	。	PUNCT
```

[`examples/train.c`](https://github.com/mosuka/litsea/blob/main/litsea-c/examples/train.c) trains a model from a corpus. The [documentation](https://mosuka.github.io/litsea/en/bindings/c.html) has the rules of the API and its functions.

## Development

```sh
make setup-litsea-c-tools    # cbindgen and cargo-c, at the versions the Makefile pins
make header-litsea-c         # make include/litsea.h again after a change of the functions
make test-litsea-c           # cargo test, then the C tests (needs CMake 3.22 or later)
```

A function that is added goes into `abi/symbols.txt` too.

## License

MIT. See [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE).
