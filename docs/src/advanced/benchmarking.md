# Benchmarking

Litsea includes a Criterion benchmark suite for measuring performance.

## Running Benchmarks

```sh
cargo bench --bench bench
```

Or via the Makefile:

```sh
make bench
```

## Benchmark Suite

The benchmarks are defined in `litsea/benches/bench.rs`:

| Benchmark | Description |
|-----------|------------|
| `segment_short/adaboost/{japanese,chinese,korean,english,thai,classical_chinese,vietnamese,cantonese,lao,french}` | Segment a short sentence (AdaBoost) |
| `segment_long_japanese/adaboost` | Process the full Bocchan novel (~314 KB) |
| `external_corpus/*` | Corpus throughput, mirroring tokenizer-speed-bench (see below) |
| `segment_into/*` | `segment()` vs. the buffer-reusing `segment_into()`, and `segment_with_pos()` vs. `segment_with_pos_into()`, on the `external_corpus` corpora (see below) |
| `char_type_hiragana` | Character type classification |
| `add_corpus` | Corpus ingestion for training |
| `predict_adaboost` | Single AdaBoost prediction |

Models are loaded synchronously with `load_model_from_path` — no async runtime is involved in the benchmarks.

## Corpus Throughput (`external_corpus`)

The `external_corpus` group reproduces the litsea benches of the
external [tokenizer-speed-bench](https://github.com/mosuka/tokenizer-speed-bench)
harness in-repo, so throughput regressions can be caught with
`cargo bench` alone. Every case below except the Thai, Classical Chinese,
Vietnamese, Cantonese, Lao and French ones has a counterpart there that measures
the same model on the same corpus (the external harness has no Thai,
Classical Chinese, Vietnamese, Cantonese, Lao or French corpus):

```sh
cargo bench --bench bench -- external_corpus
```

| Bench id | Model | Corpus |
|----------|-------|--------|
| `japanese` | japanese.model | wagahaiwa_nekodearu.txt |
| `japanese-two-stage` | japanese_pos.model | wagahaiwa_nekodearu.txt |
| `korean` | korean.model | mujeong.txt |
| `korean-two-stage` | korean_pos.model | mujeong.txt |
| `chinese` | chinese.model | rulin_waishi.txt |
| `chinese-two-stage` | chinese_pos.model | rulin_waishi.txt |
| `english` | english.model | pride_and_prejudice.txt |
| `english-two-stage` | english_pos.model | pride_and_prejudice.txt |
| `thai` | thai.model | phraratchaphongsawadan.txt |
| `thai-two-stage` | thai_pos.model | phraratchaphongsawadan.txt |
| `classical_chinese` | classical_chinese.model | shiji.txt |
| `classical_chinese-two-stage` | classical_chinese_pos.model | shiji.txt |
| `vietnamese` | vietnamese.model | viet_nam_phong_tuc.txt |
| `vietnamese-two-stage` | vietnamese_pos.model | viet_nam_phong_tuc.txt |
| `cantonese` | cantonese.model | zukwaa_kingtaam.txt |
| `cantonese-two-stage` | cantonese_pos.model | zukwaa_kingtaam.txt |
| `lao` | lao.model | kotmai_aya.txt |
| `lao-two-stage` | lao_pos.model | kotmai_aya.txt |
| `french` | french.model | madame_bovary.txt |
| `french-two-stage` | french_pos.model | madame_bovary.txt |

The `*-two-stage` benches were added alongside the [two-stage
architecture](../algorithm/two-stage-tagging.md) (#147/#169).

One iteration segments every line of the corpus (unfiltered, like the
external harness), and the group sets `Throughput::Elements` to the
corpus's newline-free character count, so Criterion's `elem/s` figures
read directly as **chars/sec**.

The corpora live in `resources/`; the first four are byte-identical to the
external harness:

| Corpus | Size | Source |
|--------|------|--------|
| wagahaiwa_nekodearu.txt | ~1.1 MB | 吾輩は猫である (Natsume Soseki), Aozora Bunko, public domain |
| mujeong.txt | ~786 KB | 무정 (Yi Kwang-su, 1917), ko.wikisource, public domain — naturally spaced modern Korean, matching the space-aware korean.model |
| rulin_waishi.txt | ~985 KB | 儒林外史 (Wu Jingzi), zh.wikisource, public domain — Traditional Chinese, matching UD Chinese-GSD |
| pride_and_prejudice.txt | ~688 KB | Pride and Prejudice (Jane Austen), Project Gutenberg eBook #1342, public domain — naturally spaced English, matching the space-aware english.model |
| phraratchaphongsawadan.txt | ~979 KB | พระราชพงศาวดาร ฉบับพระราชหัตถเลขา (the Royal Autograph Chronicle), part 1, 1912 edition of the History Club of Siam, th.wikisource, public domain — Thai text with spaces between phrases, as thai.model is trained on |
| shiji.txt | ~991 KB | 史記 (Sima Qian), 85 chapters, zh.wikisource (維基文庫點校本), public domain — Classical Chinese without punctuation, like the UD Classical_Chinese-Kyoto text classical_chinese.model is trained on |
| viet_nam_phong_tuc.txt | ~707 KB | Việt Nam phong tục (Phan Kế Bính, 1915), the preface and the 98 articles, vi.wikisource, public domain — Vietnamese prose with a space between syllables, in the spelling of the transcribed edition (the syllables of many compounds joined by hyphens, as in `giáo-dục`); tables left out |
| zukwaa_kingtaam.txt | ~253 KB | 俗話傾談 (邵紀棠, Qing dynasty), the six volumes, zh.wikisource, public domain — Cantonese dialogue within literary narration, in older spellings (嘅, 咗 and 喺 do not occur); smaller than the other corpora, as no larger public-domain Cantonese text was found |
| kotmai_aya.txt | ~251 KB | ກົດໝາຍອາຍາ (the Criminal Law of the Lao PDR, 9 November 2005), wikisource.org revision 697222 (the outline copies of the headings removed) — official texts of a legislative nature are not protected by copyright in Laos, according to Wikimedia Commons' copyright rules for Laos (Law No. 50/NA of 2023 on Intellectual Property); the law itself was not consulted. It writes the vowel am as U+0ECD U+0EB2 throughout and has almost no spaces between phrases, so it measures speed only; no public-domain Lao literary text was found in Unicode |
| madame_bovary.txt | ~713 KB | Madame Bovary (Gustave Flaubert, 1857), Project Gutenberg eBook #14155, public domain — the novel from its first sentence to its last, one paragraph per line, with the part and chapter headings and the `_` italic marks removed. It writes the apostrophe as U+2019 and puts no space before `;` `:` `!` `?`, the `tight` style of [French](../language-support/french.md#typography) |

Numbers are comparable to, but not identical with, the published
tokenizer-speed-bench figures, for two methodological reasons: Criterion
uses in-process warmup and sampling instead of 101 process-interleaved
single passes, and `cargo bench` inherits litsea's tuned release profile
(thin LTO, single codegen unit) while the external bench crates build with
the default release profile.

## API Comparison (`segment_into`)

The `segment_into` group pairs the owned-output `segment()` API against
the buffer-reusing `segment_into()` API (issue #184) on the same ten
segmentation corpora as `external_corpus` (same per-line workload,
chars/sec via `Throughput::Elements`):

| Bench ID | API |
|----------|-----|
| `japanese-strings` / `korean-strings` / `chinese-strings` / `english-strings` / `thai-strings` / `classical_chinese-strings` / `vietnamese-strings` / `cantonese-strings` / `lao-strings` / `french-strings` | `segment()` (one `String` per token, fresh scratch per call) |
| `japanese-ranges` / `korean-ranges` / `chinese-ranges` / `english-ranges` / `thai-ranges` / `classical_chinese-ranges` / `vietnamese-ranges` / `cantonese-ranges` / `lao-ranges` / `french-ranges` | `segment_into()` with one reused `SegmentBuffer` |
| `japanese-two-stage-strings` / `korean-two-stage-strings` / `chinese-two-stage-strings` / `english-two-stage-strings` / `thai-two-stage-strings` / `classical_chinese-two-stage-strings` / `vietnamese-two-stage-strings` / `cantonese-two-stage-strings` / `lao-two-stage-strings` / `french-two-stage-strings` | `segment_with_pos()` with the `*_pos.model` of the language |
| `japanese-two-stage-ranges` / `korean-two-stage-ranges` / `chinese-two-stage-ranges` / `english-two-stage-ranges` / `thai-two-stage-ranges` / `classical_chinese-two-stage-ranges` / `vietnamese-two-stage-ranges` / `cantonese-two-stage-ranges` / `lao-two-stage-ranges` / `french-two-stage-ranges` | `segment_with_pos_into()` with one reused `SegmentBuffer` (issue #318) |

Compare the two ids of a language within one run: their difference is the
per-call allocation cost the buffer-reusing API removes. The scoring work
is identical (`segment()` is a wrapper over `segment_into()`, and
`segment_with_pos()` over `segment_with_pos_into()`).

```sh
cargo bench -- segment_into
```

### Engine vs. CLI Numbers

Everything in this chapter measures **single-threaded engine throughput**.
The CLI's `segment --threads N` (issue #185) additionally scales
wall-clock batch time across cores at the process level; those two kinds
of numbers are not comparable — a `--threads 8` wall-clock figure is not
an engine speedup, and engine chars/sec figures say nothing about CLI
thread scaling. When reporting CLI-level scaling, state the thread count
and measure with the same paired discipline described below.

### Run-to-Run Variance

The published figures in this book (including the throughput figures on
the [Two-Stage Tagging](../algorithm/two-stage-tagging.md) and
[Pre-trained Models](../pre-trained-models.md) pages) are measured on this
project's development machine, not dedicated, idle benchmarking
hardware. Three
consecutive `external_corpus` runs of the same build showed spreads of
10-20% on individual bench ids -- large enough that a single run should
not be read as a precise figure. Where a page reports a range or an
explicit "N runs" note, that reflects this variance directly; where a
single number is given, treat it as accurate to roughly this same range.
Comparing two models measured *in the same run* (rather than against a
previously published number from a different run) cancels out most of
this variance, since both models see the same machine state.

## HTML Reports

Criterion generates detailed HTML reports with statistics and comparison graphs at:

```text
target/criterion/report/index.html
```

No extra tool is needed: Criterion draws the charts with gnuplot when it is installed, and otherwise with its built-in `plotters` backend, which the workspace enables.

Open this file in a browser after running benchmarks to view:

- Iteration times with confidence intervals
- Throughput measurements
- Comparison with previous runs (automatic regression detection)

## Release Profile

`cargo bench` inherits the release profile, which enables thin LTO and a
single codegen unit (see the workspace `Cargo.toml`). Benchmark numbers
therefore reflect the optimized configuration that release binaries ship
with; a plain `cargo build` (dev profile) is significantly slower and not
representative.

## Interpreting Results

Key performance factors:

- **Segmentation** is linear in input length (O(n))
- **Character classification** is a table lookup for characters up to U+FFFF (the 64 KiB table of each language is built once, on its first lookup) and a `match` on character ranges above
- **Prediction** at each position depends on the number of feature templates, which is constant per model: 46 for Japanese, 45 for Thai and Lao, 42 for Chinese/English/Cantonese/French, 41 for Vietnamese (the 3 `SY` templates only next to a space), 38 for Korean and Classical Chinese, and 16 fewer for a tag-free model, whose tag-dependent pass is skipped (the bundled `korean.model`, `english.model`, `classical_chinese.model`, `vietnamese.model`, `cantonese.model`, `lao.model` and `french.model` are tag-free, so they score 22, 26, 22, 25, 26, 29 and 26)
- **Model loading** time is proportional to the model file size
