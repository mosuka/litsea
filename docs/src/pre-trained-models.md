# Pre-trained Models

Litsea ships with several pre-trained models in the `models/` directory.

## Downloading a model

The models live in the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory of the repository, and each release attaches every language model as an individual asset:

```text
https://github.com/mosuka/litsea/releases/download/<tag>/litsea-japanese-<tag>.model
https://github.com/mosuka/litsea/releases/download/<tag>/litsea-japanese_pos-<tag>.model
...
```

`<tag>` is that of the release, such as `v1.2.3`. In the releases of Litsea 0.20 and earlier, the files are named as in `models/`, such as `japanese.model`.

The release makes these files itself: it trains every model with the code of the version, by the commands on the page of the language ([Training Procedure](#training-procedure)), and stops if one of them is not the file in `models/`, byte for byte ([#529](https://github.com/mosuka/litsea/issues/529)).

Those URLs are stable per release, and small enough to fetch only what you need (86 KB to 16 MB each). Two consequences:

- The CLI takes one directly (it is always built with the `remote_model` feature), and so does the library with `remote_model` enabled: `litsea segment https://github.com/mosuka/litsea/releases/download/<tag>/litsea-japanese-<tag>.model`.
- The [WebAssembly binding](bindings/wasm.md), which has no `fromUri`, can `fetch` one in the page and pass the bytes to `Segmenter.fromBytes`.

Take the models of the release that you use Litsea from: the model format can change between releases, and a model of Litsea 0.20 or earlier is refused (see [Compatibility](advanced/model-file-format.md#compatibility)). Pinning a release tag rather than `main` also keeps a deployment on one set of model weights; the models are retrained between releases, and held-out scores move with them.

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
as a 2-class (boundary/non-boundary) Averaged Perceptron, whose two weights
per feature are then collapsed to one (issue #165).
The collapse changes no decision: a position starts a word if the weight of
the boundary class is at least that of the other, so the difference of the
two weights is all that counts. A perceptron trained this way reaches
substantially higher held-out quality than AdaBoost's presence-stump weak
learners on the same corpus and templates, at the cost of a larger model
file (more distinct features get non-zero weight). `litsea train` does all
of it (see [Training Procedure](#training-procedure) below).

### japanese.model

| Property | Value |
|----------|-------|
| Language | Japanese |
| Training Corpus | UD Japanese-GSD (space-preserving TSV corpus), 100 sentences again without their full stop (7,150 lines) |
| Epochs | 100 |
| Feature Templates | all 46, including `WC` and the `TW` character trigrams (issue #336) |
| Pruned To | top 40,000 features by \|weight\| (39,484 after the second training) |
| Word F1 (held-out) | 97.18% |
| Boundary F1 (held-out) | 98.78% |
| File Size | ~1.2 MB |

The `TW` character trigrams raised the held-out Word F1 from 96.70% to
97.20% (issue #336). That model had 80,000 features. Since `--prune` trains
a second time, half of them are enough (issue #504; see
[Pruning](training-guide/training-models.md#pruning)).

### korean.model

| Property | Value |
|----------|-------|
| Language | Korean |
| Training Corpus | UD Korean-GSD (space-preserving TSV corpus), some sentences joined into one line (3,628 lines) |
| Epochs | 30 |
| Feature Templates | tag-free (pointwise, issue #183) |
| Pruned To | not pruned (3,128 features) |
| Word F1 (held-out) | 99.91% |
| Boundary F1 (held-out) | 99.96% |
| File Size | ~86 KB |

The Korean model is trained and evaluated on text that preserves the
original inter-eojeol spaces (each space is its own token; space tokens are
excluded from the F1 computation). Spaces mark most word boundaries in
Korean, so a model that sees them during training resolves the UD
Korean-GSD standard almost deterministically -- this is also why Korean's
feature count and file size stay small (there is little ambiguity left for
the model to learn).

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
| Training Corpus | UD English-EWT (space-preserving TSV corpus), 840 sentences added for titles and initials and 300 with a short name at the end, some sentences joined into one line (10,916 lines) |
| Epochs | 100 |
| Feature Templates | tag-free (pointwise, issue #183), no WC features, with the `TW` character trigrams (issue #336) |
| Pruned To | top 7,500 features by \|weight\| (7,370 after the second training) |
| Word F1 (held-out) | 98.52% |
| Boundary F1 (held-out) | 99.25% |
| File Size | ~196 KB |

Like `korean.model`, `english.model` is trained and evaluated on text that
preserves the original spaces (each space is its own token, excluded from
the F1 computation); see [English](language-support/english.md) for the
space-preserving training protocol, the multiword-token (contraction)
handling, and the sweeps that picked the tag-free / no-WC configuration
(issue #183) and, with `TW`, 100 epochs and 10,000 features (issue #336),
7,500 since `--prune` trains a second time (issue #504).
`TW` raised held-out Word F1 from 98.31% to 98.59%. Joining some of the
training sentences (issue #501) then changed it to 98.55%, and raised it from
94.54% to 98.51% on lines of several sentences (see
[Preparing a Corpus](training-guide/preparing-corpus.md#several-sentences-per-line)).
With the sentences that end with a [short
name](training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence)
(issue #536) they are 98.52% and 98.42%.
English's residual boundary ambiguity (contractions,
hyphenated compounds, abbreviations like "U.S.") is why its held-out Word
F1 sits below Korean's near-deterministic 99.91%, even though both share
the same space-preserving recipe.

### chinese.model

| Property | Value |
|----------|-------|
| Language | Chinese (Simplified & Traditional) |
| Training Corpus | UD Chinese-GSD + UD Chinese-GSDSimp, 200 sentences added with a word of another script (8,194 lines, space-preserving TSV corpus) |
| Epochs | 150 |
| Pruned To | top 60,000 features by \|weight\| (59,040 after the second training) |
| Word F1 (held-out) | 90.94% (GSD, Traditional) / 91.05% (GSDSimp, Simplified) |
| Boundary F1 (held-out) | 95.71% / 95.82% |
| File Size | ~1.7 MB |

UD Chinese-GSDSimp holds the sentences of UD Chinese-GSD converted to
Simplified characters, so the Chinese models are trained on both train
splits and evaluated on both test splits (issue #331; see [Training
Procedure](#training-procedure) for the corpus). Trained on GSD alone, the
previous `chinese.model` scored 90.69% Word F1 on GSD but 80.68% on
GSDSimp. The combined model has more distinct features, and pruned to
80,000 of them it scored 90.46% and 90.33%. Since `--prune` trains a second
time, 60,000 are within one standard error (about 0.27 points) of the best
dev score (issue #504; see
[Pruning](training-guide/training-models.md#pruning)). Until the corpus kept the spaces
of the text, the model cut words such as `Microsoft` (issue #594; see
[Chinese](language-support/chinese.md#training-corpus)).

### thai.model

| Property | Value |
|----------|-------|
| Language | Thai |
| Training Corpus | UD Thai-TUD (space-preserving TSV corpus), 100 sentences added with a word of another script (3,002 lines) |
| Epochs | 10 |
| Feature Templates | with the tag features, the `TW` character trigrams (issue #336) and the `QW` character 4-grams (issue #343), no WC features |
| Pruned To | top 17,500 features by \|weight\| (17,254 after the second training) |
| Word F1 (held-out) | 88.63% |
| Boundary F1 (held-out) | 95.63% |
| File Size | ~580 KB |

Thai is written without spaces between most words, but its text has
spaces between phrases and sentences (11.3% of the word boundaries in the
TUD train split), so the model is trained and evaluated on the
space-preserving corpus like Korean and English (issue #332). It keeps
the tag-dependent templates: tag-free, it lost 0.86 points on the dev
split (measured before `TW`, issue #332). The `TW` character trigrams
raised its held-out Word F1 from 83.54% to 88.40% (issue #336), and the
`QW` character 4-grams to 89.05% (issue #343), with 35,000 features. Since
`--prune` trains a second time, half of them are enough (issue #504). Of the
languages with a
held-out test split, only Lao scores lower (85.94%, on another dataset);
Cantonese, which has no train split, scores lower on documents held out
of training. See
[Thai](language-support/thai.md) for the character
types, the dev-split choices, the UD Thai-PUD figures and a comparison
with `Intl.Segmenter`.

### classical_chinese.model

| Property | Value |
|----------|-------|
| Language | Classical Chinese (文言) |
| Training Corpus | UD Classical_Chinese-Kyoto, as sentences followed by paragraphs, 100 sentences added with a word of another script (78,729 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), base templates only: no WC, `TW` or `QW` (22 of the 38 templates) |
| Pruned To | top 20,000 features by \|weight\| (19,500 after the second training) |
| Word F1 (held-out) | 98.32% per sentence, 98.21% per paragraph (test); 95.19% on works held out of training |
| Boundary F1 (held-out) | 99.29% / 99.39% (test) |
| File Size | ~567 KB |

Kyoto's dev and test splits are cut from the same works as its train
split, so the settings were chosen by leave-one-document-out over the 8
works of the train split instead of on the dev split (issue #334): each
work is held out of training in turn and scored per paragraph. The mean
over the 8 works is 95.19% Word F1, and the works range from 81.81%
(金剛般若波羅蜜經) to 99.10% (禮記); read the test score as one for works
the model has seen. See
[Classical Chinese](language-support/classical-chinese.md) for the
character types, the template comparison and the scores per work.

### vietnamese.model

| Property | Value |
|----------|-------|
| Language | Vietnamese |
| Training Corpus | UD Vietnamese-VTB train and dev (space-preserving TSV corpus), 25% of the sentences with their punctuation attached, 140 sentences added for titles, some sentences joined into one line (2,000 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `SY` syllable templates (issue #333): no WC, `TW` or `QW` (25 of the 41 templates) |
| Pruned To | not pruned (22,968 features) |
| Word F1 (held-out) | 91.05% (test); 87.45% on UD Vietnamese-TueCL |
| Boundary F1 (held-out) | 96.54% (test) |
| File Size | ~731 KB |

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
| Training Corpus | UD Cantonese-HK five times, then the UD Chinese-GSD train split and 200 sentences with words of other scripts (space-preserving TSV corpus) |
| Epochs | 30 |
| Feature Templates | tag-free (pointwise), the base templates and `WC`, as for Chinese: no `TW` or `QW` |
| Pruned To | not pruned (125,047 features) |
| Word F1 (held-out) | 86.32% pooled over three documents, each held out of training in turn; 85.07% on a fourth, held out of every choice |
| File Size | ~3.7 MB |

UD Cantonese-HK has only a test split, so the bundled models are trained
on the whole treebank, and the held-out figures come from models trained
the same way on part of it: the settings were chosen by
leave-one-document-out over three of its four documents, and models
trained on those three scored the fourth once (issue #382). Adding the
train split of UD Chinese-GSD (written Mandarin in Traditional
characters) raised the held-out Word F1 by 5.11 points. The function-word
class `F` lists Cantonese words (嘅, 咗, 喺, …) in place of Chinese's. The
gold file in `resources/eval/` is the whole treebank, which the models
are trained on. See [Cantonese](language-support/cantonese.md) for the
character types, the template comparison, the training data and the
scores per document.

### lao.model

| Property | Value |
|----------|-------|
| Language | Lao (ພາສາລາວ) |
| Training Corpus | HVULao_NLP train (space-preserving TSV corpus, 9,973 lines) and 50 sentences with abbreviations |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and the `QW` character 4-grams, as for Thai: no WC features |
| Pruned To | not pruned (85,896 features) |
| Word F1 (held-out) | 85.94% |
| Boundary F1 (held-out) | 94.70% |
| File Size | ~2.9 MB |

Lao is written like Thai, without spaces between most words and with
spaces between phrases (15.84% of the word boundaries of the training
corpus), so the model is trained and evaluated on a space-preserving
corpus (issue #388). HVULao_NLP is not a treebank: its segmented text and
its raw text are in separate files, and `scripts/corpus/corpus_hvulao.py` copies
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
| Training Corpus | UD French-GSD, French-ParisStories and French-Rhapsodie train (space-preserving TSV corpus, 17,125 sentences), half the sentences rewritten in typeset styles, 580 sentences added for titles and initials, some joined into one line (13,421 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for English: no WC features |
| Pruned To | not pruned (9,344 features) |
| Word F1 (held-out) | 99.79% (GSD); 99.62% (ParisStories), 99.62% (Rhapsodie) |
| Boundary F1 (held-out) | 99.90% (GSD) |
| File Size | ~252 KB |

French is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like English (issue #437). The
character types are English's codes, with the accented Latin letters as
letters, the guillemets as punctuation and U+202F as a space, and half the
training sentences are rewritten with
U+2019 apostrophes and the no-break spaces of typeset French, which the
treebanks do not have; on the GSD test split rewritten in those styles,
the Word F1 is 99.76% to 99.79%. A contraction such as `du`
(`de` + `le`) is one token. The gold file of the GSD test split is in
`resources/eval/`; see [French](language-support/french.md) for the
dev-split choices and the scores per style.

### classical_tibetan.model

| Property | Value |
|----------|-------|
| Language | Classical Tibetan (ཆོས་སྐད།) |
| Training Corpus | Tibetan in Digital Communication, four texts (space-preserving TSV corpus), 100 sentences added with a word of another script (32,402 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and the `SY1` to `SY7` syllable templates: no WC features |
| Pruned To | not pruned (91,663 features) |
| Word F1 (held-out) | 91.47% pooled over three groups of texts; 96.71%, 87.83% and 88.68% per group |
| Boundary F1 (held-out) | 98.73%, 94.71% and 95.64% per group |
| File Size | ~3.7 MB |

Classical Tibetan writes a mark after each syllable, the tsheg, and does
not mark words (issue #416). The `SY` templates read the two whole
syllables on each side of a tsheg; `SY4` to `SY7` are for Tibetan alone. The corpus has
no test split and the bundled model is trained on all of it, so the held-out
figures come from models trained the same way on two of the three groups of
texts and scored on the last fifth of the pages of the third. These pages
are the gold file in `resources/eval/`, which is **not** held out for the
bundled models. The model is for Classical, not modern, Tibetan. See
[Classical Tibetan](language-support/classical-tibetan.md) for the choices
and the sources.

### spanish.model

| Property | Value |
|----------|-------|
| Language | Spanish (español) |
| Training Corpus | UD Spanish-AnCora and Spanish-GSD train (space-preserving TSV corpus, 28,473 sentences), half the sentences rewritten in typeset styles, 300 sentences added for titles and 600 with a short name at the end, some joined into one line (22,176 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (7,596 features) |
| Word F1 (held-out) | 99.81% (GSD); 99.94% (AnCora) |
| Boundary F1 (held-out) | 99.93% (GSD); 99.98% (AnCora) |
| File Size | ~205 KB |

Spanish is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with the same
character types (issue #474). A pronoun attached to its verb is a word of
its own (`hacer` + `se`, `situándo` + `se`); the contractions `del` and
`al` are one token. Half the
training sentences are rewritten with guillemets or curly quotation marks,
dashes and no-break spaces, which AnCora does not have. The gold file of the GSD
test split is in `resources/eval/`; see
[Spanish](language-support/spanish.md) for how to rebuild AnCora's, the
dev-split choices and the scores on treebanks the model is not trained
on.

### portuguese.model

| Property | Value |
|----------|-------|
| Language | Portuguese (português) |
| Training Corpus | UD Portuguese-Bosque (the sentences from Folha de S. Paulo only), -Porttinari, -PetroGold, -PortJur, -DANTEStocks and -Alienista train (space-preserving TSV corpus, 21,070 sentences), 1,020 sentences added for titles and initials and 600 with a short name at the end, some joined into one line (17,984 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (14,896 features) |
| Word F1 (held-out) | 99.81% (Alienista); 99.93% (Porttinari) |
| Boundary F1 (held-out) | 99.93% (Alienista); 99.97% (Porttinari) |
| File Size | ~402 KB |

Portuguese is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with the same
character types (issue #465). A pronoun after a hyphen is a word of its own,
with the hyphen (`tornou` + `-se`); contractions such as `do` and `na` are
one token, while `ao` is `a` + `o`. The gold file of the Alienista test
split is in `resources/eval/`; see
[Portuguese](language-support/portuguese.md) for the scores on nine other
test sets, the dev-split choices and the sources of the text.

### russian.model

| Property | Value |
|----------|-------|
| Language | Russian (русский) |
| Training Corpus | UD Russian-GSD and Russian-Taiga train, without the poems of Taiga (space-preserving TSV corpus, 122,772 sentences; GSD and the short texts of Taiga three times), half of the sentences rewritten in typeset styles, 780 sentences added for abbreviations, some joined into one line (124,421 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (23,625 features) |
| Word F1 (held-out) | 99.25% (GSD); 99.22% (Taiga) |
| Boundary F1 (held-out) | 99.67% (GSD); 99.66% (Taiga) |
| File Size | ~664 KB |

Russian is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with the Cyrillic
letters in the classes of the Latin ones (issue #467). Abbreviations such as
`г.` and `ул.` keep their period, and words such as `кто-то` are kept whole.
The gold file of the GSD test split is in `resources/eval/`; see
[Russian](language-support/russian.md) for the scores per kind of text, the
choices on held-out data and the sources of the text.

### german.model

| Property | Value |
|----------|-------|
| Language | German (Deutsch) |
| Training Corpus | UD German-GSD train, without the news (space-preserving TSV corpus, 13,118 sentences), the text mended, 308 sentences left out, the quotation marks and dashes of half of the others rewritten in typeset styles (497 sentences have any), 5,300 sentences added for abbreviations and ordinals and 1,200 with a short name at the end, some joined into one line (14,596 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for French: no WC features |
| Pruned To | not pruned (7,559 features) |
| Word F1 (held-out) | 99.84% (PUD, Wikipedia); 99.90% (GSD) |
| Boundary F1 (held-out) | 99.94% (PUD, Wikipedia); 99.96% (GSD) |
| File Size | ~202 KB |

German is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with its character types
(issue #439). Ordinals and abbreviations such as `3.`, `z. B.` and `bzw.` keep
their period, and a compound with hyphens is cut at them, as in the treebank.
The gold file is not from GSD: it has the 500 Wikipedia sentences of UD
German-PUD, which the model is not trained on. See
[German](language-support/german.md) for the scores per kind of text, the
choices on held-out data and the sources of the text.

### persian.model

| Property | Value |
|----------|-------|
| Language | Persian (فارسی) |
| Training Corpus | UD Persian-PerDT train (space-preserving TSV corpus, 26,196 sentences), some joined into one line (19,667 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and `WD1`, the whole string between two spaces or marks: no WC features |
| Pruned To | not pruned (11,867 features) |
| Word F1 (held-out) | 99.76% |
| Boundary F1 (held-out) | 99.91% |
| File Size | ~390 KB |

Persian is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like English (issue #463). A pronoun or a
form of the copula that is attached to a word is a word of its own, as in the
treebank: `کتابش` (his book) is `کتاب` and `ش`. The Arabic letters `ي`, `ى` and
`ك` are read as the Persian `ی` and `ک`. The gold file is not in the repository; see
[Persian](language-support/persian.md) for the commands that rebuild it, the
choices on the dev split and the sources of the text.

### indonesian.model

| Property | Value |
|----------|-------|
| Language | Indonesian (Bahasa Indonesia) |
| Training Corpus | UD Indonesian-GSD train, UD Indonesian-CSUI train and the news of UD Indonesian-PUD (space-preserving TSV corpus, 5,638 sentences), the text of GSD mended, `persen` written as `%` in 79 sentences, 1,260 sentences added for abbreviations, 240 for attached words and 600 with a short name at the end, some joined into one line (5,821 lines) |
| Epochs | 20 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and `WD1`, as for Persian: no WC features |
| Pruned To | not pruned (9,799 features) |
| Word F1 (held-out) | 99.61% (PUD, Wikipedia); 99.53% (GSD); 99.38% (CSUI) |
| Boundary F1 (held-out) | 99.85% (PUD, Wikipedia); 99.82% (GSD); 99.77% (CSUI) |
| File Size | ~274 KB |

Indonesian is written with spaces between words, so the model is trained and
evaluated on the space-preserving corpus like French, with its character types
(issue #444). Pronouns and particles attached to a word are words of their own, as
in the treebanks: `rumahnya` (his house) is `rumah` and `nya`. The gold file has the
500 Wikipedia sentences of UD Indonesian-PUD, which the model is not trained on.
See [Indonesian](language-support/indonesian.md) for the choices on held-out data
and the sources of the text.

### hebrew.model

| Property | Value |
|----------|-------|
| Language | Hebrew (עברית) |
| Training Corpus | UD Hebrew-IAHLTwiki train and UD Hebrew-IAHLTknesset train (space-preserving TSV corpus, 6,660 sentences), 13 ranges of numbers cut into three words, 294 integers changed into decimals, larger numbers and ranges, some sentences joined into one line (5,052 lines) |
| Epochs | 40 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams, `WD1`, and `KW1` and `KW2`, which say whether the parts of a string are known words: no WC features |
| Pruned To | not pruned (33,672 features, and 15,585 known words) |
| Word F1 (held-out) | 96.47% (IAHLTwiki); 96.83% (IAHLTknesset) |
| Boundary F1 (held-out) | 98.75% (IAHLTwiki); 98.85% (IAHLTknesset) |
| File Size | ~1.3 MB |

Hebrew is written with spaces, so the model is trained and evaluated on the
space-preserving corpus like English (issue #442). But the article, many prepositions,
the conjunction "and" and attached pronouns are written together with another word, and
are words of their own, as in the treebanks: `ובבית` (and in a house) is `ו`, `ב` and
`בית`. Cutting at the spaces and around the punctuation scores 55.04% Word F1 on
the test split of IAHLTwiki. The gold file is that split without one article. See
[Hebrew](language-support/hebrew.md) for the choices on the dev splits and the sources
of the text.

### turkish.model

| Property | Value |
|----------|-------|
| Language | Turkish (Türkçe) |
| Training Corpus | UD Turkish-BOUN train and UD Turkish-Tourism train, UD Turkish-FrameNet and the news of UD Turkish-PUD (space-preserving TSV corpus, 26,421 sentences), their words cut in one way, 4,920 sentences added for abbreviations and 322 with other numbers in BOUN, some sentences joined into one line (24,028 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams, and `KW1` and `KW2`, which say whether the parts of a string are known words: no WC features |
| Pruned To | not pruned (9,798 features, and 40,412 known words) |
| Word F1 (held-out) | 99.43% (PUD, Wikipedia); 99.27% (BOUN) |
| Boundary F1 (held-out) | 99.79% (PUD, Wikipedia); 99.72% (BOUN) |
| File Size | ~682 KB |

Turkish is written with spaces, so the model is trained and evaluated on the
space-preserving corpus like English (issue #476). The forms of "to be" after a noun or an
adjective, and the `ki` of `evdeki` (the one in the house), are words of their own, without
a space before them: `güzeldi` (was beautiful) is `güzel` and `di`. The treebanks do not cut
them in one way, so `litsea corpus convert -l turkish` does, in the gold data too. The gold
file has the Wikipedia half of UD Turkish-PUD. See [Turkish](language-support/turkish.md)
for the choices on held-out data and the sources of the text.

### romanian.model

| Property | Value |
|----------|-------|
| Language | Romanian (Română) |
| Training Corpus | UD Romanian-RRT train, without three of its sources and listed twice, and UD Romanian-SiMoNERo train (space-preserving TSV corpus, 16,178 sentences), their words cut in one way, 5,120 sentences added for abbreviations and 1,200 for attached words, 17,155 again without diacritics, some sentences joined into one line (29,838 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams: no WC features |
| Pruned To | not pruned (7,127 features) |
| Word F1 (held-out) | 99.72% (RRT); 99.93% (SiMoNERo) |
| Boundary F1 (held-out) | 99.89% (RRT); 99.97% (SiMoNERo) |
| File Size | ~191 KB |

Romanian is written with spaces, so the model is trained and evaluated on the
space-preserving corpus like English (issue #466). Words that a hyphen joins are words of
their own: `s-a` is `s-` and `a`, and `să-l` is `să` and `-l`. The two treebanks do not cut
all numbers and compounds in one way, so `litsea corpus convert -l romanian` does, in the
gold data too. Half of the training sentences are copies without diacritics, as Romanian is
often typed. The scores are those on the whole test splits; the gold file has the sentences
of RRT from sources with open terms. See [Romanian](language-support/romanian.md) for the
choices on the dev splits and the sources of the text.

### dutch.model

| Property | Value |
|----------|-------|
| Language | Dutch (Nederlands) |
| Training Corpus | UD Dutch-LassySmall train and UD Dutch-Alpino train without 60 sentences (space-preserving TSV corpus, 26,046 sentences), 1,204 of them rewritten in typeset styles, 1,160 sentences added for abbreviations and 1,800 for units and short names at the end of a sentence and capital letters before a comma, some sentences joined into one line (23,250 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams: no WC features |
| Pruned To | not pruned (6,103 features) |
| Word F1 (held-out) | 99.95% (LassySmall); 99.92% (Alpino) |
| Boundary F1 (held-out) | 99.98% (LassySmall); 99.97% (Alpino) |
| File Size | ~164 KB |

Dutch is written with spaces, so the model is trained and evaluated on the space-preserving
corpus like English (issue #432). All that a space does not show is where punctuation is a word
of its own: a word keeps its apostrophe (`'s avonds`, `foto's`), an abbreviation its period
(`blz.`, `12 okt.`) and a number its marks (`9%`, `1914-1918`). The two treebanks cut words in the
same way. The gold file is the test split of LassySmall, text of Wikipedia. See
[Dutch](language-support/dutch.md) for the choices on the dev splits and the sources of the text.

### czech.model

| Property | Value |
|----------|-------|
| Language | Czech (čeština) |
| Training Corpus | UD Czech-CAC train with numbers and units for its wildcards (space-preserving TSV corpus, 22,075 of 23,478 sentences), some of them rewritten in typeset styles, 5,040 sentences added for abbreviations, titles, units and other forms, each sentence again without diacritics, and the 500 sentences of UD Czech-PUD from the news, some sentences joined into one line (40,965 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates: no WC features and no character trigrams |
| Pruned To | not pruned (1,957 features) |
| Word F1 (held-out) | 99.83% (PUD, Wikipedia); 100.00% (CAC) |
| Boundary F1 (held-out) | 99.92% (PUD, Wikipedia); 100.00% (CAC) |
| File Size | ~52 KB |

Czech is written with spaces, so the model is trained and evaluated on the space-preserving corpus
like English (issue #430). Its treebanks cut what many others leave together: the period of an
abbreviation (`např` `.`) or an ordinal (`31` `.`), the hyphen (`je` `-` `li`) and a letter from the
digit next to it (`53` `letý`). The text of CAC has a mark in place of every number, so numbers are
written into it first. The gold file is the Wikipedia half of PUD. See
[Czech](language-support/czech.md) for how the settings were chosen and for the sources of the text.

### italian.model

| Property | Value |
|----------|-------|
| Language | Italian (italiano) |
| Training Corpus | the train and dev splits of UD Italian-TWITTIRO and -MarkIT, the train split of -ParlaMint and the 500 sentences of -PUD from the news, cut and tagged in one way (space-preserving TSV corpus, 3,060 sentences), some of them rewritten in typeset styles, 7,612 sentences added for abbreviations, verbs with pronouns, numbers and other forms, some sentences joined into one line (8,777 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams and `WD1`: no WC features |
| Pruned To | not pruned (8,324 features) |
| Word F1 (held-out) | 99.86% (PUD, Wikipedia); 99.95% (ParlaMint); 99.89% (MarkIT); 99.48% (TWITTIRO) |
| Boundary F1 (held-out) | 99.95% (PUD, Wikipedia); 99.98% (ParlaMint); 99.96% (MarkIT); 99.78% (TWITTIRO) |
| File Size | ~235 KB |

Italian is written with spaces, so the model is trained and evaluated on the space-preserving corpus
like English (issue #446). What a space does not show: an elided word is a word (`l'` `uomo`), and so
are a pronoun after a verb (`far` `lo`) and a percent sign, while `Emilia-Romagna`, `4,4` and
`dott.` are one word each. The treebanks that may be used for any purpose are small and have hardly any
abbreviation, so sentences are added for these. The gold file is the Wikipedia half of PUD. See
[Italian](language-support/italian.md) for how the settings were chosen and for the sources of the text.

### hindi.model

| Property | Value |
|----------|-------|
| Language | Hindi (हिन्दी) |
| Training Corpus | the 500 sentences of UD Hindi-PUD from the news, cut in one way, five times, and 11,000 lines of the Hindi Wikipedia, some of them joined into one line (space-preserving TSV corpus, 11,060 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates: no WC, `TW` or `WD1` features |
| Pruned To | not pruned (3,855 features) |
| Word F1 (held-out) | 100.00% (PUD, Wikipedia) |
| Boundary F1 (held-out) | 100.00% (PUD, Wikipedia) |
| File Size | ~105 KB |

Hindi is written with spaces, so the model is trained and evaluated on the space-preserving corpus
like English (issue #539). What a space does not show is where a mark is a part of a word: the period
of `डॉ.` is, and that of the end of a sentence is not. The gold file is the Wikipedia half of PUD. See
[Hindi](language-support/hindi.md) for the sentences of the Wikipedia and for how the settings were
chosen.

### arabic.model

| Property | Value |
|----------|-------|
| Language | Arabic (العربية) |
| Training Corpus | the 500 sentences of UD Arabic-PUD from the news, cut in one way, ten times, and 11,000 lines of the Arabic Wikipedia and 5,000 of Tatoeba, some of them joined into one line (space-preserving TSV corpus, 17,993 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates, the `TW` character trigrams, `WD1`, and `KW1` and `KW2`, as for Hebrew: no WC features |
| Pruned To | not pruned (38,271 features) |
| Word F1 (held-out) | 99.47% (PUD, Wikipedia) |
| Boundary F1 (held-out) | 99.81% (PUD, Wikipedia) |
| File Size | ~2.0 MB |

Arabic is written with spaces, so the model is trained and evaluated on the space-preserving corpus like
English (issue #540). "And", some prepositions and the pronouns are written together with a word and are
words of their own: `وبكتابه` (and with his book) is `و`, `ب`, `كتاب` and `ه`. The gold file is the Wikipedia
half of PUD. See [Arabic](language-support/arabic.md) for the tagged sentences and for how the settings
were chosen.

### afrikaans.model

| Property | Value |
|----------|-------|
| Language | Afrikaans |
| Training Corpus | the train split of UD Afrikaans-AfriBooms, with its tags corrected, three times, and 11,000 lines of the Afrikaans Wikipedia and 4,781 of Tatoeba, some of them joined into one line (space-preserving TSV corpus, 15,068 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates and the `TW` character trigrams, as for Dutch: no WC features |
| Pruned To | not pruned (8,082 features) |
| Word F1 (held-out) | 99.92% (AfriBooms) |
| Boundary F1 (held-out) | 99.97% (AfriBooms) |
| File Size | ~218 KB |

Afrikaans is written with spaces, so the model is trained and evaluated on the space-preserving corpus like
English (issue #422). The article `'n`, a compound such as `Suid-Afrika` and an abbreviation such as `ds.` are
one word. The treebank has documents of the government only, and the tagged sentences show the model what other
texts have. See [Afrikaans](language-support/afrikaans.md) for these sentences and for how the settings were
chosen.

### marathi.model

| Property | Value |
|----------|-------|
| Language | Marathi |
| Training Corpus | the train splits of UD Marathi-CMUPAN and UD Marathi-UFAL, with their words and tags in one way, three times, and 21,000 lines of the Marathi Wikipedia and 5,000 of Tatoeba, some of them joined into one line (space-preserving TSV corpus, 37,847 lines) |
| Epochs | 10 |
| Feature Templates | tag-free (pointwise), the base templates alone, as for Hindi |
| Pruned To | not pruned (3,359 features) |
| Word F1 (held-out) | 100.00% (UFAL) |
| Boundary F1 (held-out) | 100.00% (UFAL) |
| File Size | ~93 KB |

Marathi is written with spaces, so the model is trained and evaluated on the space-preserving corpus like
English (issue #455). A case ending is a part of its word, and an abbreviation such as `डॉ.` keeps its period.
See [Marathi](language-support/marathi.md) for the treebanks, for the tagged sentences and for how the settings
were chosen.

### polish.model

| Property | Value |
|----------|-------|
| Language | Polish (polski) |
| Training Corpus | NKJP1M-SGJP without one text of 20 (space-preserving TSV corpus, 17,211 paragraphs), some of its numbers and spaces rewritten, 39,656 pieces of sentences added for verbs with an ending and words that look like one, words with a hyphen, units and lines in capital letters, and a copy of each line without diacritics (110,674 lines) |
| Epochs | 20 |
| Feature Templates | the base templates, the `TW` character trigrams and `WD1`, the whole string between two spaces or marks: no WC features. Not tag-free |
| Pruned To | not pruned (31,952 features) |
| Word F1 (held-out) | 99.87% (PUD, Wikipedia); 99.90% (NKJP1M-SGJP) |
| Boundary F1 (held-out) | 99.94% (PUD, Wikipedia); 99.95% (NKJP1M-SGJP) |
| File Size | ~974 KB |

Polish is written with spaces, so the model is trained and evaluated on the space-preserving corpus like
English (issue #464). What a space does not show is the ending of a verb: `zrobiłem` (I did) is `zrobił` and
`em`, while `oddziałem` (by a department) is one word. See [Polish](language-support/polish.md) for the added
sentences, for the source of the text and for how the settings were chosen.

## Training Procedure

The page of each language has the commands that make its two models, from the
download of the data on, to copy and run; the table links to them. Every model is
made by one command from a corpus:

```sh
# <language>.model
litsea train -l <language> --epochs <N> [--tag-free] [--prune <N>] <corpus> <language>.model

# <language>_pos.model
litsea train -l <language> --pos --epochs <N> --stage2-features <set> <corpus> <language>_pos.model
```

| Language | Segmentation model | POS model |
|----------|--------------------|-----------|
| [Japanese](language-support/japanese.md#build-the-models) | `--epochs 100 --prune 40000` | `--epochs 50 --stage2-features fast` |
| [Korean](language-support/korean.md#build-the-models) | `--epochs 30 --tag-free` | `--epochs 20 --stage2-features full` |
| [English](language-support/english.md#build-the-models) | `--epochs 100 --tag-free --prune 7500` | `--epochs 50 --stage2-features full` |
| [Chinese](language-support/chinese.md#build-the-models) | `--epochs 150 --prune 60000` | `--epochs 50 --stage2-features balanced` |
| [Thai](language-support/thai.md#build-the-models) | `--epochs 10 --prune 17500` | `--epochs 20 --stage2-features full` |
| [Classical Chinese](language-support/classical-chinese.md#build-the-models) | `--epochs 20 --tag-free --prune 20000` | `--epochs 7 --stage2-features balanced` |
| [Vietnamese](language-support/vietnamese.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 70 --stage2-features full` |
| [Cantonese](language-support/cantonese.md#build-the-models) | `--epochs 30 --tag-free` | `--epochs 100 --stage2-features full` |
| [Lao](language-support/lao.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 50 --stage2-features balanced` |
| [Classical Tibetan](language-support/classical-tibetan.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [French](language-support/french.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [Spanish](language-support/spanish.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Portuguese](language-support/portuguese.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [Russian](language-support/russian.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [German](language-support/german.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [Persian](language-support/persian.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [Indonesian](language-support/indonesian.md#build-the-models) | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| [Hebrew](language-support/hebrew.md#build-the-models) | `--epochs 40 --tag-free` | `--epochs 40 --stage2-features full` |
| [Turkish](language-support/turkish.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Romanian](language-support/romanian.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Dutch](language-support/dutch.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Czech](language-support/czech.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Italian](language-support/italian.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Hindi](language-support/hindi.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Arabic](language-support/arabic.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Afrikaans](language-support/afrikaans.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Marathi](language-support/marathi.md#build-the-models) | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| [Polish](language-support/polish.md#build-the-models) | `--epochs 20` | `--epochs 10 --stage2-features full` |

One corpus makes both models of a language: without `--pos`, `litsea train`
leaves the tags out. Only Lao has two corpora, whose sentences differ.

The commands on the pages made the bundled models, and make the same files
again, byte for byte (issue #504, on Linux). `make check-models` runs them for
all languages and compares the files with `models/`, as the CI does for a change
of the training or of the models; `make check-models LANGUAGES="thai lao"` takes
some of the languages. The random choices in the corpora
of twenty-one languages follow a seed, which is 0 if none is given. With another seed,
the scores change a little: with the seeds 0 to 7, the Word F1 of
`vietnamese.model` on its test split was 90.78% to 91.05%.

The epochs and the pruning are chosen per language, from sweeps on held-out
data: with `litsea train --dev` for the epochs, and with several sizes of
`litsea train --prune` for the pruning (see
[Pruning](training-guide/training-models.md#pruning)). As a general shape,
quality keeps improving well past a handful of epochs and eventually
plateaus (or mildly overfits, as Thai does past ~30 epochs) rather than
needing a single "correct" epoch count. A pruned model has the smallest size
tried whose score was within one standard error of the best.

The corpora, but for those of Lao, Classical Tibetan and Polish, come from UD
release r2.19, which `scripts/corpus/download_udtreebank.sh` clones by default.

The Korean, English, Vietnamese, French, Spanish, Portuguese, Russian, German,
Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Arabic, Afrikaans and Marathi corpora pass through [`litsea corpus
join`](litsea-cli/corpus.md#corpus-join) last, which joins some of the
sentences into one line, and all but the Korean, the Persian, the Hindi, the Arabic, the Afrikaans and the Marathi one through [`litsea corpus
augment`](litsea-cli/corpus.md#corpus-augment) before it, which rewrites some
of the sentences and adds others for titles such as `Prof.` (issue #501, see
[Preparing a
Corpus](training-guide/preparing-corpus.md#what-treebanks-do-not-show)), or, for
Hebrew, changes some of the numbers. The Polish corpus passes through `augment` alone, since its lines are
paragraphs of several sentences. The
epochs and the feature sets, but for those of Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Arabic, Afrikaans, Marathi and Polish, were chosen before the
sentences were joined and those for titles added, on corpora of one sentence
per line, and were not chosen again.

## Tag-Free (Pointwise) Models

16 of the boundary feature templates (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`) read
the model's own boundary decisions at the previous one to three positions.
They chain each decision to the previous ones, which forces `segment()`'s
scoring into a strictly sequential pass. A model trained **without** them
(`litsea train --tag-free`) is *pointwise* -- every position depends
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
The same holds for Classical Tibetan, Spanish, Portuguese, Russian, German,
Persian, Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Afrikaans and Marathi: `classical_tibetan.model`, `spanish.model`,
`portuguese.model`, `russian.model`, `german.model`, `persian.model`,
`indonesian.model`, `hebrew.model`, `turkish.model`, `romanian.model`, `dutch.model`, `czech.model`, `italian.model`, `hindi.model`, `afrikaans.model` and `marathi.model` ship tag-free, and their settings were chosen among tag-free
models only. `arabic.model` ships tag-free, too: on held-out news, the tag features gave 0.05 points more
Word F1 (standard error 0.03) and a model that is 5% larger (see
[Arabic](language-support/arabic.md#segmentation)).
For Polish they gained no Word F1 either, but `polish.model` keeps them: without them, it cut on one side of a
hyphen only in about 610 places of 1.7 million words of Wikipedia text (`Iwano-` `Frankiwsk`), and with them in at
most one. The model takes 15% more instructions (see
[Polish](language-support/polish.md#how-the-settings-were-chosen)).
Vietnamese is not in the table: its segmenter decides the two gaps around
a space together, which needs a pointwise model, so `vietnamese.model`
ships tag-free (see
[Vietnamese](language-support/vietnamese.md#deciding-a-space-once)).
For Japanese, Chinese and Thai they still buy 0.37-0.86pt of Word F1, so the
bundled models keep them -- quality stays the default. If your workload
prefers speed, retrain with the same procedure above plus `litsea train
--tag-free`; the throughput numbers were measured on this project's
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

Held-out rows are word / tagged-word F1 measured with `litsea
evaluate` on the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB test splits (see [Evaluating
Models](training-guide/evaluating-models.md)); the Cantonese ones come from
documents of UD Cantonese-HK held out of training, as for `cantonese.model`,
the Lao ones from the test split of HVULao_NLP, the French ones from the
test split of UD French-GSD, the Spanish ones from the test splits of UD
Spanish-GSD and Spanish-AnCora, the Portuguese ones from those of UD
Portuguese-Alienista and -Porttinari, the Russian ones from those of UD
Russian-GSD and -Taiga, the German ones from UD German-PUD and the test split
of UD German-GSD, the Persian ones from the test split of UD Persian-PerDT, the
Indonesian ones from UD Indonesian-PUD and the test splits of UD Indonesian-GSD
and -CSUI, the Hebrew ones from those of UD Hebrew-IAHLTwiki and -IAHLTknesset,
the Turkish ones from UD Turkish-PUD and the test split of UD Turkish-BOUN, the
Romanian ones from those of UD Romanian-RRT and -SiMoNERo, the Dutch ones from those of UD
Dutch-LassySmall and -Alpino, the Czech ones from UD Czech-PUD and the test split of UD Czech-CAC, the Italian
ones from UD Italian-PUD and the test splits of UD Italian-ParlaMint, -MarkIT and -TWITTIRO, the
Hindi ones from UD Hindi-PUD, the Arabic ones from UD Arabic-PUD, the Afrikaans ones from UD Afrikaans-AfriBooms, the
Marathi ones from UD Marathi-UFAL, the Polish ones from UD Polish-PUD and texts of NKJP1M-SGJP held out of training, and
the Classical Tibetan ones from texts held
out of training, as for `classical_tibetan.model`. Text has spaces: between words (Korean,
English), between syllables (Vietnamese), between phrases (Thai) or between words in Latin
letters (Japanese, Chinese). The models are trained and evaluated on **space-preserving**
corpora (issue #198), so the numbers below are those of real text. "Stage-2 feature set"
is the word-level template selection (`fast`, `balanced`, or `full`; see
[Training Models](training-guide/training-models.md#word-segmentation-and-pos-tagging)) chosen for the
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
(issue #465). `russian_pos.model` uses 20, which was compared with 10 only
(issue #467). `german_pos.model` uses 20, where 10 and 40 were level
(issue #439). `persian_pos.model` uses 20, which was above 10 and level with 40
on the dev split (issue #463). `indonesian_pos.model` uses 20, where 10 and 50 were
level (issue #444). `hebrew_pos.model` uses 40, which was level with 10 and 20 on the dev
splits (issue #442). `turkish_pos.model` uses 10, where 20 gained nothing on
the dev split of BOUN (issue #476). `romanian_pos.model` uses 10, which was level with 5
and 20 on the dev splits (issue #466). `dutch_pos.model` uses 10, where 20 gained 0.02 to 0.12
points of Tagged Word F1 on the dev splits (issue #432). `czech_pos.model` uses 10, where 5 and 20
were within 0.03 points on news (issue #430). `italian_pos.model` uses 10, where 5 and 20 were within
0.18 points on held-out sentences of the four treebanks (issue #446). `hindi_pos.model` uses 10, where
20 gave 0.12 points more on held-out news (issue #539), and so does `arabic_pos.model`, where 20 gave
0.02 points more on held-out news (issue #540), and `afrikaans_pos.model`, where 20 gave 0.07 points more
on held-out text of six kinds (issue #422), and `marathi_pos.model`, where 20 gave
the same within 0.01 points on both treebanks (issue #455), and `polish_pos.model`, where 20 gave 0.02 to 0.03
points more (issue #464).
When retraining, a one-shot low-epoch run
will understate the quality the architecture can reach (see the
[methodology
note](algorithm/two-stage-tagging.md#a-methodology-note-use-enough-training-epochs)).

### japanese_pos.model

| Property | Value |
|----------|-------|
| Language | Japanese |
| Training Corpus | UD Japanese-GSD (7,050 sentences and 100 added, space-preserving TSV protocol) |
| Epochs | 50 |
| Stage-2 Feature Set | `fast` |
| Word F1 (held-out) | 97.19% |
| Tagged Word F1 (held-out) | 93.16% |
| Throughput | 8.44M chars/s (the previous model: 9.84M in the same runs; issue #336) |
| File Size | ~8.1 MB |

### chinese_pos.model

| Property | Value |
|----------|-------|
| Language | Chinese (Simplified & Traditional) |
| Training Corpus | UD Chinese-GSD + UD Chinese-GSDSimp (3,997 sentences each), 200 sentences added as for `chinese.model` |
| Epochs | 50 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 90.97% (GSD, Traditional) / 90.95% (GSDSimp, Simplified) |
| Tagged Word F1 (held-out) | 82.29% / 82.18% |
| Throughput | 8.72M chars/s (the previous model: 8.99M in the same runs; issue #331) |
| File Size | ~12 MB |

### korean_pos.model

| Property | Value |
|----------|-------|
| Language | Korean |
| Training Corpus | UD Korean-GSD (4,400 sentences in 3,628 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.89% |
| Tagged Word F1 (held-out) | 94.07% |
| Throughput | 11.27M chars/s |
| File Size | ~4.1 MB |

Korean's throughput profile traces to its lexicon: held-out text is 34.5%
unknown words (surfaces never seen in training), and unknown words always
take the full stage-2 classifier fallback rather than the cheap
dominance-skip or candidate-masked paths, so a larger share of Korean's
words pay the full stage-2 cost than in Japanese or Chinese.

**Korean protocol note**: `korean_pos.model` is trained on the
space-preserving TSV corpus (issue #198), the same protocol `korean.model`
uses, so its Word F1 (99.89%) is directly comparable to `korean.model`'s
99.90% -- the two-stage stage-1 classifier now essentially matches the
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
| Training Corpus | UD English-EWT (12,544 sentences and 1,140 added, in 10,916 lines, space-preserving TSV protocol) |
| Epochs | 50 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 98.58% |
| Tagged Word F1 (held-out) | 90.78% |
| Throughput | 13.89M chars/s (the previous model: 16.07M in the same runs; issue #336) |
| File Size | ~3.4 MB |

**English protocol note**: `english_pos.model` is trained on the
space-preserving TSV corpus (issue #198), so its Word F1 (98.58%) is
directly comparable to `english.model`'s 98.52% -- the two-stage stage-1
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
what `segment` actually computes.

### thai_pos.model

| Property | Value |
|----------|-------|
| Language | Thai |
| Training Corpus | UD Thai-TUD (2,902 sentences and 100 added, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 89.12% |
| Tagged Word F1 (held-out) | 78.06% |
| Throughput | 12.12M chars/s (the model without `QW`: 13.46M in the same runs; issue #343) |
| File Size | ~4.4 MB |

`thai_pos.model` is trained on the same space-preserving corpus as
`thai.model` (issue #332), and its Word F1 (89.12%) is close to
`thai.model`'s 88.63%. About 88% of the
correctly segmented words also get the right tag, so segmentation, not
tagging, is what holds the tagged score down (see [Thai](language-support/thai.md#character-trigrams)).

### classical_chinese_pos.model

| Property | Value |
|----------|-------|
| Language | Classical Chinese (文言) |
| Training Corpus | UD Classical_Chinese-Kyoto (74,609 sentences, then the same text as 4,020 paragraphs, and 100 sentences added) |
| Epochs | 7 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 98.03% per sentence, 98.02% per paragraph (test); 95.07% on works held out of training |
| Tagged Word F1 (held-out) | 87.72% / 86.50% (test); 80.68% on works held out of training |
| Throughput | not measured; on the same text, 1.11 times the tagging instructions of `chinese_pos.model` and 0.48 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~5.9 MB |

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
| Training Corpus | UD Vietnamese-VTB train and dev (2,523 sentences and 140 added, in 2,000 lines, space-preserving TSV protocol), 25% of the sentences with their punctuation attached |
| Epochs | 70 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 91.01% (test); 87.43% on UD Vietnamese-TueCL |
| Tagged Word F1 (held-out) | 80.33% (test); 70.29% on TueCL |
| Throughput | not measured; on the same text, 1.07 times the tagging instructions of `english_pos.model` and 0.70 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~2.5 MB |

Stage 1 of the model has the tag-dependent templates, so it decides the
two gaps of a space one by one rather than together; it still segments the
VTB test split as well as `vietnamese.model` (91.01% and 91.05% Word F1).
A space at the start or the end of a sentence, or in a run of spaces, is
still a token of its own (see
[Vietnamese](language-support/vietnamese.md#deciding-a-space-once)).

### cantonese_pos.model

| Property | Value |
|----------|-------|
| Language | Cantonese (粵語) |
| Training Corpus | UD Cantonese-HK (1,004 sentences) five times, then the UD Chinese-GSD train split (3,997 sentences) and 200 sentences with words of other scripts |
| Epochs | 100 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 86.82% pooled over three documents held out of training in turn; 84.55% on a fourth |
| Tagged Word F1 (held-out) | 74.37% pooled; 73.38% on the fourth |
| Throughput | not measured; on the same text, 1.31 times the tagging instructions of `chinese_pos.model` and 1.15 times its load instructions (see [Two-Stage Tagging](algorithm/two-stage-tagging.md#measured-quality-and-throughput)) |
| File Size | ~15.7 MB |

The feature set and the epochs were chosen on the documents held out of
training, as for `cantonese.model`. `full` was 1.7 to 1.8 points of Tagged Word
F1 above `balanced` and `fast` at 70 epochs, and 100 epochs were 0.21 points
above 70; 150 gave the same as 100. The Cantonese data alone gives a model of
~1.3 MB at 70.81% Tagged Word F1 (`full`, 20 epochs).

### lao_pos.model

| Property | Value |
|----------|-------|
| Language | Lao (ພາສາລາວ) |
| Training Corpus | HVULao_NLP train (9,904 lines, space-preserving TSV protocol), its 28 tags mapped to UPOS, and 50 sentences with abbreviations |
| Epochs | 50 |
| Stage-2 Feature Set | `balanced` |
| Word F1 (held-out) | 85.99% |
| Tagged Word F1 (held-out) | 78.36% |
| Throughput | not measured |
| File Size | ~5.5 MB |

The feature set and the epochs were chosen on the dev split of
`lao.model` (issue #388): `balanced` at 50 epochs was 0.12 points of
Tagged Word F1 above `fast` (standard error 0.05) and `full` (standard
error 0.11) at 50 epochs. HVULao_NLP tags with 28 parts of speech of its
own; `scripts/corpus/corpus_hvulao.py --pos` maps them to UPOS following the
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
| Training Corpus | UD French-GSD, French-ParisStories and French-Rhapsodie train (17,125 sentences and 580 added, in 13,421 lines, space-preserving TSV protocol), half the sentences rewritten in typeset styles |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.78% (GSD) |
| Tagged Word F1 (held-out) | 94.85% (GSD); 95.05% (ParisStories), 94.87% (Rhapsodie) |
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
| Training Corpus | Tibetan in Digital Communication, four texts (32,302 lines and 100 sentences added, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 91.69% pooled over three groups of texts; 96.99%, 87.97% and 88.90% per group |
| Tagged Word F1 (held-out) | 87.00% pooled; 92.92%, 83.09% and 83.69% per group |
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
| Training Corpus | UD Spanish-AnCora and Spanish-GSD train (28,473 sentences and 900 added, in 22,176 lines, space-preserving TSV protocol), half the sentences rewritten in typeset styles |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.80% (GSD); 99.94% (AnCora) |
| Tagged Word F1 (held-out) | 93.29% (GSD); 96.17% (AnCora) |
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
| Training Corpus | the six train splits of `portuguese.model` (21,070 sentences and 1,620 added, in 17,984 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.80% (Alienista); 99.93% (Porttinari) |
| Tagged Word F1 (held-out) | 92.46% (Alienista); 94.92% (Porttinari) |
| Throughput | not measured |
| File Size | ~5.2 MB |

The feature set and the epochs were chosen on dev data (issue #465): `full`
was 0.6 to 1.4 points of Tagged Word F1 above `balanced` on each treebank,
and 20 epochs were 0.49 points above 10 on DANTEStocks (standard error 0.11)
and level on the others. Stage 1 uses `TW`. UD Portuguese-GSD is not in the
training data, since it tags frequent words such as `que` unlike the other
treebanks; the model scores 91.65% on its test split. See
[Portuguese](language-support/portuguese.md#which-treebanks).

### russian_pos.model

| Property | Value |
|----------|-------|
| Language | Russian (русский) |
| Training Corpus | the corpus of `russian.model` (122,772 sentences of UD Russian-GSD and Russian-Taiga, in 124,421 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.40% (GSD); 99.36% (Taiga) |
| Tagged Word F1 (held-out) | 94.26% (GSD); 94.25% (Taiga) |
| Throughput | not measured |
| File Size | ~18.6 MB |

It is the largest of the bundled models: the books of the training data give
its lexicon 174,718 entries. A model trained without them has a third of the
size and loses 2.5 points of Tagged Word F1 on held-out stories. The feature
set and the epochs were chosen on held-out data (issue #467): `full` was 0.63
points above `balanced` on GSD (standard error 0.13), and 20 epochs were 1.14
points above 10 on social media (0.40). GSD and Taiga tag some frequent words
differently, such as `который`, and the model mostly follows Taiga. See
[Russian](language-support/russian.md#where-the-treebanks-differ).

### german_pos.model

| Property | Value |
|----------|-------|
| Language | German (Deutsch) |
| Training Corpus | the corpus of `german.model` (UD German-GSD without the news, 14,596 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.84% (PUD, Wikipedia); 99.88% (GSD) |
| Tagged Word F1 (held-out) | 91.16% (PUD, Wikipedia); 93.25% (GSD) |
| Throughput | not measured |
| File Size | ~4.8 MB |

A contraction such as `im` or `zum` is one word with the tag of its preposition,
`ADP`. The feature set and the epochs were chosen on held-out data (issue #439):
`full` was 0.9 to 1.8 points above `balanced`. See
[German](language-support/german.md#pos-tagging).

### persian_pos.model

| Property | Value |
|----------|-------|
| Language | Persian (فارسی) |
| Training Corpus | the corpus of `persian.model` (UD Persian-PerDT, 19,667 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.73% |
| Tagged Word F1 (held-out) | 94.66% |
| Throughput | not measured |
| File Size | ~4.5 MB |

Stage 1 uses `TW` and `WD1`, as `persian.model` does. The feature set and the
epochs were chosen on the dev split (issue #463): `full` was 1.0 points of Tagged
Word F1 above `balanced` (standard error 0.10), and 20 epochs were 0.17 above 10
(0.05). A year is mostly tagged `NOUN`, as in the treebank. See
[Persian](language-support/persian.md#pos-tagging).

### indonesian_pos.model

| Property | Value |
|----------|-------|
| Language | Indonesian (Bahasa Indonesia) |
| Training Corpus | the corpus of `indonesian.model` (UD Indonesian-GSD, Indonesian-CSUI and the news of Indonesian-PUD, 5,821 lines, space-preserving TSV protocol) |
| Epochs | 20 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.60% (PUD, Wikipedia); 99.58% (GSD); 99.34% (CSUI) |
| Tagged Word F1 (held-out) | 92.47% (PUD, Wikipedia); 92.86% (GSD); 92.59% (CSUI) |
| Throughput | not measured |
| File Size | ~2.7 MB |

Stage 1 uses `TW` and `WD1`, as `indonesian.model` does. The feature set and the
epochs were chosen on held-out data (issue #444): `full` was 0.4 to 1.3 points of
Tagged Word F1 above `balanced`. See
[Indonesian](language-support/indonesian.md#pos-tagging).

### hebrew_pos.model

| Property | Value |
|----------|-------|
| Language | Hebrew (עברית) |
| Training Corpus | the corpus of `hebrew.model` (UD Hebrew-IAHLTwiki and Hebrew-IAHLTknesset, 5,052 lines, space-preserving TSV protocol) |
| Epochs | 40 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 96.56% (IAHLTwiki); 96.98% (IAHLTknesset) |
| Tagged Word F1 (held-out) | 89.74% (IAHLTwiki); 91.44% (IAHLTknesset) |
| Throughput | not measured |
| File Size | ~3.8 MB |

Stage 1 uses `TW`, `WD1`, `KW1` and `KW2`, as `hebrew.model` does. The known words are
those of the lexicon. The feature set and the epochs were chosen on the dev splits
(issue #442): `full` was 0.36 points of Tagged Word F1 above `balanced` on IAHLTwiki
(standard error 0.14) and level with it on IAHLTknesset. See
[Hebrew](language-support/hebrew.md#pos-tagging).

### turkish_pos.model

| Property | Value |
|----------|-------|
| Language | Turkish (Türkçe) |
| Training Corpus | the corpus of `turkish.model` (UD Turkish-BOUN, Turkish-Tourism, Turkish-FrameNet and the news of Turkish-PUD, 24,028 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.57% (PUD, Wikipedia); 99.33% (BOUN) |
| Tagged Word F1 (held-out) | 83.88% (PUD, Wikipedia); 90.26% (BOUN) |
| Throughput | not measured |
| File Size | ~4.5 MB |

Stage 1 uses `TW`, `KW1` and `KW2`, as `turkish.model` does. The known words are those of
the lexicon. The feature set and the epochs were chosen on held-out data (issue #476):
`full` was 0.74 points of Tagged Word F1 above `balanced` on the dev split of BOUN (standard
error 0.17). See [Turkish](language-support/turkish.md#pos-tagging).

### romanian_pos.model

| Property | Value |
|----------|-------|
| Language | Romanian (Română) |
| Training Corpus | the corpus of `romanian.model` (UD Romanian-RRT, without three of its sources, and Romanian-SiMoNERo, 29,838 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.71% (RRT); 99.90% (SiMoNERo) |
| Tagged Word F1 (held-out) | 94.30% (RRT); 95.69% (SiMoNERo) |
| Throughput | not measured |
| File Size | ~5.6 MB |

Stage 1 uses `TW`, as `romanian.model` does. The feature set and the epochs were chosen on
the dev splits (issue #466): `full` was 1.72 to 1.84 points of Tagged Word F1 above
`balanced` on RRT (standard error 0.14). On the dev split of RRT without diacritics, a model
trained without the copies scores 86.14%, and one trained with them 93.90%. See
[Romanian](language-support/romanian.md#pos-tagging).

### dutch_pos.model

| Property | Value |
|----------|-------|
| Language | Dutch (Nederlands) |
| Training Corpus | the corpus of `dutch.model` (UD Dutch-LassySmall and Dutch-Alpino without 60 sentences, 23,250 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.93% (LassySmall); 99.96% (Alpino) |
| Tagged Word F1 (held-out) | 94.05% (LassySmall); 93.22% (Alpino) |
| Throughput | not measured |
| File Size | ~4.8 MB |

Stage 1 uses `TW`, as `dutch.model` does. The feature set and the epochs were chosen on the dev
splits (issue #432): `full` was 0.76 to 0.80 points of Tagged Word F1 above `balanced` on
LassySmall (standard error 0.10). See [Dutch](language-support/dutch.md#pos-tagging).

### czech_pos.model

| Property | Value |
|----------|-------|
| Language | Czech (čeština) |
| Training Corpus | the corpus of `czech.model` (UD Czech-CAC and the news of UD Czech-PUD, 40,965 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.83% (PUD, Wikipedia); 100.00% (CAC) |
| Tagged Word F1 (held-out) | 95.11% (PUD, Wikipedia); 97.14% (CAC) |
| Throughput | not measured |
| File Size | ~9.1 MB |

The feature set and the epochs were chosen on held-out news of PUD and on the dev split of CAC (issue
\#430): `full` was 0.59 points of Tagged Word F1 above `balanced` on the news (standard error
0.07). On news without diacritics, a model trained without the copies scores 78.60%, and one
trained with them 94.21%. See [Czech](language-support/czech.md#pos-tagging).

### italian_pos.model

| Property | Value |
|----------|-------|
| Language | Italian (italiano) |
| Training Corpus | the corpus of `italian.model` (UD Italian-TWITTIRO, -MarkIT, -ParlaMint and the news of -PUD, 8,777 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.84% (PUD, Wikipedia); 99.95% (ParlaMint); 99.92% (MarkIT); 99.44% (TWITTIRO) |
| Tagged Word F1 (held-out) | 90.77% (PUD, Wikipedia); 93.96% (ParlaMint); 92.19% (MarkIT); 89.17% (TWITTIRO) |
| Throughput | not measured |
| File Size | ~2.5 MB |

Stage 1 uses `TW` and `WD1`, as `italian.model` does. The feature set and the epochs were chosen on
held-out sentences of the four treebanks (issue #446): `full` was 1.82 to 2.21 points of
Tagged Word F1 above `balanced`. The training data is small, 74,620 words before sentences are added,
and does not have 15% of the words of held-out news. See
[Italian](language-support/italian.md#errors-that-are-left).

### hindi_pos.model

| Property | Value |
|----------|-------|
| Language | Hindi (हिन्दी) |
| Training Corpus | the corpus of `hindi.model` (the news of UD Hindi-PUD five times, and tagged sentences of the Hindi Wikipedia, 11,060 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 100.00% (PUD, Wikipedia) |
| Tagged Word F1 (held-out) | 93.42% (PUD, Wikipedia) |
| Throughput | not measured |
| File Size | ~6.2 MB |

The feature set and the epochs were chosen on held-out news of PUD (issue #539): `full` was 1.41
points of Tagged Word F1 above `balanced`. The tags of the Wikipedia sentences come from a language
model that was trained on the news of PUD, and raised the Tagged Word F1 on held-out news from
89.69% to 94.05%. See [Hindi](language-support/hindi.md#tagged-text-of-the-wikipedia).

### arabic_pos.model

| Property | Value |
|----------|-------|
| Language | Arabic (العربية) |
| Training Corpus | the corpus of `arabic.model` (17,993 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.45% (PUD, Wikipedia) |
| Tagged Word F1 (held-out) | 93.09% (PUD, Wikipedia) |
| Throughput | not measured |
| File Size | ~7.5 MB |

Stage 1 uses `TW`, `WD1`, `KW1` and `KW2`, as `arabic.model` does. The feature set and the epochs were chosen
on held-out news of PUD (issue #540): `full` was 1.26 points of Tagged Word F1 above `balanced`. The
sentences of the Wikipedia and of Tatoeba are cut and tagged by a language model that was trained on the
news of PUD, and raised the Tagged Word F1 on held-out news from 85.53% to 92.67%. See
[Arabic](language-support/arabic.md#tagged-text).

### afrikaans_pos.model

| Property | Value |
|----------|-------|
| Language | Afrikaans |
| Training Corpus | the corpus of `afrikaans.model` (15,068 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.94% (AfriBooms) |
| Tagged Word F1 (held-out) | 96.46% (AfriBooms), 94.00% to 95.58% on five other kinds of text |
| Throughput | not measured |
| File Size | ~4.5 MB |

Stage 1 uses `TW`, as `afrikaans.model` does. The feature set and the epochs were chosen on held-out text of six
kinds (issue #422): `full` was 1.00 point of Tagged Word F1 above `balanced`. The sentences of the Wikipedia and
of Tatoeba are tagged by a language model, and raised the Tagged Word F1 on that text from 90.4% to 95.0%. See
[Afrikaans](language-support/afrikaans.md#tagged-text).

### marathi_pos.model

| Property | Value |
|----------|-------|
| Language | Marathi |
| Training Corpus | the corpus of `marathi.model` (37,847 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 100.00% (UFAL), 99.89% (CMUPAN) |
| Tagged Word F1 (held-out) | 87.77% (UFAL), 90.88% (CMUPAN) |
| Throughput | not measured |
| File Size | ~14.8 MB |

Stage 1 uses the base templates, as `marathi.model` does. The feature set and the epochs were chosen on the dev
splits of the two treebanks (issue #455): `full` was 0.82 points of Tagged Word F1 above `balanced` on UD
Marathi-CMUPAN. The sentences of the Wikipedia and of Tatoeba are tagged by a language model, and raised the
Tagged Word F1 there from 88.7% to 90.9%. See
[Marathi](language-support/marathi.md#tagged-text).

### polish_pos.model

| Property | Value |
|----------|-------|
| Language | Polish (polski) |
| Training Corpus | the corpus of `polish.model` (110,674 lines, space-preserving TSV protocol) |
| Epochs | 10 |
| Stage-2 Feature Set | `full` |
| Word F1 (held-out) | 99.86% (PUD, Wikipedia); 99.90% (NKJP1M-SGJP) |
| Tagged Word F1 (held-out) | 95.81% (PUD, Wikipedia); 96.73% (NKJP1M-SGJP) |
| Throughput | not measured |
| File Size | ~17.3 MB |

Stage 1 uses `TW` and `WD1`, as `polish.model` does. The feature set and the epochs were chosen on the news of UD
Polish-PUD and on held-out texts of NKJP1M-SGJP (issue #464): `full` was 0.60 and 0.76 points of Tagged Word F1
above `balanced`. The tags of the corpus are turned into those of UD by rules. On news without diacritics, a
model trained without the copies scores 82.50%, and one trained with them 95.82%. See
[Polish](language-support/polish.md#tags).

#### Usage

```sh
echo "これはテストです。" | litsea segment models/japanese_pos.model
```

Output:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
```

## Choosing a Model

- For **word segmentation**, use `<language>.model`, the model of the language of the text (see [Supported Languages](language-support/overview.md#supported-languages))
- For **POS tagging**, use `<language>_pos.model` (see [Two-Stage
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
- **step_istoriya_odnoy_poezdki.txt** -- Степь. История одной поездки (The Steppe, Anton Chekhov, 1888), ~321 KB, ru.wikisource (revision 5618373): the whole story, without the chapter numbers and the notes; one paragraph per line. It is in the spelling of today, and has a no-break space before a dash.
- **der_prozess.txt** -- Der Prozess (The Trial, Franz Kafka, 1925), ~463 KB, Project Gutenberg eBook #69327: the ten chapters, without their headings and the afterword of the editor, Max Brod, which is still under copyright in the EU; one paragraph per line. It is in the spelling of its time (`daß`, `mußte`).
- **masalek_al_mohsenin.txt** -- مسالک المحسنین (Masālek al-moḥsenin, Abd al-Rahim Talibov, 1323 AH, 1905-1906), ~552 KB, fa.wikisource: the text of the book, without what the editor of the edition of 1977 added (a preface, footnotes and words in square brackets), the dedication and the headings; one paragraph per line.

The `wagahaiwa_nekodearu.txt`, `mujeong.txt`, `rulin_waishi.txt`,
`pride_and_prejudice.txt`, `phraratchaphongsawadan.txt`, `shiji.txt`,
`viet_nam_phong_tuc.txt`, `zukwaa_kingtaam.txt`, `kotmai_aya.txt`,
`madame_bovary.txt`, `jatakanidana.txt`, `los_pazos_de_ulloa.txt`,
`dom_casmurro.txt`, `step_istoriya_odnoy_poezdki.txt`, `der_prozess.txt` and
`masalek_al_mohsenin.txt` corpora feed the `external_corpus` benchmark group (see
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
text in the public domain; the Masālek al-moḥsenin work page on fa.wikisource,
which dates the book to 1323 AH (1905-1906), is marked `{{مالکیت عمومی در ایران}}`,
public domain in Iran, and Talibov died in 1911).
