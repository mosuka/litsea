# litsea-go

[Litsea](https://github.com/mosuka/litsea) の Go バインディングです。Litsea は日本語・中国語・韓国語・英語など（[対応言語](https://mosuka.github.io/litsea/ja/language-support/overview.html)）に対応した、コンパクトな単語分割と品詞（POS）タグ付けのライブラリです。

[English README](README.md)

このモジュールは、Litsea の [C API](https://github.com/mosuka/litsea/tree/main/litsea-c) を cgo で呼び出します。モデルの読み込み、分割と品詞タグ付け、ユーザー辞書、学習に対応します。C API と同じく実験的なものです。

## インストール

Go 1.26 以降と C コンパイラー（Windows では MinGW-w64 の gcc）、Linux と macOS では pkg-config が必要です。C API のライブラリは、モジュールと同じバージョンの、そのシステム向けの[リリースのアーカイブ](https://github.com/mosuka/litsea/releases)を使います。Linux x86_64 では次のとおりです。

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
```

自分のモジュールで次を実行します。

```sh
go get github.com/mosuka/litsea/litsea-go@v0.20.0
go build
```

プログラムは静的ライブラリをリンクし、単体で動きます。Windows と共有ライブラリの設定は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/go.html)にあります。

## モデルは同梱していません

モジュールに含まれるのはコードだけです。[Litsea のリポジトリ](https://github.com/mosuka/litsea/tree/main/models)から学習済みモデルをダウンロードし、そのパスを渡してください。モデルの種別はファイルから判定し、タグ付けに対応しているかは `HasPOS` で分かります。

## 使い方

```go
segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model")
if err != nil {
	log.Fatal(err)
}
defer segmenter.Close()

words, err := segmenter.Segment("これはテストです。")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("%q\n", words)
```

タグ付けに対応したモデルでは、`SegmentWithPOS` が各トークンのタグとテキスト内の位置を返します。

```go
tokens, err := segmenter.SegmentWithPOS("これはテストです。")
if err != nil {
	log.Fatal(err)
}
for _, token := range tokens {
	fmt.Println(token.Start, token.End, token.Surface, token.POS)
}
```

ユーザー辞書、学習、エラー、`Close` の規則は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/go.html)にあります。

## 開発

```sh
make setup-litsea-c-tools   # Makefile が固定するバージョンの cbindgen と cargo-c
make test-litsea-go         # cargo-c がインストールしたライブラリに対する go vet とテスト
make lint-litsea-go         # gofmt
```

## ライセンス

MIT。[LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) を参照してください。
