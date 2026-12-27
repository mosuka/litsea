# Language Bindings

Litsea is a Rust library, but it is also usable from other languages. The bindings live in this repository, and are versioned and released together with `litsea` itself. All are members of the Cargo workspace but `litsea-go` and `litsea-dotnet`, a Go module and a .NET package over `litsea-c`, and `litsea-android`, the Android build of `litsea-java`.

## Crates

| Crate | Target runtime | FFI stack | Status |
|-------|----------------|-----------|--------|
| [`litsea-binding-core`](bindings/binding-core.md) | (shared, no FFI) | — | Available |
| [`litsea-python`](bindings/python.md) | Python 3.10+ | PyO3 + maturin | Available |
| [`litsea-nodejs`](bindings/nodejs.md) | Node.js 20+ | napi-rs | Available |
| [`litsea-php`](bindings/php.md) | PHP 8.3+ | ext-php-rs | Available |
| [`litsea-ruby`](bindings/ruby.md) | Ruby 3.1+ | magnus + rb-sys | Available |
| [`litsea-wasm`](bindings/wasm.md) | Browser / Deno | wasm-bindgen | Available |
| [`litsea-c`](bindings/c.md) | C / C++ | cbindgen + cargo-c | Available |
| [`litsea-go`](bindings/go.md) | Go 1.26+ | cgo, over `litsea-c` | Available |
| [`litsea-dotnet`](bindings/dotnet.md) | .NET 10+ | P/Invoke (`LibraryImport`), over `litsea-c` | Available |
| [`litsea-java`](bindings/java.md) | Java 21+ | JNI (`jni` crate) | Available |
| [`litsea-android`](bindings/android.md) | Android 8.0+ (API level 26) | JNI, from the sources of `litsea-java` | Available |

## Capabilities

Every binding segments, tags and takes a user dictionary, but not every host allows the rest:

| Crate | Model input | Training | Stopping a training run in progress |
|-------|-------------|----------|-------------------------------------|
| `litsea-python` | Bytes, path, `file://`, `http(s)://` | Yes | Yes: the GIL is released |
| `litsea-nodejs` | Bytes, path, `file://`, `http(s)://` | Yes, returning a Promise | Yes: training runs on the libuv threadpool |
| `litsea-php` | Bytes, path, `file://`, `http(s)://` | Yes, blocking | No: no PHP code runs while it trains |
| `litsea-ruby` | Bytes, path, `file://`, `http(s)://` | Yes | Yes: the GVL is released |
| `litsea-wasm` | Bytes only | No | — |
| `litsea-c` | Bytes, path, `file://`, `http(s)://` | Yes, on the calling thread | Yes: from another thread |
| `litsea-go` | Bytes, path, `file://`, `http(s)://` | Yes, blocking the goroutine | Yes: when its `context.Context` is done |
| `litsea-dotnet` | Bytes, path, `file://`, `http(s)://` | Yes, blocking the thread | Yes: when its `CancellationToken` is cancelled |
| `litsea-java` | Bytes, path, `file://`, `http(s)://` | Yes, blocking the thread | Yes: from another thread, with a `CancelToken` |
| `litsea-android` | Bytes, path, `file://` | Yes, blocking the thread | Yes: from another thread, with a `CancelToken` |

## Design principles

These apply to every binding.

### Models are never embedded

A binding package ships code only. The caller supplies a model as raw bytes, a filesystem path, a `file://` path, or an `http(s)://` URL; `litsea-wasm` takes raw bytes only, and the page fetches the model; `litsea-android` takes no URL, and the app fetches the model. The bundled models range from 86 KB to 16 MB each, so embedding every language would push a wheel or npm package past 70 MB; keeping models external also means a model can be updated without republishing the binding.

See [Pre-trained Models](pre-trained-models.md) for where to get a model.

### The model kind is detected, not declared

The CLI needs `--pos` to know whether it is loading a segmentation model or a two-stage POS model. Bindings do not: they read the model bytes once and dispatch on the detected kind, so `has_pos` is a property of the loaded model rather than something the caller has to get right.

### Cancellation is explicit

Training can run for a long time, and the trainings of `litsea` stop early when their `running` flag is cleared. The CLI drives that flag from a Ctrl-C handler, but a library must not install one: signal handling is process-global and the host language usually owns it already. The bindings that train therefore expose a cancellation token that the caller triggers (in Go, a `context.Context`, and in .NET, a `CancellationToken`); `litsea-wasm` has no training and so no token, and `litsea-php` has none either, since no PHP code could cancel it while a training runs.

Cancelling is not an error: the model is written as far as it was trained. Only a training that has learned nothing yet has no model to write, and fails. A POS model has a part that finds the words and a part that tags them, and both must have learned something.

### Training is one call

A binding trains as [`litsea train`](litsea-cli/train.md) does: one call reads the corpora, trains, and writes a finished model. There is a function for each kind of model — a segmentation model, a model that also tags, and a segmentation model by boosting — with the options of the command, and it gives the same model as the command, byte for byte.

### Shared logic lives in one crate

Everything that is not FFI-specific — language-name parsing, model loading and kind detection, token offsets, training, error categories — lives in [`litsea-binding-core`](bindings/binding-core.md). Each binding only maps that surface onto its host language's types and exception model.
