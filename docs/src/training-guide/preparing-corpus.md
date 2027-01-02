# Preparing a Corpus

A good training corpus is essential for model accuracy. This guide explains how to prepare one using [Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks.

## The Scripts

The scripts for corpora are in `scripts/corpus/`. They fetch the data, and
make a corpus of the data that is not a UD treebank:

| Script | What it does |
|--------|--------------|
| `download_udtreebank.sh` | Downloads a UD treebank |
| `download_hvulao.sh`, `corpus_hvulao.py` | Download HVULao_NLP (Lao) and make corpora of it |
| `download_tibetan.sh`, `corpus_tibetan.py` | The same for the corpus of Tibetan in Digital Communication (Classical Tibetan) |
| `download_wikidump.sh`, `corpus_wikidump.sh` | The same for a Wikipedia dump |
| `corpus_hindi.py` | Chooses sentences of the Hindi Wikipedia and tags them with a language model |
| `corpus_arabic.py` | Chooses sentences of the Arabic Wikipedia and of Tatoeba, and cuts and tags them with a language model |
| `download_sadilar.sh`, `corpus_sadilar.py` | Fetch the Afrikaans corpus of the SADiLaR-IV project, which trains the tagger of the next script, and give its words UPOS tags |
| `corpus_afrikaans.py` | Chooses sentences of the Afrikaans Wikipedia and of Tatoeba, and tags them with a language model |
| `corpus_marathi.py` | Chooses sentences of the Marathi Wikipedia and of Tatoeba, and tags them with a language model |
| `download_nkjp.sh`, `corpus_nkjp.py` | Fetch NKJP1M-SGJP (Polish) and make a corpus of it, with the tags of UD |
| `wikipedia.py` | What the scripts for Hindi, Arabic, Afrikaans and Marathi share: reading a dump of a Wikipedia, choosing sentences and training a tagger; `corpus_nkjp.py` finds contact data with it, too |
| `split_sentences.sh` | Splits text into sentences |

No script changes the corpus of a language before the training:
[`litsea corpus`](../litsea-cli/corpus.md) does that, for example by adding
sentences with abbreviations, and the page of each language has the commands for
its bundled models (see [Training
Procedure](../pre-trained-models.md#training-procedure)). The scripts directly in `scripts/` have nothing to do
with corpora: they build, test and release Litsea and its bindings.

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
| Russian | UD Russian-GSD and UD Russian-Taiga | `UD_Russian-GSD`, `UD_Russian-Taiga` |
| German | UD German-GSD | `UD_German-GSD` |
| Persian | UD Persian-PerDT | `UD_Persian-PerDT` |
| Indonesian | UD Indonesian-GSD, UD Indonesian-CSUI and the news of UD Indonesian-PUD | `UD_Indonesian-GSD`, `UD_Indonesian-CSUI`, `UD_Indonesian-PUD` |
| Hebrew | UD Hebrew-IAHLTwiki and UD Hebrew-IAHLTknesset | `UD_Hebrew-IAHLTwiki`, `UD_Hebrew-IAHLTknesset` |
| Turkish | UD Turkish-BOUN, UD Turkish-Tourism, UD Turkish-FrameNet and the news of UD Turkish-PUD | `UD_Turkish-BOUN`, `UD_Turkish-Tourism`, `UD_Turkish-FrameNet`, `UD_Turkish-PUD` |
| Romanian | UD Romanian-RRT without three of its sources, and UD Romanian-SiMoNERo | `UD_Romanian-RRT`, `UD_Romanian-SiMoNERo` |
| Dutch | UD Dutch-LassySmall and UD Dutch-Alpino without 60 sentences | `UD_Dutch-LassySmall`, `UD_Dutch-Alpino` |
| Czech | UD Czech-CAC and the news of UD Czech-PUD | `UD_Czech-CAC`, `UD_Czech-PUD` |
| Italian | UD Italian-TWITTIRO, UD Italian-MarkIT, UD Italian-ParlaMint and the news of UD Italian-PUD | `UD_Italian-TWITTIRO`, `UD_Italian-MarkIT`, `UD_Italian-ParlaMint`, `UD_Italian-PUD` |
| Hindi | The news of UD Hindi-PUD, and [`resources/train/hindi_wikipedia.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Hindi-PUD` |
| Arabic | The news of UD Arabic-PUD, and [`resources/train/arabic_wikipedia.tsv` and `arabic_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Arabic-PUD` |
| Afrikaans | UD Afrikaans-AfriBooms, and [`resources/train/afrikaans_wikipedia.tsv` and `afrikaans_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Afrikaans-AfriBooms` |
| Marathi | UD Marathi-CMUPAN, UD Marathi-UFAL, and [`resources/train/marathi_wikipedia.tsv` and `marathi_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Marathi-CMUPAN`, `UD_Marathi-UFAL` |

Lao has no UD treebank of this kind; its models are trained on
HVULao_NLP instead (see [A Data Set That Is Not a UD
Treebank](#a-data-set-that-is-not-a-ud-treebank)).
The UD treebanks of modern Polish are small or allow no commercial use; its models are trained on
NKJP1M-SGJP (see the same section).
Classical Tibetan has none either; its models are trained on the corpus of
the project Tibetan in Digital Communication (see the same section).

### Step 1: Download a UD Treebank

Use `scripts/corpus/download_udtreebank.sh` to download a UD Treebank. It prints the path to the training CoNLL-U file to stdout (for `yue`, `de-pud`, `id-pud`, `tr-pud`, `cs-pud`, `it-pud`, `hi`, `ar` and `pl`, whose treebanks have only a test split, the path to the test file):

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)
```

Supported languages: `ja` (Japanese, default), `ko` (Korean), `zh` (Chinese, UD Chinese-GSD), `zh-hans` (Chinese, UD Chinese-GSDSimp), `en` (English), `th` (Thai, UD Thai-TUD), `lzh` (Classical Chinese, UD Classical_Chinese-Kyoto), `vi` (Vietnamese, UD Vietnamese-VTB), `yue` (Cantonese, UD Cantonese-HK), `fr` (French, UD French-GSD), `fr-parisstories` (French, UD French-ParisStories), `fr-rhapsodie` (French, UD French-Rhapsodie), `es` (Spanish, UD Spanish-AnCora), `es-gsd` (Spanish, UD Spanish-GSD), `pt` (Portuguese, UD Portuguese-Porttinari), `pt-bosque` (Portuguese, UD Portuguese-Bosque), `pt-petrogold` (Portuguese, UD Portuguese-PetroGold), `pt-portjur` (Portuguese, UD Portuguese-PortJur), `pt-dantestocks` (Portuguese, UD Portuguese-DANTEStocks), `pt-alienista` (Portuguese, UD Portuguese-Alienista), `ru` (Russian, UD Russian-GSD), `ru-taiga` (Russian, UD Russian-Taiga, whose train split is in five files, `train-a` to `train-e`: the path printed is that of the first), `de` (German, UD German-GSD), `de-pud` (German, UD German-PUD, whose only split is a test split), `fa` (Persian, UD Persian-PerDT), `id` (Indonesian, UD Indonesian-GSD), `id-csui` (Indonesian, UD Indonesian-CSUI), `id-pud` (Indonesian, UD Indonesian-PUD, whose only split is a test split), `he` (Hebrew, UD Hebrew-IAHLTwiki), `he-knesset` (Hebrew, UD Hebrew-IAHLTknesset), `tr` (Turkish, UD Turkish-BOUN), `tr-framenet` (Turkish, UD Turkish-FrameNet), `tr-tourism` (Turkish, UD Turkish-Tourism), `tr-pud` (Turkish, UD Turkish-PUD, whose only split is a test split), `ro` (Romanian, UD Romanian-RRT), `ro-simonero` (Romanian, UD Romanian-SiMoNERo), `nl` (Dutch, UD Dutch-LassySmall), `nl-alpino` (Dutch, UD Dutch-Alpino), `cs` (Czech, UD Czech-CAC), `cs-pud` (Czech, UD Czech-PUD, whose only split is a test split), `it` (Italian, UD Italian-TWITTIRO), `it-markit` (Italian, UD Italian-MarkIT), `it-parlamint` (Italian, UD Italian-ParlaMint), `it-pud` (Italian, UD Italian-PUD, whose only split is a test split), `hi` (Hindi, UD Hindi-PUD, whose only split is a test split), `ar` (Arabic, UD Arabic-PUD, whose only split is a test split), `af` (Afrikaans, UD Afrikaans-AfriBooms), `mr` (Marathi, UD Marathi-CMUPAN), `mr-ufal` (Marathi, UD Marathi-UFAL), `pl` (Polish, UD Polish-PUD, whose only split is a test split). Without `-l`, the `LANG_CODE` environment variable, when set, replaces the `ja` default. Use `-o` to specify the output directory (default: current directory).

The script clones UD release r2.19 of the treebank, the release that the bundled models and the gold files in `resources/eval/` were built from. A treebank's default branch moves on with each release, and releases differ: r2.18, for example, tags three words of the Korean-GSD test split differently, so the Korean gold file built from it does not match the one in `resources/eval/`. Use `-r` to clone another release tag, such as `-r r2.18`. If the treebank directory already exists in the output directory, the script reuses it only when it is a checkout of that release; otherwise it stops with an error and leaves the directory as it is. Remove the directory or pass another `-o` to download the release.

### Step 2: Convert It to a Corpus

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) makes a corpus from the CoNLL-U files of a treebank:

```sh
# Text with spaces, such as English
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
litsea corpus convert "$conllu_file" en_corpus.tsv

# Text without spaces, such as Chinese
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
litsea corpus convert --format space "$conllu_file" zh_hant_corpus.txt
```

Several files become one corpus, in the order given. The Chinese models, for
example, are trained on the treebanks of both scripts:

```sh
traditional=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
simplified=$(bash scripts/corpus/download_udtreebank.sh -l zh-hans -o /tmp)
litsea corpus convert --format space "$traditional" "$simplified" zh_corpus.txt
```

The following sections say what the two formats are, and what else the corpus of some languages needs.

## Corpus Format

A corpus is a text file with one sentence per line (or a few: see [Several Sentences per Line](#several-sentences-per-line)). Every word ends with its POS tag:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
Litsea/PROPN は/ADP 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

The tags are the 17 of the [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) tagset: ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X.

Such a corpus trains both kinds of model: `litsea train` uses the words alone for a segmentation model, and the tags too with `--pos`. A corpus may also have no tags at all, and then trains segmentation models only:

```text
太郎 は 走っ た 。
Litsea は コンパクト な 単語 分割 ソフトウェア です 。
```

`litsea train` sees from the file whether it has tags and what separates the words. A byte order mark at the start of the file, which some editors write when saving as "UTF-8 with BOM", is ignored (issue #281).

The characters need no preparation. Training brings every sentence to the form in which a segmenter reads its input: Unicode NFC, and in some languages one letter or mark for another, such as the Persian `ی` for the Arabic `ي` (see [Input Normalization](../litsea/segmenter.md#input-normalization)). A corpus in another form gives the same model, byte for byte (issue #548). For the tone marks of Vietnamese, this takes the spaces of the text, which a Vietnamese corpus should have in any case (see [Space-Preserving TSV Corpus](#space-preserving-tsv-corpus)): without them, `hoá học` is `hoáhọc`, where the mark stays. If a word starts with a character that combines with the end of the word before, such as a vowel sign on its own, the combined character belongs to the word before. `litsea corpus` and `litsea evaluate` leave the characters as they are.

### Space-Preserving TSV Corpus

The words are separated by spaces, as above, or by tabs. A corpus separated
by spaces loses the spacing of the text: the words are put next to each other
for training. For
Korean, English, French, Spanish, Portuguese, Russian, German, Persian,
Indonesian, Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi, Arabic, Afrikaans, Marathi and Polish this loses the strongest boundary signal (Korean's
inter-eojeol space, the inter-word space of the other nineteen),
for Thai the spaces between phrases (11.3% of the word boundaries in the UD
Thai-TUD train split), and for Vietnamese the spaces between syllables,
which are inside words as well as between them (it would split `sinh viên`
into two words). For a language whose text has spaces ([How Languages
Differ](../language-support/overview.md#how-languages-differ) lists them) the
corpus is therefore separated by tabs, and every space of the text, which
the treebank's `SpaceAfter` annotations tell, is a word of its own without a
tag. This is what `litsea corpus convert` writes by default. With `→` for a
tab:

```text
I/PRON→ →do/AUX→n't/PART→ →know/VERB→./PUNCT
```

For a language written without spaces, `--format space` gives a corpus that is easier to
read, and loses little. Little, since such text has a few spaces too, most of them between
words in Latin letters. Without them, two such words stand next to each other like one that
is cut, and the models cut `Shakespeare` into two words. The corpus of the Japanese models
therefore keeps the spaces (issue #591; see
[Japanese](../language-support/japanese.md#training-corpus)). `litsea corpus augment` also
needs a corpus with tabs.

### Multiword Tokens

CoNLL-U represents a contraction such as English `don't` as one token that
stands for two words. The corpus has the two words, with no space between
them, and the space after the token comes after the last one (see
[English](../language-support/english.md#space-preserving-training)). A
multiword token whose words do not spell it, such as French `du` (`de` +
`le`), is kept whole as one word, with the tag of its first word (issue #437;
see [French](../language-support/french.md#contractions)). If only an acute
accent of its first word keeps the words from spelling it, as in Spanish
`situándose` (`situando` + `se`), it is cut and keeps the accent:
`situándo`, `se` (issue #474; see
[Spanish](../language-support/spanish.md#contractions-and-attached-pronouns)).
A pronoun after a hyphen, as in Portuguese `achá-la` (`achar` + `la`), is cut
off with its hyphen: `achá`, `-la` (issue #465; see
[Portuguese](../language-support/portuguese.md#contractions-and-pronouns)).

## Words That Are Not Cut in One Way (Turkish, Romanian, Italian, Hindi, Arabic)

`litsea corpus convert` takes the words as the treebank has them. The Turkish treebanks
cut the same form in one place and not in another, also between the splits of one
treebank, so their words are cut in one way first, those of the gold data as well:

```sh
litsea corpus convert -l turkish "$conllu_file" corpus.tsv
```

See issue #476 and [Turkish](../language-support/turkish.md#one-way-to-cut).

The two Romanian treebanks differ in numbers (`35%` or `35` and `%`), compounds and the
place of some hyphens, and `-l romanian` cuts them in one way. See issue #466 and
[Romanian](../language-support/romanian.md#one-way-to-cut).

The four treebanks of the Italian models differ in some prepositions with an article (`ai`, or `a`
and `i`), in compounds and numbers with a mark inside, and in the tags of some frequent words, such as
`suo` and `milioni`. UD Italian-MarkIT also has spaces where Italian has none (`l' uomo`). `-l italian`
makes them alike. See issue #446 and
[Italian](../language-support/italian.md#one-way-to-cut-and-to-tag).

UD Hindi-PUD has some abbreviations (`डॉ.`), ranges (`2009-10`) and amounts (`$100`) in two ways, and
`-l hindi` cuts them in one. See issue #539 and [Hindi](../language-support/hindi.md#one-way-to-cut).

UD Arabic-PUD has some words that are written together (`بما`, `فيما`), numbers with an article (`الـ84`) and
abbreviations (`د.`) in two ways, and `-l arabic` cuts them in one. See issue #540 and
[Arabic](../language-support/arabic.md#one-way-to-cut).

UD Afrikaans-AfriBooms cuts its words in one way, but for two numbers with a space. It has tags that UD does not
mean, `SYM` for numbers and `X` for acronyms, and `-l afrikaans` corrects them. See issue #422 and
[Afrikaans](../language-support/afrikaans.md#the-tags-of-the-treebank).

UD Marathi-CMUPAN and UD Marathi-UFAL tag small words in two ways, and CMUPAN has spaces around its marks.
`-l marathi` brings both to one form. See issue #455 and
[Marathi](../language-support/marathi.md#the-tags-of-the-treebanks).

UD Polish-PUD cuts its words in one way. It gives the number of a year or a day another tag than the training data
of the Polish models, and `-l polish` brings it to theirs. See issue #464 and
[Polish](../language-support/polish.md#tags).

## What Treebanks Do Not Show

A model knows only what its training corpus shows, and the text of a treebank
differs from the text a model will see. For fifteen languages written with
spaces, [`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment)
rewrites some of the sentences and, for all but Hebrew, adds others:

```sh
litsea corpus augment -l english en_corpus.tsv en_augmented.tsv
```

By default it does what the bundled models are trained with. Its options
change how much, and `--seed` which of the sentences.

### Punctuation Attached to Words

UD Vietnamese-VTB's text is tokenized, with a space on both sides of every
punctuation mark (`... 40 gia đình .`), while running text attaches the
mark to the word next to it (`gia đình.`). With `-l vietnamese`, a quarter of
the sentences (`--punctuation`) are rewritten the way running text writes
them: the space before `,` `.` `:` `;` `?` `!` `...` `)` and after `(` is
removed, and straight double quotes, alternating between opening and
closing within a line, lose the space on their inner side (a line with an
odd number of them keeps its quotes as they are). See issue #333 and
[Vietnamese](../language-support/vietnamese.md#punctuation).

### Typeset Apostrophes and Spaces (French)

The UD French treebanks write every apostrophe as U+0027 and every space
as U+0020, while typeset French writes U+2019 for the apostrophe and a
no-break space (U+00A0 or U+202F) before `:` `;` `!` `?` `%`, inside the
guillemets and inside numbers. With `-l french`, half of the sentences
(`--typeset`) are rewritten, each in the `curly`, `nbsp` or `nnbsp` style with
equal chance. `--style` rewrites them all in one style, such as `tight`,
which is for scoring only. See issue #437 and
[French](../language-support/french.md#typography).

### Typeset Quotation Marks and Dashes (Spanish)

`-l spanish` does the same for Spanish, whose treebanks
have few or none of the marks of typeset text: it writes guillemets or
curly quotation marks for `"`, an em dash for a hyphen next to a space, `…`
for `...`, and a space before `%` and between the digit groups of a number.
Its styles are `curly`, `angle` and `thin`. See issue #474 and
[Spanish](../language-support/spanish.md#typography).

### Quotation Marks and Dashes (Russian)

`-l russian` rewrites half of the sentences too: the
quotation marks of the treebanks, most of them two grave accents and
`&#39;&#39;` in UD Russian-GSD, become guillemets or `"`, the dashes, mostly
`--`, an em or an en dash, and `...` becomes `…`. The styles in the mix are
`angle`, `nbsp` and `straight`; `curly` and `low` are for scoring only. See
issue #467 and [Russian](../language-support/russian.md#typography).

### The Text Itself, Quotation Marks and Dashes (German)

`-l german` first mends every sentence, since UD German-GSD writes
`Paul - Löbe - Haus` for `Paul-Löbe-Haus` and has cut some sentences in two
after the ordinal of a date (see
[German](../language-support/german.md#the-text-of-the-treebank)). Then it
rewrites the marks in half of the sentences: `"` becomes `„` and `“` or `»` and `«`, `--` an
en dash, and `...` becomes `…`. The styles in the mix are `low`, `nbsp`, `angle`
and `straight`; `swiss` (`«` and `»`) is for scoring only. See issue #439 and
[German](../language-support/german.md#typography).

### The Text Itself, Percent Signs and Attached Words (Indonesian)

`-l indonesian` first mends every sentence too, since UD Indonesian-GSD writes
`2008 - 2012`, `K - pop` and `95 %` with their spaces, and `Dr.` as two words (see
[Indonesian](../language-support/indonesian.md#the-text-of-the-treebanks)). Then it
writes `7,3%` for `7,3 persen` in half of the sentences (the style `percent`), since
the treebanks have few percent signs. Last, it adds sentences for the pronouns and
particles that are attached to a word and that news and encyclopedia articles
hardly have (`--attached-words`): `rumahku` (my house) is made from `rumahnya` (his
house), `kulihat` (I see) from `dilihat` (is seen), and `lah` is put after a verb.
See issue #444 and
[Indonesian](../language-support/indonesian.md#words-that-meet-without-a-space).

### Ranges and Other Numbers (Hebrew)

`-l hebrew` first cuts the ranges of numbers that the treebank has as one word into
three, as most are (`1948`, `–`, `1954`). Then it changes a quarter of the integers that
stand alone (`--numbers`): they get a decimal point (`7.3`) or a comma and three more
digits (`7,315`), or become a range. The treebanks have 120 numbers with such a mark
inside, and more with one after them, so models trained on them as they are cut up to 4%
of these numbers in two. No sentences are added. See issue #442 and
[Hebrew](../language-support/hebrew.md#numbers).

### Percentages and Other Numbers (Turkish)

`-l turkish` changes half of the integers that stand alone: they get a decimal comma
(`7,3`), a period before three more digits (`7.315`) or a percent sign before them (`%7`),
or become a time, a range or a date. BOUN has one decimal with a comma in its train split,
and a model trained without this step cut 38% of those of Wikipedia text in two; with it,
7%. See issue #476 and
[Turkish](../language-support/turkish.md#abbreviations-ordinals-and-numbers).

### Text without Diacritics (Romanian)

`-l romanian` adds each sentence again without its diacritics (`s-a facut` for `s-a făcut`),
as Romanian is often typed (`--without-diacritics`). On the dev split of UD Romanian-RRT
without diacritics, this raised the Tagged Word F1 from 86.14% to 93.90%. See issue #466 and
[Romanian](../language-support/romanian.md#text-without-diacritics).

It also adds sentences for forms that the treebanks have few of (`--attached-words`):
ordinals in digits (`a 3-a`, `al 9-lea`), `Și-a` at the start of a sentence, three
periods after a word, a unit at the end of a sentence (`300 m.`), and `e-mail`. See
[Romanian](../language-support/romanian.md#abbreviations-ordinals-and-periods).

### Quotation Marks, Apostrophes and Ends of Sentences (Dutch)

`-l dutch` rewrites half of the sentences that have something to rewrite, since the treebanks have
no curly quotation marks or apostrophes: `"` becomes “ ”, ‘ ’, „ ” or the `,,` and `''` of newspapers, `'s avonds` becomes
`’s avonds`, or `‘s avonds` as word processors write it, and `10 procent` becomes `10%`. The
styles are `curly`, `single`, `low` and `comma`. It also adds sentences that end with a unit
(`300 m.`) or a short name (`World Cup.`), and with a capital letter before a comma (`Karel V,`),
since the sentences for [abbreviations](#abbreviations) alone teach that a period stays with
a short word (`--attached-words`). See issue #432 and
[Dutch](../language-support/dutch.md#abbreviations-and-the-ends-of-sentences).

### Numbers, Abbreviations and Text without Diacritics (Czech)

`-l czech` first writes numbers, units and initials for the wildcards of UD Czech-CAC, which has `#`
for every number: a year after `roce`, an ordinal before a month, and so on. Sentences where nothing
tells what a wildcard stands for are left out. Then it rewrites half of the sentences that have
something to rewrite, in the styles `low`, `nbsp`, `angle`, `single` and `curly`. It adds 5,040
sentences for abbreviations (`např.` in the place of `například`), titles, units, names with digits
and other forms that the treebank does not have, and last each sentence again without its
diacritics. On news, all of this raised the Tagged Word F1 from 93.59% to 95.62% together with
the training data from UD Czech-PUD. See issue #430 and
[Czech](../language-support/czech.md#numbers-that-the-treebank-lacks).

### Abbreviations, Pronouns and Numbers (Italian)

The treebanks of Italian that allow any use are small, and have hardly any abbreviation, amount or
command. `-l italian` rewrites 60% of the sentences that have something to rewrite, in the styles
`curly`, `angle` and `accents`, which writes `perche'` for `perché`. In 40% of the places of an integer,
it writes decimals, thousands, a range, a fraction or a time (`--numbers`). It adds sentences for
abbreviations (`dott.`, `ecc.`, `S.p.A.`), and, with `--attached-words`, for pronouns after a verb
(`farlo`, `andarsene`, `Guardami`), for words that look like that and are one word (`carne`), and for
amounts, units, compounds and the ends of sentences. In the Italian Wikipedia, this raised the share of
the titles before a name that keep their period from 50.94% to 98.40%, and lowered the
number of whole words that POS models cut from 351 to 68 in a million. See issue #446 and
[Italian](../language-support/italian.md#abbreviations-and-other-added-sentences).

### Abbreviations

A period before a space ends a sentence or belongs to an abbreviation, and
treebanks have common titles rarely or never: UD English-EWT has `Mr.` 46
times, `Mrs.` once and `Prof.` not at all before a name. A model trained on
[several sentences per line](#several-sentences-per-line) takes such a period
for the end of a sentence unless the corpus shows that the word is an
abbreviation. For the twelve languages other than Hebrew and Czech, sentences are added for each abbreviation
of a table: titles in English, French, Spanish, Portuguese, Vietnamese,
Russian, German, Indonesian, Turkish, Romanian, Dutch and Italian, initials (`J.`) in English, French,
Portuguese, German, Indonesian, Turkish, Romanian and Italian, `a.m.` and `p.m.`
in English, and places, addresses and currencies (`г.`, `ул.`, `руб.`) in
Russian. German also has a period after an ordinal (`am 3. Oktober`), and its
table has the numbers 1 to 31, Roman numerals and words such as `bzw.` and
`ca.` too, and `n. Chr.` and `v. Chr.` after a year. So does the Turkish one (`19. yüzyıl`, `II. Mehmed`, `vb.`), and for
abbreviations that mostly stand in brackets before a number, such as `(d. 1923)`, half of
its sentences start with that, as for the Romanian `(cca. 1500`. The Dutch table has
abbreviations that stand before a number only (`blz. 12`, `12 okt. 1990`), and so has the Italian
one (`n. 5`, `art. 3`), which also has some that stand after a word (`ecc.`, `S.p.A.`). Ten of the
sentences (`--abbreviations`) are copies of sentences that have a frequent title, with the title and the name after it replaced, half of them
starting at the title. As many again, if the corpus has a word that looks like
the abbreviation, have a sentence end after it, such as `of` or `proof` for
`Prof.` and `TV` for `TS.`: a model sees only the three characters before the
period, and with the copies alone it left the period of `made of. She` in its
word. The default is 20 of each instead of ten for Russian, German, Turkish and Italian, and 40 for
Romanian. Russian's
abbreviations of one small letter (`г.`, `о.`) are put in the place of an
initial after a word (`Там был А. Иванов.`), since `г.` itself mostly follows a
year. The additions are spread over the corpus, since training averages the
weights over it in order and mostly forgets a block at the end.

### Short Names at the End of a Sentence

The sentences for abbreviations show many short words whose period stays, and a model sees only
three characters before the period. So it also learns that a period stays with a short name:
`We met Ed. They left.` had `Ed.` as one word. For English, Spanish, Portuguese, German and
Indonesian, `litsea corpus augment` therefore adds sentences that end with a name of two or three
letters (`--short-names`): 600, but 300 in English and 1,200 in German, where nouns are
capitalized too and count as names. They are sentences of the corpus, cut off after such a name.
Words of the abbreviation table, words that the corpus also has with a period and words without a
vowel are not used as names, since treebanks write some abbreviations without theirs (`Jr`, `Rt`).
Neither is the first part of a compound (`Ex-Minister`).

These are places in the Wikipedia where a paragraph ends with a name of two or three letters and
another sentence was put after it, and the share where the period is cut, without the sentences
and with them. The text was not used to choose the settings, and the figures are means over eight
seeds (issue #536):

| Language | Places | Segmentation model | POS model |
|----------|-------:|-------------------:|----------:|
| English | 359 | 93.1% → 95.0% | 95.8% → 97.1% |
| Spanish | 450 | 92.1% → 94.9% | 93.2% → 96.3% |
| Portuguese | 271 | 72.8% → 80.6% | 72.6% → 80.7% |
| German | 320 | 84.6% → 96.2% | 85.3% → 97.0% |
| Indonesian | 229 | 89.4% → 95.8% | 89.4% → 95.1% |

Of the abbreviations of the tables there, between 0.2 and 2.6 points more stay whole, except in
English, where it is 0.2 and 0.1 points fewer. Of the initials, up to 0.6 points fewer do in English
and 0.3 in Spanish, and up to 0.2 points more in the other three languages.

A sentence that ends with a short name teaches the opposite of an abbreviation that ends like it.
So abbreviations of the Wikipedia that lost their period more often, with some seeds at least, were
added to the tables. A few rare ones were not, such as `Dt.` in German and `Vs.` in Spanish and
Portuguese:

| Language | Added to the table |
|----------|--------------------|
| English | `Inc.`, `Mar.` |
| Spanish | `Av.`, `Mr.`, `Mrs.`, `Ms.`, `Bs.`, `Co.`, `Cap.`, `Fr.`, `Lt.`, `Sgt.`, `Vol.` |
| Portuguese | `Av.`, `Mr.`, `Co.`, `séc.`, `Vol.`, `vol.` |
| German | `Ca.`, `No.`, `vs.`, `Jr.`, `Sr.`, `Sg.`, `Mrs.`, `Ms.`, `Lt.`, `Joh.`, `Th.`, `Fa.`, `Jan.`, `Az.`, `Vol.` |
| Indonesian | `Bp.`, `Bpk.`, `Dg.`, `Kel.`, `Tk.`, `Ch.`, `Fr.`, `Vol.` |

In the sentences added for them, `Vol.`, `vol.`, `Mar.`, `Jan.` and `Az.` stand before numbers only:
before names, `Vol.` taught Spanish and Portuguese models to keep the period of `Sol.` more often.
German also has 20 sentences each with `n. Chr.` and `v. Chr.` after a year, and as many that end
with a unit of one letter (`28 m.`), which these alone would have made worse.

The sentences are not added for the other languages with abbreviations. The French, Russian,
Romanian and Vietnamese models cut 96% or more of such places without them, and in Turkish only
four paragraphs of the sample end with a short name. The Dutch corpus has them already
(see [above](#quotation-marks-apostrophes-and-ends-of-sentences-dutch)). In Czech, every period is a
word of its own. The Italian models, added later (issue #446), are trained with 300 of them.

## Several Sentences per Line

A treebank corpus has one sentence per line, so the period that ends a
sentence is nearly always at the end of a line, and a period before a space
is nearly always that of an abbreviation (`Mrs.`). A model trained on it
leaves the period of a sentence end inside a line in the word before it
(`home.` in `I went home. She stayed.`).
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) puts a quarter of
the sentences (`--fraction`), chosen at random, into one line with the one
before, after a space, if that one ends with a sentence-final mark (`.` `?`
`!` `…`, their full-width forms, `؟`, `।`, maybe
before closing quotation marks or brackets). `--max-sentences` limits the
sentences of a line. Run it last:

```sh
litsea corpus join en_augmented.tsv en_joined.tsv
```

The Korean, English, Vietnamese, French and Spanish models are trained on a
corpus joined this way (issue #501), all but the Korean one with sentences
added for [abbreviations](#abbreviations). (English and Spanish have sentences for [short
names](#short-names-at-the-end-of-a-sentence) as well since issue #536.)
The Portuguese models, added later (issue #465), are trained on such a corpus,
and so are the Russian (issue #467), the German (issue #439), the Indonesian (issue
\#444), the Turkish (issue #476), the Romanian (issue #466), the Dutch (issue #432), the Czech
(issue #430) and the Italian ones (issue #446); the
numbers below do not include them (see
[Portuguese](../language-support/portuguese.md#abbreviations),
[Russian](../language-support/russian.md#abbreviations),
[German](../language-support/german.md#abbreviations-and-ordinals),
[Indonesian](../language-support/indonesian.md#abbreviations),
[Turkish](../language-support/turkish.md#abbreviations-ordinals-and-numbers),
[Romanian](../language-support/romanian.md#abbreviations-ordinals-and-periods),
[Dutch](../language-support/dutch.md#abbreviations-and-the-ends-of-sentences),
[Czech](../language-support/czech.md#abbreviations-and-other-added-sentences) and
[Italian](../language-support/italian.md#abbreviations-and-other-added-sentences)). The Persian
ones (issue #463), the Hebrew ones (issue #442), the Hindi ones (issue #539), the Arabic ones
(issue #540), the Afrikaans ones (issue #422) and the Marathi ones (issue #455) are trained on a joined corpus without added sentences.
The Polish ones (issue #464) are trained on a corpus with added sentences that is not joined, since each of its lines
is a paragraph already.

Word F1 of segmentation models on the test splits, trained without and
with the two steps (Korean with joining alone), as measured in issue #501; the
bundled models were trained again since (issue #504), and their scores are in
[Pre-trained Models](../pre-trained-models.md#model-catalog). "Joined" is the same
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
  `Bros.` (`Warner Bros. Pictures`), `Ave.` and `Jan.` in English, initials
  (`N. V. Linh`) in Vietnamese, `a. C.` and `Srta.` in Spanish, `Srta.`,
  `dra.` and `Ltda.` in Portuguese, `стр.` and `тел.` in Russian, `Art.` in German, `hlm.` in Indonesian. `Srta.` is not in the table because its last
  three letters are those of `puerta.` and `aberta.`.
  PUD, a treebank the Spanish models are not trained on, writes `a. C.` with
  a space, which is why its score fell. A user dictionary
  ([`--user-words`](../litsea-cli/segment.md#user-dictionary---user-words))
  with those abbreviations keeps them whole.
- A sentence end can still keep its period after a single capital letter
  (`vitamin C. It helped.`, `It was plan B. They left.`), as an initial does, after a
  rarer word that ends like a title (`Hard to adapt. She left.`, from
  `Capt.`), or after some names, such as `Sol.` and `Pop.` in Portuguese.

Languages that put no space after a sentence-final mark do not need this:
joined, the Word F1 of the Japanese, Chinese, Thai and Classical Chinese
segmentation models on the dev splits changes by 0.13 points at most.

## One Paragraph per Line

With `--paragraphs`, `litsea corpus convert` writes one paragraph per line
instead of one sentence per line. A paragraph starts at a `# newpar` or
`# newdoc` comment of the CoNLL-U file, and its sentences are joined with the
space that the text has between them.

It is for treebanks whose sentences are much shorter than the text a model
will see. The sentences of UD Classical_Chinese-Kyoto average 5.21
characters, and its paragraphs 96.70 (train split), so the bundled
Classical Chinese models are trained on the sentences followed by the
paragraphs (issue #334; see
[Classical Chinese](../language-support/classical-chinese.md#sentences-and-paragraphs)):

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l lzh -o /tmp)
litsea corpus convert "$conllu_file" lzh_sentences.tsv
litsea corpus convert --paragraphs "$conllu_file" lzh_paragraphs.tsv
litsea train -l classical_chinese --epochs 20 lzh_sentences.tsv lzh_paragraphs.tsv my.model
```

## A Treebank with Only a Test Split

UD Cantonese-HK has only a test split (1,004 sentences and 13,918 words),
so `download_udtreebank.sh -l yue` prints the path of its test file. The
bundled Cantonese models are trained on the whole treebank five times,
followed by the train split of UD Chinese-GSD, which raised the Word F1 on
documents held out of training by 5.11 points (issue #382; see
[Cantonese](../language-support/cantonese.md#training-data)):

```sh
hk=$(bash scripts/corpus/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
litsea corpus convert --format space "$hk" "$hk" "$hk" "$hk" "$hk" "$gsd" yue_corpus.txt
```

## A Data Set That Is Not a UD Treebank

The Lao models are trained on
[HVULao_NLP](https://github.com/HaHVU/HVULao_NLP) (issue #388), which
has a training split of 10,000 sentences and a test split of 1,000, each
as raw sentences, segmented sentences and tagged sentences in separate
files, with 28 tags of its own. `scripts/corpus/download_hvulao.sh` fetches the
commit the bundled models were built from, and `scripts/corpus/corpus_hvulao.py`
writes the space-preserving TSV corpus (with `--pos`, its `word/POS`
form, the tags mapped to UPOS):

```sh
hvu=$(bash scripts/corpus/download_hvulao.sh -o /tmp)
scripts/corpus/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
scripts/corpus/corpus_hvulao.py --split test "$hvu" lao_test.tsv
```

The script pairs each segmented sentence with its raw sentence and copies
the spaces of the raw text onto it; sentences without a raw counterpart
(27 of the training split) are left out, and it reports on standard
error how many it wrote. See [Lao](../language-support/lao.md#training-corpus).

The Classical Tibetan models are trained on
[classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus)
(issue #416), four texts in CoNLL-U with UPOS tags. The spaces of the text
are missing from the CoNLL-U files, so `scripts/corpus/corpus_tibetan.py` copies
them from the raw text of the same repository. `scripts/corpus/download_tibetan.sh`
fetches the commit the bundled models were built from:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o /tmp)
scripts/corpus/corpus_tibetan.py "$tib" tibetan_corpus.tsv
scripts/corpus/corpus_tibetan.py --pos "$tib" tibetan_corpus_pos.tsv
```

The corpus has each text twice: cut at the spaces after a shad, and as
whole pages. `--part head` and `--part tail` write the first four fifths and
the last fifth of the pages of each text, `--lines units` and `--lines pages`
one of the two forms, and `--text` a single text. See
[Classical Tibetan](../language-support/classical-tibetan.md#training-corpus).

The Hindi models are trained on a small treebank and on sentences of the Hindi Wikipedia
that a language model tagged (issue #539). These sentences are in the repository, in
`resources/train/hindi_wikipedia.tsv`, so the training needs no other data than the treebank.
`scripts/corpus/corpus_hindi.py` made the file. See
[Hindi](../language-support/hindi.md#tagged-text-of-the-wikipedia).

The Arabic models are trained in the same way (issue #540), with `resources/train/arabic_wikipedia.tsv` and
`arabic_tatoeba.tsv`, where a language model has cut the words as well. `scripts/corpus/corpus_arabic.py` made
the files. See [Arabic](../language-support/arabic.md#tagged-text).

The Afrikaans models are trained in the same way (issue #422), with `resources/train/afrikaans_wikipedia.tsv` and
`afrikaans_tatoeba.tsv`. Here the language model learned the tags from a second corpus as well, which is not in the
repository. `scripts/corpus/corpus_afrikaans.py` made the files. See
[Afrikaans](../language-support/afrikaans.md#tagged-text).

The Marathi models are trained on both treebanks and on `resources/train/marathi_wikipedia.tsv` and
`marathi_tatoeba.tsv` (issue #455). `scripts/corpus/corpus_marathi.py` made these files. See
[Marathi](../language-support/marathi.md#tagged-text).

The Polish models are trained on [NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP) (issue #464), a corpus tagged
by hand with a tag set of its own. `scripts/corpus/corpus_nkjp.py` turns the tags into those of UD and leaves out
paragraphs with a missing space or contact data. One text of 20 goes to the file of `--test`:

```sh
nkjp=$(bash scripts/corpus/download_nkjp.sh -o /tmp)
python3 scripts/corpus/corpus_nkjp.py --test polish_test.tsv "$nkjp" polish_corpus.tsv
```

See [Polish](../language-support/polish.md#tags).

## Corpus from Wikipedia Dump

For larger-scale training, you can build a corpus from a full Wikipedia dump using `scripts/corpus/corpus_wikidump.sh`. This extracts plain text with [wicket](https://github.com/mosuka/wicket), filters for actual sentences, and tokenizes with [lindera](https://github.com/lindera/lindera).

### Usage

Download a dump with `scripts/corpus/download_wikidump.sh` (`-l lang`: `ja`, `ko` or `zh`, default `ja`, or `LANG_CODE` when set; `-o output_dir`, default the current directory). It saves `<lang>wiki-latest-pages-articles.xml.bz2` from `dumps.wikimedia.org`, skips the download if that file already exists, and prints the file's path:

```sh
dump_file=$(bash scripts/corpus/download_wikidump.sh -l ja -o /tmp)
bash scripts/corpus/corpus_wikidump.sh "$dump_file" corpus_ja.txt
```

Or pass a dump file you already have:

```sh
# Japanese (default)
bash scripts/corpus/corpus_wikidump.sh jawiki-latest-pages-articles.xml.bz2 corpus_ja.txt

# Korean
bash scripts/corpus/corpus_wikidump.sh -l ko kowiki-latest-pages-articles.xml.bz2 corpus_ko.txt

# Chinese
bash scripts/corpus/corpus_wikidump.sh -l zh zhwiki-latest-pages-articles.xml.bz2 corpus_zh.txt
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
