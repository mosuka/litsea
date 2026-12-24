# litsea-php

PHP binding for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English, Thai, Classical Chinese, Vietnamese, Cantonese, Lao, and French.

[日本語のREADME](README_ja.md)

## Installation

A PHP extension is a shared object built against a specific PHP ABI, so a prebuilt binary fits only one PHP version, thread-safety mode and platform: [PIE](https://github.com/php/pie) downloads a matching one from the GitHub release when there is one, and otherwise compiles the extension for your PHP. You can also build it by hand. Requires PHP 8.3 or later.

### With PIE (recommended)

The package is published on Packagist as `mosuka/litsea` and installed with PIE, the PHP extension installer. Composer itself does not install `php-ext` packages, so `composer require mosuka/litsea` is not the way in.

```sh
pie install mosuka/litsea
```

PIE 1.4 or later downloads a prebuilt `litsea.so` from the GitHub release when one exists for your PHP (8.3 to 8.5, NTS or ZTS) and platform (Linux x86_64 or arm64 with glibc 2.35 or newer, macOS on Apple silicon), installs it into the extension directory and enables it. Nothing is compiled and no Rust toolchain is needed; PIE itself needs `unzip`. Pass `--with-php-config=/path/to/php-config` to target another PHP.

For every other combination (Alpine and other musl systems, glibc older than 2.35, Intel Macs, PIE before 1.4) the same command falls back to building from source, which needs a Rust toolchain (<https://rustup.rs/>), libclang (`libclang-dev` on Debian/Ubuntu; the Xcode command line tools or `brew install llvm` on macOS) and PIE's usual build tools (`autoconf`, `libtool`, `make`). Windows is not supported.

If a source build stops with `Unable to generate bindings for PHP` after errors in clang's `xmmintrin.h` or `emmintrin.h`, several LLVM versions are installed, and bindgen took libclang from one of them and clang's headers from another. Set `LIBCLANG_PATH` and `CLANG_PATH` to one version (on Debian and Ubuntu, for example `/usr/lib/llvm-21/lib` and `/usr/lib/llvm-21/bin/clang`) and build again.

### Manual build

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo build --release -p litsea-php
```

Then load the library. Either add it to `php.ini`:

```ini
extension=/path/to/litsea/target/release/liblitsea_php.so
```

or pass it per invocation:

```sh
php -d extension=/path/to/liblitsea_php.so your-script.php
```

Either way the extension registers as `litsea`: `php -m` lists `litsea`, and `extension_loaded('litsea')` is the check to use.

### Stubs for static analysis

[`stubs/litsea.stubs.php`](stubs/litsea.stubs.php) declares every class and function of the extension for IDEs, PHPStan and Psalm. It is generated from the compiled extension and the test suite fails when it is out of date, so it cannot drift from the Rust source. Point your analyser at a copy of the file, and never include it at runtime — the extension already declares the classes.

```neon
# phpstan.neon
parameters:
    stubFiles:
        - path/to/litsea/litsea-php/stubs/litsea.stubs.php
```

```xml
<!-- psalm.xml -->
<stubs>
    <file name="path/to/litsea/litsea-php/stubs/litsea.stubs.php"/>
</stubs>
```

## Models are not bundled

Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and point the segmenter at it:

| Model | Purpose | Size |
|-------|---------|------|
| `japanese.model`, `chinese.model`, `korean.model`, `english.model`, `thai.model`, `classical_chinese.model`, `vietnamese.model`, `cantonese.model`, `lao.model`, `french.model` | Segmentation | 86 KB – 3.7 MB |
| `japanese_pos.model`, `chinese_pos.model`, `korean_pos.model`, `english_pos.model`, `thai_pos.model`, `classical_chinese_pos.model`, `vietnamese_pos.model`, `cantonese_pos.model`, `lao_pos.model`, `french_pos.model` | Segmentation + POS | 2.4 – 16 MB |

You never have to say which kind you have: the model file identifies itself, and `hasPos()` reports what the loaded model can do.

## Usage

### Segmentation

```php
use Litsea\Segmenter;

$seg = Segmenter::open('japanese', 'models/japanese.model');

$seg->segment('これはテストです。');
// ['これ', 'は', 'テスト', 'です', '。']

$seg->segmentBatch(['これはテストです。', '東京都から神奈川県へ引っ越した']);
```

The language name and its code are interchangeable (`'ja'`, `'japanese'`): the ISO 639-1 code (`'vi'` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`'lzh'`) and Cantonese (`'yue'`).

For space-delimited languages the whitespace comes back as its own token, so the tokens always reconstruct the input:

```php
Segmenter::open('ko', 'models/korean.model')->segment('안녕하세요 반갑습니다');
// ['안녕하세요', ' ', '반갑습니다']
```

### POS tagging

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

`start` and `end` are byte offsets. PHP strings are byte strings, so they work directly with `substr()`:

```php
substr($text, $token->start, $token->end - $token->start);   // === $token->surface
```

Calling `segmentWithPos()` on a segmentation-only model throws `Litsea\PosUnavailableException`.

### User dictionary

Words passed as `$user_words` are emitted as single tokens where they occur, without retraining; every constructor accepts it as an optional trailing argument (named arguments work too).

```php
$seg = Segmenter::open('japanese', 'models/japanese.model', ['雪だるま', '新幹線']);

$seg->segment('雪だるまを作る');
// ['雪だるま', 'を', '作る']   (without the dictionary: ['雪', 'だる', 'ま', 'を', '作る'])
```

In English, Vietnamese, Korean and French an occurrence must start and end at the edge of a run of letters, digits and combining marks; in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in. `$user_words_gate` (`0.0`-`1.0`) applies a word only where the model's margin against it is small enough: `0.0` only where the model already agrees with it.

With a POS model, `$user_word_tags` (an array of words and UPOS tags) registers further words whose tokens `segmentWithPos()` gives the registered tag, ahead of the model's own tagging:

```php
$tagged = Segmenter::open('japanese', 'models/japanese_pos.model', user_word_tags: ['チャットGPT' => 'PROPN']);

array_map(fn ($t) => "{$t->surface}/{$t->pos}", $tagged->segmentWithPos('チャットGPTに聞く'));
// ['チャットGPT/PROPN', 'に/ADP', '聞く/VERB']   (in $user_words instead: 'チャットGPT/NOUN')
```

### Other model sources

```php
Segmenter::fromBytes('korean', file_get_contents('korean.model'));
Segmenter::fromUri('chinese', 'https://example.com/chinese.model');
```

### Training

```php
use Litsea\Extractor;
use Litsea\Trainer;

(new Extractor('japanese'))->extract('corpus.txt', 'features.txt');

$metrics = (new Trainer(0.01, 10000, 'features.txt'))->train('japanese.model');
printf("accuracy: %.2f%%\n", $metrics->accuracy);
```

Two-stage (segmentation + POS) training:

```php
use Litsea\Extractor;
use Litsea\TwoStageTrainer;

(new Extractor('japanese'))->extractTwoStage('corpus_pos.txt', 'features', 'fast');

$metrics = (new TwoStageTrainer(10, 'features'))->train('japanese_pos.model');
printf("%.2f%% / %.2f%%\n", $metrics->stage1Accuracy, $metrics->stage2Accuracy);
```

A `TwoStageTrainer` can only be used once — training collapses stage 1 into an AdaBoost model, which consumes it. `isAvailable()` reports whether it can still run, and a second `train()` throws.

**Train from the CLI SAPI.** Training blocks the process for as long as it runs, which is not something a web request should do.

## Cancellation is pre-call only in PHP

The Python binding releases the GIL and the Node.js binding moves training to a worker thread, so both can cancel a run that is already going. PHP can do neither: a request is single-threaded, and `pcntl` signal handlers cannot interrupt a blocking native call.

A `Litsea\CancelToken` therefore only takes effect when it is cancelled **before** `train()` is called:

```php
use Litsea\CancelToken;
use Litsea\Trainer;

$cancel = new CancelToken();
$cancel->cancel();

// Stops at the first check point and still writes the partial model.
$metrics = (new Trainer(0.01, 100000, 'features.txt'))->train('japanese.model', $cancel);
```

Cancelling is **not** an error: training stops at its next check point, still writes the partially trained model, and returns its metrics.

## Errors

Every exception derives from `Litsea\LitseaException`, so one `catch` handles them all.

| Exception | Thrown when |
|-----------|-------------|
| `Litsea\InvalidArgumentException` | Unknown language name, unknown feature set, reused trainer, `$user_words_gate` outside `0.0`-`1.0`, a `$user_word_tags` value that is not a UPOS tag |
| `Litsea\ModelException` | Download failed, or the file is a legacy joint POS model |
| `Litsea\IoException` | A file could not be read or written |
| `Litsea\ParseException` | The model or training data is malformed |
| `Litsea\UnsupportedException` | The scheme or operation is unavailable in this build |
| `Litsea\PosUnavailableException` | POS tagging requested from a segmentation-only model |

## Naming

ext-php-rs renames methods and properties to camelCase, so the PHP API reads as `segmentWithPos()`, `hasPos()`, and `$metrics->numInstances`.

## Development

```sh
make test-litsea-php      # cargo test + build the extension + PHPUnit
make test-litsea-php-pie  # the phpize / configure / make path that PIE runs
make stubs-litsea-php     # regenerate stubs/litsea.stubs.php after changing the API
make build-litsea-php     # release build
```

`composer.json` lives at the repository root, not in this directory: Packagist reads it from there, and its `php-ext.build-path` points PIE back at `litsea-php/`, where `config.m4` and `Makefile.frag` run `cargo build`.

## License

MIT. See [LICENSE](../LICENSE).
