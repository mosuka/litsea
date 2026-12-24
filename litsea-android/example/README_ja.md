# litsea-android の例

[`litsea-android`](../README_ja.md) でできることを見せるアプリです（Kotlin、Jetpack Compose）。入力したテキストを、Litsea が対応する 10 言語で単語に分け、品詞を付けて表示します。処理はすべて端末の中で行います。

[English README](README.md)

| 明るいテーマ | 暗いテーマ |
|-------------|-----------|
| ![日本語の文が、色の付いた単語に分かれている](screenshots/light.png) | ![英語の文と、タップした単語の説明が出ている](screenshots/dark.png) |

- 言語を選ぶと、そのモデルを読み込み、見本の文を表示します。
- テキストを入力すると、そのつど単語に分けます。単語は種類ごとに色が付き、[品詞タグ](https://universaldependencies.org/u/pos/)の名前が出ます。
- 単語をタップすると、タグの意味と、テキストの中の位置（文字数とバイト数）を表示します。

トークン数は表示している単語の数、時間はライブラリの呼び出しにかかった時間です。画面の文言は、端末の言語に合わせて英語か日本語になります。

## 必要なもの

- Rust ツールチェーン（1.87 以降）と JDK（17 以降）
- Android SDK。[コマンドラインツール](https://developer.android.com/studio#command-line-tools-only)を `cmdline-tools/latest` に置き、`ANDROID_HOME` に SDK のディレクトリを設定します
- Android 8.0（API レベル 26）以降の端末かエミュレーター

アプリは Maven Central のものではなく、このリポジトリのライブラリを使ってビルドします。そのため、ネイティブライブラリも一緒にビルドします。

## 準備

このページのコマンドは、リポジトリのルートで実行します。

1. ビルドに使う SDK のパッケージをインストールします。途中で SDK のライセンスへの同意を求められます。

   ```sh
   "$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install \
     platform-tools platforms/android-37.0 platforms/android-37.1 \
     build-tools/37.0.0 ndk/30.0.16248370
   ```

   版は [`litsea-android/build.gradle.kts`](../build.gradle.kts) に書かれているものです。プラットフォーム 37.1 は、[アプリ](build.gradle.kts)のビルドに使います。

2. Rust の Android 向けターゲットと、ネイティブライブラリをビルドする cargo-ndk をインストールします。

   ```sh
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
   cargo install cargo-ndk --version 4.1.2 --locked
   ```

3. [USB デバッグ](https://developer.android.com/studio/debug/dev-options)を有効にした端末を接続するか、エミュレーターを起動します。エミュレーターは次のように作ります。

   ```sh
   "$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install \
     emulator "system-images/android-37.0/google_apis_ps16k/x86_64"
   "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n litsea-example \
     -k "system-images;android-37.0;google_apis_ps16k;x86_64"
   "$ANDROID_HOME/emulator/emulator" -avd litsea-example
   ```

   `avdmanager` がハードウェアプロファイルについて尋ねたら、そのまま Enter を押します。Apple シリコンの Mac では、`x86_64` の代わりに `arm64-v8a` を使います。エミュレーターは起動したターミナルを使い続けるので、続きは別のターミナルで行います。

4. 端末が見えていることを確かめます。名前の横に `device` と表示されます。

   ```sh
   "$ANDROID_HOME/platform-tools/adb" devices
   ```

## 動かす

```sh
litsea-android/gradlew -p litsea-android :example:installRelease
"$ANDROID_HOME/platform-tools/adb" shell am start -n io.github.mosuka.litsea.example/.MainActivity
```

1 行目でアプリをビルドし、接続しているすべての端末にインストールします。2 行目で起動します。アプリの一覧にある「Litsea」からも起動できます。

アンインストールするには、次を実行します。

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease
```

## コード

| ファイル | 内容 |
|---------|------|
| [`DemoViewModel.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoViewModel.kt) | Litsea を使う部分。メインスレッドの外で、言語のモデルを読み込み、テキストを分割する |
| [`Sample.kt`](src/main/kotlin/io/github/mosuka/litsea/example/Sample.kt) | 言語ごとのモデルと見本の文 |
| [`DemoScreen.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoScreen.kt) | 画面 |
| [`DemoTheme.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoTheme.kt) | 色と、品詞タグの名前 |

品詞タグ付けの[モデル](../../models)は、ビルドのときにアプリの assets にコピーします（[`build.gradle.kts`](build.gradle.kts) の `copyModels`）。1 つの言語だけのアプリなら、モデルは 1 つで足ります。コードを変えたら、[動かす](#動かす)の 2 つのコマンドをもう一度実行します。アプリが起動したままなら、`am start` の後に `-S` を付けると起動し直します。

## テスト

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease :example-test:uninstallRelease :example-test:connectedReleaseAndroidTest
```

テストは [`example-test`](../example-test) という別のアプリで、接続している端末で、人が使うのと同じようにこのアプリを操作します。このアプリは R8 で縮小した release ビルドで、規則はライブラリに含まれるものだけを使います。そのため、ライブラリの規則も一緒に確かめられます。先に 2 つの `uninstallRelease` を実行するのは、古い Android では、入っているアプリの上にインストールできず、Gradle がテストをしないまま成功で終わるためです。`make test-litsea-android` では、ライブラリのテストと一緒に実行されます。
