#!/usr/bin/env bash
#
# Makes the packages a release publishes from the native libraries of its
# targets (#369): the NuGet package Litsea, with the library of the C API of
# each target, and the jar of litsea-java, with the JNI library of each
# target, with the jars of its sources and its Javadoc and its pom.
#
# Usage:
#   scripts/package_litsea_native.sh <native dir> <output dir> [<target>...]
#
# Example:
#   scripts/package_litsea_native.sh native packages
#
# <native dir> has what scripts/build_litsea_native.sh wrote for each target
# (release.yml merges the artifacts of build-native there):
#
#   litsea-c-<target>-<version>.zip
#   java/<os>-<arch>/<JNI library>
#
# The targets are those given, by default the six of a release; each must be
# there, and the packages carry them and nothing else. Writes in <output dir>:
#
#   nuget/Litsea.<version>.nupkg, nuget/Litsea.<version>.snupkg
#   maven/litsea-<version>.jar, -sources.jar, -javadoc.jar, .pom
#
# where <version> is that of litsea-dotnet/src/Litsea/Litsea.csproj and of
# litsea-java/pom.xml, which scripts/bump_up_version.sh writes.
#
# Needs the .NET SDK 10 or later, Java 21 or later, and Python 3 to read the
# zip files; the Maven Wrapper of litsea-java fetches Maven. Runs from
# anywhere in the repository, on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   DOTNET  The dotnet command. Default: dotnet.

set -euo pipefail

if [ "$#" -lt 2 ]; then
  echo "Usage: $(basename "$0") <native dir> <output dir> [<target>...]" >&2
  exit 1
fi
native=$1
out=$2
shift 2
targets=("$@")
if [ "${#targets[@]}" -eq 0 ]; then
  targets=(x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-apple-darwin
    aarch64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc)
fi
dotnet="${DOTNET:-dotnet}"

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

if [ ! -d "$native" ]; then
  echo "error: $native is not a directory" >&2
  exit 1
fi

# The first of python3 and python that runs as Python 3: on Windows, python3
# can be a stub that is found and runs nothing.
python=""
for candidate in python3 python; do
  if "$candidate" -c 'import sys; sys.exit(sys.version_info[0] != 3)' > /dev/null 2>&1; then
    python=$candidate
    break
  fi
done
if [ -z "$python" ]; then
  echo "error: Python 3 is needed to read the zip files" >&2
  exit 1
fi

# The paths are read before the directory changes: they may be relative. A
# path the native tools of Windows read too (D:/a/... and not /d/a/...).
native="$(cd "$native" && (pwd -W 2>/dev/null || pwd))"
mkdir -p "$out"
out="$(cd "$out" && (pwd -W 2>/dev/null || pwd))"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/native-packages"
rm -rf "$work" "$out/nuget" "$out/maven"
mkdir -p "$work/runtimes" "$work/java" "$out/nuget" "$out/maven"

# ── The libraries of the targets ────────────────────────────────────────────
# For each target: the runtime identifier of .NET and the library of the C
# API in an archive, and the directory of the Java library and its JNI
# library (NativeLibrary.platform and NativeLibrary.fileName).
runtimes=()
platforms=()
for target in "${targets[@]}"; do
  case "$target" in
    x86_64-unknown-linux-gnu) rid=linux-x64 file=lib/liblitsea.so platform=linux-x86_64 library=liblitsea_java.so ;;
    aarch64-unknown-linux-gnu) rid=linux-arm64 file=lib/liblitsea.so platform=linux-aarch64 library=liblitsea_java.so ;;
    x86_64-apple-darwin) rid=osx-x64 file=lib/liblitsea.dylib platform=macos-x86_64 library=liblitsea_java.dylib ;;
    aarch64-apple-darwin) rid=osx-arm64 file=lib/liblitsea.dylib platform=macos-aarch64 library=liblitsea_java.dylib ;;
    x86_64-pc-windows-msvc) rid=win-x64 file=bin/litsea.dll platform=windows-x86_64 library=litsea_java.dll ;;
    aarch64-pc-windows-msvc) rid=win-arm64 file=bin/litsea.dll platform=windows-aarch64 library=litsea_java.dll ;;
    *)
      echo "error: a release has no native libraries for $target" >&2
      exit 1
      ;;
  esac

  archives=("$native"/litsea-c-"$target"-*.zip)
  if [ "${#archives[@]}" -ne 1 ] || [ ! -f "${archives[0]}" ]; then
    ls -la "$native"
    echo "error: $native has not one archive of litsea-c for $target" >&2
    exit 1
  fi
  mkdir -p "$work/runtimes/$rid/native"
  "$python" - "${archives[0]}" "$file" "$work/runtimes/$rid/native" <<'PYTHON'
