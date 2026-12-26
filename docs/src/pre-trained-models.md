# Pre-trained Models

Litsea ships with several pre-trained models in the `models/` directory.

## Downloading a model

The models live in the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory of the repository, and each release attaches every language model as an individual asset:

```text
https://github.com/mosuka/litsea/releases/download/<tag>/japanese.model
https://github.com/mosuka/litsea/releases/download/<tag>/japanese_pos.model
...
```

Those URLs are stable per release, and small enough to fetch only what you need (86 KB to 16 MB each). Two consequences:

- The CLI takes one directly (it is always built with the `remote_model` feature), and so does the library with `remote_model` enabled: `litsea segment -l japanese https://github.com/mosuka/litsea/releases/download/<tag>/japanese.model`.
- The [WebAssembly binding](bindings/wasm.md), which has no `fromUri`, can `fetch` one in the page and pass the bytes to `Segmenter.fromBytes`.

Pinning a release tag rather than `main` keeps a deployment on one set of model weights; the models are retrained between releases, and held-out scores move with them.

## Model Catalog

The word segmentation models are evaluated on the held-out test split of
their training treebank (sentences never seen during training), except
`cantonese.model`: its treebank has only a test split, so it is scored on
documents held out of training (see
[Cantonese](language-support/cantonese.md#how-the-settings-were-chosen)),
`classical_tibetan.model`, whose corpus has no test split either (see
[Classical Tibetan](language-support/classical-tibetan.md#pre-trained-models)),
and `lao.model`, which is scored on the test split of HVULao_NLP, a
dataset rather than a treebank. **Word F1**
scores exact word matches; **Boundary F1** scores individual boundary
decisions. Note that the `train` command prints *in-sample* metrics
(measured on the training data itself), which are higher than these
held-out figures.

**Algorithm note**: the segmentation models (`<language>.model`) are trained
as a 2-class (boundary/non-boundary) Averaged Perceptron and then collapsed
to scalar per-feature weights (issue #165) -- the file is still the plain
AdaBoost text format the engine has always loaded, and
`Segmenter::with_learner` / `AdaBoost::load_model_from_path` work unchanged.
The collapse is a lossless transform (see
`scripts/collapse_binary_perceptron.py`'s docstring for the derivation), not
an approximation: a perceptron trained this way reaches substantially higher
held-out quality than AdaBoost's presence-stump weak learners on the same
corpus and templates, at the cost of a larger model file (more distinct
features get non-zero weight) and a training procedure that goes through
`train --perceptron` (see [Training Procedure](#training-procedure) below)
rather than plain `train`.

### japanese.model

| Property | Value |
|----------|-------|
| Language | Japanese |
| Training Corpus | UD Japanese-GSD |
| Epochs | 100 |
| Feature Templates | all 46, including `WC` and the `TW` character trigrams (issue #336) |
| Pruned To | top 80,000 features by \|weight\| |
| Word F1 (held-out) | 97.20% |
| Boundary F1 (held-out) | 98.79% |
| File Size | ~2.5 MB |

Retrained with the `TW` character trigrams (issue #336): held-out Word F1
rose from 96.70% to 97.20%. Of the settings within one standard error of
the best dev score, 100 epochs pruned to 80,000 features is the smallest.

### korean.model

| Property | Value |
|----------|-------|
| Language | Korean |
| Training Corpus | UD Korean-GSD (space-preserving TSV corpus), some sentences joined into one line (3,611 lines) |
| Epochs | 30 |
| Feature Templates | tag-free (pointwise, issue #183) |
| Pruned To | not pruned (3,112 features) |
| Word F1 (held-out) | 99.88% |
| Boundary F1 (held-out) | 99.95% |
| File Size | ~85 KB |

The Korean model is trained and evaluated on text that preserves the
original inter-eojeol spaces (each space is its own token; space tokens are
excluded from the F1 computation). Spaces mark most word boundaries in
Korean, so a model that sees them during training resolves the UD
Korean-GSD standard almost deterministically -- this is also why Korean's
feature count and file size stay small (there is little ambiguity left for
the model to learn). Japanese and Chinese are written without spaces, so
their protocol is unchanged.

The Korean model is additionally trained **without the 16 tag-dependent
feature templates** (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`, which read the
boundary decisions at the previous one to three positions): with the space
signal available, those templates measured as contributing nothing (99.91%
tag-free vs. 99.90% with them, with ~22% fewer features). A model with no
tag-dependent features is *pointwise* -- every position's decision depends
only on the input text -- so `segment()` skips its sequential scoring pass
entirely (issue #183). See [Tag-Free (Pointwise)
Models](#tag-free-pointwise-models) below for the trade-off in the other
languages.

### english.model

| Property | Value |
|----------|-------|
| Language | English |
| Training Corpus | UD English-EWT (space-preserving TSV corpus), 800 sentences added for titles and initials, some sentences joined into one line (10,567 lines) |
| Epochs | 100 |
| Feature Templates | tag-free (pointwise, issue #183), no WC features, with the `TW` character trigrams (issue #336) |
| Pruned To | top 10,000 features by \|weight\| |
| Word F1 (held-out) | 98.55% |
| Boundary F1 (held-out) | 99.26% |
| File Size | ~265 KB |

Like `korean.model`, `english.model` is trained and evaluated on text that
preserves the original spaces (each space is its own token, excluded from
the F1 computation); see [English](language-support/english.md) for the
space-preserving training protocol, the multiword-token (contraction)
handling, and the sweeps that picked the tag-free / no-WC configuration
(issue #183) and, with `TW`, 100 epochs and 10,000 features (issue #336).
`TW` raised held-out Word F1 from 98.31% to 98.59%. Joining some of the
training sentences (issue #501) then changed it to 98.55%, and raised it from
94.54% to 98.51% on lines of several sentences (see
[Preparing a Corpus](training-guide/preparing-corpus.md#several-sentences-per-line)).
English's residual boundary ambiguity (contractions,
hyphenated compounds, abbreviations like "U.S.") is why its held-out Word
F1 sits below Korean's near-deterministic 99.88%, even though both share
the same space-preserving recipe.

### chinese.model

| Property | Value |
|----------|-------|
| Language | Chinese (Simplified & Traditional) |
| Training Corpus | UD Chinese-GSD + UD Chinese-GSDSimp |
| Epochs | 150 |
| Pruned To | top 80,000 features by \|weight\| |
| Word F1 (held-out) | 90.46% (GSD, Traditional) / 90.33% (GSDSimp, Simplified) |
| Boundary F1 (held-out) | 95.52% / 95.50% |
| File Size | ~2.3 MB |

UD Chinese-GSDSimp holds the sentences of UD Chinese-GSD converted to
Simplified characters, so the Chinese models are trained on both train
splits and evaluated on both test splits (issue #331; see [Training
Procedure](#training-procedure) for the corpus). Trained on GSD alone, the
previous `chinese.model` scored 90.69% Word F1 on GSD but 80.68% on
GSDSimp. The combined model has more distinct features, and pruning it to
the previous 70,000 cost 0.9 to 1.6 points on the dev splits; at 150
epochs, every pruning level from 80,000 up stayed within one standard error
(about 0.27 points) of the best dev score.

### thai.model

| Property | Value |
|----------|-------|
| Language | Thai |
| Training Corpus | UD Thai-TUD (space-preserving TSV corpus) |
| Epochs | 10 |
| Feature Templates | with the tag features, the `TW` character trigrams (issue #336) and the `QW` character 4-grams (issue #343), no WC features |
| Pruned To | top 35,000 features by \|weight\| |
| Word F1 (held-out) | 89.05% |
| Boundary F1 (held-out) | 95.82% |
| File Size | ~1.2 MB |

Thai is written without spaces between most words, but its text has
spaces between phrases and sentences (11.3% of the word boundaries in the
TUD train split), so the model is trained and evaluated on the
space-preserving corpus like Korean and English (issue #332). It keeps
the tag-dependent templates: tag-free, it lost 0.86 points on the dev
split (measured before `TW`, issue #332). The `TW` character trigrams
raised its held-out Word F1 from 83.54% to 88.40% (issue #336), and the
`QW` character 4-grams to 89.05% (issue #343). Of the languages with a
held-out test split, only Lao scores lower (85.36%, on another dataset);
Cantonese, which has no train split, scores lower on documents held out
of training. See
[Thai](language-support/thai.md) for the character
types, the dev-split choices, the UD Thai-PUD figures and a comparison
with `Intl.Segmenter`.

### classical_chinese.model

| Property | Value |
|----------|-------|
| Language | Classical Chinese (文言) |
| Training Corpus | UD Classical_Chinese-Kyoto, as sentences followed by paragraphs |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), base templates only: no WC, `TW` or `QW` (22 of the 38 templates) |
| Pruned To | top 40,000 features by \|weight\| |
| Word F1 (held-out) | 98.31% per sentence, 98.16% per paragraph (test); 95.21% on works held out of training |
| Boundary F1 (held-out) | 99.28% / 99.37% (test) |
| File Size | ~1.2 MB |

Kyoto's dev and test splits are cut from the same works as its train
split, so the settings were chosen by leave-one-document-out over the 8
works of the train split instead of on the dev split (issue #334): each
work is held out of training in turn and scored per paragraph. The mean
over the 8 works is 95.21% Word F1, and the works range from 81.69%
(金剛般若波羅蜜經) to 99.15% (禮記); read the test score as one for works
the model has seen. See
[Classical Chinese](language-support/classical-chinese.md) for the
character types, the template comparison and the scores per work.

### vietnamese.model

| Property | Value |
|----------|-------|
| Language | Vietnamese |
| Training Corpus | UD Vietnamese-VTB train and dev (space-preserving TSV corpus), 25% of the sentences with their punctuation attached, 140 sentences added for titles, some sentences joined into one line (2,008 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `SY` syllable templates (issue #333): no WC, `TW` or `QW` (25 of the 41 templates) |
| Pruned To | not pruned (22,922 features) |
| Word F1 (held-out) | 90.88% (test); 87.43% on UD Vietnamese-TueCL |
| Boundary F1 (held-out) | 96.48% (test) |
| File Size | ~729 KB |

Vietnamese puts a space between syllables, and a word can contain spaces
(`sinh viên`), so the model is trained and evaluated on the
space-preserving corpus, and the segmenter decides the two gaps around a
single space together (issue #333). Unlike the other bundled models, it is
trained on the train and dev splits: VTB's train split is smaller than its
dev split, and the dev score was still rising with the share of train
used. Every setting was fixed on dev beforehand, with models trained on
train alone, and the test split was used only to score the bundled models. Looking up the pair of
syllables around each space in the same training data scores 90.75% on
the test split, and 80.03% on TueCL, whose punctuation is attached to the
words. See [Vietnamese](language-support/vietnamese.md) for the joint
decision, the syllable features, the punctuation step and the dev-split
choices.

### cantonese.model

| Property | Value |
|----------|-------|
| Language | Cantonese (粵語) |
| Training Corpus | UD Cantonese-HK five times, then the UD Chinese-GSD train split |
| Epochs | 30 |
| Feature Templates | tag-free (pointwise), the base templates and `WC`, as for Chinese: no `TW` or `QW` |
| Pruned To | not pruned (125,367 features) |
| Word F1 (held-out) | 86.76% pooled over three documents, each held out of training in turn; 85.22% on a fourth, held out of every choice |
| File Size | ~3.7 MB |

UD Cantonese-HK has only a test split, so the bundled models are trained
on the whole treebank, and the held-out figures come from models trained
the same way on part of it: the settings were chosen by
leave-one-document-out over three of its four documents, and models
trained on those three scored the fourth once (issue #382). Adding the
train split of UD Chinese-GSD (written Mandarin in Traditional
characters) raised the held-out Word F1 by 5.11 points. The function-word
class `F` lists Cantonese words (嘅, 咗, 喺, …) in place of Chinese's. The
gold files in `resources/eval/` are the whole treebank, which the models
are trained on. See [Cantonese](language-support/cantonese.md) for the
character types, the template comparison, the training data and the
scores per document.

### lao.model

| Property | Value |
|----------|-------|
| Language | Lao (ພາສາລາວ) |
| Training Corpus | HVULao_NLP train (space-preserving TSV corpus, 9,973 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and the `QW` character 4-grams, as for Thai: no WC features |
| Pruned To | not pruned (94,122 features) |
| Word F1 (held-out) | 85.36% |
| Boundary F1 (held-out) | 94.47% |
| File Size | ~3.1 MB |

Lao is written like Thai, without spaces between most words and with
spaces between phrases (15.38% of the word boundaries of the training
corpus), so the model is trained and evaluated on a space-preserving
corpus (issue #388). HVULao_NLP is not a treebank: its segmented text and
its raw text are in separate files, and `scripts/corpus_hvulao.py` copies
the spaces of the raw text onto the segmented one. The character types
are Thai's codes, with the Lao letters in the classes of their Thai
counterparts. As for Vietnamese, the segmenter decides the two gaps
around a space together, which needs a tag-free model. The gold files are
not in `resources/eval/`, since the dataset does not say what rights its
source websites gave; [Lao](language-support/lao.md) gives the commands
that rebuild them, the dev-split choices, the POS tag mapping and the
consistency of the dataset's segmentation.

### french.model

| Property | Value |
|----------|-------|
| Language | French (français) |
| Training Corpus | UD French-GSD, French-ParisStories and French-Rhapsodie train (space-preserving TSV corpus, 17,125 sentences), half the sentences rewritten in typeset styles, 580 sentences added for titles and initials, some joined into one line (13,333 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for English: no WC features |
| Pruned To | not pruned (9,733 features) |
| Word F1 (held-out) | 99.77% (GSD); 99.73% (ParisStories), 99.61% (Rhapsodie) |
| Boundary F1 (held-out) | 99.89% (GSD) |
| File Size | ~263 KB |

French is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like English (issue #437). The
character types are English's codes, with the accented Latin letters as
letters, the guillemets as punctuation and U+202F as a space, and
`scripts/typeset_french.py` rewrites half the training sentences with
U+2019 apostrophes and the no-break spaces of typeset French, which the
treebanks do not have; on the GSD test split rewritten in those styles,
the Word F1 is the same, 99.77%. A contraction such as `du`
(`de` + `le`) is one token. The gold files of the GSD test split are in
`resources/eval/`; see [French](language-support/french.md) for the
dev-split choices and the scores per style.

### classical_tibetan.model

| Property | Value |
|----------|-------|
| Language | Classical Tibetan (ཆོས་སྐད།) |
| Training Corpus | Tibetan in Digital Communication, four texts (space-preserving TSV corpus, 32,302 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and the `SY1` to `SY7` syllable templates: no WC features |
| Pruned To | not pruned (91,086 features) |
| Word F1 (held-out) | 91.47% pooled over three groups of texts; 96.71%, 87.75% and 88.75% per group |
| Boundary F1 (held-out) | 98.73%, 94.71% and 95.64% per group |
| File Size | ~3.7 MB |

Classical Tibetan writes a mark after each syllable, the tsheg, and does
not mark words (issue #416). The `SY` templates read the two whole
syllables on each side of a tsheg; with `SY4` to `SY7` the model has the
format `v5`, which litsea 0.20.0 and earlier refuse to load. The corpus has
no test split and the bundled model is trained on all of it, so the held-out
figures come from models trained the same way on two of the three groups of
texts and scored on the last fifth of the pages of the third. These pages
are the gold files in `resources/eval/`, which are **not** held out for the
bundled models. The model is for Classical, not modern, Tibetan. See
[Classical Tibetan](language-support/classical-tibetan.md) for the choices
and the sources.

### spanish.model

| Property | Value |
|----------|-------|
| Language | Spanish (español) |
| Training Corpus | UD Spanish-AnCora and Spanish-GSD train (space-preserving TSV corpus, 28,473 sentences), half the sentences rewritten in typeset styles, 140 sentences added for titles, some joined into one line (21,535 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (7,609 features) |
| Word F1 (held-out) | 99.81% (GSD); 99.94% (AnCora) |
| Boundary F1 (held-out) | 99.93% (GSD); 99.98% (AnCora) |
| File Size | ~206 KB |

Spanish is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with the same
character types (issue #474). A pronoun attached to its verb is a word of
its own (`hacer` + `se`, `situándo` + `se`); the contractions `del` and
`al` are one token. `scripts/typeset_spanish.py` rewrites half the
training sentences with guillemets or curly quotation marks, dashes and
no-break spaces, which AnCora does not have. The gold files of the GSD
test split are in `resources/eval/`; see
[Spanish](language-support/spanish.md) for how to rebuild AnCora's, the
dev-split choices and the scores on treebanks the model is not trained
on.

### portuguese.model

| Property | Value |
|----------|-------|
| Language | Portuguese (português) |
| Training Corpus | UD Portuguese-Bosque (the sentences from Folha de S. Paulo only), -Porttinari, -PetroGold, -PortJur, -DANTEStocks and -Alienista train (space-preserving TSV corpus, 21,070 sentences), 940 sentences added for titles and initials, some joined into one line (17,394 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (14,918 features) |
| Word F1 (held-out) | 99.80% (Alienista); 99.92% (Porttinari) |
| Boundary F1 (held-out) | 99.93% (Alienista); 99.97% (Porttinari) |
| File Size | ~402 KB |

Portuguese is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with the same
character types (issue #465). A pronoun after a hyphen is a word of its own,
with the hyphen (`tornou` + `-se`); contractions such as `do` and `na` are
one token, while `ao` is `a` + `o`. The gold files of the Alienista test
split are in `resources/eval/`; see
[Portuguese](language-support/portuguese.md) for the scores on nine other
test sets, the dev-split choices and the sources of the text.

## Training Procedure

The segmentation models (`<language>.model`) are retrained with the
binary-perceptron-collapse procedure (#165), which needs no engine changes
but does need a few extra steps beyond plain `litsea train` (see [Training
Models](training-guide/training-models.md) for the plain AdaBoost
procedure):

```sh
# 1. Extract plain boundary features (the same step as before). Add
#    --tag-free to drop the 16 tag-dependent templates and train a
#    pointwise model (see the next section). Add --format tsv for a
#    language whose text has spaces.
litsea extract -l <language> [--format tsv] [--tag-free] <corpus> <features.txt>

# 2. Remap boundary labels 1/-1 -> B/O. This is required for correctness. not
#    cosmetic: it makes the perceptron's own tie-break (lowest class index
#    wins) agree with AdaBoost's "score >= 0.0 favors boundary" convention.
#    Training directly on "1"/"-1" would silently invert what ties resolve to.
sed -i 's/^1\t/B\t/; s/^-1\t/O\t/' <features.txt>

# 3. Train a 2-class Averaged Perceptron. --perceptron is the generic
#    trainer (PerceptronTrainer treats labels as opaque strings).
litsea train --perceptron --num-epochs <N> <features.txt> <perceptron.model>

# 4. Collapse to the plain AdaBoost model format (lossless -- see the
#    script's docstring for the derivation).
scripts/collapse_binary_perceptron.py <perceptron.model> <collapsed.model>

# 5. Optional: if the larger feature count regresses `cargo bench --
#    external_corpus` throughput more than acceptable, prune to the top-N
#    features by magnitude and re-check both held-out quality and speed.
scripts/prune_adaboost_model.py <collapsed.model> <pruned.model> <n>
```

Epoch count and pruning threshold are per-language tuning knobs, not fixed
constants -- pick them from an epoch sweep and a quality-vs-throughput
sweep on held-out data, the same way the bundled models above were chosen
(see the issue for the full sweep data). As a general shape: quality keeps
improving well past a handful of epochs and eventually plateaus (or
mildly overfits, as Thai does past ~30 epochs) rather than needing a
single "correct" epoch count; pruning quality tends to degrade gracefully
until a language-specific cliff, so sweep a few pruning levels around
where `cargo bench` throughput starts recovering rather than guessing one
number.

The corpora below come from UD release r2.19, which
`scripts/download_udtreebank.sh` clones by default. The Korean, English,
Vietnamese, French and Spanish models were trained on it (issue #501), and
so were the Portuguese ones (issue #465).
The other models were trained on release r2.18, whose corpora for
them are byte for byte the same as r2.19's, so the commands below give
the same models from either release (the corpora were compared; these
models were not retrained).

The corpora of those six languages pass through
`scripts/join_sentences.py` last, which joins some of the sentences into
one line, and all but the Korean one through
`scripts/add_abbreviations.py` before it, which adds sentences for titles
such as `Prof.` (issue #501, see [Preparing a
Corpus](training-guide/preparing-corpus.md#several-sentences-per-line)). The
epochs, the pruning and the feature sets were chosen before that, on corpora of one
sentence per line, and were not chosen again.

The Korean and English corpora are the train splits of UD Korean-GSD and
English-EWT, the English one with sentences added for titles and initials:

```sh
for t in ko en; do
  train=$(bash scripts/download_udtreebank.sh -l "$t" -o /tmp)
  bash scripts/corpus_udtreebank.sh -s "$train" "/tmp/$t.tsv"
  bash scripts/corpus_udtreebank.sh -p -s "$train" "/tmp/${t}_pos.tsv"
done
scripts/add_abbreviations.py -l english --seed 1 /tmp/en.tsv /tmp/en_abbr.tsv
scripts/add_abbreviations.py --pos -l english --seed 1 /tmp/en_pos.tsv /tmp/en_pos_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/ko.tsv ko_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/ko_pos.tsv ko_corpus_pos.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/en_abbr.tsv en_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/en_pos_abbr.tsv en_corpus_pos.tsv
```

With `ko_corpus.tsv`, the procedure above with `--format tsv --tag-free` at
30 epochs, not pruned, reproduces `korean.model` byte for byte; with
`en_corpus.tsv`, at 100 epochs and pruned to 10,000 features, it reproduces
`english.model`. `korean_pos.model` and `english_pos.model` are `litsea
extract --pos --format tsv --stage2-features full` on `ko_corpus_pos.tsv`
and `en_corpus_pos.tsv` followed by `litsea train --pos` with
`--num-epochs 20` and `--num-epochs 50`.

The Chinese corpus is the UD Chinese-GSD train split (Traditional
characters) followed by the UD Chinese-GSDSimp train split (the same
sentences in Simplified characters), both from release r2.19 (issue #331):

```sh
gsd=$(bash scripts/download_udtreebank.sh -l zh -o /tmp)
gsdsimp=$(bash scripts/download_udtreebank.sh -l zh-hans -o /tmp)
bash scripts/corpus_udtreebank.sh "$gsd" /tmp/gsd.txt
bash scripts/corpus_udtreebank.sh "$gsdsimp" /tmp/gsdsimp.txt
cat /tmp/gsd.txt /tmp/gsdsimp.txt > chinese_corpus.txt
```

With this corpus, the procedure above at 150 epochs and pruned to 80,000
features reproduces `chinese.model` byte for byte. The
[two-stage](#two-stage-pos-tagging-models) `chinese_pos.model` is trained on
the same two splits, written with `corpus_udtreebank.sh -p`.

The Thai corpus is the UD Thai-TUD train split of release r2.19, written
with its spaces (issue #332):

```sh
tud=$(bash scripts/download_udtreebank.sh -l th -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$tud" thai_corpus.tsv
bash scripts/corpus_udtreebank.sh -p -s "$tud" thai_corpus_pos.tsv
```

With `thai_corpus.tsv`, the procedure above (`--format tsv`, no
`--tag-free`) at 10 epochs, pruned to 35,000 features, reproduces
`thai.model` byte for byte; `thai_pos.model` is `litsea extract --pos --format tsv
--stage2-features full -l thai` on `thai_corpus_pos.tsv` followed by
`litsea train --pos --num-epochs 20`.

The Classical Chinese corpus is the UD Classical_Chinese-Kyoto train split
of release r2.19, as its sentences followed by its paragraphs (`-j`,
issue #334):

```sh
kyoto=$(bash scripts/download_udtreebank.sh -l lzh -o /tmp)
bash scripts/corpus_udtreebank.sh "$kyoto" /tmp/kyoto.txt
bash scripts/corpus_udtreebank.sh -j "$kyoto" /tmp/kyoto_par.txt
cat /tmp/kyoto.txt /tmp/kyoto_par.txt > classical_chinese_corpus.txt
bash scripts/corpus_udtreebank.sh -p "$kyoto" /tmp/kyoto_pos.txt
bash scripts/corpus_udtreebank.sh -p -j "$kyoto" /tmp/kyoto_par_pos.txt
cat /tmp/kyoto_pos.txt /tmp/kyoto_par_pos.txt > classical_chinese_corpus_pos.txt
```

With `classical_chinese_corpus.txt`, the procedure above with
`--tag-free` at 20 epochs, pruned to 40,000 features, reproduces
`classical_chinese.model` byte for byte; `classical_chinese_pos.model` is
`litsea extract --pos --stage2-features balanced -l classical_chinese` on
`classical_chinese_corpus_pos.txt` followed by `litsea train --pos
--num-epochs 7`.

The Vietnamese corpus is the UD Vietnamese-VTB train and dev splits of
release r2.19, written with their spaces, with the 161 `LBKT` and `RBKT`
tokens of dev mapped back to `(` and `)`, and with a quarter of the
sentences rewritten with their punctuation attached (`attach_punctuation.py`,
issue #333), then with sentences added for titles and some sentences joined:

```sh
vtb=$(bash scripts/download_udtreebank.sh -l vi -o /tmp)
for split in train dev; do
    bash scripts/corpus_udtreebank.sh -s "${vtb%train.conllu}${split}.conllu" "/tmp/vtb_${split}.tsv"
    bash scripts/corpus_udtreebank.sh -p -s "${vtb%train.conllu}${split}.conllu" "/tmp/vtb_${split}_pos.tsv"
done
perl -pi -e 's/(?<![^\t])LBKT(?=[\t\/]|$)/(/g; s/(?<![^\t])RBKT(?=[\t\/]|$)/)/g' /tmp/vtb_dev.tsv /tmp/vtb_dev_pos.tsv
cat /tmp/vtb_train.tsv /tmp/vtb_dev.tsv > /tmp/vtb.tsv
cat /tmp/vtb_train_pos.tsv /tmp/vtb_dev_pos.tsv > /tmp/vtb_pos.tsv
scripts/attach_punctuation.py --fraction 0.25 --seed 1 /tmp/vtb.tsv /tmp/vtb_attached.tsv
scripts/attach_punctuation.py --pos --fraction 0.25 --seed 1 /tmp/vtb_pos.tsv /tmp/vtb_pos_attached.tsv
scripts/add_abbreviations.py -l vietnamese --seed 1 /tmp/vtb_attached.tsv /tmp/vtb_attached_abbr.tsv
scripts/add_abbreviations.py --pos -l vietnamese --seed 1 /tmp/vtb_pos_attached.tsv /tmp/vtb_pos_attached_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/vtb_attached_abbr.tsv vietnamese_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/vtb_pos_attached_abbr.tsv vietnamese_corpus_pos.tsv
```

With `vietnamese_corpus.tsv`, the procedure above with `--format tsv
--tag-free` at 20 epochs, not pruned, reproduces `vietnamese.model` byte
for byte; `vietnamese_pos.model` is `litsea extract --pos --format tsv
--stage2-features full -l vietnamese` on `vietnamese_corpus_pos.tsv`
followed by `litsea train --pos --num-epochs 70`.

The Cantonese corpus is the whole UD Cantonese-HK treebank of release
r2.19, which has only a test split, five times, followed by the UD
Chinese-GSD train split of the same release (issue #382):

```sh
hk=$(bash scripts/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/download_udtreebank.sh -l zh -o /tmp)
bash scripts/corpus_udtreebank.sh "$hk" /tmp/hk.txt
bash scripts/corpus_udtreebank.sh "$gsd" /tmp/gsd.txt
cat /tmp/hk.txt /tmp/hk.txt /tmp/hk.txt /tmp/hk.txt /tmp/hk.txt /tmp/gsd.txt > cantonese_corpus.txt
bash scripts/corpus_udtreebank.sh -p "$hk" /tmp/hk_pos.txt
bash scripts/corpus_udtreebank.sh -p "$gsd" /tmp/gsd_pos.txt
cat /tmp/hk_pos.txt /tmp/hk_pos.txt /tmp/hk_pos.txt /tmp/hk_pos.txt /tmp/hk_pos.txt /tmp/gsd_pos.txt > cantonese_corpus_pos.txt
```

With `cantonese_corpus.txt`, the procedure above with `--tag-free` at 30
epochs, not pruned, reproduces `cantonese.model` byte for byte;
`cantonese_pos.model` is `litsea extract --pos --stage2-features full -l
cantonese` on `cantonese_corpus_pos.txt` followed by `litsea train --pos
--num-epochs 100`.

The Lao corpus is the training split of HVULao_NLP at commit ec8be4f1,
its segmented sentences with the spaces of its raw sentences, and for
POS with its tags mapped to UPOS (issue #388):

```sh
hvu=$(bash scripts/download_hvulao.sh -o /tmp)
scripts/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
```

With `lao_corpus.tsv`, the procedure above with `--format tsv --tag-free`
at 10 epochs, not pruned, reproduces `lao.model` byte for byte;
`lao_pos.model` is `litsea extract --pos --format tsv --stage2-features
balanced -l lao` on `lao_corpus_pos.tsv` followed by `litsea train --pos
--num-epochs 50`.

The French corpus is the train splits of UD French-GSD, French-ParisStories
and French-Rhapsodie, each with half its sentences rewritten in a typeset
style (issue #437), then with sentences added for titles and initials and
some sentences joined:

```sh
for t in fr fr-parisstories fr-rhapsodie; do
  train=$(bash scripts/download_udtreebank.sh -l "$t" -o /tmp)
  bash scripts/corpus_udtreebank.sh -s "$train" "/tmp/$t.tsv"
  bash scripts/corpus_udtreebank.sh -p -s "$train" "/tmp/${t}_pos.tsv"
  scripts/typeset_french.py --fraction 0.5 --seed 1 "/tmp/$t.tsv" "/tmp/${t}_typeset.tsv"
  scripts/typeset_french.py --pos --fraction 0.5 --seed 1 "/tmp/${t}_pos.tsv" "/tmp/${t}_pos_typeset.tsv"
done
cat /tmp/fr_typeset.tsv /tmp/fr-parisstories_typeset.tsv /tmp/fr-rhapsodie_typeset.tsv > /tmp/french.tsv
cat /tmp/fr_pos_typeset.tsv /tmp/fr-parisstories_pos_typeset.tsv /tmp/fr-rhapsodie_pos_typeset.tsv > /tmp/french_pos.tsv
scripts/add_abbreviations.py -l french --seed 1 /tmp/french.tsv /tmp/french_abbr.tsv
scripts/add_abbreviations.py --pos -l french --seed 1 /tmp/french_pos.tsv /tmp/french_pos_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/french_abbr.tsv french_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/french_pos_abbr.tsv french_corpus_pos.tsv
```

With `french_corpus.tsv`, the procedure above with `--format tsv
--tag-free` at 20 epochs, not pruned, reproduces `french.model` byte for
byte; `french_pos.model` is `litsea extract --pos --format tsv
--stage2-features full -l french` on `french_corpus_pos.tsv` followed by
`litsea train --pos --num-epochs 20`.

The Classical Tibetan corpus is the four texts of classical-tibetan-corpus
at commit ef1be0ab, with the spaces of its raw text (issue #416):

```sh
tib=$(bash scripts/download_tibetan.sh -o /tmp)
scripts/corpus_tibetan.py "$tib" tibetan_corpus.tsv
scripts/corpus_tibetan.py --pos "$tib" tibetan_corpus_pos.tsv
```

With `tibetan_corpus.tsv`, the procedure above with `--format tsv
--tag-free` at 20 epochs, not pruned, reproduces `classical_tibetan.model`
byte for byte; `classical_tibetan_pos.model` is `litsea extract --pos
--format tsv --stage2-features full -l classical_tibetan` on
`tibetan_corpus_pos.tsv` followed by `litsea train --pos --num-epochs 20`.

The Spanish corpus is the train splits of UD Spanish-AnCora and
Spanish-GSD, each with half its sentences rewritten in a typeset style
(issue #474), then with sentences added for titles and some sentences
joined:

```sh
for t in es es-gsd; do
  train=$(bash scripts/download_udtreebank.sh -l "$t" -o /tmp)
  bash scripts/corpus_udtreebank.sh -s "$train" "/tmp/$t.tsv"
  bash scripts/corpus_udtreebank.sh -p -s "$train" "/tmp/${t}_pos.tsv"
  scripts/typeset_spanish.py --fraction 0.5 --seed 1 "/tmp/$t.tsv" "/tmp/${t}_typeset.tsv"
  scripts/typeset_spanish.py --pos --fraction 0.5 --seed 1 "/tmp/${t}_pos.tsv" "/tmp/${t}_pos_typeset.tsv"
done
cat /tmp/es_typeset.tsv /tmp/es-gsd_typeset.tsv > /tmp/spanish.tsv
cat /tmp/es_pos_typeset.tsv /tmp/es-gsd_pos_typeset.tsv > /tmp/spanish_pos.tsv
scripts/add_abbreviations.py -l spanish --seed 1 /tmp/spanish.tsv /tmp/spanish_abbr.tsv
scripts/add_abbreviations.py --pos -l spanish --seed 1 /tmp/spanish_pos.tsv /tmp/spanish_pos_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/spanish_abbr.tsv spanish_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/spanish_pos_abbr.tsv spanish_corpus_pos.tsv
```

With `spanish_corpus.tsv`, the procedure above with `--format tsv
--tag-free` at 10 epochs, not pruned, reproduces `spanish.model` byte for
byte; `spanish_pos.model` is `litsea extract --pos --format tsv
--stage2-features full -l spanish` on `spanish_corpus_pos.tsv` followed by
`litsea train --pos --num-epochs 10`.

The Portuguese corpus is the train splits of six treebanks, of UD
Portuguese-Bosque only the sentences from Folha de S. Paulo (issue #465),
with sentences added for titles and initials and some sentences joined:

```sh
for t in pt-bosque pt pt-petrogold pt-portjur pt-dantestocks pt-alienista; do
  train=$(bash scripts/download_udtreebank.sh -l "$t" -o /tmp)
  if [ "$t" = pt-bosque ]; then
    # Only the sentences from Folha de S. Paulo (see License)
    awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$train" > /tmp/bosque_folha.conllu
    train=/tmp/bosque_folha.conllu
  fi
  bash scripts/corpus_udtreebank.sh -s "$train" "/tmp/$t.tsv"
  bash scripts/corpus_udtreebank.sh -p -s "$train" "/tmp/${t}_pos.tsv"
done
cat /tmp/pt-bosque.tsv /tmp/pt.tsv /tmp/pt-petrogold.tsv /tmp/pt-portjur.tsv \
  /tmp/pt-dantestocks.tsv /tmp/pt-alienista.tsv > /tmp/portuguese.tsv
cat /tmp/pt-bosque_pos.tsv /tmp/pt_pos.tsv /tmp/pt-petrogold_pos.tsv /tmp/pt-portjur_pos.tsv \
  /tmp/pt-dantestocks_pos.tsv /tmp/pt-alienista_pos.tsv > /tmp/portuguese_pos.tsv
scripts/add_abbreviations.py -l portuguese --seed 1 /tmp/portuguese.tsv /tmp/portuguese_abbr.tsv
scripts/add_abbreviations.py --pos -l portuguese --seed 1 /tmp/portuguese_pos.tsv /tmp/portuguese_pos_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 /tmp/portuguese_abbr.tsv portuguese_corpus.tsv
scripts/join_sentences.py --pos --fraction 0.25 --seed 1 /tmp/portuguese_pos_abbr.tsv portuguese_corpus_pos.tsv
```

With `portuguese_corpus.tsv`, the procedure above with `--format tsv
--tag-free` at 20 epochs, not pruned, reproduces `portuguese.model` byte for
byte; `portuguese_pos.model` is `litsea extract --pos --format tsv
--stage2-features full -l portuguese` on `portuguese_corpus_pos.tsv` followed
by `litsea train --pos --num-epochs 20`.

## Tag-Free (Pointwise) Models

16 of the boundary feature templates (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`) read
the model's own boundary decisions at the previous one to three positions.
They chain each decision to the previous ones, which forces `segment()`'s
scoring into a strictly sequential pass. A model trained **without** them
(`litsea extract --tag-free`) is *pointwise* -- every position depends
only on the input text -- and `segment()` detects this at model-load time
and skips the sequential pass entirely (issue #183).

What the tag features are worth differs sharply by language (Korean,
Japanese and Chinese figures from converged epoch sweeps on the UD GSD test
splits; English figures from the UD English-EWT dev split, see the note
below the table; issue #183):

| Language | Word F1 with tags | Word F1 tag-free | Throughput change |
|----------|-------------------|------------------|-------------------|
| Korean | 99.90% | **99.91%** | faster (sequential pass skipped) |
| English | 98.71% | **98.68%*** | faster (sequential pass skipped) |
| Japanese | **96.70%** | 96.33% | ~+45-50% measured end-to-end |
| Chinese† | **90.69%** | 90.18% | ~+12% measured end-to-end |
| Thai‡ | **82.76%** | 81.90% | ~+22% measured end-to-end |
| Classical Chinese§ | 95.21% | **95.21%** | faster (sequential pass skipped) |
| Cantonese¶ | **86.93%** | 86.76% | faster (sequential pass skipped) |
| Lao‖ | **86.80%** | 86.71% | faster (sequential pass skipped) |

† Measured on the previous `chinese.model`, trained on UD Chinese-GSD
alone. The row was not measured again when the model was retrained on GSD
and GSDSimp (issue #331).

\* English's dev-split comparison (98.71% with tags vs. 98.68% tag-free, a
0.03pt difference) is close enough that either choice is defensible; the
bundled model ships tag-free for the same throughput reason as Korean. The
held-out test-split figure of the `english.model` of that time (98.31%)
was measured only once, at the end of the sweep, and is not directly
comparable to this dev-split pair.

‡ UD Thai-TUD dev split, 30 epochs (issue #332). The throughput change is
`litsea segment` on the TUD train text, pinned to one core (34.6M against
42.2M characters per second).

§ The mean over the 8 works of the UD Classical_Chinese-Kyoto train
split, each held out of training in turn, for the best setting of each
side (issue #334). The difference is -0.00 points, with a standard error
of 0.02.

¶ Pooled over three of the four documents of UD Cantonese-HK, each held
out of training in turn, with the UD Chinese-GSD train split in the
training data, for the best setting of each side (issue #382). The
difference is +0.17 points, with a standard error of 0.26.

‖ The dev split of HVULao_NLP (the last 100 lines of every 1,000
training lines), with the `TW` and `QW` templates and, on the tag-free
side, the joint decision of a space, for the best epoch count of each
side (issue #388). The difference is +0.10 points before rounding, with a
standard error of 0.14.

Every row but Classical Chinese's, Cantonese's and Lao's was measured with the templates of its
time, before the `TW` character trigrams (issue #336); the comparison has
not been repeated with them.

With the inter-eojeol space signal available, Korean's tag features
contribute nothing, so `korean.model` ships tag-free (and ~22% smaller).
English is close behind for the same reason (dominant whitespace signal).
For Classical Chinese, whose words are nearly all one character, they
made no difference either, so `classical_chinese.model` ships tag-free.
For Cantonese they were within one standard error, so `cantonese.model`
ships tag-free too.
For Lao too, so `lao.model` ships tag-free, and its segmenter decides the
two gaps around a space together, as Vietnamese's does (see
[Lao](language-support/lao.md#feature-templates)).
French is not in the table: `french.model` ships tag-free as English's
does, and its settings were chosen among tag-free models only (see
[French](language-support/french.md#how-the-settings-were-chosen)).
The same holds for Classical Tibetan, Spanish and Portuguese:
`classical_tibetan.model`, `spanish.model` and `portuguese.model` ship
tag-free, and their settings were chosen among tag-free models only.
Vietnamese is not in the table: its segmenter decides the two gaps around
a space together, which needs a pointwise model, so `vietnamese.model`
ships tag-free (see
[Vietnamese](language-support/vietnamese.md#deciding-a-space-once)).
For Japanese, Chinese and Thai they still buy 0.37-0.86pt of Word F1, so the
bundled models keep them -- quality stays the default. If your workload
prefers speed, retrain with the same procedure above plus `--tag-free` on
the extract step; the throughput numbers were measured on this project's
development machine with the paired methodology of
[Benchmarking](advanced/benchmarking.md), so expect the ratio, not the
absolute numbers, to carry over.

The Japanese and Chinese throughput changes were measured in issue #183.
Issue #318 then folded the sequential pass into four tables and made
`segment()` with the bundled `japanese.model` and `chinese.model` 1.18
and 1.30 times as fast (one core, the `external_corpus` corpora), so the
gain of retraining tag-free is likely smaller today; it has not been
measured again.

## Two-Stage POS Tagging Models

The [two-stage architecture](algorithm/two-stage-tagging.md) (issue #147)
segments with a binary boundary classifier and tags each resulting word
through a candidate-tag lexicon plus a word-level tagger, instead of
scoring every UPOS class at every character position.

Held-out rows are word / tagged-word F1 measured with `litsea evaluate
--pos` on the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB test splits (see [Evaluating
Models](training-guide/evaluating-models.md)); the Cantonese ones come from
documents of UD Cantonese-HK held out of training, as for `cantonese.model`,
the Lao ones from the test split of HVULao_NLP, the French ones from the
test split of UD French-GSD, the Spanish ones from the test splits of UD
Spanish-GSD and Spanish-AnCora, the Portuguese ones from those of UD
Portuguese-Alienista and -Porttinari, and the Classical Tibetan ones from texts held
out of training, as for `classical_tibetan.model`. Some languages, such as Japanese and Chinese,
are written without spaces, so their corpus and their real input are the
same thing. The text of the others has spaces: between words (Korean,
English), between syllables (Vietnamese) or between phrases (Thai). These
are trained and evaluated on the **space-preserving** corpus (`--format
tsv`, issue #198; [How Languages
Differ](language-support/overview.md#how-languages-differ) lists them), so
their numbers below are likewise real-world numbers. "Stage-2 feature set"
is the word-level template selection (`fast`, `balanced`, or `full`; see
[Extracting Features](training-guide/extracting-features.md)) chosen for the
bundled file per language, from the measured tradeoff in [Two-Stage
Tagging](algorithm/two-stage-tagging.md#choosing-a-stage-2-feature-set).
Throughput is from `cargo bench -- external_corpus` on the same corpora as
the [Benchmarking](advanced/benchmarking.md) page, run on this project's
development machine (not dedicated, idle hardware -- see that page's
methodology note).

**Epoch note**: an epoch sweep during two-stage bundling (10 to 150
epochs) found that stage 1's *segmentation* quality specifically continues
improving well past 10 epochs and plateaus around 50 -- the bundled
two-stage models below use 50 epochs, chosen from that sweep, except
`korean_pos.model`: when it was retrained on the space-preserving corpus
(issue #198), a dev-split sweep on the new corpus settled on 20 (see the
Korean protocol note below), `thai_pos.model`, which uses 20 from a
dev-split sweep over 10 to 100 epochs (issue #332), and
`classical_chinese_pos.model`, which uses 7 from a sweep over 3 to 50
epochs on works held out of training (issue #334), and `vietnamese_pos.model`,
which uses 70, the best of a dev-split sweep over 10 to 100 epochs (issue #333), and
`cantonese_pos.model`, which uses 100 from a sweep over 10 to 150 epochs on
documents held out of training (issue #382). `lao_pos.model` uses 50, the
best of a dev-split sweep over 10 to 100 epochs (issue #388).
`french_pos.model` uses 20, from a dev-split sweep over 10, 20 and 50
epochs (issue #437).
`classical_tibetan_pos.model` uses 20 too, the best of a sweep over 5 to 50
epochs on texts held out of training (issue #416). `spanish_pos.model` uses
10: on the dev splits, 20 and 50 epochs were level with it (issue #474).
`portuguese_pos.model` uses 20, from a dev-split sweep over 5 to 50 epochs
(issue #465).
When retraining, a one-shot low-epoch run
will understate the quality the architecture can reach (see the
[methodology
note](algorithm/two-stage-tagging.md#a-methodology-note-use-enough-training-epochs)).

### japanese_pos.model

| Property | Value |
|----------|-------|
| Language | Japanese |
| Training Corpus | UD Japanese-GSD (7,050 sentences) |
| Epochs | 50 |
| Stage-2 Feature Set | `fast` |
| Word F1 (held-out) | 97.11% |
| Tagged Word F1 (held-out) | 93.20% |
| Throughput | 8.44M chars/s (the previous model: 9.84M in the same runs; issue #336) |
| File Size | ~8.2 MB |

### chinese_pos.model

| Property | Value |
|----------|-------|
| Language | Chinese (Simplified & Traditional) |
| Training Corpus | UD Chinese-GSD + UD Chinese-GSDSimp (3,997 sentences each) |
| Epochs | 50 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 90.70% (GSD, Traditional) / 90.79% (GSDSimp, Simplified) |
| Tagged Word F1 (held-out) | 81.99% / 82.04% |
| Throughput | 8.72M chars/s (the previous model: 8.99M in the same runs; issue #331) |
| File Size | ~12 MB |

### korean_pos.model

| Property | Value |
|----------|-------|
| Language | Korean |
| Training Corpus | UD Korean-GSD (4,400 sentences in 3,611 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.84% |
| Tagged Word F1 (held-out) | 93.89% |
| Throughput | 11.27M chars/s |
| File Size | ~4.1 MB |

Korean's throughput profile traces to its lexicon: held-out text is 34.5%
unknown words (surfaces never seen in training), and unknown words always
take the full stage-2 classifier fallback rather than the cheap
dominance-skip or candidate-masked paths, so a larger share of Korean's
words pay the full stage-2 cost than in Japanese or Chinese.

**Korean protocol note**: `korean_pos.model` is trained on the
space-preserving TSV corpus (issue #198), the same protocol `korean.model`
uses, so its Word F1 (99.84%) is directly comparable to `korean.model`'s
99.88% -- the two-stage stage-1 classifier now essentially matches the
dedicated segmentation model. Until #198 it was trained on the unspaced
`word/POS` corpus and scored 94.01% on real spaced input; switching the
training protocol gained **+5.9pt Word F1 and +10.8pt tagged-word F1**.
Retraining also moved the stage-2 feature set from `balanced` to `full`
and the epoch count from 50 to 20, both re-chosen from a dev-split sweep
on the new corpus.

### english_pos.model

| Property | Value |
|----------|-------|
| Language | English |
| Training Corpus | UD English-EWT (12,544 sentences and 800 added, in 10,567 lines, space-preserving TSV protocol) |
| Epochs | 50 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 98.58% |
| Tagged Word F1 (held-out) | 90.78% |
| Throughput | 13.89M chars/s (the previous model: 16.07M in the same runs; issue #336) |
| File Size | ~3.4 MB |

**English protocol note**: `english_pos.model` is trained on the
space-preserving TSV corpus (issue #198), so its Word F1 (98.58%) is
directly comparable to `english.model`'s 98.55% -- the two-stage stage-1
classifier matches the dedicated segmentation model.

This is the single largest quality change in the model catalog. Until
\#198 the two-stage pipeline trained on an unspaced concatenation of the
corpus, discarding the spaces English text actually contains, and the
model scored **70.33%** on that unspaced protocol and **77.55%** on real
spaced input. Training on the spacing the input really has gained
**+20.8pt Word F1 and +20.7pt tagged-word F1**, and made inference ~3.6x
faster (2.05M -> 7.32M chars/s, as measured then): whitespace now has a
single-candidate lexicon entry, so ~43% of tokens are tagged through the
packed model's fixed-tag path instead of the stage-2 classifier.

The change fixed two distinct train/inference mismatches at once. Stage 1
never saw the space characters that mark almost every English word
boundary. Stage 2's context features (`L*`/`R*`/`cl*`/`cr*`) were also
affected: at inference a word's neighbour is usually a space, but in
unspaced training it was the next word's character instead. Both now match
what `segment --pos` actually computes.

### thai_pos.model

| Property | Value |
|----------|-------|
| Language | Thai |
| Training Corpus | UD Thai-TUD (2,902 sentences, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 89.09% |
| Tagged Word F1 (held-out) | 77.79% |
| Throughput | 12.12M chars/s (the model without `QW`: 13.46M in the same runs; issue #343) |
| File Size | ~4.3 MB |

`thai_pos.model` is trained on the same space-preserving corpus as
`thai.model` (issue #332), and its Word F1 (89.09%) matches
`thai.model`'s 89.05% within the standard error. About 87% of the
correctly segmented words also get the right tag, so segmentation, not
tagging, is what holds the tagged score down (see [Thai](language-support/thai.md#character-trigrams)).

### classical_chinese_pos.model

| Property | Value |
|----------|-------|
| Language | Classical Chinese (文言) |
| Training Corpus | UD Classical_Chinese-Kyoto (74,609 sentences, then the same text as 4,020 paragraphs) |
| Epochs | 7 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 98.04% per sentence, 98.02% per paragraph (test); 95.10% on works held out of training |
| Tagged Word F1 (held-out) | 87.83% / 86.58% (test); 80.71% on works held out of training |
| Throughput | not measured; on the same text, 1.11 times the tagging instructions of `chinese_pos.model` and 0.48 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~5.8 MB |

The epochs and the feature set were chosen on works held out of training,
as for `classical_chinese.model`: tagging on unseen works got worse with
more epochs in every feature set, while the dev split, which mostly holds
works the train split also has, kept improving up to 20 or 30 epochs.
Kyoto's text has no punctuation, so the model tags most punctuation
marks as if they were words, often `VERB` (see
[Classical Chinese](language-support/classical-chinese.md#punctuation)).

### vietnamese_pos.model

| Property | Value |
|----------|-------|
| Language | Vietnamese |
| Training Corpus | UD Vietnamese-VTB train and dev (2,523 sentences and 140 added, in 2,008 lines, space-preserving TSV protocol), 25% of the sentences with their punctuation attached |
| Epochs | 70 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 90.69% (test); 88.21% on UD Vietnamese-TueCL |
| Tagged Word F1 (held-out) | 80.17% (test); 70.75% on TueCL |
| Throughput | not measured; on the same text, 1.07 times the tagging instructions of `english_pos.model` and 0.70 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~2.5 MB |

Stage 1 of the model has the tag-dependent templates, so it decides the
two gaps of a space one by one rather than together; it still segments the
VTB test split as well as `vietnamese.model` (90.69% and 90.88% Word F1).
A space at the start or the end of a sentence, or in a run of spaces, is
still a token of its own (see
[Vietnamese](language-support/vietnamese.md#deciding-a-space-once)).

### cantonese_pos.model

| Property | Value |
|----------|-------|
| Language | Cantonese (粵語) |
| Training Corpus | UD Cantonese-HK (1,004 sentences) five times, then the UD Chinese-GSD train split (3,997 sentences) |
| Epochs | 100 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 87.12% pooled over three documents held out of training in turn; 85.11% on a fourth |
| Tagged Word F1 (held-out) | 74.40% pooled; 73.25% on the fourth |
| Throughput | not measured; on the same text, 1.31 times the tagging instructions of `chinese_pos.model` and 1.15 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~15.6 MB |

The feature set and the epochs were chosen on the documents held out of
training, as for `cantonese.model`. `full` was 1.7 to 1.8 points of Tagged
Word F1 above `balanced` and `fast` at 70 epochs, and 100 epochs were
0.21 points above 70; 150 gave the same as 100. It is the largest bundled
model. The Cantonese data alone gives a model of ~1.3 MB at 70.81% Tagged
Word F1 (`full`, 20 epochs).

### lao_pos.model

| Property | Value |
|----------|-------|
| Language | Lao (ພາສາລາວ) |
| Training Corpus | HVULao_NLP train (9,904 lines, space-preserving TSV protocol), its 28 tags mapped to UPOS |
| Epochs | 50 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 85.12% |
| Tagged Word F1 (held-out) | 77.52% |
| Throughput | not measured |
| File Size | ~5.7 MB |

The feature set and the epochs were chosen on the dev split of
`lao.model` (issue #388): `balanced` at 50 epochs was 0.12 points of
Tagged Word F1 above `fast` (standard error 0.05) and `full` (standard
error 0.11) at 50 epochs. HVULao_NLP tags with 28 parts of speech of its
own; `scripts/corpus_hvulao.py --pos` maps them to UPOS following the
UPOS that UD Thai-TUD gives the Thai cognates of the Lao function words
(see [Lao](language-support/lao.md#pos-tags) for the table). The held-out
figures are on the 980 test sentences that the dataset tags. Stage 1 has
the tag-dependent templates, so it decides the two gaps of a space one by
one; a space at the start or the end of a sentence, or in a run of
spaces, is still a token of its own.

### french_pos.model

| Property | Value |
|----------|-------|
| Language | French (français) |
| Training Corpus | UD French-GSD, French-ParisStories and French-Rhapsodie train (17,125 sentences and 580 added, in 13,333 lines, space-preserving TSV protocol), half the sentences rewritten in typeset styles |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.79% (GSD) |
| Tagged Word F1 (held-out) | 94.78% (GSD); 95.00% (ParisStories), 94.87% (Rhapsodie) |
| Throughput | not measured |
| File Size | ~4.8 MB |

The feature set and the epochs were chosen on the dev splits of the three
treebanks (issue #437): `full` was 1.12 points of Tagged Word F1 above
`balanced` on the GSD dev split (standard error 0.09), and 20 epochs were
0.06 above 10 (standard error 0.03); 50 were level on GSD and 0.12 above
20 on ParisStories (standard error 0.06), for a model 6% larger. Stage 1
uses `TW`. A contraction such as `du` (`de` + `le`) is one token with the
tag of its first word (`ADP`), as in the training corpus. A model with
the same feature set and epochs trained on GSD alone, as written and
without `TW`, scored 89.08% on the ParisStories test split and 92.02% on
Rhapsodie's; see [French](language-support/french.md#pre-trained-models).

### classical_tibetan_pos.model

| Property | Value |
|----------|-------|
| Language | Classical Tibetan (ཆོས་སྐད།) |
| Training Corpus | Tibetan in Digital Communication, four texts (32,302 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 91.67% pooled over three groups of texts; 97.00%, 87.89% and 88.89% per group |
| Tagged Word F1 (held-out) | 87.01% pooled; 92.93%, 83.05% and 83.72% per group |
| Throughput | not measured |
| File Size | ~6.7 MB |

The feature set and the epochs were chosen on three folds of texts held out
of training (issue #416): the mean Tagged Word F1 of `full` was 88.36% at 20
epochs, 1.43 points above `balanced` and 1.63 above `fast`, and it was the
best on every fold. The corpus has UPOS tags; its 294 words without one get
the tag `X`. Proper nouns are the weak point: on the last fifth of `bu_ston`
a model trained on the other texts tags 16% of them as such. See
[Classical Tibetan](language-support/classical-tibetan.md#pre-trained-models).

### spanish_pos.model

| Property | Value |
|----------|-------|
| Language | Spanish (español) |
| Training Corpus | UD Spanish-AnCora and Spanish-GSD train (28,473 sentences and 140 added, in 21,535 lines, space-preserving TSV protocol), half the sentences rewritten in typeset styles |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.81% (GSD); 99.94% (AnCora) |
| Tagged Word F1 (held-out) | 93.25% (GSD); 96.13% (AnCora) |
| Throughput | not measured |
| File Size | ~6.1 MB |

The feature set and the epochs were chosen on the dev splits of the two
treebanks (issue #474): `full` was 1.46 points of Tagged Word F1 above
`balanced` on AnCora (standard error 0.08) and 0.86 on GSD (standard error
0.08), and 20 and 50 epochs were level with 10. Stage 1 uses `TW`. The two
treebanks tag participles and years differently, so on the dev splits
a model of one of them is more than 2 points below that of the other on the
other; training on both costs 0.24
points on AnCora and 0.46 on GSD against the model of that treebank alone.
See [Spanish](language-support/spanish.md#two-treebanks).

### portuguese_pos.model

| Property | Value |
|----------|-------|
| Language | Portuguese (português) |
| Training Corpus | the six train splits of `portuguese.model` (21,070 sentences and 940 added, in 17,394 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.80% (Alienista); 99.93% (Porttinari) |
| Tagged Word F1 (held-out) | 92.47% (Alienista); 94.91% (Porttinari) |
| Throughput | not measured |
| File Size | ~5.2 MB |

The feature set and the epochs were chosen on dev data (issue #465): `full`
was 0.6 to 1.4 points of Tagged Word F1 above `balanced` on each treebank,
and 20 epochs were 0.49 points above 10 on DANTEStocks (standard error 0.11)
and level on the others. Stage 1 uses `TW`. UD Portuguese-GSD is not in the
training data, since it tags frequent words such as `que` unlike the other
treebanks; the model scores 91.68% on its test split. See
[Portuguese](language-support/portuguese.md#which-treebanks).

#### Usage

```sh
echo "これはテストです。" | litsea segment --pos -l japanese models/japanese_pos.model
```

Output:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
```

## Choosing a Model

- For **word segmentation**, use `<language>.model`, the model of the language of the text (see [Supported Languages](language-support/overview.md#supported-languages))
- For **POS tagging**, use the **two-stage** models (`<language>_pos.model`)
  with `segment --pos` / `evaluate --pos` (see [Two-Stage
  Tagging](algorithm/two-stage-tagging.md) for the architecture and measured
  figures; for English specifically, read the protocol note above before
  relying on `english_pos.model`'s segmentation quality).
- For **domain-specific** needs, consider [training your own model](training-guide/preparing-corpus.md) or [retraining](training-guide/retraining-models.md) an existing one

## Sample Data

The `resources/` directory also contains sample data used for benchmarking:

- **bocchan.txt** -- 坊っちゃん (Natsume Soseki), ~314 KB. Used by the `segment_long_japanese` benchmarks and differential tests.
- **wagahaiwa_nekodearu.txt** -- 吾輩は猫である (Natsume Soseki), ~1.1 MB, Aozora Bunko.
- **mujeong.txt** -- 무정 (Yi Kwang-su, 1917), ~786 KB, ko.wikisource.
- **rulin_waishi.txt** -- 儒林外史 (Wu Jingzi), ~985 KB, zh.wikisource.
- **pride_and_prejudice.txt** -- Pride and Prejudice (Jane Austen), ~688 KB, Project Gutenberg eBook #1342 (header, footer, and illustration captions stripped; one paragraph per line).
- **phraratchaphongsawadan.txt** -- พระราชพงศาวดาร ฉบับพระราชหัตถเลขา (the Royal Autograph Chronicle), part 1 as printed in 1912 by the History Club of Siam (โบราณคดีสโมสร), ~979 KB, th.wikisource (the chronicle chapters only; editorial footnotes, chapter headings and page headers stripped; one paragraph per line).
- **shiji.txt** -- 史記 (Sima Qian), ~991 KB, zh.wikisource (維基文庫點校本): 85 chapters from 卷002 to 卷108, leaving out the tables and the treatises (卷013 to 卷030) and the chapters that interleave commentary or mark text in colors (卷001, 卷006, 卷038, 卷040, 卷092); punctuation removed, as Kyoto's text has none; one paragraph per line.
- **viet_nam_phong_tuc.txt** -- Việt Nam phong tục (Phan Kế Bính, 1915), ~707 KB, vi.wikisource: the preface and the 98 articles, in the spelling of the transcribed edition (the syllables of many compounds joined by hyphens, as in `giáo-dục`); page numbers, section separators and tables (verse metre diagrams and word lists) removed; one paragraph per line.
- **zukwaa_kingtaam.txt** -- 俗話傾談 (邵紀棠, Qing dynasty), ~253 KB, zh.wikisource (the 番邑黃從善堂 edition): the six volumes, with the commentary notes removed; one paragraph per line. Cantonese dialogue within literary narration, in older spellings (嘅, 咗 and 喺 do not occur), so it measures speed only; no larger public-domain Cantonese text was found.
- **kotmai_aya.txt** -- ກົດໝາຍອາຍາ (the Criminal Law of the Lao PDR, 9 November 2005), ~251 KB, wikisource.org (revision 697222): the outline copies of the headings removed; one paragraph per line. It writes the vowel am as U+0ECD U+0EB2 throughout and has almost no spaces between phrases, so it measures speed only; no public-domain Lao literary text was found in Unicode.
- **madame_bovary.txt** -- Madame Bovary (Gustave Flaubert, 1857), ~713 KB, Project Gutenberg eBook #14155: the novel from its first sentence to its last, without the part and chapter headings and the `_` italic marks; one paragraph per line. It writes the apostrophe as U+2019 and puts no space before `;` `:` `!` `?`.
- **jatakanidana.txt** -- the Jātaka-nidāna in Tibetan (D32, Derge Kangyur vol. 34), ~659 KB, [Esukhia's derge-kangyur](https://github.com/Esukhia/derge-kangyur) at commit a582cf47: one side of a folio per line, without the page and line numbers, and with the suggested one of two readings where the edition gives both.
- **los_pazos_de_ulloa.txt** -- Los pazos de Ulloa (Emilia Pardo Bazán, 1886), ~505 KB, Project Gutenberg eBook #18005: the novel from its first sentence to its last, without the volume and chapter headings and the `_` italic marks, and with an em dash for the `--` of the transcription; one paragraph per line.
- **dom_casmurro.txt** -- Dom Casmurro (Machado de Assis, 1899), ~379 KB, Project Gutenberg eBook #55752: the 148 chapters, without their numbers and titles and the `_` and `**` marks, and with an em dash for the `--` of the transcription; one paragraph per line. It is in the spelling of its time (`elle`, `commigo`), so it measures speed only.

The `wagahaiwa_nekodearu.txt`, `mujeong.txt`, `rulin_waishi.txt`,
`pride_and_prejudice.txt`, `phraratchaphongsawadan.txt`, `shiji.txt`,
`viet_nam_phong_tuc.txt`, `zukwaa_kingtaam.txt`, `kotmai_aya.txt`,
`madame_bovary.txt`, `jatakanidana.txt`, `los_pazos_de_ulloa.txt` and
`dom_casmurro.txt` corpora feed the `external_corpus` benchmark group (see
[Benchmarking](advanced/benchmarking.md)). The external
[tokenizer-speed-bench](https://github.com/mosuka/tokenizer-speed-bench)
harness downloads the first four of them from this repository, so its
corpora are byte-identical; it has no corpus of the other languages. All are
public domain (the scan the Thai text was transcribed from is marked public
domain in Thailand on Wikimedia Commons, and was published in 1912; the 史記
work page on zh.wikisource is marked `{{PD-old}}`, and the Việt Nam phong
tục work page on vi.wikisource `{{PD-old-80}}`; Phan Kế Bính died in 1921;
the 俗話傾談 work page on zh.wikisource is marked `{{清朝作品}}`, a work of the Qing
dynasty; the Lao Criminal Law page carries no license template, and
Wikimedia Commons' copyright rules for Laos list official texts of a
legislative nature among the works that Law No. 50/NA of 2023 on
Intellectual Property does not protect; the README of derge-kangyur puts its
text in the public domain).
