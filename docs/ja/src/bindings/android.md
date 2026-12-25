# Android

`litsea-android` は、Android アプリ（Kotlin・Java）向けの [Java ライブラリ](java.md)です。`litsea-java` のソースから作る AAR で、同じパッケージ（`io.github.mosuka.litsea`）の同じクラスと、Android 向けにビルドしたネイティブライブラリを含みます。**Android 8.0（API レベル 26）以降**が必要です。

実験的なもので、Litsea のマイナーバージョンで変わることがあります。

## インストール

ライブラリは `io.github.mosuka:litsea-android` で、Maven Central にあります。アプリの `build.gradle.kts` に次のように追加します。

```kotlin
dependencies {
    implementation("io.github.mosuka:litsea-android:0.20.0")
}
```

アプリでは `io.github.mosuka:litsea` ではなく、こちらを使ってください。`io.github.mosuka:litsea` の jar のネイティブライブラリは、Linux・macOS・Windows 向けです。

AAR は、ABI ごとのネイティブライブラリ（`arm64-v8a`、`armeabi-v7a`、`x86_64`、`x86`。それぞれ 1.0〜1.6 MB）を含みます。Android App Bundle で配布すると、端末にはその端末の ABI のものだけが届きます。64 ビットのライブラリは、16 KB のメモリページに対応しています。

アプリは R8 で縮小できます。ネイティブライブラリが必要とするものを残す規則は AAR に含まれているので、アプリに規則を足す必要はありません。

### ソースから

リポジトリのチェックアウトで AAR を作ることもできます。Rust ツールチェーン（1.87 以降）、JDK（17 以降）、Android SDK（`ANDROID_HOME`）が必要です。SDK には、`litsea-android/build.gradle.kts` に書かれた platform・build tools・NDK を入れておきます。

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
cd litsea-android
./gradlew publishToMavenLocal
```

リポジトリに `mavenLocal()` を加えたアプリに、上と同じように追加します。版は `Cargo.toml` のものです。

## モデルの入手

AAR にモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリからダウンロードし（[事前学習済みモデル](../pre-trained-models.md)を参照）、アプリの assets（`src/main/assets/`）に入れるか、アプリで取得してください。モデルの種別はファイルから判定するので、フラグは不要です。読み込んだモデルの種別は `hasPos()` で分かります。

## 分割と品詞タグ付け

assets はファイルではないので、バイト列を `Segmenter.fromBytes` に渡します。Kotlin では次のとおりです。

```kotlin
val model = context.assets.open("japanese.model").use { it.readBytes() }
Segmenter.fromBytes(Language.JAPANESE, model).use { segmenter ->
    println(segmenter.segment("東京都に住んでいます。").joinToString(" / "))
}
```

```text
東京 / 都 / に / 住ん / で / い / ます / 。
```

Java では次のとおりです。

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

タグ付けできるモデル（`hasPos()`）では、`segmentWithPos` が各トークンのタグとテキストの中の位置を返します。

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

モデルの読み込みと長いテキストの分割には時間がかかるので、メインスレッドの外で行ってください。`Segmenter` は 1 回だけ読み込み、使う間は保持します。`close()` で解放します。[`litsea-android/example`](https://github.com/mosuka/litsea/tree/main/litsea-android/example) は、対応するすべての言語のテキストを、入力するそばから単語に分けて表示するアプリです。モデルは、その言語を初めて選んだときにダウンロードします。ViewModel は、選ばれた言語のモデルを読み込み（失敗の後に再試行したときは読み込み直し）、テキストが変わるたびに分割します。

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

`Segmenter.open` は、アプリのファイルのモデルを `java.nio.file.Path` で読み込みます。ほかのメソッドと `Token` のオフセットは、[Java ライブラリのページ](java.md#分割と品詞タグ付け)にあります。

### URL のモデル

Android のライブラリはダウンロードをしません。`Segmenter.fromUri` と `loadModel` が受け取るのはパスと `file://` パスで、`http(s)://` URL を渡すと、種別が `UNSUPPORTED` の `LitseaException` を投げます。モデルはアプリの通信の仕組みで取得し、バイト列を `Segmenter.fromBytes` に渡してください。サンプルアプリの [`ModelStore.kt`](https://github.com/mosuka/litsea/blob/main/litsea-android/example/src/main/kotlin/io/github/mosuka/litsea/example/ModelStore.kt) は、ほかのライブラリを使わずにこれを行う例です。[リリース](https://github.com/mosuka/litsea/releases)のモデルを `HttpURLConnection` でダウンロードし、アプリのキャッシュディレクトリに保存します。ダウンロードするアプリには、権限 `android.permission.INTERNET` が必要です。

## ユーザー辞書

1 つのトークンにしたい語は、モデルを読み込むメソッドのオプションで渡します。

```kotlin
val options = SegmenterOptions.builder().userWords(listOf("雪だるま", "新幹線")).build()
Segmenter.fromBytes(Language.JAPANESE, model, options).use { segmenter ->
    println(segmenter.segment("雪だるまを作る").joinToString(" / "))
}
```

```text
雪だるま / を / 作る
```

語のタグと gate は、[Java ライブラリのページ](java.md#ユーザー辞書)を参照してください。

## 学習

端末の上でも、PC と同じように学習できます。ファイルは `filesDir` などのアプリのファイルを使います。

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

ほかのトレーナーと学習の止め方は、[Java ライブラリのページ](java.md#学習)を参照してください。

## エラー・寿命・スレッド

どれも [Java ライブラリ](java.md#エラー)と同じです。失敗は `LitseaException` で、何が失敗したかは `kind()` で分かります。

```kotlin
try {
    Segmenter.fromBytes(Language.JAPANESE, model).use { it.segment("これはテストです。") }
} catch (e: LitseaException) {
    println(e.kind())
}
```

close しなかったオブジェクトは、参照されなくなると解放されます。Java の `Cleaner` は Android では API レベル 33 からしか使えないので、このライブラリは独自のものを使います。

## 開発

```sh
make test-litsea-android        # 接続した端末とエミュレーターでのテスト、AAR の確認
make lint-litsea-android        # Android lint と Spotless（google-java-format、ktfmt）
make format-litsea-android      # Spotless
make check-docs-litsea-android  # Javadoc（警告をエラーとして扱う）
```

[ソースからのビルド](#ソースから)と同じものが必要です。テストには、API レベル 26 以降の端末かエミュレーターも必要です。Java のソースは `litsea-java/src/main/java` で、2 つのライブラリの両方がコンパイルします。使えるのは Android の API レベル 26 にあるものだけで、Android lint が確かめます。異なる 2 つのクラスは `litsea-java/src/desktop/java` と `litsea-android/src/main/java` にあり、ネイティブライブラリを読み込む `NativeLibrary` と、`Cleaners` です。
