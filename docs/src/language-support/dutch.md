# Dutch

Litsea supports Dutch (Nederlands) word segmentation and POS tagging, trained on two
treebanks of Universal Dependencies r2.19 (issue #432). The language is
`Language::Dutch`, named `dutch` or, by its ISO 639-1 code, `nl`.

Dutch is written with spaces between words, and a string between two spaces is one word,
but for the punctuation. The models decide where the punctuation is a word of its own: the
period that ends a sentence is, and those of `blz.` (page) and `12 okt.` are not; a quotation
mark is, and the apostrophe of `'s avonds` (in the evening) is not.

| Treebank | Text | Used | Sentences | Words |
|----------|------|------|----------:|------:|
| UD Dutch-LassySmall | Wikipedia | Train split | 13,817 | 239,941 |
| UD Dutch-Alpino | Newspapers of 1969 and 1970 (7,121 sentences), questions, sentences of test suites, examples of a grammar | Train split without [60 sentences](#license-of-the-training-data) | 12,229 | 184,992 |

## What Is a Word

The two treebanks cut words in the same way, but for about ten numbers in brackets, so
`litsea corpus convert` needs no rule for Dutch. In both,

- a word keeps its **apostrophe**: `zo'n` (such a), `foto's` (photos), `z'n` (his), `'s`,
  `'t`, `'90`
- an **abbreviation** keeps its period: `dr. Bos`, `blz. 12`, `ca. 1850`, `o.a.` (among
  others), `d.w.z.` (that is)
- a **compound** with a hyphen is one word: `Zuid-Holland`, `21-jarige` (21-year-old)
- a **number** is one word with its marks and its percent sign: `1.250`, `2,5`, `9%`,
  `1914-1918`. With a space before the sign, `9 %`, it is two words
- a word with a part **in brackets** is one word: `(her)opening` ((re)opening)

Only two of the 379,806 strings between two spaces in the training data have more than one
word, not counting marks. A verb that is written in two parts stays in two: `belde ... op`
(phoned).

## Abbreviations and the Ends of Sentences

The treebanks have one sentence per line, so the period at the end of a line is always cut.
Inside a line, a model has to tell the end of a sentence from an abbreviation. It sees the
three characters before the period and those behind it. `litsea corpus augment -l dutch`
adds what the treebanks have little of:

- 10 sentences for each of 76 abbreviations (`--abbreviations`), and 400 for the ends of
  sentences after words that look like one of them: 1,160 in all. Titles (`dr.`, `mevr.`,
  `St.`) stand before a name. `blz.`, `art.`, `ca.` and the names of months (`okt.`) stand
  before a number, and nowhere else: put before a name, they would teach that a period stays
  with the words that end like them, such as `concept.` and `sept.` The others (`bijv.`,
  `vgl.`, `jr.`) stand before a name too, since a capital letter behind the period is what
  looks like a new sentence.
- 600 sentences for each of three forms (`--attached-words`): a unit at the end (`300 m.`), a
  name of two or three letters at the end (`de Aa.`, `World Cup.`), and a capital letter
  before a comma or a closing bracket (`Karel V,`). They balance the abbreviations, which
  show many short words with a period that stays.

These are shares of the places that are cut right in 81,875 paragraphs of the Dutch
Wikipedia. "Without" is a segmentation model whose corpus was only joined with [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join). Both are means over three seeds of the random
choices in the corpus:

| Places | Number | Without | With |
|--------|-------:|--------:|-----:|
| A title before a name: `dr. Bos` | 471 | 98.4% | 100.0% |
| `blz.`, `art.`, `ca.` and others before a number | 727 | 88.3% | 99.4% |
| `o.a.`, `vgl.`, `enz.` and others | 787 | 97.1% | 99.2% |
| `12 okt. 1990` and the like, in made sentences | 280 | 28.6% | 100.0% |
| The end of a sentence after a unit: `300 m.` | 344 | 73.4% | 99.9% |
| A capital letter before a comma: `Karel V,` | 265 | 95.1% | 100.0% |
| A word in single quotation marks: `‘boek’` | 231 | 76.3% | 98.3% |
| The end of a sentence inside a paragraph | 143,677 | 99.92% | 99.95% |

The made sentences have the seven names of months that are shortened with a period. Wikipedia
writes them out.

Three forms are worse with the sentences: the share of the initials before a name that stay whole
went from 99.9% to 99.2% (686 places), that of the three periods that are cut from a word from
100% to 95.5% (37 places), and that of words like `zanger(es)` that stay whole from 36.3% to
27.0% (159 places).

## Typography

The treebanks have no curly quotation marks or apostrophes, and Alpino always writes
`procent` out. `litsea corpus augment -l dutch` rewrites half of the sentences that have
something to rewrite, each in one of four styles:

| Style | Quotation marks | Apostrophes | |
|-------|-----------------|-------------|-|
| `curly` | `“` `”` | `’s avonds`, `zo’n` | |
| `single` | `‘` `’` | `’s avonds`, `zo’n` | A no-break space (U+00A0) after an abbreviation and between a number and its unit |
| `low` | `„` `”` | `‘s avonds`, `zo’n` | |
| `comma` | `,,` `''` | `'s avonds`, `zo'n` | As in newspapers |

Word processors take an apostrophe that starts a word for an opening quotation mark, which
the `low` style shows. All of them write `10%`, one word, for `10 procent`.

The segmenter has no rewriting of its own for Dutch. As for every language, it scores text in
Unicode NFC, and the words it returns have the characters of the text.

## Errors That Are Left

- **Brackets inside a word**: `(inter)nationale` nearly always loses its opening bracket (`(` and
  `inter)nationale`), and `zanger(es)` its closing one in more than half of the places, though the
  treebanks keep both whole. The training data have 12 words of the first form and 9 of the
  second.
- **Words that end like an abbreviation**: at the end of a sentence inside a paragraph, both
  models leave the period in `trof.`, `betrof.`, `overtrof.` and `aantrof.`, which end like
  `prof.` (all 59 places in 163,754 paragraphs of Wikipedia). `dutch_pos.model` also leaves it
  in part of the places after `hof.` (court, 13 of 64), `rug.` (back, 9 of 30) and `dvd.` (9 of
  12).
- **`art.`, `min.` and `gem.` before a capital letter** mostly lose their period. That is right at
  the end of a sentence (`min` is also a word), and wrong in `gem. Haarlem` (municipality of
  Haarlem). Before a number they keep it.
- **A month before a word**: `Op 12 okt. kocht hij` loses the period of `okt.` There was no
  such place in the paragraphs of Wikipedia.
- **`US$`** before a space is mostly two words, `US` and `$`. Before a no-break space, and in
  `US$20`, it is not cut. The treebanks do not have it.
- **`''` at the start of a line** can stay with its word: `''Buitenhof''` is cut before the
  closing mark only. Inside a line, and as `,,Buitenhof''`, it is cut right.

A [user dictionary](#user-dictionary) keeps words such as `US$` whole.

## Character Types

Dutch uses the seven codes of French (`latin_char_type_id`): `ë` has the type of the lowercase
letters, as `e` does, and `Ë` that of the uppercase ones. So does `ĳ` where it is a single
character. With the types of English, the scores on the dev splits changed by less than the
noise.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words)
applies where it is the whole string between two spaces or marks, as in English: `boek` does
not cut `boekenkast`. The hyphen is a mark, so a registered name is also found inside a
compound: with `Holland` registered, `Zuid-Holland` becomes `Zuid-` and `Holland`. Register
the compound too: the longest word that fits is used. A registered phrase, such as
`Rode Kruis`, becomes one word.

## How the Settings Were Chosen

The settings were chosen on sentences that the models had not been trained on:

- the dev split of UD Dutch-LassySmall, Wikipedia: 1,542 sentences, 28,129 words
- the dev split of UD Dutch-Alpino, news: 718 sentences, 11,541 words

Paragraphs of the Dutch Wikipedia were used as well. No setting was chosen on the test splits.
SE is the standard error of the paired difference over the sentences. The scores are means over
three seeds of the random choices in the corpus.

### Segmentation

Word F1:

| Templates | Epochs | Wikipedia | News | Size |
|-----------|-------:|----------:|-----:|-----:|
| base | 10 | 99.82% | 99.81% | 0.07 MB |
| **`TW`** | **10** | 99.81% | 99.83% | 0.16 MB |
| `TW` | 5 | 99.82% | 99.83% | 0.15 MB |
| `TW` | 20 | 99.80% | 99.83% | 0.17 MB |
| `TW` and `WC` | 10 | 99.81% | 99.86% | 0.17 MB |
| `TW` and `QW` | 10 | 99.82% | 99.83% | 0.26 MB |
| `TW` and `WD1` | 10 | 99.82% | 99.83% | 0.16 MB |
| `TW` and `KW` | 10 | 99.81% | 99.83% | 0.59 MB |

All of these are level. `TW` was chosen on the paragraphs of Wikipedia: POS models without it
left the period on `hof.` at all 64 ends of a sentence inside a paragraph, and with it at 3 to
13. Without the added sentences, it raised the Word F1 on news from 98.90% to 99.10%.

### POS Tagging

Tagged Word F1:

| Templates | Stage-2 features | Epochs | Wikipedia | News | Size |
|-----------|------------------|-------:|----------:|-----:|-----:|
| `TW` | `fast` | 10 | 92.96% | 93.49% | 4.62 MB |
| `TW` | `balanced` | 10 | 93.09% | 93.63% | 4.59 MB |
| `TW` | `full` | 5 | 93.79% | 94.25% | 4.40 MB |
| **`TW`** | **`full`** | **10** | 93.87% | 94.49% | 4.80 MB |
| `TW` | `full` | 20 | 93.89% | 94.61% | 5.16 MB |
| base | `full` | 10 | 93.86% | 94.49% | 4.70 MB |
| `TW` and `QW` | `full` | 10 | 93.87% | 94.48% | 4.91 MB |

`full` was 0.76 to 0.80 points above `balanced` on Wikipedia (SE 0.10) and 0.75 to 0.95 on news
(SE 0.14 to 0.16).

### Treebanks and Added Sentences

Word F1 of the segmentation model and Tagged Word F1 of the POS model. The sentences of [`litsea
corpus augment`](../litsea-cli/corpus.md#corpus-augment) are in all rows but the last:

| Trained on | Wikipedia | News |
|------------|----------:|-----:|
| LassySmall | 99.84% / 93.52% | 99.39% / 92.65% |
| Alpino | 99.75% / 92.25% | 99.58% / 93.58% |
| **Both** | 99.81% / 93.87% | 99.83% / 94.49% |
| Both, without the typeset styles | 99.84% / 93.87% | 99.06% / 93.88% |
| Both, without the abbreviations | 99.83% / 93.94% | 99.85% / 94.49% |
| Both, without the sentences of `--attached-words` | 99.83% / 93.88% | 99.85% / 94.59% |
| Both, no sentences added or rewritten | 99.85% / 93.89% | 99.10% / 93.78% |

- Alpino adds 0.29 to 0.39 points of Tagged Word F1 on Wikipedia (SE 0.08 to 0.09), and 1.8 to
  2.0 on news (SE 0.16 to 0.18). Listing one of the treebanks twice changed the scores by 0.1
  points or less.
- The gain of the typeset styles on news comes mostly from the quotation marks `,,`, which the
  dev split has and the training data do not. It says little about news with other marks.
- The dev splits have few of the abbreviations and ends of sentences that the other added
  sentences are for. Those were chosen on the [paragraphs of
  Wikipedia](#abbreviations-and-the-ends-of-sentences).

## Running Text

How the bundled models cut paragraphs of the Dutch Wikipedia that were not used to choose the
settings (120,551 paragraphs). The places are found with patterns in the text itself, and
were not checked by hand:

| Places | Number | `dutch.model` | `dutch_pos.model` |
|--------|-------:|--------------:|------------------:|
| The end of a sentence inside a paragraph: the period is cut from the word | 146,034 | 99.9% | 99.9% |
| The end of a sentence after a unit, `300 m.`: the same | 1,022 | 100.0% | 99.9% |
| The end of a paragraph after a name of two or three letters, `de Aa.`: the same | 579 | 100.0% | 100.0% |
| `Karel V,`: the comma is cut from the letter | 271 | 100.0% | 100.0% |
| A title before a name, `dr. Bos`: one word | 965 | 99.9% | 99.9% |
| An abbreviation before a number, `blz. 12`: one word | 1,137 | 99.9% | 99.9% |
| `o.a.`, `vgl.`, `enz.` and others: one word | 723 | 99.7% | 99.7% |
| An initial: one word | 1,436 | 99.7% | 99.7% |
| `'s`, `'t`: one word | 809 | 99.4% | 99.1% |
| `foto's`: one word | 5,792 | 100.0% | 100.0% |
| `Zuid-Holland`, `21-jarige`: one word | 24,912 | 99.5% | 99.6% |
| `9%`, `2,5%`: one word | 1,485 | 99.6% | 99.7% |
| `1.250`, `2,5`: one word | 7,252 | 99.9% | 99.8% |
| `1914-1918`: one word | 7,068 | 99.7% | 99.7% |
| A word in ‘ ’: the marks are cut from it | 319 | 99.4% | 98.7% |
| A word in `"` `"`, “ ” or „ ”: the same | 3,109 | 99.9% | 99.9% |
| Three periods after a word: cut from it | 117 | 97.4% | 97.4% |
| `(her)opening`: one word | 376 | 2.7% | 1.3% |
| `zanger(es)`: one word | 115 | 38.3% | 45.2% |

## Pre-trained Models

Both models are trained on the train split of UD Dutch-LassySmall and that of UD Dutch-Alpino
without 60 sentences, with the sentences [above](#abbreviations-and-the-ends-of-sentences)
(29,006 sentences, some of them joined into 23,250 lines). They are scored with `litsea
evaluate`, space tokens excluded from scoring. "Rule" splits without a model: at spaces and
around each punctuation or symbol character but for the hyphens and apostrophes inside a word,
the marks inside a number and the percent sign after it. "Joined" is the Word F1 of `dutch.model`
with up to five sentences per line.

| Test split | Sentences | Rule | `dutch.model` Word F1 | Joined | `dutch_pos.model` Word F1 | Tagged Word F1 |
|------------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| LassySmall (Wikipedia) | 1,761 | 98.63% | 99.95% | 99.93% | 99.93% | 94.05% |
| Alpino (newspapers and reports) | 596 | 98.22% | 99.92% | 99.89% | 99.96% | 93.22% |

The file in `resources/eval/` (`dutch_lassysmall_test.tsv`) is the test split of LassySmall. That
of Alpino, half newspapers and half reports, is not in this repository: it is from the parts of
the Lassy Small corpus [that are not Wikipedia](#license-of-the-training-data). These commands
rebuild it and score the models on it:

```sh
alpino=$(bash scripts/corpus/download_udtreebank.sh -l nl-alpino -o /tmp)
litsea corpus convert "${alpino%-train.conllu}-test.conllu" /tmp/dutch_alpino_test.tsv
litsea evaluate models/dutch.model /tmp/dutch_alpino_test.tsv
litsea evaluate models/dutch_pos.model /tmp/dutch_alpino_test.tsv
```

### dutch.model

- **Training corpus**: the train splits of UD Dutch-LassySmall and UD Dutch-Alpino (without 60
  sentences), half of the sentences with something to rewrite in a typeset style, sentences
  added for abbreviations and the ends of sentences, some sentences joined (23,250 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and `TW`, 10 epochs of Averaged
  Perceptron training, collapsed to one weight per feature, not pruned (6,103 features) --
  see [Build the Models](#build-the-models)
- **Word F1 (held-out)**: 99.95% on the test split of LassySmall (precision 99.94%, recall
  99.96%), 99.92% on that of Alpino
- **Boundary F1 (held-out)**: 99.98% on LassySmall, 99.97% on Alpino
- **File size**: ~164 KB

### dutch_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 10 epochs
- **Word F1 (held-out)**: 99.93% on the test split of LassySmall, 99.96% on that of Alpino
- **Tagged Word F1 (held-out)**: 94.05% on LassySmall, 93.22% on Alpino
- **File size**: ~4.8 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#dutch_posmodel)

## Build the Models

These steps make `dutch.model` and `dutch_pos.model` from the treebanks, the same files as the
bundled ones. Paste the commands into one shell, from the top: later ones use the variables that
earlier ones set. All the files they make go to `data/dutch`, which git ignores. The two trainings
of step 4 use about 350 MB and 630 MB of memory.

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
lassysmall=$(bash scripts/corpus/download_udtreebank.sh -l nl -o data/dutch)
alpino=$(bash scripts/corpus/download_udtreebank.sh -l nl-alpino -o data/dutch)
```

### 3. Make the Corpus

The first command leaves [60 sentences](#license-of-the-training-data) out of Alpino. [`litsea
corpus convert`](../litsea-cli/corpus.md#corpus-convert) puts the two treebanks into one corpus.
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) rewrites some of the sentences
in a typeset style and adds others for abbreviations and the ends of sentences, and [`litsea
corpus join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into one line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# sent_id = WR-/' "$alpino" > data/dutch/alpino.conllu
litsea corpus convert "$lassysmall" data/dutch/alpino.conllu data/dutch/converted.tsv
litsea corpus augment -l dutch data/dutch/converted.tsv data/dutch/augmented.tsv
litsea corpus join data/dutch/augmented.tsv data/dutch/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l dutch --epochs 10 --tag-free data/dutch/corpus.tsv data/dutch/dutch.model
litsea train -l dutch --pos --epochs 10 --stage2-features full data/dutch/corpus.tsv data/dutch/dutch_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment data/dutch/dutch.model
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment data/dutch/dutch_pos.model
```

## License of the Training Data

UD Dutch-LassySmall and UD Dutch-Alpino are licensed under CC BY-SA 4.0. The 60 sentences of the
train split of Alpino whose `sent_id` starts with `WR-` are not in the training data: they are
newspaper text of the Lassy Small corpus, which is distributed for non-commercial use. LassySmall
has only the Wikipedia text of that corpus, and so does the file in `resources/eval/`. See
[License](../license.md#dutch-training-data-cc-by-sa-40), also for the links in the `LICENSE.txt` of
LassySmall and for what is not known about the rights to the text of Alpino.

## Example

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
# 's   Avonds   las   dr.   Bos   zo'n   boek .   Hij   vond   het   mooi .

echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch_pos.model
# 's/DET  /X Avonds/NOUN  /X las/VERB  /X dr./PROPN  /X Bos/PROPN  /X zo'n/DET  /X boek/NOUN ./PUNCT  /X Hij/PRON  /X vond/VERB  /X het/DET  /X mooi/ADJ ./PUNCT
```
