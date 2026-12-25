# Android

`litsea-android` is the [Java library](java.md) for Android apps, in Kotlin or Java. It is an AAR built from the sources of `litsea-java`, with the same classes in the same package (`io.github.mosuka.litsea`), and the native library built for Android. It requires **Android 8.0 (API level 26) or later**.

The binding is experimental: it can change in a minor version of Litsea.

## Installation

The library is `io.github.mosuka:litsea-android`, on Maven Central. An app adds it in its `build.gradle.kts`:

```kotlin
dependencies {
    implementation("io.github.mosuka:litsea-android:0.20.0")
}
```

Use this library in an app, and not `io.github.mosuka:litsea`: the native libraries of that jar are for Linux, macOS and Windows.

The AAR holds the native library of each ABI: `arm64-v8a`, `armeabi-v7a`, `x86_64` and `x86`, 1.0 to 1.6 MB each. An Android App Bundle gives a device only that of its own ABI. The 64-bit libraries support memory pages of 16 KB.

R8 may shrink the app: the AAR carries the rules that keep what the native library needs, and the app needs none of its own.

### From the sources

To make the AAR in a checkout of the repository, with a Rust toolchain (1.87 or later), a JDK (17 or later) and the Android SDK (`ANDROID_HOME`) with the platform, the build tools and the NDK that `litsea-android/build.gradle.kts` names:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
cd litsea-android
./gradlew publishToMavenLocal
```

An app that has `mavenLocal()` in its repositories then adds it as above, with the version in `Cargo.toml`.

## Getting a model

The AAR contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory — see [Pre-trained Models](../pre-trained-models.md) — and put it in the assets of the app (`src/main/assets/`), or let the app fetch it. The model identifies its own kind, so `hasPos()` reports what was loaded and no flag is needed.

## Segmentation and POS tagging

An asset is not a file, so its bytes go to `Segmenter.fromBytes`. In Kotlin:

```kotlin
val model = context.assets.open("japanese.model").use { it.readBytes() }
Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
    println(segmenter.segment("東京都に住んでいます。").joinToString(" / "))
}
```

```text
東京 / 都 / に / 住ん / で / い / ます / 。
```

In Java:

```java
ByteArrayOutputStream model = new ByteArrayOutputStream();
try (InputStream in = context.getAssets().open("japanese.model")) {
  byte[] buffer = new byte[8192];
  for (int read; (read = in.read(buffer)) >= 0; ) {
    model.write(buffer, 0, read);
  }
}
try (Segmenter segmenter = Segmenter.fromBytes(Language.JAPANESE, model.toByteArray())) {
  System.out.println(String.join(" / ", segmenter.segment("東京都に住んでいます。")));
}
```

With a model that tags (`hasPos()`), `segmentWithPos` gives each token its tag and where it is in the text:

```kotlin
val model = context.assets.open("japanese_pos.model").use { it.readBytes() }
Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
    for (token in segmenter.segmentWithPos("これはテストです。")) {
        println("${token.start()}-${token.end()} ${token.surface()} ${token.pos()}")
    }
}
```

```text
0-2 これ PRON
2-3 は ADP
3-6 テスト NOUN
6-8 です AUX
8-9 。 PUNCT
```

Loading a model takes a while, and segmenting a long text too: do both off the main thread. A `Segmenter` is loaded once and kept as long as the app needs it; `close()` frees it. [`litsea-android/example`](https://github.com/mosuka/litsea/tree/main/litsea-android/example) is an app that shows the words of what one types, in every supported language, and downloads the model of a language when it is first chosen. Its view model loads the model of the language that is chosen, or loads it again when one tries again after a failure, and segments the text each time it changes:

```kotlin
// Loading a model and segmenting a long text take a while: not on the main thread.
viewModelScope.launch(Dispatchers.Default) {
    snapshotFlow { choice }
        .collectLatest { choice ->
            // `use` closes the segmenter when another language is chosen or the app ends.
            load(choice)?.use { segmenter ->
                // The last text alone counts, however fast one types.
                snapshotFlow { text }
                    .conflate()
                    .collect { text ->
                        val start = System.nanoTime()
                        val tokens = segmenter.segmentWithPos(text)
                        choice.state = Result(tokens, System.nanoTime() - start)
                    }
            }
        }
}
```

`Segmenter.open` loads a model from a file of the app, by its `java.nio.file.Path`. The [page of the Java library](java.md#segmentation-and-pos-tagging) has the other methods and the offsets of a `Token`.

### Models from a URL

The Android library does not download: `Segmenter.fromUri` and `loadModel` take a path or a `file://` path, and throw a `LitseaException` of the kind `UNSUPPORTED` for an `http(s)://` URL. Fetch the model with what the app uses for its requests, and pass its bytes to `Segmenter.fromBytes`. The example does so without another library: its [`ModelStore.kt`](https://github.com/mosuka/litsea/blob/main/litsea-android/example/src/main/kotlin/io/github/mosuka/litsea/example/ModelStore.kt) downloads a model of a [release](https://github.com/mosuka/litsea/releases) with `HttpURLConnection`, and keeps it in the cache directory of the app. An app that downloads needs the permission `android.permission.INTERNET`.

## User dictionary

Words that are to be single tokens are options of the methods that load a model:

```kotlin
val options = SegmenterOptions.builder().userWords(listOf("雪だるま", "新幹線")).build()
Segmenter.fromBytes(Language.JAPANESE, model, options).use { segmenter ->
    println(segmenter.segment("雪だるまを作る").joinToString(" / "))
}
```

```text
雪だるま / を / 作る
```

See the [page of the Java library](java.md#user-dictionary) for the tags of the words and the gate.

## Training

The library trains on a device as it does on the desktop, with files of the app, such as those of `filesDir`:

```kotlin
val corpus = File(filesDir, "corpus.txt").toPath()
val features = File(filesDir, "features.txt").toPath()
FeatureExtractor(Language.JAPANESE).extract(corpus, features)
// At most 100 rounds.
Trainer(0.01, 100, features).use { trainer ->
    val metrics = trainer.train(model)
    println("Accuracy: ${metrics.accuracy()}%")
}
```

See the [page of the Java library](java.md#training) for the other trainers and for stopping a training.

## Errors, lifetimes and threads

They are those of the [Java library](java.md#errors). A failure is a `LitseaException`, whose `kind()` tells what failed:

```kotlin
try {
    Segmenter.fromBytes(Language.JAPANESE, model).use { it.segment("これはテストです。") }
} catch (e: LitseaException) {
    println(e.kind())
}
```

An object that is not closed is freed when it is no longer reachable. Android has the `Cleaner` of Java only from API level 33, so this library has one of its own.

## Development

```sh
make test-litsea-android        # the tests on the connected devices and emulators, and the AAR
make lint-litsea-android        # Android lint and Spotless (google-java-format, ktfmt)
make format-litsea-android      # Spotless
make check-docs-litsea-android  # the Javadoc, with its warnings as errors
```

They need what [building from the sources](#from-the-sources) needs, and the tests a device or an emulator of API level 26 or later. The Java sources are those of `litsea-java/src/main/java`, which both libraries compile: they keep to what Android has from API level 26, which Android lint checks. The two classes that differ are in `litsea-java/src/desktop/java` and in `litsea-android/src/main/java`: `NativeLibrary`, which loads the native library, and `Cleaners`.
