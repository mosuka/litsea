# リモートモデルの読み込み

Litsea は、ローカルファイルに加えて HTTP/HTTPS URL からのモデル読み込みに対応しています。

## 対応する URI スキーム

| スキーム | 例 | 説明 |
|--------|---------|-------------|
| (なし) | `./model.model` | ローカルファイルパス（デフォルト） |
| `file://` | `file:///path/to/model` | 明示的な File URI |
| `http://` | `http://example.com/model` | HTTP URL |
| `https://` | `https://example.com/model` | HTTPS URL |

## CLI での使用

```sh
echo "テスト" | litsea segment https://example.com/japanese.model
```

## ライブラリでの使用

```rust
use std::path::Path;

use litsea::Model;

// Local file, synchronous
let model = Model::open(Path::new("./models/japanese.model"))?;

// HTTP URL
let model = Model::load("https://example.com/models/japanese.model").await?;
```

## フィーチャーの有効化

0.6.0 以降、`remote_model` フィーチャーは**オプトイン**です（ライブラリのデフォルトはローカル読み込みのみとし、依存関係のツリーをコンパクトに保っています）。CLI ではこのフィーチャーが有効化されているため、`litsea segment https://...` はそのまま動作します。ライブラリ利用者は以下が必要です:

```toml
litsea = { version = "0.20.0", features = ["remote_model"] }
```

Python・Node.js・Ruby・PHP のバインディングも `remote_model` を有効にして
ビルドされているため、それぞれの URI ローダー（Python と Ruby の
`Segmenter.from_uri`、Node.js の `Segmenter.fromUri`、PHP の
`Segmenter::fromUri`）は `http(s)://` の URL を受け付けます。モデルは 1 回だけ
取得されます。言語と種類はモデルが持っています。WebAssembly のバインディングは
このフィーチャーなしでビルドされている（後述の「WASM に関する注意事項」を参照）
ため、JavaScript でモデルを取得してバイト列を渡してください。
[言語バインディング](../bindings.md)も参照してください。

## 実装の詳細

- HTTP クライアント: **reqwest** + **rustls**（OpenSSL 依存なし）
- カスタム User-Agent: `Litsea/<version>`
- `Model::load` が**非同期（async）**なのは、HTTP 読み込みに非同期ランタイムが必要なため
- CLI では `tokio` が非同期ランタイムを提供。Python・PHP・Ruby のバインディングは専用のカレントスレッドの `tokio` ランタイムでブロックして待ち、Node.js のバインディングはイベントループの外でダウンロードする

## 制限とエラー処理

- **接続タイムアウト**: 10 秒、**リクエスト全体のタイムアウト**: 60 秒 --
  応答が止まったサーバーによってモデル読み込みが無期限にブロックされることはありません
- **モデルサイズの上限**: 256 MiB。`Content-Length` がこれより大きい場合は本文を
  読み込む前に拒否されます。サーバーが `Content-Length` を送信しない場合は、
  受信した本文が 256 MiB を超えた時点でダウンロードを打ち切ります
- **不完全なダウンロード**: サーバーが `Content-Length` を送信している場合、
  受信した本文がそれより短ければ不完全なダウンロードとして報告されます
- 2xx 以外のレスポンスは、HTTP ステータスとともにダウンロードエラーとして報告されます
- モデルパーサーはさらに、完全なモデルでないファイルも拒否します
  （[読み込みを拒むファイル](model-file-format.md#読み込みを拒むファイル)を参照）

## WASM に関する注意事項

`wasm32` ターゲットは、`remote_model` フィーチャーを**無効にした状態**でのみ CI で
チェックされています
（`cargo check -p litsea --target wasm32-unknown-unknown --no-default-features`）:

- **`wasm32` では HTTP/HTTPS の読み込みは現在サポートされていません** -- HTTP
  クライアントの構成が reqwest の `ClientBuilder::connect_timeout` と
  `timeout` を使用しており、reqwest の WASM クライアントがこれらを提供していない
  ため、`remote_model` フィーチャーはこのターゲットではビルドできません
- **ローカルファイルパスと `file://` スキームも非対応です** --
  ファイルシステムへのアクセスが利用できないため、`Model::load` は
  `Unsupported` エラーを返します。`Model::open` はありません

したがって `wasm32` では、別の手段でモデルを与える必要があります。ホスト環境から
バイト列を受け取り、`Model::from_bytes` を呼びます。
