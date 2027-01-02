# Two-Stage Tagging

A POS model decides in **two stages** (issue #147): first where the words
start, and then the tag of each word. `litsea train --pos` makes one, and
[`segment_with_pos()`](../litsea/segmenter.md#segment_with_pos) uses it.

## How it works

Two-stage tagging never scores POS classes at the character level:

1. **Stage 1** segments with a binary boundary classifier -- one weight per
   feature, as in a segmentation model, so it runs at the same speed.
2. **Stage 2** tags each *word* stage 1 produces, using a candidate-tag
   lexicon built from the training corpus plus a word-level classifier
   (the `[lexicon]` and `[tagger]` sections of the [model
   file](../advanced/model-file-format.md#format-specification)):
   - A surface with a single observed tag, or one that covers at least the
     `dominance` fraction of its training occurrences, is tagged with **no
     classifier call at all**.
   - An ambiguous known surface is scored only over its observed candidate
     tags (a masked argmax), not all of the stage-2 UPOS classes (up to 17).
   - An unknown surface falls back to the full-class argmax.

A word that is whitespace alone is not looked up at all: it is `X` with every
model and for every space character (issue #597).

With a user dictionary (see [Prediction
Pipeline](prediction-pipeline.md#user-dictionary)), its registered words
also constrain the stage-1 boundaries, and a word whose surface is a tagged
dictionary word (issues #264 and #276) gets the registered tag ahead of the
lexicon and the classifier, and ahead of the `X` of a space; the other words'
tags do not change.

Since a word averages more characters than one, and most words are either
unambiguous or skip the classifier entirely, stage 2's total cost is a
small fraction of per-character multiclass scoring. This is what makes the
POS path nearly as fast as plain segmentation: the historical joint
architecture (removed in favor of two-stage) scored every one of its 18
`B-<UPOS>` / `O` labels at every character position and ran 1.8-2.8x slower
on the same corpora.

## A methodology note: use enough training epochs

An epoch sweep (10 to 150 epochs) during the two-stage rollout showed that
model quality keeps improving well past the 10-epoch convention older
models were trained with, and plateaus at around 50 epochs on the UD GSD
training sets. In particular, stage 1's boundary-only features need more
epochs than richer per-character feature sets to converge on the same
corpus. **The bundled two-stage models use 50 epochs**, except
`korean_pos.model`, which a dev-split sweep on the space-preserving corpus
(issue #198) settled at 20 (see [Pre-trained
Models](../pre-trained-models.md#korean_posmodel)); when retraining, a
one-shot low-epoch run will understate the quality the architecture can
reach.

## Measured quality and throughput

Held-out figures are from `litsea evaluate` on the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK test
splits and the test split of HVULao_NLP (see [Pre-trained Models](../pre-trained-models.md)). Throughput is
`cargo bench -- external_corpus` on this project's development machine
(AMD Ryzen AI Max+ 395, pinned to one core; re-measured in issue #318,
for Chinese in issue #331, and for Japanese, English and Thai in issue #336;
not dedicated, idle hardware), and was not measured again when the Korean,
English, Vietnamese, French and Spanish models were retrained in issue
\#501, which changed the instructions of `litsea segment` on their
bench corpora by 0.6% at most; run-to-run spread is noticeable -- see
[Benchmarking](../advanced/benchmarking.md) for the methodology and its
limits.

| Language | Word F1 | Tagged F1 | Throughput |
|----------|---------|-----------|------------|
| Japanese | 97.19% | 93.16% | 8.44M chars/s‡ |
| Chinese (GSD / GSDSimp) | 90.97% / 90.95% | 82.29% / 82.18% | 8.72M chars/s\* |
| Korean | 99.89% | 94.07% | 11.27M chars/s |
| English | 98.58% | 90.78% | 13.89M chars/s‡ |
| Thai | 89.12% | 78.06% | 12.12M chars/s§ |
| Classical Chinese¶ | 98.03% | 87.72% | not measured |
| Vietnamese† | 91.01% | 80.33% | not measured |
| Cantonese‖ | 86.82% | 74.37% | not measured |
| Lao†† | 85.99% | 78.36% | not measured |
| French‡‡ | 99.78% | 94.85% | not measured |
| Classical Tibetan§§ | 91.69% | 87.00% | not measured |
| Spanish¶¶ (GSD / AnCora) | 99.80% / 99.94% | 93.29% / 96.17% | not measured |
| Portuguese‖‖ (Alienista / Porttinari) | 99.80% / 99.93% | 92.46% / 94.92% | not measured |
| Russian††† (GSD / Taiga) | 99.40% / 99.36% | 94.26% / 94.25% | not measured |
| German‡‡‡ (PUD, Wikipedia / GSD) | 99.84% / 99.88% | 91.16% / 93.25% | not measured |
| Persian§§§ | 99.73% | 94.66% | not measured |
| Indonesian¶¶¶ (PUD, Wikipedia / GSD / CSUI) | 99.60% / 99.58% / 99.34% | 92.47% / 92.86% / 92.59% | not measured |
| Hebrew‖‖‖ (IAHLTwiki / IAHLTknesset) | 96.56% / 96.98% | 89.74% / 91.44% | not measured |
| Turkish†††† (PUD, Wikipedia / BOUN) | 99.57% / 99.33% | 83.88% / 90.26% | not measured |
| Romanian‡‡‡‡ (RRT / SiMoNERo) | 99.71% / 99.90% | 94.30% / 95.69% | not measured |
| Dutch§§§§ (LassySmall / Alpino) | 99.93% / 99.96% | 94.05% / 93.22% | not measured |
| Czech¶¶¶¶ (PUD, Wikipedia / CAC) | 99.83% / 100.00% | 95.11% / 97.14% | not measured |
| Italian‖‖‖‖ (PUD, Wikipedia / ParlaMint / MarkIT / TWITTIRO) | 99.84% / 99.95% / 99.92% / 99.44% | 90.77% / 93.96% / 92.19% / 89.17% | not measured |
| Hindi††††† (PUD, Wikipedia) | 100.00% | 93.42% | not measured |
| Arabic‡‡‡‡‡ (PUD, Wikipedia) | 99.45% | 93.09% | not measured |
| Afrikaans‡‡‡‡‡‡ (AfriBooms) | 99.94% | 96.46% | not measured |
| Marathi‡‡‡‡‡‡‡ (UFAL) | 100.00% | 87.77% | not measured |
| Polish§§§§§ (PUD, Wikipedia / NKJP1M-SGJP) | 99.86% / 99.90% | 95.81% / 96.73% | not measured |

\* Measured for issue #331 at a 1-minute load average of 2.8 to 6.6,
alternating with the previous `chinese_pos.model` (trained on UD
Chinese-GSD alone), which gave 8.99M chars/s in the same runs (9.94M in
issue #318): the retrained model runs at about 0.97 times its throughput.

‡ Measured for issue #336 at a 1-minute load average of 4.8 to 7.5,
alternating each benchmark with the models trained without the `TW`
character trigrams: the median of four runs each. Those models gave 9.84M
(Japanese), 16.07M (English) and 12.29M (Thai) chars/s in the same runs,
so the retrained models ran at 0.86, 0.86 and 1.01 times their
throughput; single pairs of runs ranged from 0.59 to 1.32 times, so read
the ratios as rough. The machine was busier than in issue #318, so
compare these rows with the others with care. The Thai row was measured
again for issue #343 (§).

§ Measured for issue #343 at a 1-minute load average of 1.9 to 3.2,
alternating each benchmark with the model trained without the `QW`
character 4-grams: the median of four runs each. That model gave 13.46M
chars/s in the same runs, so the retrained model ran at 0.90 times its
throughput; single pairs of runs ranged from 0.81 to 0.93 times.

¶ Per sentence on the UD Classical_Chinese-Kyoto test split, which shares
its works with the train split. On works held out of training, the model
scores 95.10% Word F1 and 80.71% Tagged F1 on average (see
[Classical Chinese](../language-support/classical-chinese.md#how-the-settings-were-chosen)).
Throughput was not measured: during issue #334 the development machine
was busy (1-minute load average 25 to 33), and `chinese-two-stage` ran at
2.84M chars/s in the same runs, a third of its figure above. Counted in
user-space instructions instead (`perf stat -e instructions:u`, `litsea
segment` on Kyoto's dev paragraphs, 333,200 characters), the model
took 584.0M instructions to tag the text and 814.0M to load, against
525.8M and 1,679.7M for `chinese_pos.model` on the same text.

† Trained on the train and dev splits of UD Vietnamese-VTB, so the test
split is its only held-out data (see
[Vietnamese](../language-support/vietnamese.md#training-on-train-and-dev)).
Throughput was not measured with `cargo bench`: during issue #333 the
development machine was running other work (1-minute load average 5 to
9). Counted in user-space instructions instead (`perf stat -e
instructions:u`, `litsea segment` on `viet_nam_phong_tuc.txt`,
528,883 characters), the model took 801.4M instructions to tag the text
and 296.8M to load, against 746.2M and 424.9M for `english_pos.model` on
the same text.

‖ UD Cantonese-HK has only a test split. The figures are pooled over three
of its four documents, each held out of training in turn, for models
trained the same way as the bundled one; on the fourth document, held out
of every choice, the model scores 84.55% Word F1 and 73.38% Tagged F1 (see
[Cantonese](../language-support/cantonese.md#how-the-settings-were-chosen)).
Throughput was not measured with `cargo bench` in issue #382. Counted in
user-space instructions instead (`perf stat -e instructions:u`, `litsea
segment` on `zukwaa_kingtaam.txt`, 84,682 characters, the median of
three runs), the model took 171.1M instructions to tag the text and
1,925.3M to load, against 130.3M and 1,680.0M for `chinese_pos.model` on
the same text.

†† On the 980 sentences of the HVULao_NLP test split that the dataset
tags, with its 28 tags mapped to UPOS (see
[Lao](../language-support/lao.md#pos-tags)). Throughput was not measured
with `cargo bench` in issue #388. Counted in user-space instructions
instead (`perf stat -e instructions:u`, `litsea segment` on
`kotmai_aya.txt`, 85,103 characters, the median of three runs), the model
took 110.8M instructions to tag the text and 891.6M to load, against
139.7M and 640.5M for `thai_pos.model` on the same text.

‡‡ On the UD French-GSD test split (see
[French](../language-support/french.md#pre-trained-models) for the
ParisStories and Rhapsodie test splits).

§§ Pooled over the last fifth of the pages of three groups of texts, each
scored by a model trained on the other groups the way the bundled one is
(see [Classical
Tibetan](../language-support/classical-tibetan.md#pre-trained-models)).
Throughput was not measured with `cargo bench` in issue #416. Counted in
user-space instructions instead (`perf stat -e instructions:u`, `litsea
segment` on `jatakanidana.txt`, 222,234 characters, the median of
three runs), the model took 458.5M instructions to tag the text and 800.0M
to load.

¶¶ On the test splits of UD Spanish-GSD and Spanish-AnCora (see
[Spanish](../language-support/spanish.md#pre-trained-models) for treebanks
the model is not trained on). Throughput was not measured with `cargo
bench` in issue #474. Counted in user-space instructions instead (`perf
stat -e instructions:u`, `litsea segment` on
`los_pazos_de_ulloa.txt`, 488,918 characters, the least of three runs), the
model took 503.6M instructions to tag the text and 780.5M to load.

‖‖ On the test splits of UD Portuguese-Alienista and -Porttinari (see
[Portuguese](../language-support/portuguese.md#pre-trained-models) for the
other treebanks). Throughput was not measured with `cargo bench` in issue
\#465. Counted in user-space instructions instead (`perf stat -e
instructions:u`, `litsea segment` on `dom_casmurro.txt`, 367,535
characters, the least of three runs), the model took 420.1M instructions to
tag the text and 664.5M to load.

††† On the test splits of UD Russian-GSD and -Taiga (see
[Russian](../language-support/russian.md#pre-trained-models) for the kinds of
text of Taiga and for treebanks the model is not trained on). Throughput was
not measured with `cargo bench` in issue #467. Counted in user-space
instructions instead (`perf stat -e instructions:u`, `litsea segment` on
`step_istoriya_odnoy_poezdki.txt`, 176,441 characters, the least of three
runs), the model took 187.5M instructions to tag the text and 1,446.1M to
load. It is the largest bundled model; `cantonese_pos.model` took 960.1M to
load in the same measurement.

‡‡‡ On the Wikipedia sentences of UD German-PUD, and on the test split of UD
German-GSD, mended and typeset (see
[German](../language-support/german.md#pre-trained-models)). Throughput was not
measured with `cargo bench` in issue #439. Counted as for Russian, on
`der_prozess.txt` (448,576 characters), the model took 443.8M instructions
to tag the text and 389.2M to load.

§§§ On the test split of UD Persian-PerDT (see
[Persian](../language-support/persian.md#pre-trained-models)). Throughput was not
measured with `cargo bench` in issue #463. Counted as for Russian, on
`masalek_al_mohsenin.txt` (306,719 characters), the model took 507.3M
instructions to tag the text and 330.3M to load.

¶¶¶ On the Wikipedia sentences of UD Indonesian-PUD, on the test split of UD
Indonesian-GSD, mended, and on that of UD Indonesian-CSUI (see
[Indonesian](../language-support/indonesian.md#pre-trained-models)). Throughput
was not measured with `cargo bench` in issue #444. Counted as for Russian, on
`azab_dan_sengsara.txt` (280,747 characters), the model took 304.8M
instructions to tag the text and 207.7M to load.

‖‖‖ On the test splits of UD Hebrew-IAHLTwiki and Hebrew-IAHLTknesset (see
[Hebrew](../language-support/hebrew.md#pre-trained-models)). Throughput was not
measured with `cargo bench` in issue #442. Counted as for Russian, on
`tel_aviv.txt` (330,336 characters), the model took 558.8M instructions to tag the
text and 426.7M to load.

†††† On the Wikipedia sentences of UD Turkish-PUD and on the test split of UD
Turkish-BOUN, both cut in one way (see
[Turkish](../language-support/turkish.md#pre-trained-models)). Throughput was not
measured with `cargo bench` in issue #476. Counted as for Russian, on `kutuk.txt`
(543,525 characters), the model took 729.0M instructions to tag the text and 435.2M to
load.

‡‡‡‡ On the test splits of UD Romanian-RRT and Romanian-SiMoNERo, both cut in one way (see
[Romanian](../language-support/romanian.md#pre-trained-models)). Throughput was not
measured with `cargo bench` in issue #466. Counted as for Russian, on
`moara_cu_noroc.txt` (206,228 characters), the model took 218.1M instructions to tag the
text and 429.0M to load.

§§§§ On the test splits of UD Dutch-LassySmall (Wikipedia) and Dutch-Alpino (newspapers and
reports); see [Dutch](../language-support/dutch.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #432. Counted as for Russian, on `een_nagelaten_bekentenis.txt`
(432,960 characters), the model took 454.9M instructions to tag the text and 384.5M to load.

¶¶¶¶ On the 500 sentences of UD Czech-PUD that are from Wikipedia, and the sentences of the test split
of UD Czech-CAC that have all their numbers (see
[Czech](../language-support/czech.md#pre-trained-models)). Throughput was not measured with
`cargo bench` in issue #430. Counted as for Russian, on `tovarna_na_absolutno.txt`
(220,195 characters), the model took 206.4M instructions to tag the text and 797.6M to load.

‖‖‖‖ On the 500 sentences of UD Italian-PUD that are from Wikipedia, and the test splits of UD
Italian-ParlaMint (speeches), -MarkIT (essays of students) and -TWITTIRO (tweets); see
[Italian](../language-support/italian.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #446. Counted as for Russian, on `le_avventure_di_pinocchio.txt`
(233,046 characters), the model took 268.9M instructions to tag the text and 172.7M to load.

††††† On the 500 sentences of UD Hindi-PUD that are from Wikipedia; see
[Hindi](../language-support/hindi.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #539. Counted as for Russian, on `chandrakanta_santati.txt`
(128,211 characters), the model took 189.5M instructions to tag the text and 398.3M to load.

‡‡‡‡‡ On the 500 sentences of UD Arabic-PUD that are from Wikipedia; see
[Arabic](../language-support/arabic.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #540. Counted as for Russian, on `al_ajniha_al_mutakassira.txt`
(91,747 characters), the model took 146.9M instructions to tag the text and 703.0M to load.

‡‡‡‡‡‡ On the test split of UD Afrikaans-AfriBooms, documents of the government; see
[Afrikaans](../language-support/afrikaans.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #422. Counted as for Russian, on `kampstories.txt`
(45,701 characters), the model took 54.7M instructions to tag the text and 378.2M to load.

‡‡‡‡‡‡‡ On the test split of UD Marathi-UFAL, 47 sentences; see
[Marathi](../language-support/marathi.md#pre-trained-models). Throughput was not measured with
`cargo bench` in issue #455. Counted as for Russian, on `sphut_goshti.txt`
(219,192 characters), the model took 228.3M instructions to tag the text and 898.7M to load.

§§§§§ On the 500 sentences of UD Polish-PUD that are from Wikipedia, and on 194 texts of NKJP1M-SGJP
held out of training; see [Polish](../language-support/polish.md#pre-trained-models). Throughput was not
measured with `cargo bench` in issue #464. Counted as for Russian, on `nad_niemnem.txt`
(312,945 characters), the model took 318.6M instructions to tag the text and 1,522M to load.

Two observations worth keeping in mind:

- **Candidate-tag restriction is a real quality lever.** Restricting a
  known word's candidates to what was actually observed removes most
  opportunities to pick an implausible tag, which offsets scoring a
  smaller feature set per word.
- **Throughput varies by lexicon coverage.** Korean's high held-out
  unknown-word rate means a larger share of its words pay stage 2's
  full-class fallback rather than the cheap dominance-skip or
  candidate-masked paths. English sits at the other extreme since #198:
  ~43% of its tokens are spaces, every one of which skips the
  classifier entirely.

### Corpus protocol matters more than anything else here (issue #198)

The stage-1 classifier is only as good as the text it trained on. Until
issue #198 the two-stage training read a space-separated `word/POS`
corpus and reconstructed each sentence by concatenating word forms with
**no separator** — correct for Japanese and Chinese, whose real text has
no spaces, but for Korean and English it threw away the single strongest
boundary signal their input carries.

Training on the space-preserving corpus instead (issue #198) moved both languages onto their dedicated segmentation models'
level:

| Language | Word F1 before | Word F1 after | Tagged F1 before | Tagged F1 after |
|----------|----------------|---------------|------------------|-----------------|
| Korean | 94.01% | **99.88%** | 83.20% | **93.95%** |
| English | 77.55% | **98.30%** | 69.89% | **90.55%** |

(The "before" column is the real-world/spaced measurement from issue #196,
not the unspaced-protocol figure, so it is an apples-to-apples comparison
of what a user actually got.) Korean sat 0.03pt from `korean.model`'s
99.91%. English sat 0.01pt from the `english.model` of that time (98.31%);
since both were retrained with the `TW` character trigrams (issue #336),
they scored the same, 98.59%. The present models, trained with some sentences
joined into one line (issue #501), score 99.89% against 99.91% in Korean and
98.58% against 98.52% in English.

The unspaced corpus caused **two** distinct train/inference mismatches,
and both are now fixed:

1. **Stage 1** never saw the space characters that mark most word
   boundaries in these languages.
2. **Stage 2** was affected too, less obviously: its context features
   (`L1`-`L3` / `R1`-`R3` and `cl1`-`cl3` / `cr1`-`cr3`) read the
   surrounding characters, and at inference a word's neighbour is usually
   a space — but in unspaced training it was the next word's character
   instead. Since spaces are ~43% of tokens, essentially every word was
   affected.

Whitespace tokens get no stage-2 training row (they would be ~43% of rows
for one degenerate `X` class), and stage 2 tags them `X` itself, without the
lexicon and the classifier (issue #597). Until then, their tag came from the
lexicon entry that the spaces of the training data get, and a space that was
not in the training data was guessed as an unknown word: the full-width space
of `東京　大阪` was `PUNCT` in Japanese, and the one of `見　公。` was `PROPN`
in Classical Chinese. The entries are still in the lexicon, but have no effect.

Languages written without spaces, such as Japanese and Chinese, were
unaffected by all of this: the space-separated corpus matched nearly all of
their real input. Japanese and Classical Chinese have used the
space-preserving corpus since issue #591, and Chinese and Cantonese since
issue #594, for the few spaces between words in Latin letters (see
[Japanese](../language-support/japanese.md#training-corpus) and
[Chinese](../language-support/chinese.md#training-corpus)). Thai, added later (issue #332), is
written without spaces between most words but has them between phrases, and
was trained on the space-preserving corpus from the start: on the UD
Thai-TUD dev split, a segmentation model trained on the space-separated
corpus scored 6.5 points of Word F1 lower on the real, spaced text (see
[Thai](../language-support/thai.md#space-preserving-training)). Vietnamese
(issue #333) puts a space between syllables, and a word can contain spaces
(`sinh viên`), so only the space-preserving corpus keeps its words whole;
both of its models are trained on it. Stage 1 of `vietnamese_pos.model` has
the tag-dependent templates, so it decides the two gaps around a space one
by one, where `vietnamese.model` decides them together; spaces at the edges
of the sentence and in runs are tokens of their own in both (see
[Vietnamese](../language-support/vietnamese.md#deciding-a-space-once)). Lao
(issue #388) is written like Thai, and both of its models are trained on the
space-preserving corpus too: on a dev split of HVULao_NLP, a segmentation
model trained on the space-separated corpus scored 4.01 points of Word F1
lower (standard error 0.25). As for Vietnamese, `lao.model` decides the two
gaps around a space together and stage 1 of `lao_pos.model` decides them one
by one (see [Lao](../language-support/lao.md#feature-templates)). French
(issue #437) is written with spaces between words, like English, and both of
its models are trained on the space-preserving corpus too (see
[French](../language-support/french.md)), as are those of
Spanish (issue #474; see [Spanish](../language-support/spanish.md)),
Portuguese (issue #465; see
[Portuguese](../language-support/portuguese.md)), Russian (issue #467; see
[Russian](../language-support/russian.md)), German (issue #439; see
[German](../language-support/german.md)), Persian (issue #463; see
[Persian](../language-support/persian.md)), Indonesian (issue #444; see
[Indonesian](../language-support/indonesian.md)), Hebrew (issue #442; see
[Hebrew](../language-support/hebrew.md)), Turkish (issue #476; see
[Turkish](../language-support/turkish.md)), Romanian (issue #466; see
[Romanian](../language-support/romanian.md)), Dutch (issue #432; see
[Dutch](../language-support/dutch.md)), Czech (issue #430; see
[Czech](../language-support/czech.md)), Italian (issue #446; see
[Italian](../language-support/italian.md)), Hindi (issue #539; see
[Hindi](../language-support/hindi.md)), Arabic (issue #540; see
[Arabic](../language-support/arabic.md)), Afrikaans (issue #422; see
[Afrikaans](../language-support/afrikaans.md)), Marathi (issue #455; see
[Marathi](../language-support/marathi.md)) and Polish (issue #464; see
[Polish](../language-support/polish.md)). Classical
Tibetan (issue #416) has a space after most phrases, and its models are
trained on the space-preserving corpus as well (see
[Classical Tibetan](../language-support/classical-tibetan.md#training-corpus)).

## Choosing a stage-2 feature set

Stage 2's word-level tagger can be trained with three feature sets
(`--stage2-features` on `litsea train --pos`; see [Training
Models](../training-guide/training-models.md#word-segmentation-and-pos-tagging)),
trading tagging
quality for throughput. Segmentation quality is unaffected -- it is
decided entirely by stage 1. The Chinese column below is at 50 epochs,
matching `chinese_pos.model`; the note under the table explains where the
columns come from.

| Feature set | Chinese Tagged F1 (GSD / GSDSimp) | Korean Tagged F1 | English Tagged F1 | Thai Tagged F1 |
|-------------|-----|-----|-----|-----|
| `fast` (default) | 80.31% / 80.35% | 90.62% | 88.68% | 70.76% |
| `balanced` | 81.51% / 81.42% | 92.95% | 88.66% | 70.79% |
| `full` | **82.06% / 81.96%** | **93.33%** | **90.43%** | **71.82%** |

(Korean and English were re-swept on the space-preserving corpus for issue #198; those two columns are dev-split figures from that sweep. Korean's winner moved from `balanced` to
`full` as a result, and the same re-sweep settled `korean_pos.model` on
20 epochs; `english_pos.model` stays at 50. The Chinese column is from the
dev splits of UD Chinese-GSD and Chinese-GSDSimp, for models trained on
both, as `chinese_pos.model` is since issue #331. The Thai column is from
the UD Thai-TUD dev split at 20 epochs, the epoch count of
`thai_pos.model`, issue #332. All columns were measured before the `TW`
character trigrams; issue #336 retrained the Japanese, English and Thai
models with `TW` in stage 1, and issue #343 the Thai model with the `QW`
character 4-grams as well, keeping each model's feature set and epochs
without sweeping them again.)

For Japanese, `fast` alone reached 92.95% held-out tagged F1 (93.20%
since stage 1 gained `TW`, issue #336), so the bundled
`japanese_pos.model` uses it. For Chinese, `balanced` gives most of
`full`'s gain over `fast` (81.51% vs. 82.06% on GSD, 81.42% vs. 81.96% on
GSDSimp) at about twice `full`'s throughput (`litsea segment` pinned
to one core, issue #331), so `chinese_pos.model` uses `balanced` rather
than `full`. For Korean and
English on the space-preserving corpus, `full` is the clear winner
(Korean 93.33% vs. 92.95% for `balanced`; English 90.43% vs. ~88.7% for
either alternative), so both `korean_pos.model` and `english_pos.model`
use `full`. For Thai, `full` is about 1 point above `fast` and `balanced`
(about twice the standard error of the dev split), at 0.72 times
`balanced`'s throughput (13.3M against 18.4M chars/s with `litsea segment`
pinned to one core, 30-epoch models), so `thai_pos.model` also uses
`full`. For Classical Chinese (issue #334), the sets were compared on
works held out of training rather than on the dev split: `balanced` at 7
epochs scored 80.71% Tagged F1, `fast` at 7 epochs 80.63% (more than one
standard error below) and `full` at 5 epochs 80.67%
(within one standard error, but a 19.1 MB model against 5.8 MB), so
`classical_chinese_pos.model` uses `balanced`. For Vietnamese (issue #333),
`full` at 70 epochs gave the best dev Tagged F1 (73.93%), and at 50
epochs `full` was ahead of `fast` and `balanced` by about 0.3 points
(about twice the standard error), so `vietnamese_pos.model` uses `full`.
For Cantonese (issue #382), the sets were compared on documents of UD
Cantonese-HK held out of training: at 70 epochs `full` was 1.7 to 1.8
points of Tagged F1 above `balanced` and `fast`, so `cantonese_pos.model`
uses `full`, at 100 epochs (0.21 points above 70).
For Lao (issue #388), `balanced` at 50 epochs gave the best dev Tagged F1
(78.42%), 0.12 points above `fast` (standard error 0.05) and `full`
(standard error 0.11) at 50 epochs, so `lao_pos.model` uses `balanced`.
For French (issue #437), `french_pos.model` uses `full`, at 20 epochs
(see [French](../language-support/french.md#how-the-settings-were-chosen)).
For Classical Tibetan (issue #416), `full` at 20 epochs gave the best mean
Tagged F1 over three folds of texts held out of training (88.36%), 1.4
points above `balanced` and 1.6 above `fast` at the same epochs, so
`classical_tibetan_pos.model` uses `full`.
For Spanish (issue #474), `full` was 1.46 points of dev Tagged F1 above
`balanced` on UD Spanish-AnCora and 0.86 on Spanish-GSD (standard error
0.08 each), so `spanish_pos.model` uses `full`, at 10 epochs.
For Portuguese (issue #465), `full` was 0.6 to 1.4 points of dev Tagged F1
above `balanced` on each treebank, so `portuguese_pos.model` uses `full`, at
20 epochs.
For Russian (issue #467), `full` was 0.4 to 0.9 points of Tagged F1 above
`balanced` on held-out Wikipedia text, stories, reviews, questions and
social media, so `russian_pos.model` uses `full`, at 20 epochs.
For German (issue #439), `full` was 0.9 to 1.8 points of Tagged F1 above
`balanced` on held-out reviews, news and web text, so `german_pos.model` uses
`full`, at 20 epochs.
For Persian (issue #463), `full` was 1.0 points of dev Tagged F1 above
`balanced` (standard error 0.10), so `persian_pos.model` uses `full`, at 20
epochs.
For Indonesian (issue #444), `full` was 0.4 to 1.3 points of Tagged F1 above
`balanced` on held-out sentences of the three treebanks, so
`indonesian_pos.model` uses `full`, at 20 epochs.
For Hebrew (issue #442), `full` was 0.36 points of dev Tagged F1 above `balanced` on
UD Hebrew-IAHLTwiki (standard error 0.14) and level with it on Hebrew-IAHLTknesset, so
`hebrew_pos.model` uses `full`, at 40 epochs.
For Turkish (issue #476), `full` was 0.74 points of dev Tagged F1 above `balanced` on UD
Turkish-BOUN (standard error 0.17), so `turkish_pos.model` uses `full`, at 10 epochs.
For Romanian (issue #466), `full` was 1.72 to 1.84 points of dev Tagged F1 above `balanced`
on UD Romanian-RRT (standard error 0.14), so `romanian_pos.model` uses `full`, at 10
epochs.
For Dutch (issue #432), `full` was 0.76 to 0.80 points of dev Tagged F1 above `balanced` on UD
Dutch-LassySmall (standard error 0.10), so `dutch_pos.model` uses `full`, at 10 epochs.
For Czech (issue #430), `full` was 0.59 points of Tagged F1 above `balanced` on held-out news of
UD Czech-PUD (standard error 0.07), so `czech_pos.model` uses `full`, at 10 epochs.
For Italian (issue #446), `full` was 1.82 to 2.21 points of Tagged F1 above `balanced` on
held-out sentences of the four treebanks, so `italian_pos.model` uses `full`, at 10 epochs.
For Hindi (issue #539), `full` was 1.41 points of Tagged F1 above `balanced` on held-out news of UD
Hindi-PUD, so `hindi_pos.model` uses `full`, at 10 epochs.
For Arabic (issue #540), it was 1.26 points on held-out news of UD Arabic-PUD, so `arabic_pos.model`
uses `full` at 10 epochs, too.
For Afrikaans (issue #422), it was 1.00 point on held-out text of six kinds, so `afrikaans_pos.model` uses
`full` at 10 epochs as well.
For Marathi (issue #455), it was 0.82 points on the dev split of UD Marathi-CMUPAN, and `marathi_pos.model` has
the same settings.
For Polish (issue #464), it was 0.60 points on held-out news of UD Polish-PUD and 0.76 on held-out texts of
NKJP1M-SGJP, and `polish_pos.model` has them too.
Retraining with a different
set is a matter of running `litsea train --pos --stage2-features <set>`
again; nothing else changes.
