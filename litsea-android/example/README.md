# litsea-android example

A small Android app in Kotlin that uses [`litsea-android`](../README.md). It tags the text `これはテストです。` with a model it carries in its assets, and shows a line for each token: where it is in the text, the token and its tag.

[日本語のREADME](README_ja.md)

```text
0-2 これ PRON
2-3 は ADP
3-6 テスト NOUN
6-8 です AUX
8-9 。 PUNCT
```

The code is in [`MainActivity.kt`](src/main/kotlin/io/github/mosuka/litsea/example/MainActivity.kt).

## What you need

- A Rust toolchain (1.87 or later) and a JDK (17 or later).
- The Android SDK, with its [command-line tools](https://developer.android.com/studio#command-line-tools-only) in `cmdline-tools/latest`, and `ANDROID_HOME` set to its directory.
- An Android device or an emulator of Android 8.0 (API level 26) or later.

The app is built with the library of this repository, not with the one on Maven Central, so the native library is built too.

## Set up

Run the commands of this page in the root of the repository.

1. Install the packages of the SDK that the build uses. It asks you to accept the license of the SDK.

   ```sh
   "$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install \
     platform-tools platforms/android-37.0 build-tools/37.0.0 ndk/30.0.16248370
   ```

   The versions are those that [`litsea-android/build.gradle.kts`](../build.gradle.kts) names.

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

The first command builds the app and installs it on every connected device; the second starts it. It is also in the list of apps, as "Litsea example".

To remove it:

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease
```

## Change it

- **The text**: it is in `MainActivity.kt`. Run the two commands of [Run](#run) again after a change, with `-S` after `am start` to restart an app that is running.
- **The model**: `copyModel` in [`build.gradle.kts`](build.gradle.kts) copies `models/japanese_pos.model` to the assets of the app. Name another [model](../../models) there, and the same file and its language in `MainActivity.kt`.

## Test

```sh
litsea-android/gradlew -p litsea-android :example:uninstallRelease :example:connectedReleaseAndroidTest
```

The test starts the app on the connected devices and reads what it shows, and removes the app when it ends. `uninstallRelease` comes first because older versions of Android do not install the app of the test over one that is there, and Gradle then ends with success without a test. The app is a release build that R8 shrinks, so the test also checks the R8 rules that the library carries. `make test-litsea-android` runs it with the tests of the library.
