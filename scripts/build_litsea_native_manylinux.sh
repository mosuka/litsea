#!/usr/bin/env bash
#
# Builds the native libraries of a release for Linux in a manylinux2014
# container (#369): sets up Rust and cargo-c there, then runs
# scripts/build_litsea_native.sh. A library built on glibc 2.17 runs on every
# system with glibc 2.17 or newer, as the Python wheels of Litsea do; built
# on a newer system, its C dependencies (aws-lc-sys) would ask for that
# glibc.
#
# Usage, in the container, from the workspace root:
#   scripts/build_litsea_native_manylinux.sh <target> <version> <output dir>
#
# release.yml runs it, for x86_64 on an x86_64 runner and for aarch64 on an
# arm64 runner, as:
#   docker run --rm --user "$(id -u):$(id -g)" --env HOME=/tmp/home \
#     --volume "$PWD:/work" --workdir /work \
#     quay.io/pypa/manylinux2014_<arch> \
#     scripts/build_litsea_native_manylinux.sh <target> <version> dist
#
# JavaScript actions do not run on glibc 2.17, so the container runs this
# script alone: the checkout and the uploads are done on the runner.
#
# Rust is the stable toolchain of rustup. cargo-c is its static (musl) build
# from its release, at CARGO_C_VERSION of the Makefile: a cargo-c built on
# the runner would not run on glibc 2.17. The header of litsea-c is the one
# in the repository, so cbindgen is not needed. Python 3, which writes the
# zip, is the newest of /opt/python of the image.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "Usage: $(basename "$0") <target> <version> <output dir>" >&2
  exit 1
fi
target=$1

case "$target" in
  x86_64-unknown-linux-gnu) machine=x86_64 ;;
  aarch64-unknown-linux-gnu) machine=aarch64 ;;
  *)
    echo "error: $(basename "$0") builds for Linux on glibc only, not $target" >&2
    exit 1
    ;;
esac
if [ "$(uname -m)" != "$machine" ]; then
  echo "error: $target is built on a $machine system, not $(uname -m)" >&2
  exit 1
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "--- the glibc of the container: $(ldd --version | head -1) ---"

# Python 3: the newest CPython of the image, which has no python3 on its
# PATH. Its /opt/python/cp3* are links, and those ending in t are the
# free-threaded builds.
python_bin=$(printf '%s\n' /opt/python/cp3*/bin | grep -v 't/bin$' | sort -V | tail -1)
if [ ! -x "$python_bin/python3" ]; then
  echo "error: the image has no CPython 3 in /opt/python" >&2
  exit 1
fi
export PATH="$python_bin:$PATH"
python3 --version

# Rust, into HOME: the container runs as the user of the runner, so that the
# files it writes in the workspace are the runner's.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
mkdir -p "$CARGO_HOME/bin"
export PATH="$CARGO_HOME/bin:$PATH"
if ! command -v cargo > /dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable
fi
rustc --version
cargo --version

# cargo-c, at the version the Makefile pins for the CI.
cargo_c=$(sed -n 's/^CARGO_C_VERSION *= *//p' Makefile)
if [ -z "$cargo_c" ]; then
  echo "error: the Makefile does not set CARGO_C_VERSION" >&2
  exit 1
fi
if ! cargo cinstall --version 2> /dev/null | grep -q "^cargo-c $cargo_c"; then
  curl --proto '=https' --tlsv1.2 -sSfL \
    "https://github.com/lu-zero/cargo-c/releases/download/v$cargo_c/cargo-c-$machine-unknown-linux-musl.tar.gz" |
    tar -xz -C "$CARGO_HOME/bin"
fi
cargo cinstall --version

scripts/build_litsea_native.sh "$@"
