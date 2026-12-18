# litsea-java

[Litsea](https://github.com/mosuka/litsea) の Java バインディングです。Litsea は、日本語・中国語・韓国語・英語・タイ語・漢文・ベトナム語の単語分割と品詞（POS）タグ付けを行うコンパクトなライブラリです。

[English README](README.md)

このライブラリは JNI で Litsea を呼び出します。モデルの読み込み、分割とタグ付け、ユーザー辞書、学習ができます。実験的なものです。

## インストール

Java 21 以降が必要です。jar の `io.github.mosuka:litsea` は、対応する各システムのネイティブライブラリを含みます。Maven Central にはまだ公開していません。リポジトリのチェックアウトで jar を作ってローカルの Maven リポジトリに入れる手順は[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/java.html)にあります。その後、次のように追加します。

```xml
<dependency>
  <groupId>io.github.mosuka</groupId>
  <artifactId>litsea</artifactId>
  <version>0.17.0</version>
</dependency>
```

プログラムは `--enable-native-access=ALL-UNNAMED` を付けて実行してください。Java 24 以降は、これが無いとネイティブライブラリを読み込むときに警告を出します。

## モデルは同梱していません

jar にはコードだけが入っています。学習済みモデルは [Litsea のリポジトリ](https://github.com/mosuka/litsea/tree/main/models)からダウンロードし、そのパスを渡してください。モデルの種別はファイルから判定し、タグ付けできるかは `hasPos()` で分かります。

## 使い方

```java
try (Segmenter segmenter =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese.model"))) {
  System.out.println(String.join(" / ", segmenter.segment("これはテストです。")));
}
```

```text
これ / は / テスト / です / 。
```

タグ付けできるモデルでは、`segmentWithPos` が各トークンのタグと文字列の中の位置を返します。

```java
try (Segmenter tagger =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"))) {
  for (Token token : tagger.segmentWithPos("これはテストです。")) {
    System.out.println(
        token.start() + "-" + token.end() + "\t" + token.surface() + "\t" + token.pos());
  }
}
```

```text
0-2	これ	PRON
2-3	は	ADP
3-6	テスト	NOUN
6-8	です	AUX
8-9	。	PUNCT
```

UTF-8 でのオフセット、ユーザー辞書、学習、エラー、`close()` の決まりは[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/java.html)にあります。

## 開発

```sh
make test-litsea-java        # Rust のテスト、Java のテスト、パッケージの確認
make lint-litsea-java        # clippy と Spotless（google-java-format）
make check-docs-litsea-java  # Javadoc（警告をエラーとして扱う）
```

## ライセンス

MIT です。[LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) を参照してください。
