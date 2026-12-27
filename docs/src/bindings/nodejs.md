# Node.js

`litsea-nodejs` exposes Litsea to Node.js 20+ through [napi-rs](https://napi.rs). It is published to npm as `litsea`, with prebuilt native binaries for Linux, macOS, and Windows on x64 and arm64.

For browsers, use [`litsea-wasm`](../bindings.md) instead.

## Installation

```sh
npm install litsea
```

## Getting a model

The package contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model file identifies its own kind, so `hasPos` reports what the loaded model can do and no flag is needed.

## Segmentation

```js
import { Segmenter } from 'litsea'

const seg = Segmenter.open('japanese', 'models/japanese.model')

seg.segment('これはテストです。')
// [ 'これ', 'は', 'テスト', 'です', '。' ]
```

The language name and its code are interchangeable (`'ja'`, `'japanese'`): the ISO 639-1 code (`'vi'` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`'lzh'`) and Cantonese (`'yue'`).

For space-delimited languages the whitespace is returned as its own token, so the tokens always reconstruct the input:

```js
Segmenter.open('ko', 'models/korean.model').segment('안녕하세요 반갑습니다')
// [ '안녕하세요', ' ', '반갑습니다' ]
```

## POS tagging

```js
const seg = Segmenter.open('japanese', 'models/japanese_pos.model')

seg.segmentWithPos('これはテストです。')
// [ { surface: 'これ', start: 0, end: 6, pos: 'PRON' },
//   { surface: 'は', start: 6, end: 9, pos: 'ADP' },
//   { surface: 'テスト', start: 9, end: 18, pos: 'NOUN' },
//   { surface: 'です', start: 18, end: 24, pos: 'AUX' },
//   { surface: '。', start: 24, end: 27, pos: 'PUNCT' } ]
```

`start` and `end` are **byte** offsets. JavaScript string indices are UTF-16 code units, so slice with a `Buffer`:

```js
Buffer.from(text).subarray(token.start, token.end).toString()   // === token.surface
```

`pos` is `undefined` on tokens from `segmentTokens`, which does no tagging.

## User dictionary

Every constructor takes three optional trailing arguments ([#263](https://github.com/mosuka/litsea/issues/263), [#264](https://github.com/mosuka/litsea/issues/264)): `userWords`, an array of words to emit as single tokens where they occur; `userWordsGate`, a flip ratio in `0`–`1` that applies a word only where the model's margin against it is small enough; and `userWordTags`, an object mapping further words to the UPOS tag that `segmentWithPos` gives them.

```js
const seg = Segmenter.open('japanese', 'models/japanese.model', ['雪だるま', '新幹線'])

seg.segment('雪だるまを作る')
// [ '雪だるま', 'を', '作る' ]   (without the dictionary: [ '雪', 'だる', 'ま', 'を', '作る' ])
```

With a POS model, `userWordTags` fixes the tag of a word the tagger gets wrong:

```js
const tagged = Segmenter.open('japanese', 'models/japanese_pos.model', undefined, undefined, { チャットGPT: 'PROPN' })

tagged.segmentWithPos('チャットGPTに聞く').map((t) => `${t.surface}/${t.pos}`)
// [ 'チャットGPT/PROPN', 'に/ADP', '聞く/VERB' ]   (in userWords instead: 'チャットGPT/NOUN')
```

A registered word gets a boundary at each edge and none inside, overlapping occurrences are resolved leftmost-longest, and an untagged word of one character is ignored. With a POS model a word in `userWords` is tagged like any other word (`雪だるま/NOUN` with `japanese_pos.model`), while a token that is a word in `userWordTags` gets its tag, ahead of the model's lexicon and its tagger; `segment` ignores the tags. A word of one character in `userWordTags` changes no boundary and retags only the tokens that are exactly that character (issue #276). In some languages, such as English and Korean, an occurrence must start and end at the edge of a run of letters, digits and combining marks (issue #357; see [How Languages Differ](../language-support/overview.md#how-languages-differ)); in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in; a `userWordsGate` of `0` applies a word only where the model already agrees with it. A gate outside `0`–`1`, or a tag that is not one of the 17 UPOS tags (upper case), throws with the `invalid_argument` code — synchronously, also from `fromUri`. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## API

| Call | Returns |
|------|---------|
| `Segmenter.open(language, path, userWords?, userWordsGate?, userWordTags?)` | A segmenter (synchronous) |
| `Segmenter.fromBytes(language, buffer, userWords?, userWordsGate?, userWordTags?)` | A segmenter (synchronous) |
| `Segmenter.fromUri(language, uri, userWords?, userWordsGate?, userWordTags?)` | `Promise<Segmenter>` — downloads off the event loop |
| `segment(text)` | `string[]` |
| `segmentBatch(texts)` | `string[][]` |
| `segmentTokens(text)` | `Token[]` with byte offsets |
| `segmentWithPos(text)` | `Token[]` with tags and offsets |
| `segmentWithPosBatch(texts)` | `Token[][]` |
| `language`, `hasPos` (getters) | The language name the segmenter was built for; whether the model supports POS tagging |
| `trainSegmentation(language, corpus, model, options?, cancel?)` | `Promise<MulticlassMetrics>` |
| `trainPos(language, corpus, model, options?, cancel?)` | `Promise<TwoStageMetrics>` |
| `trainAdaBoost(language, corpus, model, options?, cancel?)` | `Promise<BinaryMetrics>` |
| `new CancelToken()`: `cancel()`, `reset()`, `cancelled` (getter) | A flag to pass to a training as `cancel` |
| `supportedLanguages()` | `string[]`, the canonical language names |
| `version()` | `string`, the `litsea` version |

Type definitions are generated by napi-rs and shipped as `index.d.ts`; the metric objects are declared there as `BinaryMetrics`, `MulticlassMetrics`, and `TwoStageMetrics`, so TypeScript code can name them with `import type { BinaryMetrics } from 'litsea'`.

## Training

`trainSegmentation` reads a corpus, writes a finished model, and resolves with how well it fits the corpus:

```js
import { trainSegmentation } from 'litsea'

const metrics = await trainSegmentation('japanese', 'corpus.txt', 'japanese.model')
console.log(`accuracy: ${metrics.accuracy.toFixed(2)}%`)
```

There are three trainings:

| Function | Trains | Options and their defaults |
|----------|--------|----------------------------|
| `trainSegmentation` | A segmentation model, as the bundled ones | `epochs` (10), `tagFree` (`false`), `prune` (every feature is kept) |
| `trainPos` | A model that segments and tags. Every word of the corpora needs a UPOS tag | `epochs` (10), `featureSet` (`'fast'`; or `'balanced'`, `'full'`), `dominance` (0.99) |
| `trainAdaBoost` | A segmentation model of a few kilobytes, by boosting | `iterations` (100), `threshold` (0.01), `tagFree` (`false`), `baseModel` for the path or URL of a model to go on from |

The corpus is a path or an array of them. All three read from each corpus whether spaces or tabs separate its words; the option `format` (`'space'` or `'tsv'`) says it instead.

The options are those of [`litsea train`](../litsea-cli/train.md), and the same corpora and options give the same model. [Training Models](../training-guide/training-models.md) says how to choose them.

## Asynchronous by design

Downloading a model and training return promises and run on libuv's threadpool, so the event loop keeps turning. That is what makes cancellation useful:

```js
import { CancelToken, trainSegmentation } from 'litsea'

const cancel = new CancelToken()
setTimeout(() => cancel.cancel(), 60_000)

const metrics = await trainSegmentation('japanese', 'corpus.txt', 'japanese.model', { epochs: 20 }, cancel)
```

Cancelling is **not** an error: training stops at its next check point, still writes the partially trained model, and resolves with its metrics; `cancel.cancelled` tells that it was cut short. Only a training that is cancelled before it has learned anything has no model to write, and rejects with the code `runtime`. The binding never installs a signal handler.

A name that is not known (of a language, a corpus format, or a feature set) throws at once; whatever else is wrong rejects the promise. With `await`, both are caught the same way.

Segmentation itself is synchronous: it is fast enough that a promise would cost more than the work.

## Errors

Every error carries a `code`, matching the error kinds the other bindings expose. Rejected promises carry the same codes as thrown errors.

| `err.code` | Raised when |
|-----------|-------------|
| `invalid_argument` | Unknown language name, unknown feature set or corpus format, a corpus without the tags `trainPos` needs, an option out of its range, `userWordsGate` outside `0`–`1`, a `userWordTags` value that is not a UPOS tag, unknown model URI scheme |
| `model` | Download failed, or the file is a legacy joint POS model (no longer supported; retrain with `litsea train --pos`) |
| `io` | A file could not be read or written |
| `parse` | The model or the corpus is malformed |
| `unsupported` | The scheme or operation is unavailable in this build |
| `pos_unavailable` | POS tagging requested from a segmentation-only model |
| `runtime` | Any other failure |

Because `napi::Status` is a closed enum, the code reaches JavaScript two ways: synchronous calls use napi's string-status error, and asynchronous ones rebuild the JavaScript `Error` object in `Task::reject` so the property survives the rejection.

## Development

```sh
make test-litsea-nodejs    # cargo test + napi build + node --test
make lint-litsea-nodejs    # clippy
make build-litsea-nodejs   # release build
```

`index.js` and `index.d.ts` are generated by `napi build` and committed; CI rebuilds them and fails if the committed copies are stale. Their content comes from the templates of `@napi-rs/cli`, so `package.json` pins the CLI to an exact version: with a floating range, an upstream CLI release alone would make the committed copies stale, as 3.9.1 and 3.10.0 did in September 2026. Bumping the CLI therefore means regenerating both files in the same PR. The parity tests build the `litsea` CLI and compare the binding's output against it.
