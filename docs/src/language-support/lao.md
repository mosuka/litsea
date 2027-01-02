# Lao

Litsea supports Lao (ພາສາລາວ) word segmentation and POS tagging, trained
on HVULao_NLP (issue #388). The language is `Language::Lao`, named `lao`
or, by its ISO 639-1 code, `lo`.

Lao is written like Thai: without spaces between most words, with spaces
between phrases and sentences. HVULao_NLP holds 10,000 training sentences
(193,714 words) and 1,000 test sentences (15,726 words) of Lao
government, news and institutional websites, segmented into words and
tagged with 28 parts of speech of its own. In the training corpus built
from it (see [Training Corpus](#training-corpus)), 15.84% of the word
boundaries carry a space.

## Character Types

Lao uses the nine codes of [Thai](thai.md#character-types), with each Lao
letter in the class of its Thai counterpart:

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **C** | Consonants | U+0E81--U+0EAE (the assigned code points), U+0EDC--U+0EDF | ກ, ຂ, ນ, ຮ, ໜ, ໝ |
| **L** | Leading vowels | U+0EC0--U+0EC4 | ເ, ແ, ໂ, ໃ, ໄ |
| **F** | Following vowels | U+0EB0, U+0EB2, U+0EB3, U+0EBD | ະ, າ, ຳ, ຽ |
| **M** | Combining marks | U+0EB1, U+0EB4--U+0EBC, U+0EC8--U+0ECE | above and below vowels, the Pali virama, semivowel sign lo, tone marks, cancellation mark, niggahita, yamakkan |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **P** | Punctuation | U+0EAF, U+0EC6, ASCII punctuation, General Punctuation U+2010--U+2027, CJK/full-width | ຯ, ໆ, `.`, `"`, `“` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | Lao digits U+0ED0--U+0ED9, `[0-9０-９]` | ໕, 5, ５ |
| **O** | Other | Fallback | Symbols, unassigned code points of the Lao block |

The Lao classes and Thai's, with which every Lao letter was `O` then, were level for the full
model on the dev split (see [How the Settings Were Chosen](#how-the-settings-were-chosen)):
-0.10 points of Word F1 (standard error 0.15). Pruned to 50,000 features,
the Lao classes were 0.47 points higher (standard error 0.18), so they
are kept. A tenth class for the four tone marks (U+0EC8--U+0ECB) was
within one standard error (+0.07, standard error 0.11) and is not used.

### Two Spellings

Some Lao letters have two spellings, and HVULao_NLP uses both: the vowel
am as U+0EB3 (ຳ) or as U+0ECD U+0EB2 (ໍ + າ), and ໜ and ໝ as U+0EDC and
U+0EDD or as ຫ followed by ນ or ມ. In the training sentences the first
spelling of each is 91% to 96% of the occurrences. Unicode normalization
does not join them (NFC leaves both as they are), so the models see the
two spellings as different text. Rewriting U+0ECD U+0EB2 (with or
without a tone mark between them) as U+0EB3 in the training and dev data
was within one standard error (+0.04 points,
standard error 0.09), so the input is not rewritten: each spelling is
segmented as written.

## Feature Templates

The models use Thai's templates: the base templates, `TW` and `QW`,
without `WC` (see
[Feature Extraction](../algorithm/feature-extraction.md#language-specific-features)).
On the dev split, tag-free, each at its best epoch count (the differences
are taken before rounding):

| Templates | Dev Word F1 | Against the row above |
|-----------|------------:|----------------------:|
| Base templates only | 77.22% | |
| With `TW` | 85.69% | +8.47 (SE 0.32) |
| With `TW` and `QW` | 86.55% | +0.85 (SE 0.16) |
| With `WC`, `TW` and `QW` | 86.64% | +0.09 (SE 0.10) |

As for Vietnamese, the segmenter decides the two gaps around a space
together (`joint_spaces`): a space between two words is a token of its
own and a space inside a word is part of it in the training corpus, so
both gaps of a space carry the same label. Deciding them together raised
the dev Word F1 from 86.55% to 86.71% (+0.16, standard error 0.03).

With `TW`, `QW` and the joint decision, by epoch count:

| Epochs | 3 | 5 | 10 | 20 | 30 | 50 | 100 |
|--------|--:|--:|---:|---:|---:|---:|----:|
| Tag-free | 85.98% | 86.28% | **86.71%** | 86.70% | 86.46% | 86.34% | 86.21% |
| Tagged | 86.40% | 86.46% | 86.60% | 86.80% | 86.77% | | |

The best tagged model was within one standard error of the best tag-free
one (+0.10 before rounding, standard error 0.14), so `lao.model` is tag-free, like
`vietnamese.model`, and the segmenter skips the sequential pass. Pruned
to 50,000 features, the tag-free model at 10 epochs scored 86.60% (-0.11,
standard error 0.08) at 1.7 MB, against 2.9 MB for the unpruned dev
model; `lao.model` is not pruned.

## Training Corpus

HVULao_NLP gives each split three files: the raw sentences, the same
sentences segmented into words, and the words with their tags (JSON). The
segmented file has the word boundaries but not the spaces of the text, and
its text is not the raw text with the spaces moved: the annotators
corrected some spellings, and in the training split some raw lines are
missing, repeated or out of step with the segmented ones.
`scripts/corpus/corpus_hvulao.py` pairs each segmented line with the raw line
that has the same text, or else with the most similar raw line within 8
lines (similarity at least 0.8), and copies the raw spaces onto the
segmented text wherever the characters on both sides match. 27 of the
10,000 training lines have no such raw line and are left out; every test
line is paired.

The result is a space-preserving TSV corpus, as for
[Thai](thai.md#space-preserving-training):

| Training corpus | Dev Word F1 |
|-----------------|------------:|
| Space-preserving TSV | **86.55%** |
| Space-separated words | 82.54% (-4.01, SE 0.25) |

The raw text also has spaces inside words of the segmented text (1,301 in
the training split). They are kept inside the word token, as spaces
inside Vietnamese words are; dropping them from the training data lowered
the dev Word F1 by 0.27 points (standard error 0.11). An underscore in a
segmented word, which joins words written with a space, becomes a space
too. Names in Latin letters are the exception.

### Names and Abbreviations in Latin Letters

The words of a name in Latin letters are tokens of their own, with the
spaces between them (issue #598):

```sh
echo "ຂ້ອຍມັກ Michael J. Fox" | litsea segment --format tsv ./models/lao.model | tr '\t' '|'
# ຂ້ອຍ|ມັກ| |Michael| |J.| |Fox
```

HVULao_NLP writes such names in three ways:

| Two words in Latin letters | Training split | Test split |
|----------------------------|---------------:|-----------:|
| In one word, with the space inside (`Hosain Rahman`) | 620 | 11 |
| In two words, with a space between them | 97 | 82 |
| In two words that touch, as the raw text has lost the space (`CarolineLufkin`) | 230 | 0 |

`scripts/corpus/corpus_hvulao.py` gives all of them the second form. The
parts of a word get its tag, and a number in a name (`SEA Games 31`) gets
`NUM`. To put the lost spaces back matters as well: from words that touch,
a model learns to cut inside a run of letters, and `JavaScript` was `Java`
and `Script`. The script therefore also puts one between a word in Latin
letters and a number that touch (`APEC|2017`, `200|km`; 82 in the training
split and none in the test split), so that `MP3` and `H5N1` stay whole.

An abbreviation with a period after each letter (`U.S.`) is one word with
its last period. The training split has only 15 words that end in a Latin
letter and a period, and a model that had learned the names often cut that
period off. `litsea corpus augment -l lao` therefore adds 50 sentences: copies
of ones with an abbreviation in capital letters between two spaces (`UN`),
with two or three random letters and their periods in its place (`Q.F.`).

These are the means of segmentation models over nine orders of the training
lines, for 12 names such as `Michael Jackson`, 182 words such as `JavaScript`,
six words with digits such as `MP3`, and eight abbreviations such as `U.S.`. They
stand in the place of a noun in sentences of the dev split, the abbreviations
between spaces:

| Training corpus | Names cut at the space | Whole words | Whole words with digits | Whole abbreviations | Dev Word F1, lines that do not change |
|-----------------|-----:|-----:|-----:|-----:|-----:|
| Names as HVULao_NLP has them | 0% | 98.4% | 60.9% | 92.7% | 86.49% |
| Names cut | 100% | 96.0% | 63.2% | 97.5% | 86.50% |
| Names cut, and the lost spaces put back | 100% | 100% | 92.2% | 84.2% | 86.65% |
| The same, and the 50 sentences | **100%** | **100%** | 91.4% | **99.9%** | 86.62% |

With POS models, the last row is 100%, 100%, 96.9%, 99.9% and 86.57%, and the
first 0%, 96.7%, 69.3%, 86.9% and 86.53%. Some limits remain:

- At the end of a sentence, the period of `U.S.` is the full stop as well, and the
  models cut it off in half of the places or more.
- The models cut the period of most titles and other short words (`Dr.`, `Inc.`).
- A unit that touches its number can be a part of the word: `200km` is one word
  for `lao.model` and two for `lao_pos.model`.

A space between words in Lao letters is left to the model, since many words
have one inside: there are 1,524 such spaces in the training split, as in
`ສຳ ລັບ` ("for"). A name in both scripts (`ຈອດ W. ບຸຊ`) is also left as
HVULao_NLP has it.

## How the Settings Were Chosen

The settings were chosen on a dev split carved out of the training
sentences: the last 100 lines of every 1,000, without the 34 whose text
is also in the rest (965 lines), the models being trained on the other
8,974 lines. Each comparison comes with the standard error of the paired
difference, from a bootstrap over the dev sentences (1,000 resamples). An
addition (a character class, a template group, a corpus change) was kept
only if it raised the dev Word F1 by more than one standard error; within
one, the smaller model was kept. The test split was used for no choice,
only to score the bundled models.

The values on this page are from before names in Latin letters were cut at
their spaces (issue #598), but for those in
[Names and Abbreviations in Latin
Letters](#names-and-abbreviations-in-latin-letters). With the names cut, 5, 20
and 30 epochs were no better than 10 for `lao.model`, and 20, 30 and 100
were within 0.13 points of 50 for `lao_pos.model`, so the settings are the
same.

## POS Tags

Litsea's POS models tag with Universal POS (UPOS), so
`scripts/corpus/corpus_hvulao.py --pos` maps the 28 tags of HVULao_NLP to UPOS. Where a tag does not map
one to one, the mapping follows the UPOS that UD Thai-TUD gives the Thai
cognates of the Lao words: the relative ທີ່ (Thai ที่) is `PRON`, the
negation ບໍ່ (ไม่) `ADV`, ກໍ່ (ก็) `ADV`, the nominalizers ການ and ຄວາມ
(การ, ความ) `NOUN`, and the demonstratives ນີ້ and ນັ້ນ (นี้, นั้น) `DET`.

| HVULao_NLP tag | UPOS |
|----------------|------|
| N, FIX, CLF, TTL | `NOUN` (but the CLF words ພວກເຮົາ, ພວກເຂົາ, ພວກມັນ: `PRON`) |
| V, PVA | `VERB` |
| ADJ, DAQ | `ADJ` |
| ADV, NEG, IAC, DBQ, IAQ, IBQ | `ADV` |
| PRE | `ADP` |
| COJ | `SCONJ` (but ແລະ, ແຕ່, ຫຼື, ຫລື: `CCONJ`) |
| REL, PRS | `PRON` |
| NTR | `PRON` (but ບໍ: `PART`; ແນວໃດ, ເປັນຫຍັງ: `ADV`) |
| PRA | `AUX` |
| DMN, DAN | `DET` |
| NUM, CNM, ONM | `NUM` |
| PRN | `PROPN` |
| PUNCT | `PUNCT` |
| NEL | `PART` |

8,919 of the 8,974 training lines and 951 of the 965 dev lines are paired
with a tagged sentence that has the same words; the others are left out of
the POS corpus. Dev Tagged Word F1 by stage-2 feature set and epoch count,
with stage 1 trained with `TW`, `QW` and the Lao classes:

| Stage-2 features | 10 | 20 | 30 | 50 | 100 |
|------------------|---:|---:|---:|---:|----:|
| `fast` | 78.25% | 78.23% | 78.29% | 78.30% | 78.24% |
| `balanced` | 78.30% | 78.37% | 78.38% | **78.42%** | 78.38% |
| `full` | 78.14% | 78.21% | 78.29% | 78.30% | 78.13% |

`balanced` at 50 epochs was 0.12 points above `fast` at 50 epochs
(standard error 0.05) and above `full` at 50 epochs (standard error 0.11).

## Pre-trained Models

Both models are trained on the whole training split of HVULao_NLP (commit
ec8be4f1) and scored on its test split with `litsea
evaluate`, space tokens excluded from scoring. The gold files are not in the
repository (see [License of the Training Data](#license-of-the-training-data));
[Rebuilding the Gold Files](#rebuilding-the-gold-files) makes them.

### lao.model

- **Training corpus**: HVULao_NLP train (9,973 lines, space-preserving TSV
  corpus) and 50 sentences with
  [abbreviations](#names-and-abbreviations-in-latin-letters)
- **Training options**: `--tag-free`, the base templates,
  `TW` and `QW`, the joint decision of a space, 10 epochs of Averaged
  Perceptron training, collapsed to one weight per feature, not pruned
  (85,896 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 85.94% (precision 85.81%, recall 86.06%)
- **Boundary F1 (held-out)**: 94.70%
- **File size**: ~2.9 MB

### lao_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `balanced`, 50 epochs
- **Word F1 (held-out)**: 85.99%
- **Tagged Word F1 (held-out)**: 78.36%, on the 980 test sentences paired
  with a tagged sentence
- **File size**: ~5.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#lao_posmodel)

The test split is not segmented exactly like the training split. Counting,
for every string written as one word in some places and as two adjacent
words in others, the occurrences of the less frequent form, 3.43% of the
test words are such minority forms (1.99% in the UD Thai-TUD test split).
Some strings even change sides: `ພວກເຮົາ` ("we") is one word 1,006 times
and two words 228 times in the training split, but one word 56 times and
two words 82 times in the test split. The paper on the dataset reports an
inter-annotator segmentation F1 of 0.80 on 500 sentences annotated twice.

### Rebuilding the Gold Files

```sh
hvu=$(bash scripts/corpus/download_hvulao.sh -o /tmp)
scripts/corpus/corpus_hvulao.py --split test "$hvu" lao_hvulao_test.tsv
scripts/corpus/corpus_hvulao.py --pos --split test "$hvu" lao_hvulao_test_pos.tsv
litsea evaluate ./models/lao.model lao_hvulao_test.tsv
litsea evaluate ./models/lao_pos.model lao_hvulao_test_pos.tsv
```

## Build the Models

These steps make `lao.model` and `lao_pos.model` from the data, the same files
as the bundled ones. Paste the commands into one shell, from the top: later ones
use the variables that earlier ones set. All the files they make go to
`data/lao`, which git ignores. The two trainings of step 4 use about 210 MB and
290 MB of memory.

### 1. Get Litsea

You need git, bash, Python 3 and
[Rust](../getting-started/installation.md#prerequisites). If you have done this
for another language, skip it and go on in the directory of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches HVULao_NLP at commit ec8be4f1:

```sh
hvu=$(bash scripts/corpus/download_hvulao.sh -o data/lao)
```

### 3. Make the Corpus

There are two corpora of the training split, both with the spaces of the raw
sentences (see [Training Corpus](#training-corpus)). The second, for the POS
model, has the tags mapped to UPOS (see [POS Tags](#pos-tags)) and leaves out
the lines that have no tags in the data. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) adds 50 sentences with
[abbreviations](#names-and-abbreviations-in-latin-letters) to each:

```sh
scripts/corpus/corpus_hvulao.py "$hvu" data/lao/converted.tsv
scripts/corpus/corpus_hvulao.py --pos "$hvu" data/lao/converted_pos.tsv
litsea corpus augment -l lao data/lao/converted.tsv data/lao/corpus.tsv
litsea corpus augment -l lao data/lao/converted_pos.tsv data/lao/corpus_pos.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l lao --epochs 10 --tag-free data/lao/corpus.tsv data/lao/lao.model
litsea train -l lao --pos --epochs 50 --stage2-features balanced data/lao/corpus_pos.tsv data/lao/lao_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "ພວກເຮົາໄປໂຮງຮຽນ ແລະ ຫ້ອງສະໝຸດ" | litsea segment data/lao/lao.model
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment data/lao/lao_pos.model
```

## License of the Training Data

HVULao_NLP is published on Mendeley Data (doi:10.17632/5zwym7kwn8.2,
version 2) under CC BY 4.0; the bundled models are trained on it. Its
sentences were collected from seven Lao websites, and neither the dataset
nor its paper says what rights the websites gave, so the sentences are
not redistributed in `resources/eval/`: the scripts above rebuild them
from the dataset (see [License](../license.md)).

## Example

```sh
echo "ພວກເຮົາໄປໂຮງຮຽນ ແລະ ຫ້ອງສະໝຸດ" | litsea segment ./models/lao.model
# ພວກເຮົາ ໄປ ໂຮງຮຽນ   ແລະ   ຫ້ອງສະໝຸດ

echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment ./models/lao_pos.model
# ມື້ນີ້/NOUN ອາກາດ/NOUN ດີ/ADJ ຫຼາຍ/ADJ  /X ຂ້ອຍ/PRON ຈະ/AUX ໄປ/VERB ຫຼິ້ນ/VERB
```
