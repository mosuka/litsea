# Vietnamese

Litsea supports word segmentation and POS tagging of Vietnamese as
annotated in UD Vietnamese-VTB (issue #333). The language is
`Language::Vietnamese`, named `vietnamese` or, by its ISO 639-1 code, `vi`.

Vietnamese puts a space between syllables, and a word can span several of
them: in the VTB train split, 22.43% of the words contain a space
(`sinh viên` "student", `Hà Nội`). Segmenting Vietnamese is therefore
mostly deciding which spaces are word boundaries, as about 80% of them are
(79.82% in the train split). On the VTB test split, cutting at every space
scores 75.25% Word F1; looking up each pair of syllables around a space in
the training data (train and dev, lowercased; unseen pairs cut) scores
90.75%; and `vietnamese.model` scores 90.93%. On text whose punctuation
is attached to the words, the lookup cannot split the punctuation: on the
UD Vietnamese-TueCL test split, it scores 80.03% and `vietnamese.model`
87.41%.

## Words That Contain Spaces

The API returns each word as one string, spaces inside included, and
each space between two words as a token of its own (`" "`), as for
Korean, English and Thai:

```text
["Tôi", " ", "là", " ", "sinh viên", " ", "trường", " ", "Đại học", " ", "Kinh tế", " ", "Hà Nội", "."]
```

`litsea segment` joins the tokens with one space, so a space inside a
word prints as one space and a space token between two words as three.
With a POS model, the tag after each word marks where it ends; the space
tokens are tagged `X`:

```text
Tôi   là   sinh viên   trường   Đại học   Kinh tế   Hà Nội .
Tôi/PRON  /X là/AUX  /X sinh viên/NOUN  /X trường/NOUN  /X Đại học/NOUN  /X Kinh tế/PROPN  /X Hà Nội/PROPN ./PUNCT
```

With `--format tsv`, `litsea segment` separates the tokens with tabs
instead, and the two read apart without counting (see
[Tab-Separated Output](../litsea-cli/segment.md#tab-separated-output---format-tsv)).

Training and gold corpora must keep the spaces as tokens: the
space-preserving TSV that `litsea corpus convert` writes. A
space-separated corpus would split
`sinh viên` into two words.

## Deciding a Space Once

In VTB, the two gaps around a space always carry the same label: both are
boundaries when the space is a token between two words, and neither is
when the space is inside a word. A model that decides each gap alone often
disagrees with itself and glues the space to one of the words (`[ban ]`):
on VTB dev, a model deciding this way gave 3,027 tokens of 28,398 that
started or ended with a space.

So for Vietnamese the segmenter decides a single space between two other
characters once: both gaps are boundaries when the sum of their margins
(`bias + score` at each gap) is non-negative, and neither is otherwise.
A space at the start or the end of the sentence, and every space of a run
of two or more, is always a token of its own. Training is unchanged, gap by
gap; only the decision is joint. Lao, whose words can contain a space in
its training corpus too, is segmented the same way (see
[Lao](lao.md#feature-templates)).

The joint decision needs a model without tag-dependent features, such as
`vietnamese.model`. Stage 1 of `vietnamese_pos.model` has them: each of its
decisions depends on the previous ones, so it decides the two gaps of a
space one by one. The spaces at the edges and in runs are tokens of their
own there too. Both models segment VTB dev equally well (86.21% and 86.18%
Word F1, trained on the train split only, the segmentation model at 20
epochs pruned to 10,000 features).

The user dictionary works across spaces: a word can contain spaces
(`Bách khoa`), and an occurrence of it joins every gap inside it. On a model
with the joint decision, a dictionary decision on one gap of a single
space is copied to the other gap, so the space stays a token instead of
joining the next word. A dictionary decision wins over the boundaries at
the edges and in runs of spaces. An occurrence must start and end at a
syllable boundary (issue #357), so `an ninh` does not split `ban ninh`.

## Syllable Features

A character template sees at most three characters on each side of a gap,
which can cover a syllable only in part (`Nguyễn` has six characters).
Vietnamese adds the template group `SY`, which reads the whole units on
both sides of a space:

| Template | Content | Example (`Hôm nay`) |
|----------|---------|---------------------|
| `SY1` | the unit before the space | `SY1:hôm` |
| `SY2` | the unit after the space | `SY2:nay` |
| `SY3` | both, separated by a space | `SY3:hôm nay` |

A unit is a syllable, a maximal run of letters and digits (Unicode
alphanumerics), combining marks (U+0300 to U+036F) and the zero-width joiner
and non-joiner, or any other character on its own, such as a punctuation mark. `<s>` and `</s>` stand
for the start and the end of the sentence. Units are lowercased. The
features fire at both gaps of a space; for a run of spaces, at the gap
before the run and the gap after it.

Only [Classical Tibetan](classical-tibetan.md#syllable-features) uses `SY`
besides Vietnamese, after the mark that ends each of its syllables (see
[Feature Extraction](../algorithm/feature-extraction.md#language-specific-features)).
A model with these `SY` features is format v4 and declares it in its header
(see [Model File Format](../advanced/model-file-format.md)).

## Character Types

Vietnamese uses the character types of [English](english.md) unchanged:
ASCII letters are `A` and `U`, and the letters with diacritics (`ơ`, `ư`,
`đ`, `ệ`) are `O`. Classifying every Latin letter as `A` or `U` by its case
lowered the dev Word F1 by 0.25 points (standard error 0.11; see
[How the Settings Were Chosen](#how-the-settings-were-chosen)): the
syllable features see the letters anyway.

## Punctuation

VTB's text is tokenized, with a space on both sides of every punctuation
mark (`... 40 gia đình .`). In running text, punctuation is attached to the
word next to it, and a model that never saw a boundary without a space
does not split it (`nay.` stays one token). [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) therefore rewrites each
sentence of the training corpus with probability 0.25:

- `,` `.` `:` `;` `?` `!` `...` `)` lose the space before them, and `(`
  the space after it;
- straight double quotes alternate between opening and closing within a
  sentence, the first one opening, and lose the space on their inner side;
  a sentence with an odd number of them keeps its quotes as they are.

Trained on the train split only (20 epochs, not pruned), without the
rewritten sentences, a model scored 69.24% Word F1 on dev rewritten in the
same way; with them,
85.86%. Plain dev did not change (86.03% and 85.99%). The rewritten dev
follows the rule of the rewriting, so these two figures are a reference only;
on TueCL, whose punctuation is attached by its annotators, the model
trained with them scored 86.68% against 79.05%.

## How the Settings Were Chosen

Every setting was chosen on the VTB dev split, with models trained on
the train split. The standard error (SE) of a difference comes from a
paired bootstrap over the dev sentences (1,000 resamples). Of the settings
within one SE of the best, the one with the fewest features was kept, then
the one with the fewest epochs. Each row compares two models that differ
only in that choice; a row measured before a later choice was made keeps
the settings of its time (the results comment of issue #333 lists them):

| Choice | Kept | Alternative: dev Word F1 against the kept setting |
|--------|------|---------------------------------------------------|
| How a space is decided | jointly | gap by gap: −5.27 (SE 0.19); with the tag-dependent templates: −4.43 (SE 0.22) |
| Syllable features | `SY1`–`SY3` | none: −2.74 (SE 0.18); with the two syllables before and the two after as well: +0.03 (SE 0.10) |
| Units | lowercased | as written: −0.35 (SE 0.10) |
| Where `SY` fires | both gaps | the gap after the space only: −1.40 (SE 0.16) |
| Character types | English's | every Latin letter `A` or `U`: −0.25 (SE 0.11) |
| `TW` | without | with: −0.44 (SE 0.13) |
| `QW` | without | with: +0.03 (SE 0.13) |
| `WC` | without | with: −0.02 and +0.06 (SE 0.09) with `SY` at the gap after the space only and at both gaps; +0.15 (SE 0.09) on an earlier setting (two more syllable templates, units as written, the gap after the space only) |
| Rewritten sentences | 25% | 10%: −0.30 (SE 0.10) on the rewritten dev, +0.04 (SE 0.09) on plain dev |
| Epochs and pruning | 20 epochs, 10,000 features | 50 epochs, 10,000 features (the best): +0.09 (SE 0.10); not pruned: −0.22 (0.31 below the best, SE 0.13); 7,500 features: −0.41 at best (0.50 below the best, SE 0.15); 5,000 features: −2.30 at best |

The bundled models are trained on train and dev, which leaves no data to
choose a pruning level for them. The 10,000 of the last row were chosen
for a model of 14,286 features, while the one trained on train and dev had
22,747 (before some sentences were joined, issue #501), and on TueCL that model gained 0.98 points (SE 0.64) from the dev
data when not pruned, but none when pruned to 10,000 features (−0.20, SE
0.71). So `vietnamese.model` is not pruned.

For the POS model, the stage-1 templates are those above plus the
tag-dependent ones, which every POS model has. Of the stage-2 feature sets
`fast`, `balanced` and `full` at 10 to 50 epochs (`full` up to 100),
`full` at 70 epochs gave the best dev Tagged Word F1, 73.93%; at 50
epochs, `full` was ahead of `fast` by 0.32 points (SE 0.14) and of
`balanced` by 0.33 (SE 0.14).

## Training on Train and Dev

VTB is small: its train split has 20,215 words, fewer than its dev split
(26,162). The dev Word F1 was still rising with the share of train used
(20 epochs, not pruned; 3 random subsets per share):

| Share of train | 25% | 50% | 75% | 100% |
|----------------|----:|----:|----:|-----:|
| dev Word F1, mean | 81.29% | 83.88% | 85.11% | 85.99% |

So, unlike the other bundled models, the Vietnamese models are trained on
the train **and dev** splits, with every setting fixed on dev beforehand.
Dev cannot measure them any more; on TueCL, training on train and dev
gained 0.98 points of Word F1 for segmentation (SE 0.64, unpruned) and
2.06 points of Tagged Word F1 for POS (SE 0.75). The test split stays
held out, and is used only for the figures below.

## Pre-trained Models

Both models are trained on the train and dev splits of UD Vietnamese-VTB
r2.19 (2,523 sentences, the 161 `LBKT`/`RBKT` tokens of dev mapped back to
`(` and `)`), of which 619 sentences are rewritten with their punctuation
attached; 140 sentences are added for titles (`TS.`, `ThS.`), and some
sentences are joined into one line (2,000 lines; issue #501, see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)).
The test split is in `resources/eval/`.

### vietnamese.model

- **Training corpus**: VTB train and dev, space-preserving TSV, 25% of the
  sentences with punctuation attached, sentences added for titles, some
  sentences joined into one line
- **Training options**: tag-free, the 22 tag-free base templates and
  `SY1`–`SY3`, 20 epochs of Averaged Perceptron training, collapsed to
  one weight per feature, not pruned (22,995 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (test)**: 90.93% (precision 90.55%, recall 91.32%). With other
  seeds of the random choices in the corpus (0 to 7), 90.79% to 90.94%
- **Boundary F1 (test)**: 96.50%
- **Word F1 (TueCL test)**: 87.41% (87.22% to 87.91% with these seeds)
- **Cost**: 526.1M user-space instructions to segment the bench corpus
  `viet_nam_phong_tuc.txt` (528,883 characters), 1.78 times
  `english.model` on the same text (`perf stat -e instructions:u`);
  throughput not measured. Counted before some sentences were joined, which
  changed the instructions of the whole command by 0.15%
- **File size**: ~731 KB

### vietnamese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 70 epochs
- **Word F1 / Tagged Word F1 (test)**: 91.14% / 80.43%
- **Word F1 / Tagged Word F1 (TueCL test)**: 87.51% / 70.57%
- **File size**: ~2.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#vietnamese_posmodel)

## Build the Models

These steps make `vietnamese.model` and `vietnamese_pos.model` from the
treebank, the same files as the bundled ones. Paste the commands into one shell,
from the top: later ones use the variables that earlier ones set. All the files
they make go to `data/vietnamese`, which git ignores. The two trainings of step
4 use about 0.4 GB and 0.7 GB of memory.

### 1. Get Litsea

You need git, bash, Perl and
[Rust](../getting-started/installation.md#prerequisites). If you have done this
for another language, skip it and go on in the directory of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches UD Vietnamese-VTB from UD release r2.19:

```sh
vtb=$(bash scripts/corpus/download_udtreebank.sh -l vi -o data/vietnamese)
```

### 3. Make the Corpus

The corpus is the train and dev splits with the spaces of their text (see
[Training on Train and Dev](#training-on-train-and-dev)). The `perl` command
turns the 161 `LBKT` and `RBKT` tokens of dev back into `(` and `)`. [`litsea
corpus augment`](../litsea-cli/corpus.md#corpus-augment) attaches the
punctuation to the words in a quarter of the sentences (issue #333) and adds
sentences for titles, and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
litsea corpus convert "$vtb" "${vtb%train.conllu}dev.conllu" data/vietnamese/converted.tsv
perl -pi -e 's{(?<![^\t])LBKT/}{(/}g; s{(?<![^\t])RBKT/}{)/}g' data/vietnamese/converted.tsv
litsea corpus augment -l vietnamese data/vietnamese/converted.tsv data/vietnamese/augmented.tsv
litsea corpus join data/vietnamese/augmented.tsv data/vietnamese/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l vietnamese --epochs 20 --tag-free data/vietnamese/corpus.tsv data/vietnamese/vietnamese.model
litsea train -l vietnamese --pos --epochs 70 --stage2-features full data/vietnamese/corpus.tsv data/vietnamese/vietnamese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment data/vietnamese/vietnamese.model
echo "Ngày 2 tháng 9 năm 1945, Việt Nam tuyên bố độc lập." | litsea segment data/vietnamese/vietnamese_pos.model
```

## Input Text

- Titles before a name (`TS.`, `ThS.`, `GS.`) keep their period, but an
  initial can lose it (`N. V. Linh`, with `vietnamese.model`). A user
  dictionary keeps it (see [Preparing a
  Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)).
- The models are trained on text in Unicode NFC, without combining marks.
  The segmenter normalizes input that is not NFC before scoring it, so
  decomposed letters segment like precomposed ones (see
  [Input Normalization](../litsea/segmenter.md#input-normalization)).
- VTB puts the tone mark of a syllable ending in `oa`, `oe` or `uy` on the
  first vowel (`hòa`, `khỏe`, `thủy`). The segmenter moves a tone mark on
  the second vowel (`hoà`, `khoẻ`, `thuỷ`) to the first before scoring, so
  both spellings segment the same; the output keeps the input's spelling.
  User-dictionary words are compared the same way.
- Separate syllables with single spaces. A run of spaces is read as
  separate space tokens, and every word ends at it.

## License of the Training Data

UD Vietnamese-VTB and UD Vietnamese-TueCL are licensed under CC BY-SA 4.0.
The gold file from the VTB test split in `resources/eval/` is distributed
under CC BY-SA 4.0, like the other treebanks' (see
[License](../license.md#evaluation-data-cc-by-sa-40)). TueCL was used for
evaluation only and is not distributed.

## Example

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment ./models/vietnamese.model
# Tôi   là   sinh viên   trường   Đại học   Kinh tế   Hà Nội .

echo "Ngày 2 tháng 9 năm 1945, Việt Nam tuyên bố độc lập." | litsea segment ./models/vietnamese_pos.model
# Ngày/NOUN  /X 2/NUM  /X tháng/NOUN  /X 9/NUM  /X năm/NOUN  /X 1945/NUM ,/PUNCT  /X Việt Nam/PROPN  /X tuyên bố/VERB  /X độc lập/ADJ ./PUNCT
```
