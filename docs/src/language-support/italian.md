# Italian

Litsea supports Italian (italiano) word segmentation and POS tagging, trained on four
treebanks of Universal Dependencies r2.19 (issue #446). The language is
`Language::Italian`, named `italian` or, by its ISO 639-1 code, `it`.

Italian is written with spaces between words. 3.3% of the strings between two spaces in the
training data have more than one word, not counting marks: an elided word is written together with
the next one (`l'uomo`), a pronoun with the verb before it (`farlo`), and a percent sign with its
number (`35%`).

The largest treebanks of Italian allow no commercial use, so the models are trained on four small
ones that do:

| Treebank | Text | Used | Sentences | Words |
|----------|------|------|----------:|------:|
| UD Italian-TWITTIRO | Ironic tweets | Train and dev splits | 1,282 | 25,617 |
| UD Italian-MarkIT | Essays of students | Train and dev splits | 952 | 28,755 |
| UD Italian-ParlaMint | Speeches in the Senate, 2013 to 2020 | Train split | 326 | 9,418 |
| UD Italian-PUD | News and Wikipedia, translated into Italian, mostly from English | The 500 sentences from the news | 500 | 10,830 |

## What Is a Word

- An **elided word** ends with its apostrophe: `l'` `uomo` (the man), `dell'` `anno`, `c'` `è`. So
  does a word with an apostrophe in place of a syllable or an accent: `po'`, `perche'`.
- A **pronoun after its verb** is a word: `far` `lo` (do it), `andar` `se` `ne` (go away),
  `prendete` `la`. The words keep the letters of the text, so the infinitive has no `e` at its end.
  So is one with the capital of a formal letter, `incontrar` `La`, but the models leave most of
  these on the verb (see [Capitals Inside a Word](overview.md#capitals-inside-a-word)).
- A **preposition and its article** are one word, tagged `ADP`: `del`, `alla`, `nei`, `dagli`,
  `dell'`. Universal Dependencies has two words for them, `di` and `il`, which do not spell
  `del`.
- A **compound with a hyphen** is one word (`Emilia-Romagna`, `e-mail`), and so is a **number** with
  a mark inside: `1.500`, `4,4`, `2004-2006`, `12:30`, `1/2`, `2°`. So is `150mila`.
- A **percent sign** and a **currency sign** are words: `35` `%`, `£` `5`.
- An **abbreviation** keeps its period: `dott.`, `n.`, `ecc.`, `a.C.`, `S.p.A.`

## One Way to Cut and to Tag

The four treebanks do not agree on all of this, also within themselves. `litsea corpus convert -l
italian` makes them alike:

- `ai`, `agli`, `dai`, `dagli`, `sui` and `sugli` are the only prepositions with an article that
  can be cut (`a` `i`). They are joined, 187 in the training data, so that all are treated alike.
- Compounds with a hyphen and numbers with a mark inside are joined, 30 in all.
- Possessives (`suo`, `loro`) are `DET`, and `ciò`, `altro`, `tutto`, `qualcuno`, `milione` and some
  others have the tag that most of their places have. 188 words of UD Italian-PUD change
  their tag, where a possessive is `PRON`, and 49 of the other three treebanks.
- 948 of the 952 sentences of UD Italian-MarkIT have spaces where Italian has none: `l' uomo`,
  `parola ,`. They are written as usual.

## Abbreviations and Other Added Sentences

The training data has 63 abbreviations and initials with a period, 33 amounts with `%`, `€` or `£`, and
40 commands with a pronoun. `litsea corpus augment -l italian` makes sentences from those of the
treebanks, for what they lack:

- **Abbreviations** (`--abbreviations`): 20 for each of 130 abbreviations, such as `dott.` and
  initials before a name, `n.` and `art.` before a number, `ecc.` after a noun and `S.p.A.` after a
  name, and as many that end after a word like it
- **Verbs with pronouns** (`--attached-words`): 660 sentences with a verb of the treebanks and one or
  two pronouns, which the treebanks may not have together, such as `veder` `la` or `parlando` `ne`,
  and 200 with a command to one person, such as `Guarda` `mi` or `Dim` `mi`
- **Whole words** that look like a verb and a pronoun and are none, 7 for each of 116: `carne`
  (meat), `diversi` (several), `Montecarlo`
- **Amounts, scores and units**, 800 sentences: `€ 5`, `35%`, `50 km/h`, `3-1`, `anni '80`, `2°`
- **Compounds**, 200 sentences: `Rossi-Bianchi`, `storico-culturale`
- **Ends**, 120 sentences that end with a letter, a Roman numeral or a foreign name that ends like an
  abbreviation (`Scott.` like `dott.`), and 300 with a short name (`--short-names`)

Some of them are cut off before or after the place, as in a heading. In 0.4 of the places of an integer,
the number has another form (`--numbers`): a decimal, thousands, a range, a fraction or a time.

These are the shares of the places that are cut as [above](#what-is-a-word) in 22,400 paragraphs of the
Italian Wikipedia, by POS models trained without the added sentences and with them, as means over
ten models:

| Place | Number | Without | With |
|-------|-------:|--------:|-----:|
| `dott. Rossi` (and other titles) | 106 | 50.94% | 98.40% |
| `G. Rossi` | 313 | 99.14% | 99.17% |
| `n. 5`, `art. 3`, `pag. 7` | 136 | 83.46% | 100% |
| `es.`, `ca.`, `km.` before a word in lower case or a number | 73 | 30.96% | 100% |
| `ecc.` inside a sentence | 65 | 71.08% | 100% |
| `a.C.` | 270 | 81.07% | 100% |
| `S.p.A.`, `U.S.A.` | 445 | 80.70% | 99.26% |
| `ecc.`, `a.C.` at the end of a line | 173 | 26.30% | 95.72% |
| `Dio.`: the end of a line after a word of two or three letters | 2,883 | 99.60% | 98.98% |
| `II.`: the end of a line after a Roman numeral | 252 | 89.09% | 99.09% |
| `Emilia-Romagna` | 5,116 | 93.80% | 98.93% |
| `2004-2006` | 1,242 | 98.83% | 99.92% |
| `4,4` | 416 | 98.08% | 99.74% |
| `1.500` | 515 | 99.94% | 100% |
| `1/2` | 90 | 99.56% | 100% |
| `12:30` | 52 | 99.81% | 100% |
| `35%` | 521 | 96.76% | 100% |
| `€ 5`, `£5` | 20 | 46.50% | 99.50% |
| `2°` | 635 | 99.67% | 98.77% |
| `km/h` | 41 | 96.34% | 98.05% |
| `km²` | 109 | 96.97% | 99.36% |
| `'80` | 149 | 99.19% | 99.33% |

The tags are those of the treebanks where they have the word: `dott.` and `n.` are `NOUN`, `ecc.` is
`ADV` and `a.C.` `ADJ`.

## Typography

The training data has `"` for four of five quotation marks, `'` for nearly every apostrophe, and `-`
for nearly every dash. `litsea corpus augment -l italian` rewrites 0.6 of the sentences that have something to
rewrite, each in one of three styles:

| Style | Quotation marks | Apostrophe | Dash | |
|-------|-----------------|------------|------|-|
| `curly` | `“` `”` | `’` | `–` | |
| `angle` | `«` `»` | `’` | `—` | |
| `accents` | | | | An apostrophe for the accent of a last letter: `perche'`, `E'` |

| The held-out sentences | Word F1 | Tagged Word F1 |
|------------------------|--------:|---------------:|
| As they are | 99.66% | 91.62% |
| `“l’uomo”` | 99.66% | 91.59% |
| `«l’uomo»` | 99.66% | 91.58% |
| `perche'` for `perché` | 99.67% | 91.47% |
| `perche` for `perché` | 99.66% | 88.69% |
| All in lower case | 99.61% | 89.05% |

`l'uomo` and `l’uomo` differ in one character, and the words that the segmenter returns have the
characters of the text. The segmenter has no rewriting of its own for Italian. As for every language,
it scores text in Unicode NFC.

## Errors That Are Left

- **Words that the training data does not have** are 15% of the words in held-out news. 20% of them get
  a wrong tag, and 5% of the others. The most frequent mistakes are between adjectives, nouns and
  verbs, between the two tags of `che` (`PRON` and `SCONJ`), and between `VERB` and `AUX`.
- **A pronoun after a verb** stays with it in 6% of the places in the Italian Wikipedia. In the
  dialogues of a novel, *Le avventure di Pinocchio*, `italian_pos.model` cuts it off after 92% of the
  infinitives and 100% of the gerunds, but only after 76% of the commands: `Dammelo` and
  `Lasciami` are one word.
- **Whole words cut like a verb and a pronoun**, about 68 in a million words: `antite` `si` for
  `antitesi` (antithesis). A [user dictionary](#user-dictionary) keeps them whole.
- **An abbreviation at the end of a line** may lose its period if the added sentences do not have it
  (`Ltd.`, `Corp.`) or if it ends like a name (`Bros.`), and `ecc.` may lose it before another sentence.
- **English in Italian text** may be cut like Italian: `Queen'` `s`.
- **Names with a digit after a hyphen** may be cut at the hyphen: `COVID` `-` `19`.
- **Text without any accents** (`perche`, `e` for `è`) is cut as well as other text, but the tags are
  worse: 88.69% instead of 91.62% Tagged Word F1, since `e` (and) and `è` (is) are one word there.

## Character Types

Italian uses the character types of French (`latin_char_type_id`), whose vowels with an accent are
letters like the others, and whose apostrophes, `'` and `’`, have a type of their own. With
English's types, no score changed by more than 0.08 points. They do not count the accented letters as
letters, which matters for the [user dictionary](#user-dictionary).

## User Dictionary

A word of the [user dictionary](../litsea-cli/segment.md#user-dictionary---user-words) applies
where it starts and ends at a space or a mark, as in English. It joins what the models cut: with
`antitesi`, `COVID-19` or `Sacro Cuore` registered, each is one word. After an elision it applies as
well: `l'antitesi` is `l'` and `antitesi`.

## How the Settings Were Chosen

The settings were chosen on sentences that the models had not been trained on: each of the four
treebanks was cut into five parts, and models trained on four parts of each scored the fifth, with
two seeds of the random choices in the corpus. The scores are means over these ten models, and "±"
is the standard error of the difference. 22,400 paragraphs of the Italian Wikipedia, 1.1 million
words, and *Le avventure di Pinocchio* were used as well. There, the words that the lexicon
[Morph-it!](https://docs.sslmit.unibo.it/doku.php?id=resources:morph-it) has as a verb with a
pronoun only, or never as one, tell how many pronouns are cut off and how many whole words are cut.
The lexicon is not used for training. No setting was chosen on the test splits or on the Wikipedia
half of UD Italian-PUD.

### Segmentation

Word F1 of segmentation models, and what they do in the Italian Wikipedia:

| Templates | News | MarkIT | ParlaMint | TWITTIRO | Pronouns cut off | Whole words cut, in a million | Size |
|-----------|-----:|-------:|----------:|---------:|-----------------:|------------------------------:|-----:|
| Base | 99.78% | 99.72% | 99.67% | 98.94% | 83.0% | 369 | 73 KB |
| `TW` | 99.88% | 99.82% | 99.81% | 99.22% | 91.7% | 175 | 176 KB |
| `WD1` | 99.78% | 99.83% | 99.73% | 99.10% | 90.6% | 197 | 138 KB |
| **`TW` and `WD1`** | 99.85% | 99.87% | 99.88% | 99.29% | 94.9% | 97 | 222 KB |
| `TW`, `WD1`, `KW1` and `KW2` | 99.59% | 99.75% | 99.64% | 98.97% | 98.3% | 2,277 | 293 KB |

With `TW` or `WD1` alone, more whole words are cut than with both. `KW1` and `KW2` cut off more
pronouns, but 2,277 whole words in a million as well. Italian uses `TW` and `WD1`.

### POS Tagging

Tagged Word F1:

| Stage-2 features | Epochs | News | MarkIT | ParlaMint | TWITTIRO | Size |
|------------------|-------:|-----:|-------:|----------:|---------:|-----:|
| `fast` | 10 | 89.89% | 90.26% | 90.86% | 88.77% | 2.0 MB |
| `balanced` | 10 | 89.92% | 90.36% | 91.05% | 88.79% | 2.0 MB |
| `full` | 5 | 92.06% | 92.20% | 93.28% | 90.58% | 2.2 MB |
| **`full`** | **10** | 92.12% | 92.23% | 93.26% | 90.61% | 2.3 MB |
| `full` | 20 | 91.94% | 92.25% | 93.33% | 90.57% | 2.3 MB |

`full` scored 1.82 to 2.21 points above `balanced`. 5 and 20 epochs were within 0.18
points of 10.

### Treebanks and Added Sentences

Tagged Word F1 of the POS model with one thing changed, and the whole words that it cuts in a million
words of the Italian Wikipedia:

| Changed | News | MarkIT | ParlaMint | TWITTIRO | Whole words cut |
|---------|-----:|-------:|----------:|---------:|----------------:|
| **Nothing** | 92.12% | 92.23% | 93.26% | 90.61% | 68 |
| Without the [added sentences](#abbreviations-and-other-added-sentences) | 91.85% (−0.27 ±0.10) | 92.13% (−0.10 ±0.07) | 93.06% (−0.20 ±0.11) | 90.65% (+0.04 ±0.06) | 351 |
| Without [typeset](#typography) text | 92.09% (−0.03 ±0.05) | 92.22% (−0.01 ±0.04) | 93.40% (+0.14 ±0.07) | 90.57% (−0.03 ±0.07) | 68 |
| Without other forms of numbers | 92.13% (+0.02 ±0.03) | 92.23% (+0.00 ±0.02) | 93.29% (+0.03 ±0.05) | 90.57% (−0.04 ±0.05) | 61 |
| Without the news of UD Italian-PUD | 90.56% (−1.56 ±0.07) | 92.03% (−0.20 ±0.06) | 92.84% (−0.42 ±0.10) | 90.31% (−0.30 ±0.12) | 95 |
| Without UD Italian-MarkIT | 91.17% (−0.95 ±0.13) | 89.51% (−2.72 ±0.12) | 92.05% (−1.20 ±0.09) | 90.23% (−0.37 ±0.08) | 112 |
| Without UD Italian-ParlaMint | 91.77% (−0.35 ±0.06) | 92.02% (−0.21 ±0.08) | 91.12% (−2.14 ±0.17) | 90.47% (−0.13 ±0.07) | 60 |
| Without UD Italian-TWITTIRO | 91.30% (−0.82 ±0.13) | 91.83% (−0.41 ±0.09) | 92.99% (−0.27 ±0.13) | 73.87% (−16.73 ±0.33) | 132 |

The added sentences raise three of the four scores a little, and the typeset style and the other
forms of numbers hardly change them, since the treebanks have few such forms. They change what the
models do with [abbreviations](#abbreviations-and-other-added-sentences), whole words and `perche'`:
without the sentences in a typeset style, the Tagged Word F1 on text with `perche'` is 90.60%
instead of 91.47%. Each treebank raises the scores on the others.

Other treebanks were not used. UD Italian-Old (Dante) lowered the scores by 0.6 to 1.0 points, and
UD Italian-Valico (sentences of learners) changed them by less than the noise. UD Italian-ISDT, -VIT,
-PoSTWITA and -ParTUT allow no commercial use.

## Running Text

How the bundled models cut paragraphs of the Italian Wikipedia that were not used to choose the
settings (63,009 paragraphs). The places are found with patterns in the text itself, and
were not checked by hand:

| Place | Number | `italian.model` | `italian_pos.model` |
|-------|-------:|----------------:|--------------------:|
| A pronoun after a verb (`farlo`) | 11,741 | 96.7% | 95.7% |
| `parola. Altra`: the period of a sentence end inside a paragraph | 48,704 | 99.46% | 99.78% |
| `l'uomo`, `dell'anno` | 72,411 | 99.81% | 99.90% |
| `dott. Rossi` (and other titles) | 535 | 99.63% | 99.63% |
| `G. Rossi` | 1,066 | 98.69% | 98.78% |
| `n. 5`, `art. 3`, `pag. 7` | 369 | 100% | 100% |
| `ecc.` inside a sentence | 101 | 100% | 100% |
| `es.`, `ca.`, `km.` before a word in lower case or a number | 113 | 87.61% | 93.81% |
| `a.C.` | 426 | 100% | 100% |
| `S.p.A.`, `U.S.A.` | 1,213 | 98.93% | 99.26% |
| `ecc.`, `a.C.`, `Ltd.` at the end of a line | 72 | 90.28% | 90.28% |
| `Dio.`: the end of a line after a word of two or three letters | 1,520 | 98.36% | 98.29% |
| `Emilia-Romagna` | 9,024 | 98.28% | 97.57% |
| `2004-2006` | 6,782 | 99.97% | 99.94% |
| `4,4` | 1,042 | 100% | 100% |
| `1.500` | 1,491 | 100% | 100% |
| `12:30` | 246 | 100% | 100% |
| `35%` | 953 | 99.79% | 99.69% |
| `€ 5`, `£5` | 75 | 98.67% | 97.33% |
| `2°` | 2,568 | 98.95% | 99.14% |
| `km²` | 213 | 100% | 100% |
| `'80` | 325 | 99.69% | 99.69% |

`ecc.` counts where a word in small letters or a mark follows it. Where another sentence follows,
both models cut its period in 9 of 33 places.

## Pre-trained Models

Both models are trained on the sentences [above](#abbreviations-and-other-added-sentences)
(10,672, some of them joined into 8,777 lines). They are scored with `litsea evaluate`, space
tokens excluded from scoring. "Rule" splits without a model: at spaces, around each punctuation or
symbol character but a hyphen between letters, after an apostrophe and between a letter and a digit,
but not inside a number with decimals or thousands. "Joined" is the Word F1 of `italian.model` with
up to five sentences per line.

| Test data | Sentences | Rule | `italian.model` Word F1 | Joined | `italian_pos.model` Word F1 | Tagged Word F1 |
|-----------|----------:|-----:|------------------------:|-------:|----------------------------:|---------------:|
| PUD (Wikipedia) | 500 | 99.09% | 99.86% | 99.84% | 99.84% | 90.77% |
| ParlaMint, test split | 375 | 99.33% | 99.95% | 99.95% | 99.95% | 93.96% |
| MarkIT, test split | 340 | 98.77% | 99.89% | 99.89% | 99.92% | 92.19% |
| TWITTIRO, test split | 142 | 82.23% | 99.48% | 99.46% | 99.44% | 89.17% |

The file in `resources/eval/` (`italian_pud_wiki_test.tsv`) has the 500 sentences of UD Italian-PUD
that are from Wikipedia. The three test splits are not in this repository, since they are tweets,
essays and speeches of single persons. These commands rebuild that of ParlaMint, and score the
models on it. With `-l it` and `-l it-markit`, they do the same for the other two:

```sh
parlamint=$(bash scripts/corpus/download_udtreebank.sh -l it-parlamint -o /tmp)
litsea corpus convert -l italian "${parlamint%-train.conllu}-test.conllu" /tmp/italian_parlamint_test.tsv
litsea evaluate models/italian.model /tmp/italian_parlamint_test.tsv
litsea evaluate models/italian_pos.model /tmp/italian_parlamint_test.tsv
```

### italian.model

- **Training corpus**: the train and dev splits of UD Italian-TWITTIRO and -MarkIT, the train split of
  -ParlaMint and the news of -PUD, some sentences in a typeset style, sentences added for
  abbreviations, verbs with pronouns and other forms, and some sentences joined (8,777 lines,
  space-preserving TSV corpus)
- **Training options**: `--tag-free`, `TW` and `WD1` templates, 10 epochs of Averaged Perceptron
  training, collapsed to one weight per feature, not pruned (8,324 features) -- see [Build
  the Models](#build-the-models)
- **Word F1 (held-out)**: 99.86% on the Wikipedia sentences of PUD (precision 99.89%, recall
  99.82%), 99.48% on tweets
- **Boundary F1 (held-out)**: 99.95% on PUD, 99.78% on tweets
- **File size**: ~235 KB

### italian_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 10 epochs
- **Word F1 (held-out)**: 99.84% on the Wikipedia sentences of PUD, 99.44% on tweets
- **Tagged Word F1 (held-out)**: 90.77% on PUD, 89.17% on tweets
- **File size**: ~2.5 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#italian_posmodel)

## Build the Models

These steps make `italian.model` and `italian_pos.model` from the treebanks, the same files as the
bundled ones. Paste the commands into one shell, from the top: later ones use the variables that
earlier ones set. All the files they make go to `data/italian`, which git ignores. The two trainings
of step 4 use about 220 MB and 360 MB of memory.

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

This fetches the four treebanks, from UD release r2.19:

```sh
twittiro=$(bash scripts/corpus/download_udtreebank.sh -l it -o data/italian)
markit=$(bash scripts/corpus/download_udtreebank.sh -l it-markit -o data/italian)
parlamint=$(bash scripts/corpus/download_udtreebank.sh -l it-parlamint -o data/italian)
pud=$(bash scripts/corpus/download_udtreebank.sh -l it-pud -o data/italian)
```

### 3. Make the Corpus

The `awk` command keeps the news of PUD. [`litsea corpus
convert`](../litsea-cli/corpus.md#corpus-convert) cuts and tags the words of the treebanks in one way.
[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) rewrites some of the sentences in a
typeset style, and adds others. [`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) joins some
of the sentences into one line:

```sh
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = n/' "$pud" > data/italian/pud_news.conllu
litsea corpus convert -l italian "$twittiro" "${twittiro/train/dev}" "$markit" "${markit/train/dev}" "$parlamint" data/italian/pud_news.conllu data/italian/converted.tsv
litsea corpus augment -l italian data/italian/converted.tsv data/italian/augmented.tsv
litsea corpus join data/italian/augmented.tsv data/italian/corpus.tsv
```

### 4. Train the Models

The first command makes the segmentation model, the second the model that also
tags the words:

```sh
litsea train -l italian --epochs 10 --tag-free data/italian/corpus.tsv data/italian/italian.model
litsea train -l italian --pos --epochs 10 --stage2-features full data/italian/corpus.tsv data/italian/italian_pos.model
```

### 5. Segment a Text

The output is that of the [Example](#example):

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment data/italian/italian.model
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment data/italian/italian_pos.model
```

## License of the Training Data

UD Italian-TWITTIRO and -ParlaMint are licensed under CC BY-SA 4.0, UD Italian-MarkIT under CC BY 4.0,
and UD Italian-PUD under CC BY-SA 3.0. See
[License](../license.md#italian-training-data-cc-by-sa-40-cc-by-40-cc-by-sa-30) for the sources of the
texts.

## Example

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian.model
# Dopo   l' esame   il   dott.   Rossi   vuole   andar se ne .

echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian_pos.model
# Dopo/ADP  /X l'/DET esame/NOUN  /X il/DET  /X dott./NOUN  /X Rossi/PROPN  /X vuole/AUX  /X andar/VERB se/PRON ne/PRON ./PUNCT
```
