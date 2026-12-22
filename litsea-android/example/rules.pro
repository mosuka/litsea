# For the test alone: androidx.test runs in the process of the app and uses the
# standard library of Kotlin that the app has, all of it. An app needs no rule
# of its own for Litsea: the AAR carries them.
-keep class kotlin.** { *; }
-dontwarn kotlin.**
