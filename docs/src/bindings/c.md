# C

`litsea-c` is the C API of Litsea: a header (`litsea.h`) and a library, for C and C++ programs and for the languages that call C. The header is C99, and C++ reads it too.

The interface is experimental: it can change in a minor version of Litsea. `LITSEA_ABI_VERSION` of the header changes when it does, so a program compares it with `litsea_abi_version()` when it starts.

## Installation

Each release of Litsea has an archive of the library for six systems, on its [GitHub release](https://github.com/mosuka/litsea/releases):

| System | Archive |
|--------|---------|
| Linux x86_64 (glibc 2.17 or later) | `litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip` |
| Linux aarch64 (glibc 2.17 or later) | `litsea-c-aarch64-unknown-linux-gnu-v0.20.0.zip` |
| macOS x86_64 (13.0 or later) | `litsea-c-x86_64-apple-darwin-v0.20.0.zip` |
| macOS arm64 (13.0 or later) | `litsea-c-aarch64-apple-darwin-v0.20.0.zip` |
| Windows x64 | `litsea-c-x86_64-pc-windows-msvc-v0.20.0.zip` |
| Windows arm64 | `litsea-c-aarch64-pc-windows-msvc-v0.20.0.zip` |

The archive holds a directory of its own name. On Linux x86_64, extract it to `dist/`, the directory the examples of this page use:

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
```

`dist/` then holds:

| File | What it is |
|------|------------|
| `include/litsea.h` | The header, with the rules of the API at its top |
| `lib/liblitsea.so`, `lib/liblitsea.dylib`, `bin/litsea.dll` with `lib/litsea.dll.lib` | The shared library on Linux, macOS and Windows |
| `lib/liblitsea.a`, `lib/litsea.lib` | The static library |
| `lib/pkgconfig/litsea.pc` | The pkg-config file |
| `lib/pkgconfig/litsea-static.pc` | The pkg-config file of the static library, on Linux and macOS ([Linking the static library](#linking-the-static-library)) |

The pkg-config files find the library from their own directory, so `dist/` can be moved.

### From the sources

On another system, build the library with a Rust toolchain (1.87 or later) and [cargo-c](https://github.com/lu-zero/cargo-c) 0.10.28 or later. In a checkout of the repository:

```sh
cargo install --locked cargo-c
cargo cinstall --release -p litsea-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`dist/` then holds the same files, except `litsea-static.pc`, and its pkg-config file names the directory of the build.

## Getting a model

The library contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model identifies its own kind, so `litsea_segmenter_has_pos` reports what was loaded and no flag is needed.

## Segmentation and POS tagging

`litsea-c/examples/segment.c` segments a text, and tags its tokens when the model is one for tagging:

```c
/* Segments a text with a model and, when the model is one for tagging, tags
 * its tokens.
 *
 *     segment <language> <model> <text>
 *
 * Prints a token per line: where it is in the text, in bytes, the token and
 * its tag. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    LitseaLanguage language = 0;
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaTokens tokens = {NULL, 0};
    const uint8_t *text = NULL;
    size_t i = 0;

    if (argc != 4) {
        fprintf(stderr, "usage: segment <language> <model> <text>\n");
        return 2;
    }
    if (litsea_abi_version() != LITSEA_ABI_VERSION) {
        fprintf(stderr, "the library and the header do not belong together\n");
        return 1;
    }

    status = litsea_language_parse((const uint8_t *)argv[1], strlen(argv[1]), &language, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the language", status, error);
    }
    status = litsea_segmenter_from_path(language, (const uint8_t *)argv[2], strlen(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }

    text = (const uint8_t *)argv[3];
    if (litsea_segmenter_has_pos(segmenter)) {
        status = litsea_segmenter_segment_with_pos(segmenter, text, strlen(argv[3]), &result, &error);
    } else {
        status = litsea_segmenter_segment(segmenter, text, strlen(argv[3]), &result, &error);
    }
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }

    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        const LitseaToken *token = &tokens.ptr[i];
        const char *tag = litsea_upos_name(token->pos);
        printf("%lu-%lu\t%.*s\t%s\n", (unsigned long)token->byte_start,
               (unsigned long)token->byte_end, (int)token->surface.len,
               (const char *)token->surface.ptr, tag != NULL ? tag : "-");
    }
    litsea_result_free(result);
    return 0;
}
```

With the library in `dist/`:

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

On macOS the variable is `DYLD_LIBRARY_PATH`.

The offsets are **byte** offsets into the text that was passed. The tokens cover it without gaps, and for space-delimited languages the whitespace is a token of its own, so the tokens always reconstruct the input.

`litsea_segmenter_segment_batch` and `litsea_segmenter_segment_with_pos_batch` take an array of `LitseaStr` and return one result for all the texts: `litsea_result_len` gives their number, and `litsea_result_tokens` the tokens of one of them.

## User dictionary

The words of a `LitseaUserDictionary` become single tokens where they occur. A segmenter takes it when it is made, and keeps a copy:

```c
LitseaUserDictionary *dictionary = NULL;
LitseaSegmenter *segmenter = NULL;

litsea_user_dictionary_new(&dictionary, NULL);
litsea_user_dictionary_add(dictionary, (const uint8_t *)word, strlen(word), NULL);
litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, (const uint8_t *)model, strlen(model),
                           dictionary, &segmenter, NULL);
litsea_user_dictionary_free(dictionary);
/* With the word 雪だるま and japanese.model, 雪だるまを作る is 雪だるま / を / 作る.
 * Without it: 雪 / だる / ま / を / 作る. */
```

`litsea_user_dictionary_add_with_pos` also fixes the tag `litsea_segmenter_segment_with_pos` gives the word, and `litsea_user_dictionary_set_gate` sets a flip ratio in `0.0`–`1.0`, which applies a word only where the model's margin against it is small enough. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## Training

`litsea-c/examples/train.c` trains a model from a corpus and segments with it:

```c
/* Trains a Japanese segmentation model from a corpus, which has a sentence
 * per line with a space between the words, and segments a text with it.
 *
 *     train <corpus> <model>
 *
 * Writes the file <model>. Prints the tokens of the text, one per line. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* A C string as the two arguments a function takes for text. */
#define TEXT_ARG(string) (const uint8_t *)(string), strlen(string)

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    /* "これはテストです。", in UTF-8. */
    const char *text = "\xe3\x81\x93\xe3\x82\x8c\xe3\x81\xaf\xe3\x83\x86\xe3\x82\xb9\xe3\x83\x88"
                       "\xe3\x81\xa7\xe3\x81\x99\xe3\x80\x82";
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaMulticlassMetrics *metrics = NULL;
    LitseaStr corpus = {NULL, 0};
    LitseaTokens tokens = {NULL, 0};
    size_t i = 0;

    if (argc != 3) {
        fprintf(stderr, "usage: train <corpus> <model>\n");
        return 2;
    }

    /* The model, from one corpus, with the default options. */
    corpus.ptr = (const uint8_t *)argv[1];
    corpus.len = strlen(argv[1]);
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, &corpus, 1, TEXT_ARG(argv[2]),
                                       NULL, NULL, &metrics, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the training", status, error);
    }
    fprintf(stderr, "accuracy: %.2f%%\n", litsea_multiclass_metrics_scores(metrics).accuracy);
    litsea_multiclass_metrics_free(metrics);

    /* A text. */
    status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, TEXT_ARG(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }
    status = litsea_segmenter_segment(segmenter, TEXT_ARG(text), &result, &error);
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }
    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        printf("%.*s\n", (int)tokens.ptr[i].surface.len, (const char *)tokens.ptr[i].surface.ptr);
    }
    litsea_result_free(result);
    return 0;
}
```

There are three trainings. Each reads corpora, as many as you pass, and writes a finished model:

| Function | Trains | Options and their defaults |
|----------|--------|----------------------------|
| `litsea_train_segmentation` | A segmentation model, as the bundled ones | `LitseaSegmentationOptions`: `epochs` (10), `prune` (0, which keeps every feature), `tag_free` (`false`) |
| `litsea_train_pos` | A model that segments and tags. Every word of the corpora needs a UPOS tag | `LitseaPosOptions`: `epochs` (10), `feature_set` (`LITSEA_FEATURE_SET_FAST`), `dominance` (0.99) |
| `litsea_train_adaboost` | A segmentation model of a few kilobytes, by boosting | `LitseaAdaBoostOptions`: `iterations` (100), `threshold` (0.01), `tag_free` (`false`). `base_model` is a model to go on from |

Pass `NULL` for the default options. To change some, take the others from `litsea_segmentation_options_default()` and its siblings. `format` of each is `LITSEA_CORPUS_FORMAT_AUTO`, which reads from each file whether spaces or tabs separate its words.

The options are those of [`litsea train`](../litsea-cli/train.md), and the same corpora and options give the same model. [Training Models](../training-guide/training-models.md) says how to choose them.

A training runs on the thread that calls it. To stop it, pass a `LitseaCancelToken` and call `litsea_cancel_token_cancel` from another thread. Cancelling is **not** an error: training stops at its next check point, still writes the partially trained model, and returns its metrics. Only a training that is cancelled before it has learned anything has no model to write, and returns `LITSEA_STATUS_RUNTIME`. The library never installs a signal handler.

## The rules

- **Objects** are opaque structs behind a pointer. A function that stores such a pointer through its `out` argument makes an object, which the caller frees with `litsea_<type>_free`. Freeing `NULL` does nothing.
- **Errors**: a function that can fail returns a `LitseaStatus` and takes `LitseaError **error` as its last argument. When it fails and `error` is not `NULL`, it stores an error object there, which the caller frees with `litsea_error_free`. Its `out` arguments are left as they were.
- **Text** goes in as a pointer and a length, in UTF-8, and needs no NUL at its end; a path is text too. It comes out as a `LitseaStr`, which is valid until the object it was read from is freed, and does not end with a NUL.
- **Threads**: any thread may use or free any object. Functions that take a `const` pointer may run at the same time on the same object, so one segmenter serves every thread. The others, and freeing, need the caller to keep them apart.
- **Panics** do not leave the library: the function returns `LITSEA_STATUS_PANIC`.

| Status | Returned when |
|--------|---------------|
| `LITSEA_STATUS_OK` | The call succeeded (0) |
| `LITSEA_STATUS_INVALID_ARGUMENT` | A `NULL` that is not allowed, text that is not UTF-8, an unknown language, tag or feature set, a gate outside `0.0`–`1.0`, an option or a corpus that a training cannot use |
| `LITSEA_STATUS_MODEL` | Download failed, or the file is a legacy joint POS model |
| `LITSEA_STATUS_IO` | A file could not be read or written |
| `LITSEA_STATUS_PARSE` | The model or the corpus is malformed |
| `LITSEA_STATUS_UNSUPPORTED` | The scheme or operation is unavailable in this build |
| `LITSEA_STATUS_POS_UNAVAILABLE` | POS tagging requested from a segmentation-only model |
| `LITSEA_STATUS_RUNTIME` | A failure that fits none of the above, such as a training that is cancelled before it has learned anything |
| `LITSEA_STATUS_PANIC` | A bug in the library |

## API

The comments of [`litsea.h`](https://github.com/mosuka/litsea/blob/main/litsea-c/include/litsea.h) describe every function and type.

| Functions | What they do |
|-----------|--------------|
| `litsea_version`, `litsea_abi_version` | The version of Litsea, and of the binary interface |
| `litsea_status_name`, `litsea_error_status`, `litsea_error_message`, `litsea_error_free` | Errors |
| `litsea_language_count`, `_name`, `_parse` | Languages: a number (`LITSEA_LANGUAGE_JAPANESE`), and its name or code |
| `litsea_upos_name`, `_parse` | The 17 UPOS tags: a number (`LITSEA_UPOS_NOUN`), and its name |
| `litsea_user_dictionary_new`, `_add`, `_add_with_pos`, `_set_gate`, `_free` | The user dictionary |
| `litsea_segmenter_from_path`, `_from_bytes`, `_from_uri`, `_language`, `_has_pos`, `_free` | Segmenters: from a path, from bytes, or from a path, `file://` or `http(s)://` |
| `litsea_segmenter_segment`, `_segment_with_pos`, `_segment_batch`, `_segment_with_pos_batch` | Segmentation and tagging |
| `litsea_result_len`, `_tokens`, `_free` | The tokens of each text |
| `litsea_train_segmentation`, `_pos`, `_adaboost` | Training |
| `litsea_segmentation_options_default`, `litsea_pos_options_default`, `litsea_adaboost_options_default` | The default options of a training |
| `litsea_feature_set_name`, `_parse` | The feature sets of a POS model |
| `litsea_multiclass_metrics_scores`, `_classes`, `_free` | The metrics of a training; those of `litsea_train_adaboost` are a plain struct |
| `litsea_cancel_token_new`, `_cancel`, `_reset`, `_is_cancelled`, `_free` | Cancellation |

## Linking the static library

Where the shared and the static library are in one directory, a linker takes the shared one for `litsea.pc`. On Linux and macOS, `litsea-static.pc` names `liblitsea.a` by its path, with the system libraries it needs:

```sh
cc -o segment litsea-c/examples/segment.c $(pkg-config --cflags --libs litsea-static)
./segment japanese models/japanese.model "これはテストです。"
```

The archives of a release hold `litsea-static.pc`. After a build from the sources, `scripts/write_litsea_static_pc.sh dist` writes it beside `litsea.pc`.

## Development

```sh
make setup-litsea-c-tools    # cbindgen and cargo-c, at the versions the Makefile pins
make header-litsea-c         # make include/litsea.h again after a change of the functions
make check-header-litsea-c   # check that it is up to date
make test-litsea-c           # cargo test, then the C tests (needs CMake 3.22 or later)
make lint-litsea-c           # clippy
```

The C tests run against the library as cargo-c installs it, once with the shared library and once with the static one, and on Linux a second time with AddressSanitizer and UndefinedBehaviorSanitizer. A function that is added goes into `abi/symbols.txt` too; the tests compare that list with the sources, the header and, on Linux, the symbols of the shared library.
