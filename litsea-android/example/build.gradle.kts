// An app that uses the Android library as an app does: R8 shrinks it, with the
// rules the AAR carries, and the test runs what is left of it on a device.

plugins { id("com.android.application") }

android {
    namespace = "io.github.mosuka.litsea.example"
    compileSdk = 37
    buildToolsVersion = "37.0.0"

    defaultConfig {
        applicationId = "io.github.mosuka.litsea.example"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = rootProject.version.toString()
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "rules.pro")
            testProguardFiles("test-rules.pro")
            // The key of the debug builds: the app is for the test alone.
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    testBuildType = "release"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    lint {
        warningsAsErrors = true
        // New versions of the dependencies are for Dependabot; the app has no
        // icon, as it is not for a launcher.
        disable +=
            listOf(
                "AndroidGradlePluginVersion",
                "GradleDependency",
                "NewerVersionAvailable",
                "MissingApplicationIcon",
            )
    }
}

dependencies {
    implementation(rootProject)
    // Of the version of the compiler, which AGP brings.
    implementation(kotlin("stdlib"))
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
}

/** The model of the app, out of the models of the repository. */
abstract class ModelTask : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NAME_ONLY)
    abstract val model: RegularFileProperty

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun copy() {
        val file = model.get().asFile
        file.copyTo(outputDirectory.file(file.name).get().asFile, overwrite = true)
    }
}

val copyModel =
    tasks.register<ModelTask>("copyModel") {
        model = layout.projectDirectory.file("../../models/japanese_pos.model")
    }

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(copyModel, ModelTask::outputDirectory)
    }
}
