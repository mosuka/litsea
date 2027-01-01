# Afrikaans

Litsea supports Afrikaans word segmentation and POS tagging, trained on UD Afrikaans-AfriBooms of
Universal Dependencies r2.19 and on sentences of the Afrikaans Wikipedia and of Tatoeba that a
language model tagged (issue #422). The language is `Language::Afrikaans`, named `afrikaans` or, by
its ISO 639-1 code, `af`.

Afrikaans is written with spaces between words, and a string between two spaces is one word, but for the
punctuation. What a space does not show is where a mark is a part of a word: the apostrophe of the
article `'n` (a) is, the period of `ds.` (reverend) is, and that of the end of a sentence is not. What
the models add is above all the tags.

| Training data | Lines | Words | Tags |
|---------------|------:|------:|------|
| UD Afrikaans-AfriBooms, train split: documents of the South African government | 1,315 | 33,880 | By hand |
| Afrikaans Wikipedia, 10,000 sentences and 1,000 headings | 11,000 | 268,849 | By a [language model](#tagged-text) |
| Tatoeba, sentences of conversation | 4,781 | 34,313 | By the same language model |

## What Is a Word

- The **article** is one word in all its forms: `'n`, `’n`, `‘n` and the single character `ŉ`.
- A word keeps the **apostrophe** of a plural or a possessive: `foto's` (photos), `s'n` (theirs),
  `1980's`.
- A **compound** with a hyphen is one word: `Suid-Afrika`, `e-pos` (e-mail), `15-jarige` (15-year-old).
  So is the **first part of one**, with its hyphen: `winter-` in `winter- en somermaande` (winter and
  summer months).
- An **abbreviation** keeps its periods: `ds. Botha`, `bv.` (for example), `v.C.` (BC), `d.w.s.`
  (that is), `J.H. Smit`. `B.A.-graad` (B.A. degree) is one word.
- A **number** is one word with what is inside it: `1,5`, `08:30`, `1990-1995`, `19de` (19th). So is
  an **amount**: `R50`, `£5`, `10%`. In `R50 000`, the space makes two words.
- Any other **mark** is a word. A slash is, too: `en` `/` `of` (and/or).
- **`se`**, the possessive, is a word: `Jan se boek` (Jan's book). `dis` (it is) is one word, as it is
  written.

## The Tags of the Treebank

UD Afrikaans-AfriBooms was converted from another tag set, and some of its tags are not those that UD
means. `litsea corpus convert -l afrikaans` gives these words other tags, which changes 479 of the
33,878 of the train split:

| Words | In the treebank | Here |
|-------|-----------------|------|
| Numbers: `1998`, `000` | `SYM` | `NUM` |
| Ordinal numbers: `18de` | `SYM` | `ADJ` |
| Acronyms: `GCIS`, `Eskom` | `X` | `PROPN`, or `NOUN` for common nouns (`MIV`, HIV) |
| First parts of compounds: `winter-` | `X` | `NOUN` |
| Abbreviations: `bv.`, `nr.` | `X` | `ADV`, `NOUN` |

Amounts (`10%`, `R50`) stay `SYM`, and foreign words stay `X`. The command also cuts `3 500` and `3 000`,
which are one word with a space in two places, as it is cut in all others.

Some other choices of the treebank are kept, and the models follow them: `se` (the possessive) is
`PART`, as is `nie` (not) at the end of a sentence, and `om` before an infinitive is `ADP`.

## Tagged Text

The treebank has one kind of text. Models trained on it alone have a Tagged Word F1 of 94.9% on other
documents of the government, and of 86.3% on novels. So litsea has two files of its own in
`resources/train/`, made by `scripts/corpus/corpus_afrikaans.py`:

1. **Choose**: sentences of the Afrikaans Wikipedia of December 1, 2026, are cut into words by rules. Of
   1,191,036 sentences, 10,000 are taken: first some for each form that is rare in text, such as
   abbreviations, amounts and the article `ŉ`, and then those with words that the choice does not have
   yet. 1,000 headings show how a line ends without a mark. From Tatoeba come all sentences, since the
   Wikipedia has almost no "I" and "you".
2. **Train a tagger**: [AfroXLMR](https://huggingface.co/Davlan/afro-xlmr-base) (MIT), a language model for
   the languages of Africa, learns the tags of the treebank and of 2,995 sentences of magazines, news,
   novels, curriculum documents and doctoral theses, three times with other random numbers. These
   sentences are from the [Afrikaans corpus](https://hdl.handle.net/20.500.12185/714) of the SADiLaR-IV
   project (CC BY 4.0).
3. **Tag**: each word gets the tag that is the most likely in the mean of the three. Marks, numbers, the
   article and the abbreviations that the script knows get theirs by rule.

On the dev split of the treebank, the three taggers give 98.7% of the words the tag of the treebank.
Where they are wrong often, so are the models.

The corpus of SADiLaR only trains the taggers. Its license file says that the provider guarantees not to
infringe the rights of others, but not whether the authors of the novels and the news agreed. So its text
is not in this repository, and the models are not trained on it directly.

This is the Tagged Word F1 on sentences that neither a model nor its tagger has seen: the dev split of the
treebank and the parts of the SADiLaR corpus. They are means of two of five folds, from an earlier round
with other taggers:

| Training data | Treebank | Curriculum | Magazines | News | Novels | Theses | Mean |
|---------------|---------:|-----------:|----------:|-----:|-------:|-------:|-----:|
| Treebank | 94.9% | 87.6% | 91.4% | 90.6% | 86.3% | 91.7% | 90.4% |
| Treebank and SADiLaR corpus | 95.9% | 94.5% | 94.7% | 94.4% | 93.0% | 94.8% | 94.5% |
| **Treebank and tagged text** | 96.5% | 93.7% | 95.5% | 95.2% | 93.5% | 95.7% | 95.0% |
| All three | 96.4% | 95.4% | 95.6% | 95.2% | 94.3% | 96.0% | 95.5% |

The treebank is in the corpus three times: 0.1 points more than once, and the same as five times.
20,000 sentences of the Wikipedia instead of 10,000 gave 0.2 points more, and a model of 6.6 MB.

Some of the lines are joined into one. Without that, a model has a Word F1 of 95.6% on lines with up to
four sentences, and with it 99.9%.

What the files do for the forms that the treebank hardly has, as the share of the places that are cut as
[above](#what-is-a-word), in 7,514 sentences of the Wikipedia from articles that no sentence was
chosen from. The places are those of the rules that also cut the training text, and were not checked by
hand:

| Places | Number | Treebank alone | `afrikaans.model` | `afrikaans_pos.model` |
|-------|-------:|----------:|--------------:|------------------:|
| The article with a curly apostrophe (`’n`) | 1,084 | 99.3% | 100.0% | 100.0% |
| The article as one character (`ŉ`) | 165 | 100.0% | 100.0% | 100.0% |
| The article `'n` | 3,112 | 99.8% | 100.0% | 100.0% |
| Abbreviations of one word (`ds.`, `bv.`) | 1,152 | 9.5% | 97.7% | 97.0% |
| Abbreviations of several words (`v.C.`, `d.w.s.`, `B.A.-graad`) | 273 | 64.1% | 99.6% | 99.6% |
| Initials (`J.H.`) | 582 | 1.4% | 94.8% | 94.2% |
| Plurals, possessives and years with an apostrophe (`foto's`, `1980's`) | 720 | 72.2% | 99.7% | 99.9% |
| Words with a hyphen (`Suid-Afrika`) | 2,406 | 89.9% | 99.4% | 99.4% |
| First parts of compounds (`winter-`) | 466 | 73.8% | 98.9% | 98.7% |
| Amounts (`R50`, `£5`) | 588 | 73.0% | 99.0% | 99.1% |
| Percentages (`10%`) | 260 | 91.2% | 91.9% | 91.2% |
| Numbers with a mark (`1,5`) | 388 | 95.9% | 99.5% | 99.5% |
| Times (`08:30`) | 180 | 98.3% | 99.4% | 99.4% |
| Ranges (`1990-1995`) | 334 | 95.5% | 97.0% | 97.0% |
| Numbers with letters (`19de`, `15-jarige`) | 571 | 94.6% | 99.3% | 99.3% |
| Quotation marks | 2,038 | 82.6% | 99.2% | 99.5% |
| Three periods | 126 | 61.1% | 95.2% | 98.4% |
| Periods inside the line | 6 | 50.0% | 66.7% | 66.7% |
| Periods at the end | 7,177 | 100.0% | 100.0% | 100.0% |
| All words | 179,635 | 97.2% | 99.8% | 99.8% |

## Errors That Are Left

On the dev split of the treebank, `afrikaans_pos.model` gives 194 of 5,222 words (3.7%) another tag than
the treebank:

- **`NOUN` or `VERB`** is 46 of them. `gebruik` is "use" and "to use", without an ending that tells.
- **`NOUN` or `PROPN`** is 23, and **`ADJ` or `NOUN`** 19.
- **`sodanige`** (such) is 11. It is `DET` in the dev split and mostly `ADJ` in the train split.

The words of the two models differ from the rules [above](#what-is-a-word) in these places. The numbers are
those of the sentences of the Wikipedia that are not in the training data:

- **`ens.`** (etc.) loses its period at the end of a sentence, in all 84 places. `mens.` (human) and `grens.`
  (border) have the same last letters and are far more frequent there. Before a word with a capital letter,
  `afrikaans.model` keeps the period in 18 of 62 places and `afrikaans_pos.model` in 61. Elsewhere they keep
  it in 193 and 196 of 198. With `ens.` in the [user dictionary](#user-dictionary), it is one word everywhere.
- **`Ltd.`, `Bpk.`, `Jr.`** and the like lose their period at the end of a sentence in 5 of 13 places with
  `afrikaans.model`, and in 8 with `afrikaans_pos.model`.
- **Abbreviations that the training data do not have** often lose their period, such as `tel. 021` and
  `prok. Smit` (attorney). The user dictionary helps here, too.
- **Initials without a space** before the name are one word with it: `C.J.Langenhoven`.
- **The first part of a compound** loses its hyphen in 10 of 1,132 places before `of` (or) with
  `afrikaans.model`, and in 37 with `afrikaans_pos.model`. Before `en` (and) it is 8 of 10,930 with both.
- **Web addresses** are cut at their marks: `https` `:` `/` `/`.

## Character Types

Afrikaans uses the seven codes of French (`latin_char_type_id`): `ê`, `ë` and the article `ŉ` have the
type of the lowercase letters. See [French](french.md#character-types). With the types of English, the
Tagged Word F1 on the held-out sentences was 0.07 points higher in one fold, which is no difference that
can be told from chance.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies where it is
the whole string between two spaces or marks, as in English: `boek` does not cut `boekwinkel`. The hyphen is
a mark, so a registered name is also found inside a compound: with `Afrika` registered, `Suid-Afrika` becomes
`Suid-` and `Afrika`. Register the compound too: the longest word that fits is used. A registered phrase,
such as `Rooi Kruis`, becomes one word.

## How the Settings Were Chosen

The settings were chosen on one fold of the sentences [above](#tagged-text). The numbers are the mean of
the Tagged Word F1 over the six kinds of text:

| Templates | Stage-2 features | Epochs | Tagged Word F1 |
|-----------|------------------|-------:|---------------:|
| **`TW`** | **`full`** | **10** | 95.29% |
| `TW` and `WD1` | `full` | 10 | 95.29% |
| `TW` and `KW` | `full` | 10 | 95.30% |
| `TW` | `full` | 5 | 95.13% |
| `TW` | `full` | 8 | 95.24% |
| `TW` | `full` | 15 | 95.34% |
| `TW` | `full` | 20 | 95.36% |
| `TW` | `balanced` | 10 | 94.29% |
| `TW` | `fast` | 10 | 94.19% |

The settings are those of [Dutch](dutch.md). These numbers are from before a correction of the tags of
`10%`, `£50` and `/` in the tagged text, which raised the first row to 95.54%.

## Pre-trained Models

Both models are trained on the sentences [above](#tagged-text), the treebank three times, some of the lines
joined into one (15,068 lines). They are scored with `litsea evaluate`, space tokens excluded from
scoring. "Rule" splits without a model: at spaces and around each punctuation or symbol character but for
the hyphens and apostrophes inside a word, the marks inside a number and the percent sign after it. "Joined"
is the Word F1 of `afrikaans.model` with up to five sentences per line.

| Test data | Sentences | Rule | `afrikaans.model` Word F1 | Joined | `afrikaans_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| AfriBooms: documents of the government | 423 | 96.91% | 99.92% | 99.92% | 99.94% | 96.46% |
| SADiLaR: curriculum documents | 85 | 94.84% | 99.88% | 99.76% | 100.00% | 94.00% |
| SADiLaR: magazines | 62 | 95.69% | 100.00% | 100.00% | 100.00% | 95.58% |
| SADiLaR: news | 52 | 97.33% | 100.00% | 100.00% | 100.00% | 95.10% |
| SADiLaR: novels | 86 | 97.49% | 100.00% | 100.00% | 100.00% | 94.56% |
| SADiLaR: doctoral theses | 50 | 97.17% | 99.89% | 99.89% | 99.89% | 95.50% |

The file in `resources/eval/` (`afrikaans_afribooms_test.tsv`) is the test split of the treebank without two
sentences on the private matters of persons who are not public figures. The other rows are the last tenth of
each part of the SADiLaR corpus, which the taggers were not trained on either. These are not in this
repository. These commands fetch them and score the models on them:

```sh
sadilar=$(bash scripts/corpus/download_sadilar.sh -o /tmp)
python3 scripts/corpus/corpus_sadilar.py --held-out /tmp/held_out "$sadilar" /tmp/sadilar.tsv
for part in caps magazines news novels phd; do
  litsea evaluate models/afrikaans.model /tmp/held_out/$part.tsv
  litsea evaluate models/afrikaans_pos.model /tmp/held_out/$part.tsv
done
```

### afrikaans.model

- **Training corpus**: the train split of UD Afrikaans-AfriBooms, three times, 11,000 lines of the
  Afrikaans Wikipedia and 4,781 sentences of Tatoeba, some of them joined (15,068 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, the base templates and `TW`, 10 epochs of Averaged Perceptron
  training, collapsed to one weight per feature, not pruned (8,082 features) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 99.92% on the test split of the treebank (precision 99.93%, recall 99.92%)
- **Boundary F1 (held-out)**: 99.97%
- **File size**: ~218 KB

### afrikaans_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, stage 1 with `TW`, 10 epochs
- **Word F1 (held-out)**: 99.94% on the test split of the treebank
- **Tagged Word F1 (held-out)**: 96.46%
- **File size**: ~4.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#afrikaans_posmodel)

## Build the Models

These steps make `afrikaans.model` and `afrikaans_pos.model` from the treebank and the tagged sentences in
this repository, the same files as the bundled ones. Paste the commands into one shell, from the top: later
ones use the variables that earlier ones set. All the files they make go to `data/afrikaans`, which git
ignores. The two trainings of step 4 use about 0.3 GB and 0.5 GB of memory.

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

This fetches the treebank, from UD release r2.19:

```sh
afribooms=$(bash scripts/corpus/download_udtreebank.sh -l af -o data/afrikaans)
```

### 3. Make the Corpus

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) gives the words of the treebank the tags
[above](#the-tags-of-the-treebank). The treebank is then put into the corpus three times, before the tagged
sentences, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences into
one line:

```sh
litsea corpus convert -l afrikaans "$afribooms" data/afrikaans/treebank.tsv
for _ in 1 2 3; do cat data/afrikaans/treebank.tsv; done > data/afrikaans/sentences.tsv
cat resources/train/afrikaans_wikipedia.tsv resources/train/afrikaans_tatoeba.tsv >> data/afrikaans/sentences.tsv
litsea corpus join data/afrikaans/sentences.tsv data/afrikaans/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l afrikaans --epochs 10 --tag-free data/afrikaans/corpus.tsv data/afrikaans/afrikaans.model
litsea train -l afrikaans --pos --epochs 10 --stage2-features full data/afrikaans/corpus.tsv data/afrikaans/afrikaans_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment data/afrikaans/afrikaans.model
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment data/afrikaans/afrikaans_pos.model
```

## Make the Tagged Sentences

`resources/train/afrikaans_wikipedia.tsv` and `afrikaans_tatoeba.tsv` are in the repository, so the steps above
do not need this. To make such files again, or others, `scripts/corpus/corpus_afrikaans.py` needs a dump of the
Afrikaans Wikipedia, an export of Tatoeba, the corpus of SADiLaR, PyTorch, Transformers and AfroXLMR. Training
the taggers and tagging took about 50 minutes without a GPU, on a processor with 32 threads. On another
machine, a few tags can differ.
[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md)
has the commands.

## License of the Training Data

UD Afrikaans-AfriBooms is licensed under CC BY-SA 4.0, the text of the Afrikaans Wikipedia under CC BY-SA 4.0
and that of Tatoeba under CC BY 2.0 FR. See [License](../license.md#afrikaans-training-data-cc-by-sa-40-cc-by-20-fr),
also for the corpus that the taggers were trained on.

## Example

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
# Ds.   Botha   het   nie   'n   foto   van   die   Suid-Afrikaanse   skool   gekry   nie .

echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans_pos.model
# Ds./NOUN  /X Botha/PROPN  /X het/AUX  /X nie/ADV  /X 'n/DET  /X foto/NOUN  /X van/ADP  /X die/DET  /X Suid-Afrikaanse/ADJ  /X skool/NOUN  /X gekry/VERB  /X nie/PART ./PUNCT
```
