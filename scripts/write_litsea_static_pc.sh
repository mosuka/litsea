#!/usr/bin/env bash
#
# Writes litsea-static.pc beside the litsea.pc of an installed litsea-c:
# the pkg-config file of the static library.
#
# litsea.pc gives `-L<libdir> -llitsea`, and where liblitsea.so (or
# liblitsea.dylib) and liblitsea.a are in one directory, as cargo-c
# installs them, a linker takes the shared library for it. litsea-static.pc
# names liblitsea.a by its path, with the libraries a program that links it
# needs (`Libs.private` of litsea.pc):
#
#   cc -o segment segment.c $(pkg-config --cflags --libs litsea-static)
#
# The program then runs without the shared library. The Go binding links the
# static library this way.
#
# Usage:
#   scripts/write_litsea_static_pc.sh <prefix>
#
# <prefix> is the directory litsea-c is installed in: it has
# lib/pkgconfig/litsea.pc and lib/liblitsea.a. The file is made from
# litsea.pc, so it has the same `prefix`: run it after `prefix` is set to
# what it has to be (scripts/build_litsea_c_archive.sh).
#
# For Linux and macOS. On Windows a program links the static library
# (litsea.lib) with the MSVC toolchain, which does not read pkg-config
# files.

set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $(basename "$0") <prefix>" >&2
  exit 1
fi

prefix=$1
pc="$prefix/lib/pkgconfig/litsea.pc"
static_pc="$prefix/lib/pkgconfig/litsea-static.pc"

if [ ! -f "$pc" ]; then
  echo "error: $pc is not a file" >&2
  exit 1
fi
if [ ! -f "$prefix/lib/liblitsea.a" ]; then
  echo "error: $prefix/lib has no liblitsea.a" >&2
  exit 1
fi
# What the file is made from: the directory of the libraries, the libraries
# of a program that links the shared one, and those the static one adds.
for key in 'libdir=' 'Libs:' 'Libs.private:'; do
  if [ "$(grep -c "^$key" "$pc" || true)" -ne 1 ]; then
    echo "error: $pc does not have one line that starts with $key" >&2
    exit 1
  fi
done

# Every line of litsea.pc but the name, the description and the libraries.
# shellcheck disable=SC2016 # `${libdir}` is for pkg-config, not the shell.
awk '
  { lines[NR] = $0 }
  /^Libs\.private:/ { private = $0; sub(/^Libs\.private:[ \t]*/, "", private) }
  END {
    for (i = 1; i <= NR; i++) {
      line = lines[i]
      if (line ~ /^Name:/) {
        print "Name: litsea-static"
      } else if (line ~ /^Description:/) {
        print "Description: A C API for Litsea (the static library)."
      } else if (line ~ /^Libs:/) {
        print "Libs: ${libdir}/liblitsea.a " private
      } else if (line !~ /^Libs\.private:/) {
        print line
      }
    }
  }
' "$pc" > "$static_pc.new"
mv "$static_pc.new" "$static_pc"
echo "$static_pc:"
sed 's/^/  /' "$static_pc"
