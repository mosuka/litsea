# Spanish

Litsea supports Spanish (español) word segmentation and POS tagging,
trained on two treebanks of Universal Dependencies r2.19 (issue #474).
The language is `Language::Spanish`, named `spanish` or, by its ISO 639-1
code, `es`.

Spanish is written with spaces between words, so most boundaries are
given. The model decides the others: before a pronoun written together
with its verb (`comprarlo` is `comprar` and `lo`), and around punctuation,
such as the inverted marks `¿` and `¡`, the guillemets and the dash of a
dialogue.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD Spanish-AnCora | News, some literature | 14,287 | 453,040 |
| UD Spanish-GSD | Blogs, news, reviews, Wikipedia | 14,186 | 382,556 |

UD Spanish-PUD (news, Wikipedia) and UD Spanish-COSER (rural speech) have
only a test split, which is used for scoring.

## Contractions and Attached Pronouns

UD splits two kinds of written word into the words they stand for: the
contractions `del` (`de` + `el`) and `al` (`a` + `el`), and a verb with
the pronouns attached to it (`hacerse` = `hacer` + `se`, `decírselo` =
`decir` + `se` + `lo`). `litsea corpus convert` treats them as
follows:

- A **contraction** is kept whole, with the tag of its first word:
  `del/ADP`. Its words do not spell it, so it cannot be cut into them, as
  for French `du` (see [French](french.md#contractions)).
- An **attached pronoun** is a word of its own: `hacer/VERB se/PRON`. So is one that is
  written with a capital out of respect (`decir` `Le`), but the models leave most of
  these on the verb (see [Capitals Inside a Word](overview.md#capitals-inside-a-word)).
- The same holds where the verb has an accent that it lacks alone. UD's
  words for `situándose` are `situando` and `se`, which spell
  `situandose`. The token is cut before the pronoun and the verb keeps
  its accent: `situándo/VERB se/PRON`. Without this rule a verb would be
  cut from its pronouns or not according to its accent.

The rule for accents is the same for every language: if the words after
the first one end the token, and the rest differs from the first word
only by acute accents (`á` `é` `í` `ó` `ú`), the token is cut there. No
other bundled treebank has such a token, so their corpora are unchanged.

| Multiword tokens of the train split | AnCora | GSD |
|-------------------------------------|-------:|----:|
| Kept whole | 8,603 | 6,331 |
| of which `ADP` + `DET` | 8,602 | 6,326 |
| Cut, spelled by their words | 1,375 | 938 |
| Cut, but for an accent | 152 | 215 |

The six others that are kept whole are verbs whose spelling changes in
another way (`Sentaos` = `Sentad` + `os`) or is misspelled.

A pronoun after an imperative is rare in the training text, and the
models often leave it attached: `Dámelo` (`da` + `me` + `lo`) stays one
word. Over all verbs, a two-stage model with the settings of the bundled
one cuts 172 of the 175 attached pronouns of the AnCora dev split and 100
of the 106 of the GSD dev split.

## Typography

AnCora writes every quotation mark as U+0022 and has no `«`, `»`, `“`,
`”`, `—` or `…`. It writes `40%` and `19.100`, while other text also
writes `40 %` and `19 100`, often with a no-break space.
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) rewrites half
of the training sentences (each with a chance of 0.5) in one of three styles,
chosen with equal chance:

| Style | Quotation marks | Before `%` and in numbers |
|-------|-----------------|---------------------------|
| `curly` | `“` `”` | U+0020 |
| `angle` | `«` `»` | U+00A0 |
| `thin` | `«` `»` | U+202F |

All three write U+2019 for the apostrophe, `…` for `...` and `—` for a
hyphen next to a space. A number is regrouped only if it has five digits
or more.

A number with plain spaces between its groups can still be cut after a
first group of one digit: `spanish.model` cuts `1 013 000` after the `1`,
while it keeps `1 500 000` whole. With no-break spaces it keeps both.

A mark written against another with no space, such as the `,¿` of
`Pero,¿vienes?`, can stay in one word: the training text rarely has such
sequences.

An abbreviation that the training text does not have can lose its period
before a space: `a. C.`, `d. C.` and `EE. UU.` are cut after the `a`, the
`d` and the `EE`, and `Srta.` before its period, while `Sr.`, `Sra.`,
`Av.`, `Vol. 2` and `EE.UU.` stay whole. `n.º` is cut after the `n`. On the test split of UD Spanish-PUD, which writes
`a. C.` with a space, `spanish.model` keeps 5 of the 22 abbreviations before
a space. A [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words)
with `a.`, `d.`, `EE.` and `Srta.` keeps them; add `EE.UU.` too, or the `EE.`
cuts it. This is the price of cutting the period that ends a sentence inside
a line (see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)).

## Character Types

Spanish shares the character types of French: English's seven codes, with
the accented Latin letters (`ñ`, `á`, `ü`) as letters, the guillemets as
punctuation and U+202F as a space (see
[French](french.md#character-types)). The inverted marks `¿` and `¡` are
in `O`; as punctuation they changed the dev Word F1 by less than 0.02
points either way.

## How the Settings Were Chosen

The settings were chosen on the dev splits of the two treebanks, as
written and rewritten in each style. A difference is given with the
standard error of the paired difference over the sentences (SE). The test
splits were used only to score the bundled models.

The tables of this section are from before some of the training sentences
were joined into one line (issue #501), and before two fixes to
the rewriting: numbers such as `1.500.000`, and closing quotation
marks whose opening one is in an earlier sentence. The bundled models were
trained again after the fixes, with the same settings; with the fixes, the
dev Word F1 changed by 0.02 points or less and the dev Tagged Word F1 by 0.04 or less.

Segmentation, both treebanks with half the sentences rewritten, 10 epochs
(Word F1; "`¿` in `P`" counts `¿` and `¡` as punctuation):

| Character types | Templates | AnCora dev | AnCora dev, `angle` | GSD dev | Size |
|-----------------|-----------|-----------:|--------------------:|--------:|-----:|
| French's, `¿` in `P` | Base only | 99.927% | 99.924% | 99.837% | 75 KB |
| French's, `¿` in `P` | With `WC` | 99.922% | 99.915% | 99.828% | 91 KB |
| French's, `¿` in `P` | With `TW` | 99.949% | 99.951% | 99.851% | 188 KB |
| French's, `¿` in `P` | With `TW` and `QW` | 99.947% | 99.947% | 99.845% | 302 KB |
| **French's** | **With `TW`** | 99.951% | 99.950% | 99.856% | 196 KB |
| English's | With `TW` | 99.957% | 99.957% | 99.856% | 214 KB |

`TW` was 0.02 points above the base templates on AnCora dev (SE 0.01) and
0.01 on GSD dev (SE 0.01). Deciding the two gaps around a space together
(`joint_spaces`) gave the same scores, so it is off. AnCora dev stays
between 99.94% and 99.96% from 5 to 100 epochs.

With half the sentences rewritten, English's types do as well as
French's. They depend on that rewriting, though: trained on AnCora as
written, French's types were 2.01 points above English's on AnCora dev in
the `angle` style (SE 0.11). French's were kept, since real text has
marks and spaces that the three styles do not cover.

Rewriting half the sentences raised the Word F1 on AnCora dev in `angle`
by 0.13 points (SE 0.02) for segmentation and the Tagged Word F1 by 0.23
(SE 0.03), and changed the splits as written by 0.02 or less.

POS, both treebanks with half the sentences rewritten (Tagged Word F1; the
rows marked \* count `¿` and `¡` as punctuation, which changed the score by
0.01, SE 0.02):

| Stage-2 features | Templates | Epochs | AnCora dev | GSD dev | Size |
|------------------|-----------|-------:|-----------:|--------:|-----:|
| **`full`** | **`TW`** | **10** | 96.26% | 94.16% | 6.03 MB |
| `full` | `TW` | 20 | 96.28% | 94.13% | 6.45 MB |
| `full` | `TW` | 50 | 96.26% | 94.09% | 6.86 MB |
| `full` \* | Base only | 20 | 96.25% | 94.14% | 6.32 MB |
| `balanced` \* | `TW` | 20 | 94.81% | 93.29% | 6.26 MB |
| `fast` \* | `TW` | 20 | 94.71% | 93.28% | 6.23 MB |

`full` was 1.46 points above `balanced` on AnCora dev (SE 0.08) and 0.86
on GSD dev (SE 0.08). 20 epochs were level with 10 (+0.01, SE 0.02, and
-0.03, SE 0.03), so the smaller model was kept.

### Two Treebanks

The two treebanks tag some words differently: a participle used like an
adjective (`situada`) is `ADJ` in AnCora and `VERB` in GSD, and a year
(`2010`) is now `NOUN`, now `NUM`. A model trained on one of them does
well on that one only (Tagged Word F1, `full`, `TW`, 10 epochs):

| Training data | AnCora dev | GSD dev | Size |
|---------------|-----------:|--------:|-----:|
| AnCora | 96.52% | 91.91% | 3.4 MB |
| GSD | 94.14% | 94.59% | 4.5 MB |
| **Both** | 96.28% | 94.13% | 6.0 MB |

Training on both costs 0.24 points on AnCora dev (SE 0.05) and 0.46 on GSD
dev (SE 0.09) against the model of that treebank alone, and gains 2.14
(SE 0.08) and 2.22 (SE 0.11) against the model of the other one. The
price is that the tags of participles and years vary with the context.

## Pre-trained Models

Both models are trained on the train splits of the two treebanks, half of
each rewritten as above (28,473 sentences), with 300 sentences
added for titles (`Sra.`) and 600 that end with a [short
name](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence), and some
sentences joined into one line (22,176 lines; issue #501, see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)),
and scored on the test splits with `litsea evaluate`, space
tokens excluded from scoring. "Rule" splits at spaces and around each punctuation or symbol character,
without a model. The rows with a style are the same test split rewritten
in it. PUD and COSER are treebanks the models are not trained on.

| Test split | Sentences | Rule | `spanish.model` Word F1 | `spanish_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|------------------------:|----------------------------:|---------------:|
| GSD | 427 | 98.22% | 99.81% | 99.80% | 93.29% |
| GSD, `curly` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| GSD, `angle` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| GSD, `thin` | 427 | 98.32% | 99.81% | 99.80% | 93.29% |
| AnCora | 1,721 | 98.16% | 99.94% | 99.94% | 96.17% |
| AnCora, `curly` | 1,721 | 98.26% | 99.93% | 99.94% | 96.16% |
| AnCora, `angle` | 1,721 | 98.26% | 99.94% | 99.94% | 96.16% |
| AnCora, `thin` | 1,721 | 98.26% | 99.94% | 99.94% | 96.16% |
| PUD | 1,000 | 99.02% | 99.67% | 99.70% | 92.34% |
| COSER | 539 | 96.82% | 99.75% | 99.75% | 89.68% |

The GSD test split is in `resources/eval/` (`spanish_gsd_test.tsv`).
AnCora's is not (see
[below](#license-of-the-training-data)); these commands rebuild it and
score the models on it:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l es -o /tmp)
test="${train%-train.conllu}-test.conllu"
litsea corpus convert "$test" /tmp/spanish_ancora_test.tsv
litsea evaluate models/spanish.model /tmp/spanish_ancora_test.tsv
litsea evaluate models/spanish_pos.model /tmp/spanish_ancora_test.tsv
```

### spanish.model

- **Training corpus**: the two train splits, half rewritten, sentences
  added for titles and with short names, some sentences joined (22,176 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and
  `TW`, 10 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (7,596 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.81% on GSD (precision 99.85%, recall
  99.77%), 99.94% on AnCora
- **Boundary F1 (held-out)**: 99.93% on GSD, 99.98% on AnCora
- **File size**: ~205 KB

### spanish_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 10 epochs
- **Word F1 (held-out)**: 99.80% on GSD, 99.94% on AnCora
- **Tagged Word F1 (held-out)**: 93.29% on GSD, 96.17% on AnCora
- **File size**: ~6.1 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#spanish_posmodel)

## Build the Models

These steps make `spanish.model` and `spanish_pos.model` from the treebanks, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/spanish`, which git ignores. The two trainings of step 4 use about 540
MB and 970 MB of memory.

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

This fetches UD Spanish-AnCora and UD Spanish-GSD, from UD release r2.19:

```sh
ancora=$(bash scripts/corpus/download_udtreebank.sh -l es -o data/spanish)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l es-gsd -o data/spanish)
```

### 3. Make the Corpus

The corpus is the train splits of the two treebanks. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) rewrites half of the sentences
in a typeset style (see [Typography](#typography)) and adds sentences for
titles and with short names at the end, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins
some of the sentences into one line:

```sh
litsea corpus convert "$ancora" "$gsd" data/spanish/converted.tsv
litsea corpus augment -l spanish data/spanish/converted.tsv data/spanish/augmented.tsv
litsea corpus join data/spanish/augmented.tsv data/spanish/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l spanish --epochs 10 --tag-free data/spanish/corpus.tsv data/spanish/spanish.model
litsea train -l spanish --pos --epochs 10 --stage2-features full data/spanish/corpus.tsv data/spanish/spanish_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Ana quiere decírselo a su madre." | litsea segment data/spanish/spanish.model
echo "Voy a comprarlo mañana al mercado del barrio." | litsea segment data/spanish/spanish_pos.model
```

## License of the Training Data

UD Spanish-GSD is licensed under CC BY-SA 4.0. Its README, like that of
UD French-GSD, says that Google claims no ownership of or copyright over
the underlying sentences.

UD Spanish-AnCora is licensed under CC BY 4.0. Its news texts come from
the agency EFE and the newspaper El Periódico, and some points of its
license are unclear, so no gold file made from it is in this repository
(see [License](../license.md#spanish-training-data-cc-by-40-and-cc-by-sa-40)).

## Example

```sh
echo "Ana quiere decírselo a su madre." | litsea segment ./models/spanish.model
# Ana   quiere   decír se lo   a   su   madre .

echo "Voy a comprarlo mañana al mercado del barrio." | litsea segment ./models/spanish_pos.model
# Voy/VERB  /X a/ADP  /X comprar/VERB lo/PRON  /X mañana/NOUN  /X al/ADP  /X mercado/NOUN  /X del/ADP  /X barrio/NOUN ./PUNCT
```
