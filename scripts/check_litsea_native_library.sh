#!/usr/bin/env bash
#
# Checks that a shared library of a release runs on the oldest systems the
# release is for (#369): the library of the C API (liblitsea.so,
# liblitsea.dylib) or the JNI library of litsea-java (liblitsea_java.so,
# liblitsea_java.dylib), built for a Linux or a macOS target.
#
# Usage:
#   scripts/check_litsea_native_library.sh <library> <target>
#
# Examples:
#   scripts/check_litsea_native_library.sh \
#     target/x86_64-unknown-linux-gnu/release/liblitsea_java.so x86_64-unknown-linux-gnu
#   scripts/check_litsea_native_library.sh \
#     target/aarch64-apple-darwin/release/liblitsea_java.dylib aarch64-apple-darwin
#
# Linux (*-linux-gnu): no symbol may ask for a version of glibc newer than
# 2.17, the glibc of manylinux2014, which the release builds in; and the
# library may need no shared library but those of glibc and libgcc_s, which
# every system has. The C dependencies (aws-lc-sys) ask for the glibc they
# are built with: a build on a newer system fails here.
#
# macOS (*-apple-darwin): the library must be for macOS 13.0 or older, which
# MACOSX_DEPLOYMENT_TARGET sets for Rust and for the C dependencies, must be
# of the architecture of the target, and may link no library of Homebrew,
# which users need not have.
#
# The library of a Windows target is not checked: the system libraries it
# links are those of every Windows.
#
# Needs objdump (binutils) on Linux, and otool and lipo (the Xcode command
# line tools) on macOS. Runs on the system of the target.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $(basename "$0") <library> <target>" >&2
  exit 1
fi
library=$1
target=$2

# The oldest systems of a release. Raising one is a decision of the project
# (#369), and the documentation says them.
glibc_max=2.17
macos_min=13.0

if [ ! -f "$library" ]; then
  echo "error: $library does not exist" >&2
  exit 1
fi

# Whether version $1 is $2 or older, compared as versions (2.9 < 2.17).
not_newer() {
  [ "$(printf '%s\n' "$1" "$2" | sort -V | tail -1)" = "$2" ]
}

case "$target" in
  *-linux-gnu)
    echo "--- the shared libraries $library needs ---"
    needed=$(objdump -p "$library" | awk '/NEEDED/ {print $2}')
    echo "$needed"
    unexpected=$(echo "$needed" | grep -v -E '^(libc|libm|libgcc_s|libpthread|libdl|librt|ld-linux[^ ]*)\.so' || true)
    if [ -n "$unexpected" ]; then
      echo "error: $library needs a library a system may not have: $unexpected" >&2
      exit 1
    fi
    max=$(objdump -T "$library" | grep -o 'GLIBC_[0-9][0-9.]*' | sort -uV | tail -1)
    if [ -z "$max" ]; then
      echo "error: $library asks for no version of glibc: is it a library of Linux?" >&2
      exit 1
    fi
    echo "--- the highest version of glibc $library asks for: ${max#GLIBC_} ---"
    if ! not_newer "${max#GLIBC_}" "$glibc_max"; then
      echo "error: $library needs glibc ${max#GLIBC_}, newer than $glibc_max" >&2
      objdump -T "$library" | grep -E "GLIBC_${max#GLIBC_}([^0-9.]|$)" >&2 || true
      exit 1
    fi
    ;;
  *-apple-darwin)
    case "$target" in
      aarch64-*) arch=arm64 ;;
      x86_64-*) arch=x86_64 ;;
      *)
        echo "error: no architecture is known for $target" >&2
        exit 1
        ;;
    esac
    archs=$(lipo -archs "$library")
    echo "--- the architectures of $library: $archs ---"
    if [ "$archs" != "$arch" ]; then
      echo "error: $library is for $archs, not $arch" >&2
      exit 1
    fi
    # LC_BUILD_VERSION has `minos <version>`; an older load command,
    # LC_VERSION_MIN_MACOSX, has `version <version>` after its `cmd`.
    min=$(otool -l "$library" | awk '
      /cmd LC_BUILD_VERSION/ { build = 1 }
      build && $1 == "minos" { print $2; exit }
      /cmd LC_VERSION_MIN_MACOSX/ { old = 1 }
      old && $1 == "version" { print $2; exit }
    ')
    if [ -z "$min" ]; then
      echo "error: $library says no oldest macOS" >&2
      exit 1
    fi
    echo "--- the oldest macOS of $library: $min ---"
    if ! not_newer "$min" "$macos_min"; then
      echo "error: $library is for macOS $min, newer than $macos_min (MACOSX_DEPLOYMENT_TARGET)" >&2
      exit 1
    fi
    echo "--- the libraries $library links ---"
    otool -L "$library"
    if otool -L "$library" | tail -n +2 | grep -E '/opt/homebrew/|/usr/local/'; then
      echo "error: $library links a library of Homebrew, which users need not have" >&2
      exit 1
    fi
    ;;
  *-pc-windows-msvc)
    echo "--- $library is for Windows, which has nothing to check ---"
    ;;
  *)
    echo "error: no check is known for $target" >&2
    exit 1
    ;;
esac
echo "--- $library runs on the systems of a release ---"
