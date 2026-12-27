# PHP

`litsea-php` exposes Litsea to PHP 8.3+ through [ext-php-rs](https://github.com/davidcole1340/ext-php-rs). It is published on Packagist as `mosuka/litsea` and installed with [PIE](https://github.com/php/pie); the extension registers as `litsea`.

## Installation

A PHP extension is a shared object built against a specific PHP ABI, so a prebuilt binary fits only one PHP version, thread-safety mode and platform: PIE downloads a matching one from the GitHub release when there is one, and otherwise compiles the extension for your PHP. You can also build it by hand.

```sh
pie install mosuka/litsea
```

PIE 1.4 or later downloads a prebuilt `litsea.so` from the GitHub release for PHP 8.3 to 8.5 (NTS or ZTS) on Linux x86_64 / arm64 (glibc 2.35 or newer) and macOS on Apple silicon, installs it into the extension directory and enables it; no Rust toolchain is involved (`--with-php-config=...` selects another PHP). Other combinations (musl such as Alpine, older glibc, Intel Macs, PIE before 1.4) fall back to a source build, which needs a Rust toolchain, libclang (with several LLVM versions installed, see [Several LLVM versions](#several-llvm-versions)) and PIE's build tools (`autoconf`, `libtool`, `make`); Windows is not supported. Composer itself ignores `php-ext` packages, so `composer require mosuka/litsea` is not an installation route.

Without PIE, build and load the library yourself:

```sh
cargo build --release -p litsea-php
php -d extension=/path/to/target/release/liblitsea_php.so your-script.php
```

Add it to `php.ini` (`extension=/path/to/liblitsea_php.so`) to load it everywhere. On macOS, cargo writes `liblitsea_php.dylib` instead; load that path. Either way `php -m` lists the extension as `litsea`.

### Several LLVM versions

A source build generates the PHP bindings with bindgen, in the build script of ext-php-rs. bindgen parses the PHP headers with libclang, the newest one it finds unless `LIBCLANG_PATH` names one, and takes the system include paths, clang's own headers among them, from a `clang` executable: `CLANG_PATH`, else the one in `llvm-config --bindir`, else the one on `PATH`. When several LLVM versions are installed, the two can come from different versions, and the build stops with errors in clang's headers, followed by `Unable to generate bindings for PHP`:

```text
/usr/lib/llvm-21/lib/clang/21/include/xmmintrin.h:245:10: error: invalid conversion between vector type '__m128' (vector of 4 'float' values) and integer type 'int' of different size
/usr/lib/llvm-21/lib/clang/21/include/emmintrin.h:253:11: error: initializing '__m128d' (vector of 2 'double' values) with an expression of incompatible type 'int'
Error: Unable to generate bindings for PHP
```

Point both at one LLVM version, then run `pie install mosuka/litsea` or `cargo build --release -p litsea-php` again in the same shell. On Debian and Ubuntu, LLVM 21 for example:

```sh
export LIBCLANG_PATH=/usr/lib/llvm-21/lib
export CLANG_PATH=/usr/lib/llvm-21/bin/clang
```

## Stubs for static analysis

`litsea-php/stubs/litsea.stubs.php` declares every class and function for IDEs, PHPStan (`stubFiles`) and Psalm (`stubs`). It is generated from the compiled extension and checked by the test suite, so it cannot drift from the Rust source. Point the analyser at a copy of the file; never include it at runtime, where the extension already declares the classes.

## Getting a model

The extension contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model identifies its own kind, so `hasPos()` reports what was loaded and no flag is needed.

## Segmentation

```php
use Litsea\Segmenter;

$seg = Segmenter::open('japanese', 'models/japanese.model');

$seg->segment('これはテストです。');
// ['これ', 'は', 'テスト', 'です', '。']
```

The language name and its code are interchangeable (`'ja'`, `'japanese'`): the ISO 639-1 code (`'vi'` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`'lzh'`) and Cantonese (`'yue'`).

For space-delimited languages the whitespace is returned as its own token, so the tokens always reconstruct the input:

```php
Segmenter::open('ko', 'models/korean.model')->segment('안녕하세요 반갑습니다');
// ['안녕하세요', ' ', '반갑습니다']
```

## POS tagging

```php
$seg = Segmenter::open('japanese', 'models/japanese_pos.model');

foreach ($seg->segmentWithPos('これはテストです。') as $token) {
    printf("%s\t%s\t[%d:%d]\n", $token->surface, $token->pos, $token->start, $token->end);
}
// これ    PRON    [0:6]
// は      ADP     [6:9]
// テスト  NOUN    [9:18]
// です    AUX     [18:24]
// 。      PUNCT   [24:27]
```

`start` and `end` are byte offsets, and PHP strings are byte strings, so `substr($text, $token->start, $token->end - $token->start)` returns the surface directly — no encoding-aware slicing needed, unlike JavaScript.

## User dictionary

Every constructor takes three optional trailing arguments ([#263](https://github.com/mosuka/litsea/issues/263), [#264](https://github.com/mosuka/litsea/issues/264)): `$user_words`, an array of words to emit as single tokens where they occur; `$user_words_gate`, a flip ratio in `0.0`–`1.0` that applies a word only where the model's margin against it is small enough; and `$user_word_tags`, an array mapping further words to the UPOS tag that `segmentWithPos()` gives them. All three default to `null` and work as named arguments too.

```php
$seg = Segmenter::open('japanese', 'models/japanese.model', ['雪だるま', '新幹線']);

$seg->segment('雪だるまを作る');
// ['雪だるま', 'を', '作る']   (without the dictionary: ['雪', 'だる', 'ま', 'を', '作る'])

Segmenter::open('japanese', 'models/japanese.model', user_words: ['雪だるま'], user_words_gate: 0.5);
```

With a POS model, `$user_word_tags` fixes the tag of a word the tagger gets wrong:

```php
$tagged = Segmenter::open('japanese', 'models/japanese_pos.model', user_word_tags: ['チャットGPT' => 'PROPN']);

array_map(fn ($t) => "{$t->surface}/{$t->pos}", $tagged->segmentWithPos('チャットGPTに聞く'));
// ['チャットGPT/PROPN', 'に/ADP', '聞く/VERB']   (in $user_words instead: 'チャットGPT/NOUN')
```

A registered word gets a boundary at each edge and none inside, overlapping occurrences are resolved leftmost-longest, and an untagged word of one character is ignored. With a POS model a word in `$user_words` is tagged like any other word (`雪だるま/NOUN` with `japanese_pos.model`), while a token that is a word in `$user_word_tags` gets its tag, ahead of the model's lexicon and its tagger; `segment()` ignores the tags. A word of one character in `$user_word_tags` changes no boundary and retags only the tokens that are exactly that character (issue #276). In some languages, such as English and Korean, an occurrence must start and end at the edge of a run of letters, digits and combining marks (issue #357; see [How Languages Differ](../language-support/overview.md#how-languages-differ)); in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in; a gate of `0.0` applies a word only where the model already agrees with it. A gate outside `0.0`–`1.0`, or a tag that is not one of the 17 UPOS tags (upper case), throws `Litsea\InvalidArgumentException`. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## API

| Call | Returns |
|------|---------|
| `Segmenter::open($language, $path, $user_words?, $user_words_gate?, $user_word_tags?)` | A segmenter |
| `Segmenter::fromBytes($language, $data, $user_words?, $user_words_gate?, $user_word_tags?)` | A segmenter |
| `Segmenter::fromUri($language, $uri, $user_words?, $user_words_gate?, $user_word_tags?)` | A segmenter (blocking download) |
| `language()` | `string`, the canonical language name |
| `hasPos()` | `bool` |
| `segment($text)` | `string[]` |
| `segmentBatch($texts)` | `string[][]` |
| `segmentTokens($text)` | `Token[]` with byte offsets |
| `segmentWithPos($text)` | `Token[]` with tags and offsets |
| `segmentWithPosBatch($texts)` | `Token[][]` |
| `Litsea\train_segmentation($language, $corpus, $model, $epochs = 10, $tag_free = false, $prune = null, $format = null)` | `MulticlassMetrics` |
| `Litsea\train_pos($language, $corpus, $model, $epochs = 10, $feature_set = null, $dominance = 0.99, $format = null)` | `TwoStageMetrics` |
| `Litsea\train_adaboost($language, $corpus, $model, $iterations = 100, $threshold = 0.01, $tag_free = false, $base_model = null, $format = null)` | `BinaryMetrics` |
| `Litsea\version()` | `string`, the `litsea` version |
| `Litsea\supported_languages()` | `string[]` |

ext-php-rs renames methods and properties to camelCase, so the PHP surface reads as `segmentWithPos()`, `hasPos()`, and `$metrics->numInstances`.

## Training

`Litsea\train_segmentation` reads a corpus, writes a finished model, and returns how well it fits the corpus:

```php
$metrics = Litsea\train_segmentation('japanese', 'corpus.txt', 'japanese.model');
printf("accuracy: %.2f%%\n", $metrics->accuracy);
```

There are three trainings:

| Function | Trains | Options and their defaults |
|----------|--------|----------------------------|
| `train_segmentation` | A segmentation model, as the bundled ones | `epochs` (10), `tag_free` (`false`), `prune` (`null`, which keeps every feature) |
| `train_pos` | A model that segments and tags. Every word of the corpora needs a UPOS tag | `epochs` (10), `feature_set` (`null`, which is `'fast'`; or `'balanced'`, `'full'`), `dominance` (0.99) |
| `train_adaboost` | A segmentation model of a few kilobytes, by boosting | `iterations` (100), `threshold` (0.01), `tag_free` (`false`), `base_model` for the path or URL of a model to go on from |

The options are easiest to give as named arguments:

```php
Litsea\train_pos('japanese', 'corpus_pos.txt', 'japanese_pos.model', epochs: 20, feature_set: 'full');
```

The corpus is a path or an array of them. All three read from each corpus whether spaces or tabs separate its words; `format: 'space'` or `format: 'tsv'` says it instead.

The options are those of [`litsea train`](../litsea-cli/train.md), and the same corpora and options give the same model. [Training Models](../training-guide/training-models.md) says how to choose them.

### A training cannot be cancelled

This is the one place where PHP differs from the other bindings, and it is a property of the host rather than a gap here. The others have a token that stops a training that is already going. A PHP request is single-threaded, and `pcntl` signal handlers cannot interrupt a blocking native call, so no PHP code runs while a training does, and nothing could cancel it.

Run a training from the CLI SAPI rather than a web request. Ending its process stops it: a model file that is already there stays as it is until the new model is complete.

## Errors

Every exception derives from `Litsea\LitseaException`, so one `catch` handles them all — the same hierarchy the Python binding exposes. A failure that fits none of the classes below is thrown as `Litsea\LitseaException` itself.

| Exception | Thrown when |
|-----------|-------------|
| `Litsea\InvalidArgumentException` | Unknown language name, unknown feature set or corpus format, a corpus without the tags `train_pos` needs, an option out of its range, `$user_words_gate` outside `0.0`–`1.0`, a `$user_word_tags` value that is not a UPOS tag, an unknown URI scheme |
| `Litsea\ModelException` | Download failed, or the file is a legacy joint POS model |
| `Litsea\IoException` | A file could not be read or written |
| `Litsea\ParseException` | The model or the corpus is malformed |
| `Litsea\UnsupportedException` | The scheme or operation is unavailable in this build |
| `Litsea\PosUnavailableException` | POS tagging requested from a segmentation-only model |

## Development

```sh
make test-litsea-php      # cargo test + build the extension + PHPUnit
make test-litsea-php-pie  # the phpize / configure / make path that PIE runs
make stubs-litsea-php     # regenerate litsea-php/stubs/litsea.stubs.php
make lint-litsea-php      # clippy
make build-litsea-php     # release build
```

The parity tests build the `litsea` CLI and compare the binding's output against it.

`composer.json` lives at the repository root because Packagist only reads a root manifest; its `php-ext.build-path` points PIE back at `litsea-php/`, where `config.m4` and `Makefile.frag` turn PIE's `phpize` / `configure` / `make` sequence into `cargo build --release -p litsea-php`.
