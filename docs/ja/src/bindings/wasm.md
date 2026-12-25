# WebAssembly

`litsea-wasm` は [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/) を用いて、ブラウザ・Deno・各種バンドラで Litsea を動かすバインディングです。npm では `litsea-wasm` として配布します。

Node.js ではネイティブバインディングの [`litsea`](nodejs.md) を使ってください。速度が上で、モデルの学習にも対応しています。

## インストール

```sh
npm install litsea-wasm
```

モジュールサイズは **178KB（gzip 82KB）**（リリースビルドでの実測値）です。モデルは別途ダウンロードします。

## 使い方

```js
import init, { Segmenter } from 'litsea-wasm'

await init()

const bytes = new Uint8Array(await (await fetch('/models/japanese.model')).arrayBuffer())
const seg = Segmenter.fromBytes('japanese', bytes)

seg.segment('これはテストです。')
// [ 'これ', 'は', 'テスト', 'です', '。' ]

seg.free()
```

言語名と言語コードのどちらも使えます。言語コードは ISO 639-1 コード（ベトナム語なら `vi`）で、古典中国語と広東語は ISO 639-3 コード（`lzh`、`yue`）です。モデルファイル自身が種別を持つため、読み込んだモデルで何ができるかは `hasPos` が示します。

## POS タグ付け

```js
const posBytes = new Uint8Array(await (await fetch('/models/japanese_pos.model')).arrayBuffer())
const seg = Segmenter.fromBytes('japanese', posBytes)

seg.segmentWithPos('これはテストです。').map(String)
// [ 'これ/PRON [0..6]', ... ]
```

`start` と `end` は UTF-8 での**バイト**オフセットです。JavaScript の文字列インデックスは UTF-16 コードユニットなので、切り出しには `TextEncoder` / `TextDecoder` を使ってください。

```js
const bytes = new TextEncoder().encode(text)
new TextDecoder().decode(bytes.subarray(token.start, token.end))   // === token.surface
```

## ユーザー辞書

