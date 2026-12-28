#!/bin/bash
set -euo pipefail

output_dir="."
# The commit of HVULao_NLP the bundled Lao models (models/lao.model,
# models/lao_pos.model) were built from. The repository has no release tags
# and its default branch can move on, so the commit is fixed (issue #388).
commit="ec8be4f1a541f3a5c76b4ebda39a9b2795d5c568"
repo_url="https://github.com/HaHVU/HVULao_NLP.git"

###############################################################################
# usage function
# Displays the usage information for the script.
###############################################################################
usage() {
    echo "Usage: $0 [-h] [-o output_dir]"
    echo ""
    echo "Download HVULao_NLP, a Lao word segmentation and POS dataset, at the"
    echo "commit the bundled Lao models were built from (${commit}), and print"
    echo "the path to its directory."
    echo "Turn it into corpora with scripts/corpus/corpus_hvulao.py."
    echo ""
    echo "  -o output_dir  Directory to download HVULao_NLP into (default: current directory)"
    echo ""
    echo "An existing HVULao_NLP directory is reused only if it is a checkout of the"
    echo "commit; otherwise the script stops without changing it."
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

hvu_dir="${output_dir}/HVULao_NLP"

###############################################################################
# Download the dataset at the commit (fetch if not already present)
###############################################################################
if [ -e "${hvu_dir}" ]; then
    # The .git check keeps git from answering for an enclosing repository
    # when the directory is not a checkout.
    head=""
    if [ -e "${hvu_dir}/.git" ]; then
        head=$(git -C "${hvu_dir}" rev-parse HEAD 2>/dev/null || true)
    fi
    if [ "${head}" != "${commit}" ]; then
        echo "Error: ${hvu_dir} exists but is not a checkout of HVULao_NLP ${commit}." >&2
        echo "Remove it, or pass another output directory with -o." >&2
        exit 1
    fi
    echo "HVULao_NLP ${commit} already exists at ${hvu_dir}, skipping download." >&2
else
    echo "Fetching ${repo_url} (${commit}) ..." >&2
    git init -q "${hvu_dir}"
    git -C "${hvu_dir}" fetch -q --depth 1 "${repo_url}" "${commit}" >&2
    git -C "${hvu_dir}" -c advice.detachedHead=false checkout -q FETCH_HEAD >&2
    echo "Fetching completed." >&2
fi

for file in Datatrain10k/10ksegmented.txt Datatrain10k/10korinsentecces.txt \
    Datatrain10k/10kcorpustag.json Datatest1k/testsegsent_1000.txt \
    Datatest1k/testorgin1000.txt Datatest1k/testtag1k.json; do
    if [ ! -f "${hvu_dir}/${file}" ]; then
        echo "Error: file not found: ${hvu_dir}/${file}" >&2
        exit 1
    fi
done

# Print the path to stdout so callers can capture it
echo "${hvu_dir}"
