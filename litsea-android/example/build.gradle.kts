// An app that shows what the Android library does, and uses it as an app does:
// R8 shrinks it, with the rules the AAR carries, and example-test/ runs what is
// left of it on a device.

plugins {
    id("com.android.application")
    // Of the version of Kotlin, which AGP brings.
    id("org.jetbrains.kotlin.plugin.compose") version "2.2.10"
}

android {
    namespace = "io.github.mosuka.litsea.example"
    // The libraries of Compose need 37.1. (The library is built with 37.0.)
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    buildToolsVersion = "37.0.0"

    defaultConfig {
        applicationId = "io.github.mosuka.litsea.example"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = rootProject.version.toString()
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            // The key of the debug builds: the app is not distributed.
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures { compose = true }

    lint {
        warningsAsErrors = true
        // New versions of the dependencies are for Dependabot.
        disable += listOf("AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
    }
}

dependencies {
    implementation(rootProject)
    // Of the version of the compiler, which AGP brings.
    implementation(kotlin("stdlib"))
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.1")
}

/** The models of the app, out of the models of the repository. */
abstract class ModelsTask : DefaultTask() {
    @get:InputFiles
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val models: ConfigurableFileCollection

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun copy() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        for (model in models) {
            model.copyTo(output.resolve(model.name))
        }
    }
}

val copyModels =
    tasks.register<ModelsTask>("copyModels") {
        // Those that tag, of every language (Sample.kt names them).
        models.from(fileTree("../../models") { include("*_pos.model") })
    }

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(copyModels, ModelsTask::outputDirectory)
    }
}
