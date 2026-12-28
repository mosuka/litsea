#!/bin/bash
set -euo pipefail

output_dir="."
# The commit of the corpus the bundled Classical Tibetan models
# (models/classical_tibetan.model, models/classical_tibetan_pos.model) were
# built from. It has no release tag and the default branch can move on, so
# the commit is fixed (issue #416).
commit="ef1be0ab6cd226e6f5dff6371a2d1903b21c147b"
repo_url="https://github.com/tibetan-nlp/classical-tibetan-corpus.git"

###############################################################################
# usage function
# Displays the usage information for the script.
###############################################################################
usage() {
    echo "Usage: $0 [-h] [-o output_dir]"
    echo ""
    echo "Download classical-tibetan-corpus, the texts of the project Tibetan in"
    echo "Digital Communication with words and POS tags, at the commit the bundled"
    echo "Classical Tibetan models were built from"
    echo "(${commit}), and print the path to its"
    echo "directory. Turn it into corpora with scripts/corpus/corpus_tibetan.py."
    echo ""
    echo "  -o output_dir  Directory to download the corpus into (default: current directory)"
    echo ""
    echo "An existing classical-tibetan-corpus directory is reused only if it is a"
    echo "checkout of the commit; otherwise the script stops without changing it."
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

corpus_dir="${output_dir}/classical-tibetan-corpus"

###############################################################################
# Download the dataset at the commit (fetch if not already present)
###############################################################################
if [ -e "${corpus_dir}" ]; then
    # The .git check keeps git from answering for an enclosing repository
    # when the directory is not a checkout.
    head=""
    if [ -e "${corpus_dir}/.git" ]; then
        head=$(git -C "${corpus_dir}" rev-parse HEAD 2>/dev/null || true)
    fi
    if [ "${head}" != "${commit}" ]; then
        echo "Error: ${corpus_dir} exists but is not a checkout of classical-tibetan-corpus ${commit}." >&2
        echo "Remove it, or pass another output directory with -o." >&2
        exit 1
    fi
    echo "classical-tibetan-corpus ${commit} already exists at ${corpus_dir}, skipping download." >&2
else
    echo "Fetching ${repo_url} (${commit}) ..." >&2
    git init -q "${corpus_dir}"
    git -C "${corpus_dir}" fetch -q --depth 1 "${repo_url}" "${commit}" >&2
    git -C "${corpus_dir}" -c advice.detachedHead=false checkout -q FETCH_HEAD >&2
    echo "Fetching completed." >&2
fi

for file in conllu/mdzangs_blun.conllu conllu/bu_ston.conllu conllu/mila.conllu \
    conllu/marpa.conllu brat/mdzangs_blun brat/bu_ston brat/mila brat/marpa; do
    if [ ! -e "${corpus_dir}/${file}" ]; then
        echo "Error: file not found: ${corpus_dir}/${file}" >&2
        exit 1
    fi
done

# Print the path to stdout so callers can capture it
echo "${corpus_dir}"
