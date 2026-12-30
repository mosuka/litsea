# English

Litsea supports English word segmentation with a character type set tuned
for Latin-script orthography: case, whitespace, and the apostrophe as
distinct classes.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **U** | Uppercase Latin | `[A-ZＡ-Ｚ]` | A, Z, Ｔ |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **Q** | Apostrophe | `[\u{27}\u{2019}]` | `'`, `’` |
| **P** | Punctuation | ASCII punctuation (minus apostrophe) + General Punctuation dashes/quotes/ellipsis (minus U+2019) + CJK/full-width | `.`, `-`, `"`, `@`, `。` |
| **A** | Lowercase Latin | `[a-zａ-ｚ]` | a, z |
| **N** | Digits | `[0-9０-９]` | 0, 5, ５ |
| **O** | Other | Fallback | CJK ideographs, accented Latin outside ASCII |

### Uppercase as a Distinct Class

Sentence-initial capitals, proper nouns, and acronyms correlate strongly
with word boundaries in English, so uppercase Latin gets its own type ("U")
instead of collapsing into the same class as lowercase ("A"). This mirrors
how the other languages carve out a linguistically distinctive subset (e.g.
Korean's particle characters) from a broader shared class.

### Whitespace as a Distinct Class

The shared `punct_latin_digit()` helper used by every language does not
classify ASCII punctuation or the ASCII space (U+0020) — both fall through
to `"O"` for Japanese, Chinese, and Korean, since none of those languages'
corpora need horizontal whitespace to carry a boundary signal on its own.
English does: the type table adds "W" for space, tab, and no-break space
(only the plain space occurs in the training corpus; the other two share
its id so pasted input inherits the same behavior instead of falling back
to "O").

### Apostrophe as a Distinct Class

The apostrophe is the character-level signal that separates a contraction
or possessive from ordinary punctuation: `do` + `n't`, `Google` + `'s`. It
gets its own type ("Q") covering both the ASCII apostrophe (U+0027) and the
typographic right single quotation mark (U+2019), which is common in the
training corpus's source text. `Q` is deliberately excluded from `P` so the
character-level feature templates can key on it directly.

### Punctuation Is Uniform

Unlike Japanese, Chinese and Korean — where ASCII punctuation such as `@`
falls through to `"O"` and only CJK/full-width punctuation maps to `"P"` —
English classifies essentially all ASCII punctuation (minus the apostrophe)
as `"P"`, alongside the same General Punctuation range (dashes, curly
quotes, ellipsis) that covers non-ASCII editions of the training text. This
is a deliberate difference: `char_type('@')` returns `"O"` for
Japanese/Chinese/Korean but `"P"` for English. Thai, added later, does the
same (see [Thai](thai.md#whitespace-and-punctuation)).

**Hyphen** is classified as `"P"` rather than given its own type. UD
English-EWT tokenizes hyphenated compounds as separate tokens (e.g.
`search`-`engine`), so a hyphen behaves like ordinary separator punctuation
in the gold standard; the raw character is still visible to the
character-level (`UW*`/`BW*`) templates, so hyphen-specific behavior
remains learnable without an eighth type code, which would grow the
dense feature tables by a further \\((8/7)^3 \\approx 1.49\\times\\).

### No WC Features

English does **not** use WC (word + character-type) features, the same
choice as Korean and for a related reason: the dominant boundary signal
(whitespace) already resolves most positions, so the mixed char/type
templates add little on top of it. This was verified empirically, not just
by analogy — on a held-out dev split, the tag-free segmentation model
scored **98.68%** Word F1 with the 38 base templates versus **98.65%** with
the 38 plus `WC1`--`WC4`, i.e. adding WC features made the
model *worse*, not better. This comparison was made before the `TW`
character trigrams (issue #336), which English does use.

### Space-Preserving Training

English is written with spaces between words, and (outside contractions
and a few punctuation cases) those spaces mark most word boundaries. Like
[Korean](korean.md#space-preserving-training), the model is trained on a
**space-preserving TSV corpus**: tokens are tab-separated and each space is
kept as its own token, so the training text contains the space characters
of the original sentence and the model can use them as boundary context.
Generate the corpus with `litsea corpus convert`. At inference no special handling is
needed: `segment()` receives the spaced text as-is and emits each space as
its own token.

**Multiword tokens (contractions).** UD English-EWT represents a
contraction such as `don't` as a *range* line (e.g. ids `3-4`) covering two
word lines (`do`, `n't`) with no space between them. `litsea corpus
convert` treats a range line specially: it emits no token of its own, suppresses
space insertion *between* the range's member words, and applies the
range's own `SpaceAfter` annotation after the last member word. Concretely,
the sentence "I don't know." becomes the token sequence `I`, ` `, `do`,
`n't`, ` `, `know`, `.` -- matching `english.model`'s actual output (see
the example below). This invariant — concatenating a range's member word
forms reproduces the range's own surface form — holds for every multiword
token in UD English-EWT. A range whose words do not spell it, such as
French `du` (`de` + `le`), is kept whole instead (see
[French](french.md#contractions)).

Because each space is its own single-character token, the character-level
labeling marks two separate boundaries around it, exactly as for Korean:
see [Korean's explanation](korean.md#space-preserving-training) of why this
is a near-trivial rule for the model and does not affect held-out Word F1
(pure-whitespace tokens are excluded from scoring).

## Pre-trained Models

### english.model

- **Training corpus**: UD English-EWT (space-preserving TSV corpus), 840
  sentences added for titles (`Prof.`) and initials and 300 that end with a
  short name (issue #536), some sentences joined into one line (issue #501,
  see [Preparing a
  Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line))
- **Training options**: `--tag-free`, with the `TW`
  character trigrams (issue #336), 100 epochs of Averaged Perceptron
  training, collapsed to one weight per feature, pruned to the top 7,500
  features by `|weight|` and trained again with them (the epochs were chosen
  by a dev-split sweep over 10 to 150 epochs and 5,000 to 12,000 features or
  none, which gave 10,000 features; with the second training of issue #504,
  7,500 are the smallest size within one standard error of the best) — see [Build
  the Models](#build-the-models) for the full recipe
- **Word F1 (held-out)**: 98.52% (98.31% before `TW`, 98.59% before some
  sentences were joined, 98.55% before those with short names)
- **Word F1 (held-out, up to five sentences per line)**: 98.42% (94.54%
  before some sentences were joined, 98.50% before those with short names)
- **Boundary F1 (held-out)**: 99.25%
- **File size**: ~196 KB

The model is trained without the 16 tag-dependent feature templates
(`--tag-free`, issue #183). A dev-split comparison, before `TW`, confirmed
tag features buy almost nothing for English (tagged 38-template best:
98.71% Word F1 at epoch 30, vs. tag-free 38-template best: 98.68% at epoch
20 — a 0.03pt difference), so the bundled model ships tag-free and lets `segment()` skip
its sequential scoring pass entirely. See [Tag-Free (Pointwise)
Models](../pre-trained-models.md#tag-free-pointwise-models).

English does not use the `QW` character 4-grams (issue #343). They
raised the best dev Word F1 from 98.86% to 98.95%, more than one
standard error, but the model retrained with them (20 epochs, pruned to
20,000 features) scored 98.60% on the test split against 98.59% for this
model as it was then, for 14% more segmentation instructions and twice the file size.
See [Language Support
Overview](overview.md#why-only-thai-and-lao-have-qw-features).

An abbreviation that the training corpus rarely has before a capitalized
word can lose its period there, such as `Bros.` in `Warner Bros. Pictures`, and a
sentence that ends with a single capital letter (`It was plan B.`) can keep it.
[Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)
lists these limits; a user dictionary keeps an abbreviation whole.

Held-out metrics are computed on the original spaced text with space
tokens excluded from scoring.

### english_pos.model

- **Algorithm**: two-stage segmentation + POS tagging (a binary boundary
  classifier plus a word-level tagger with a candidate-tag lexicon)
- **Stage-2 feature set**: `full` (chosen by a dev-split sweep over
  fast/balanced/full; full gave the best tagged-word accuracy), 50 epochs
- **Word F1 (held-out)**: 98.57%
- **Tagged Word F1 (held-out)**: 90.78%
- **File size**: ~3.4 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#english_posmodel)

> **This model is trained on the same space-preserving corpus as
> `english.model`** (issue #198), so its Word F1 (98.57%) matches
> `english.model`'s 98.52% — the two-stage stage-1 classifier is as good
> at finding English word boundaries as the dedicated segmentation model.
>
> That was not always true, and the history is worth knowing if you are
> comparing against older numbers. The two-stage pipeline originally
> trained on an unspaced concatenation of the `word/POS` corpus, throwing
> away the spaces English text actually contains. That model scored 70.33%
> on the same unspaced protocol and 77.55% on real spaced input — it
> merged `a test` into a single token, for instance. Switching the
> training corpus gained **+20.8pt Word F1 and +20.7pt tagged-word F1**,
> and made tagging ~3.6x faster (2.05M → 7.32M chars/s, as measured then).
>
> The unspaced corpus caused two separate train/inference mismatches.
> Stage 1 never saw the spaces that mark nearly every English word
> boundary. Stage 2's context features (`L*`/`R*`/`cl*`/`cr*`) were hit
> too: at inference a word's neighbour is usually a space, but during
> unspaced training it was the next word's character. Both now match what
> `segment` computes.
>
> Spaces are re-emitted as their own tokens and tagged `X` — the corpus
> gives whitespace a single-candidate lexicon entry, so the packed model
> takes its fixed-tag path rather than guessing with the classifier (the
> pre-#198 model returned `PUNCT`/`PART`/`AUX` for different spaces in one
> sentence). The golden test in `litsea/tests/golden.rs` pins this.

## Build the Models

These steps make `english.model` and `english_pos.model` from the treebank, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/english`, which git ignores. The two trainings of step 4 use about 150
MB and 270 MB of memory.

### 1. Get Litsea

You need git, bash and [Rust](../getting-started/installation.md#prerequisites).
If you have done this for another language, skip it and go on in the directory
of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches UD English-EWT from UD release r2.19:

```sh
ewt=$(bash scripts/corpus/download_udtreebank.sh -l en -o data/english)
```

### 3. Make the Corpus

The corpus is the train split with the spaces of its text. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) adds sentences for titles and
initials, such as `Prof.`, and with short names at the end, and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
litsea corpus convert "$ewt" data/english/converted.tsv
litsea corpus augment -l english data/english/converted.tsv data/english/augmented.tsv
litsea corpus join data/english/augmented.tsv data/english/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l english --epochs 100 --tag-free --prune 7500 data/english/corpus.tsv data/english/english.model
litsea train -l english --pos --epochs 50 --stage2-features full data/english/corpus.tsv data/english/english_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "I don't know." | litsea segment data/english/english.model
echo "I don't know." | litsea segment data/english/english_pos.model
```

## Example

```sh
echo "I don't know." | litsea segment ./models/english.model
# I   do n't   know .

echo "I don't know." | litsea segment ./models/english_pos.model
# I/PRON  /X do/AUX n't/PART  /X know/VERB ./PUNCT
```
