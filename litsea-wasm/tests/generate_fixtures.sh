#!/usr/bin/env bash
# Generates the expected segmentation output for the wasm tests, and the
# checksums of trained models for the bindings whose tests do not run the CLI
# (litsea-go, litsea-dotnet, litsea-java and litsea-android).
#
# The wasm tests run in a browser and cannot spawn a process, so the CLI --
# the reference implementation the other four bindings compare against -- is
# run here instead, and the test asserts equality against what it wrote.
#
# The result is committed, because `include_str!` needs it to exist for any
# build of the test target (including `cargo clippy --all-targets` on a fresh
# checkout). CI regenerates it and fails on a diff, so a retrained model
# cannot leave a stale expectation behind -- the same guard the Node.js
# binding uses for its generated entry points.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$(dirname "${BASH_SOURCE[0]}")/fixtures.tsv"
corpora="${repo_root}/litsea-c/tests/corpora"
cli="${repo_root}/target/debug/litsea"

# Always build, even when a binary exists: one left in target/ (a CI cache
# restored by its Cargo.lock key, or an older checkout) can predate the
# source under test, and Cargo makes the build a no-op when it is current.
cargo build --quiet -p litsea-cli --manifest-path "${repo_root}/Cargo.toml"

# The user dictionary is written to a file for `--user-words`.
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
words_file="${work}/words.tsv"

# One example sentence for each language, in the order of Language::ALL: each
# bundled model of the language gets a row with it. The tests of the other
# bindings read the languages and their cases from the output.
sentences=(
  $'japanese\tこれはテストです。'
  $'chinese\t我喜欢吃中国菜。'
  $'korean\t안녕하세요 반갑습니다'
  $'english\tThe quick brown fox jumps over the lazy dog.'
  $'thai\tวันนี้อากาศดีมาก ฉันจะไปเดินเล่น'
  $'classical_chinese\t子曰君子不器'
  $'vietnamese\tHôm nay trời đẹp quá.'
  $'cantonese\t我哋今日去飲茶。'
  $'lao\tພວກເຮົາໄປໂຮງຮຽນ'
  $'french\tJe suis allé au marché.'
  $'classical_tibetan\tའདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།'
  $'spanish\tVoy a comprarlo mañana.'
  $'portuguese\tEla tornou-se médica em 2010.'
  $'russian\tОн родился в 1990 году в Москве.'
  $'german\tSie kam am 3. Mai 1990 nach Köln.'
  $'persian\tکتابش را به من داد.'
  $'indonesian\tDia menjual rumahnya pada tahun 2010.'
  $'hebrew\tהוא מכר את ביתו בשנת 2010.'
  $'turkish\tDün evdeki kitabı okuyordum, çok güzeldi.'
  $'romanian\tAna și-a luat cartea. Mi-a dat-o ieri.'
  $'dutch\t\'s Avonds las dr. Bos zo\'n boek. Hij vond het mooi.'
  $'czech\tDne 31. října se zeptal, je-li to pravda.'
  $'italian\tDopo l\'esame il dott. Rossi vuole andarsene.'
  $'hindi\tडॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।'
  $'arabic\tوقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.'
  $'afrikaans\tDs. Botha het nie \'n foto van die Suid-Afrikaanse skool gekry nie.'
  $'marathi\tडॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.'
  $'polish\tKupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.'
)

# language <TAB> model <TAB> mode <TAB> words <TAB> sentence, where mode is
# "seg" or "pos" and words is a comma-separated user dictionary (#263), with
# `word=TAG` for a word that carries a UPOS tag (#264; written to the CLI's
# file as `word<TAB>TAG`), or "-" for none. Explicit tokens rather than
# empty fields: tab counts as whitespace for IFS, so `read` collapses
# consecutive tabs and an empty field would shift every column after it.
cases=()
for mode in seg pos; do
  suffix=""
  [ "${mode}" = "pos" ] && suffix="_pos"
  for row in "${sentences[@]}"; do
    language="${row%%$'\t'*}"
    model="${language}${suffix}.model"
    if [ -e "${repo_root}/models/${model}" ]; then
      cases+=("${language}"$'\t'"${model}"$'\t'"${mode}"$'\t-\t'"${row#*$'\t'}")
    fi
  done
done

# A model without a sentence is an error, not a gap in the tests.
for path in "${repo_root}"/models/*.model; do
  model="$(basename "${path}")"
  if ! printf '%s\n' "${cases[@]}" | cut -f 2 | grep -Fx "${model}" > /dev/null; then
    echo "error: ${model} has no sentence in ${BASH_SOURCE[0]}" >&2
    exit 1
  fi
done

# The user dictionaries.
cases+=(
  $'japanese\tjapanese.model\tseg\t雪だるま,新幹線\t雪だるまを作る'
  $'japanese\tjapanese.model\tseg\t雪だるま,新幹線\t新幹線で帰る'
  $'english\tenglish.model\tseg\tNew York\tI live in New York.'
  $'japanese\tjapanese_pos.model\tpos\t雪だるま\t雪だるまを作る'
  $'japanese\tjapanese_pos.model\tpos\t雪だるま,チャットGPT=PROPN,ポケモン=PROPN\tチャットGPTに聞く'
  $'japanese\tjapanese_pos.model\tpos\t雪だるま,チャットGPT=PROPN,ポケモン=PROPN\tポケモンを集める'
  $'japanese\tjapanese_pos.model\tpos\t雪だるま,楓=PROPN\t楓が笑った。'
)

: > "${out}"
for row in "${cases[@]}"; do
  IFS=$'\t' read -r language model mode words sentence <<< "${row}"
  args=(segment)
  if [ "${words}" != "-" ]; then
    entries="${words//,/$'\n'}"
    printf '%s\n' "${entries//=/$'\t'}" > "${words_file}"
    args+=(--user-words "${words_file}")
  fi
  args+=("${repo_root}/models/${model}")
  expected="$(printf '%s\n' "${sentence}" | "${cli}" "${args[@]}")"
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "${language}" "${model}" "${mode}" "${words}" "${sentence}" "${expected}" >> "${out}"
done

echo "wrote ${out} ($(wc -l < "${out}") cases)"

# name <TAB> corpus <TAB> options of `litsea train` <TAB> SHA-256 of the model.
# None is trained with --adaboost: its weights come from a logarithm, whose
# last digit can depend on the system.
sha256() {
  if command -v sha256sum > /dev/null; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi | cut -d ' ' -f 1
}
trainings=(
  $'segmentation\tcorpus.txt\t'
  $'segmentation_options\tcorpus.txt\t--epochs 3 --prune 40 --tag-free'
  $'pos\tcorpus_pos.txt\t--pos'
  $'pos_options\tcorpus_pos.txt\t--pos --epochs 3 --stage2-features full --dominance 0.8'
)
: > "${corpora}/models.tsv"
for row in "${trainings[@]}"; do
  name="${row%%$'\t'*}"
  options="${row##*$'\t'}"
  corpus="${row#*$'\t'}"
  corpus="${corpus%%$'\t'*}"
  # shellcheck disable=SC2086 # the options are words
  "${cli}" train -l japanese ${options} "${corpora}/${corpus}" "${work}/${name}.model" 2> /dev/null
  printf '%s\t%s\n' "${row}" "$(sha256 "${work}/${name}.model")" >> "${corpora}/models.tsv"
done
echo "wrote ${corpora}/models.tsv ($(wc -l < "${corpora}/models.tsv") models)"
