#!/usr/bin/env bash
#
# Checks that a Java program uses the jar of litsea-java as the page of the
# binding says (#368): the jar is made with the native library of this
# machine, or is one already made, a Maven project of its own adds it, and
# the example loads the library from the jar and segments.
#
# Usage:
#   scripts/check_litsea_java_package.sh <library>
#
# Examples:
#   scripts/check_litsea_java_package.sh target/debug/liblitsea_java.so
#   scripts/check_litsea_java_package.sh packages/maven/litsea-1.2.3.jar
#
# <library> is the native library of litsea-java built for the system this
# machine runs (scripts/test_litsea_java.sh passes the one of the tests), or
# a directory of the libraries of the platforms, <os>-<arch>/<library>, which
# must have the one of this machine: the jar carries them all. Or it is a jar
# already made (.jar), the one a release publishes
# (scripts/package_litsea_native.sh), of the version of litsea-java/pom.xml,
# which must carry the library of this machine: it is checked as it is, and
# not made again.
#
# The program is the example of the page (litsea-java/examples/segment/
# Segment.java), which segments the text in its source with a model of the
# repository: Java on Windows reads the arguments of a command line in the
# code page of the system, which may not have Japanese.
#
# The jar carries the library in io/github/mosuka/litsea/native/<os>-<arch>/,
# and the program runs with nothing set: the Java library copies the library
# out of the jar and loads it. Then the program runs with the settings that
# name a library of one's own: with a file that is not there it must fail and
# name the file, and with the library it must run.
#
# The jar is installed in a local repository of its own, which reads the
# other artifacts from the local repository of the user (~/.m2/repository)
# and writes nothing there.
#
# Needs Java 21 or later (and its jar command); the Maven Wrapper of
# litsea-java fetches Maven.
# Runs from the workspace root, on Linux, on macOS and on Windows (Git Bash).

set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $(basename "$0") <library>" >&2
  exit 1
fi

library=$1
if [ ! -f "$library" ] && [ ! -d "$library" ]; then
  echo "error: $library is neither a library, a directory of libraries nor a jar" >&2
  exit 1
fi
built=false
[[ "$library" == *.jar ]] && built=true

case "$(uname -s)" in
Linux) system=linux name=liblitsea_java.so ;;
Darwin) system=macos name=liblitsea_java.dylib ;;
MINGW* | MSYS* | CYGWIN*) system=windows name=litsea_java.dll ;;
*)
  echo "error: the jar of litsea-java has no library for $(uname -s)" >&2
  exit 1
  ;;
esac
case "$(uname -m)" in
x86_64 | amd64) arch=x86_64 ;;
aarch64 | arm64) arch=aarch64 ;;
*)
  echo "error: the jar of litsea-java has no library for $(uname -m)" >&2
  exit 1
  ;;
esac
platform="$system-$arch"

# The path is read before the directory changes: it may be relative.
library="$(cd "$(dirname "$library")" && (pwd -W 2>/dev/null || pwd))/$(basename "$library")"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/java-package-check"
user_repository="$HOME/.m2/repository"
if command -v cygpath > /dev/null 2>&1; then
  user_repository="$(cygpath -m "$user_repository")"
fi

rm -rf "$work"
mkdir -p "$work/native/$platform" "$work/program/src/main/java"
if [ "$built" = true ]; then
  # The libraries the jar carries, out of it.
  jar="$library"
  mkdir -p "$work/unpacked"
  (cd "$work/unpacked" && jar xf "$jar" io/github/mosuka/litsea/native)
  if [ -d "$work/unpacked/io/github/mosuka/litsea/native" ]; then
    cp -R "$work/unpacked/io/github/mosuka/litsea/native/." "$work/native/"
  fi
elif [ -d "$library" ]; then
  cp -R "$library"/. "$work/native/"
else
  cp "$library" "$work/native/$platform/$name"
fi
# The library of this machine, which the settings of a library of one's own
# name below.
library="$work/native/$platform/$name"
if [ ! -f "$library" ]; then
  find "$work/native"
  echo "error: there is no library for $platform" >&2
  exit 1
