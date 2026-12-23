# litsea-android の例

[`litsea-android`](../README_ja.md) を使う小さな Android アプリです（Kotlin）。assets に入れたモデルで `これはテストです。` にタグを付け、テキストの中の位置、トークン、タグを 1 行ずつ表示します。

[English README](README.md)

```text
0-2 これ PRON
2-3 は ADP
3-6 テスト NOUN
6-8 です AUX
8-9 。 PUNCT
```

コードは [`MainActivity.kt`](src/main/kotlin/io/github/mosuka/litsea/example/MainActivity.kt) にあります。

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
     platform-tools platforms/android-37.0 build-tools/37.0.0 ndk/30.0.16248370
   ```

   版は [`litsea-android/build.gradle.kts`](../build.gradle.kts) に書かれているものです。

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

1 行目でアプリをビルドし、接続しているすべての端末にインストールします。2 行目で起動します。アプリの一覧にある「Litsea example」からも起動できます。

アンインストールするには、次を実行します。

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease
```

## 変えてみる

- **テキスト**：`MainActivity.kt` にあります。変えたら、[動かす](#動かす)の 2 つのコマンドをもう一度実行します。アプリが起動したままなら、`am start` の後に `-S` を付けると起動し直します。
- **モデル**：[`build.gradle.kts`](build.gradle.kts) の `copyModel` が、`models/japanese_pos.model` をアプリの assets にコピーします。別の[モデル](../../models)を使うには、ここのファイル名と、`MainActivity.kt` のファイル名と言語を変えます。

## テスト

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease :example:connectedReleaseAndroidTest
```

接続している端末でアプリを起動し、表示された内容を確かめます。終わるとアプリは削除されます。先に `uninstallRelease` を実行するのは、古い Android では、すでに入っているアプリの上にテスト用のアプリをインストールできず、Gradle がテストをしないまま成功で終わるためです。アプリは R8 で縮小した release ビルドなので、ライブラリに含まれる R8 の規則も確かめられます。`make test-litsea-android` では、ライブラリのテストと一緒に実行されます。