`fromBytes` は、Node.js バインディングと同じ名前の、省略可能な末尾の引数を 3 つ受け取ります（[#263](https://github.com/mosuka/litsea/issues/263)、[#264](https://github.com/mosuka/litsea/issues/264)）。`userWords` は、現れた場所で 1 トークンとして出力する語の配列、`userWordsGate` は、モデルの margin が十分小さい場所にだけ語を適用する flip ratio（`0`〜`1`）、`userWordTags` は、さらに登録する語と、`segmentWithPos` がその語に付ける UPOS タグのオブジェクトです。

```js
const seg = Segmenter.fromBytes('japanese', bytes, ['雪だるま', '新幹線'])

seg.segment('雪だるまを作る')
// [ '雪だるま', 'を', '作る' ]   （辞書なしでは [ '雪', 'だる', 'ま', 'を', '作る' ]）
```

POS モデルでは、`userWordTags` でタガーが誤る語のタグを直せます:

```js
const posBytes = new Uint8Array(await (await fetch('/models/japanese_pos.model')).arrayBuffer())
const tagged = Segmenter.fromBytes('japanese', posBytes, undefined, undefined, { チャットGPT: 'PROPN' })

tagged.segmentWithPos('チャットGPTに聞く').map((t) => `${t.surface}/${t.pos}`)
// [ 'チャットGPT/PROPN', 'に/ADP', '聞く/VERB' ]   （userWords に入れた場合は 'チャットGPT/NOUN'）
```

登録語には両端に境界が置かれ、内側には置かれません。重なった出現箇所は leftmost-longest で解決し、タグのない 1 文字の語は無視します。POS モデルでは、`userWords` の語は他の語と同じようにタグ付けされ、`userWordTags` の語と一致するトークンには、モデルの語彙表とタガーより優先して、そのタグが付きます。`segment` はタグを無視します。`userWordTags` の 1 文字の語は境界を変えず、その 1 文字ちょうどのトークンのタグだけを置き換えます（issue #276）。英語や韓国語などの一部の言語では、出現は文字・数字・結合文字の連なりの端で始まり、端で終わる必要があります（issue #357。[言語間の違い](../language-support/overview.md#言語間の違い)を参照）。ほかの言語では照合は文脈を見ないため、短い断片を語として登録すると、それを含む他の語をすべて壊します。`userWordsGate` を `0` にすると、モデルがすでに同意している場所だけに語を適用します。`0`〜`1` の外の gate と、17 個の UPOS タグ（大文字）以外のタグは、`invalid_argument` コードのエラーを投げます。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## API

| 呼び出し | 戻り値 |
|---------|-------|
| `Segmenter.fromBytes(language, data, userWords?, userWordsGate?, userWordTags?)` | セグメンタ |
| `language`（getter） | `string`（正規の言語名） |
| `hasPos`（getter） | `boolean` |
| `segment(text)` | `string[]` |
| `segmentBatch(texts)` | `string[][]` |
| `segmentTokens(text)` | バイトオフセット付き `Token[]`（`pos` は `undefined`） |
| `segmentWithPos(text)` | タグとオフセット付き `Token[]` |
| `segmentWithPosBatch(texts)` | `Token[][]` |
| `free()` | セグメンタを解放します（下の「メモリ」を参照） |
| `version()` | `string`（`litsea` のバージョン） |
| `supportedLanguages()` | `string[]` |

`Token` は `surface`・`pos`・`start`・`end` を getter として持ち、`toString()` は `surface/POS [start..end]` の形の文字列（例: `テスト/NOUN [9..18]`）を返します。

## ホストの制約で提供しない機能

バインディングの中で最も制約が強く、いずれも推測ではなく実測に基づいて判断しています。

| 無い機能 | 理由 |
|---------|------|
| `fromUri` | `cargo check --target wasm32-unknown-unknown --features remote_model` が失敗する。reqwest の wasm バックエンドには `connect_timeout` が無く、`litsea::model_io` はそれを設定しているため。代わりにページ側で fetch する（キャッシュ・CORS・進捗の制御もページ側に残る） |
| 学習 | 技術的な制約ではなく方針判断。下記を参照 |
| `CancelToken` | 学習が無い以上、キャンセル対象が存在しない |

### 学習を提供しない理由

[#218](https://github.com/mosuka/litsea/issues/218) で `litsea` にファイルシステム非依存の extract/train API が入り、wasm32 でもコンパイルできるため、このバインディングでも学習を公開すること自体は可能です。それでも提供しないのは次の 2 点によります（[#221](https://github.com/mosuka/litsea/issues/221)）。

- **ブラウザは学習を行う場所として適さない。** タブがコーパス・そこから抽出した特徴量（コーパスよりかなり大きい）・モデルを同時に保持することになります。API の形を決めるにはまずそのメモリ実測が必要で、実用的なコーパス規模では成立しないという結論も十分あり得ます。
- **参照実装も持たない。** `lindera-python`・`lindera-nodejs`・`lindera-php`・`lindera-ruby` はいずれもトレーナを備えますが、`lindera-wasm` は備えていません。litsea のバインディング群もこの形に揃えています。

学習は CLI かネイティブバインディングで行い、生成したモデルをここで読み込んでください。

## メモリ

`Segmenter` はコンパイル済みモデル（POS モデルなら数 MB）を保持し、WebAssembly のオブジェクトは **GC されません**。不要になったら `free()` を呼んでください。

## モデルのキャッシュ

モデルは 86KB〜16MB あり、訪問者ごとにネットワークを通ります。これはネイティブ版には無い、このバインディング固有のコストです。そのための任意の補助モジュール `cache.js`（と `cache.d.ts`）が、wasm モジュールと並んでパッケージに入っています。次のように import します。

```js
import { fetchModel, clearModelCache } from 'litsea-wasm/cache.js'

const bytes = await fetchModel('/models/japanese.model')
```

0.15.0 までの npm のパッケージには、この補助モジュールが入っていません。その版では、リポジトリの `litsea-wasm/js/cache.js`（と `cache.d.ts`）をプロジェクトに写して、そこから import してください。

URL をキーに Cache Storage へ保存し、利用できない環境（非セキュアコンテキストなど）では通常の fetch にフォールバックするため、呼び出し側での分岐は不要です。wasm モジュール外の素の JavaScript なので、使わないページには一切コストがかかりません。

## エラー

すべてのエラーは Node.js バインディングと同じ `code` を持ち、2 つの JavaScript バインディングで扱いが揃います。

| `err.code` | 発生条件 |
|-----------|---------|
| `invalid_argument` | 未知の言語名、`0`〜`1` の外の `userWordsGate`、UPOS タグでない（または文字列でない）`userWordTags` の値 |
| `model` | 旧 joint POS モデル |
| `parse` | モデルの形式不正、または UTF-8 でない |
| `pos_unavailable` | 分割専用モデルに対する POS タグ付けの要求 |

## 開発

```sh
make test-litsea-wasm    # cargo test + ヘッドレスブラウザテスト
make lint-litsea-wasm    # wasm32 での clippy
make build-litsea-wasm   # wasm-pack build --target web
```

ブラウザテストはプロセスを起動できないため、`tests/generate_fixtures.sh` が先に `litsea` CLI を実行して出力を書き出し、テストはそれとの一致を検証します。他のバインディングと同じく、正解は常に参照実装が決めます。

ブラウザは `make test-litsea-wasm WASM_BROWSER=chrome` で切り替えられます。全テストが成功した直後に `PermissionDenied` で失敗する場合、`PATH` 上の geckodriver が snap 制約下にあります（テスト自体は実行済みです）。
