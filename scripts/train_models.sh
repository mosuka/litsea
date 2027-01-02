#!/usr/bin/env bash
#
# Trains the bundled models again and checks that they are the files in
# models/, byte for byte (#529).
#
# release.yml runs it to make the models that a release attaches, so that they
# come from the code of the release, and regression.yml to show a difference
# before a release: the tests read models/, and do not train what is there.
# `make check-models` runs it by hand.
#
# Usage:
#   scripts/train_models.sh [-o <output dir> -v <version>] [<language>...]
#
# Example:
#   scripts/train_models.sh
#   scripts/train_models.sh turkish classical_tibetan
#   scripts/train_models.sh -o dist -v v1.2.3
#
# Without a language, it takes all that have a file in models/.
#
# The commands are those of the section "Build the Models" on the page of the
# language: steps 2 to 4 fetch the data, make the corpus and train the two
# models in data/<language>/, which git ignores. Nothing is written to models/.
#
# With -o and -v, the trained models are also written to
# <output dir>/litsea-<model>-<version>.model, the names of a release. A
# relative directory is one of the workspace root.
#
# Four languages are trained at a time. All of them need 2.5 GB of disk space;
# the largest training takes 3.7 GB of memory. The fetching needs the network,
# and the script jq. A language that fails does not stop the others, and the
# script fails at the end.

set -euo pipefail

usage() {
  echo "Usage: $(basename "$0") [-o <output dir> -v <version>] [<language>...]" >&2
  exit 1
}

output=""
version=""
while getopts "o:v:" option; do
  case "$option" in
    o) output="$OPTARG" ;;
    v) version="$OPTARG" ;;
    *) usage ;;
  esac
done
shift $((OPTIND - 1))
# One of the two says nothing without the other.
if [ "${output:+given}" != "${version:+given}" ]; then
  usage
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Prints the commands of steps 2 to 4 on the page of a language. A test checks
# the form of the pages (litsea/src/language/bundled_tests.rs).
commands_of() {
  awk '
    /^## / { in_section = $0 == "## Build the Models"; step = 0 }
    /^### / { step = $2 + 0 }
    /^```/ {
      if (in_block) { in_block = 0; next }
      in_block = in_section && $0 == "```sh" && step >= 2 && step <= 4
      blocks += in_block
      next
    }
    in_block
    END { exit blocks != 3 }
  ' "docs/src/language-support/${1//_/-}.md"
}

# Trains the two models of a language and compares them.
train() {
  local language="$1" start="$SECONDS" log="data/$1/train.log" commands model status=0
  if ! commands="$(commands_of "$language")"; then
    echo "FAILED $language: its page does not have the commands of steps 2 to 4"
    return 1
  fi
  mkdir -p "data/$language"
  # What an earlier run left must not pass for what this one makes.
  rm -f "data/$language/$language.model" "data/$language/${language}_pos.model"
  if ! bash -euo pipefail -c "$stop_on_ctrl_c"$'\n'"$commands" > "$log" 2>&1 < /dev/null; then
    echo "FAILED $language: a command failed, with this output:"
    sed "s/^/  $language: /" "$log"
    return 1
  fi
  for model in "$language" "${language}_pos"; do
    if ! cmp "data/$language/$model.model" "models/$model.model"; then
      echo "FAILED $language: the trained $model.model is not the file in models/"
      status=1
    elif [ -n "$output" ]; then
      cp "data/$language/$model.model" "$output/litsea-$model-$version.model" || status=1
    fi
  done
  [ "$status" = 0 ] && echo "SAME $language ($((SECONDS - start)) s)"
  return "$status"
}

if [ "$#" -eq 0 ]; then
  languages="$(for file in models/*.model; do
    name="$(basename "$file" .model)"
    echo "${name%_pos}"
  done | sort -u)"
else
  languages="$(printf '%s\n' "$@")"
fi

if [ -n "$output" ]; then
  mkdir -p "$output"
fi

# cargo says where the command is: the settings of cargo can place it elsewhere
# than in target/release, where an old one can be.
litsea="$(cargo build --release -p litsea-cli --message-format=json-render-diagnostics |
  jq -r 'select(.reason == "compiler-artifact" and .target.kind == ["bin"]) | .executable')"
if [ "$(basename "$litsea")" != litsea ]; then
  echo "error: cargo built no litsea, but: $litsea" >&2
  exit 1
fi
PATH="$(dirname "$litsea"):$PATH"

# After Ctrl-C, `litsea train` writes the model it has and ends with success,
# and a shell goes on to its next command unless it has a trap.
stop_on_ctrl_c="trap 'exit 130' INT"

export -f commands_of train
export output version stop_on_ctrl_c PATH
# xargs goes on after a failure, and then fails.
xargs -P 4 -I '{}' bash -c "$stop_on_ctrl_c"'; train "$1"' train '{}' <<< "$languages"
echo "The models of $(wc -l <<< "$languages" | tr -d ' ') languages are the same as in models/."
