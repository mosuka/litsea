# Polish

Litsea supports Polish word segmentation and POS tagging, trained on NKJP1M-SGJP, the part of the
National Corpus of Polish that was tagged by hand (issue #464). The language is `Language::Polish`, named
`polish` or, by its ISO 639-1 code, `pl`.

Polish is written with spaces between words. Splitting at spaces and punctuation finds 98.6% of the words in
news. What a space does not show is the ending of a verb, which is a word of its own: `zrobiłem` (I did) is
`zrobił` and `em`, while `oddziałem` (by a department), with the same last letters, is one word. Besides
these, the models add the tags.

| Data | Text | Words | Use |
|------|------|------:|-----|
| [NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP), version of March 1, 2026 | Samples of books, newspapers, magazines, speech and the web | 1,127,076 | Training |
| The same, 194 of its 3,889 texts | The same | 70,480 | Test |
| UD Polish-PUD r2.19, news | 500 sentences | 8,820 | Choice of the settings |
| UD Polish-PUD r2.19, Wikipedia | 500 sentences | 9,563 | Test, in `resources/eval/` |

Universal Dependencies has two larger treebanks of modern Polish. UD Polish-PDB is licensed for non-commercial
use only and UD Polish-LFG under the GNU GPL, so neither is used. UD Polish-MPDT has text of the 17th and 18th
centuries.

## What Is a Word

The words are those of NKJP1M-SGJP, which UD Polish-PUD also has but for times:

- The **ending for the person** of a verb in the past tense is a word: `zrobił` `em` (I did, said by a man),
  `zrobiła` `m` (the same, said by a woman), `zrobili` `śmy` (we did). So is the same ending after another word:
  `gdyby` `m` (if I), `że` `ś` (that you).
- **`by`** after a verb is a word: `był` `by` (would be), `chciał` `by` `m` (I would like).
- **Other short endings** stay in their word: `doń` (to him), `cóż` (what).
- A **hyphen** is a word between two words that stand on their own, and is not one in a name or a number with
  letters: `Kowalska` `-` `Nowak`, `klub` `-` `kawiarnia` (a club and café), but `F-16`, `al-Bahari`.
- The **period** of an abbreviation is a word, as at the end of a sentence: `np` `.` (for example), `ul` `.`
  (street). The periods inside one belong to it: `n.e` `.` (AD). Three periods in a row are one word.
- A **number** is one word with its decimals: `2,5`. With a space before the thousands it is two words:
  `12` `500`.
- A **time**, a **date** and a **range** are cut at their marks: `12` `:` `30`, `15` `.` `03` `.` `2010`,
  `1939` `–` `1945`.

## Tags

NKJP1M-SGJP has a tag set of its own, which is also in the fifth column of the UD treebanks of Polish.
`scripts/corpus/corpus_nkjp.py` turns it into the 17 tags of UD by rules. On the news of PUD, the rules give
99.42% of the words the tag of the treebank. Where the two differ in the tag of the same use, the corpus gets
that of PUD:

| Words | Tag |
|-------|-----|
| The ending of a verb, `by`, and all forms of `być` (to be) | `AUX` |
| `zostać` with a passive participle (was elected) | `AUX` |
| `zostać` without one (become, remain) | `VERB` |
| A passive or an active participle: `wybrany`, `idący` | `ADJ` |
| `jako` (as), `niż` (than), `gdy` (when) | `SCONJ` |
| `jednak` (however) | `PART` |
| `kilka` (a few), `wiele` (many) | `DET` |
| A number in digits | `NUM` |
| A Roman numeral | `ADJ` |

UD Polish-PUD has `ADJ` for the number of a year or a day. `litsea corpus convert -l polish` gives it `NUM`, as
in the training data.

## Added Sentences

[`litsea corpus augment -l polish`](../litsea-cli/corpus.md#corpus-augment) changes and adds what the corpus
has too rarely.

### Verbs with an ending, and words that look like one

NKJP1M-SGJP has `oddziałem` twice, and a model trained on it alone cut it. It has most of such words in other
forms, which tell how this one is written. So pieces of its sentences are added with these words in the place of
others:

| Words | Made of | Number of words |
|-------|---------|------------------|
| Nouns in `-łem`, `-lem`, `-liści` and `-liście` | `oddziału` gives `oddziałem`, `specjalistów` gives `specjaliści` | One word |
| Verbs in the present tense in `-łam` and `-lam` | `działają` (they act), `działasz` (you act) or `działamy` (we act) gives `działam` (I act) | One word |
| Words in `-las`, `-łas` and `-les` | `atlas`, `Charles`, as the corpus has them: text without diacritics has `bylas` for `byłaś` (you were) | One word |
| Verbs in the past tense | `usiadł` gives `usiadłem` (I sat down) and `usiadłeś` (you sat down), `była` gives `byłam` and `byłaś`, `byli` gives `byliście` | Two words |
| Other words with an ending | `żebyś`, `powinniście`, as the corpus has them, and with a capital letter | Two words or more |

Each kind needs the others. With the nouns alone, models left `usiadłem` whole, like `kowadłem` (with an anvil). With
the verbs in the past tense as well, they still cut `działam`.

To count both errors, the words of the Polish Wikipedia, 1.7 million in 31,291 paragraphs, were looked up in the
SGJP dictionary. It was only used for counting. Nothing of it is in the models. The Wikipedia has few verbs with
an ending, so the forms that SGJP has of the words in these paragraphs were put in eight short sentences, too:
101,575 verbs with an ending, and 1,970 words that only end like one. Each counts as often as its word is in
the text, in any form. Means of two orders of the training data, segmentation models:

| Templates | Added sentences | Words of the text cut wrongly | Verbs with an ending cut | Those in `-ście` cut | Words that end like one left whole | Model size |
|-----------|-----------------|------------------------------:|-------------------------:|---------------------:|-----------------------------------:|-----------:|
| `TW` | No | 761 | 97.4% | 49.8% | 88.2% | 0.40 MB |
| `TW` | Yes | 872 | 97.5% | 99.7% | 91.4% | 0.49 MB |
| `TW` and `WD1` | No | 474 | 97.6% | 51.5% | 90.8% | 0.52 MB |
| **`TW` and `WD1`** | **Yes** | **313** | **99.8%** | **99.8%** | **98.5%** | **0.96 MB** |

Without diacritics, the models with both cut 99.3% of the verbs with an ending, and leave 99.0% of the others whole. `WD1`
lets the model see a whole word (see [Feature
Extraction](../algorithm/feature-extraction.md#language-specific-features)).

### Hyphens, units, years, other scripts and numbers

- **Words with a hyphen**: two names (three words), `F-16` and `al-Bahari` (one word), two acronyms, two nouns, and
  keys such as `C-dur`.
- **Units** with a small digit: `12 km²`, `3,5 W/m²`.
- **Years** of an era: `44 r. p.n.e.` (44 BC), `120 n.e.` (AD 120).
- **Words of other scripts**: `Сергей`, `Δημήτρης`, made of letters in no order. They stay one word.
- **Numbers**: 0.4 of the integers of up to four digits get decimals or a space and the thousands, or become a
  range, a time or a date.
- **No-break spaces** in 0.1 of the lines, after a word of one letter, a number and a period: `w Warszawie`.

### Capital letters

NKJP1M-SGJP has hardly any line in capital letters. There are pieces of sentences now with a word with an ending,
with one that looks like it, and with a word that ends like an ending (`COŚ`, something). Of the 20,000 most frequent
strings of letters in the training data, 272 are two words or more. Of these in capital letters, with nothing else in
the line (`MIAŁEM`, I had), segmentation models cut 6% without the added sentences and 92% with them. Of the
19,728 others, 99.9% stay whole.

### Text without diacritics

Polish is often typed without `ą`, `ł` and the like. Every line with such a letter is in the corpus a second time
without them. Tagged Word F1 on the news of PUD as they are, and with these letters replaced:

| Copies in the training data | As they are | Without diacritics | Model size |
|-----------------------------|------------:|-------------------:|-----------:|
| None | 96.07% | 82.50% | 10.4 MB |
| Of a quarter of the lines | 96.10% | 94.24% | 12.3 MB |
| Of half of the lines | 96.09% | 95.15% | 13.3 MB |
| **Of every line** | **96.18%** | **95.82%** | **14.8 MB** |

These numbers are of one model each, before the other sentences were added.

## Errors That Are Left

- **Words that the training data does not have** are 8.6% of the words in the news of PUD. 14% of them get a wrong
  tag, and 3% of the others.
- **`być`** (to be) is always `AUX`. NKJP1M-SGJP has one tag for it, while PUD has `VERB` where it means that
  something is there: `W domu jest kot` (there is a cat in the house). That is every tenth of the wrong tags on the
  news. The next ones are between nouns, adjectives and names.
- **Whole words cut like a verb with an ending**: nouns in `-liści` that the training data has in no form, `ideali` `ści`
  for `idealiści` (idealists), verbs in the present tense that it hardly has, `rozsyła` `m` for `rozsyłam` (I send out),
  and foreign names, `Julien` `em` and `Dougla` `s`. In 2.4 million words of the Wikipedia that the settings were not
  chosen on, `polish.model` cut 494 words wrongly, and `polish_pos.model` 495 (before issue #591; the present models
  cut 0.03% of the words of such text in another way). About half of these end in `-s`, which
  is how the ending `-ś` is written in text without diacritics. Of the forms in SGJP of the words there, both
  cut at least 99.8% of the verbs with an ending, and leave 98.8% of the words that end like one whole. A [user
  dictionary](#user-dictionary) keeps a word whole.
- **Verbs with an ending in text without diacritics**: both models cut at least 98.5% of them, but `polish_pos.model`
  cuts only 89% of those in `-łaś` (`bylas`), and `polish.model` 96%.
- **A period before the thousands**: `1.500` is cut at it in 85 to 90% of the places. The corpus cuts `12.50` there,
  a time or the number of a section, and has more of these. With a space, `1 500` is two words everywhere.
- **Web and e-mail addresses** are cut at some of their marks: `https` `://example.pl/pomoc`, `k_lis` `@`
  `example.net`. `www.example.pl` is one word.
- **A verb in capital letters** keeps its ending in 8 to 11% of the cases where nothing else is in the line.

## Character Types

Polish uses the seven codes of French (`latin_char_type_id`): `ą`, `ł` and `ż` have the type of the lowercase
letters. See [French](french.md#character-types).

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies where it is
the whole string between two spaces or marks, as in English. So a noun that a model cuts stays whole if it is
registered, each form of it on its own: with `idealiści` in it, `To są idealiści` (they are idealists)
has three words. A registered verb such as `zrobiłem` becomes one word, too.
The hyphen is a mark: with `Nowak` registered, it is also found in `Kowalska-Nowak`.

## How the Settings Were Chosen

The settings were chosen on the news of PUD and on 788 paragraphs of NKJP1M-SGJP that were kept out of the
training data. Means of two orders of the training data, Tagged Word F1:

| Epochs | Stage-2 features | NKJP1M-SGJP | PUD, news | Model size |
|-------:|------------------|------------:|----------:|-----------:|
| **10** | **`full`** | **96.35%** | **95.97%** | **16.8 MB** |
| 5 | `full` | 96.30% | 95.88% | 15.5 MB |
| 20 | `full` | 96.37% | 96.01% | 17.8 MB |
| 10 | `balanced` | 95.59% | 95.18% | 16.4 MB |
| 10 | `fast` | 95.55% | 95.18% | 16.5 MB |

- **Without `--tag-free`**: the segmentation models of the other languages with spaces are trained with it, without
  the features that read the boundaries decided before. In Polish, such a model cut on one side of a hyphen
  only in about 610 places of the Wikipedia above (`Iwano-` `Frankiwsk`), and on one side of a slash in about 100.
  Without the option there was one at most. This takes 15% more instructions. The Word F1 differs by 0.02 points at most.
- **`KW1` and `KW2`** (known words, as for Hebrew) instead of `WD1` cut 826 words wrongly where `WD1` cut 313, most of
  them foreign names, and 97.8% of the verbs with an ending where `WD1` cut 99.8%. The model was 2.5 times as large.
- **`QW` and `WC`** changed the Tagged Word F1 by 0.05 points at most.
- **News of PUD in the training data**: half of them raised the Tagged Word F1 on the other half by 0.05 points
  at most. They are not used, so all training data are under CC BY 4.0.

## Pre-trained Models

Both models are trained on the sentences above. They are scored with `litsea evaluate`, space tokens excluded
from scoring. "Rule" splits without a model: at spaces, around each mark and between a letter and a digit, but
not at a period or a comma inside a number. "Joined" is the Word F1 of `polish.model` with up to five sentences
or paragraphs per line.

| Test data | Sentences | Rule | `polish.model` Word F1 | Joined | `polish_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| UD Polish-PUD, Wikipedia | 500 | 99.04% | 99.87% | 99.87% | 99.86% | 95.81% |
| NKJP1M-SGJP, texts held out (paragraphs) | 1,082 | 97.99% | 99.90% | 99.90% | 99.90% | 96.73% |

The file of the first row is `resources/eval/polish_pud_wiki_test.tsv`. None of its sentences is in the training
data. The second file has words and tags by the same hands as the training data, hence its better numbers. It is
not in this repository. Steps 2 and 3 of [Build the Models](#build-the-models) make it, and this scores a model
on it:

```sh
litsea evaluate models/polish_pos.model data/polish/nkjp_test.tsv
```

### polish.model

- **Training corpus**: NKJP1M-SGJP without 194 of its texts, with sentences added and a copy of each line
  without diacritics (110,674 lines, space-preserving TSV corpus)
- **Training options**: the base templates, `TW` and `WD1`, 20 epochs of Averaged Perceptron training, collapsed
  to one weight per feature, not tag-free, not pruned (31,952 features) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 99.87% on the Wikipedia sentences of PUD (precision 99.85%, recall 99.90%)
- **Boundary F1 (held-out)**: 99.94%
- **File size**: ~974 KB

### polish_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW` and `WD1`, 10 epochs
- **Word F1 (held-out)**: 99.86% on the Wikipedia sentences of PUD
- **Tagged Word F1 (held-out)**: 95.81%
- **File size**: ~17.3 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#polish_posmodel)

## Build the Models

These steps make `polish.model` and `polish_pos.model`, the same files as the bundled ones. Paste the commands into
one shell, from the top: later ones use the variables that earlier ones set. All the files they make go to
`data/polish`, which git ignores. The two trainings of step 4 use about 3.2 GB and 3.7 GB of memory.

### 1. Get Litsea

You need git, bash, Python 3 and [Rust](../getting-started/installation.md#prerequisites).
If you have done this for another language, skip it and go on in the directory
of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches the archive of NKJP1M-SGJP (56 MB) and checks that it is the one the models were trained on:

```sh
mkdir -p data/polish
nkjp=$(bash scripts/corpus/download_nkjp.sh -o data/polish)
```

### 3. Make the Corpus

The script gives the words the tags of UD and keeps one text of 20 apart.
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) adds the sentences [above](#added-sentences):

```sh
python3 scripts/corpus/corpus_nkjp.py --test data/polish/nkjp_test.tsv "$nkjp" data/polish/sentences.tsv
litsea corpus augment -l polish data/polish/sentences.tsv data/polish/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l polish --epochs 20 data/polish/corpus.tsv data/polish/polish.model
litsea train -l polish --pos --epochs 10 --stage2-features full data/polish/corpus.tsv data/polish/polish_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment data/polish/polish.model
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment data/polish/polish_pos.model
```

## License of the Training Data

NKJP1M-SGJP is licensed under CC BY 4.0. Its text is by many authors and publishers, and is not in this
repository. See [License](../license.md#polish-training-data-cc-by-40).

## Example

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish.model
# Kupił em   książkę   przed   oddziałem   banku   i   chciał by m   ją   przeczytać .

echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish_pos.model
# Kupił/VERB em/AUX  /X książkę/NOUN  /X przed/ADP  /X oddziałem/NOUN  /X banku/NOUN  /X i/CCONJ  /X chciał/VERB by/AUX m/AUX  /X ją/PRON  /X przeczytać/VERB ./PUNCT
```