fi

# Maven with the local repository of the check, which reads what it lacks
# from that of the user first.
maven() { # <directory> <arguments>...
  local directory=$1
  shift
  (cd "$directory" && "$root/litsea-java/mvnw" -B -ntp \
    -Dmaven.repo.local="$work/repository" -Dmaven.repo.local.tail="$user_repository" "$@")
}

# The Maven Wrapper downloads Maven once, without retrying: a failed download
# fails the build. Maven is fetched first, with a few attempts.
scripts/fetch_maven.sh

# ── The jar ─────────────────────────────────────────────────────────────────
version="$(sed -n 's:^  <version>\(.*\)</version>$:\1:p' litsea-java/pom.xml | head -1)"
if [ "$built" = true ]; then
  # Installed below with the pom of the sources: the jar is of that version.
  if [ "$(basename "$jar")" != "litsea-$version.jar" ]; then
    echo "error: $jar is not the jar of litsea $version, the version of litsea-java/pom.xml" >&2
    exit 1
  fi
else
  maven litsea-java clean package -DskipTests -Dlitsea.native.dir="$work/native" \
    > "$work/package.log" 2>&1 || {
    cat "$work/package.log"
    echo "error: the jar was not made" >&2
    exit 1
  }
  jar="$root/litsea-java/target/litsea-$version.jar"
fi
if [ ! -f "$jar" ]; then
  echo "error: there is no $jar" >&2
  exit 1
fi

# The entries of the jar: the classes, the library of each platform of the
# native directory, and the manifest with the name of the module; nothing of
# the tests.
entries="$(jar tf "$jar" | tr -d '\r')"
expected=(io/github/mosuka/litsea/Litsea.class io/github/mosuka/litsea/Version.class)
while IFS= read -r file; do
  expected+=("io/github/mosuka/litsea/native/${file#"$work/native/"}")
done < <(find "$work/native" -type f | sort)
for entry in "${expected[@]}"; do
  if ! grep -qx "$entry" <<< "$entries"; then
    echo "$entries"
    echo "error: the jar has no $entry" >&2
    exit 1
  fi
done
if grep -q 'Test\|LoadProbe\|HeldObject' <<< "$entries"; then
  echo "$entries"
  echo "error: the jar has classes of the tests" >&2
  exit 1
fi
mkdir -p "$work/manifest"
(cd "$work/manifest" && jar xf "$jar" META-INF/MANIFEST.MF)
manifest="$(tr -d '\r' < "$work/manifest/META-INF/MANIFEST.MF")"
if ! grep -qx 'Automatic-Module-Name: io.github.mosuka.litsea' <<< "$manifest"; then
  echo "$manifest"
  echo "error: the manifest of the jar names no module io.github.mosuka.litsea" >&2
  exit 1
fi
echo "--- the jar litsea-$version has the libraries of $(find "$work/native" -type f | wc -l | tr -d ' ') platforms ---"

maven litsea-java org.apache.maven.plugins:maven-install-plugin:3.2.0:install-file \
  -Dfile="$jar" -DpomFile="$root/litsea-java/pom.xml" > "$work/install.log" 2>&1 || {
  cat "$work/install.log"
  echo "error: the jar was not installed in $work/repository" >&2
  exit 1
}

# ── The program of its own ──────────────────────────────────────────────────
# A project that adds io.github.mosuka:litsea, as the page shows it; Maven
# copies its dependencies, and `java` runs it as a program is run, with the
# native access enabled.
cat > "$work/program/pom.xml" <<XML
<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>check</groupId>
  <artifactId>check-java</artifactId>
  <version>1.0.0</version>
  <properties>
    <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    <maven.compiler.release>21</maven.compiler.release>
  </properties>
  <dependencies>
    <dependency>
      <groupId>io.github.mosuka</groupId>
      <artifactId>litsea</artifactId>
      <version>$version</version>
    </dependency>
  </dependencies>
  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-dependency-plugin</artifactId>
        <version>3.11.0</version>
      </plugin>
    </plugins>
  </build>
