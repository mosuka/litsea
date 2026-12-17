#!/usr/bin/env bash
#
# Checks that a Go program uses litsea-go with the C library as the
# documentation says: from a module of its own, the example
# litsea-go/examples/segment is built with the settings of the page and run
# with a model of the repository.
#
# Usage:
#   scripts/check_litsea_go_module.sh <library> <target>
#
# Examples:
#   scripts/check_litsea_go_module.sh \
#     target/capi/dist/litsea-c-x86_64-unknown-linux-gnu-1.2.3.zip x86_64-unknown-linux-gnu
#   scripts/check_litsea_go_module.sh target/capi/stage x86_64-unknown-linux-gnu
#
# <library> is an archive scripts/build_litsea_c_archive.sh wrote for the
# system this machine runs, which is extracted, or a directory the library is
# installed in, with the files of an archive (scripts/test_litsea_go.sh passes
# the one of the tests).
#
# The module of the program requires litsea-go at the version of the sources,
# and replaces it with the directory of this repository: before a release the
# version has no tag to fetch.
#
# On Linux and macOS the program must not name the shared library (the package
# links the static one by default), and it runs with nothing set; it is then
# built a second time with the build tag litsea_dynamic, must name the shared
# library, and runs where the loader finds it (LD_LIBRARY_PATH on Linux, a run
# path on macOS). On Windows it links the DLL, which is found through PATH.
#
# Needs Go (the version of litsea-go/go.mod or later), a C compiler for cgo
# (on Windows, a MinGW gcc), Python 3 to extract the zip and, on Linux and
# macOS, pkg-config. Runs on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   GO  The go command. Default: go.

set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $(basename "$0") <library> <target>" >&2
  exit 1
fi

library=$1
target=$2
go="${GO:-go}"

# The path is read before the directory changes: it may be relative.
if [ -d "$library" ]; then
  library="$(cd "$library" && (pwd -W 2>/dev/null || pwd))"
elif [ -f "$library" ]; then
  library="$(cd "$(dirname "$library")" && (pwd -W 2>/dev/null || pwd))/$(basename "$library")"
else
  echo "error: $library is neither an archive nor a directory" >&2
  exit 1
fi
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/capi/go-module-check"
module="$work/segment"

rm -rf "$work"
mkdir -p "$work/extracted" "$module"
if [ -d "$library" ]; then
  name="$(basename "$library")"
  prefix="$library"
else
  name="$(basename "$library" .zip)"
  prefix="$work/extracted/$name"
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
    echo "error: Python 3 is needed to extract the zip" >&2
    exit 1
  fi
  "$python" - "$library" "$work/extracted" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON
fi
if [ ! -f "$prefix/include/litsea.h" ]; then
  echo "error: $prefix has no include/litsea.h" >&2
  exit 1
fi

# ── The module of the program ───────────────────────────────────────────────
version="$(sed -n 's/^const ModuleVersion = "\(.*\)"$/\1/p' litsea-go/version.go | tr -d '\r')"
path="$(sed -n 's/^module \(.*\)$/\1/p' litsea-go/go.mod | tr -d '\r')"
go_version="$(sed -n 's/^go \(.*\)$/\1/p' litsea-go/go.mod | tr -d '\r')"
if [ -z "$version" ] || [ -z "$path" ] || [ -z "$go_version" ]; then
  echo "error: the version, the path or the Go version of litsea-go was not read" >&2
  exit 1
fi
cp litsea-go/examples/segment/main.go "$module/main.go"
cat > "$module/go.mod" <<EOF
module example.com/segment

go $go_version

require $path v$version

replace $path => $root/litsea-go
EOF

# ── What the documentation tells a user to set ──────────────────────────────
case "$target" in
  *-pc-windows-msvc)
    export CGO_CFLAGS="-I$prefix/include"
    export CGO_LDFLAGS="-L$prefix/bin"
    program="$module/segment.exe"
    # Windows finds a DLL through PATH.
    PATH="$(cd "$prefix/bin" && pwd):$PATH"
    export PATH
    ;;
  *-apple-darwin | *-linux-gnu)
    export PKG_CONFIG_PATH="$prefix/lib/pkgconfig"
    program="$module/segment"
    ;;
  *)
    echo "error: litsea-go is not set up for the target $target" >&2
    exit 1
    ;;
esac
# A build cache of its own: the go command does not rebuild a package when the
# library it links is another one, and the tests of litsea-go link the library
# of the tests. The flags are those of a user, and the module has no
# dependency to fetch.
export GOCACHE="$work/go-cache" GOFLAGS="" GOPROXY=off

# The libraries a program names, or nothing on Windows.
needed_by() {
  case "$target" in
    *-apple-darwin) otool -L "$1" ;;
    *-linux-gnu) objdump -p "$1" | grep NEEDED ;;
  esac
}

# Runs the command given with the arguments of the example, and checks what it
# prints.
expected="$(printf '0-6\tこれ\tPRON\n6-9\tは\tADP\n9-18\tテスト\tNOUN\n18-24\tです\tAUX\n24-27\t。\tPUNCT')"
run_program() {
  local printed
  printed="$("$@" japanese models/japanese_pos.model これはテストです。 | tr -d '\r')"
  echo "$printed"
  if [ "$printed" != "$expected" ]; then
    echo "error: the program did not print the tokens of the text with their tags:" >&2
    echo "$expected" >&2
    exit 1
  fi
}

echo "--- $("$go" version), $target ---"
"$go" -C "$module" build -o "$program" .
needed="$(needed_by "$program")"
if grep -q 'liblitsea' <<< "$needed"; then
  echo "error: the program needs the shared library, though the package links the static one by default:" >&2
  echo "$needed" >&2
  exit 1
fi
run_program env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$program"
echo "--- $name: a Go program was built with it and run ---"

# ── The shared library (Linux and macOS) ────────────────────────────────────
case "$target" in
  *-apple-darwin)
    # The library of an archive names itself @rpath/liblitsea.dylib: the
    # program gets a run path to its directory.
    CGO_LDFLAGS="-Wl,-rpath,$prefix/lib" "$go" -C "$module" build -tags litsea_dynamic -o "$program-dynamic" .
    ;;
  *-linux-gnu)
    "$go" -C "$module" build -tags litsea_dynamic -o "$program-dynamic" .
    ;;
  *)
    exit 0
    ;;
esac
needed="$(needed_by "$program-dynamic")"
if ! grep -q 'liblitsea' <<< "$needed"; then
  echo "error: the program built with the tag litsea_dynamic does not need the shared library:" >&2
  echo "$needed" >&2
  exit 1
fi
run_program env -u DYLD_LIBRARY_PATH LD_LIBRARY_PATH="$prefix/lib" "$program-dynamic"
echo "--- $name: with the tag litsea_dynamic, the program needs the shared library and runs ---"
