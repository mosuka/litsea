# What the native library finds by its name when it is loaded (JNI_OnLoad of
# litsea-java/src/lib.rs). R8 applies these rules to an app that uses the
# library: without them it renames or removes the classes, and the library
# does not load.
-keep class io.github.mosuka.litsea.Native { native <methods>; }
-keep class io.github.mosuka.litsea.LitseaException { <init>(int, java.lang.String); }
-keep class io.github.mosuka.litsea.Version { static java.lang.String VERSION; }
