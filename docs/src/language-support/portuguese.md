# Portuguese

Litsea supports Portuguese (português) word segmentation and POS tagging,
trained on six treebanks of Universal Dependencies r2.19 (issue #465).
The language is `Language::Portuguese`, named `portuguese` or, by its ISO
639-1 code, `pt`.

Portuguese is written with spaces between words, so most boundaries are
given. The model decides the others: before a pronoun that follows its verb
after a hyphen (`tornou-se` is `tornou` and `-se`), inside `ao` (`a` + `o`),
and around punctuation.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD Portuguese-Bosque, the sentences from Folha de S. Paulo | News | 3,163 | 64,746 |
| UD Portuguese-Porttinari | News | 5,893 | 117,972 |
| UD Portuguese-PetroGold | Theses on oil and gas | 7,170 | 198,771 |
| UD Portuguese-PortJur | Laws, court decisions | 1,403 | 71,518 |
| UD Portuguese-DANTEStocks | Twitter posts on the stock market | 3,040 | 60,933 |
| UD Portuguese-Alienista | A novella of 1882 | 401 | 10,629 |

Nearly all of this text is Brazilian. The sentences of Bosque from the
Portuguese newspaper PÚBLICO are left out for their terms of use (see
[below](#license-of-the-training-data)), and UD Portuguese-GSD because it
tags frequent words differently (see [Which
Treebanks](#which-treebanks)).

## Contractions and Pronouns

UD splits two kinds of written word into the words they stand for:
contractions of a preposition, such as `do` (`de` + `o`), and a verb with a
pronoun after a hyphen (`tornou-se` = `tornou` + `se`, `achá-la` = `achar` +
`la`). `litsea corpus convert` treats them as follows:

- A **contraction** that its words do not spell is kept whole, with the tag
  of its first word: `do/ADP`, `na/ADP`, `à/ADP`, `pelo/ADP`, as French `du`
  (see [French](french.md#contractions)).
- `ao` and `aos` are spelled by their words, so they are cut into them:
  `a/ADP o/DET`.
- A **pronoun after a hyphen** is a word of its own, with the hyphen:
  `tornou/VERB -se/PRON`, `achá/VERB -la/PRON`. The verb keeps the form it
  has in the text.
- A verb with the pronoun inside (`far-se-á`) is kept whole, as a `VERB`.

The rule for hyphens is the same for every language: if the first word is a
verb (`VERB` or `AUX`), the words after it, each with a hyphen before it, end
the token, and the rest starts with the first letter of the first word, the
token is cut before those hyphens. A compound such as `norte-sul`, which UD
splits into `norte` and `sul`, stays one word, like `sexta-feira`, which UD
does not split. No other bundled treebank has such a token, so their corpora are
unchanged.

| Multiword tokens of the train splits | |
|--------------------------------------|-------:|
| Kept whole | 32,500 |
| of which `ADP` + `DET` | 31,499 |
| Cut, spelled by their words | 2,291 |
| Cut before a hyphen | 1,569 |

Pronouns of the first and second person are rare in the training text, and
the models can leave them attached: `Dá-me` stays one word, with a wrong tag.
Of the pronouns after a hyphen in the test splits, `portuguese_pos.model`
cuts off 223 of 223 in PetroGold, 50 of 50 in Porttinari, 70 of 72 in PortJur
and 121 of 129 in Alienista. In UD Portuguese-PPrincipe, which the models are
not trained on, it cuts off 151 of 207, and 46 of the 56 others are `-me` and
`-te`.

Since `ao` is cut, a word that starts with the same letters and is not in the
training text can be cut too: `aorta` becomes `a` and `orta`. A [user
dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with the
word keeps it whole.

## Abbreviations

The period that ends a sentence inside a line is cut from its word, and
titles such as `Sr.`, `Dra.`, `Prof.` and `dr.`, `Av.`, `séc.` and initials keep theirs (see
[Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)).
Other abbreviations can lose it before a space: `Srta.`, `dra.`, `Ltda.` and,
depending on the context, `a.C.` and `d.C.`. `Srta.` and `dra.` are not among
the titles added to the corpus because their last three letters are those of
common words such as `aberta` and `pedra`. A [user
dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with those
abbreviations keeps them whole. Some names can still keep the period of a
sentence end, such as `Sol.` and `Pop.`; most others lose it since sentences
with [short names](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence)
were added.

## Character Types

Portuguese shares the character types of French: English's seven codes, with
the accented Latin letters (`ã`, `ç`, `ê`) as letters, the guillemets as
punctuation and U+202F as a space (see [French](french.md#character-types)).
The ordinal signs `º` and `ª` are in `O`.

## How the Settings Were Chosen

The settings were chosen on the dev splits. Alienista has none, so half of
its train split (201 sentences) was held out for this section. A difference
is given with the standard error of the paired difference over the sentences
(SE). The test splits were used only to score the bundled models. The tables
of this section are from before the PÚBLICO sentences were left out and
before some of the sentences were joined into one line, unless they say
otherwise. All of them are from before the sentences with short names (issue
\#536) and before two late corrections of the corpus:
compounds such as `norte-sul` were still cut, and the lowercase titles
(`dr.`) had not been added. With the bundled settings the corrections changed
the dev Word F1 of the segmentation model by 0.06 points or less, and the
Tagged Word F1 by −0.10 to +0.24.

Segmentation, the six treebanks (Word F1):

| Character types | Templates | Epochs | Bosque | Porttinari | PetroGold | PortJur | DANTEStocks | Size |
|-----------------|-----------|-------:|-------:|-----------:|----------:|--------:|------------:|-----:|
| French's | Base only | 10 | 99.825% | 99.971% | 99.647% | 99.718% | 97.009% | 138 KB |
| French's | With `WC` | 10 | 99.825% | 99.923% | 99.582% | 99.683% | 97.090% | 160 KB |
| French's | With `TW` | 10 | 99.850% | 99.978% | 99.734% | 99.804% | 98.154% | 404 KB |
| French's | With `TW` and `QW` | 10 | 99.838% | 99.978% | 99.736% | 99.862% | 98.823% | 676 KB |
| English's | With `TW` | 10 | 99.844% | 99.958% | 99.733% | 99.804% | 98.791% | 425 KB |
| **French's** | **With `TW`** | **20** | 99.829% | 99.968% | 99.707% | 99.879% | 98.996% | 433 KB |
| French's | With `TW` | 50 | 99.835% | 99.949% | 99.657% | 99.896% | 99.122% | 458 KB |

`TW` was 0.09 points above the base templates on PetroGold (SE 0.03) and 1.15
on DANTEStocks (SE 0.17). `QW` on top of it gained only on DANTEStocks (0.67,
SE 0.13), for a model 67% larger. English's character types were 0.64 points
higher on DANTEStocks at 10 epochs (SE 0.12) and level elsewhere; French's
were kept, since they have a class for the marks of typeset text. Deciding
the two gaps around a space together (`joint_spaces`) gave the same scores,
so it is off.

POS, the six treebanks (Tagged Word F1):

| Stage-2 features | Epochs | Bosque | Porttinari | PetroGold | PortJur | DANTEStocks | Size |
|------------------|-------:|-------:|-----------:|----------:|--------:|------------:|-----:|
| `full` | 10 | 92.61% | 94.51% | 95.45% | 95.65% | 91.83% | 5.38 MB |
| **`full`** | **20** | 92.68% | 94.51% | 95.52% | 95.77% | 92.33% | 5.72 MB |
| `balanced` | 10 | 91.44% | 93.15% | 94.74% | 94.49% | 90.60% | 5.13 MB |
| `fast` | 10 | 91.40% | 93.22% | 94.67% | 94.43% | 90.57% | 5.16 MB |

20 epochs were 0.49 points above 10 on DANTEStocks (SE 0.11). With the
sentences joined, 50 epochs gave no clear gain over 20.

Rewriting half of the training sentences in typeset styles, as for French
and Spanish, changed the Word F1 by 0.04 points or less, except on
DANTEStocks (0.17, SE 0.09), so the Portuguese corpus is not rewritten:
Bosque has guillemets already (in 558 of the 3,163 sentences used).

### Which Treebanks

UD Portuguese-GSD tags some of the most frequent words unlike the others: it
tags `que` as `SCONJ` in 7% of the cases, against 36% to 43% in Bosque,
Porttinari, PetroGold and PortJur, and `pode` as `AUX` in 86%, against 0%.
Added to Bosque, Porttinari, PetroGold and PortJur, it gained 1.04 points of
Tagged Word F1 on its own dev split (SE 0.10) and lost 0.24 on PetroGold (SE
0.08), 0.55 on PortJur (SE 0.17) and 0.49 on DANTEStocks (SE 0.19).

The PÚBLICO sentences of Bosque, 3,855 of its 7,018 train sentences, are
left out for their terms of use. What that costs, with the settings and the
joined sentences of the bundled models (Tagged Word F1, half of Alienista
held out):

| Training data | Bosque, Folha | Bosque, PÚBLICO | Porttinari | PetroGold | PortJur | DANTEStocks | Alienista |
|---------------|--------------:|----------------:|-----------:|----------:|--------:|------------:|----------:|
| The six treebanks | 93.62% | 92.12% | 94.55% | 95.55% | 96.05% | 92.85% | 92.15% |
| **Without the PÚBLICO sentences** | 93.27% | 91.41% | 94.52% | 95.42% | 96.26% | 92.81% | 91.88% |

It lowers the score by 0.71 points on such text (SE 0.11) and by 0.35 on the
Folha part (SE 0.10). The segmentation Word F1 changes by 0.10 points or
less.

## Pre-trained Models

Both models are trained on the train splits above (21,070 sentences), with
1,020 sentences added for titles and initials, 600 that end with a [short
name](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence) and some
sentences joined into one line (17,984 lines; see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)),
and scored on the test splits with `litsea evaluate`, space
tokens excluded from scoring. "Rule" splits at spaces and around each
punctuation or symbol character, without a model. "Joined" is the Word F1 of
`portuguese.model` with up to five sentences per line. The models are not
trained on the last four sets.

| Test split | Sentences | Rule | `portuguese.model` Word F1 | Joined | `portuguese_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|---------------------------:|-------:|-------------------------------:|---------------:|
| Alienista | 400 | 95.50% | 99.81% | 99.81% | 99.80% | 92.46% |
| Bosque, Folha | 521 | 96.55% | 99.79% | 99.76% | 99.83% | 92.90% |
| Porttinari | 1,683 | 97.54% | 99.93% | 99.93% | 99.93% | 94.92% |
| PetroGold | 1,039 | 94.04% | 99.64% | 99.62% | 99.64% | 95.73% |
| PortJur | 401 | 95.49% | 99.77% | 99.77% | 99.76% | 96.19% |
| DANTEStocks | 501 | 69.37% | 99.04% | 99.02% | 99.28% | 93.29% |
| Bosque, PÚBLICO | 646 | 95.85% | 99.84% | 99.81% | 99.83% | 91.22% |
| GSD | 1,200 | 97.56% | 99.86% | 99.85% | 99.85% | 91.65% |
| PUD | 1,000 | 98.06% | 99.48% | 99.47% | 99.49% | 89.56% |
| PPrincipe | 1,527 | 94.49% | 99.45% | 99.40% | 99.43% | 91.33% |

PUD cuts `tornou-se` into three words (`tornou`, `-`, `se`), unlike the
treebanks of the training data, which is the most frequent difference there.

The Alienista test split is in `resources/eval/`
(`portuguese_alienista_test.tsv`). The others are not (see
[below](#license-of-the-training-data)). These commands rebuild that of
PortJur and score the models on it; `pt`, `pt-petrogold` and `pt-dantestocks`
work the same way:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l pt-portjur -o /tmp)
test="${train%-train.conllu}-test.conllu"
litsea corpus convert "$test" /tmp/portuguese_test.tsv
litsea evaluate models/portuguese.model /tmp/portuguese_test.tsv
litsea evaluate models/portuguese_pos.model /tmp/portuguese_test.tsv
```

For Bosque (`pt-bosque`), take the sentences from Folha first and convert
that file instead (`CP` for those from PÚBLICO):

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$test" > /tmp/bosque_folha_test.conllu
```

### portuguese.model

- **Training corpus**: the six train splits, sentences added for titles and
  initials and with short names, some sentences joined (17,984 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and
  `TW`, 20 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (14,896 features) -- see
  [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.81% on Alienista (precision 99.83%, recall
  99.79%), 99.93% on Porttinari
- **Boundary F1 (held-out)**: 99.93% on Alienista, 99.97% on Porttinari
- **File size**: ~402 KB

### portuguese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 20 epochs
- **Word F1 (held-out)**: 99.80% on Alienista, 99.93% on Porttinari
- **Tagged Word F1 (held-out)**: 92.46% on Alienista, 94.92% on Porttinari
- **File size**: ~5.2 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#portuguese_posmodel)

## Build the Models

These steps make `portuguese.model` and `portuguese_pos.model` from the
treebanks, the same files as the bundled ones. Paste the commands into one
shell, from the top: later ones use the variables that earlier ones set. All the
files they make go to `data/portuguese`, which git ignores. The two trainings of
step 4 use about 370 MB and 650 MB of memory.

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

This fetches six treebanks: UD Portuguese-Bosque, -Porttinari, -PetroGold,
-PortJur, -DANTEStocks and -Alienista, from UD release r2.19:

```sh
bosque=$(bash scripts/corpus/download_udtreebank.sh -l pt-bosque -o data/portuguese)
porttinari=$(bash scripts/corpus/download_udtreebank.sh -l pt -o data/portuguese)
petrogold=$(bash scripts/corpus/download_udtreebank.sh -l pt-petrogold -o data/portuguese)
portjur=$(bash scripts/corpus/download_udtreebank.sh -l pt-portjur -o data/portuguese)
dantestocks=$(bash scripts/corpus/download_udtreebank.sh -l pt-dantestocks -o data/portuguese)
alienista=$(bash scripts/corpus/download_udtreebank.sh -l pt-alienista -o data/portuguese)
```

### 3. Make the Corpus

The corpus is the train splits of the six treebanks. The `awk` command keeps
only the sentences of Bosque that are from Folha de S. Paulo (see [License of
the Training Data](#license-of-the-training-data)). [`litsea corpus
augment`](../litsea-cli/corpus.md#corpus-augment) adds sentences for titles and
initials and with short names at the end, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins
some of the sentences into one line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$bosque" > data/portuguese/bosque_folha.conllu
litsea corpus convert data/portuguese/bosque_folha.conllu "$porttinari" "$petrogold" "$portjur" \
  "$dantestocks" "$alienista" data/portuguese/converted.tsv
litsea corpus augment -l portuguese data/portuguese/converted.tsv data/portuguese/augmented.tsv
litsea corpus join data/portuguese/augmented.tsv data/portuguese/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l portuguese --epochs 20 --tag-free data/portuguese/corpus.tsv data/portuguese/portuguese.model
litsea train -l portuguese --pos --epochs 20 --stage2-features full data/portuguese/corpus.tsv data/portuguese/portuguese_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Os alunos sentaram-se. A aula do Dr. Costa começou." | litsea segment data/portuguese/portuguese.model
echo "Vou comprá-lo amanhã no mercado do bairro." | litsea segment data/portuguese/portuguese_pos.model
```

## License of the Training Data

UD Portuguese-Bosque, -PetroGold, -PortJur and -Alienista are licensed under
CC BY-SA 4.0, and -Porttinari and -DANTEStocks under CC BY 4.0. What is known
of the rights to the texts themselves differs from one to the other, so the
PÚBLICO sentences are not in the training data, and only the test split of
Alienista, a novella by Machado de Assis (1839–1908), is in this repository.
See [License](../license.md#portuguese-training-data-cc-by-sa-40-and-cc-by-40).

## Example

```sh
echo "Os alunos sentaram-se. A aula do Dr. Costa começou." | litsea segment ./models/portuguese.model
# Os   alunos   sentaram -se .   A   aula   do   Dr.   Costa   começou .

echo "Vou comprá-lo amanhã no mercado do bairro." | litsea segment ./models/portuguese_pos.model
# Vou/AUX  /X comprá/VERB -lo/PRON  /X amanhã/NOUN  /X no/ADP  /X mercado/NOUN  /X do/ADP  /X bairro/NOUN ./PUNCT
```
