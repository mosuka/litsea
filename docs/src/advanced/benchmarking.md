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
| `segment_short/<language>` | Segment a short sentence, one case for each language |
| `segment_long_japanese` | Process the full Bocchan novel (~314 KB) |
| `external_corpus/*` | Corpus throughput, mirroring tokenizer-speed-bench (see below) |
| `segment_into/*` | `segment()` vs. the buffer-reusing `segment_into()`, and `segment_with_pos()` vs. `segment_with_pos_into()`, on the `external_corpus` corpora (see below) |
| `char_type_hiragana` | Character type classification |
| `train_one_sentence` | Train a segmentation model from a corpus of one sentence |

Models are loaded synchronously with `Model::open` — no async runtime is involved in the benchmarks.

## Corpus Throughput (`external_corpus`)

The `external_corpus` group reproduces the litsea benches of the external
[tokenizer-speed-bench](https://github.com/mosuka/tokenizer-speed-bench)
harness in-repo, so throughput regressions can be caught with `cargo bench`
alone. The Japanese, Korean, Chinese and English cases below have a
counterpart there that measures the same model on the same corpus (the
external harness has no corpus of the other languages):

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
| `classical_tibetan` | classical_tibetan.model | jatakanidana.txt |
| `classical_tibetan-two-stage` | classical_tibetan_pos.model | jatakanidana.txt |
| `spanish` | spanish.model | los_pazos_de_ulloa.txt |
| `spanish-two-stage` | spanish_pos.model | los_pazos_de_ulloa.txt |
| `portuguese` | portuguese.model | dom_casmurro.txt |
| `portuguese-two-stage` | portuguese_pos.model | dom_casmurro.txt |
| `russian` | russian.model | step_istoriya_odnoy_poezdki.txt |
| `russian-two-stage` | russian_pos.model | step_istoriya_odnoy_poezdki.txt |
| `german` | german.model | der_prozess.txt |
| `german-two-stage` | german_pos.model | der_prozess.txt |
| `persian` | persian.model | masalek_al_mohsenin.txt |
| `persian-two-stage` | persian_pos.model | masalek_al_mohsenin.txt |
| `indonesian` | indonesian.model | azab_dan_sengsara.txt |
| `indonesian-two-stage` | indonesian_pos.model | azab_dan_sengsara.txt |
| `hebrew` | hebrew.model | tel_aviv.txt |
| `hebrew-two-stage` | hebrew_pos.model | tel_aviv.txt |
| `turkish` | turkish.model | kutuk.txt |
| `turkish-two-stage` | turkish_pos.model | kutuk.txt |
| `romanian` | romanian.model | moara_cu_noroc.txt |
| `romanian-two-stage` | romanian_pos.model | moara_cu_noroc.txt |
| `dutch` | dutch.model | een_nagelaten_bekentenis.txt |
| `dutch-two-stage` | dutch_pos.model | een_nagelaten_bekentenis.txt |
| `czech` | czech.model | tovarna_na_absolutno.txt |
| `czech-two-stage` | czech_pos.model | tovarna_na_absolutno.txt |
| `italian` | italian.model | le_avventure_di_pinocchio.txt |
| `hindi` | hindi.model | chandrakanta_santati.txt |
| `arabic` | arabic.model | al_ajniha_al_mutakassira.txt |
| `afrikaans` | afrikaans.model | kampstories.txt |
| `marathi` | marathi.model | sphut_goshti.txt |
| `polish` | polish.model | nad_niemnem.txt |
| `italian-two-stage` | italian_pos.model | le_avventure_di_pinocchio.txt |
| `hindi-two-stage` | hindi_pos.model | chandrakanta_santati.txt |
| `arabic-two-stage` | arabic_pos.model | al_ajniha_al_mutakassira.txt |
| `afrikaans-two-stage` | afrikaans_pos.model | kampstories.txt |
| `marathi-two-stage` | marathi_pos.model | sphut_goshti.txt |
| `polish-two-stage` | polish_pos.model | nad_niemnem.txt |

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
| jatakanidana.txt | ~659 KB | The Jātaka-nidāna in Tibetan (D32), volume 34 of the Derge Kangyur, from [Esukhia's derge-kangyur](https://github.com/Esukhia/derge-kangyur) at commit a582cf47, whose README puts the text in the public domain — one side of a folio per line, 135 lines, with the page and line numbers removed and, where the edition gives two readings, the suggested one. It is not one of the training texts of classical_tibetan.model |
| los_pazos_de_ulloa.txt | ~505 KB | Los pazos de Ulloa (Emilia Pardo Bazán, 1886), Project Gutenberg eBook #18005, public domain — the novel from its first sentence to its last, one paragraph per line, with the volume and chapter headings and the `_` italic marks removed, and an em dash for the `--` of the transcription |
| dom_casmurro.txt | ~379 KB | Dom Casmurro (Machado de Assis, 1899), Project Gutenberg eBook #55752, public domain — the 148 chapters, one paragraph per line, without their numbers and titles and the `_` and `**` marks, and with an em dash for the `--` of the transcription. It is in the spelling of its time (`elle`, `commigo`), so it measures speed only |
| step_istoriya_odnoy_poezdki.txt | ~321 KB | Степь. История одной поездки (The Steppe, Anton Chekhov, 1888), ru.wikisource revision 5618373, public domain — the whole story, one paragraph per line, without the chapter numbers and the notes. It is in the spelling of today, with `«` `»`, and a no-break space before a dash |
| der_prozess.txt | ~463 KB | Der Prozess (The Trial, Franz Kafka, 1925), Project Gutenberg eBook #69327, public domain — the ten chapters, one paragraph per line, without their headings and the afterword of the editor, Max Brod, which is still under copyright in the EU. It is in the spelling of its time (`daß`, `mußte`), with `„` `“` |
| masalek_al_mohsenin.txt | ~552 KB | مسالک المحسنین (Masālek al-moḥsenin, Abd al-Rahim Talibov, 1323 AH, 1905-1906), fa.wikisource, public domain — the text of the book, one paragraph per line, without what the editor of the edition of 1977 added (a preface, footnotes and words in square brackets), the dedication and the headings |
| azab_dan_sengsara.txt | ~281 KB | Azab dan Sengsara (Merari Siregar, 1920, who died in 1941), id.wikisource, public domain — the nine chapters, one paragraph per line, without the headings and the footnotes |
| tel_aviv.txt | ~587 KB | תל־אביב (Tel Aviv, the translation of Theodor Herzl's Altneuland by Nahum Sokolow, who died in 1936; Warsaw, 1902), [Project Ben-Yehuda](https://github.com/projectbenyehuda/public_domain_dump), public domain — 1,840 paragraphs, one per line |
| kutuk.txt | ~602 KB | 59 short stories of Ömer Seyfettin, who died in 1920, among them Kütük, tr.wikisource, public domain — 3,660 paragraphs, one per line, without the titles and the notes |
| moara_cu_noroc.txt | ~226 KB | Moara cu noroc (The Mill of Luck, Ioan Slavici, 1881, who died in 1925), ro.wikisource, public domain — the whole novella, 1,004 paragraphs, one per line, without the numbers of the chapters |
| een_nagelaten_bekentenis.txt | ~434 KB | Een nagelaten bekentenis (A Posthumous Confession, Marcellus Emants, 1894, who died in 1923), nl.wikisource, public domain — the whole novel, 1,511 paragraphs, one per line |
| tovarna_na_absolutno.txt | ~249 KB | Továrna na absolutno (The Absolute at Large, Karel Čapek, 1922, who died in 1938), cs.wikisource, public domain — the 30 chapters, 903 paragraphs, one per line, without the titles, the footnotes and the preface of a later edition |
| le_avventure_di_pinocchio.txt | ~241 KB | Le avventure di Pinocchio (Carlo Collodi, 1883, who died in 1890), the edition of 1902 of R. Bemporad & figlio, it.wikisource, public domain — the 36 chapters, 1,708 paragraphs, one per line, without the titles |
| chandrakanta_santati.txt | ~328 KB | Chandrakanta Santati (चंद्रकांता संतति, Devaki Nandan Khatri, 1896, who died in 1913), hi.wikisource, public domain — part 17, 17 chapters, 537 paragraphs, one per line, without the titles and the notes |
| al_ajniha_al_mutakassira.txt | ~167 KB | The Broken Wings (الأجنحة المتكسرة, Kahlil Gibran, 1912, who died in 1931), ar.wikisource, public domain — the foreword and the ten chapters, 261 paragraphs, one per line, without the titles |
| kampstories.txt | ~48 KB | Camp Stories (Kampstories, C. Louis Leipoldt, 1924, who died in 1947), Project Gutenberg, public domain — three of the eleven stories, 246 paragraphs, one per line, without the titles |
| sphut_goshti.txt | ~578 KB | Miscellaneous Stories, part 4 (स्फुट गोष्टी भाग ४ था, Hari Narayan Apte, 1915, who died in 1919), Marathi Wikisource, public domain — six chapters, 196 paragraphs, one per line |
| nad_niemnem.txt | ~339 KB | On the Niemen (Nad Niemnem, Eliza Orzeszkowa, 1888, who died in 1910), the edition of 1938, whose spelling is that of today, Polish Wikisource, public domain — the six chapters of volume 1, 1,115 paragraphs, one per line |

Numbers are comparable to, but not identical with, the published
tokenizer-speed-bench figures, for two methodological reasons: Criterion
uses in-process warmup and sampling instead of 101 process-interleaved
single passes, and `cargo bench` inherits litsea's tuned release profile
(thin LTO, single codegen unit) while the external bench crates build with
the default release profile.

## API Comparison (`segment_into`)

The `segment_into` group pairs the owned-output `segment()` API against
the buffer-reusing `segment_into()` API (issue #184) on the same
segmentation corpora as `external_corpus` (same per-line workload,
chars/sec via `Throughput::Elements`):

| Bench ID | API |
|----------|-----|
| `<language>-strings` | `segment()` (one `String` per token, fresh scratch per call) |
| `<language>-ranges` | `segment_into()` with one reused `SegmentBuffer` |
| `<language>-two-stage-strings` | `segment_with_pos()` with the `*_pos.model` of the language |
| `<language>-two-stage-ranges` | `segment_with_pos_into()` with one reused `SegmentBuffer` (issue #318) |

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
- **Prediction** at each position depends on the number of feature templates, which is constant per model: that of the language (46 for Japanese; see [Supported Languages](../language-support/overview.md#supported-languages)), and 16 fewer for a tag-free model, whose tag-dependent pass is skipped (22 for `korean.model`; see [How Languages Differ](../language-support/overview.md#how-languages-differ)). Vietnamese's 3 `SY` templates count only next to a space, and Classical Tibetan's 7 only after a tsheg
- **Model loading** time is proportional to the model file size
