# Czech

Litsea supports Czech (čeština) word segmentation and POS tagging, trained on two
treebanks of Universal Dependencies r2.19 (issue #430). The language is
`Language::Czech`, named `czech` or, by its ISO 639-1 code, `cs`.

Czech is written with spaces between words, and a string between two spaces is one word,
but for its punctuation and numbers. There the Czech treebanks cut more than many others
do: an abbreviation and an ordinal lose their period (`např` `.`, `31` `.`), and a letter is
cut from the digit next to it (`F` `1`, `53` `letý`).

| Treebank | Text | Used | Sentences | Words |
|----------|------|------|----------:|------:|
| UD Czech-CAC | Newspapers, administrative and scientific texts of the 1970s and 1980s | Train split without [1,403 sentences](#numbers-that-the-treebank-lacks) | 22,075 | 437,896 |
| UD Czech-PUD | News and Wikipedia, translated into Czech, mostly from English | The 500 sentences from the news | 500 | 9,038 |

## What Is a Word

- A **period** is always a word of its own: `např` `.` (for example), `31` `.` `října` (31
  October), `J` `.` `Novák`, `s` `.` `r` `.` `o` `.` (Ltd.)
- So is a **hyphen**, with a word on each side of it: `je` `-` `li` (if it is), `Rakousko` `-`
  `Uhersko` (Austria-Hungary). `e-mail` is one word.
- A **letter next to a digit** starts a new word: `53` `letý` (53-year-old), `F` `1`, `CO` `2`,
  `5` `kg`. `km²` is one word, and `km2` is `km` and `2`.
- A **number** is one word with its decimals and its thousands, also with a space inside:
  `3,5`, `25 000`. The numbers of a range, a score, a time or a fraction and the mark between
  them are three: `1998` `–` `2005`, `6` `:` `2`, `23` `:` `45`, `3` `/` `4`. A percent sign is a
  word of its own.
- **`aby`** (so that), **`kdyby`** (if) and their forms (`abych`, `kdybychom`) are one word,
  tagged `SCONJ`. The treebanks have two for them, `aby` and `by`, which do not spell the
  form.

Only 792 of the 413,325 strings between two spaces in the train split of UD Czech-CAC have more than one
word, not counting marks. Most of them have the `li` of `je-li`.

## Numbers That the Treebank Lacks

UD Czech-CAC comes from a corpus whose first version left out all punctuation, the numbers in
digits and some of the units. The punctuation was put back later, but the numbers could not be.
In the train split (23,478 sentences), `#` stands for each number, 4,707 times, and `*` for units,
initials and some other things, 3,479 times. No word has a digit. The spaces around some of the
marks are wrong too: `je- li`, `" slovo "`.

`litsea corpus convert -l czech` puts the spaces where they belong. `litsea corpus augment -l
czech` then writes something that fits the words around it for each `#` and `*`:

| In the treebank | What is written |
|-----------------|-----------------|
| `v roce #` (in the year #) | A year: `v roce 1968` |
| `# května`, `# sjezd` | An ordinal: `12. května` (12 May), `14. sjezd`, `XIV. sjezd` |
| `od # do # května` | An ordinal for both: `od 5. do 12. května` |
| Any other `#` | An integer, a decimal, a number with thousands or a time: `35`, `7,5`, `25 000`, `8.30` |
| `# *` | The number and a unit: `35 %`, `120 km` |
| `* Novák` | An initial: `J. Novák` |

Where nothing tells what a `*` stands for, or where it is a mark between two numbers (`# * #`), the
sentence is left out: 1,403 sentences. These are scores of POS models trained on UD Czech-CAC
alone, without typeset text and without copies that have no diacritics, Word F1 and Tagged Word F1
(see [How the Settings Were Chosen](#how-the-settings-were-chosen) for the data):

| Trained on | News of UD Czech-PUD | CAC, dev split |
|------------|---------------------:|---------------:|
| CAC as it is | 98.89% / 93.59% | 99.59% / 97.14% |
| CAC with numbers, and with the sentences of the next section | 99.96% / 95.57% | 99.97% / 98.27% |

The dev split has its numbers put back in the same way.

## Abbreviations and Other Added Sentences

CAC writes nearly every abbreviation out. `litsea corpus augment -l czech` therefore makes
5,040 sentences from those of the treebank (`--attached-words`):

- 40 for each of 42 abbreviations and units, in the place of a word that it stands for: `např.`
  for `například`, `č.` for `číslo`, `mil.` for `milion`, `km` for `kilometrů`
- 3,360 with titles (`Dr. Karel Novák`), initials, Roman numerals (`Karel IV.`), names with
  digits (`F1`, `T-34`), with an apostrophe (`O’Connor`) or with a capital letter inside
  (`YouTube`), legal forms (`s. r. o.`), adjectives after a number (`53letý`), ranges and scores
  (`1918–1938`, `6:2`), units (`50 km/h`, `5%`), eras (`510 př. n. l.`), `apod.` at the end,
  `e-mail`, and words in quotation marks or brackets

Some of them are cut off before or after the place, as in a heading, and some have no space
where one belongs (`J.Novák`, `5.května`, `č.5`).

These are the shares of the places that are cut as [above](#what-is-a-word) in 98,799
paragraphs of the Czech Wikipedia, by segmentation models, as means over three seeds of the
random choices in the corpus. "As it is" is a model trained on CAC with its `#` and `*`. The
other two are trained on the corpus of the bundled model without these sentences, and with them:

| Place | Number | As it is | Without | With |
|-------|-------:|---------:|--------:|-----:|
| `31. října` (a day before a month) | 14,773 | 95.5% | 99.9% | 99.9% |
| `je-li` | 969 | 99.1% | 100.0% | 100.0% |
| `Rakousko-Uhersko` (two words with a hyphen) | 10,487 | 97.4% | 99.2% | 99.5% |
| `3,5` | 6,988 | 1.2% | 99.9% | 99.98% |
| `25 000` | 5,725 | 0.0% | 99.7% | 99.7% |
| `1998–2005` (also with `-`) | 5,932 | 0.0% | 87.0% | 99.99% |
| `6:2` | 1,821 | 29.2% | 0.5% | 99.5% |
| `53letý` | 350 | 0.0% | 20.4% | 100.0% |
| `F1` (`CO2`, `D1`) | 2,847 | 0.3% | 12.9% | 99.95% |
| `T-34` | 861 | 37.4% | 97.3% | 100.0% |
| `km²` (one word) | 943 | 84.0% | 84.2% | 100.0% |
| `5kg` (without a space) | 563 | 61.2% | 75.1% | 99.2% |
| `např.` (and 25 others) | 18,850 | 96.4% | 100.0% | 100.0% |
| `př. n. l.` | 1,772 | 90.8% | 99.9% | 100.0% |
| `J. Novák` | 3,557 | 98.7% | 100.0% | 100.0% |
| `O’Connor` | 107 | 8.4% | 50.5% | 100.0% |
| `Sotheby’s` | 434 | 61.4% | 97.5% | 99.9% |
| `YouTube` (one word) | 1,475 | 59.8% | 97.9% | 100.0% |
| `e-mail` (one word) | 99 | 19.5% | 31.0% | 100.0% |
| `„slovo“` | 5,197 | 70.2% | 99.7% | 99.8% |

The tags are those of the treebanks: `např.` is `PART`, `tzv.` (so-called) `ADJ`, `mil.`
(million) `NUM` and `Dr.` `NOUN`.

## Typography

The training data has `"` for every quotation mark, and `-` for every dash. `litsea corpus
augment -l czech` rewrites half of the sentences that have something to rewrite, each in one of
five styles:

| Style | Quotation marks | Dash | |
|-------|-----------------|------|-|
| `low` | `„` `“` | `–` | |
| `nbsp` | `„` `“` | `–` | A no-break space (U+00A0) after a word of one letter (`v roce`), after the period of an abbreviation or an ordinal, before a unit, and inside a number |
| `angle` | `»` `«` | `–` | |
| `single` | `‚` `‘` | `–` | |
| `curly` | `“` `”` | `—` | |

Between two numbers, every style writes `–`.

The segmenter has no rewriting of its own for Czech. As for every language, it scores text in
Unicode NFC, and the words it returns have the characters of the text.

## Text without Diacritics

Czech is often typed without its diacritics, `prilis zlutoucky kun` for `příliš žluťoučký kůň`.
`litsea corpus augment -l czech` adds each sentence again in this form (`--without-diacritics`).
Tagged Word F1 of POS models trained without these copies and with them:

| Text | Without | With |
|------|--------:|-----:|
| News | 95.82% | 95.62% |
| News, without diacritics | 78.60% | 94.21% |
| CAC, dev split | 98.28% | 98.02% |
| CAC, dev split, without diacritics | 79.05% | 96.58% |

They make the POS model 9.0 MB instead of 5.0 MB. Word F1 is the same with them.

## Errors That Are Left

- **Words that CAC does not have**: 16% of the words in the news of UD Czech-PUD are not in its
  train split, and 73% of the wrong tags there are on them, above all common nouns taken for
  names and names taken for common nouns.
- **Verbs in the first person singular**: 469 of the 37,515 verbs in CAC. `Pracuju doma` (I work
  at home) and `Jdu domů` (I go home) have `Pracuju` and `Jdu` as `NOUN`.
- **`všechno`** (everything), **`více`** (more) and their forms have one tag in CAC (`PRON` and
  `ADV`) and mostly another in PUD (`DET`).
- **A verb with an apostrophe**, as in poems, is cut: `musil’s` is `musil`, `’` and `s`, as in
  `Sotheby’s`.
- **Web addresses** are cut at each of their marks: `www` `.` `example` `.` `cz`. So is `C++`.
- **A date in digits** such as `1.5.2010` and a phone number such as `602 123 456` are one word
  each, as a number is.
- **`kW` at the end of a line** without a period is cut into `k` and `W` by `czech_pos.model`, as
  in `Výkon 1000 kW` (output 1000 kW). Before a word or a period it is one word.

A [user dictionary](#user-dictionary) keeps words such as `CO2` or `C++` whole.

## Character Types

Czech has the seven codes of French (`latin_char_type_id`), and an eighth, `D`, for the small
letters with a diacritic: `á`, `č`, `ď`, `é`, `ě`, `í`, `ň`, `ó`, `ř`, `š`, `ť`, `ú`, `ů`, `ý`
and `ž`. It tells the text with diacritics from the text without, since the models are trained
on both. It raised the Tagged Word F1 on the dev split of CAC from 97.90% to 98.02% and that on
UD Czech-Poetry from 88.70% to 88.93%. On news it lowered the score by 0.12 points (±0.06), and
on text without diacritics it made no difference beyond the noise. Capital letters with a
diacritic (`Č`) are `U`, and letters of other languages (`ö`) are as in French.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies
where it starts and ends at a space or a mark, as in English. It joins what the models cut: with
`CO2`, `F1`, `T-34`, `53letý`, `např.` and `Univerzita Karlova` registered, each is one word.

The hyphen is a mark, so a registered name is also found inside a compound: with `Uhersko`
registered, it is a word in `Rakousko-Uhersko`. Register the compound too: the longest word that
fits is used. A digit is not a mark. `letý` alone does not apply in `53letý`, which stays as the
model cuts it.

## How the Settings Were Chosen

The settings were chosen on sentences that the models had not been trained on:

- the news of UD Czech-PUD, 500 sentences, 9,038 words. The models that scored a fifth of
  them were trained on CAC and the other four fifths
- the dev split of UD Czech-CAC, 585 sentences, with its numbers put back
- both of them without their diacritics
- UD Czech-CzeSL (sentences of learners of Czech) and UD Czech-Poetry (poems of the 19th
  century), which are not used for training

Paragraphs of the Czech Wikipedia were used as well. No setting was chosen on the test split of
CAC or on the Wikipedia half of PUD. The scores are means over ten models: five folds of the
news, each with two seeds of the random choices in the corpus. "±" is the standard error of the
difference.

### Segmentation

Every setting gave the same scores, a Word F1 of 99.96% on the news and 99.97% on the dev split
of CAC, at 5, 10 and 20 epochs. The templates were compared on 6,000 paragraphs of the Czech
Wikipedia, against a rule that cuts as [above](#what-is-a-word). It makes 778,757 cuts, and the
models miss about one in ten thousand:

| Templates | Missed | Size |
|-----------|-------:|-----:|
| **Base** | 81 | 51 KB |
| `TW` | 79 | 96 KB |
| `WC` | 79 | 62 KB |
| `QW` | 82 | 92 KB |
| `WD1` | 82 | 55 KB |
| `KW1` and `KW2` | 77 | 1.2 MB |

The rows differ less than the ten models of one row do, which miss between 65 and 102 with the
base templates. Czech uses those alone, which make the smallest model.

### POS Tagging

Tagged Word F1:

| Stage-2 features | Epochs | News | News, without diacritics | CAC, dev split | Size |
|------------------|-------:|-----:|-------------------------:|---------------:|-----:|
| `fast` | 10 | 95.00% | 93.53% | 97.33% | 9.0 MB |
| `balanced` | 10 | 95.03% | 93.52% | 97.60% | 8.8 MB |
| `full` | 5 | 95.59% | 94.22% | 98.01% | 8.4 MB |
| **`full`** | **10** | 95.62% | 94.21% | 98.02% | 9.0 MB |
| `full` | 20 | 95.62% | 94.21% | 98.04% | 9.6 MB |

`full` scored 0.59 points (±0.07) above `balanced` on the news, and 0.42 points
(±0.02) on CAC. The templates tried for segmentation changed these scores by less than
0.01 points.

### Treebanks and Added Sentences

Tagged Word F1 of the POS model with one thing changed:

| Changed | News | News, without diacritics | CAC, dev split |
|---------|-----:|-------------------------:|---------------:|
| **Nothing** | 95.62% | 94.21% | 98.02% |
| Without the news of UD Czech-PUD | 95.39% (−0.23 ±0.04) | 94.02% (−0.19 ±0.05) | 98.00% (−0.03 ±0.01) |
| Without the [added sentences](#abbreviations-and-other-added-sentences) | 95.54% (−0.08 ±0.11) | 94.10% (−0.10 ±0.11) | 97.99% (−0.03 ±0.02) |
| Without [typeset](#typography) text | 95.56% (−0.06 ±0.08) | 94.21% (+0.00 ±0.09) | 97.99% (−0.03 ±0.02) |
| With the train split of UD Czech-CLTT (laws) as well | 95.64% (+0.02 ±0.03) | 94.24% (+0.03 ±0.03) | 98.07% (+0.04 ±0.02) |
| With UD Czech-CzeSL as well | 95.53% (−0.09 ±0.06) | 94.19% (−0.02 ±0.04) | 98.06% (+0.04 ±0.01) |
| With UD Czech-Poetry as well | 95.67% (+0.05 ±0.05) | 94.22% (+0.01 ±0.05) | 98.01% (−0.01 ±0.01) |

The news of UD Czech-PUD raise the score there by more than four times the standard error. The
added sentences and the typeset text change these scores by less than 0.2 points, on the news by
less than the standard error. They are for what the scored sentences have little of, such as the
forms in the [table above](#abbreviations-and-other-added-sentences). Without the added sentences,
the Word F1 of segmentation models on the news is 99.82% instead of 99.96%.

Each of the three other treebanks changes the scores by less than 0.1 points. They are not used.

## Running Text

How the bundled models cut paragraphs of the Czech Wikipedia that were not used to choose the
settings (78,983 paragraphs). The places are found with patterns in the text itself, and
were not checked by hand:

| Place | Number | `czech.model` | `czech_pos.model` |
|-------|-------:|--------------:|------------------:|
| `slovo. Další`: the period of a sentence end inside a paragraph | 122,054 | 99.99% | 99.99% |
| `31. října`: a day before a month | 18,126 | 99.9% | 99.9% |
| `je-li` | 190 | 100.0% | 100.0% |
| `Rakousko-Uhersko`: two words with a hyphen | 10,575 | 99.8% | 99.8% |
| `aby`, `kdyby` and their forms: one word | 3,616 | 100.0% | 100.0% |
| `3,5`: one word | 4,636 | 99.98% | 100.0% |
| `25 000`: one word | 3,297 | 99.5% | 99.97% |
| `1998–2005`, also with `-` | 7,789 | 100.0% | 100.0% |
| `6:2` | 1,801 | 99.4% | 99.3% |
| `53letý` | 514 | 99.8% | 99.8% |
| `F1`, `CO2` | 2,386 | 100.0% | 100.0% |
| `T-34` | 1,595 | 100.0% | 100.0% |
| `km/h` | 248 | 100.0% | 100.0% |
| `km²`: one word | 719 | 100.0% | 100.0% |
| `5kg`, `5%`: without a space | 525 | 97.7% | 97.7% |
| `např.` and 25 other abbreviations | 8,697 | 100.0% | 100.0% |
| `př. n. l.` | 457 | 100.0% | 100.0% |
| `J. Novák` | 2,849 | 100.0% | 100.0% |
| `J.Novák` | 42 | 100.0% | 100.0% |
| `O’Connor` | 108 | 100.0% | 100.0% |
| `Sotheby’s` | 533 | 100.0% | 100.0% |
| `YouTube`: one word | 2,133 | 100.0% | 100.0% |
| `e-mail`: one word | 81 | 100.0% | 100.0% |
| `„slovo“` | 2,108 | 99.8% | 99.8% |
| `slovo…` | 94 | 100.0% | 100.0% |

## Pre-trained Models

Both models are trained on the train split of UD Czech-CAC with its numbers put back, and on the
news of UD Czech-PUD, with the sentences [above](#abbreviations-and-other-added-sentences) and
each sentence of CAC again without diacritics (54,346 sentences, some of them joined into
40,965 lines). They are scored with `litsea evaluate`, space tokens excluded from scoring.
"Rule" splits without a model: at spaces, around each punctuation or symbol character and between
a letter and a digit, but not inside a number with decimals or thousands. "Joined" is the Word F1
of `czech.model` with up to five sentences per line.

| Test data | Sentences | Rule | `czech.model` Word F1 | Joined | `czech_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| PUD (Wikipedia) | 500 | 99.83% | 99.83% | 99.83% | 99.83% | 95.11% |
| CAC, test split, the sentences without `#` and `*` | 575 | 100.00% | 100.00% | 100.00% | 100.00% | 97.14% |

The file in `resources/eval/` (`czech_pud_wiki_test.tsv`) has the 500 sentences of UD Czech-PUD
that are from Wikipedia. The test split of CAC is not in this repository, since its newspaper
texts name private persons. These commands rebuild the sentences of it that have no `#` or `*`,
and score the models on them:

```sh
cac=$(bash scripts/corpus/download_udtreebank.sh -l cs -o /tmp)
litsea corpus convert -l czech "${cac%-train.conllu}-test.conllu" /tmp/czech_cac_all.tsv
awk '!/(^|\t)[#*]\//' /tmp/czech_cac_all.tsv > /tmp/czech_cac_test.tsv
litsea evaluate models/czech.model /tmp/czech_cac_test.tsv
litsea evaluate models/czech_pos.model /tmp/czech_cac_test.tsv
```

### czech.model

- **Training corpus**: the train split of UD Czech-CAC, with numbers and units for its `#` and `*`,
  half of the sentences with something to rewrite in a typeset style, sentences added for
  abbreviations and the like, each sentence again without diacritics, and the news of UD
  Czech-PUD, some sentences joined (40,965 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates, 10 epochs of Averaged Perceptron
  training, collapsed to one weight per feature, not pruned (1,957 features) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.83% on the Wikipedia sentences of PUD (precision 99.75%, recall
  99.91%), 100.00% on the test split of CAC
- **Boundary F1 (held-out)**: 99.92% on PUD, 100.00% on CAC
- **File size**: ~52 KB

### czech_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 10 epochs
- **Word F1 (held-out)**: 99.83% on the Wikipedia sentences of PUD, 100.00% on the test
  split of CAC
- **Tagged Word F1 (held-out)**: 95.11% on PUD, 97.14% on CAC
- **File size**: ~9.1 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#czech_posmodel)

## Build the Models

These steps make `czech.model` and `czech_pos.model` from the treebanks, the same files as the
bundled ones. Paste the commands into one shell, from the top: later ones use the variables that
earlier ones set. All the files they make go to `data/czech`, which git ignores. The two trainings
of step 4 use about 690 MB and 1.3 GB of memory.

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
cac=$(bash scripts/corpus/download_udtreebank.sh -l cs -o data/czech)
pud=$(bash scripts/corpus/download_udtreebank.sh -l cs-pud -o data/czech)
```

### 3. Make the Corpora

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) puts the spaces of CAC in their
places. [`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) writes numbers and
units, rewrites some of the sentences in a typeset style, and adds others. The `awk` command keeps
the news of PUD. [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins some of the
sentences of each corpus into one line:

```sh
litsea corpus convert -l czech "$cac" data/czech/cac.tsv
litsea corpus augment -l czech data/czech/cac.tsv data/czech/augmented.tsv
litsea corpus join data/czech/augmented.tsv data/czech/corpus1.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = n/' "$pud" > data/czech/pud_news.conllu
litsea corpus convert -l czech data/czech/pud_news.conllu data/czech/pud_news.tsv
litsea corpus join data/czech/pud_news.tsv data/czech/corpus2.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l czech --epochs 10 --tag-free data/czech/corpus1.tsv data/czech/corpus2.tsv data/czech/czech.model
litsea train -l czech --pos --epochs 10 --stage2-features full data/czech/corpus1.tsv data/czech/corpus2.tsv data/czech/czech_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment data/czech/czech.model
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment data/czech/czech_pos.model
```

## License of the Training Data

UD Czech-CAC and UD Czech-PUD are licensed under CC BY-SA 4.0. The Czech Academic Corpus, which UD
Czech-CAC was converted from, was distributed before under a license for research only. See
[License](../license.md#czech-training-data-cc-by-sa-40) for the difference, and for what is not
known about the rights to the texts.

## Example

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech.model
# Dne   31 .   října   přijel   dr .   Novák ,   je - li   to   pravda .

echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech_pos.model
# Dne/NOUN  /X 31/NUM ./PUNCT  /X října/NOUN  /X přijel/VERB  /X dr/NOUN ./PUNCT  /X Novák/PROPN ,/PUNCT  /X je/AUX -/PUNCT li/PART  /X to/DET  /X pravda/NOUN ./PUNCT
```
