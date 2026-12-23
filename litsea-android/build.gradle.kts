// The Android library (AAR) of Litsea, built from litsea-java: its Java
// sources (litsea-java/src/main/java), and its crate, which cargo-ndk builds
// for each ABI. What differs on Android is in src/main/java.

import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    id("com.android.library") version "9.5.3"
    id("com.diffplug.spotless") version "8.12.0"
    `maven-publish`
}

/** The root of the repository. */
val repository: Directory = layout.projectDirectory.dir("..")

/** The version of the workspace: the native library and the Java library compare theirs. */
val litseaVersion: String =
    providers
        .fileContents(repository.file("Cargo.toml"))
        .asText
        .map { Regex("""(?m)^version = "(.*)"$""").find(it)!!.groupValues[1] }
        .get()

/** The ABIs to build, which `-Plitsea.abis=x86_64` narrows for the tests on an emulator. */
val litseaAbis: List<String> =
    providers.gradleProperty("litsea.abis").getOrElse("arm64-v8a,armeabi-v7a,x86_64,x86").split(",")

val litseaMinSdk = 26

group = "io.github.mosuka"

version = litseaVersion

android {
    namespace = "io.github.mosuka.litsea"
    compileSdk = 37
    buildToolsVersion = "37.0.0"
    ndkVersion = "30.0.16248370"

    defaultConfig {
        minSdk = litseaMinSdk
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") { java.directories.add("../litsea-java/src/main/java") }
        // The files the tests on a device read, which are those of the
        // tests of the other bindings.
        getByName("androidTest") {
            assets.directories.add("../models")
            assets.directories.add("../litsea-wasm/tests")
            assets.directories.add("../litsea-c/tests/corpora")
        }
    }

    lint {
        warningsAsErrors = true
        // New versions of the dependencies are for Dependabot.
        disable += listOf("AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
    }

    publishing { singleVariant("release") { withSourcesJar() } }
}

dependencies {
    // The nullness annotations (@NullMarked, @Nullable).
    api("org.jspecify:jspecify:1.0.1")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    // The Kotlin code of the docs, of the version of the compiler, which AGP brings.
    androidTestImplementation(kotlin("stdlib"))
}

tasks.withType<JavaCompile>().configureEach {
    // `options` warns that the Java of the compiler is newer than 17.
    options.compilerArgs.addAll(listOf("-Xlint:all,-options", "-Werror"))
}

/** Builds the crate litsea-java for each ABI, in the layout of jniLibs. */
abstract class CargoNdkTask @Inject constructor(private val processes: ExecOperations) :
    DefaultTask() {
    @get:Input abstract val abis: ListProperty<String>

    @get:Input abstract val minSdk: Property<Int>

    @get:Input abstract val cargoArguments: ListProperty<String>

    @get:Internal abstract val workspace: DirectoryProperty

    @get:Internal abstract val ndk: DirectoryProperty

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    init {
        // Cargo knows what has changed.
        outputs.upToDateWhen { false }
    }

    @TaskAction
    fun build() {
        val output = outputDirectory.get().asFile
        output.deleteRecursively()
        output.mkdirs()
        processes.exec {
            workingDir = workspace.get().asFile
            environment("ANDROID_NDK_HOME", ndk.get().asFile.path)
            commandLine(
                listOf("cargo", "ndk", "-P", minSdk.get().toString(), "-o", output.path) +
                    abis.get().flatMap { listOf("-t", it) } +
                    listOf("build", "--locked", "-p", "litsea-java", "--no-default-features") +
                    cargoArguments.get(),
            )
        }
    }
}

/** Writes Version.java, from the template of litsea-java, which Maven fills in there. */
abstract class VersionTask : DefaultTask() {
    @get:Input abstract val version: Property<String>

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val templates: DirectoryProperty

    @get:OutputDirectory abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun write() {
        val file = "io/github/mosuka/litsea/Version.java"
        val template = templates.file(file).get().asFile.readText()
        val source = template.replace("\${project.version}", version.get())
        check(source != template) { "$file has no \${project.version} to fill in" }
        outputDirectory.file(file).get().asFile.apply { parentFile.mkdirs() }.writeText(source)
    }
}

val generateVersion =
    tasks.register<VersionTask>("generateVersion") {
        version = litseaVersion
        templates = repository.dir("litsea-java/src/main/java-templates")
    }

androidComponents {
    onVariants { variant ->
        variant.sources.java?.addGeneratedSourceDirectory(
            generateVersion,
            VersionTask::outputDirectory,
        )
        // The library of the tests (debug) has the hooks they call; that of
        // the release does not.
        val name = variant.name.replaceFirstChar { it.uppercase() }
        val cargo =
            tasks.register<CargoNdkTask>("cargoNdk$name") {
                abis = litseaAbis
                minSdk = litseaMinSdk
                cargoArguments =
                    if (variant.buildType == "debug") listOf("--features", "test-hooks")
                    else listOf("--release")
                workspace = repository
                ndk = sdkComponents.ndkDirectory
            }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargo, CargoNdkTask::outputDirectory)
    }
}

