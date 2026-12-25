# litsea-android

[Litsea](https://github.com/mosuka/litsea) for Android: a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English and others ([supported languages](https://mosuka.github.io/litsea/en/language-support/overview.html)).

[日本語のREADME](README_ja.md)

The library is the Android build of [`litsea-java`](https://github.com/mosuka/litsea/tree/main/litsea-java), for apps in Kotlin or Java. It loads models, segments and tags, takes a user dictionary, and trains. It is experimental.

## Install

Android 8.0 (API level 26) or later is needed. Add the AAR from Maven Central:

```kotlin
dependencies {
    implementation("io.github.mosuka:litsea-android:0.20.0")
}
```

It holds the native library for `arm64-v8a`, `armeabi-v7a`, `x86_64` and `x86`.

## Models are not bundled

The AAR ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and put it in the assets of the app. The model file identifies itself, and `hasPos()` reports whether it tags.

## Usage

```kotlin
val model = context.assets.open("japanese.model").use { it.readBytes() }
Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
    println(segmenter.segment("東京都に住んでいます。").joinToString(" / "))
}
```

```text
東京 / 都 / に / 住ん / で / い / ます / 。
```

Load a model off the main thread, as the app in [`example/`](https://github.com/mosuka/litsea/tree/main/litsea-android/example) does.

The [documentation](https://mosuka.github.io/litsea/en/bindings/android.html) has tagging, the same in Java, the user dictionary, training and errors.

## Development

```sh
make test-litsea-android        # the tests on the connected devices and emulators, and the AAR
make lint-litsea-android        # Android lint and Spotless (google-java-format, ktfmt)
make check-docs-litsea-android  # the Javadoc, with its warnings as errors
```

## License

MIT. See [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE).
