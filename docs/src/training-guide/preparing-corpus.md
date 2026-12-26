# Preparing a Corpus

A good training corpus is essential for model accuracy. This guide explains how to prepare one using [Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks.

## Data Source: UD Treebanks

Litsea uses UD Treebanks as the data source for both word segmentation and POS tagging. UD Treebanks provide high-quality, manually annotated data in CoNLL-U format for many languages.

### Available Treebanks

| Language | Treebank | Repository |
|----------|----------|------------|
| Japanese | UD Japanese-GSD | `UD_Japanese-GSD` |
| Chinese (Traditional) | UD Chinese-GSD | `UD_Chinese-GSD` |
| Chinese (Simplified) | UD Chinese-GSDSimp (the sentences of GSD in Simplified characters) | `UD_Chinese-GSDSimp` |
| Korean | UD Korean-GSD | `UD_Korean-GSD` |
| English | UD English-EWT | `UD_English-EWT` |
| Thai | UD Thai-TUD | `UD_Thai-TUD` |
| Classical Chinese | UD Classical_Chinese-Kyoto | `UD_Classical_Chinese-Kyoto` |
| Vietnamese | UD Vietnamese-VTB | `UD_Vietnamese-VTB` |
| Cantonese | UD Cantonese-HK (a test split only) | `UD_Cantonese-HK` |
| French | UD French-GSD, UD French-ParisStories and UD French-Rhapsodie | `UD_French-GSD`, `UD_French-ParisStories`, `UD_French-Rhapsodie` |
| Spanish | UD Spanish-AnCora and UD Spanish-GSD | `UD_Spanish-AnCora`, `UD_Spanish-GSD` |
| Portuguese | UD Portuguese-Bosque, -Porttinari, -PetroGold, -PortJur, -DANTEStocks and -Alienista | `UD_Portuguese-Bosque`, `UD_Portuguese-Porttinari`, `UD_Portuguese-PetroGold`, `UD_Portuguese-PortJur`, `UD_Portuguese-DANTEStocks`, `UD_Portuguese-Alienista` |

Lao has no UD treebank of this kind; its models are trained on
HVULao_NLP instead (see [A Data Set That Is Not a UD
Treebank](#a-data-set-that-is-not-a-ud-treebank)).
Classical Tibetan has none either; its models are trained on the corpus of
the project Tibetan in Digital Communication (see the same section).

### Step 1: Download a UD Treebank

Use `scripts/download_udtreebank.sh` to download a UD Treebank. It prints the path to the training CoNLL-U file to stdout (for `yue`, whose treebank has only a test split, the path to the test file):

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
```

Supported languages: `ja` (Japanese, default), `ko` (Korean), `zh` (Chinese, UD Chinese-GSD), `zh-hans` (Chinese, UD Chinese-GSDSimp), `en` (English), `th` (Thai, UD Thai-TUD), `lzh` (Classical Chinese, UD Classical_Chinese-Kyoto), `vi` (Vietnamese, UD Vietnamese-VTB), `yue` (Cantonese, UD Cantonese-HK), `fr` (French, UD French-GSD), `fr-parisstories` (French, UD French-ParisStories), `fr-rhapsodie` (French, UD French-Rhapsodie), `es` (Spanish, UD Spanish-AnCora), `es-gsd` (Spanish, UD Spanish-GSD), `pt` (Portuguese, UD Portuguese-Porttinari), `pt-bosque` (Portuguese, UD Portuguese-Bosque), `pt-petrogold` (Portuguese, UD Portuguese-PetroGold), `pt-portjur` (Portuguese, UD Portuguese-PortJur), `pt-dantestocks` (Portuguese, UD Portuguese-DANTEStocks), `pt-alienista` (Portuguese, UD Portuguese-Alienista). Without `-l`, the `LANG_CODE` environment variable, when set, replaces the `ja` default. Use `-o` to specify the output directory (default: current directory).

The script clones UD release r2.19 of the treebank, the release the bundled POS models (`models/*_pos.model`), `models/chinese.model`, `models/thai.model`, `models/classical_chinese.model`, `models/vietnamese.model`, `models/cantonese.model`, `models/french.model`, `models/spanish.model`, `models/portuguese.model` and the gold files in `resources/eval/` were built from. A treebank's default branch moves on with each release, and releases differ: r2.18, for example, tags three words of the Korean-GSD test split differently, so the Korean POS gold built from it does not match `resources/eval/`. Use `-r` to clone another release tag, such as `-r r2.18`. If the treebank directory already exists in the output directory, the script reuses it only when it is a checkout of that release; otherwise it stops with an error and leaves the directory as it is. Remove the directory or pass another `-o` to download the release.

## Corpus for Word Segmentation

For word segmentation (AdaBoost), the corpus must be a plain text file with:

- **One sentence per line** (or a few: see [Several Sentences per Line](#several-sentences-per-line))
- **Words separated by spaces**

```text
太郎 は 走っ た 。
Litsea は コンパクト な 単語 分割 ソフトウェア です 。
```

A byte order mark at the start of the file, which some editors write when saving as "UTF-8 with BOM", is ignored, in this format and in the TSV and POS formats below (issue #281).

### Convert CoNLL-U to Word Segmentation Corpus

Use `scripts/corpus_udtreebank.sh` to convert a CoNLL-U file to corpus format:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt
```

This converts the CoNLL-U data into space-separated words (one sentence per line).

### Space-Preserving TSV Corpus

The space-separated format above discards the original spacing of the
sentence: the words are later concatenated without spaces for training. For
Korean, English, French, Spanish and Portuguese this loses the strongest
boundary signal (Korean's inter-eojeol space, the inter-word space of the
other four),
for Thai the spaces between phrases (11.3% of the word boundaries in the UD
Thai-TUD train split), and for Vietnamese the spaces between syllables,
which are inside words as well as between them (it would split `sinh viên`
into two words), so for a language whose text has spaces ([How Languages
Differ](../language-support/overview.md#how-languages-differ) lists them)
use the `-s` flag instead, which emits a **tab-separated corpus** in which
every original space (reconstructed from the treebank's `SpaceAfter`
annotations) is kept as its own token:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ko -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" ko_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l en -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" en_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l th -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" th_corpus.tsv

conllu_file=$(bash scripts/download_udtreebank.sh -l vi -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" vi_corpus.tsv
```

For English specifically, `-s` also handles multiword tokens (contractions
like `don't`, represented in CoNLL-U as a range line covering two word
lines): the range's member words are joined with no space token between
them, and the range's own `SpaceAfter` annotation is applied after the
last member word. See
[English](../language-support/english.md#space-preserving-training) for
the details. A multiword token whose words do not spell it, such as
French `du` (`de` + `le`), is kept whole as one token, with the tag of its
first word under `-p` (issue #437; see
[French](../language-support/french.md#contractions)). If only an acute
accent of its first word keeps the words from spelling it, as in Spanish
`situándose` (`situando` + `se`), it is cut and keeps the accent:
`situándo`, `se` (issue #474; see
[Spanish](../language-support/spanish.md#contractions-and-attached-pronouns)).
A pronoun after a hyphen, as in Portuguese `achá-la` (`achar` + `la`), is cut
off with its hyphen: `achá`, `-la` (issue #465; see
[Portuguese](../language-support/portuguese.md#contractions-and-pronouns)).
All three hold without `-s` too.

Extract features from a TSV corpus with `litsea extract --format tsv`. The
`-s` combines with `-p` to emit a space-preserving TSV of `word/POS`
tokens — the two-stage POS training corpus for space-delimited languages
(issue #198), consumed by `litsea extract --pos --format tsv`.

### Punctuation Attached to Words

UD Vietnamese-VTB's text is tokenized, with a space on both sides of every
punctuation mark (`... 40 gia đình .`), while running text attaches the
mark to the word next to it (`gia đình.`). `scripts/attach_punctuation.py`
rewrites a space-preserving TSV corpus the way running text writes it:
the space token before `,` `.` `:` `;` `?` `!` `...` `)` and after `(` is
removed, and straight double quotes, alternating between opening and
closing within a line, lose the space on their inner side (a line with an
odd number of them keeps its quotes as they are). `--fraction`
rewrites each line with that probability, from a generator seeded with
`--seed`, and copies the other lines unchanged; `--pos` reads `word/POS`
tokens (`-p -s`). The Vietnamese models are trained on VTB with a quarter
of the lines rewritten (issue #333; see
[Vietnamese](../language-support/vietnamese.md#punctuation)):

```sh
scripts/attach_punctuation.py --fraction 0.25 --seed 1 vi_corpus.tsv vi_corpus_attached.tsv
```

### Typeset Apostrophes and Spaces (French)

The UD French treebanks write every apostrophe as U+0027 and every space
as U+0020, while typeset French writes U+2019 for the apostrophe and a
no-break space (U+00A0 or U+202F) before `:` `;` `!` `?` `%`, inside the
guillemets and inside numbers. `scripts/typeset_french.py` rewrites a
space-preserving TSV corpus in one of those styles: `--style` rewrites
every line in one style, and `--fraction` rewrites each line with that
probability, in the `curly`, `nbsp` or `nnbsp` style with equal chance,
from a generator seeded with `--seed`; `--pos` reads `word/POS` tokens
(`-p -s`). The French models are trained on GSD, ParisStories and
Rhapsodie with half of the lines rewritten (issue #437; see
[French](../language-support/french.md#typography)):

```sh
fr=$(bash scripts/download_udtreebank.sh -l fr -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$fr" fr_corpus.tsv
scripts/typeset_french.py --fraction 0.5 --seed 1 fr_corpus.tsv fr_corpus_typeset.tsv
```

[Pre-trained Models](../pre-trained-models.md#training-procedure) gives the
commands for all three treebanks.

### Typeset Quotation Marks and Dashes (Spanish)

`scripts/typeset_spanish.py` does the same for Spanish, whose treebanks
have few or none of the marks of typeset text: it writes guillemets or
curly quotation marks for `"`, an em dash for a hyphen next to a space, `…`
for `...`, and a space before `%` and between the digit groups of a number.
Its styles are `curly`, `angle` and `thin`, and its options are those of
`typeset_french.py`. The Spanish models are trained on AnCora and GSD with
half of the lines rewritten (issue #474; see
[Spanish](../language-support/spanish.md#typography)):

```sh
es=$(bash scripts/download_udtreebank.sh -l es -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$es" es_corpus.tsv
scripts/typeset_spanish.py --fraction 0.5 --seed 1 es_corpus.tsv es_corpus_typeset.tsv
```

### Several Sentences per Line

A treebank corpus has one sentence per line, so the period that ends a
sentence is nearly always at the end of a line, and a period before a space
is nearly always that of an abbreviation (`Mrs.`). A model trained on it
leaves the period of a sentence end inside a line in the word before it
(`home.` in `I went home. She stayed.`). `scripts/join_sentences.py` appends
a sentence to the line before it, after a space token, when that line ends
with a sentence-final mark (`.` `?` `!` `…`, their full-width forms, maybe
before closing quotation marks or brackets). `--fraction` is the probability
of it for each sentence, from a generator seeded with `--seed`; `--pos`
reads `word/POS` tokens (`-p -s`); `--max-sentences` limits the sentences of
a line. Run it last, after the scripts above and after concatenating the
treebanks.

A model trained this way takes the period before a space for the end of a
sentence unless the corpus shows that the word is an abbreviation, and
treebanks have common titles rarely or never: UD English-EWT has `Mr.` 46
times, `Mrs.` once and `Prof.` not at all before a name.
`scripts/add_abbreviations.py`, run before joining, adds sentences for each
abbreviation of its table: titles in English, French, Spanish, Portuguese and
Vietnamese, initials (`J.`) in English, French and Portuguese, and `a.m.` and `p.m.` in
English. Ten of them (`--copies`) are copies of sentences that have a
frequent title, with the title and the name after it replaced, half of them
starting at the title. As many again have a sentence end after a word that
looks like the abbreviation, such as `of` or `proof` for `Prof.` and `TV` for
`TS.`: a model sees only the three characters before the period, and with
the copies alone it left the period of `made of. She` in its word. The
additions are spread over the corpus, since training averages the weights
over it in order and mostly forgets a block at the end.

The Korean, English, Vietnamese, French and Spanish models are trained on a
corpus joined this way (issue #501), all but the Korean one with added
titles:

```sh
scripts/add_abbreviations.py -l english --seed 1 en_corpus.tsv en_corpus_abbr.tsv
scripts/join_sentences.py --fraction 0.25 --seed 1 en_corpus_abbr.tsv en_corpus_joined.tsv
```

The Portuguese models, added later (issue #465), are trained on such a corpus
too; the numbers below do not include them (see
[Portuguese](../language-support/portuguese.md#abbreviations)).

Word F1 of the segmentation models on the test splits, trained without and
with the two scripts (Korean with the second alone); "joined" is the same
split with up to five sentences per line (`--fraction 1 --max-sentences 5`),
and the last columns count the periods before a space there that end a
sentence and are cut from their word:

| Test split | One sentence per line: without | with | Joined: without | with | Periods cut: without | with |
|------------|------:|------:|------:|------:|------:|------:|
| English, EWT | 98.59% | 98.55% | 94.54% | 98.51% | 303 of 965 | 958 |
| Korean, GSD | 99.91% | 99.88% | 99.82% | 99.88% | 615 of 620 | 620 |
| Vietnamese, VTB (punctuation attached when joined) | 91.07% | 90.88% | 90.42% | 90.83% | 513 of 563 | 561 |
| French, GSD | 99.77% | 99.77% | 97.79% | 99.76% | 157 of 285 | 285 |
| Spanish, GSD | 99.81% | 99.81% | 99.03% | 99.80% | 259 of 320 | 319 |

On lines of one sentence, five scores of the ten models fell by more than one
standard error (SE): Word F1 of `korean.model` (by 0.03 points, SE 0.03),
`korean_pos.model` (0.04, SE 0.03), `french_pos.model` on ParisStories (0.06,
SE 0.05), `spanish.model` on UD Spanish-PUD (0.09, SE 0.03) and
`vietnamese_pos.model` (0.39, SE 0.26). No Tagged Word F1 did.

The fraction was chosen on the dev splits, before titles were added: from
10% to 90%, the scores were within about two standard errors of each other
in English (98.65% to 98.79% on lines of one sentence), and 25% changes the
corpus least of those that cut 99% of the periods or more in the three
languages compared (English, French and Spanish). The models read no new
features, and segmenting the bench corpora takes at most 1.0% more
instructions.

Without the added titles, `Prof.`, `Capt.`, `Sra.` and `Mme.` lost their
period before a name. Two limits remain:

- An abbreviation that is not in the table, and that the training corpus has
  rarely or never before a capitalized word, can lose its period there:
  `Inc.` (`Google Inc. CEO`), `Blvd.` and `Wed.` in English, initials
  (`N. V. Linh`) in Vietnamese, `a. C.` and `Srta.` in Spanish, `Srta.`,
  `dra.` and `Ltda.` in Portuguese. `Srta.` is not in the table because its last
  three letters are those of `puerta.` and `aberta.`.
  PUD, a treebank the Spanish models are not trained on, writes `a. C.` with
  a space, which is why its score fell. A user dictionary
  ([`--user-words`](../litsea-cli/segment.md#user-dictionary---user-words))
  with those abbreviations keeps them whole.
- A sentence end can still keep its period after a single capital letter
  (`vitamin C. It helped.`, `So did I. They left.`), as an initial does, or
  after a rarer word that ends like a title (`Hard to adapt. She left.`, from
  `Capt.`).

Languages that put no space after a sentence-final mark do not need this:
joined, the Word F1 of the Japanese, Chinese, Thai and Classical Chinese
segmentation models on the dev splits changes by 0.13 points at most.

### One Paragraph per Line

The `-j` flag writes one paragraph per line instead of one sentence per
line: the sentences of a paragraph are joined, and a paragraph starts at a
`# newpar` or `# newdoc` comment of the CoNLL-U file. Sentences join with
a space, so the words stay separated; with `-s`, a space token is written
only where the original text had a space. `-j` combines with `-p` and
`-s`.

It is for treebanks whose sentences are much shorter than the text a model
will see. The sentences of UD Classical_Chinese-Kyoto average 5.21
characters, and its paragraphs 96.70 (train split), so the bundled
Classical Chinese models are trained on the sentences followed by the
paragraphs (issue #334; see
[Classical Chinese](../language-support/classical-chinese.md#sentences-and-paragraphs)):

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l lzh -o /tmp)
bash scripts/corpus_udtreebank.sh "$conllu_file" lzh_sentences.txt
bash scripts/corpus_udtreebank.sh -j "$conllu_file" lzh_paragraphs.txt
cat lzh_sentences.txt lzh_paragraphs.txt > lzh_corpus.txt
```

### A Treebank with Only a Test Split

UD Cantonese-HK has only a test split (1,004 sentences and 13,918 words),
so `download_udtreebank.sh -l yue` prints the path of its test file. The
bundled Cantonese models are trained on the whole treebank five times,
followed by the train split of UD Chinese-GSD, which raised the Word F1 on
documents held out of training by 5.11 points (issue #382; see
[Cantonese](../language-support/cantonese.md#training-data)):

```sh
hk=$(bash scripts/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/download_udtreebank.sh -l zh -o /tmp)
bash scripts/corpus_udtreebank.sh "$hk" hk.txt
bash scripts/corpus_udtreebank.sh "$gsd" gsd.txt
cat hk.txt hk.txt hk.txt hk.txt hk.txt gsd.txt > yue_corpus.txt
```

### A Data Set That Is Not a UD Treebank

The Lao models are trained on
[HVULao_NLP](https://github.com/HaHVU/HVULao_NLP) (issue #388), which
has a training split of 10,000 sentences and a test split of 1,000, each
as raw sentences, segmented sentences and tagged sentences in separate
files, with 28 tags of its own. `scripts/download_hvulao.sh` fetches the
commit the bundled models were built from, and `scripts/corpus_hvulao.py`
writes the space-preserving TSV corpus (with `--pos`, its `word/POS`
form, the tags mapped to UPOS):

```sh
hvu=$(bash scripts/download_hvulao.sh -o /tmp)
scripts/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
scripts/corpus_hvulao.py --split test "$hvu" lao_test.tsv
```

The script pairs each segmented sentence with its raw sentence and copies
the spaces of the raw text onto it; sentences without a raw counterpart
(27 of the training split) are left out, and it reports on standard
error how many it wrote. See [Lao](../language-support/lao.md#training-corpus).

The Classical Tibetan models are trained on
[classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus)
(issue #416), four texts in CoNLL-U with UPOS tags. The spaces of the text
are missing from the CoNLL-U files, so `scripts/corpus_tibetan.py` copies
them from the raw text of the same repository. `scripts/download_tibetan.sh`
fetches the commit the bundled models were built from:

```sh
tib=$(bash scripts/download_tibetan.sh -o /tmp)
scripts/corpus_tibetan.py "$tib" tibetan_corpus.tsv
scripts/corpus_tibetan.py --pos "$tib" tibetan_corpus_pos.tsv
```

The corpus has each text twice: cut at the spaces after a shad, and as
whole pages. `--part head` and `--part tail` write the first four fifths and
the last fifth of the pages of each text, `--lines units` and `--lines pages`
one of the two forms, and `--text` a single text. See
[Classical Tibetan](../language-support/classical-tibetan.md#training-corpus).

## Corpus for POS Tagging

For POS tagging, each word must be annotated with its POS tag. POS tags come from the two-stage model: stage 1 is a binary boundary classifier that labels each character position `B` (a word starts here) or `O` (continuation), and stage 2 tags each resulting word with one of the 17 UPOS tags. The earlier joint model, which predicted one of 18 `B-<UPOS>` / `O` labels per character, was removed; loading such a model file as a POS model fails with an error that asks you to retrain with `litsea train --pos`.

### POS Corpus Format

Each line represents one sentence, with words annotated as `word/POS` pairs separated by spaces:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
Litsea/PROPN は/ADP 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

The POS tags follow the [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) tagset with 17 categories: ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X.

### Convert CoNLL-U to POS Corpus

Use `scripts/corpus_udtreebank.sh` with the `-p` flag to produce a POS corpus:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)
bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt
```

Multi-word tokens and empty nodes are automatically handled during conversion.

## Automated Corpus Preparation

Litsea includes helper scripts in the `scripts/` directory that automate the UD Treebank download and conversion:

- **`scripts/download_udtreebank.sh`** -- Downloads a UD Treebank release (r2.19 unless `-r` names another) and prints the path to the training CoNLL-U file
- **`scripts/corpus_udtreebank.sh`** -- Converts a CoNLL-U file to Litsea corpus format

```sh
# Download UD Treebank and get CoNLL-U file path
conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)

# Generate word segmentation corpus
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt

# Generate POS corpus
bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt
```

`download_udtreebank.sh` takes the language codes listed in [Step 1](#step-1-download-a-ud-treebank). The bundled Chinese models are trained on the `zh` corpus followed by the `zh-hans` corpus, and the Cantonese ones on the `yue` corpus five times followed by the `zh` corpus (see [Training Procedure](../pre-trained-models.md#training-procedure)).

## Corpus from Wikipedia Dump

For larger-scale training, you can build a corpus from a full Wikipedia dump using `scripts/corpus_wikidump.sh`. This extracts plain text with [wicket](https://github.com/mosuka/wicket), filters for actual sentences, and tokenizes with [lindera](https://github.com/lindera/lindera).

### Usage

Download a dump with `scripts/download_wikidump.sh` (`-l lang`: `ja`, `ko` or `zh`, default `ja`, or `LANG_CODE` when set; `-o output_dir`, default the current directory). It saves `<lang>wiki-latest-pages-articles.xml.bz2` from `dumps.wikimedia.org`, skips the download if that file already exists, and prints the file's path:

```sh
dump_file=$(bash scripts/download_wikidump.sh -l ja -o /tmp)
bash scripts/corpus_wikidump.sh "$dump_file" corpus_ja.txt
```

Or pass a dump file you already have:

```sh
# Japanese (default)
bash scripts/corpus_wikidump.sh jawiki-latest-pages-articles.xml.bz2 corpus_ja.txt

# Korean
bash scripts/corpus_wikidump.sh -l ko kowiki-latest-pages-articles.xml.bz2 corpus_ko.txt

# Chinese
bash scripts/corpus_wikidump.sh -l zh zhwiki-latest-pages-articles.xml.bz2 corpus_zh.txt
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l lang` | Language code: `ja`, `ko`, `zh` | `ja` |
| `-n max_lines` | Maximum sentence lines to process (0 = unlimited) | `100000` |

The script needs `wicket`, `shuf` and bash 4 or later, and a `lindera` on `PATH` that embeds the dictionary of the language (the table below): a plain `cargo install lindera-cli` has none, so install it with `--features embed-unidic` for `ja`, `embed-ko-dic` for `ko` or `embed-cc-cedict` for `zh`. It concatenates wicket's output files in random order (`shuf`) before the filters and the `-n` limit, so a limited corpus is a random sample of the dump and differs from run to run.

### Sentence Filtering

The script applies two filters to keep only well-formed sentences:

1. **Sentence-ending punctuation** -- Lines must end with `。`, `.`, `!`, or `?`. This excludes section headers (e.g., "参考文献"), list items, and metadata.
2. **Minimum length** -- Lines must be at least 20 characters, as measured by `awk`'s `length`: characters with a multibyte-aware awk (such as gawk under a UTF-8 locale), but bytes with an awk that has no multibyte support, where 20 bytes is about 7 CJK characters. This excludes short fragments and isolated labels.

### Tokenizer Dictionaries

| Language | Dictionary | Token Filter |
|----------|------------|-------------|
| Japanese (`ja`) | `embedded://unidic` | `japanese_compound_word` (numeral compound) |
| Korean (`ko`) | `embedded://ko-dic` | None |
| Chinese (`zh`) | `embedded://cc-cedict` | None |

## Corpus Size Guidelines

The recommended corpus size depends on your use case:

| Size (sentence lines) | Use Case |
|------------------------|----------|
| ~10,000 | Minimum for prototyping and smoke tests |
| 50,000 -- 100,000 | Practical range for model training |
| 100,000 -- 500,000 | High-quality, robust models |
| Unlimited | Use full dump for maximum accuracy |

The default `max_lines=100000` in `corpus_wikidump.sh` targets the practical-to-high-quality range.

## Corpus Quality Tips

- **Diversity** -- Include text from various domains (news, literature, web, etc.)
- **Size** -- See [Corpus Size Guidelines](#corpus-size-guidelines) above for recommended sizes
- **Consistency** -- Ensure consistent tokenization throughout the corpus
- **Deduplication** -- Remove duplicate sentences to avoid bias
- **Cleaning** -- Remove HTML tags, special formatting, and non-text content
