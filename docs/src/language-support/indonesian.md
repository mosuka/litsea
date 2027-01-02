# Indonesian

Litsea supports Indonesian (Bahasa Indonesia) word segmentation and POS
tagging, trained on three treebanks of Universal Dependencies r2.19
(issue #444). The language is `Language::Indonesian`, named `indonesian` or, by
its ISO 639-1 code, `id`.

Indonesian is written with spaces between words, so most boundaries are given.
The model decides the others: around punctuation, and inside the strings that
are two words, such as `rumahnya` (his house), which is `rumah` and `nya`.

| Treebank | Text | Train sentences | Train words |
|----------|------|----------------:|------------:|
| UD Indonesian-GSD, the train split | Mostly like Wikipedia | 4,482 | 97,602 |
| UD Indonesian-CSUI, the train split | News, mostly on the economy | 656 | 18,222 |
| UD Indonesian-PUD, the news | News, translated | 500 | 9,416 |

## What Is a Word

The models follow the treebanks:

- A **pronoun attached to a word** is a word of its own: `rumahnya` is `rumah`
  and `nya` (his, her, the), `ibumu` is `ibu` and `mu` (your), and `ku` (my) is
  cut in the same way.
- `Nya` **with a capital**, which stands for God, is cut in the same way: `kepadaNya` is
  `kepada` and `Nya`. For this word, the model decides in front of a [capital inside a
  word](overview.md#capitals-inside-a-word); `YouTube` is one word all the same.
- So are the **particles** `lah`, `kah` and `pun`: `Apakah` is `Apa` and `kah`,
  `Itulah` is `Itu` and `lah`.
- `ku` (I) and `kau` (you) **before a verb** are words too: `kukatakan` (I say)
  is `ku` and `katakan`.
- **Prefixes and suffixes** stay in their word: `membeli`, `diadakan`,
  `penjualan`, `ke-2`, `1990-an`.
- A **word written twice** is one word (`anak-anak`), and so is a compound with
  a hyphen (`pro-Beijing`, `Asia-Afrika`).
- A **range** is three words (`2008-2012`, `Januari-September`), and a slash is a
  word of its own (`17/8/1945`).
- A **number** is one word with its separators: `50.000`, `7,3`. The percent sign
  after it is another, and so is the currency before it (`Rp50.000`).
- `biasanya`, `akhirnya`, `misalnya`, `maupun` and `walaupun` are mostly whole.

The treebanks do not agree on some words, and neither do the models: in the
training data, `lainnya` is one word in 66 places and two in 8, `adanya` in 29
and 14, and `meskipun` in 33 and 5.

`nya` is a pronoun (`PRON`) in 1,507 places of the training data and an article
(`DET`) in 351.

## Words That Meet Without a Space

In the training data, 2,248 words start right after a letter of the word before:
1,825 `nya`, 221 `kah`, 86 `lah`, 44 `pun`, 34 `mu`, 30 `ku`, 6 verbs after `ku`
or `kau`, and 2 others.

The usual templates read three characters to each side of a gap, which are not
enough here: the `ku` of `rumahku` is a word, and that of `buku` (book) is not.
So Indonesian has the template `WD1`, made for Persian, which reads the whole
string between two spaces or marks and the place of the gap in it (see [Feature
Extraction](../algorithm/feature-extraction.md#language-specific-features)).

News and encyclopedia articles have few words of the first and the second
person. `litsea corpus augment -l indonesian` therefore adds copies of sentences
of the corpus with one word changed, 60 of each kind (`--attached-words`):

| Added | Made from |
|-------|-----------|
| `rumahku`, `rumahmu` | `nya` after a noun or a preposition (`rumahnya`) |
| `kulihat`, `kaulihat` (I see, you see) | The `di` of a passive verb (`dilihat`, is seen) |
| `datanglah` | A verb, an adjective or an adverb, or `nya`, before a space |

What they bring was measured on the first five chapters of the novel *Azab dan
Sengsara* (1920), against a list, made by hand, of the words that only look like
one with an attached word, such as `buku` and `adalah`. These are places that are
cut, for segmentation models trained without the held-out sentences
[below](#how-the-settings-were-chosen), as means over three seeds:

| Attached word | Places | Without the sentences | With them |
|---------------|-------:|----------------------:|----------:|
| `nya` | 1,827 | 97.2% | 97.0% |
| `lah` | 743 | 74.8% | 80.0% |
| `kah` | 173 | 96.5% | 96.5% |
| `ku` (my) | 230 | 60.0% | 80.1% |
| `mu` | 73 | 74.4% | 90.4% |
| `ku`, `kau` before a verb | 78 | 3.9% | 47.9% |
| `nya` and `lah` together | 17 | 5.9% | 29.4% |
| All | 3,141 | 85.8% | 90.0% |

Of 455 places with a word of the list, 10 are cut instead of 1. The scores on
the held-out sentences, with tags and without, stay within 0.1 points.

These errors are left:

- Half or more of the `ku` and `kau` before a verb stay on it: `Kulihat` (I see)
  is one word for both models.
- `nya` can stay on a word that the training data do not have, and a form that is
  frequent in literature can stay whole, such as `tiadalah`, `bapaknya` and, in some
  places, `ibuku` (my mother).
- A long word can be cut where it has the letters of an attached one:
  `penyalahgunaan` (abuse) is `penya` and `lahgunaan`.

A [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) with
`penyalahgunaan` keeps it whole.

## The Text of the Treebanks

UD Indonesian-CSUI and UD Indonesian-PUD have the text as it was written. That
of UD Indonesian-GSD has spaces around its marks, and the period of an
abbreviation is always a word of its own. `litsea corpus augment -l indonesian`
therefore mends it before anything else:

| In the treebank | In running text | In the training data | What is done |
|-----------------|-----------------|---------------------:|--------------|
| `pro - Beijing`, `K - pop` | `pro-Beijing`, `K-pop` | 256 words | The spaces are closed, and the parts are one word, as in the other two treebanks |
| `2008 - 2012`, `Februari - April` | `2008-2012`, `Februari-April` | 118 ranges | The spaces are closed, and the two ends stay two words |
| `jiwa / km2` | `jiwa/km2` | 122 slashes | The spaces are closed |
| `95 %` | `95%` | 52 signs | The space is closed |
| `Dr` and `.` as two words | `Dr.` | 164 places | The period is put back, for the abbreviations of a table and for initials |

A hyphen with spaces between two other words may be a dash, so 201 of them stay
as they are. Of the 1,156 sentences of the other two treebanks, the mending
changes one.

In other text, a hyphen with spaces is mostly a dash. `--no-mend` leaves the text
as it is, and should be used for any corpus but these.

Segmentation models trained without the mending kept 70% of the abbreviations of
the Indonesian Wikipedia whole instead of 90% (see the next section), and their
Word F1 on the held-out sentences of GSD [below](#how-the-settings-were-chosen),
which are mended, was 98.45% instead of 99.14%.

## Abbreviations

The period that ends a sentence inside a line is cut from its word, and
abbreviations such as `Dr.`, `Prof.`, `Tn.`, `Ny.`, `H.`, `Jl.`, `No.` and `PT.`
and the initials of a name keep theirs. Ten sentences for each of a table of
them are added to the training corpus, and as many that end after a word like it,
if the corpus has one, 1,260 in all (see [Preparing a
Corpus](../training-guide/preparing-corpus.md#abbreviations)). So are 600
that end with a [short name](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence).

In articles of the Indonesian Wikipedia, up to 60 places of each of 43
abbreviations and of 1,083 short words that end a sentence were looked at. The figures are means over the
words:

| Places | `indonesian.model` | `indonesian_pos.model` |
|--------|-------------------:|-----------------------:|
| The period belongs to an abbreviation: it is kept | 91.1% | 92.6% |
| It ends a sentence inside the line: it is cut | 99.4% | 99.7% |

What the models do not do:

- `dll.` (etc.) is two words, `dll` and `.`, as in the treebanks, and
  `hlm.` (page) and foreign titles such as `Rev.` and `Sgt.` lose their period
  too.
- `indonesian.model` can cut a slash on one side only: `km/jam` is `km/` and
  `jam`. It does so in 647 of 5,000 places of the Wikipedia;
  `indonesian_pos.model`, whose first stage sees its last decisions, in one.
- A range of months is often one word, such as `Januari-Maret` for both models:
  the training data have 7. Of 172 in the Wikipedia, `indonesian.model` cuts 67 on
  both sides and `indonesian_pos.model` 98.

## Percent Signs

A decimal has a comma, and the treebanks mostly write `persen` after it: in the
training data, `7,3 persen` has 154 places and `7,3%` 17. In half of the
sentences, chosen at random, `litsea corpus augment` writes `%` for `persen`,
without the space (`--typeset`). That changes 79 sentences.

Without it, POS models cut the decimal itself in 0.6% of 3,513 places before a
percent sign in the Wikipedia, and with it in 0.02% (means over twelve seeds, from
0.0% to 1.4% and from 0.0% to 0.1%). The two bundled models cut none of 704 others.

## Character Types

Indonesian uses the character types of French, English's seven codes with
accented letters as letters (`latin_char_type_id`). English's types, where they
are in `O`, gave the same scores within two standard errors.

## How the Settings Were Chosen

The settings were chosen on sentences that were held out for this: the dev split
of GSD, mended (559 sentences), every fifth sentence of the train split of CSUI
(131), which has no dev split, and every second one of the news of PUD (250). The
models below are trained on the rest, on corpora made with three seeds, and the
figures are means over the three. The bundled models are trained on the held-out
sentences of CSUI and PUD too. The text of the Wikipedia and of the novel was
used for the settings as well. The test splits were used only to score the
bundled models. A difference is given with the standard error of the paired
difference over the sentences (SE). These figures, and those of the attached words
and the mending above, are from before the sentences with short names were added
(issue #536).

### Segmentation

Word F1. "Joined" is all three with some sentences in one line, "No space" the F1
of the boundaries between two letters or digits in GSD (234 places), and "Novel"
the share of the 3,141 places above that are cut:

| Templates | Epochs | GSD | CSUI | PUD | Joined | No space | Novel | Size |
|-----------|-------:|----:|-----:|----:|-------:|---------:|------:|-----:|
| Base only | 20 | 98.56% | 98.75% | 98.96% | 98.67% | 83.5% | 79.5% | 0.08 MB |
| With `TW` | 20 | 99.02% | 99.42% | 99.30% | 99.14% | 90.5% | 87.2% | 0.22 MB |
| With `TW` and `QW` | 20 | 99.06% | 99.43% | 99.29% | 99.18% | 91.1% | 87.9% | 0.37 MB |
| With `TW` and `WD1` | 10 | 99.13% | 99.32% | 99.37% | 99.21% | 92.5% | 89.8% | 0.26 MB |
| **With `TW` and `WD1`** | **20** | 99.14% | 99.51% | 99.36% | 99.26% | 92.6% | 90.0% | 0.27 MB |
| With `TW` and `WD1` | 50 | 99.13% | 99.59% | 99.38% | 99.27% | 92.7% | 90.2% | 0.28 MB |
| With `TW`, `WD1` and `QW` | 20 | 99.15% | 99.56% | 99.35% | 99.26% | 92.8% | 89.6% | 0.41 MB |
| With `TW`, `WD1` and `WC` | 20 | 99.12% | 99.47% | 99.34% | 99.23% | 92.4% | 89.7% | 0.27 MB |

On the joined sentences, `TW` gained 0.43 to 0.53 points for the three seeds (SE
0.08), and `WD1` 0.11 to 0.12 more (SE 0.03 to 0.05). On top of both,
neither `QW` nor `WC` raised it by two standard errors with any seed. 20 epochs
were 0.15 to 0.24 points above 10 on CSUI (SE 0.09 to 0.14) and level with 50.

### POS Tagging

Tagged Word F1:

| Stage-2 features | Epochs | GSD | CSUI | PUD | Joined | Size |
|------------------|-------:|----:|-----:|----:|-------:|-----:|
| `balanced` | 20 | 92.02% | 90.35% | 90.71% | 91.32% | 2.32 MB |
| `full` | 10 | 92.44% | 91.48% | 91.23% | 91.97% | 2.46 MB |
| **`full`** | **20** | 92.39% | 91.69% | 91.35% | 92.02% | 2.63 MB |
| `full` | 50 | 92.31% | 91.73% | 91.37% | 91.97% | 2.79 MB |

On the joined sentences, `full` was 0.70 to 0.72 points above `balanced` (SE
0.11 to 0.12). The epochs made no difference beyond two standard errors there.

### Treebanks

Tagged Word F1 with 20 epochs of `full`, trained on some of the treebanks:

| Trained on | GSD | CSUI | PUD |
|------------|----:|-----:|----:|
| GSD | 92.35% | 84.54% | 89.58% |
| GSD and PUD | 92.41% | 84.94% | 90.51% |
| GSD and CSUI | 92.36% | 91.53% | 90.53% |
| **All three** | 92.39% | 91.69% | 91.35% |

CSUI helps on the news of PUD too, by 0.8 to 1.1 points (SE 0.21 to 0.22), and PUD
adds 0.7 to 0.9 on top (SE 0.19 to 0.22).

## Pre-trained Models

Both models are trained on the train splits of GSD and CSUI and the news of PUD
(5,638 sentences), mended, with 2,100 sentences added and some joined into one
line (5,821 lines), and scored on the test splits and on the Wikipedia sentences of
PUD with `litsea evaluate`, space tokens excluded from scoring. "Rule" splits at
spaces and around each punctuation or symbol character, without a model.
"Joined" is the Word F1 of `indonesian.model` with up to five sentences per line.

| Test split | Sentences | Rule | `indonesian.model` Word F1 | Joined | `indonesian_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|---------------------------:|-------:|-------------------------------:|---------------:|
| PUD, Wikipedia | 500 | 93.84% | 99.61% | 99.61% | 99.60% | 92.47% |
| GSD, mended | 557 | 94.18% | 99.53% | 99.55% | 99.58% | 92.86% |
| CSUI | 374 | 91.14% | 99.38% | 99.35% | 99.34% | 92.59% |
| GSD, as in the treebank | 557 | 94.86% | 99.33% | | 99.38% | 92.58% |

"No space" for them, the boundaries between two letters or digits:

| Test split | Places | `indonesian.model` F1 | `indonesian_pos.model` F1 |
|------------|-------:|----------------------:|--------------------------:|
| PUD, Wikipedia | 210 | 95.1% | 94.9% |
| GSD, mended | 214 | 95.4% | 95.4% |
| CSUI | 255 | 94.2% | 94.7% |

And the attached words in the last four chapters of the novel, which were not used
to choose the settings:

| Attached word | Places | `indonesian.model` | `indonesian_pos.model` |
|---------------|-------:|-------------------:|-----------------------:|
| `nya` | 831 | 95.4% | 94.5% |
| `lah`, `kah` | 467 | 81.4% | 81.6% |
| `ku`, `mu` after a word | 123 | 94.3% | 93.5% |
| `ku`, `kau` before a verb | 48 | 43.8% | 31.3% |

The Wikipedia sentences of PUD are in `resources/eval/`
(`indonesian_pud_wiki_test.tsv`). These commands rebuild the test split of GSD and
score the models on it:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l id -o /tmp)
litsea corpus convert "${train%-train.conllu}-test.conllu" /tmp/id_test.tsv
litsea corpus augment -l indonesian --typeset 0 --abbreviations 0 --attached-words 0 \
  --short-names 0 /tmp/id_test.tsv /tmp/indonesian_test.tsv
litsea evaluate models/indonesian.model /tmp/indonesian_test.tsv
litsea evaluate models/indonesian_pos.model /tmp/indonesian_test.tsv
```

And these that of CSUI, which needs no mending:

```sh
csui=$(bash scripts/corpus/download_udtreebank.sh -l id-csui -o /tmp)
litsea corpus convert "${csui%-train.conllu}-test.conllu" /tmp/id_csui_test.tsv
litsea evaluate models/indonesian.model /tmp/id_csui_test.tsv
litsea evaluate models/indonesian_pos.model /tmp/id_csui_test.tsv
```

### indonesian.model

- **Training corpus**: the train splits of UD Indonesian-GSD and
  Indonesian-CSUI and the news of UD Indonesian-PUD, mended, `persen` written as
  `%` in some of the sentences, sentences added for abbreviations and attached
  words and with short names, some sentences joined (5,821 lines, space-preserving
  TSV corpus)
- **Training options**: `--tag-free`, the base templates, `TW` and `WD1`, 20
  epochs of Averaged Perceptron training, collapsed to one weight per feature, not
  pruned (9,799 features) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.61% on the Wikipedia sentences of PUD
  (precision 99.69%, recall 99.53%), 99.53% on GSD, 99.38% on CSUI
- **Boundary F1 (held-out)**: 99.85% on the Wikipedia sentences of PUD,
  99.82% on GSD, 99.77% on CSUI
- **File size**: ~274 KB

### indonesian_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW` and `WD1`, 20 epochs
- **Word F1 (held-out)**: 99.60% on the Wikipedia sentences of PUD,
  99.58% on GSD, 99.34% on CSUI
- **Tagged Word F1 (held-out)**: 92.47% on the Wikipedia sentences of PUD,
  92.86% on GSD, 92.59% on CSUI
- **File size**: ~2.7 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#indonesian_posmodel)

## Build the Models

These steps make `indonesian.model` and `indonesian_pos.model` from the
treebanks, the same files as the bundled ones. Paste the commands into one
shell, from the top: later ones use the variables that earlier ones set. All the
files they make go to `data/indonesian`, which git ignores. The two trainings of
step 4 use about 170 MB and 280 MB of memory.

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

This fetches UD Indonesian-GSD, UD Indonesian-CSUI and UD Indonesian-PUD, from
UD release r2.19:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l id -o data/indonesian)
csui=$(bash scripts/corpus/download_udtreebank.sh -l id-csui -o data/indonesian)
pud=$(bash scripts/corpus/download_udtreebank.sh -l id-pud -o data/indonesian)
```

### 3. Make the Corpus

The corpus is the train splits of GSD and CSUI and the news of PUD, which the
`awk` command takes; the other half of PUD, from Wikipedia, is the gold file.
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) mends the text
of GSD (see [The Text of the Treebanks](#the-text-of-the-treebanks)), writes
`persen` as `%` in some of the sentences and adds sentences for abbreviations
and for attached words, and [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one
line:

```sh
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > data/indonesian/pud_news.conllu
litsea corpus convert "$gsd" "$csui" data/indonesian/pud_news.conllu data/indonesian/converted.tsv
litsea corpus augment -l indonesian data/indonesian/converted.tsv data/indonesian/augmented.tsv
litsea corpus join data/indonesian/augmented.tsv data/indonesian/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l indonesian --epochs 20 --tag-free data/indonesian/corpus.tsv data/indonesian/indonesian.model
litsea train -l indonesian --pos --epochs 20 --stage2-features full data/indonesian/corpus.tsv data/indonesian/indonesian_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Harga beras naik 7,3% pada tahun 2008-2012." | litsea segment data/indonesian/indonesian.model
echo "Bukunya ada di rumah Prof. Budi." | litsea segment data/indonesian/indonesian_pos.model
```

## License of the Training Data

UD Indonesian-GSD and UD Indonesian-CSUI are licensed under CC BY-SA 4.0, and UD
Indonesian-PUD under CC BY-SA 3.0. CSUI is made from an earlier treebank whose own
license does not allow commercial use, so only the sentences of PUD are in this
repository. See [License](../license.md#indonesian-training-data-cc-by-sa-40-and-cc-by-sa-30).

## Example

```sh
echo "Harga beras naik 7,3% pada tahun 2008-2012." | litsea segment ./models/indonesian.model
# Harga   beras   naik   7,3 %   pada   tahun   2008 - 2012 .

echo "Bukunya ada di rumah Prof. Budi." | litsea segment ./models/indonesian_pos.model
# Buku/NOUN nya/PRON  /X ada/VERB  /X di/ADP  /X rumah/NOUN  /X Prof./PROPN  /X Budi/PROPN ./PUNCT
```
