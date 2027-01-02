# Romanian

Litsea supports Romanian (Română) word segmentation and POS tagging, trained on two
treebanks of Universal Dependencies r2.19 (issue #466). The language is
`Language::Romanian`, named `romanian` or, by its ISO 639-1 code, `ro`.

Romanian is written with spaces between words, but a hyphen joins short words to their
neighbors, and each of the two is a word of its own: `s-a` (`s-` and `a`), `într-o`
(`într-` and `o`, in a), `să-l` (`să` and `-l`, to ... him). Other words with a hyphen
are one: `nord-vest`, `prim-ministru` (prime minister).

| Treebank | Text | Used | Sentences | Words |
|----------|------|------|----------:|------:|
| UD Romanian-RRT | EU law, medicine, fiction, dictionaries, translated examples of FrameNet, science, Wikipedia | Train split without [three sources](#treebanks), twice | 6,285 | 145,473 |
| UD Romanian-SiMoNERo | Medical text: papers, books, blogs | Train split | 3,608 | 110,455 |

The numbers are those after the words are cut [in one way](#one-way-to-cut).

## What Is a Word

- A **pronoun** or an **auxiliary** that a hyphen joins to a verb, to another pronoun or
  to a conjunction is a word, and the hyphen belongs to the shorter one: `s-` and `a`,
  `și-` and `a`, `m-` and `am`, `n-` and `au`; `să` and `-l`, `dă` and `-mi`, `luându`
  and `-i`, `ce` and `-i`.
- So is a short **preposition**: `într-` and `un`, `dintr-` and `o`, `de-` and `a` in
  `de-a lungul` (along).
- So is the **article** of an ordinal, an abbreviation or a foreign word: `XIX` and
  `-lea`, `3` and `-a`, `CD` and `-ul`. An article without a hyphen stays in its word:
  `omul` (the man).
- **Compounds** with a hyphen are one word: `social-democrat`, `nord-vest`, `e-mail`,
  `Cluj-Napoca`.
- An **abbreviation** keeps its period: `dl. Popescu`, `nr. 5`, `sec. XX`, `î.Hr.`, `etc.`
- A **number** is one word with its marks and its percent sign: `1.250,5`, `35%`,
  `20-40%`, `1990–2000`, `275/2004`.

## One Way to Cut

The two treebanks agree on nearly all of this. They differ in small things, and so do the
splits of RRT:

| Form | RRT, train split | SiMoNERo, train split |
|------|------------------|-----------------------|
| `35%` | One word in 59 places, cut in 26 | One word in 72, cut in 59 |
| `20-40` | One word in 85, cut in 1 | One word in 17, cut in 85 |
| `275/2004` | One word in 94, cut in 2 (but cut in 15 of 16 of the dev split, and in all 28 of the test split) | Cut in all 26 |
| The hyphen between a verb and `se` | At the pronoun: `dându`, `-se` | Also at the verb: `demonstrându-`, `se`, in 25 |

`litsea corpus convert` takes `-l romanian`, which cuts all of them as
[above](#what-is-a-word). It also

- makes `prim-ministru`, `e-mail` and compounds with `ex-`, `non-`, `pre-`, `auto-`,
  `super-` and `austro-` one word, which RRT cuts in some places
- cuts `de-a` in two everywhere, and the period off a number that starts a sentence
  (`2.1. Textul`)
- writes the Greek letters that SiMoNERo has as names (`&b.beta;`)
- leaves out sentences of SiMoNERo with a mark that stands for a lost character
  (`8_10%`), or with the numbers of references, which look like a decimal (`ficat6,7`):
  139 of its 3,747, and one of RRT

With both treebanks as they were released, the Word F1 on the [held-out
sentences](#how-the-settings-were-chosen) was 99.59% on RRT and 99.31% on SiMoNERo, instead of
99.76% and 99.87%.

## Words That Are Written Together

In the training data, 2,777 of the 220,088 strings between two spaces are two words or
more, not counting marks. In 2,486 of them, the words are joined by a hyphen, and in most of
the others by a slash (`și/sau`, `mg/dl`). There are 2,496 such places with a hyphen:

| Joined by a hyphen | Places | Most frequent |
|--------------------|-------:|---------------|
| A pronoun to the word after it | 1,105 | `s-`+`a`, `s-`+`au`, `și-`+`a`, `l-`+`a`, `m-`+`am` |
| A pronoun to the word before it | 545 | `să`+`-și`, `să`+`-l`, `să`+`-i`, `să`+`-mi`, `nu`+`-l` |
| A preposition to the word after it | 499 | `într-`+`un`, `într-`+`o`, `de-`+`a`, `dintr-`+`un` |
| `n-` (not), `s-` (to) | 87 | `s-`+`o`, `n-`+`a`, `n-`+`am` |
| An article to the word before it | 78 | `XIX`+`-lea`, `task`+`-ului`, `II`+`-a` |
| An auxiliary to the word before it | 43 | `nu`+`-i`, `ce`+`-a`, `că`+`-i` |

The remaining 139 are other parts of speech, such as words with a letter left out:
`până`+`-n`, `se`+`-nserase`.

A rule for them would need to know the words: `și-a` is `și-` and `a`, `să-i` is `să` and
`-i`, and `sci-fi` is one word.

### Errors That Are Left

- Two pronouns after a verb: `dă-mi-o` (give it to me) is `dă`, `-mi` and `-o`, but
  `romanian.model` cuts `Dă-mi-o mâine.` into `Dă`, `-mi-` and `o`. `romanian_pos.model`
  cuts this one right. The training data have five such places.
- `Și-a` at the start of a sentence is `Și-` and `a` ("he has ... his own"), but can also be
  `Și` and `-a` ("and has"), which the models do not find there.
- A few abbreviations: `romanian.model` mostly cuts `ing.` before a name, which
  `romanian_pos.model` does not do. `gen.` (general) and `cap.` (chapter) are often cut, since
  `gen` (kind) and `cap` (head) are words that a sentence can end with.
- A run of emoji is not always cut into each of them: `romanian.model` leaves two of
  `Ce frumos 😀😀😀!` together.
- The spelling before 1993 (`sînt` for `sunt`) is rare in the training data: the words are
  cut right, but `sînt` is tagged as an adverb in `Sînt acasă.`

## Text without Diacritics

Romanian is often typed without its diacritics: `s-a facut` for `s-a făcut`. The treebanks
have none of this, and a model trained on them alone does not know the words. So `litsea
corpus augment -l romanian` adds each sentence again without them
(`--without-diacritics`). Means over three seeds of the random choices in the corpus, on
[held-out sentences](#how-the-settings-were-chosen):

| Sentences added again | RRT, Tagged Word F1 | RRT without diacritics | SiMoNERo |
|-----------------------|--------------------:|-----------------------:|---------:|
| None | 94.58% | 86.14% | 95.93% |
| Half of them | 94.46% | 93.65% | 95.78% |
| **All** | 94.43% | 93.90% | 95.71% |

The cost on text with diacritics was 0.1 points on RRT (standard error 0.09) and 0.2 on
SiMoNERo (0.09). For segmentation, the copies raise the Word F1 on text without
diacritics from 99.56% to 99.76%.

Text with only some of its diacritics was not measured.

## Letters with a Cedilla

Older text and old fonts have `ş` and `ţ` with a cedilla, where the standard has `ș` and `ț`
with a comma below. The segmenter reads the former as the latter, and the hyphens U+2010
and U+2011 (the no-break hyphen) as `-`. The words it returns have the letters of the text.
On the dev split of RRT with these characters put in, and with the models before issue #591:

| Text | Word F1 / Tagged Word F1 as it is | Read as the standard |
|------|----------------------------------:|---------------------:|
| With `ş` and `ţ` | 99.76% / 91.09% | 99.81% / 94.47% |
| With U+2011 | 99.08% / 93.61% | 99.81% / 94.47% |

## Abbreviations, Ordinals and Periods

The treebanks have few abbreviations before a capital letter, few ordinals in digits, hardly
any sentence that ends with a unit, three periods only after a space, and `e-mail` in one
sentence of their training parts. A model that is trained on several sentences per line then
takes the period of `jud.` for the end of a sentence. `litsea corpus augment -l romanian`
adds what is missing:

- 40 sentences for each abbreviation of a table, 5,120 in all with those that show the end
  of a sentence: initials (`I.`), titles (`dl.`, `prof.`, `Sf.`), eras (`î.Hr.`), and words
  such as `jud.` (county), `sec.` (century) and `cca.` (about). Those that mostly stand in
  brackets before a number are there in half of their sentences: `(cca. 1500`. With 20 for
  each, the models of two seeds of seven cut the period of `sec. V` (5th century) in every
  place that was looked at, and with 40 those of none.
- 200 sentences each for six more forms (`--attached-words`): an ordinal in digits before
  `-a` (`a 3-a`) and before `-lea` (`al 9-lea`), `Și-a` at the start, three periods after the
  last word, half of them with a closing mark behind (`nisip...”`), a unit at the end (`300
  m.`), and `e-mail`. They are made from sentences with Roman numerals, with `și-a` inside,
  with a period at the end, with a unit inside, and with a noun after `un`.

These are shares of the places that are cut right in paragraphs of the Romanian Wikipedia,
up to 200 or 300 for each form. "Without" is a segmentation model whose corpus was only
joined with [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join). Both are means for
three seeds of the random choices:

| Places | Number | Without | With |
|--------|-------:|--------:|-----:|
| `dl.`, `prof.`, `Sf.`, `St.` and other titles | 1,016 | 67.4% | 99.8% |
| `sec.`, `jud.`, `cca.`, `vol.` and others | 778 | 12.2% | 99.3% |
| `î.Hr.`, `e.n.`, `S.U.A.`, `ș.a.` | 622 | 75.8% | 100.0% |
| An initial: `I. Popescu` | 200 | 88.5% | 97.0% |
| `ing.` before a name | 26 | 0.0% | 25.6% |
| An ordinal in digits: `a 3-a` | 200 | 52.8% | 100.0% |
| `Și-a` at the start of a sentence | 213 | 15.0% | 99.4% |
| Three periods after a word: `nisip...` | 269 | 18.0% | 97.3% |
| The end of a sentence after a unit: `300 m.` | 423 | 92.4% | 100.0% |
| `e-mail`, one word | 40 | 3.3% | 100.0% |
| The end of a sentence inside a line | 800 | 99.3% | 98.8% |
| The same after a word that ends like an abbreviation of the table | 2,194 | 99.0% | 97.3% |

On the [held-out sentences](#how-the-settings-were-chosen), which have few of these forms,
leaving out the sentences for abbreviations or those for attached words changed the Word F1
by at most 0.03 points, and the Tagged Word F1 by at most 0.2, in either direction.

## Character Types

Romanian uses the seven codes of French (`latin_char_type_id`): `ă`, `â`, `î`, `ș` and `ț`
are letters by their case, as are `ş` and `ţ`. English's types changed the scores on held-out
sentences by less than the noise.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words)
applies where it is the whole string between two spaces or marks, as in English. The hyphen
is a mark, so a registered name is found before its article (`Litsea-ul` is `Litsea` and
`-ul`, as without the dictionary), but also in a compound: with `ministru` registered,
`prim-ministru` becomes `prim-` and `ministru`. Register the compound too: the longest word
that fits is used. A word registered with `ș` is found where the text has `ş`, and the
other way around.

## How the Settings Were Chosen

The settings were chosen on these sentences, which the models had not been trained on, cut in
one way as the training data:

- the dev split of UD Romanian-RRT, with all its sources: 752 sentences, 17,029 words
- the same without diacritics
- the dev split of UD Romanian-SiMoNERo without the sentences that `convert` leaves out: 422
  sentences, 13,714 words
- UD Romanian-TueCL, tweets, to see what a change does on another kind of text: 210
  sentences, 4,417 words. No model is trained on it

Paragraphs of the Romanian Wikipedia were used as well. No setting was chosen on the test
splits. SE is the standard error of the paired difference over the
sentences. The scores are means over three seeds of the random choices in the corpus.

### Segmentation

Word F1:

| Templates | Epochs | RRT | RRT without diacritics | SiMoNERo | Size |
|-----------|-------:|----:|-----------------------:|---------:|-----:|
| base | 10 | 99.74% | 99.72% | 99.88% | 0.07 MB |
| **`TW`** | **10** | 99.76% | 99.76% | 99.87% | 0.19 MB |
| `TW` | 5 | 99.79% | 99.78% | 99.88% | 0.19 MB |
| `TW` | 20 | 99.76% | 99.76% | 99.87% | 0.20 MB |
| `TW` and `WC` | 10 | 99.77% | 99.76% | 99.88% | 0.20 MB |
| `TW` and `QW` | 10 | 99.78% | 99.79% | 99.87% | 0.33 MB |
| `TW` and `WD1` | 10 | 99.76% | 99.75% | 99.88% | 0.19 MB |
| `TW` and `KW` | 10 | 99.76% | 99.76% | 99.88% | 0.64 MB |

All of these are close: `TW` gained 0.01 to 0.03 points on RRT (SE 0.04), and `QW` up to 0.05
more (SE 0.02) with a model 70% larger. 5 to 20 epochs were level.

### POS Tagging

Tagged Word F1:

| Templates | Stage-2 features | Epochs | RRT | RRT without diacritics | SiMoNERo | Size |
|-----------|------------------|-------:|----:|-----------------------:|---------:|-----:|
| `TW` | `fast` | 10 | 92.62% | 92.26% | 94.34% | 5.45 MB |
| `TW` | `balanced` | 10 | 92.66% | 92.31% | 94.36% | 5.49 MB |
| `TW` | `full` | 5 | 94.44% | 93.91% | 95.73% | 5.31 MB |
| **`TW`** | **`full`** | **10** | 94.43% | 93.90% | 95.71% | 5.64 MB |
| `TW` | `full` | 20 | 94.45% | 93.89% | 95.69% | 5.86 MB |
| base | `full` | 10 | 94.37% | 93.85% | 95.71% | 5.51 MB |
| `TW` and `QW` | `full` | 10 | 94.43% | 93.91% | 95.71% | 5.79 MB |

`full` was 1.72 to 1.84 points above `balanced` on RRT (SE 0.14) and 1.3 to 1.5 on SiMoNERo
(SE 0.14). The number of epochs and the templates of stage 1 changed the means by less than
0.1 points.

### Treebanks

Tagged Word F1:

| Trained on | RRT | RRT without diacritics | SiMoNERo | Tweets |
|------------|----:|-----------------------:|---------:|-------:|
| RRT | 94.33% | 93.57% | 91.57% | 81.39% |
| RRT and SiMoNERo | 94.20% | 93.66% | 95.97% | 80.29% |
| **RRT twice, and SiMoNERo** | 94.43% | 93.90% | 95.71% | 80.59% |
| The same, with the whole train split of RRT | 95.06% | 94.63% | 95.64% | 81.00% |

- SiMoNERo raises the score on medical text by four points. RRT is listed twice so that the
  medical text does not outweigh the rest: this gained 0.10 to 0.32 points on RRT (SE 0.08), and
  lost 0.21 to 0.31 on SiMoNERo (SE 0.07).
- Three of the sources of RRT are left out, since their terms allow research only, or may do
  so: George Orwell's *1984*, the newspaper Agenda, and a part named `FirstUDRelease-ICIA`
  whose sources are not known. They are 1,757 of its 8,043 training sentences (see
  [License](../license.md#romanian-training-data-cc-by-sa-40)). They are in the dev split
  too: on its other sentences, they gain 0.4 points instead of 0.6.
- UD Romanian-Nonstandard, text of 1592 to 1818, is not used: it lowered the scores on both
  dev splits.

## Running Text

How the bundled models cut paragraphs of the Romanian Wikipedia that were not used to choose
the settings (38,709 paragraphs). The places are found with patterns in the text itself, and
were not checked by hand:

| Places | Number | `romanian.model` | `romanian_pos.model` |
|--------|-------:|-----------------:|---------------------:|
| The end of a sentence inside a paragraph: the period is cut from the word | 22,809 | 99.7% | 99.7% |
| `s-a`, `l-au`, `n-am`: cut after the hyphen and nowhere else | 8,559 | 99.6% | 99.9% |
| `într-o`, `dintr-un`: the same | 2,965 | 100.0% | 100.0% |
| `Și-a` at the start of a sentence: the same | 68 | 100.0% | 100.0% |
| `să-l`, `nu-i`: cut before the hyphen and nowhere else | 1,069 | 100.0% | 99.8% |
| `luându-i`, `aflându-se`: the same | 1,263 | 100.0% | 99.5% |
| `XIX-lea`, `III-a`: the same | 1,702 | 97.1% | 97.2% |
| `3-a`, `9-lea`: the same | 637 | 100.0% | 100.0% |
| `CD-ul`, `ONG-uri`: the same | 226 | 100.0% | 100.0% |
| `Cluj-Napoca`: one word | 1,885 | 98.6% | 98.6% |
| An abbreviation of the table, such as `sec.`: one word | 757 | 99.3% | 99.9% |
| An initial: one word | 543 | 97.8% | 98.7% |
| `1.250`, `3,5%`: one word | 4,453 | 98.9% | 98.9% |
| `1990-2000`, `10–15%`: one word | 2,883 | 99.5% | 99.5% |
| Three periods after a word: cut from it | 60 | 90.0% | 90.0% |

## Pre-trained Models

Both models are trained on the train split of UD Romanian-RRT without the [three
sources](#treebanks), twice, and that of UD Romanian-SiMoNERo, with the sentences
[above](#abbreviations-ordinals-and-periods) and each sentence again without diacritics
(39,653 sentences, some of them joined into 29,838 lines). They are scored with `litsea
evaluate`, space tokens excluded from scoring. "Rule" splits without a model: at spaces and
around each punctuation or symbol character but for the marks inside a number, and at a
hyphen next to one to three letters or after `într`, `dintr` and `printr`. "Joined" is the Word F1 of
`romanian.model` with up to five sentences per line.

| Test sentences | Sentences | Rule | `romanian.model` Word F1 | Joined | `romanian_pos.model` Word F1 | Tagged Word F1 |
|----------------|----------:|-----:|-------------------------:|-------:|-----------------------------:|---------------:|
| RRT, the file in `resources/eval/` | 206 | 98.65% | 99.58% | 99.56% | 99.58% | 95.74% |
| RRT, test split | 729 | 98.43% | 99.72% | 99.66% | 99.71% | 94.30% |
| RRT, test split without the three sources | 566 | 98.64% | 99.71% | 99.63% | 99.71% | 94.69% |
| RRT, test split without diacritics | 729 | 98.12% | 99.68% | 99.62% | 99.69% | 93.75% |
| RRT, test split as released | 729 | 98.21% | 99.25% | 99.20% | 99.25% | 93.84% |
| SiMoNERo, test split | 477 | 99.49% | 99.93% | 99.93% | 99.90% | 95.69% |

All but the one "as released" are cut in one way, as the training data are.

The file in `resources/eval/` (`romanian_rrt_test.tsv`) has the sentences of the test split of
RRT that are from EU law, from the European Medicines Agency and from Wikipedia, whose terms
allow it. These commands rebuild the whole test split and score the models on it:

```sh
rrt=$(bash scripts/corpus/download_udtreebank.sh -l ro -o /tmp)
litsea corpus convert -l romanian "${rrt%-train.conllu}-test.conllu" /tmp/romanian_test.tsv
litsea evaluate models/romanian.model /tmp/romanian_test.tsv
litsea evaluate models/romanian_pos.model /tmp/romanian_test.tsv
```

### romanian.model

- **Training corpus**: the train splits of UD Romanian-RRT (without three of its sources,
  listed twice) and UD Romanian-SiMoNERo, cut in one way, with sentences added for
  abbreviations and attached words, each sentence again without diacritics, and some
  sentences joined (29,838 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and `TW`, 10 epochs of Averaged
  Perceptron training, collapsed to one weight per feature, not pruned (7,127 features) --
  see [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.72% on the test split of RRT (precision 99.77%, recall
  99.67%), 99.93% on that of SiMoNERo
- **Boundary F1 (held-out)**: 99.89% on RRT, 99.97% on SiMoNERo
- **File size**: ~191 KB

### romanian_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 10 epochs
- **Word F1 (held-out)**: 99.71% on the test split of RRT, 99.90% on that of SiMoNERo
- **Tagged Word F1 (held-out)**: 94.30% on RRT, 95.69% on SiMoNERo
- **File size**: ~5.6 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#romanian_posmodel)

## Build the Models

These steps make `romanian.model` and `romanian_pos.model` from the treebanks, the same
files as the bundled ones. Paste the commands into one shell, from the top: later ones
use the variables that earlier ones set. All the files they make go to `data/romanian`,
which git ignores. The two trainings of step 4 use about 700 MB and 1.2 GB of memory.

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

This fetches the two treebanks, from UD release r2.19:

```sh
rrt=$(bash scripts/corpus/download_udtreebank.sh -l ro -o data/romanian)
simonero=$(bash scripts/corpus/download_udtreebank.sh -l ro-simonero -o data/romanian)
```

### 3. Make the Corpus

The first command leaves the [three sources](#treebanks) out of RRT, which has the name of
the source in a line `# newdoc id` where a new one starts. [`litsea corpus convert -l
romanian`](../litsea-cli/corpus.md#corpus-convert) cuts the words [in one
way](#one-way-to-cut), with RRT listed twice. [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) adds sentences for abbreviations and
attached words, and each sentence again without diacritics, and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# newdoc id = / { keep = !/# newdoc id = (1984Orwell|Agenda|FirstUDRelease-ICIA)/ } keep' "$rrt" > data/romanian/rrt.conllu
litsea corpus convert -l romanian data/romanian/rrt.conllu "$simonero" data/romanian/rrt.conllu data/romanian/converted.tsv
litsea corpus augment -l romanian data/romanian/converted.tsv data/romanian/augmented.tsv
litsea corpus join data/romanian/augmented.tsv data/romanian/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l romanian --epochs 10 --tag-free data/romanian/corpus.tsv data/romanian/romanian.model
litsea train -l romanian --pos --epochs 10 --stage2-features full data/romanian/corpus.tsv data/romanian/romanian_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment data/romanian/romanian.model
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment data/romanian/romanian_pos.model
```

## License of the Training Data

UD Romanian-RRT and UD Romanian-SiMoNERo are licensed under CC BY-SA 4.0. The sources of
RRT whose terms are known to be stricter, and one whose sources are not known, are not in
the training data, and the file in `resources/eval/` has only text from sources with open
terms. See [License](../license.md#romanian-training-data-cc-by-sa-40).

## Example

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian.model
# Ana   și- a   luat   cartea .   Mi- a   dat -o   ieri .

echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian_pos.model
# Ana/PROPN  /X și-/PRON a/AUX  /X luat/VERB  /X cartea/NOUN ./PUNCT  /X Mi-/PRON a/AUX  /X dat/VERB -o/PRON  /X ieri/ADV ./PUNCT
```
