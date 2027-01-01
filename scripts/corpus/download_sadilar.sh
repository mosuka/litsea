#!/bin/bash
set -euo pipefail

output_dir="."
# The Afrikaans corpus of the SADiLaR-IV project that the tagger of
# resources/train/afrikaans_*.tsv was trained on (issue #422). The repository
# gives each file an address of its own, which does not change.
handle="https://hdl.handle.net/20.500.12185/714"
base_url="https://repo.sadilar.org/server/api/core/bitstreams"
# Name, address and SHA-256 of each file.
files=(
    "caps.txt 06d30334-e3b1-4bfc-893d-17cbd33bee67 efb27b086cab412a8993022798f5d9de489d93629fa7ef7b8b289035e79b2fe9"
    "magazines.txt 54d8cf39-9086-4c7d-9ac2-fc3568fc2973 8f253742d8d2b19987304002480e1ab52e965ff15e8f94469f994da444a719ee"
    "news.txt 02ed203f-0973-4e7e-9153-48009ed7405c 4d25c8458b0931ef06c1c2baca6ff2b596ebe6daa3a5c91b4a38a2c939f7d228"
    "novels.txt d80f2117-99c8-4cd2-be9a-7057d1e8462c 1e54d3222128b2b11109645ada211e714fde0c7d5d567c421ab4800150b2f7d8"
    "phd.txt 9d1bf254-dcaf-4628-b8d2-31169e842fe7 8471b92d9ea3669875562940be51ec9b0148b63836a05dd1bf4abb18a7f2f8a4"
)

###############################################################################
# usage function
# Displays the usage information for the script.
###############################################################################
usage() {
    echo "Usage: $0 [-h] [-o output_dir]"
    echo ""
    echo "Download the Afrikaans corpus of the SADiLaR-IV project (five text files,"
    echo "1 MB, CC BY 4.0, ${handle}), and print the path to its"
    echo "directory."
    echo "Turn it into a corpus with scripts/corpus/corpus_sadilar.py. Only the tagger"
    echo "that makes resources/train/afrikaans_*.tsv is trained on it, and no model of"
    echo "litsea."
    echo ""
    echo "  -o output_dir  Directory to download the corpus into (default: current directory)"
    echo ""
    echo "A file that is there already is kept if it is the one the tagger was trained"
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

corpus_dir="${output_dir}/sadilar_afrikaans"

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
# Download the files that are not there, and check all
###############################################################################
mkdir -p "${corpus_dir}"
for entry in "${files[@]}"; do
    read -r name id sum <<< "${entry}"
    file="${corpus_dir}/${name}"
    if [ -e "${file}" ]; then
        if [ "$(sha256 "${file}")" != "${sum}" ]; then
            echo "Error: ${file} exists but is not the file of the corpus." >&2
            echo "Remove it, or pass another output directory with -o." >&2
            exit 1
        fi
        echo "${file} already exists, skipping download." >&2
        continue
    fi
    echo "Downloading ${name} ..." >&2
    curl -fsSL --retry 3 -o "${file}.part" "${base_url}/${id}/content"
    if [ "$(sha256 "${file}.part")" != "${sum}" ]; then
        rm -f "${file}.part"
        echo "Error: ${name} is not the file that the tagger was trained on." >&2
        exit 1
    fi
    mv "${file}.part" "${file}"
done

# Print the path to stdout so callers can capture it
echo "${corpus_dir}"
