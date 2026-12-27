# Go

`litsea-go` は、Litsea の [C API](c.md) を cgo で呼び出す Go のモジュールです。**Go 1.26 以降**と C コンパイラー（Windows では MinGW-w64 の gcc）が必要です。Linux と macOS では pkg-config も使います。

C API と同じく実験的なもので、Litsea のマイナーバージョンで変わることがあります。

## インストール

Go のモジュールに含まれるのはソースコードだけなので、同じバージョンの C API のライブラリを別にインストールします。そのシステム向けのリリースのアーカイブを、[C のページ](c.md#インストール)のとおり `dist/` に展開します。Linux x86_64 では次のとおりです。

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
```

続いて、同じバージョンのモジュールを追加します。

```sh
go get github.com/mosuka/litsea/litsea-go@v0.20.0
```

モジュールのタグは `litsea-go/v<バージョン>` で、Litsea のリリースがそのバージョンのタグを作ります。アーカイブのないシステムでは、ライブラリをソースからビルドし（[C](c.md#ソースから)）、Linux と macOS では `scripts/write_litsea_static_pc.sh dist` も実行して、モジュールは同じコミットを指定して追加します。

go コマンドは、次の設定からライブラリを見つけます。

| システム | 設定 |
|---------|------|
| Linux・macOS | `PKG_CONFIG_PATH` に `dist/lib/pkgconfig` を指定します。プログラムは静的ライブラリをリンクし、単体で動きます |
| Linux・macOS でビルドタグ `litsea_dynamic` を付ける | 同じ設定です。プログラムは共有ライブラリをリンクするので、起動時にローダーが見つけられる場所に置きます（`LD_LIBRARY_PATH` または実行時の検索パス） |
| Windows | `CGO_CFLAGS` に `-I<dist>/include`、`CGO_LDFLAGS` に `-L<dist>/bin` を指定します。プログラムは `litsea.dll` をリンクするので、実行時に `PATH` から見つかるようにします |
| ビルドタグ `litsea_flags` を付ける（全システム） | パッケージはフラグを何も足しません。`CGO_CFLAGS` と `CGO_LDFLAGS` にすべて書きます |

パスは絶対パスで書きます。go コマンドはライブラリの変更に気づかないので、ライブラリをビルドし直したら、一度 `go build -a` を実行してください。

## モデルの入手

モジュールにモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリからダウンロードし、そのパスを渡してください（[事前学習済みモデル](../pre-trained-models.md)を参照）。モデルの種別はファイルから判定するので、フラグは不要です。読み込んだモデルの種別は `HasPOS` で分かります。

## 分割と品詞タグ付け

`litsea-go/examples/segment` はテキストを分割し、モデルがタグ付けに対応していればトークンに品詞を付けます。

```go
// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//	segment <language> <model> <text>
//
// Prints a token per line: where it is in the text, in bytes, the token and
// its tag.
package main

import (
	"fmt"
	"os"

	litsea "github.com/mosuka/litsea/litsea-go"
)

func main() {
	if len(os.Args) != 4 {
		fmt.Fprintln(os.Stderr, "usage: segment <language> <model> <text>")
		os.Exit(2)
	}
	if err := run(os.Args[1], os.Args[2], os.Args[3]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(languageName, model, text string) error {
	language, err := litsea.ParseLanguage(languageName)
	if err != nil {
		return err
	}
	segmenter, err := litsea.Open(language, model)
	if err != nil {
		return err
	}
	defer segmenter.Close()

	segment := segmenter.SegmentTokens
	if segmenter.HasPOS() {
		segment = segmenter.SegmentWithPOS
	}
	tokens, err := segment(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		tag := "-"
		if token.POS != litsea.UPOSNone {
			tag = token.POS.String()
		}
		fmt.Printf("%d-%d\t%s\t%s\n", token.Start, token.End, token.Surface, tag)
	}
	return nil
}
```

インストールの設定をしたうえで、`litsea-go/` で次を実行します。

```sh
go run ./examples/segment japanese ../models/japanese_pos.model "これはテストです。"
```

```text
0-6	これ	PRON
6-9	は	ADP
9-18	テスト	NOUN
18-24	です	AUX
24-27	。	PUNCT
```

オフセットは、Go の文字列の添字と同じ**バイト**位置です。トークンはテキストを隙間なく覆います。空白で区切る言語では空白も 1 つのトークンになるので、トークンをつなぐと必ず元の入力に戻ります。各トークンの文字列は、渡したテキストのスライスです。コピーはしないので、トークンを持っている間は元のテキストのメモリも残ります。

| メソッド | 戻り値 |
|---------|--------|
| `Segment(text)` | 単語（`[]string`） |
| `SegmentTokens(text)` | 単語とオフセット（`[]Token`）。タグは付きません |
| `SegmentWithPOS(text)` | 単語とオフセットとタグ |
| `SegmentBatch(texts)`、`SegmentWithPOSBatch(texts)` | 複数のテキストを 1 回の呼び出しで処理した結果 |

`OpenBytes` はモデルのバイト列から、`OpenURI` はパス・`file://` パス・`http(s)://` URL からモデルを読み込みます。

## ユーザー辞書

1 つのトークンにしたい語は、モデルを読み込む関数のオプションで渡します。

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model",
	litsea.WithUserWords("雪だるま", "新幹線"))
```

`雪だるまを作る` は `雪だるま` / `を` / `作る` になります。語を渡さなければ `雪` / `だる` / `ま` / `を` / `作る` です。`WithUserWordTags` は、`SegmentWithPOS` がその語に付けるタグも固定します。

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese_pos.model",
	litsea.WithUserWordTags(map[string]litsea.UPOS{"チャットGPT": litsea.UPOSPropn}))
```

`WithUserWordsGate` は flip ratio（`0.0`〜`1.0`）を設定し、モデルの margin が十分小さい場所にだけ語を適用します。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## 学習

`TrainSegmentation` はコーパスを読み、完成したモデルを書き出して、コーパスへの当てはまりの指標を返します。

```go
metrics, err := litsea.TrainSegmentation(context.Background(), litsea.Japanese, corpora, model)
if err != nil {
	return err
}
```

学習の関数は 3 つあります。

| 関数 | 学習するモデル | オプションと既定値 |
|------|----------------|--------------------|
| `TrainSegmentation` | 分割モデル。同梱のモデルと同じ方法 | `WithEpochs`（10）、`WithPrune`（0。すべての特徴量を残す）、`WithTagFree` |
| `TrainPOS` | 分割と品詞タグ付けを行うモデル。コーパスの全単語に UPOS タグが必要 | `WithEpochs`（10）、`WithFeatureSet`（`FeatureSetFast`）、`WithDominance`（0.99） |
| `TrainAdaBoost` | 数キロバイトの分割モデル。ブースティングで学習する | `WithIterations`（100）、`WithThreshold`（0.01）、`WithTagFree`、続きから学習するモデルを渡す `WithBaseModel` |

どの関数も、単語の区切りが空白かタブかをコーパスごとに読み取ります。`WithCorpusFormat` で指定することもできます。

オプションは [`litsea train`](../litsea-cli/train.md) と同じもので、コーパスとオプションが同じなら同じモデルができます。選び方は[モデルの学習](../training-guide/training-models.md)を参照してください。

### 学習を止める

学習は呼び出した goroutine をブロックし、context が終わると止まります。

```go
// After a minute the training stops, and the model is written as far as
// it was trained.
ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
defer cancel()
metrics, err := litsea.TrainPOS(ctx, litsea.Japanese, corpora, model, litsea.WithEpochs(20))
if err != nil {
	return err
}
if ctx.Err() != nil {
	fmt.Println("the training was cut short")
}
```

途中で止めることはエラーでは**ありません**。学習は次のチェックポイントで止まり、そこまでのモデルを書き出して指標を返します。途中で止まったことは `ctx.Err()` で分かります。例外は、何も学習しないうちに context が終わった場合です。書き出すモデルがないので失敗し、そのエラーは `errors.Is` で `ctx.Err()` と一致します。

## エラー

ライブラリのエラーは `*litsea.Error` で、`Kind` と `Message` を持ちます。種類は `errors.Is` で分かります。

```go
_, err := litsea.Open(litsea.Japanese, "no/such.model")
fmt.Println(errors.Is(err, litsea.ErrIO))

var failure *litsea.Error
if errors.As(err, &failure) {
	fmt.Println(failure.Kind)
}
```

| エラー | 返る場合 |
|-------|---------|
| `ErrInvalidArgument` | UTF-8 でないテキストやパス、未知の言語・タグ・特徴量セット、`0.0`〜`1.0` の範囲外の gate、学習に使えないオプションやコーパス |
| `ErrModel` | ダウンロードに失敗した、またはファイルが旧形式の joint POS モデル |
| `ErrIO` | ファイルを読み書きできない |
| `ErrParse` | モデルまたはコーパスの形式が不正 |
| `ErrUnsupported` | このビルドのライブラリでは使えない操作 |
| `ErrPOSUnavailable` | 分割専用モデルで品詞タグ付けを要求した |
| `ErrRuntime` | 上のどれにも当てはまらない失敗 |
| `ErrPanic` | ライブラリの不具合 |
| `ErrClosed` | オブジェクトが閉じられている |
| `ErrIncompatibleLibrary` | 実行時に見つかった共有ライブラリのインターフェースが、ビルド時のものと違う |

最後の 2 つは `*litsea.Error` ではありません。

## 寿命と goroutine

`Segmenter` は、ガベージコレクターから見えないメモリを持つので、使い終わったら `Close` してください。参照されなくなったものも、ガベージコレクションの後に解放されます。ほかの goroutine が使っている間に `Close` しても構いません。実行中の呼び出しは最後まで動き、最後の 1 つが終わると解放されます。

1 つの `Segmenter` を複数の goroutine から同時に使えます。呼び出しは並列に動き、互いに待ちません。学習も、書き出すモデルのファイルが別なら、同時に動かせます。

## 開発

```sh
make setup-litsea-c-tools   # Makefile が固定するバージョンの cbindgen と cargo-c
make test-litsea-go         # cargo-c がインストールしたライブラリに対する go vet とテスト
make lint-litsea-go         # gofmt
```

テストは競合検出を有効にして動かします。Linux と macOS では、ポインターの規則を調べる cgo の検査を有効にした実行と、共有ライブラリでの実行も行います。C API に関数や定数を追加すると、パッケージがそれを使うか、使わない理由を一覧に書くまで、テストが失敗します。
