# 言語バインディング

Litsea は Rust のライブラリですが、他の言語からも利用できます。バインディングは本リポジトリで管理されており、`litsea` 本体と同じバージョンでリリースされます。`litsea-c` を呼び出す Go のモジュール `litsea-go` と .NET のパッケージ `litsea-dotnet`、`litsea-java` を Android 向けにビルドする `litsea-android` を除き、Cargo ワークスペースのメンバーです。

## クレート一覧

| クレート | 対象ランタイム | FFI スタック | 状態 |
|---------|--------------|-------------|------|
| [`litsea-binding-core`](bindings/binding-core.md) | （共通・FFI 非依存） | — | 提供済み |
| [`litsea-python`](bindings/python.md) | Python 3.10+ | PyO3 + maturin | 提供済み |
| [`litsea-nodejs`](bindings/nodejs.md) | Node.js 20+ | napi-rs | 提供済み |
| [`litsea-php`](bindings/php.md) | PHP 8.3+ | ext-php-rs | 提供済み |
| [`litsea-ruby`](bindings/ruby.md) | Ruby 3.1+ | magnus + rb-sys | 提供済み |
| [`litsea-wasm`](bindings/wasm.md) | ブラウザ / Deno | wasm-bindgen | 提供済み |
| [`litsea-c`](bindings/c.md) | C / C++ | cbindgen + cargo-c | 提供済み |
| [`litsea-go`](bindings/go.md) | Go 1.26+ | cgo（`litsea-c` を使用） | 提供済み |
| [`litsea-dotnet`](bindings/dotnet.md) | .NET 10+ | P/Invoke（`LibraryImport`。`litsea-c` を使用） | 提供済み |
| [`litsea-java`](bindings/java.md) | Java 21+ | JNI（`jni` クレート） | 提供済み |
| [`litsea-android`](bindings/android.md) | Android 8.0+（API レベル 26） | JNI（`litsea-java` のソースを使用） | 提供済み |

## 機能の違い

分割・タグ付け・ユーザー辞書はすべてのバインディングで使えますが、それ以外はホストによって使えるものが異なります。

| クレート | モデルの渡し方 | 学習 | 実行中の学習の停止 |
|---------|--------------|------|------------------|
| `litsea-python` | バイト列・パス・`file://`・`http(s)://` | 可 | 可（GIL を解放します） |
| `litsea-nodejs` | バイト列・パス・`file://`・`http(s)://` | 可（Promise を返します） | 可（学習は libuv のスレッドプールで動きます） |
| `litsea-php` | バイト列・パス・`file://`・`http(s)://` | 可（ブロッキング） | 不可（学習の間は PHP のコードが動きません） |
| `litsea-ruby` | バイト列・パス・`file://`・`http(s)://` | 可 | 可（GVL を解放します） |
| `litsea-wasm` | バイト列のみ | 不可 | — |
| `litsea-c` | バイト列・パス・`file://`・`http(s)://` | 可（呼び出したスレッドで動きます） | 可（別のスレッドから止めます） |
| `litsea-go` | バイト列・パス・`file://`・`http(s)://` | 可（goroutine をブロックします） | 可（`context.Context` が終わると止まります） |
| `litsea-dotnet` | バイト列・パス・`file://`・`http(s)://` | 可（スレッドをブロックします） | 可（`CancellationToken` が取り消されると止まります） |
| `litsea-java` | バイト列・パス・`file://`・`http(s)://` | 可（スレッドをブロックします） | 可（別のスレッドから `CancelToken` で止めます） |
| `litsea-android` | バイト列・パス・`file://` | 可（スレッドをブロックします） | 可（別のスレッドから `CancelToken` で止めます） |

## 設計方針

以下はすべてのバインディングに共通します。

### モデルは同梱しない

バインディングのパッケージにはコードのみを含めます。モデルは呼び出し側がバイト列・ファイルパス・`file://` パス・`http(s)://` URL のいずれかで渡します。ただし `litsea-wasm` が受け取るのはバイト列だけで、モデルはページ側で取得します。`litsea-android` は URL を受け取らないので、モデルはアプリ側で取得します。同梱モデルは 1 つあたり 86KB〜16MB あり、全言語分を埋め込むと wheel や npm パッケージが 70MB を超えてしまうためです。外部に置くことで、バインディングを再公開せずにモデルだけを更新できるという利点もあります。

モデルの入手方法は[事前学習済みモデル](pre-trained-models.md)を参照してください。

### モデル種別は宣言ではなく判定する

CLI では、分割モデルと二段構成 POS モデルのどちらを読み込むかを `--pos` で指定する必要があります。バインディングではこれが不要です。モデルのバイト列を 1 度だけ読んで種別を判定するため、`has_pos` は「呼び出し側が正しく指定すべき情報」ではなく「読み込んだモデルの性質」になります。

### キャンセルは明示的に行う

学習は長時間かかることがあり、`litsea` の学習は `running` フラグが倒されると早期終了します。CLI はこのフラグを Ctrl-C ハンドラから操作していますが、ライブラリが同じことをしてはいけません。シグナルハンドラはプロセス全体で 1 つしか登録できず、ホスト言語が既に握っているのが普通だからです。そのため学習を提供するバインディングは、呼び出し側が操作するキャンセルトークンを提供します（Go では `context.Context`、.NET では `CancellationToken` を使います）。学習の無い `litsea-wasm` にはトークンもありません。`litsea-php` にもトークンはありません。学習の間は、それをキャンセルする PHP のコードが動けないからです。

キャンセルはエラーではなく、そこまで学習したモデルを書き出します。エラーになるのは、まだ何も学習していないときだけです。書き出すモデルがないためです。品詞モデルは、単語に区切る部分と品詞を付ける部分からなり、その両方が何かを学習している必要があります。

### 学習は 1 回の呼び出しで行う

バインディングの学習は [`litsea train`](litsea-cli/train.md) と同じです。1 回の呼び出しで、コーパスを読み、学習し、完成したモデルを書き出します。関数はモデルの種類ごとにあります（分割モデル、品詞も付けるモデル、ブースティングで学習する分割モデル）。オプションはコマンドと同じで、できるモデルもコマンドのものとバイト単位で一致します。

### 共通ロジックは 1 つのクレートに集約する

FFI に依存しない処理（言語名のパース、モデル読み込みと種別判定、トークンのバイトオフセット、学習の呼び出し、エラー分類）はすべて [`litsea-binding-core`](bindings/binding-core.md) に置きます。各バインディングは、その API をホスト言語の型と例外モデルに写像するだけです。