// The Javadoc of the public API, whose warnings fail the build, as that of
// litsea-java.
val javadoc =
    tasks.register<Javadoc>("javadoc") {
        source(
            "src/main/java",
            "../litsea-java/src/main/java",
            generateVersion.flatMap { it.outputDirectory },
        )
        classpath = configurations["releaseCompileClasspath"]
        title = "Litsea $litseaVersion for Android"
        (options as StandardJavadocDocletOptions).apply {
            addBooleanOption("Xdoclint:all", true)
            addBooleanOption("Werror", true)
            encoding = "UTF-8"
            source = "17"
        }
    }

val javadocJar =
    tasks.register<Jar>("javadocJar") {
        archiveClassifier = "javadoc"
        from(javadoc)
    }

publishing {
    publications {
        register<MavenPublication>("release") {
            artifactId = "litsea-android"
            afterEvaluate { from(components["release"]) }
            artifact(javadocJar)
            pom {
                name = "Litsea for Android"
                description =
                    "Android binding for Litsea, an extremely compact word segmenter and " +
                        "part-of-speech tagger."
                url = "https://github.com/mosuka/litsea"
                licenses {
                    license {
                        name = "MIT License"
                        url = "https://opensource.org/license/mit"
                    }
                }
                developers {
                    developer {
                        name = "Minoru Osuka"
                        url = "https://github.com/mosuka"
                    }
                }
                scm {
                    connection = "scm:git:https://github.com/mosuka/litsea.git"
                    developerConnection = "scm:git:git@github.com:mosuka/litsea.git"
                    url = "https://github.com/mosuka/litsea"
                }
            }
        }
    }
    // Where a release takes the files from (scripts/package_litsea_android.sh).
    repositories {
        maven {
            name = "build"
            url = uri(layout.buildDirectory.dir("maven"))
        }
    }
}

// The pom says all there is to say of the library.
tasks.withType<GenerateModuleMetadata>().configureEach { enabled = false }

tasks.withType<Test>().configureEach {
    // The pages the test reads.
    inputs.files(
        repository.file("docs/src/bindings/android.md"),
        repository.file("docs/ja/src/bindings/android.md"),
        fileTree("example/src"),
        fileTree("src/androidTest"),
        "README.md",
        "README_ja.md",
    )
    systemProperty("litsea.repository", repository.asFile.path)
}

spotless {
    kotlin {
        target("src/*/kotlin/**/*.kt", "example/src/*/kotlin/**/*.kt")
        ktfmt().kotlinlangStyle()
    }
    kotlinGradle {
        target("*.gradle.kts", "example/*.gradle.kts", "example-test/*.gradle.kts")
        ktfmt().kotlinlangStyle()
    }
    java {
        target("src/*/java/**/*.java", "example-test/src/*/java/**/*.java")
        googleJavaFormat("2.0.0")
    }
}
