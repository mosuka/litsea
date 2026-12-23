// The Android library of Litsea (io.github.mosuka:litsea-android), an app that
// uses it (example/), and the tests of that app (example-test/).

pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "litsea-android"

include(":example", ":example-test")
