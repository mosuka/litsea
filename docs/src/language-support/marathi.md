# Marathi

Litsea supports Marathi (मराठी) word segmentation and POS tagging, trained on the two treebanks of
Marathi in Universal Dependencies r2.19 and on sentences of the Marathi Wikipedia and of Tatoeba that
a language model tagged (issue #455). The language is `Language::Marathi`, named `marathi` or, by its
ISO 639-1 code, `mr`.

Marathi is written in the Devanagari script, with spaces between words. Case endings and
postpositions are written together with the word (`पुण्यात`, in Pune), and both are one word here, as
in the treebanks. So what a space does not show is only where a mark is a part of a word: the period
of `डॉ.` (Dr.) is, and that of the end of a sentence is not. What the models add is above all the tags.

| Training data | Lines | Words | Tags |
|---------------|------:|------:|------|
| UD Marathi-CMUPAN: agriculture, news, drama, travel | 7,586 | 93,531 | From the treebank, [with changes](#the-tags-of-the-treebanks) |
| UD Marathi-UFAL: stories for children | 373 | 2,730 | From the treebank |
| Marathi Wikipedia, 20,000 sentences and 1,000 headings | 21,000 | 418,576 | By a [language model](#tagged-text) |
| Tatoeba | 5,000 | 34,746 | By the same language model |

## What Is a Word

- A **mark** is a word: `आहे` `.`, `“` `हो` `”`, `(` `भारत` `)`. Two or more hyphens or periods in a
  row (`--`, `...`) are one word.
- A **hyphen** and a dash are words, also in a compound (`आई` `-` `वडील`, parents) and in a range
  (`१९९०` `-` `२०००`).
- A **case ending** or a postposition is a part of its word (`पुण्यात`, in Pune; `त्याच्या`, his). It is a
  word after a quotation mark (`‘` `सकाळ` `’` `ला`, to *Sakal*).
- An **abbreviation** keeps its periods: `डॉ.`, `कि.मी.` (km), `इ.स.` (AD), `पु.ल.` (P. L.), also
  with an ending (`कि.मी.च्या`).
- A **number** keeps what is inside it and what is written together with it: `१.५`, `१२,०००`, `१०:३०`,
  `५०%`, `१९९०मध्ये` (in 1990), `१२वी` (12th).
- A **currency sign** is a word: `₹` `५००`.
- A **colon typed for the visarga** (`ः`) is a part of its word: `स्वत:` for `स्वतः` (oneself).

## The Tags of the Treebanks

UD Marathi-CMUPAN is the larger treebank. It has a space on both sides of every mark, in some places
cuts an abbreviation from its period or a number at its decimal point, and leaves quotation marks and hyphens
inside some words. In small words, its tags are not those of UD Marathi-UFAL. [`litsea corpus convert -l
marathi`](../litsea-cli/corpus.md#corpus-convert) puts the marks in their places, cuts the words as above,
and gives them the tags that UD means for them, which are those of UFAL:

| Words | CMUPAN | Here | Tags changed in the train split |
|-------|--------|------|------:|
| `आणि`, `व`, `किंवा`, `पण` and other conjunctions | `SCONJ` | `CCONJ` | 2,245 |
| `या`, `हा`, `त्या` (this, that) before a noun | `PRON`, `ADP` | `DET` | 1,624 |
| `आहे`, `होते`, `नाही` and other finite forms of "to be" | `AUX`, `VERB`, `PART`, `ADV` | `AUX` | 1,079 |
| `यांचा`, `यांच्या` after a name | `ADP`, `PRON` | `PRON` | 578 |
| `सर्वात`, `खूप`, `अत्यंत` (most, very) before an adjective | `PART`, `DET`, `ADJ` | `ADV` | 283 |
| `येथे` (here), `सुमारे` (about), `कसे` (how) | `PRON`, `ADP`, `PART` | `ADV` | 196 |
| numbers, and ordinal numbers (`१२वी`) | `NUM`, `NOUN`, `ADJ` | `NUM`, and `ADJ` | 103 |
| titles (`श्री.`, `डॉ.`) | `PROPN`, `ADJ`, `NOUN` | `PROPN` | 102 |

30 of its 7,616 sentences have a word that is tagged as a mark. They are left out, since nothing tells
what the word is. UFAL cuts some words from their endings (`त्या` `च्या`), and the command joins them.

Some differences stay. `एक` (one, a) is a `NUM` in CMUPAN and a `DET` in UFAL, and CMUPAN has no
`INTJ`.

## Tagged Text

The treebanks have few of the forms that other texts have, such as Latin words, and many words are in
neither: a word of Marathi has many forms, since its endings are written together with it. So litsea
has two files of its own, `resources/train/marathi_wikipedia.tsv` and `marathi_tatoeba.tsv`, made in
three steps by `scripts/corpus/corpus_marathi.py`:

1. **Choose**: sentences of the Marathi Wikipedia of December 1, 2026, are cut into words by rules. Of
   500,933 sentences, 20,000 are taken: first some for each form that the treebanks have seldom, such as
   abbreviations, ranges and Latin words, and then those with words that the choice does not have yet.
   1,000 headings show how a line ends without a mark. 5,000 sentences of
   [Tatoeba](https://tatoeba.org/) are chosen by their words as well. They have the first and the second person,
   which an encyclopedia lacks.
2. **Train a tagger**: [MuRIL](https://huggingface.co/google/muril-base-cased) (Apache License 2.0), a
   language model for the languages of India, learns the tags of the train splits of both treebanks,
   three times with other random numbers.
3. **Tag**: each word gets the tag that is the most likely in the mean of the three. Marks, numbers and
   some abbreviations get theirs by rule.

On the dev split of CMUPAN, the three taggers give 95.3% of the words the tag of the treebank. The tags
have the errors of these taggers, and where they are wrong often, so are the models.

All scores on dev splits in this page are on sentences that neither the models nor the taggers have seen. 26
of the 986 sentences of the dev split of CMUPAN are in its train split, too, and are left out, which leaves
960. UFAL has only 46, with 400 words:

| Training data | CMUPAN: Word F1 | Tagged Word F1 | UFAL: Tagged Word F1 | Size |
|---------------|--------:|---------------:|---------------:|-----:|
| The two treebanks | 99.92% | 88.66% | 82.75% | 4.5 MB |
| and the Wikipedia | 99.88% | 90.80% | 84.75% | 14.4 MB |
| and Tatoeba (the bundled model) | 99.88% | 90.90% | 86.25% | 14.8 MB |

With 10,000 sentences of the Wikipedia, the score on CMUPAN is 90.04% and the model has 10.3 MB. With 40,000, they
are 91.23% and 21.2 MB. 10,000 sentences of Tatoeba give 90.96%, and the model has 14.9 MB.

The score on UFAL depends on which sentences of the Wikipedia are chosen. Three other choices of 20,000, made
with other random numbers, gave 86.8%, 87.4% and 86.7% there, and 90.8%, 90.9% and 90.9% on CMUPAN. The
bundled choice gives 86.1% and 90.9%. These are means of four trainings with the sentences in another
order.

What the sentences do for the forms that the treebanks hardly have, as the share of the words that are cut
as the rules cut them, in 13,926 other lines of the Marathi Wikipedia. The rules also cut the training
sentences, so this says how well the models learned them:

| Places | Number | Treebanks alone | `marathi.model` | `marathi_pos.model` |
|-------|-------:|----------:|--------------:|------------------:|
| Abbreviations (`डॉ.`) | 723 | 88.2% | 98.5% | 98.3% |
| Abbreviations of several parts (`कि.मी.`) | 1,137 | 92.2% | 99.0% | 99.1% |
| A colon for the visarga (`स्वत:`) | 39 | 84.6% | 100.0% | 100.0% |
| Latin words | 664 | 74.7% | 98.5% | 98.9% |
| Numbers with an ending (`१९९०मध्ये`) | 535 | 99.3% | 99.8% | 99.8% |
| Numbers with a period (`१.५`) | 220 | 95.5% | 100.0% | 100.0% |
| Numbers with a comma (`१२,०००`) | 244 | 89.3% | 100.0% | 100.0% |
| Numbers with a colon (`१०:३०`) | 33 | 97.0% | 97.0% | 97.0% |
| Percentages (`५०%`) | 138 | 97.8% | 99.3% | 99.3% |
| Quotation marks | 2,399 | 99.6% | 100.0% | 100.0% |
| Hyphens and dashes | 2,277 | 96.4% | 99.8% | 100.0% |
| Endings after a quotation mark (`‘सकाळ’ला`) | 156 | 98.1% | 100.0% | 100.0% |
| Periods inside the line | 19 | 94.7% | 94.7% | 94.7% |
| Periods at the end | 13,193 | 100.0% | 100.0% | 100.0% |
| All words | 267,662 | 99.5% | 100.0% | 100.0% |

## Errors That Are Left

On the 960 sentences of the dev split of CMUPAN, `marathi_pos.model` gives 1,013 of 11,280 words (9.0%)
another tag than the treebank. Of the 1,207 words that are not in the training text, 68% have the tag of the
treebank.

- **`NOUN` and `PROPN`**: 460 words. Devanagari has no capital letters, and many names are common nouns
  as well: `विजय` (victory, Vijay), `प्रकाश` (light, Prakash).
- **`ADJ` and `NOUN`**: 107 words.
- **`VERB` and `NOUN`**: 68 words.
- **`VERB` and `AUX`**: 48 words. `आले`, `गेले` and `जात` are verbs by themselves (came, went, going) and
  auxiliaries after another verb.
- **`DET` and `PRON`**: 39 words. `हे`, `ही` and `हा` (this) are a `DET` before their noun, also when other words
  are between the two.

In these places, both models cut words otherwise than the rules [above](#what-is-a-word). The numbers are
from sentences of the Wikipedia that are not in the training text. Of their 267,662 words,
`marathi.model` cuts 119 otherwise and `marathi_pos.model` 91:

- **An abbreviation before a name without a space** (`एस.पी.सिंह`): the two become one word in 14 of 63
  places.
- **An abbreviation that is also a word**: the period is cut from `न्या.` (Justice, before the name of a
  judge), since `न्या` is a form of "to take".
- **An abbreviation with a space inside** (`इ. स.`) is two words, as its space says.
- **Web addresses** are cut at their marks.

The [user dictionary](#user-dictionary) keeps a registered abbreviation such as `न्या.` whole.

## Character Types

Marathi has the character types of [Hindi](hindi.md#character-types): English's seven codes, with
letters, vowel signs and the two joiners of the Devanagari script as `A` and its digits as `N`. The
letters that Hindi does not have (`ळ`, the `ऱ` of `दुसऱ्या`, the `ॲ` of `ॲप`) are `A` as well.

Some letters can be written in two ways, such as `ॲ` and `अॅ`, or the eyelash ra of `दुसऱ्या` with a joiner. The
segmenter changes neither into the other, and the training sentences have both.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies
where it starts and ends at a space or a mark, as in English. An ending is a part of its word: `पुणे`
does not apply in `पुणेकर`. It joins what the models cut: with `आई-वडील` registered, it is one word.

## How the Settings Were Chosen

The settings were chosen on the dev splits, before the last corrections of the rules that choose and cut the
text. The numbers here were measured again on the final text. The test splits were used once, to score
the bundled models.

### Segmentation

The models use the base templates alone, as for Hindi. With `TW`, `WD1` or both added, the Tagged Word F1
on CMUPAN changed by 0.01 points, and that on UFAL not at all.

### POS Tagging

| Stage-2 features | Epochs | Tagged Word F1 on CMUPAN | on UFAL | Size |
|------------------|-------:|---------------:|---------------:|-----:|
| `full` | 10 | 90.90% | 86.25% | 14.8 MB |
| `full` | 5 | 90.73% | 86.00% | 13.5 MB |
| `full` | 20 | 90.89% | 86.25% | 15.9 MB |
| `balanced` | 10 | 90.08% | 83.50% | 14.7 MB |
| `fast` | 10 | 90.12% | 84.00% | 14.7 MB |

The bundled model has `full` at 10 epochs, like those of the other languages. The treebanks are in the corpus
three times. Once gave 90.61% on CMUPAN and 86.50% on UFAL, and five times 90.88% and 86.00%.

## Pre-trained Models

Both models are trained on the sentences above, the treebanks three times, and some of the lines
joined into one (37,847 lines). They are scored with `litsea evaluate`, space tokens excluded from
scoring, on the test splits of the two treebanks. "Rule" splits without a model: at spaces, and around
each character that is not a letter, a sign on a letter or a digit, but not inside a number. "Joined" is
the Word F1 of `marathi.model` with up to five sentences per line.

| Test data | Sentences | Rule | `marathi.model` Word F1 | Joined | `marathi_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| UFAL: stories for children | 47 | 100.00% | 100.00% | 100.00% | 100.00% | 87.77% |
| CMUPAN: agriculture, news, drama, travel | 990 | 98.27% | 99.88% | 99.84% | 99.89% | 90.88% |

The test split of UFAL is small, and one word is 0.27 points of these numbers. That of CMUPAN has sentences
of its train split, too. They are left out here. Its text is not in this repository (see
[License](../license.md#marathi-training-data-cc-by-sa-40-cc-by-20-fr)), and these commands make the
file of the second row:

```sh
cmupan=$(bash scripts/corpus/download_udtreebank.sh -l mr -o data/marathi)
litsea corpus convert -l marathi "$cmupan" data/marathi/cmupan.tsv
litsea corpus convert -l marathi "${cmupan/-train/-test}" data/marathi/cmupan_test_all.tsv
awk '{ text = $0; gsub(/\/[A-Z]+(\t|$)|[[:punct:][:space:]]/, "", text) } NR == FNR { train[text]; next } !(text in train)' \
  data/marathi/cmupan.tsv data/marathi/cmupan_test_all.tsv > data/marathi/cmupan_test.tsv
litsea evaluate models/marathi_pos.model data/marathi/cmupan_test.tsv
```

The file of the first row is `resources/eval/marathi_ufal_test.tsv`. None of its sentences is in the
training text.

### marathi.model

- **Training corpus**: the train splits of UD Marathi-CMUPAN and UD Marathi-UFAL, three times, 21,000
  lines of the Marathi Wikipedia and 5,000 of Tatoeba, some of them joined (37,847 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, 10 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (3,359 features) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 100.00% (precision 100.00%, recall 100.00%)
- **Boundary F1 (held-out)**: 100.00%
- **File size**: ~93 KB

### marathi_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 10 epochs
- **Word F1 (held-out)**: 100.00%
- **Tagged Word F1 (held-out)**: 87.77%
- **File size**: ~14.8 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#marathi_posmodel)

## Build the Models

These steps make `marathi.model` and `marathi_pos.model` from the treebanks and the tagged sentences in
this repository, the same files as the bundled ones. Paste the commands into one shell, from the top: later
ones use the variables that earlier ones set. All the files they make go to `data/marathi`, which git
ignores. The two trainings of step 4 use about 0.5 GB and 0.9 GB of memory.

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
cmupan=$(bash scripts/corpus/download_udtreebank.sh -l mr -o data/marathi)
ufal=$(bash scripts/corpus/download_udtreebank.sh -l mr-ufal -o data/marathi)
```

### 3. Make the Corpus

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) cuts and tags the words of the treebanks as
[above](#the-tags-of-the-treebanks). The treebanks are then put into the corpus three times, before the
tagged sentences, and [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins some of the
sentences into one line:

```sh
litsea corpus convert -l marathi "$cmupan" data/marathi/cmupan.tsv
litsea corpus convert -l marathi "$ufal" data/marathi/ufal.tsv
for _ in 1 2 3; do cat data/marathi/cmupan.tsv data/marathi/ufal.tsv; done > data/marathi/sentences.tsv
cat resources/train/marathi_wikipedia.tsv resources/train/marathi_tatoeba.tsv >> data/marathi/sentences.tsv
litsea corpus join data/marathi/sentences.tsv data/marathi/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l marathi --epochs 10 --tag-free data/marathi/corpus.tsv data/marathi/marathi.model
litsea train -l marathi --pos --epochs 10 --stage2-features full data/marathi/corpus.tsv data/marathi/marathi_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment data/marathi/marathi.model
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment data/marathi/marathi_pos.model
```

## Make the Tagged Sentences

`resources/train/marathi_wikipedia.tsv` and `marathi_tatoeba.tsv` are in the repository, so the steps above
do not need this. To make such files again, or others, `scripts/corpus/corpus_marathi.py` needs a dump of the
Marathi Wikipedia, an export of Tatoeba, PyTorch, Transformers and MuRIL. Training the taggers and tagging
took about half an hour without a GPU, on a processor with 32 threads. On another machine, a few tags can differ.
[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md)
has the commands.

## License of the Training Data

Both treebanks and the text of the Marathi Wikipedia are licensed under CC BY-SA 4.0, and the text of Tatoeba
under CC BY 2.0 FR. See [License](../license.md#marathi-training-data-cc-by-sa-40-cc-by-20-fr), also for
what could not be found out about the text of UD Marathi-CMUPAN.

## Example

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi.model
# डॉ.   पाटील   यांनी   काल   पुण्यात   आई - वडिलांना   एक   पुस्तक   दिले .

echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi_pos.model
# डॉ./PROPN  /X पाटील/PROPN  /X यांनी/PRON  /X काल/NOUN  /X पुण्यात/PROPN  /X आई/NOUN -/PUNCT वडिलांना/NOUN  /X एक/NUM  /X पुस्तक/NOUN  /X दिले/VERB ./PUNCT
```
