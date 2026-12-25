# litsea-android

Android 向けの [Litsea](https://github.com/mosuka/litsea) です。Litsea は、日本語・中国語・韓国語・英語など（[対応言語](https://mosuka.github.io/litsea/ja/language-support/overview.html)）の単語分割と品詞（POS）タグ付けを行うコンパクトなライブラリです。

[English README](README.md)

このライブラリは [`litsea-java`](https://github.com/mosuka/litsea/tree/main/litsea-java) を Android 向けにビルドしたもので、Kotlin と Java のアプリから使えます。モデルの読み込み、分割とタグ付け、ユーザー辞書、学習ができます。実験的なものです。

## インストール

Android 8.0（API レベル 26）以降が必要です。Maven Central から AAR を次のように追加します。

```kotlin
dependencies {
    implementation("io.github.mosuka:litsea-android:0.20.0")
}
```

`arm64-v8a`、`armeabi-v7a`、`x86_64`、`x86` のネイティブライブラリを含みます。

## モデルは同梱していません

AAR にはコードだけが入っています。学習済みモデルは [Litsea のリポジトリ](https://github.com/mosuka/litsea/tree/main/models)からダウンロードし、アプリの assets に入れてください。モデルの種別はファイルから判定し、タグ付けできるかは `hasPos()` で分かります。

## 使い方

```kotlin
val model = context.assets.open("japanese.model").use { it.readBytes() }
Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
    println(segmenter.segment("東京都に住んでいます。").joinToString(" / "))
}
```

```text
東京 / 都 / に / 住ん / で / い / ます / 。
```

モデルの読み込みは、[`example/`](https://github.com/mosuka/litsea/tree/main/litsea-android/example) のアプリのように、メインスレッドの外で行ってください。

タグ付け、Java での書き方、ユーザー辞書、学習、エラーは[ドキュメント](https://mosuka.github.io/litsea/ja/bindings/android.html)にあります。

## 開発

```sh
make test-litsea-android        # 接続した端末とエミュレーターでのテスト、AAR の確認
make lint-litsea-android        # Android lint と Spotless（google-java-format、ktfmt）
make check-docs-litsea-android  # Javadoc（警告をエラーとして扱う）
```

## ライセンス

MIT です。[LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) を参照してください。