</project>
XML
cp litsea-java/examples/segment/Segment.java "$work/program/src/main/java/"
# The settings of Maven for litsea-java, which are read from the directory of
# the project: Maven asks again when Maven Central refuses a request.
mkdir -p "$work/program/.mvn"
cp litsea-java/.mvn/maven.config "$work/program/.mvn/"
maven "$work/program" package dependency:copy-dependencies > "$work/program.log" 2>&1 || {
  cat "$work/program.log"
  echo "error: the example did not build with the jar" >&2
  exit 1
}

classpath_separator=":"
[ "$system" = windows ] && classpath_separator=";"
classpath="$work/program/target/classes$classpath_separator$work/program/target/dependency/*"
model="$root/models/japanese_pos.model"

# Runs the example with the model, with LITSEA_JAVA_LIBRARY_FILE set to a
# value (none when it is empty) and the arguments of the JVM given, and
# prints what it printed, the standard error with it. The standard output is
# UTF-8, which the console of Windows may not be by default.
run() { # <LITSEA_JAVA_LIBRARY_FILE> <jvm arguments>...
  local variable=$1
  shift
  local environment=(env -u LITSEA_JAVA_LIBRARY_FILE)
  [ -n "$variable" ] && environment=(env LITSEA_JAVA_LIBRARY_FILE="$variable")
  "${environment[@]}" java --enable-native-access=ALL-UNNAMED -Dstdout.encoding=UTF-8 "$@" \
    -Dio.github.mosuka.litsea.library.dir="$work/extracted" -cp "$classpath" Segment \
    japanese "$model" 2>&1 | tr -d '\r'
}

# What the example prints for the text of its source with the model, as the
# page shows it, and nothing else (no warning of the JVM).
tab="$(printf '\t')"
expected_tokens="0-2${tab}これ${tab}PRON
2-3${tab}は${tab}ADP
3-6${tab}テスト${tab}NOUN
6-8${tab}です${tab}AUX
8-9${tab}。${tab}PUNCT"

# The library of the jar, with nothing set.
printed="$(run "" || true)"
if [ "$printed" != "$expected_tokens" ]; then
  echo "$printed"
  echo "error: the example did not print the tokens with their tags alone" >&2
  exit 1
fi
copies="$(find "$work/extracted" -name "$name" | wc -l | tr -d ' ')"
if [ "$copies" != "1" ]; then
  find "$work/extracted"
  echo "error: the library was copied out of the jar $copies times, not once" >&2
  exit 1
fi
echo "--- the example added the jar, loaded its library and segmented ---"

# Again: the copy is used again, not written anew.
copy="$(find "$work/extracted" -name "$name")"
touch -t 200001010000 "$copy"
printed="$(run "" || true)"
if [ "$printed" != "$expected_tokens" ] || [ -n "$(find "$copy" -newer "$jar")" ]; then
  echo "$printed"
  ls -la "$(dirname "$copy")"
  echo "error: the second run did not load the copy of the first" >&2
  exit 1
fi
echo "--- a second run loaded the same copy ---"

# A library of one's own: a file that is not there is an error that names
# it, by the system property and by the environment variable, and the
# library given runs.
missing="$work/no-such-library"
for printed in "$(run "" -Dio.github.mosuka.litsea.library.file="$missing" || true)" \
  "$(run "$missing" || true)"; do
  if [ "$printed" = "$expected_tokens" ] || ! grep -q "no-such-library" <<< "$printed"; then
    echo "$printed"
    echo "error: with a setting naming a file that is not there, the example did not fail naming it" >&2
    exit 1
  fi
done
for printed in "$(run "" -Dio.github.mosuka.litsea.library.file="$library" || true)" \
  "$(run "$library" || true)"; do
  if [ "$printed" != "$expected_tokens" ]; then
    echo "$printed"
    echo "error: the example did not run with a setting naming the library" >&2
    exit 1
  fi
done
echo "--- io.github.mosuka.litsea.library.file and LITSEA_JAVA_LIBRARY_FILE choose the library ---"
