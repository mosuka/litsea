# Arabic

Litsea supports Arabic (العربية) word segmentation and POS tagging, trained on the news of UD
Arabic-PUD of Universal Dependencies r2.19 and on sentences of the Arabic Wikipedia and of Tatoeba
that a language model cut into words and tagged (issue #540). The language is `Language::Arabic`,
named `arabic` or, by its ISO 639-1 code, `ar`. The models are for Modern Standard Arabic: no text of
the dialects that allows any use was found.

Arabic is written from right to left, with spaces between words, but "and", some prepositions and the
pronouns after a word are written together with it: `وبكتابه` (and with his book) is `و` (and), `ب`
(with), `كتاب` (book) and `ه` (his). In the news of the treebank, spaces and marks alone give a Word F1
of 80.15%.

| Training data | Lines | Words | Words and tags |
|---------------|------:|------:|------|
| UD Arabic-PUD, the 500 sentences from the news | 500 | 10,015 | By hand |
| Arabic Wikipedia, 10,000 sentences and 1,000 headings | 11,000 | 305,980 | By a [language model](#tagged-text) |
| Tatoeba, 5,000 sentences of conversation | 5,000 | 40,970 | By the same language model |

## What Is a Word

The models follow the treebank:

- The **conjunctions** `و` and `ف`, the **prepositions** `ب`, `ل` and `ك`, and the `س` of the future are
  words of their own: `وقال` (and he said) is `و` and `قال`, `سيكتب` (he will write) is `س` and `يكتب`.
- A **pronoun after a word** is a word: `بيته` (his house) is `بيت` and `ه`, `إنه` (that he) is `إن` and
  `ه`, `لهم` (to them) is `ل` and `هم`.
- The **article** `ال` stays with its word: `والكتاب` (and the book) is `و` and `الكتاب`.
- The **endings** of verbs and nouns stay in their word: `كتبوا`, `كتابان`.
- The **letters stay as they are written**. After `ل`, the article loses its alef, and nothing puts it
  back: `للسلطة` (to the authority) is `ل` and `لسلطة`, not `السلطة`. In the same way, `سيارته` (his car)
  is `سيارت` and `ه`, not `سيارة`.
- `بما` (with what) is `ب` and `ما`, but `فيما` (while) and `مما` (of what) are one word.
- A **mark** is a word: `،`, `؟`, `«`, `/`, `%`. Three periods (`...`) are one. The marks of a range or
  a date are words, too: `2018-2019`, `22/3/2005`.
- A **number** keeps what is inside it: `1.5`, `50,000`, `11:38`. What is written together with it is
  another word: the article in `الـ84` (the 84), a preposition in `بـ25` (with 25), the era in `1973م`.
- An **abbreviation** keeps its periods: `د.` (Dr.), `ق.م.` (BC). At the end of a line, the last period ends
  the sentence and is a word.

## One Way to Cut

UD Arabic-PUD has some of these forms in two ways. `litsea corpus convert -l arabic` cuts them in one,
as above, which changes 11 of its 500 sentences from the news.

UD Arabic-PADT, the largest treebank of Arabic, cuts mostly in the same way. Its license (CC BY-NC-SA)
allows no commercial use, and the rights to the texts of the BAREC treebank are not clear. Both were
read to compare the cuts, and the models were scored on some of their sentences, but they are not
trained on them.

## Words That Are Written Together

In the training data, 47,299 of the 261,839 strings between two spaces or marks are two words or more:
44,204 are two, 3,065 three and 30 four. These are the words that are written together with another one:

| Before another word | Places | After another word | Places |
|---------------------|-------:|--------------------|-------:|
| `و` | 17,565 | `ه` | 6,536 |
| `ب` | 8,546 | `ها` | 4,861 |
| `ل` | 8,295 | `هم` | 1,181 |
| `ف` | 1,209 | `ي` | 694 |
| `ك` | 527 | `ك` | 691 |
| `س` | 444 | `نا` | 316 |

Whether a first letter is such a word depends on whether the rest is one: `وصل` (he arrived) is one word,
and `وقال` is two. So Arabic has the templates of [Hebrew](hebrew.md#known-words): `KW1` and `KW2` ask
whether the parts of a string are known words, and the models carry the words of their training data,
57,300 in `arabic.model`.

## Tagged Text

500 sentences do not have 32.3% of the words in other news, and models trained on them alone have a Tagged
Word F1 of 85.53%. No other treebank of Arabic allows any use. So litsea has two files of its own in
`resources/train/`, made by `scripts/corpus/corpus_arabic.py`:

1. **Choose**: of 188,295 sentences of the Arabic Wikipedia of December 1, 2026, 10,000 are
   taken: first some for each form that is rare in text, such as abbreviations, ranges and numbers
   with an article, and then those with words that the choice does not have yet. 1,000 headings show
   how a line ends without a mark. 5,000 sentences are chosen from Tatoeba, since the Wikipedia has
   almost no "I" and "you".
2. **Train a tagger**: [CAMeLBERT-MSA](https://huggingface.co/CAMeL-Lab/bert-base-arabic-camelbert-msa)
   (Apache License 2.0), a language model for Arabic, learns the cuts and the tags of the 500 sentences,
   three times with other random numbers. It also learns the cuts of 1,500 sentences of Tatoeba, for the
   strings that can be cut in one way only.
3. **Cut and tag**: of the cuts of a string that a dictionary allows, the one that is the most likely in
   the mean of the three is taken, and so is the tag. The dictionary is [Camel Morph
   MSA](https://github.com/CAMeL-Lab/camel_morph) (CC BY 4.0). Marks, numbers and abbreviations are tagged
   by rule.
4. **Change the spelling** of some lines, as [below](#spellings).

On news that it was not trained on, one such tagger has a Word F1 of 99.57% and a Tagged Word
F1 of 96.24%. Where it is wrong, so are the files.

These are means over three models, each trained on four fifths of the news and scored on the documents
of the other fifth, which neither the model nor its tagger has seen. "New words" are those that are not
in the news it was trained on:

| Training data | Word F1 | Tagged Word F1 | Tags of known words | Tags of new words | Size |
|---------------|--------:|---------------:|--------------------:|------------------:|-----:|
| News | 96.46% | 85.53% | 91.91% | 71.42% | 0.77 MB |
| Tagged text | 98.93% | 92.15% | 94.23% | 87.13% | 7.45 MB |
| Both | 99.08% | 92.67% | 94.93% | 87.40% | 7.52 MB |

The news are in the corpus ten times. Once gives a Tagged Word F1 of 92.33%, five times 92.56% and twenty
times 92.76%. On other text (the dev splits of UD Arabic-PADT and of BAREC), the four differ by 0.3 points
at most.

Some of the other lines are joined into one. A model without that has 0.25 points less where up to five
sentences of the news are in a line, and cuts the period of `1973 م. ثم` wrong in all 27 places of the
table below.

What the files do for the forms that the news hardly have, as the share of the places that are cut as
[above](#what-is-a-word), in a part of the Arabic Wikipedia that no sentence was chosen from. The places
are found with patterns in the text itself, and were not checked by hand:

| Place | Number | News only | `arabic.model` | `arabic_pos.model` |
|-------|-------:|----------:|--------------:|------------------:|
| Title (`د. سامي`) | 41 | 19.5% | 92.7% | 92.7% |
| Initial of a name (`س. بيرت`) | 16 | 16.7% | 87.5% | 93.8% |
| Era with periods (`ق.م.`) | 30 | 0.0% | 100.0% | 100.0% |
| Article and number (`الـ16`) | 45 | 85.2% | 100.0% | 100.0% |
| Preposition and number (`بـ25`) | 43 | 0.8% | 100.0% | 100.0% |
| Number and era (`1973م`) | 279 | 26.2% | 100.0% | 100.0% |
| Number and era (`1430هـ`) | 173 | 49.7% | 100.0% | 100.0% |
| Era and a period inside a line (`1973 م. ثم`) | 27 | 33.3% | 100.0% | 88.9% |
| Number and unit (`45كم`) | 30 | 50.0% | 83.3% | 83.3% |
| Percent sign (`35%`) | 260 | 96.9% | 100.0% | 100.0% |
| Arabic percent sign (`35٪`) | 207 | 89.3% | 100.0% | 100.0% |
| Decimal (`1.5`) | 1002 | 97.1% | 99.9% | 99.9% |
| Thousands (`50,000`) | 353 | 96.9% | 99.2% | 99.2% |
| Time (`11:38`) | 154 | 99.1% | 100.0% | 100.0% |
| Range (`2018-2019`) | 225 | 14.5% | 100.0% | 100.0% |
| Two years with a slash (`2008/2009`) | 122 | 12.9% | 91.8% | 91.8% |
| "And" before a Latin word (`وGoogle`) | 48 | 82.0% | 100.0% | 100.0% |
| Three periods (`...`) | 136 | 84.8% | 99.3% | 98.5% |
| Period between two sentences | 327 | 99.3% | 99.7% | 99.7% |

These are shares for the models before issue #591. In 30,000 lines of the Arabic Wikipedia, the present ones
cut 0.11% (`arabic.model`) and 0.09% (`arabic_pos.model`) of the words in another way.

## Spellings

Many people write `ا` for `أ`, `إ` and `آ`, `ى` for a final `ي` or the other way round, or `ه` for a final
`ة`. The marks of the short vowels are rare, but books for children and religious texts have them. So
`corpus_arabic.py` writes 20% of the tagged lines without the hamza of an alef, 5% with each of the three
changes of a final letter, and 3% with a vowel mark, any, on most letters. The words come back as they
were written. This is the Tagged Word F1 on the held-out news, changed in the same ways:

| Spelling | News | Tagged text as it is | With other spellings |
|----------|-----:|---------------------:|---------------------:|
| As it is | 85.53% | 92.82% | 92.67% |
| `ا` for `أ`, `إ`, `آ` | 81.24% | 90.58% | 91.76% |
| `ى` for a final `ي` | 83.01% | 91.19% | 92.31% |
| `ه` for a final `ة` | 75.76% | 82.18% | 88.93% |
| With vowel marks | 31.05% | 54.10% | 73.82% |

The script also leaves out the period at the end of 20% of the lines. Searches and titles have none, and
without this step, only the headings show how such a line ends. In the dev split of BAREC,
`arabic_pos.model` cuts 147 of 187 pronouns right at the end of a line without a period. A model trained
without this step cuts 126.

## Errors That Are Left

On the held-out news, the POS models of the three folds have 440 errors in 5,876 words: 64 words are cut
in another way, and 376 have another tag. The counts of this section, and
those of [Spellings](#spellings) and [User Dictionary](#user-dictionary), are for the models before
issue #591.

- **`NOUN` or `PROPN`** is 29% of the wrong tags. Arabic has no capital letters, and a name is often an
  ordinary word.
- **`ADJ` or `NOUN`** is 25%. Many words can be both, and an adjective comes after its noun.
- **`NOUN` or `VERB`** is 10%: without the vowel marks, `كتب` is "he wrote" and "books".
- **The pronoun `ي`** (my) after a word that the training data do not have often stays in it: `سيارتي` (my
  car). Many nouns and adjectives end in the same letter.
- **A conjunction and a preposition** before a word can hide it from the model: `arabic_pos.model` cuts
  `وبسيارته` (and with his car) into `و`, `بسيارت` and `ه`. In the dev splits of UD Arabic-PADT and of
  BAREC, it cuts 31 of 35 such strings right that the training data have, and 17 of 31 that they do not
  have.
- **`و` before a title** (`ود. سامي`, and Dr. Sami) is rare in the training data. In 12 places of the
  Arabic Wikipedia, `arabic.model` cuts 7 right and takes the period off in 5, and `arabic_pos.model` cuts 6
  right and leaves `و` in the word in 6.

## Character Types

Arabic uses English's seven codes, with the characters of the Arabic script in the classes that they have
in the Latin one (`arabic_char_type_id`), as [Persian](persian.md#character-types) does:

| Code | Characters | Examples |
|------|------------|----------|
| **A** | Letters, which have no upper case, and the tatweel | ب, ة, ـ |
| **N** | Digits | ٥ |
| **P** | The marks of the script | ، ؛ ؟ ٪ |

The vowel marks (`ـَ`, `ـّ`) are `O`. Everything else is as in [French](french.md#character-types).

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) is kept whole where
it is the whole string between two spaces or marks, as in English. Since many nouns come after a
conjunction or a preposition, its words are also known words for `KW1` and `KW2`: the model then mostly
cuts the words before and after them, but decides this itself. With the 238 nouns and names of the
held-out news that are not in the training data, 250 of their 253 places are cut right, against 244
without the dictionary, and the Word F1 goes from 99.08% to 99.23%.

## How the Settings Were Chosen

The settings were chosen on the three models of [above](#tagged-text), and on places in the Arabic
Wikipedia. "±" is the standard error of the difference to the first row over the three models. The
Wikipedia half of UD Arabic-PUD was used once, to score the bundled models.

### Segmentation

`arabic.model` is trained with `--tag-free` for 10 epochs: its Word F1 is 99.08% with 1.94 MB. Without
the option, it is 0.05 points higher (±0.03) with 2.04 MB. 5 epochs give 99.05%, and 20 give 99.08%.

The templates were compared on both models. In the segmentation model, `TW` alone has 98.57%, `TW` and
`WD1` 98.64%, and `TW`, `KW1` and `KW2` 99.08%, as with all of them. This is what they give in the POS
model:

| Templates | Word F1 | Tagged Word F1 | Size of the POS model |
|-----------|--------:|---------------:|-----:|
| `TW`, `WD1`, `KW1`, `KW2` | 99.08% | 92.67% | 7.52 MB |
| None of them | 97.01% | 90.79% (−1.87 ±0.43) | 6.37 MB |
| `TW` | 98.59% | 92.19% (−0.48 ±0.14) | 6.97 MB |
| `TW`, `WD1` | 98.76% | 92.35% (−0.31 ±0.07) | 7.58 MB |
| `TW`, `KW1`, `KW2` | 99.00% | 92.59% (−0.08 ±0.04) | 7.05 MB |
| `TW`, `WD1`, `KW1`, `KW2`, `QW` | 99.07% | 92.66% (−0.01 ±0.08) | 8.29 MB |
| `TW`, `WD1`, `KW1`, `KW2`, `WC` | 99.11% | 92.69% (+0.03 ±0.05) | 7.53 MB |

### POS Tagging

| Stage-2 features | Epochs | Tagged Word F1 | Size |
|------------------|-------:|---------------:|-----:|
| `full` | 10 | 92.67% | 7.52 MB |
| `full` | 5 | 92.62% (−0.05 ±0.09) | 6.90 MB |
| `full` | 20 | 92.68% (+0.02 ±0.07) | 8.04 MB |
| `balanced` | 5 | 91.24% (−1.43 ±0.13) | 6.69 MB |
| `balanced` | 10 | 91.40% (−1.26 ±0.06) | 7.29 MB |
| `balanced` | 20 | 91.41% (−1.25 ±0.12) | 7.77 MB |
| `fast` | 10 | 91.48% (−1.19 ±0.15) | 7.44 MB |
| `fast` | 20 | 91.53% (−1.13 ±0.19) | 7.89 MB |

The bundled model has `full` at 10 epochs. 20 epochs give 0.02 points more, which is within the standard
error, and a model that is 7% larger.

## Pre-trained Models

Both models are trained on the sentences [above](#tagged-text), the news ten times, and some of the other
lines joined into one (17,993 lines). They are scored with `litsea evaluate`, space tokens
excluded from scoring, on the 500 sentences of UD Arabic-PUD that are from Wikipedia. "Rule" splits
without a model: at spaces, and around each character that is not a letter, a sign on a letter or a digit,
but not inside a number. "Joined" is the Word F1 of `arabic.model` with up to five sentences per line.

| Test data | Sentences | Rule | `arabic.model` Word F1 | Joined | `arabic_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|----------------------:|-------:|--------------------------:|---------------:|
| PUD (Wikipedia) | 500 | 81.67% | 99.47% | 99.48% | 99.45% | 93.09% |

The file is `resources/eval/arabic_pud_wiki_test.tsv`. None of its sentences is in the training
data, nor any eight words in a row of them.

### arabic.model

- **Training corpus**: the news of UD Arabic-PUD, ten times, 11,000 lines of the Arabic Wikipedia
  and 5,000 of Tatoeba, some of them joined (17,993 lines, space-preserving TSV corpus)
- **Training options**: `--tag-free`, 10 epochs of Averaged Perceptron training, collapsed to one
  weight per feature, not pruned (38,271 features) -- see [Build the
  Models](#build-the-models)
- **Word F1 (held-out)**: 99.47% (precision 99.49%, recall 99.45%)
- **Boundary F1 (held-out)**: 99.81%
- **File size**: ~2.0 MB

### arabic_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 10 epochs
- **Word F1 (held-out)**: 99.45%
- **Tagged Word F1 (held-out)**: 93.09%
- **File size**: ~7.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#arabic_posmodel)

## Build the Models

These steps make `arabic.model` and `arabic_pos.model` from the treebank and the tagged sentences in this
repository, the same files as the bundled ones. Paste the commands into one shell, from the top: later
ones use the variables that earlier ones set. All the files they make go to `data/arabic`, which git
ignores. The two trainings of step 4 use about 0.4 GB and 0.6 GB of memory.

### 1. Get Litsea

You need git, bash and [Rust](../getting-started/installation.md#prerequisites). If you have done this for
another language, skip it and go on in the directory of your clone:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. Fetch the Data

This fetches the treebank, from UD release r2.19:

```sh
pud=$(bash scripts/corpus/download_udtreebank.sh -l ar -o data/arabic)
```

### 3. Make the Corpus

The `awk` command keeps the news of the treebank. [`litsea corpus
convert`](../litsea-cli/corpus.md#corpus-convert) cuts its words in one way. [`litsea corpus
join`](../litsea-cli/corpus.md#corpus-join) joins some of the other sentences into one line.
The corpus has the news ten times:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = n/' "$pud" > data/arabic/pud_news.conllu
litsea corpus convert -l arabic data/arabic/pud_news.conllu data/arabic/news.tsv
cat resources/train/arabic_wikipedia.tsv resources/train/arabic_tatoeba.tsv > data/arabic/tagged.tsv
litsea corpus join data/arabic/tagged.tsv data/arabic/joined.tsv
for _ in 1 2 3 4 5 6 7 8 9 10; do cat data/arabic/news.tsv; done > data/arabic/corpus.tsv
cat data/arabic/joined.tsv >> data/arabic/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also tags the words:

```sh
litsea train -l arabic --epochs 10 --tag-free data/arabic/corpus.tsv data/arabic/arabic.model
litsea train -l arabic --pos --epochs 10 --stage2-features full data/arabic/corpus.tsv data/arabic/arabic_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment data/arabic/arabic.model
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment data/arabic/arabic_pos.model
```

## Make the Tagged Sentences

The files in `resources/train/` are in the repository, so the steps above do not need this. To make such
files again, or some from other text, `scripts/corpus/corpus_arabic.py` needs a dump of the Arabic
Wikipedia, the Arabic sentences of Tatoeba, the dictionary, PyTorch, Transformers and CAMeLBERT. Training
the taggers and tagging took about 45 minutes without a GPU, on a machine with 32 threads. On another
machine, a few words and tags can differ.
[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) has
the commands.

## License of the Training Data

UD Arabic-PUD is licensed under CC BY-SA 3.0, the text of the Arabic Wikipedia under CC BY-SA 4.0 and
that of Tatoeba under CC BY 2.0 FR. See
[License](../license.md#arabic-training-data-cc-by-sa-30-cc-by-sa-40-cc-by-20-fr).

## Example

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic.model
# و قال   د.   سامي   إن ه   س يكتب   ل هم   رسالة   بعد   عودت ه   إلى   بيت ه .

echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic_pos.model
# و/CCONJ قال/VERB  /X د./NOUN  /X سامي/PROPN  /X إن/PART ه/PRON  /X س/PART يكتب/VERB  /X ل/ADP هم/PRON  /X رسالة/NOUN  /X بعد/ADP  /X عودت/NOUN ه/PRON  /X إلى/ADP  /X بيت/NOUN ه/PRON ./PUNCT
```
