#!/bin/bash
set -euo pipefail

output_dir="."
# The corpus that the Polish models are trained on (issue #464), in the version of
# 2026-03-01. The server keeps the older versions.
name="nkjp1m-sgjp-dag-20260301.tgz"
url="https://download.sgjp.pl/morfeusz/20260301/${name}"
sum="48095eec5366c137490726f5ebef67cffb45fd97a203f05b935835b91f4bfac1"

###############################################################################
# usage function
# Displays the usage information for the script.
###############################################################################
usage() {
    echo "Usage: $0 [-h] [-o output_dir]"
    echo ""
    echo "Download NKJP1M-SGJP, the part of the National Corpus of Polish that was"
    echo "tagged by hand (56 MB, CC BY 4.0, https://zil.ipipan.waw.pl/NKJP1M-SGJP),"
    echo "and print the path to its archive."
    echo "Turn it into a corpus with scripts/corpus/corpus_nkjp.py."
    echo ""
    echo "  -o output_dir  Directory to download the archive into (default: current directory)"
    echo ""
    echo "A file that is there already is kept if it is the one the models were trained"
    echo "on; otherwise the script stops without changing it."
    exit 1
}

while getopts "ho:" opt; do
    case "$opt" in
        h) usage ;;
        o) output_dir="${OPTARG%/}" ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))

file="${output_dir}/${name}"

###############################################################################
# sha256 function
# Prints the SHA-256 of a file. macOS has shasum, and Linux sha256sum.
###############################################################################
sha256() {
    if command -v sha256sum > /dev/null; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

###############################################################################
# Download the archive if it is not there, and check it
###############################################################################
if [ -e "${file}" ]; then
    if [ "$(sha256 "${file}")" != "${sum}" ]; then
        echo "Error: ${file} exists but is not the archive of the corpus." >&2
        echo "Remove it, or pass another output directory with -o." >&2
        exit 1
    fi
    echo "${file} already exists, skipping download." >&2
else
    mkdir -p "${output_dir}"
    echo "Downloading ${name} ..." >&2
    curl -fsSL --retry 3 -o "${file}.part" "${url}"
    if [ "$(sha256 "${file}.part")" != "${sum}" ]; then
        rm -f "${file}.part"
        echo "Error: ${name} is not the archive that the models were trained on." >&2
        exit 1
    fi
    mv "${file}.part" "${file}"
fi

# Print the path to stdout so callers can capture it
echo "${file}"
