# Hindi

Litsea supports Hindi (हिन्दी) word segmentation and POS tagging, trained on the news of UD
Hindi-PUD of Universal Dependencies r2.19 and on sentences of the Hindi Wikipedia that a language
model tagged (issue #539). The language is `Language::Hindi`, named `hindi` or, by its ISO 639-1
code, `hi`.

Hindi is written in the Devanagari script, with spaces between words. In the news of the treebank, no
two words with letters stand next to each other without a space, so what a space does not show is only
where a mark is a part of a word: the period of `डॉ.` (Dr.) is, and that of the end of a sentence is
not. What the models add is above all the tags.

| Training data | Lines | Words | Tags |
|---------------|------:|------:|------|
| UD Hindi-PUD, the 500 sentences from the news | 500 | 11,543 | By hand |
| Hindi Wikipedia, 10,000 sentences and 1,000 headings | 11,000 | 273,084 | By a [language model](#tagged-text-of-the-wikipedia) |

## What Is a Word

- A **mark** is a word: `है` `।`, `“` `हाँ` `”`, `(` `India` `)`. Two or more hyphens or periods in a
  row (`--`, `...`) are one word.
- A **hyphen** and a dash are words, also in a compound (`माता` `-` `पिता`, parents) and in a range
  (`2009` `-` `10`).
- An **abbreviation** keeps its periods, or the sign `॰` that Hindi has for them: `डॉ.`, `डॉ॰`,
  `कि.मी.` (km), `ई.पू.` (BC), `ए.पी.जे.` (A.P.J.).
- A **number** keeps what is inside it: `1.5`, `12,000`, `10:30`, `21वीं` (21st), `२१वीं`.
- A **percent sign** and a **currency sign** are words: `35` `%`, `₹` `1,500`.
- A **colon typed for the visarga** (`ः`) is a part of its word: `पुन:` for `पुनः` (again), `दु:ख` for
  `दुःख` (sorrow).
- A **postposition** is a word, written after a space (`भारत` `में`, in India). After a pronoun it is
  written together with it, and both are one word (`उसने`, `उसके`), as in the treebank.

## One Way to Cut

UD Hindi-PUD has some forms in two ways. `litsea corpus convert -l hindi` cuts them in one, as
above, which changes 13 of its 500 sentences from the news: the period of an abbreviation and its
letters are joined, three periods are one word, and amounts and ranges are cut at their signs.

UD Hindi-HDTB, the other treebank of Hindi, does the same with hyphens, numbers and
abbreviations. It allows no commercial use. It was read to compare the two, and the models were
scored on some of it, but they are not trained on it.

## Tagged Text of the Wikipedia

500 sentences do not have 19.5% of the words in other news, and models trained on them alone
get the tag of a third of these words wrong. There is no other text of Hindi with tags of
Universal Dependencies that allows any use. So litsea has a file of its own,
`resources/train/hindi_wikipedia.tsv`, made in three steps by `scripts/corpus/corpus_hindi.py`:

1. **Choose**: sentences of the Hindi Wikipedia of December 1, 2026, are cut into words by rules. Of
   273,450 sentences, 10,000 are taken: first some for each form that is rare in text, such as
   abbreviations, ranges and amounts, and then those with words that the choice does not have yet.
   1,000 headings show how a line ends without a mark.
2. **Train a tagger**: [MuRIL](https://huggingface.co/google/muril-base-cased) (Apache License 2.0), a
   language model for the languages of India, learns the tags of the 500 sentences, three times
   with other random numbers. On news that it was not trained on, it gives 96.7% of the words the
   tag of the treebank.
3. **Tag**: each word gets the tag that is the most likely in the mean of the three. Marks and
   numbers get theirs by rule.

The tags have the errors of that tagger. Where it is wrong often, so are the models.

These are means over three models, each trained on four fifths of the news and scored on the documents
of the other fifth, which neither the model nor its tagger has seen. "New words" are those
that are not in the news it was trained on:

| Training data | Word F1 | Tagged Word F1 | Tags of known words | Tags of new words | Size |
|---------------|--------:|---------------:|--------------------:|------------------:|-----:|
| News | 99.78% | 89.69% | 94.92% | 67.81% | 0.73 MB |
| Sentences of the Wikipedia | 99.98% | 93.94% | 95.88% | 85.93% | 6.17 MB |
| Both | 99.98% | 94.05% | 96.06% | 85.77% | 6.22 MB |

The news are in the corpus five times. Once, twice, three times or ten times make no difference that
is larger than its standard error.

The number of sentences was chosen in an earlier round, with other taggers: 2,500 gave 0.67 points less
than 10,000, 20,000 gave 0.07 points more, and 40,000 gave 0.37 points more, with a model of 10.8 MB.

What the file does for the forms that the news hardly have, as the share of the places that are cut as
[above](#what-is-a-word), in a part of the Hindi Wikipedia that no sentence was chosen from. The places
are found with patterns in the text itself, and were not checked by hand:

| Place | Number | News only | `hindi.model` | `hindi_pos.model` |
|-------|-------:|----------:|--------------:|------------------:|
| Title (`डॉ.`) | 300 | 3.8% | 100.0% | 100.0% |
| Initial (`पी.`) | 300 | 56.0% | 99.7% | 99.7% |
| Letters (`ए.पी.जे.`) | 259 | 8.5% | 100.0% | 100.0% |
| Unit, era (`कि.मी.`, `ई.पू.`) | 152 | 0.7% | 98.7% | 98.7% |
| Other abbreviation (`पृ.`, `किमी.`) | 300 | 46.8% | 96.0% | 99.7% |
| Percent sign (`35%`) | 300 | 93.7% | 100.0% | 100.0% |
| Currency sign (`₹500`) | 48 | 89.6% | 100.0% | 100.0% |
| Number (`1.5`, `12,000`) | 300 | 95.3% | 100.0% | 100.0% |
| Time (`10:30`) | 110 | 98.2% | 100.0% | 100.0% |
| Date, fraction (`12/05/2020`) | 66 | 88.4% | 95.5% | 97.0% |
| Ordinal (`21वीं`) | 300 | 97.7% | 100.0% | 100.0% |
| Range (`2009-10`) | 300 | 55.0% | 100.0% | 100.0% |
| Two hyphens (`--`) | 31 | 65.6% | 100.0% | 93.5% |
| Three periods inside a line | 14 | 97.6% | 85.7% | 85.7% |
| Three periods at the end of a line | 5 | 100.0% | 20.0% | 60.0% |
| Period after a verb | 260 | 99.0% | 98.5% | 99.6% |

These are shares for the models before issue #591. In 22,888 lines of the Hindi Wikipedia, the present ones
cut 0.04% (`hindi.model`) and 0.03% (`hindi_pos.model`) of the words in another way.

## Errors That Are Left

On the held-out news, the POS models of the three folds have 403 errors in 6,771 words, and 188 of
them are in words that are not in their news:

- **`NOUN` or `PROPN`** is 23% of the errors. Hindi has no capital letters, and 78% of the words that
  are `PROPN` in the treebank get this tag.
- **`AUX` or `VERB`** is 18%, most of it for `है` (is) and its other forms. The treebank decides by the
  role in the sentence. In the news, `है`, `हैं`, `था`, `थी` and `थे` are `AUX` in 204 of 208 places
  after a verb and in 51 of 58 after an adjective, but only in 17 of 104 after a noun.
- **`ADJ` or `NOUN`** is 13%.
- **Three periods at the end of a line** are sometimes cut into two words (`..` `.`), since the last
  period of a line mostly ends it. The texts have few places that show the other way.
- **Two hyphens** are one word where they have a space on both sides (all 57 places in two parts of the
  Hindi Wikipedia). With a space on one side only, `hindi.model` cuts them into two words in 5 of 16
  places, and `hindi_pos.model` in 3.

## Character Types

Hindi uses English's seven codes, with the characters of the Devanagari script in the classes that
they have in the Latin one (`devanagari_char_type_id`, in `litsea/src/language/devanagari.rs` for
other languages written in this script):

| Code | Characters | Examples |
|------|------------|----------|
| **A** | Letters, vowel signs and the other signs on letters, and the zero-width joiner and non-joiner (U+200D, U+200C) | क, ी, ं, ् |
| **N** | Digits | ५ |
| **P** | The danda, the double danda and the abbreviation sign | । ॥ ॰ |

Everything else is as in [French](french.md#character-types). In the other languages the joiner
is `O`. In Hindi, the two only change how the letters around them look, and with that type a model cut up
to 69% of the words that have one.

A letter with a dot below (`ड़`, `ज़`) can be written as one character or as two. The segmenter brings
every text to Unicode NFC first, where they are the same.

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies
where it starts and ends at a space or a mark, as in English. A vowel sign, a virama or a nukta is a
part of the word before it: `कर` does not apply in `कर्म`. It joins what the models cut: with
`माता-पिता` registered, it is one word.

## How the Settings Were Chosen

The settings were chosen on the three models of [above](#tagged-text-of-the-wikipedia), on places in
the Hindi Wikipedia and on 500 sentences of UD Hindi-HDTB. "±" is the standard error of the
difference to the first row over the three models. The Wikipedia half of UD Hindi-PUD was used
once, to score the bundled models.

### Segmentation

The models use the base templates alone. With `TW`, `WD1`, both, `KW1` and `KW2`, or the WC features added,
the POS models had the same scores: a Word F1 of 99.98% and a Tagged Word F1 of 94.05%. In the Wikipedia,
each of them cut some of the forms above better and others worse.

### POS Tagging

| Stage-2 features | Epochs | Tagged Word F1 | Size |
|------------------|-------:|---------------:|-----:|
| `full` | 10 | 94.05% | 6.22 MB |
| `full` | 5 | 93.93% (−0.12 ±0.07) | 5.72 MB |
| `full` | 20 | 94.17% (+0.12 ±0.03) | 6.65 MB |
| `balanced` | 5 | 92.68% (−1.37 ±0.05) | 5.45 MB |
| `balanced` | 10 | 92.64% (−1.41 ±0.16) | 5.95 MB |
| `balanced` | 20 | 92.86% (−1.19 ±0.15) | 6.33 MB |
| `fast` | 10 | 92.65% (−1.40 ±0.09) | 5.96 MB |
| `fast` | 20 | 92.77% (−1.28 ±0.09) | 6.31 MB |

The bundled model has `full` at 10 epochs. 20 epochs give 0.12 points more and a model that is 7%
larger.

## Pre-trained Models

Both models are trained on the sentences [above](#tagged-text-of-the-wikipedia), the news five times,
and some of the lines of the Wikipedia joined into one (11,060 lines). They are scored with
`litsea evaluate`, space tokens excluded from scoring, on the 500 sentences of UD Hindi-PUD that are
from Wikipedia. "Rule" splits without a model: at spaces, and around each character that is not a
letter, a sign on a letter or a digit, but not inside a number. "Joined" is the Word F1 of
`hindi.model` with up to five sentences per line.

| Test data | Sentences | Rule | `hindi.model` Word F1 | Joined | `hindi_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| PUD (Wikipedia) | 500 | 99.93% | 100.00% | 100.00% | 100.00% | 93.42% |

The models make no error in the words of these sentences, which have hardly any form that is hard to
cut: the rule has 99.93%. For such forms, see the table [above](#tagged-text-of-the-wikipedia).

The file is `resources/eval/hindi_pud_wiki_test.tsv`. None of its sentences is in the training text,
and no run of eight words of it is, either.

### hindi.model

- **Training corpus**: the news of UD Hindi-PUD, five times, and 11,000 lines of the Hindi
  Wikipedia, some of them joined (11,060 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, 10 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (3,855 features) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 100.00% (precision 100.00%, recall 100.00%)
- **Boundary F1 (held-out)**: 100.00%
- **File size**: ~105 KB

### hindi_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 10 epochs
- **Word F1 (held-out)**: 100.00%
- **Tagged Word F1 (held-out)**: 93.42%
- **File size**: ~6.2 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#hindi_posmodel)

## Build the Models

These steps make `hindi.model` and `hindi_pos.model` from the treebank and the tagged sentences in this
repository, the same files as the bundled ones. Paste the commands into one shell, from the top: later
ones use the variables that earlier ones set. All the files they make go to `data/hindi`, which git
ignores. The two trainings of step 4 use about 0.2 GB and 0.4 GB of memory.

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
pud=$(bash scripts/corpus/download_udtreebank.sh -l hi -o data/hindi)
```

### 3. Make the Corpus

The `awk` command keeps the news of the treebank. [`litsea corpus
convert`](../litsea-cli/corpus.md#corpus-convert) cuts its words in one way. [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the sentences of the Wikipedia into one line.
The corpus has the news five times:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = n/' "$pud" > data/hindi/pud_news.conllu
litsea corpus convert -l hindi data/hindi/pud_news.conllu data/hindi/news.tsv
litsea corpus join resources/train/hindi_wikipedia.tsv data/hindi/wikipedia.tsv
for _ in 1 2 3 4 5; do cat data/hindi/news.tsv; done > data/hindi/corpus.tsv
cat data/hindi/wikipedia.tsv >> data/hindi/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l hindi --epochs 10 --tag-free data/hindi/corpus.tsv data/hindi/hindi.model
litsea train -l hindi --pos --epochs 10 --stage2-features full data/hindi/corpus.tsv data/hindi/hindi_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment data/hindi/hindi.model
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment data/hindi/hindi_pos.model
```

## Make the Tagged Sentences

`resources/train/hindi_wikipedia.tsv` is in the repository, so the steps above do not need this. To make
such a file again, or one from other text, `scripts/corpus/corpus_hindi.py` needs a dump of the Hindi
Wikipedia, PyTorch, Transformers and MuRIL. Training the taggers and tagging took about 45 minutes
without a GPU, on a processor with 32 threads. On another machine, a few tags can differ.
[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md)
has the commands.

## License of the Training Data

UD Hindi-PUD is licensed under CC BY-SA 3.0, and the text of the Hindi Wikipedia under CC BY-SA 4.0. See
[License](../license.md#hindi-training-data-cc-by-sa-30-cc-by-sa-40).

## Example

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi.model
# डॉ.   शर्मा   अपने   माता - पिता   के   साथ   दिल्ली   गए ।

echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi_pos.model
# डॉ./PART  /X शर्मा/PROPN  /X अपने/PRON  /X माता/NOUN -/PUNCT पिता/NOUN  /X के/ADP  /X साथ/ADP  /X दिल्ली/PROPN  /X गए/AUX ।/PUNCT
```
