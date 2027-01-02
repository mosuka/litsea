# corpus

Make a training corpus from a treebank. `convert` reads the treebank;
`augment` and `join` then change some of the sentences of a language written
with spaces, so that the corpus looks more like the text a model will see.

```sh
litsea corpus convert treebank.conllu corpus.tsv
litsea corpus augment -l english corpus.tsv augmented.tsv
litsea corpus join augmented.tsv joined.tsv
litsea train -l english --epochs 100 joined.tsv my.model
```

[Preparing a Corpus](../training-guide/preparing-corpus.md) explains which of
them a language needs, and the page of each language has the commands for its
bundled models (see [Training
Procedure](../pre-trained-models.md#training-procedure)).

## corpus convert

```sh
litsea corpus convert [OPTIONS] <CONLLU>... <CORPUS>
```

Makes one corpus from [CoNLL-U](https://universaldependencies.org/format.html)
files, the format of the Universal Dependencies treebanks. Every word gets its
UPOS tag, so the corpus trains both kinds of model.

| Option | Description | Default |
|--------|-------------|---------|
| `--format <FORMAT>` | What separates the words: `tsv` (tabs, with a word `" "` for every space of the text) or `space` (the spaces of the text are lost) | `tsv` |
| `--paragraphs` | Write one paragraph per line instead of one sentence. A paragraph starts at a `# newpar` or `# newdoc` comment | |
| `-l`, `--language <LANGUAGE>` | Cut the words of a treebank of this language in one way, `turkish`, `romanian`, `italian`, `hindi` or `arabic`, put the spaces of its text in their places, `czech`, or give its words the tags that UD means for them, `afrikaans`, or those of the training data, `polish`, or do all three, `marathi`. Any other language is an error, since its treebanks need no option (see below) | |

For a treebank with this sentence:

```text
# text = He was out.
1	He	he	PRON	_	_	3	nsubj	_	_
2	was	be	AUX	_	_	3	cop	_	_
3	out	out	ADV	_	_	0	root	_	SpaceAfter=No
4	.	.	PUNCT	_	_	3	punct	_	_
```

the corpus has this line, here with `→` for a tab, and a space between two
of them for a space of the text:

```text
He/PRON→ →was/AUX→ →out/ADV→./PUNCT
```

and with `--format space`, which loses the spaces of the text, this one:

```text
He/PRON was/AUX out/ADV ./PUNCT
```

A multiword token such as `don't` (`do` + `n't`) is cut into its words where
they spell it, and is one word where they do not, such as French `du` (`de` +
`le`); see [Adding a New
Language](../language-support/adding-a-new-language.md#step-6-choose-a-corpus-protocol)
for the rules.

The command stops at a line that is not CoNLL-U and at a word without a UPOS
tag, and names the line. With `--format space` it stops at a word that has a
space. It does not write the corpus over a CoNLL-U file, which is what the
last argument would be if the corpus were forgotten.

The Turkish treebanks cut the same form in one place and not in another. With `-l
turkish`, they are all cut in one way: `güzeldi` is `güzel` and `di`, and `geliyordu` is one
word. Use it for the sentences that a Turkish model is scored on, too. It works on the
features of the words, so it needs a treebank that has them, and leaves out sentences with
some words that have none (see [Turkish](../language-support/turkish.md#one-way-to-cut)).
For UD Turkish-Tourism:

```text
Sentences: 15473
Left out: 51
```

The Romanian treebanks differ in smaller things, mostly in numbers. With `-l romanian`,
`35%`, `20-40`, `275/2004` and `prim-ministru` are one word everywhere, and a hyphen belongs
to the pronoun after a verb (`bazându`, `-se`). Sentences with marks that stand for others
are left out (see [Romanian](../language-support/romanian.md#one-way-to-cut)).

The Czech treebank UD Czech-CAC has some spaces in the wrong places. With `-l czech`, `je- li` is
`je-li`, and `" slovo "` is `"slovo"`. The words stay as they are. Text with its spaces in the
right places does not change; two words that are written as one, such as `jmenujese` for `jmenuje
se`, get a space in any treebank (see
[Czech](../language-support/czech.md#numbers-that-the-treebank-lacks)).

The Italian treebanks are small and do not agree on a few things. With `-l italian`, `ai`,
`Emilia-Romagna`, `2004-2006` and `4,4` are one word everywhere, `l' uomo` and `parola ,` in UD
Italian-MarkIT lose their wrong spaces, and some words of UD Italian-PUD, such as `milioni` and
`suo`, get the tag that they have in the others (see
[Italian](../language-support/italian.md#one-way-to-cut-and-to-tag)).

UD Hindi-PUD has some abbreviations and ranges as one word and some as two or more. With `-l hindi`,
`डॉ.` and `कि.मी.` are one word everywhere, and `2009-10`, `35%` and `$100` are cut at their marks (see
[Hindi](../language-support/hindi.md#one-way-to-cut)).

UD Arabic-PUD has some words written together as one word and some as two. With `-l arabic`, `بما` is two
words (`ب`, `ما`) everywhere and `فيما` and `مما` are one, a number is cut from the letters next to it
(`الـ84`), and `د.` and `ق.م.` keep their periods (see
[Arabic](../language-support/arabic.md#one-way-to-cut)).

UD Afrikaans-AfriBooms has numbers as `SYM`, and acronyms, abbreviations and the first parts of compounds as
`X`. With `-l afrikaans`, they get the tags that UD means for them, such as `NUM` and `PROPN`, and a number
with a space inside is two words (see
[Afrikaans](../language-support/afrikaans.md#the-tags-of-the-treebank)).

UD Marathi-CMUPAN has a space on both sides of every mark, abbreviations that are cut from their period in
some places, and other tags for small words than UD Marathi-UFAL. With `-l marathi`, the marks get their
places, the words are cut in one way, and both treebanks have the same tags. A sentence with a word that is
tagged as a mark is left out (see [Marathi](../language-support/marathi.md#the-tags-of-the-treebanks)).

UD Polish-PUD has `ADJ` for the number of a year or a day (`w 1998 roku`). With `-l polish`, every number in
digits is `NUM`, as in the training data of the Polish models (see [Polish](../language-support/polish.md#tags)).

## corpus augment

```sh
litsea corpus augment [OPTIONS] --language <LANGUAGE> <CORPUS> <OUTPUT>
```

Rewrites some of the sentences and adds others, for what the text of a
language has and its treebanks do not:

| Language | Sentences rewritten as typeset text | Sentences with their punctuation attached | Sentences added |
|----------|-----------:|-----------:|-----------|
| `english` | | | Titles (`Prof.`), initials (`J.`), `a.m.` and `p.m.`; a short name at the end (`World Cup.`) |
| `french` | 50% | | Titles (`Mme.`), initials |
| `spanish` | 50% | | Titles (`Sra.`); a short name at the end |
| `portuguese` | | | Titles (`Exmo.`), initials; a short name at the end |
| `russian` | 50% | | Places, addresses, titles and currencies (`ул.`, `проф.`, `руб.`) |
| `german` | 50% | | Ordinals (`3.`), initials, Roman numerals (`II.`), titles and other abbreviations (`Dr.`, `ca.`, `z.`), `n. Chr.` and `v. Chr.` after a year; a short name at the end |
| `vietnamese` | | 25% | Titles (`TS.`) |
| `indonesian` | 50% | | Titles (`Prof.`), initials, addresses and companies (`Jl.`, `PT.`); attached pronouns and particles (`rumahku`, `kulihat`, `datanglah`); a short name at the end |
| `hebrew` | | | None; numbers are changed (see below) |
| `turkish` | | | Ordinals (`3.`, `II.`), initials, titles and other abbreviations (`Prof.`, `vb.`), also in brackets (`(d. 1923)`); numbers are changed (see below) |
| `romanian` | | | Titles and other abbreviations (`dl.`, `sec.`, `jud.`), initials; ordinals in digits (`3-a`, `9-lea`), `Și-a` at the start of a sentence, three periods after a word, a unit at the end (`300 m.`), `e-mail`; each sentence again without diacritics |
| `dutch` | 50% | | Titles and other abbreviations (`dr.`, `bijv.`), some only before a number (`blz.`, `okt.`); a unit or a short name at the end (`300 m.`, `World Cup.`), a capital letter before a comma (`Karel V,`) |
| `czech` | 50% | | Abbreviations, titles and units (`např.`, `Dr.`, `km/h`), initials, names with digits (`F1`), numbers before an adjective (`53letý`), ranges and scores, words in quotation marks and others, 5,040 in all; each sentence again without diacritics |
| `italian` | 60% | | Titles and other abbreviations (`dott.`, `ecc.`, `a.C.`), some only before a number (`n.`, `art.`), initials; pronouns after a verb (`farlo`, `andarsene`, `Guardami`) and words that only look like that (`carne`), amounts and units (`€ 5`, `50 km/h`), compounds with a hyphen, a Roman numeral or a letter at the end; a short name at the end. Some numbers are changed (see below) |
| `polish` | 10%, with no-break spaces only | | Verbs with an ending (`usiadłem`) and words that only look like one (`oddziałem`), names, acronyms and other words with a hyphen (`Kowalska-Nowak`, `F-16`), units with a small digit (`km²`), years of an era (`44 r. p.n.e.`), words of other scripts (`Сергей`), lines in capital letters; each line again without diacritics. Some numbers are changed (see below) |
| `japanese` | | | 100 of the sentences again without their full stop (`。`) |
| `chinese`, `cantonese` | | | 200 sentences with a word in Latin letters or another script in the place of a noun or a name |
| `thai`, `classical_chinese`, `classical_tibetan` | | | 100 sentences with a word of another script in the place of a noun or a name (`Сергей`) |
| `lao` | | | 50 sentences with an abbreviation that has a period after each letter (`U.S.`), in the place of one in capital letters |

These are the amounts that the bundled models are trained with. For any other
language there is nothing to do, and the command is an error.

German sentences are mended first, since the text of UD German-GSD is not that
of its source: the spaces around the hyphens and slashes of
`Paul - Löbe - Haus` are closed, and sentences that the treebank has cut in two after `am 3.`
or that end with an abbreviation are left out (see
[German](../language-support/german.md#the-text-of-the-treebank)). So are
Indonesian ones, for UD Indonesian-GSD: the spaces around its hyphens and slashes
and before its percent signs are closed, and abbreviations get their period back
(see [Indonesian](../language-support/indonesian.md#the-text-of-the-treebanks)). In
other text a hyphen with spaces is a dash, so use `--no-mend` for it.

Czech sentences are mended too, for UD Czech-CAC, which has `#` for every number and `*` for units
and initials: something that fits the words around it is written for each, such as a year after
`roce`, and sentences where nothing fits are left out (see
[Czech](../language-support/czech.md#numbers-that-the-treebank-lacks)).

Hebrew ranges of numbers that are one word, such as `1948–1954`, become three, as most
of UD Hebrew-IAHLTwiki are. Then some of the integers get a decimal point or a comma
before three more digits, or become a range, since the treebanks have few such numbers
(see [Hebrew](../language-support/hebrew.md#numbers)). Half of the Turkish integers get
decimals, a percent sign or a period before the thousands, or become a range, a time or a
date (see [Turkish](../language-support/turkish.md#abbreviations-ordinals-and-numbers)). In 0.4 of
their places, Italian ones get decimals or a period before the thousands, or become a range, a
fraction or a time (see
[Italian](../language-support/italian.md#abbreviations-and-other-added-sentences)), and Polish ones get
decimals or a space before the thousands, or become a range, a time or a date (see
[Polish](../language-support/polish.md#hyphens-units-years-other-scripts-and-numbers)).

| Option | Description | Default |
|--------|-------------|---------|
| `-l`, `--language <LANGUAGE>` | Language of the corpus (required) | |
| `--no-mend` | Do not mend the text: for text other than that of UD German-GSD, UD Indonesian-GSD and UD Czech-CAC, and to leave ranges of numbers as they are (German, Indonesian, Hebrew, Czech) | |
| `--typeset <SHARE>` | Share of the sentences to rewrite as typeset text, in `0.0..=1.0` (French, Spanish, Russian, German, Indonesian, Dutch, Czech, Italian, Polish) | `0.5`; `0.6` for Italian; `0.1` for Polish |
| `--style <STYLE>` | Rewrite them all in this style, instead of each in a random one: `curly`, `nbsp`, `nnbsp` or `tight` for French, `curly`, `angle` or `thin` for Spanish, `angle`, `nbsp`, `straight`, `curly` or `low` for Russian, `low`, `nbsp`, `angle`, `straight` or `swiss` for German, `percent` for Indonesian, `curly`, `single`, `low` or `comma` for Dutch, `low`, `nbsp`, `angle`, `single` or `curly` for Czech, `curly`, `angle` or `accents` for Italian, and `nbsp` for Polish. `tight`, `swiss` and, for Russian, `curly` and `low` are used only if they are named | |
| `--punctuation <SHARE>` | Share of the sentences to attach the punctuation in, in `0.0..=1.0` (Vietnamese) | `0.25` |
| `--abbreviations <N>` | Sentences to add for each abbreviation; as many more show the end of a sentence after a word like it, if the corpus has one. `0` adds none | `10`; `20` for Russian, German, Turkish and Italian; `40` for Romanian |
| `--attached-words <N>` | Sentences to add for each kind of attached word, such as the `ku` of `rumahku` (Indonesian), the `-a` of `3-a` (Romanian) and the period of `300 m.` (Romanian, Dutch), and, for Czech, for each abbreviation, with 78 times as many for the other forms. For Italian, 99 times as many for verbs with pronouns, amounts and the other forms, and a third as many for each word that only looks like a verb with a pronoun. For Polish, this is the number for each word that an ending is attached to (`żebyś`), half as many have each verb in the past tense with each ending, twice as many each noun that looks like one, 8 times as many each verb in the present tense that does, and 12 to 100 times as many a hyphen, a unit, an era, letters of another script or capital letters. The corpus must have tags. `0` adds none | `60`; `200` for Romanian; `600` for Dutch; `40` for Czech; `20` for Italian; `4` for Polish |
| `--short-names <N>` | Sentences to add that end with a name of two or three letters (`World Cup.`), half of them of each length, to balance the abbreviations, whose period stays (English, Spanish, Portuguese, German, Indonesian, Italian). `0` adds none | `600`; `300` for English and Italian; `1200` for German |
| `--without-diacritics <SHARE>` | Share of the sentences to add again without their diacritics (`facut` for `făcut`), in `0.0..=1.0` (Romanian, Czech, Polish). `0` adds none | `1` |
| `--numbers <SHARE>` | Share of the integers to write with a decimal point, with a mark before the thousands or as a range, in Turkish also as a percentage, a time or a date, in Italian also as a fraction or a time, and in Polish also as a time or a date, in `0.0..=1.0` (Hebrew, Turkish, Italian, Polish) | `0.25`; `0.5` for Turkish; `0.4` for Italian and Polish |
| `--other-scripts <N>` | Sentences to add with a word of another script, made of letters in no order (Chinese, Cantonese, Thai, Classical Chinese, Classical Tibetan). The corpus must have tags. `0` adds none | `100`; `200` for Chinese and Cantonese |
| `--open-ends <N>` | Sentences to add again without the full stop at their end (Japanese). The corpus can have tags or not. `0` adds none | `100` |
| `--dotted-abbreviations <N>` | Sentences to add with an abbreviation that has a period after each letter, made of two or three letters in no order, in the place of one in capital letters between two spaces (Lao). The corpus can have tags or not. `0` adds none | `50` |
| `--seed <N>` | Seed of the random choices. The same seed gives the same corpus | `0` |

What the styles write is in [French](../language-support/french.md#typography),
[Spanish](../language-support/spanish.md#typography),
[Russian](../language-support/russian.md#typography),
[German](../language-support/german.md#typography),
[Indonesian](../language-support/indonesian.md#percent-signs),
[Dutch](../language-support/dutch.md#typography),
[Czech](../language-support/czech.md#typography),
[Italian](../language-support/italian.md#typography) and
[Polish](../language-support/polish.md#hyphens-units-years-other-scripts-and-numbers), what attaching
punctuation does in [Vietnamese](../language-support/vietnamese.md#punctuation),
and what the attached words are in
[Indonesian](../language-support/indonesian.md#words-that-meet-without-a-space),
[Romanian](../language-support/romanian.md#abbreviations-ordinals-and-periods),
[Dutch](../language-support/dutch.md#abbreviations-and-the-ends-of-sentences),
[Czech](../language-support/czech.md#abbreviations-and-other-added-sentences),
[Italian](../language-support/italian.md#abbreviations-and-other-added-sentences) and
[Polish](../language-support/polish.md#added-sentences). Why five languages have sentences with words of
other scripts is in [Words of Other
Scripts](../language-support/overview.md#words-of-other-scripts) and, for Chinese and Cantonese, in
[Chinese](../language-support/chinese.md#training-corpus) and
[Cantonese](../language-support/cantonese.md#training-data), and why Japanese has sentences without their
full stop is in [Japanese](../language-support/japanese.md#training-corpus). Why Lao has sentences with
abbreviations is in [Lao](../language-support/lao.md#names-and-abbreviations-in-latin-letters).
[Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line) says
why abbreviations are needed.

To score a model on typeset text, rewrite the whole gold corpus in one style, and
add no sentences to it. That takes `--abbreviations 0`, and also `--short-names 0`
for Spanish and German, `--attached-words 0` for Dutch, and both for Indonesian. For Czech, it takes
`--attached-words 0 --without-diacritics 0`, for Italian `--abbreviations 0 --short-names 0
--attached-words 0 --numbers 0`, and for Polish `--attached-words 0 --numbers 0 --without-diacritics 0`:

```sh
litsea corpus augment -l french --typeset 1 --style nnbsp --abbreviations 0 gold.tsv typeset.tsv
litsea evaluate my.model typeset.tsv
```

The command says how many sentences it changed and added. A sentence that is
chosen but has nothing to rewrite is not counted. For the train split of
UD French-GSD:

```text
Sentences: 14450
Typeset: 4560
Added: 580
```

## corpus join

```sh
litsea corpus join [OPTIONS] <CORPUS> <OUTPUT>
```

Puts some of the sentences into one line with the one before, with a space
between them. A model trained on one sentence per line never sees a period
that ends a sentence inside a line, and leaves it in the word before it
(`home.` in `I went home. She stayed.`). Run it last.

| Option | Description | Default |
|--------|-------------|---------|
| `--fraction <SHARE>` | Share of the sentences to put after the one before, in `0.0..=1.0` | `0.25` |
| `--max-sentences <N>` | The most sentences of the corpus in one line | no limit |
| `--seed <N>` | Seed of the random choices. The same seed gives the same corpus | `0` |

A sentence is put only after one that ends with `.` `?` `!` `…`, the
full-width form of one of the first three, `؟` or the danda `।`, maybe before closing
quotation marks or brackets.

`--fraction 1 --max-sentences 5` makes lines of five sentences of a gold
corpus, to score a model on.

`augment` and `join` need a corpus separated by tabs, as `convert` writes it
by default, with tags or without. They write each line with the tags it had.
