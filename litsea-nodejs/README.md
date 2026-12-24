# litsea-nodejs

Node.js binding for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English, Thai, Classical Chinese, Vietnamese, Cantonese, Lao, and French.

[日本語のREADME](README_ja.md)

## Installation

```sh
npm install litsea
```

Prebuilt native binaries are published for Linux, macOS, and Windows on x64 and arm64. Node.js 20 or later.

## Models are not bundled

The package ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and point the segmenter at it:

| Model | Purpose | Size |
|-------|---------|------|
| `japanese.model`, `chinese.model`, `korean.model`, `english.model`, `thai.model`, `classical_chinese.model`, `vietnamese.model`, `cantonese.model`, `lao.model`, `french.model` | Segmentation | 86 KB – 3.7 MB |
| `japanese_pos.model`, `chinese_pos.model`, `korean_pos.model`, `english_pos.model`, `thai_pos.model`, `classical_chinese_pos.model`, `vietnamese_pos.model`, `cantonese_pos.model`, `lao_pos.model`, `french_pos.model` | Segmentation + POS | 2.4 – 16 MB |

You never have to say which kind you have: the model file identifies itself, and `hasPos` reports what the loaded model can do.

## Usage

### Segmentation

```js
import { Segmenter } from 'litsea'

const seg = Segmenter.open('japanese', 'models/japanese.model')

seg.segment('これはテストです。')
// [ 'これ', 'は', 'テスト', 'です', '。' ]

seg.segmentBatch(['これはテストです。', '東京都から神奈川県へ引っ越した'])
// [ [ 'これ', 'は', 'テスト', 'です', '。' ],
//   [ '東京', '都', 'から', '神奈川', '県', 'へ', '引っ越し', 'た' ] ]
```

Both the language name and its code work: `Segmenter.open('ja', …)`. The code is the ISO 639-1 code (`'vi'` for Vietnamese), or the ISO 639-3 code for Classical Chinese (`'lzh'`) and Cantonese (`'yue'`).

For space-delimited languages the whitespace comes back as its own token, so the tokens always reconstruct the input:

```js
Segmenter.open('ko', 'models/korean.model').segment('안녕하세요 반갑습니다')
// [ '안녕하세요', ' ', '반갑습니다' ]
```

### POS tagging

```js
const seg = Segmenter.open('japanese', 'models/japanese_pos.model')

seg.segmentWithPos('これはテストです。')
// [ { surface: 'これ', start: 0, end: 6, pos: 'PRON' },
//   { surface: 'は', start: 6, end: 9, pos: 'ADP' },
//   { surface: 'テスト', start: 9, end: 18, pos: 'NOUN' },
//   { surface: 'です', start: 18, end: 24, pos: 'AUX' },
//   { surface: '。', start: 24, end: 27, pos: 'PUNCT' } ]
```

`start` and `end` are **byte** offsets, so use a `Buffer` to slice with them — JavaScript string indices are UTF-16 code units:

```js
Buffer.from(text).subarray(token.start, token.end).toString()   // === token.surface
```

Calling `segmentWithPos` on a segmentation-only model throws an error with `code === 'pos_unavailable'`.

### User dictionary

Words passed as `userWords` are emitted as single tokens where they occur, without retraining; every constructor accepts it as an optional trailing argument.

```js
const seg = Segmenter.open('japanese', 'models/japanese.model', ['雪だるま', '新幹線'])

seg.segment('雪だるまを作る')
// [ '雪だるま', 'を', '作る' ]   (without the dictionary: [ '雪', 'だる', 'ま', 'を', '作る' ])
```

In English, Vietnamese, Korean and French an occurrence must start and end at the edge of a run of letters, digits and combining marks; in the other languages matching is context-free, so a short fragment registered as a word breaks every other word it occurs in. The next argument, `userWordsGate` (`0`-`1`), applies a word only where the model's margin against it is small enough: `0` only where the model already agrees with it.

With a POS model, the last argument, `userWordTags` (an object of words and UPOS tags), registers further words whose tokens `segmentWithPos` gives the registered tag, ahead of the model's own tagging:

```js
const tagged = Segmenter.open('japanese', 'models/japanese_pos.model', undefined, undefined, { チャットGPT: 'PROPN' })

tagged.segmentWithPos('チャットGPTに聞く').map((t) => `${t.surface}/${t.pos}`)
// [ 'チャットGPT/PROPN', 'に/ADP', '聞く/VERB' ]   (in userWords instead: 'チャットGPT/NOUN')
```

### Other model sources

```js
Segmenter.fromBytes('korean', readFileSync('korean.model'))
await Segmenter.fromUri('chinese', 'https://example.com/chinese.model')   // downloads off the event loop
```

### Training

Extraction and training return promises and run on a worker thread, so the event loop keeps turning:

```js
import { Extractor, Trainer } from 'litsea'

await new Extractor('japanese').extract('corpus.txt', 'features.txt')

const metrics = await new Trainer(0.01, 10_000, 'features.txt').train('japanese.model')
console.log(`accuracy: ${metrics.accuracy.toFixed(2)}%`)
```

Two-stage (segmentation + POS) training:

```js
import { Extractor, TwoStageTrainer } from 'litsea'

await new Extractor('japanese').extractTwoStage('corpus_pos.txt', 'features', 'fast')

const metrics = await new TwoStageTrainer(10, 'features').train('japanese_pos.model')
console.log(metrics.stage1.accuracy, metrics.stage2.accuracy)
```

A `TwoStageTrainer` can only be used once — training collapses stage 1 into an AdaBoost model, which consumes it. `available` reports whether it can still run, and a second `train()` rejects with `code === 'invalid_argument'`.

### Cancelling a training run

Because training is off the event loop, JavaScript can stop it while it runs:

```js
import { CancelToken, Trainer } from 'litsea'

const cancel = new CancelToken()
setTimeout(() => cancel.cancel(), 60_000)

const metrics = await new Trainer(0.01, 100_000, 'features.txt').train('japanese.model', cancel)
```

Cancelling is **not** an error: training stops at its next check point, still writes the partially trained model, and resolves with its metrics. The binding never installs a signal handler.

## Errors

Every error carries a `code`:

| `err.code` | Raised when |
|-----------|-------------|
| `invalid_argument` | Unknown language name, unknown feature set, reused trainer, `userWordsGate` outside `0`-`1`, a `userWordTags` value that is not a UPOS tag |
| `model` | Download failed, or the file is a legacy joint POS model |
| `io` | A file could not be read or written |
| `parse` | The model or training data is malformed |
| `unsupported` | The scheme or operation is unavailable in this build |
| `pos_unavailable` | POS tagging requested from a segmentation-only model |

Rejected promises carry the same codes as thrown errors.

## TypeScript

Type definitions are generated by napi-rs and shipped as `index.d.ts`; no `@types` package is needed.

## Development

```sh
make test-litsea-nodejs    # cargo test + napi build + node --test
make build-litsea-nodejs   # release build
```

`index.js` and `index.d.ts` are generated by `napi build` and committed; CI rebuilds them to verify they are current.

## License

MIT. See [LICENSE](../LICENSE).
