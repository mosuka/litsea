#!/usr/bin/env bash
#
# Builds the native libraries a release ships for one target (#369): the
# archive of litsea-c (scripts/build_litsea_c_archive.sh), which the Go
# module and the NuGet package use, and the JNI library of litsea-java, which
# the jar carries. Both are checked with scripts/check_litsea_native_library.sh
# for the oldest systems of the release.
#
# release.yml runs it for each target of its matrix: on Linux in a
# manylinux2014 container, through scripts/build_litsea_native_manylinux.sh,
# on macOS with MACOSX_DEPLOYMENT_TARGET set, and on Windows as it is.
#
# Usage:
#   scripts/build_litsea_native.sh <target> <version> <output dir>
#
# Example:
#   scripts/build_litsea_native.sh x86_64-unknown-linux-gnu v1.2.3 dist
#
# Writes in <output dir>:
#
#   litsea-c-<target>-<version>.zip        the archive of litsea-c
#   java/<os>-<arch>/<JNI library>         as the jar carries it, in
#                                          io/github/mosuka/litsea/native/
#
# where <os>-<arch> is linux-x86_64, linux-aarch64, macos-x86_64,
# macos-aarch64, windows-x86_64 or windows-aarch64, the names the Java
# library looks for (NativeLibrary.platform).
#
# Needs what scripts/build_litsea_c_archive.sh needs (cargo-c, the Rust
# target, Python 3), and binutils on Linux or the Xcode command line tools on
# macOS for the checks. Runs from the workspace root, on Linux, on macOS and
# on Windows (Git Bash).
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <target> <version> <output dir>" >&2
  exit 1
fi
target=$1
version=$2
out=$3

case "$target" in
  x86_64-unknown-linux-gnu) platform=linux-x86_64 library=liblitsea_java.so c_library=lib/liblitsea.so ;;
  aarch64-unknown-linux-gnu) platform=linux-aarch64 library=liblitsea_java.so c_library=lib/liblitsea.so ;;
  x86_64-apple-darwin) platform=macos-x86_64 library=liblitsea_java.dylib c_library=lib/liblitsea.dylib ;;
  aarch64-apple-darwin) platform=macos-aarch64 library=liblitsea_java.dylib c_library=lib/liblitsea.dylib ;;
  x86_64-pc-windows-msvc) platform=windows-x86_64 library=litsea_java.dll c_library=bin/litsea.dll ;;
  aarch64-pc-windows-msvc) platform=windows-aarch64 library=litsea_java.dll c_library=bin/litsea.dll ;;
  *)
    echo "error: a release has no native libraries for $target" >&2
    exit 1
    ;;
esac

# The output directory is read before the directory changes: it may be
# relative. A path the native tools of Windows read too (D:/a/...).
mkdir -p "$out"
out="$(cd "$out" && (pwd -W 2>/dev/null || pwd))"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "--- the archive of litsea-c for $target ---"
scripts/build_litsea_c_archive.sh "$target" "$version" "$out"

echo "--- the JNI library of litsea-java for $target ---"
# The default features, as the library of the C API: a model can be loaded
# from a URL.
cargo build --locked --release -p litsea-java --target "$target"
mkdir -p "$out/java/$platform"
cp "target/$target/release/$library" "$out/java/$platform/$library"

# The library of the C API as the archive has it: build_litsea_c_archive.sh
# keeps the directory it zipped.
scripts/check_litsea_native_library.sh \
  "target/capi/archive/litsea-c-$target-$version/$c_library" "$target"
scripts/check_litsea_native_library.sh "$out/java/$platform/$library" "$target"

echo "--- the native libraries of $target are in $out ---"