import pathlib
import sys
import zipfile

archive, file, directory = sys.argv[1:]
with zipfile.ZipFile(archive) as zip_file:
    # The files of an archive are in a directory named as the archive.
    names = [n for n in zip_file.namelist() if n.split("/", 1)[-1] == file]
    if len(names) != 1:
        sys.exit(f"error: {archive} has not one {file}: {names}")
    target = pathlib.Path(directory) / pathlib.PurePosixPath(file).name
    target.write_bytes(zip_file.read(names[0]))
PYTHON
  runtimes+=("runtimes/$rid/native/$(basename "$file")")

  if [ ! -f "$native/java/$platform/$library" ]; then
    echo "error: $native has no java/$platform/$library" >&2
    exit 1
  fi
  mkdir -p "$work/java/$platform"
  cp "$native/java/$platform/$library" "$work/java/$platform/"
  platforms+=("io/github/mosuka/litsea/native/$platform/$library")
  echo "--- the libraries of $target: $(basename "${archives[0]}"), java/$platform/$library ---"
done

# ── The NuGet package ───────────────────────────────────────────────────────
"$dotnet" pack litsea-dotnet/src/Litsea/Litsea.csproj -c Release -o "$out/nuget" \
  -p:LitseaRuntimesDir="$work/runtimes" > "$work/pack.log" 2>&1 || {
  cat "$work/pack.log"
  echo "error: dotnet pack failed" >&2
  exit 1
}
version="$(sed -n 's:^ *<Version>\(.*\)</Version>$:\1:p' litsea-dotnet/src/Litsea/Litsea.csproj | head -1)"
package="$out/nuget/Litsea.$version.nupkg"
if [ ! -f "$package" ] || [ ! -f "$out/nuget/Litsea.$version.snupkg" ]; then
  ls -la "$out/nuget"
  echo "error: there is no Litsea.$version.nupkg, or no symbol package" >&2
  exit 1
fi
# The libraries of the package: those of the targets, and nothing else.
"$python" - "$package" "${runtimes[@]}" <<'PYTHON'
import sys
import zipfile

package, expected = sys.argv[1], sorted(sys.argv[2:])
with zipfile.ZipFile(package) as nupkg:
    found = sorted(n for n in nupkg.namelist() if n.startswith("runtimes/") and not n.endswith("/"))
print("\n".join(f"  {n}" for n in found))
if found != expected:
    sys.exit(f"error: the package has {found}, not {expected}")
PYTHON
echo "--- $package has the libraries of ${#runtimes[@]} targets ---"

# ── The jars of litsea-java ─────────────────────────────────────────────────
# The Maven Wrapper downloads Maven once, without retrying: a failed download
# fails the build. Maven is fetched first, with a few attempts.
scripts/fetch_maven.sh
java_version="$(sed -n 's:^  <version>\(.*\)</version>$:\1:p' litsea-java/pom.xml | head -1)"
if [ "$java_version" != "$version" ]; then
  echo "error: litsea-java/pom.xml is at $java_version and Litsea.csproj at $version" >&2
  exit 1
fi
(cd litsea-java && ./mvnw -B -ntp clean package source:jar-no-fork javadoc:jar -DskipTests \
  -Dlitsea.native.dir="$work/java") > "$work/maven.log" 2>&1 || {
  cat "$work/maven.log"
  echo "error: the jars of litsea-java were not made" >&2
  exit 1
}
for suffix in .jar -sources.jar -javadoc.jar; do
  cp "litsea-java/target/litsea-$version$suffix" "$out/maven/"
done
cp litsea-java/pom.xml "$out/maven/litsea-$version.pom"
# The libraries of the jar: those of the targets, and nothing else.
found="$(jar tf "$out/maven/litsea-$version.jar" | tr -d '\r' | grep '^io/github/mosuka/litsea/native/.*[^/]$' | sort)"
expected="$(printf '%s\n' "${platforms[@]}" | sort)"
echo "$found" | sed 's/^/  /'
if [ "$found" != "$expected" ]; then
  echo "error: the jar has other libraries than those of the targets:" >&2
  echo "$expected" >&2
  exit 1
fi
echo "--- $out/maven/litsea-$version.jar has the libraries of ${#platforms[@]} targets ---"
ls -la "$out/nuget" "$out/maven"
