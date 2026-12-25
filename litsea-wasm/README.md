# litsea-wasm

WebAssembly binding for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English and others ([supported languages](https://mosuka.github.io/litsea/en/language-support/overview.html)). Runs in browsers, Deno, and bundlers.

[日本語のREADME](README_ja.md)

For Node.js, use [`litsea`](../litsea-nodejs/README.md) instead — the native binding is faster and can also train models.

## Installation

```sh
npm install litsea-wasm
```

The module is 178 KB (82 KB gzipped); models are downloaded separately.

## Usage

```js
import init, { Segmenter } from 'litsea-wasm'

await init()

// The page fetches the model and passes the bytes.
const bytes = new Uint8Array(await (await fetch('/models/japanese.model')).arrayBuffer())
const seg = Segmenter.fromBytes('japanese', bytes)

seg.segment('これはテストです。')
// [ 'これ', 'は', 'テスト', 'です', '。' ]

seg.free()   // WebAssembly objects are not garbage collected
```

There is **no `fromUri`**: reqwest's wasm backend cannot build with the timeouts Litsea sets, and having the page fetch the model is the better shape anyway — caching, CORS, progress, and retries stay where the application can control them.

The language name and its code are interchangeable (`'ja'`, `'japanese'`): the ISO 639-1 code (`'vi'` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`'lzh'`) and Cantonese (`'yue'`).

### POS tagging

```js
const posBytes = new Uint8Array(await (await fetch('/models/japanese_pos.model')).arrayBuffer())
const seg = Segmenter.fromBytes('japanese', posBytes)

seg.segmentWithPos('これはテストです。')
// [ Token { surface: 'これ', pos: 'PRON', start: 0, end: 6 }, ... ]
```

`start` and `end` are **byte** offsets into the UTF-8 encoding. JavaScript string indices are UTF-16 code units, so slice with `TextEncoder` / `TextDecoder`:

```js
const bytes = new TextEncoder().encode(text)
new TextDecoder().decode(bytes.subarray(token.start, token.end))   // === token.surface
```

Calling `segmentWithPos` on a segmentation-only model throws an error with `code === 'pos_unavailable'`. The model file identifies its own kind, so `hasPos` reports what was loaded.

### User dictionary

Words passed as `userWords` are emitted as single tokens where they occur, without retraining; `fromBytes` accepts them as an optional trailing argument.

```js
const seg = Segmenter.fromBytes('japanese', bytes, ['雪だるま', '新幹線'])

seg.segment('雪だるまを作る')
// [ '雪だるま', 'を', '作る' ]   (without the dictionary: [ '雪', 'だる', 'ま', 'を', '作る' ])
```

In some languages, such as English and Korean ([the list](https://mosuka.github.io/litsea/en/language-support/overview.html#how-languages-differ)), an occurrence must start and end at the edge of a run of letters, digits and combining marks; in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in. The next argument, `userWordsGate` (`0`-`1`), applies a word only where the model's margin against it is small enough: `0` only where the model already agrees with it.

With a POS model, the last argument, `userWordTags` (an object of words and UPOS tags), registers further words whose tokens `segmentWithPos` gives the registered tag, ahead of the model's own tagging:

```js
const tagged = Segmenter.fromBytes('japanese', posBytes, undefined, undefined, { チャットGPT: 'PROPN' })

tagged.segmentWithPos('チャットGPTに聞く').map((t) => `${t.surface}/${t.pos}`)
// [ 'チャットGPT/PROPN', 'に/ADP', '聞く/VERB' ]   (in userWords instead: 'チャットGPT/NOUN')
```

### Caching models

Models are 86 KB – 16 MB and cross the network once per visitor. The package ships an optional helper that keeps them in Cache Storage:

```js
import { fetchModel, clearModelCache } from 'litsea-wasm/cache.js'

const bytes = await fetchModel('/models/japanese.model')   // cached after the first visit
```

It falls back to a plain fetch when Cache Storage is unavailable (an insecure context), so callers do not need to branch.

## Memory

`Segmenter` holds the compiled model — several megabytes for a POS model — and WebAssembly objects are **not** garbage collected. Call `free()` when a segmenter is no longer needed.

## What this binding does not do

| | Why |
|---|---|
| No `fromUri` | reqwest's wasm backend cannot build with Litsea's timeouts; fetch in JS instead |
| No training | A deliberate scope decision ([#221](https://github.com/mosuka/litsea/issues/221)), not a technical limit: `litsea` has filesystem-free extract/train APIs since [#218](https://github.com/mosuka/litsea/issues/218). A browser tab would hold the corpus, its features, and the model at once, and `lindera-wasm` does not train either |
| No `CancelToken` | With no training there is nothing to cancel |

## Errors

Every error carries a `code`, matching the Node.js binding:

| `err.code` | Raised when |
|-----------|-------------|
| `invalid_argument` | Unknown language name, `userWordsGate` outside `0`-`1`, a `userWordTags` value that is not a UPOS tag (or not a string) |
| `model` | The file is a legacy joint POS model |
| `parse` | The model is malformed or not UTF-8 |
| `pos_unavailable` | POS tagging requested from a segmentation-only model |

## Development

```sh
make test-litsea-wasm    # cargo test + wasm-pack test --headless
make build-litsea-wasm   # wasm-pack build --target web
```

The browser tests compare against fixtures generated by the `litsea` CLI (`tests/generate_fixtures.sh`), so the reference implementation decides what is correct.

If `wasm-pack test` reports every test passing and then fails with `PermissionDenied`, the geckodriver on `PATH` is snap-confined; the tests themselves ran. Install a non-snap geckodriver, or run with `--chrome`.

## License

MIT. See [LICENSE](../LICENSE).
