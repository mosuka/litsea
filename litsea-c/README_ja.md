# litsea-c

[Litsea](https://github.com/mosuka/litsea) の C API です。Litsea は日本語・中国語・韓国語・英語・タイ語・古典中国語（漢文）・ベトナム語に対応した、コンパクトな単語分割と品詞（POS）タグ付けのライブラリです。

[English README](README.md)

ヘッダー（`litsea.h`）とライブラリからなり、C・C++ のプログラムと、C を呼び出せる言語から使えます。モデルの読み込み、分割と品詞タグ付け、ユーザー辞書、学習に対応します。この API は実験的なもので、Litsea のマイナーバージョンで変わることがあり、そのときは `LITSEA_ABI_VERSION` も変わります。

## ソースからのビルド

Rust ツールチェーン（1.87 以降）と [cargo-c](https://github.com/lu-zero/cargo-c) 0.10.28 以降が必要です。リポジトリのルートで次を実行します。

```sh
cargo install --locked cargo-c
cargo cinstall --release -p litsea-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`dist/` に `include/litsea.h`、`lib/` の共有ライブラリと静的ライブラリ、`lib/pkgconfig/litsea.pc` ができます。Windows では `litsea.dll` が `bin/` に入ります。

## モデルは同梱していません

ライブラリに含まれるのはコードだけです。[Litsea のリポジトリ](https://github.com/mosuka/litsea/tree/main/models)から学習済みモデルをダウンロードし、そのパスを渡してください。モデルの種別はファイルから判定し、タグ付けに対応しているかは `litsea_segmenter_has_pos` で分かります。

## 使い方

[`examples/segment.c`](https://github.com/mosuka/litsea/blob/main/litsea-c/examples/segment.c) は、テキストを分割して品詞を付けます。

```sh
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o segment litsea-c/examples/segment.c $(pkg-config --cflags --libs litsea)
LD_LIBRARY_PATH="$PWD/dist/lib" ./segment japanese models/japanese_pos.model "これはテストです。"
```

```text
0-6	これ	PRON
6-9	は	ADP
9-18	テスト	NOUN
18-24	です	AUX
24-27	。	PUNCT
```

[`examples/train.c`](https://github.com/mosuka/litsea/blob/main/litsea-c/examples/train.c) は、コーパスからモデルを学習します。API の規則と関数は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/c.html)にあります。

## 開発

```sh
make setup-litsea-c-tools    # Makefile が固定するバージョンの cbindgen と cargo-c
make header-litsea-c         # 関数を変えた後に include/litsea.h を作り直す
make test-litsea-c           # cargo test と C テスト（CMake 3.22 以降が必要）
```

関数を追加したら `abi/symbols.txt` にも書きます。

## ライセンス

MIT。[LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) を参照してください。
