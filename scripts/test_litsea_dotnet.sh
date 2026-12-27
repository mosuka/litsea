#!/usr/bin/env bash
#
# Runs the tests of litsea-dotnet, the .NET binding, against the library of
# the C API as a user gets it: cargo-c builds litsea-c and installs the header
# and the libraries into a directory under target/capi, as
# scripts/test_litsea_c.sh does, and the tests load that library (#367).
#
# Usage:
#   scripts/test_litsea_dotnet.sh
#
# It runs, in litsea-dotnet:
#
#   - the build of the library, the tests and the example, with the warnings
#     as errors (the trimming and Native AOT analyzers among them);
#   - the tests (xUnit on Microsoft.Testing.Platform), with the library next
#     to them, where .NET finds it as it finds the library of a program;
#   - the package: `dotnet pack` with the library of this machine, which a
#     project of its own adds and runs the example with
#     (scripts/check_litsea_dotnet_package.sh).
#
# On Linux a test that is skipped fails the run: there the library and the
# machine have everything the tests need, so a skip is a test that silently
# did not run. Elsewhere the tests of the memory, which read /proc, skip.
#
# The library is installed in target/capi/stage-dotnet, of its own: the
# scripts of the C and Go tests empty target/capi/stage and install it
# again. It is built with the feature `test-hooks`, whose function a test
# calls.
#
# Needs cargo-c (`make setup-litsea-c-tools`), and the .NET SDK and runtime of
# LITSEA_DOTNET_FRAMEWORK, or a later SDK with that runtime. Runs on Linux, on
# macOS and on Windows (Git Bash).
#
# Environment:
#   DOTNET                   The dotnet command. Default: dotnet.
#   LITSEA_DOTNET_FRAMEWORK  The .NET that the tests and the program that adds
#                            the package are built for and run on, such as
#                            net11.0. The library is built for net10.0, the
#                            oldest one supported, whatever this is.
#                            Default: net10.0.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

dotnet="${DOTNET:-dotnet}"
framework="${LITSEA_DOTNET_FRAMEWORK:-net10.0}"

case "$(uname -s)" in
Linux) system=linux ;;
Darwin) system=macos ;;
MINGW* | MSYS* | CYGWIN*) system=windows ;;
*)
  echo "error: the tests of litsea-dotnet are not set up for $(uname -s)" >&2
  exit 1
  ;;
esac

# The tools send no telemetry and print no banner.
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
target_dir="target/capi"
prefix="$root/$target_dir/stage-dotnet"

# ── Install ─────────────────────────────────────────────────────────────────
# A debug build, as the C tests have. The directory is emptied first, so that
# a file an earlier run installed and this one does not is not found.
rm -rf "$prefix"
cargo cinstall --locked --debug -p litsea-c --features test-hooks \
  --target-dir "$target_dir" --prefix "$prefix" --libdir lib

case "$system" in
linux) library="$prefix/lib/liblitsea.so" ;;
macos) library="$prefix/lib/liblitsea.dylib" ;;
windows) library="$prefix/bin/litsea.dll" ;;
esac
if [[ ! -f "$library" ]]; then
  echo "error: cargo-c installed no $library" >&2
  exit 1
fi

echo "--- dotnet $("$dotnet" --version), $framework, $system ---"

# ── Build ───────────────────────────────────────────────────────────────────
# The solution: the library, the tests (with the library of the C API copied
# next to them) and the example.
"$dotnet" build litsea-dotnet/Litsea.slnx -c Debug \
  -p:LitseaNativeLibrary="$library" -p:LitseaTestFramework="$framework"
echo "--- dotnet build: ok ---"

# ── The tests ───────────────────────────────────────────────────────────────
# `dotnet test` runs from litsea-dotnet, whose global.json selects
# Microsoft.Testing.Platform.
log="$root/$target_dir/dotnet-test.log"
if ! (cd litsea-dotnet && "$dotnet" test --project tests/Litsea.Tests/Litsea.Tests.csproj -c Debug --no-build \
  -p:LitseaTestFramework="$framework") > "$log" 2>&1; then
  cat "$log"
  echo "error: the tests of litsea-dotnet failed" >&2
  exit 1
fi
# A number of the summary of the run. The output has the escapes of colors
# when the CI runs it, which are taken away first.
summary() { # <name>
  perl -pe 's/\e\[[0-9;]*m//g' "$log" | sed -n "s/^ *$1: *\([0-9][0-9]*\).*/\1/p" | tail -1
}
total="$(summary total)"
succeeded="$(summary succeeded)"
skipped="$(summary skipped)"
if [[ -z "$total" || -z "$succeeded" || -z "$skipped" ]]; then
  cat "$log"
  echo "error: no summary of the tests in $log" >&2
  exit 1
fi
if [[ "$system" == "linux" && "$skipped" != "0" ]]; then
  cat "$log"
  echo "error: $skipped tests of litsea-dotnet were skipped" >&2
  exit 1
fi
echo "--- dotnet test: $succeeded passed, $skipped skipped, of $total, on $framework ---"

# ── The package ─────────────────────────────────────────────────────────────
# The example, in a project of its own that adds the package made with the
# library that was installed, as scripts/check_litsea_dotnet_package.sh checks
# the package with an archive of a release.
host="$(rustc -vV | sed -n 's/^host: //p' | tr -d '\r')"
scripts/check_litsea_dotnet_package.sh "$prefix" "$host"
