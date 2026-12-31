# litsea-android example

An app, in Kotlin with Jetpack Compose, that shows what [`litsea-android`](../README.md) does: it splits what you type into words and tags them, on the device, in every language of Litsea.

[日本語のREADME](README_ja.md)

| Light theme | Dark theme |
|-------------|------------|
| ![The app in the light theme, with a Japanese sentence split into coloured words](screenshots/light.png) | ![The app in the dark theme, with an English sentence, and a card about the word that is tapped](screenshots/dark.png) |

- Choose a language: the app shows a sentence. It downloads the model of the language the first time, and keeps it on the device.
- Type a text: its words follow as you type. A word has the colour of its kind and the name of its [tag](https://universaldependencies.org/u/pos/).
- Tap a word: a card says what the tag means, and where the word is in the text, in characters and in bytes.

The number of tokens is that of the words shown, and the time is that of the call to the library. The texts of the app are in English and in Japanese, as the device is.

## What you need

- A Rust toolchain (1.101 or later) and a JDK (17 or later).
- The Android SDK, with its [command-line tools](https://developer.android.com/studio#command-line-tools-only) in `cmdline-tools/latest`, and `ANDROID_HOME` set to its directory.
- An Android device or an emulator of Android 8.0 (API level 26) or later.

The app is built with the library of this repository, not with the one on Maven Central, so the native library is built too.

## Set up

Run the commands of this page in the root of the repository.

1. Install the packages of the SDK that the build uses. It asks you to accept the license of the SDK.

   ```sh
   "$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install \
     platform-tools platforms/android-37.0 platforms/android-37.1 \
     build-tools/37.0.0 ndk/30.0.16248370
   ```

   The versions are those that [`litsea-android/build.gradle.kts`](../build.gradle.kts) names, and the platform 37.1 is the one that [the app](build.gradle.kts) is built with.

2. Install the Rust targets of Android, and cargo-ndk, which builds the native library:

   ```sh
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
   cargo install cargo-ndk --version 4.1.2 --locked
   ```

3. Connect a device with [USB debugging](https://developer.android.com/studio/debug/dev-options) on, or start an emulator. To make an emulator:

   ```sh
   "$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install \
     emulator "system-images/android-37.0/google_apis_ps16k/x86_64"
   "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n litsea-example \
     -k "system-images;android-37.0;google_apis_ps16k;x86_64"
   "$ANDROID_HOME/emulator/emulator" -avd litsea-example
   ```

   Press Enter when `avdmanager` asks about a hardware profile. On a Mac with Apple silicon, use `arm64-v8a` in place of `x86_64`. The emulator keeps its terminal: go on in another one.

4. See that the device is there, with `device` beside its name:

   ```sh
   "$ANDROID_HOME/platform-tools/adb" devices
   ```

## Run

```sh
litsea-android/gradlew -p litsea-android :example:installRelease
"$ANDROID_HOME/platform-tools/adb" shell am start -n io.github.mosuka.litsea.example/.MainActivity
```

The first command builds the app and installs it on every connected device; the second starts it. It is also in the list of apps, as "Litsea".

To remove it:

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease
```

## The code

| File | What it has |
|------|-------------|
| [`DemoViewModel.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoViewModel.kt) | The use of Litsea: loads the model of a language and segments the text, off the main thread |
| [`ModelStore.kt`](src/main/kotlin/io/github/mosuka/litsea/example/ModelStore.kt) | The models: downloads each when it is first needed, and keeps it |
| [`Sample.kt`](src/main/kotlin/io/github/mosuka/litsea/example/Sample.kt) | The languages, their models and the sentences to start with |
| [`DemoScreen.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoScreen.kt) | The screen |
| [`DemoTheme.kt`](src/main/kotlin/io/github/mosuka/litsea/example/DemoTheme.kt) | The colours, and the names of the tags |

After a change, run the two commands of [Run](#run) again, with `-S` after `am start` to restart the app when it is running.

## The models

The app has no models in it. It downloads them from the [release](https://github.com/mosuka/litsea/releases) of the version of Litsea it is built with, and keeps them in its cache directory, where Android may remove them when it needs the space. A language that is newer than that release has no model there yet, and the app says so. The sources can also be ahead of that release in the format of the models or the names of their files: when the app finds no model, or cannot load what it downloads, build it with the models of the repository.

`-Plitsea.modelsUrl=<URL>` builds the app with another place, where the files have the names they have in `models/`, such as `<URL>/japanese_pos.model`. To use the [models](../../models) of the repository, serve them on your machine:

```sh
python3 -m http.server --bind localhost --directory models 8000
```

In another terminal, let the device reach that server as its own `localhost`, and install the app built for it:

```sh
"$ANDROID_HOME/platform-tools/adb" reverse tcp:8000 tcp:8000
litsea-android/gradlew -p litsea-android -Plitsea.modelsUrl=http://localhost:8000 :example:installRelease
```

The app allows a URL without TLS only for `localhost` ([`network_security_config.xml`](src/main/res/xml/network_security_config.xml)). It keeps the models it already has when only the URL changes: `adb shell pm clear io.github.mosuka.litsea.example` removes them.

## Test

```sh
litsea-android/gradlew -p litsea-android -Plitsea.modelsUrl=http://localhost:8765 :example:uninstallRelease :example-test:uninstallRelease :example-test:connectedReleaseAndroidTest
```

The tests are an app of their own, [`example-test`](../example-test), which uses the example as a person does, on the connected devices. The example is a release build that R8 shrinks, with the rules that the library carries and none of its own, so the tests check those rules too. The app of the tests serves the models to the example, on the device, at the URL of the command, so that a test can also make a download fail. The two `uninstallRelease` come first because older versions of Android do not install an app over one that is there, and Gradle then ends with success without a test. `make test-litsea-android` runs them with the tests of the library.
