// The tests of the example (example/), in an app of their own: they drive the
// app from outside, as one who uses it does, so that it is tested as R8 left
// it. (Tests in the process of an app share its libraries, and would need rules
// that keep what R8 removes.)

plugins { id("com.android.test") }

android {
    namespace = "io.github.mosuka.litsea.example.test"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    targetProjectPath = ":example"
    experimentalProperties["android.experimental.self-instrumenting"] = true

    defaultConfig {
        minSdk = 26
        targetSdk = 37
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // The release build of the app is the one that R8 shrinks.
    buildTypes { create("release") { signingConfig = signingConfigs.getByName("debug") } }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.test:runner:1.7.0")
    implementation("androidx.test.ext:junit:1.3.0")
    implementation("androidx.test.uiautomator:uiautomator:2.4.1")
}
