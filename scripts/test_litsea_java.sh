#!/usr/bin/env bash
#
# Runs the tests of litsea-java, the Java binding (#368): cargo builds the
# JNI library of the binding (the crate litsea-java), and Maven runs the
# tests with that library, which the system property
# io.github.mosuka.litsea.library.file names.
#
# Usage:
#   scripts/test_litsea_java.sh
#
# It runs, in litsea-java:
#
#   - the tests of the Rust layer (`cargo test -p litsea-java`);
#   - the build of the Java library and of the tests, with the warnings as
#     errors, and the tests (JUnit, under -Xcheck:jni);
#   - the package: a jar with the library of this machine, which a project of
#     its own adds and runs (scripts/check_litsea_java_package.sh).
#
# On Linux a test that is skipped fails the run: there the library and the
# machine have everything the tests need, so a skip is a test that silently
# did not run. Elsewhere the tests of the memory (LeakTest), which read
# /proc, skip.
#
# The library is built with the feature `test-hooks`, whose native methods
# the tests call.
#
# Needs Java 21 or later; the Maven Wrapper (litsea-java/mvnw) fetches
# Maven. Runs from the workspace root, on Linux, on macOS and on Windows
# (Git Bash).
#
# Environment:
#   LITSEA_JAVA_TEST_JVM_ARGS  Extra arguments of the JVM of the tests.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "$(uname -s)" in
Linux) system=linux library_name=liblitsea_java.so ;;
Darwin) system=macos library_name=liblitsea_java.dylib ;;
MINGW* | MSYS* | CYGWIN*) system=windows library_name=litsea_java.dll ;;
*)
  echo "error: the tests of litsea-java are not set up for $(uname -s)" >&2
  exit 1
  ;;
esac

# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"

# ── The Rust layer ──────────────────────────────────────────────────────────
cargo test --locked -p litsea-java --features test-hooks
echo "--- cargo test -p litsea-java: ok ---"

# ── The library ─────────────────────────────────────────────────────────────
# A debug build, as the tests of the other bindings have.
cargo build --locked -p litsea-java --features test-hooks
library="$root/target/debug/$library_name"
if [[ ! -f "$library" ]]; then
  echo "error: cargo built no $library" >&2
  exit 1
fi

echo "--- $(java -version 2>&1 | head -1) ---"

scripts/fetch_maven.sh

# ── The tests ───────────────────────────────────────────────────────────────
log="$root/target/java-test.log"
mkdir -p "$root/target"
if ! (cd litsea-java && ./mvnw -B -ntp clean verify \
  -Dlitsea.library.file="$library" \
  -Dlitsea.test.jvm.args="${LITSEA_JAVA_TEST_JVM_ARGS:-}") > "$log" 2>&1; then
  cat "$log"
  echo "error: the tests of litsea-java failed" >&2
  exit 1
fi
# The summary of the run: the last line "Tests run: N, Failures: 0, ...".
summary="$(perl -pe 's/\e\[[0-9;]*m//g' "$log" | sed -n 's/^\[[A-Z]*\] Tests run: \([0-9]*\), Failures: \([0-9]*\), Errors: \([0-9]*\), Skipped: \([0-9]*\)$/\1 \2 \3 \4/p' | tail -1)"
if [[ -z "$summary" ]]; then
  cat "$log"
  echo "error: no summary of the tests in $log" >&2
  exit 1
fi
read -r total failures errors skipped <<<"$summary"
if [[ "$total" == "0" || "$failures" != "0" || "$errors" != "0" ]] ||
  [[ "$system" == "linux" && "$skipped" != "0" ]]; then
  cat "$log"
  echo "error: of $total tests of litsea-java, $failures failed, $errors had errors and $skipped were skipped" >&2
  exit 1
fi
echo "--- mvn verify: $((total - skipped)) tests passed, $skipped skipped, of $total ---"

# ── The package ─────────────────────────────────────────────────────────────
# A jar with the library of this machine, which a project of its own adds and
# runs, as a user does with the jar of a release.
scripts/check_litsea_java_package.sh "$library"
