# French

Litsea supports French (français) word segmentation and POS tagging,
trained on three treebanks of Universal Dependencies r2.19 (issue #437).
The language is `Language::French`, named `french` or, by its ISO 639-1
code, `fr`.

French is written with spaces between words, so most boundaries are
given. The model decides the others: after an elided word (`l’école`,
`qu’il`), before a pronoun joined by a hyphen (`Est-ce`, `demanda-t-il`),
and around punctuation, which typeset French separates with no-break
spaces.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD French-GSD | Written: news, blogs, Wikipedia, reviews | 14,450 | 354,486 |
| UD French-ParisStories | Spoken: monologues and dialogues of speakers in the Paris region | 1,387 | 22,229 |
| UD French-Rhapsodie | Spoken French | 1,288 | 19,138 |

UD French-ALTS (legal text in old spellings such as `dudit`) is not used,
and UD French-PUD and UD French-PoitevinDIVITAL have no train split.

## Contractions

UD splits a contraction into the words it stands for: `du` into `de` +
`le`, `au` into `à` + `le`, `des` into `de` + `les`, `aux` into `à` +
`les`. Their words do not spell the token, so the token cannot be cut
into them. `litsea corpus convert` keeps such a token whole, with
the tag of its first word: `du/ADP`. In the GSD train split there are
9,521 of them, and the first word of each is `ADP` (9,479 `ADP` + `DET`,
42 `ADP` + `PRON`). A tag that joins the two (`ADP+DET`) is not possible:
UPOS has 17 tags, and litsea's models tag with them only.

A multiword token whose words do spell it, such as English `don't`
(`do` and `n't`), is still split into its words (see
[English](english.md#space-preserving-training)). The rule is the same
for every language; no bundled treebank before French had a multiword
token whose words do not spell it. A token whose words spell it but for an
accent is split too, which only [Spanish](spanish.md#contractions-and-attached-pronouns) has,
and so is one with a pronoun after a hyphen, which only
[Portuguese](portuguese.md#contractions-and-pronouns) has.

## Typography

The treebanks write every apostrophe as U+0027 and every space as U+0020.
Typeset French writes U+2019 for the apostrophe and puts a no-break space
before `:` `;` `!` `?` `%`, inside guillemets (`« Bonjour »`) and between
the digit groups of a number (`10 000`): U+00A0 in word processors, and
U+202F (narrow no-break space) before `;` `!` `?` `%` and in numbers in
typeset text. Some text has no space next to the marks at all
(`Bonjour!`). None of these occurs in the training text, so
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) rewrites half
of the training sentences (each with a chance of 0.5) in one of three styles,
chosen with equal chance:

| Style | Apostrophe | Before `:` | Before `;` `!` `?` `%` | Inside guillemets | In numbers |
|-------|-----------|-----------|------------------------|-------------------|-----------|
| `curly` | U+2019 | U+0020 | U+0020 | U+0020 | U+0020 |
| `nbsp` | U+2019 | U+00A0 | U+00A0 | U+00A0 | U+00A0 |
| `nnbsp` | U+2019 | U+00A0 | U+202F | U+00A0 | U+202F |

A fourth style, `tight` (no space next to the marks, except before `%`),
is used for scoring only (`--typeset 1 --style tight`); adding it to the
training data did not help.

## Character Types

French uses English's seven codes (see
[English](english.md#character-types)), with three changes:

| Code | Change | Characters |
|------|--------|------------|
| **A** / **U** | Accented Latin letters are letters, lower or upper case by `char::is_uppercase` | U+00C0--U+024F without `×` and `÷`, U+1E00--U+1EFF |
| **P** | Guillemets are punctuation | `«`, `»` |
| **W** | The narrow no-break space is a space | U+202F |

English puts all of them in `O`. The classification is in
`litsea/src/language/latin.rs`, for other Latin-script languages to
reuse. Segmentation Word F1 on the dev splits, trained on GSD alone, 10
epochs:

| Character types | GSD dev | GSD dev, `nnbsp` | GSD dev, `tight` | ParisStories dev |
|-----------------|--------:|-----------------:|-----------------:|-----------------:|
| English's | 99.81% | 99.50% | 99.38% | 99.45% |
| Accented letters only | 99.82% | 99.55% | 99.58% | 99.38% |
| All three changes | 99.81% | 99.79% | 99.81% | 99.41% |

Accented letters alone change little; the punctuation and space classes
recover typeset text.

## How the Settings Were Chosen

The settings were chosen on the dev splits of the three treebanks, and on
the GSD dev split rewritten in each style. A difference is given with
the standard error of the paired difference over the sentences (SE). The
test splits were used only to score the bundled models. These choices were
made before some of the training sentences were joined into one line (issue
\#501).

Segmentation, all three treebanks with half the sentences rewritten
(Word F1):

| Templates | Epochs | GSD dev | `nnbsp` | `tight` | ParisStories | Rhapsodie | Size |
|-----------|-------:|--------:|--------:|--------:|-------------:|----------:|-----:|
| Base only | 10 | 99.80% | 99.82% | 99.79% | 99.75% | 99.73% | 89 KB |
| With `WC` | 10 | 99.79% | 99.82% | 99.77% | 99.76% | 99.78% | 108 KB |
| With `TW` | 20 | **99.84%** | 99.84% | 99.82% | 99.81% | 99.80% | 246 KB |
| With `TW` and `QW` | 20 | 99.84% | 99.85% | 99.84% | 99.81% | 99.84% | 390 KB |

`TW` was 0.04 points above the base templates on GSD dev (SE 0.02) and
0.05 above `WC` (SE 0.02). `QW` on top of it gained 0.00 (SE 0.01) for a
model 58% larger. Deciding the two gaps around a space together
(`joint_spaces`) gave the same scores, so it is off. With `TW`, GSD dev
stays between 99.82% and 99.84% from 5 to 100 epochs.

POS, all three treebanks with half the sentences rewritten (Tagged Word
F1):

| Stage-2 features | Templates | Epochs | GSD dev | `nnbsp` | ParisStories | Rhapsodie | Size |
|------------------|-----------|-------:|--------:|--------:|-------------:|----------:|-----:|
| `full` | `TW` | 10 | 95.23% | 95.21% | 95.21% | 95.53% | 4.39 MB |
| `full` | `TW` | 20 | **95.29%** | 95.26% | 95.41% | 95.71% | 4.70 MB |
| `full` | `TW` | 50 | 95.26% | 95.24% | 95.53% | 95.72% | 5.00 MB |
| `full` | Base only | 20 | 95.24% | 95.25% | 95.36% | 95.67% | 4.56 MB |
| `balanced` | `TW` | 20 | 94.17% | 94.17% | 92.76% | 93.48% | 4.57 MB |
| `fast` | `TW` | 20 | 94.12% | 94.12% | 92.80% | 93.33% | 4.52 MB |

`full` was 1.12 points above `balanced` on GSD dev (SE 0.09). 20 epochs
were 0.06 above 10 on GSD dev (SE 0.03) and 0.20 on ParisStories (SE
0.07); 50 epochs were level on GSD dev and Rhapsodie and 0.12 above 20
on ParisStories (SE 0.06), for a model 6% larger.

Training on the spoken treebanks too raised Tagged Word F1 by 5.42
points on ParisStories dev (SE 0.25) and 5.23 on Rhapsodie dev (SE
0.24), and changed GSD dev by -0.02 (SE 0.04).

## Pre-trained Models

Both models are trained on the train splits of the three treebanks, half
of each rewritten as above (17,125 sentences), with 580 sentences added
for titles (`Mme.`) and initials and some sentences joined into one line
(13,421 lines; issue #501, see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)),
and scored on the test splits with `litsea evaluate`, space
tokens excluded from scoring. "Rule" splits at spaces and around each punctuation or symbol
character, without a model. The GSD rows below the first are the same
test split rewritten in each style.

| Test split | Sentences | Rule | `french.model` Word F1 | `french_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|-----------------------:|---------------------------:|---------------:|
| GSD | 416 | 90.22% | 99.79% | 99.78% | 94.85% |
| GSD, `curly` | 416 | 90.22% | 99.79% | 99.78% | 94.86% |
| GSD, `nbsp` | 416 | 90.22% | 99.79% | 99.79% | 94.86% |
| GSD, `nnbsp` | 416 | 90.22% | 99.79% | 99.78% | 94.85% |
| GSD, `tight` | 416 | 90.22% | 99.76% | 99.76% | 94.78% |
| ParisStories | 697 | 91.58% | 99.62% | 99.67% | 95.05% |
| Rhapsodie | 840 | 88.94% | 99.62% | 99.62% | 94.87% |

With other seeds of the random choices in the corpus (0 to 7), the Word F1
of `french.model` is 99.74% to 99.80% on GSD and 99.62% to 99.74% on
ParisStories.

The GSD test split is in `resources/eval/` (`french_gsd_test.tsv`).

### french.model

- **Training corpus**: the three train splits, half rewritten, sentences
  added for titles and initials, some sentences joined (13,421 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and
  `TW`, 20 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (9,344 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.79% on GSD (precision 99.77%, recall 99.80%)
- **Boundary F1 (held-out)**: 99.90% on GSD
- **File size**: ~252 KB

### french_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 20 epochs
- **Word F1 (held-out)**: 99.78% on GSD
- **Tagged Word F1 (held-out)**: 94.85% on GSD
- **File size**: ~4.8 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#french_posmodel)

## Build the Models

These steps make `french.model` and `french_pos.model` from the treebanks, the
same files as the bundled ones. Paste the commands into one shell, from the top:
later ones use the variables that earlier ones set. All the files they make go
to `data/french`, which git ignores. The two trainings of step 4 use about 270
MB and 490 MB of memory.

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

This fetches UD French-GSD, UD French-ParisStories and UD French-Rhapsodie, from
UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l fr -o data/french)
parisstories=$(bash scripts/corpus/download_udtreebank.sh -l fr-parisstories -o data/french)
rhapsodie=$(bash scripts/corpus/download_udtreebank.sh -l fr-rhapsodie -o data/french)
```

### 3. Make the Corpus

The corpus is the train splits of the three treebanks. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) rewrites half of the sentences
in a typeset style (see [Typography](#typography)) and adds sentences for titles
and initials, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join)
joins some of the sentences into one line:

```sh
litsea corpus convert "$gsd" "$parisstories" "$rhapsodie" data/french/converted.tsv
litsea corpus augment -l french data/french/converted.tsv data/french/augmented.tsv
litsea corpus join data/french/augmented.tsv data/french/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l french --epochs 20 --tag-free data/french/corpus.tsv data/french/french.model
litsea train -l french --pos --epochs 20 --stage2-features full data/french/corpus.tsv data/french/french_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "L’école est fermée aujourd’hui, mais le marché du samedi reste ouvert." | litsea segment data/french/french.model
echo "Je suis allé au marché avec des amis." | litsea segment data/french/french_pos.model
```

## License of the Training Data

The three treebanks are licensed under CC BY-SA 4.0. The README of
UD French-GSD, like those of UD Japanese-GSD and UD Korean-GSD, says that
Google licenses the annotations and claims no ownership of or copyright
over the underlying sentences (see [License](../license.md)).

## Example

```sh
echo "L’école est fermée aujourd’hui, mais le marché du samedi reste ouvert." | litsea segment ./models/french.model
# L’ école   est   fermée   aujourd’hui ,   mais   le   marché   du   samedi   reste   ouvert .

echo "Je suis allé au marché avec des amis." | litsea segment ./models/french_pos.model
# Je/PRON  /X suis/AUX  /X allé/VERB  /X au/ADP  /X marché/NOUN  /X avec/ADP  /X des/DET  /X amis/NOUN ./PUNCT
```
