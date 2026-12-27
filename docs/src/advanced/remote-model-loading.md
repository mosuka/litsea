# Remote Model Loading

Litsea supports loading models from HTTP/HTTPS URLs in addition to local files.

## Supported URI Schemes

| Scheme | Example | Description |
|--------|---------|-------------|
| (none) | `./model.model` | Local file path (default) |
| `file://` | `file:///path/to/model` | Explicit file URI |
| `http://` | `http://example.com/model` | HTTP URL |
| `https://` | `https://example.com/model` | HTTPS URL |

## CLI Usage

```sh
echo "テスト" | litsea segment https://example.com/japanese.model
```

## Library Usage

```rust
use std::path::Path;

use litsea::Model;

// Local file, synchronous
let model = Model::open(Path::new("./models/japanese.model"))?;

// HTTP URL
let model = Model::load("https://example.com/models/japanese.model").await?;
```

## Enabling the Feature

Since 0.6.0 the `remote_model` feature is **opt-in** (the library default is
local loading only, keeping the dependency tree compact). The CLI enables it,
so `litsea segment https://...` keeps working out of the box; library users
need:

```toml
litsea = { version = "0.20.0", features = ["remote_model"] }
```

The Python, Node.js, Ruby, and PHP bindings are built with `remote_model`
too, so their URI loaders (`Segmenter.from_uri` in Python and Ruby,
`Segmenter.fromUri` in Node.js, `Segmenter::fromUri` in PHP) accept
`http(s)://` URLs; the model is fetched once, and says what language and
kind it is of. The WebAssembly binding is built without it (see WASM
Considerations below), so fetch the model in JavaScript and pass the bytes
in. See [Language Bindings](../bindings.md).

## Implementation Details

- HTTP client: **reqwest** with **rustls** (no OpenSSL dependency)
- Custom User-Agent: `Litsea/<version>`
- `Model::load` is **async** because HTTP loading requires an async runtime
- For the CLI, `tokio` provides the async runtime; the Python, PHP, and Ruby bindings block on a private current-thread `tokio` runtime, and the Node.js binding downloads off the event loop

## Limits and Failure Handling

- **Connect timeout**: 10 seconds; **overall request timeout**: 60 seconds --
  a stalled server can no longer block model loading indefinitely
- **Maximum model size**: 256 MiB. A larger advertised `Content-Length` is
  rejected before the body is read. If the server sends none, the download
  stops as soon as more than 256 MiB have arrived
- **Incomplete downloads**: when the server sends a `Content-Length`, a
  shorter received body is reported as an incomplete download
- Non-2xx responses are reported as download errors with the HTTP status
- The model parser additionally rejects files that are not a complete model
  (see [What Is Refused](model-file-format.md#what-is-refused))

## WASM Considerations

The `wasm32` target is CI-checked only **without** the `remote_model` feature
(`cargo check -p litsea --target wasm32-unknown-unknown --no-default-features`):

- **HTTP/HTTPS loading is not currently supported on `wasm32`** -- the HTTP
  client configuration uses reqwest's `ClientBuilder::connect_timeout` and
  `timeout`, which reqwest's WASM client does not provide, so the
  `remote_model` feature does not build for this target
- **Local file paths and the `file://` scheme are not supported either** --
  file system access is unavailable, so `Model::load` returns an
  `Unsupported` error, and `Model::open` does not exist

Models must therefore be supplied by other means on `wasm32`: get the bytes
from the host environment and call `Model::from_bytes`.
