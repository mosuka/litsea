# Training Guide

This guide shows how to train your own word segmentation and POS tagging models with Litsea.

It uses [Universal Dependencies (UD)](https://universaldependencies.org/) treebanks as the training data.

## The Steps

1. [Prepare a corpus](training-guide/preparing-corpus.md)
2. [Train a model](training-guide/training-models.md) with `litsea train`
3. [Evaluate it](training-guide/evaluating-models.md) with `litsea evaluate` on text that was not trained on

For Japanese, for example:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)
litsea corpus convert --format space "$conllu_file" corpus.txt

# Word segmentation
litsea train -l japanese --epochs 50 corpus.txt my.model

# Word segmentation and POS tagging
litsea train -l japanese --pos --epochs 50 corpus.txt my_pos.model
```

Every word of the corpus has its UPOS tag, and one corpus trains both kinds of
model.

## Per-Language Differences

The steps are the same for all languages. Two things differ:

1. **`-l`** selects the language's character-type classification and feature
   templates (Japanese has 8 character types and the `WC` and `TW`
   templates, for example; see [How Languages
   Differ](language-support/overview.md#how-languages-differ)). A model
   therefore works for its language only.
2. **Languages whose text has spaces use the space-preserving corpus
   format** ([How Languages
   Differ](language-support/overview.md#how-languages-differ) lists them).
   Korean and English, for example, are written with spaces between words,
   and those spaces are the strongest boundary signal; Thai has spaces
   between phrases; Vietnamese puts a space between syllables, inside words
   as well as between them. Their corpora keep the spaces as tokens, with
   tabs between the tokens, which is what `litsea corpus convert` writes
   without `--format space`. `litsea train` sees from the tabs which format a
   corpus has.

```sh
# Text without spaces, such as Japanese
litsea corpus convert --format space "$conllu_file" corpus.txt
litsea train -l japanese corpus.txt my.model

# Text with spaces, such as Korean
litsea corpus convert "$conllu_file" corpus.tsv
litsea train -l korean corpus.tsv my.model
```

The corpora of some bundled models have further steps:

- The English, Vietnamese, French, Spanish, Portuguese, Russian, German,
  Indonesian, Dutch, Czech and Italian corpora pass through `litsea corpus augment`, which mends the text of
  the German, the Indonesian and the Czech one, attaches the punctuation in a quarter of the Vietnamese sentences,
  rewrites half of the French, Spanish, Russian, German, Dutch and Czech ones, and more of the
  Italian one, in typeset styles, writes `persen` as `%` in some of the Indonesian ones, and adds
  sentences for abbreviations such as `Prof.` in all eleven, in Indonesian for
  attached words such as the `ku` of `rumahku`, in Dutch for ends of sentences such as
  `300 m.`, and in Italian for pronouns after a verb, amounts and compounds (see
  [Preparing a
  Corpus](training-guide/preparing-corpus.md#what-treebanks-do-not-show)).
  The Hebrew one passes through it too, which changes some of its numbers, and so does the
  corpus of UD Turkish-BOUN, with sentences for abbreviations and other numbers, and the
  Romanian one, with sentences for abbreviations and attached words. The Romanian and the Czech
  corpus have each sentence again without its diacritics.
- The words of the Turkish, the Romanian, the Italian, the Hindi and the Arabic treebanks are cut in
  one way first, with `litsea corpus convert -l turkish`, `-l romanian`, `-l italian`, `-l hindi` and
  `-l arabic` (see [Preparing a
  Corpus](training-guide/preparing-corpus.md#words-that-are-not-cut-in-one-way-turkish-romanian-italian-hindi-arabic)). The
  spaces of UD Czech-CAC are put in their places with `-l czech`.
- Those fourteen, the Korean, the Persian, the Hindi, the Arabic, the Afrikaans and the Marathi one then pass through `litsea corpus join`, which
  puts some of the sentences into one line (see [Preparing a
  Corpus](training-guide/preparing-corpus.md#several-sentences-per-line)).
- The Classical Chinese corpus adds the same text as paragraphs after the
  sentences (`litsea corpus convert --paragraphs`; see [Preparing a
  Corpus](training-guide/preparing-corpus.md#one-paragraph-per-line)).
- Some corpora join several treebanks: two for Chinese, Spanish, Russian, Hebrew,
  Romanian, Dutch and Czech,
  three for French and Indonesian, four for Turkish and Italian and six for Portuguese.
- The Hindi corpus has the 500 sentences of UD Hindi-PUD that are from the news five times, and then
  11,000 lines of the Hindi Wikipedia that a language model tagged, which are in `resources/train/`
  (see [Hindi](language-support/hindi.md#tagged-text-of-the-wikipedia)).
- The Arabic corpus has the 500 sentences of UD Arabic-PUD that are from the news ten times, and then
  11,000 lines of the Arabic Wikipedia and 5,000 of Tatoeba that a language model cut and
  tagged, which are in `resources/train/` (see [Arabic](language-support/arabic.md#tagged-text)).
- The words of the Afrikaans treebank get other tags first, with `litsea corpus convert -l afrikaans`. The corpus
  has the treebank three times, and then 11,000 lines of the Afrikaans Wikipedia and 4,781 of Tatoeba that a
  language model tagged, which are in `resources/train/` (see
  [Afrikaans](language-support/afrikaans.md#tagged-text)).
- The words of the two Marathi treebanks are cut in one way and get the same tags first, with `litsea corpus
  convert -l marathi`. The corpus has both treebanks three times, and then 21,000 lines of the Marathi Wikipedia
  and 5,000 of Tatoeba that a language model tagged, which are in `resources/train/` (see
  [Marathi](language-support/marathi.md#tagged-text)).
- The Polish corpus is not a UD treebank: `scripts/corpus/corpus_nkjp.py` gives the words of NKJP1M-SGJP the tags of
  UD. It passes through `litsea corpus augment`, which adds sentences with verbs with an ending and
  with words that look like one, changes some of the numbers, and has each paragraph again without its diacritics, and not
  through `litsea corpus join` (see [Polish](language-support/polish.md#added-sentences)).
- The Russian corpus has UD Russian-GSD and the short texts of UD
  Russian-Taiga three times, after the books of Taiga.
- The German corpus leaves out the news of UD German-GSD, and the Romanian one three of the
  sources of UD Romanian-RRT. It has the others of them twice. The Dutch one leaves out 60
  sentences of UD Dutch-Alpino, and the Czech one the 1,403 sentences of UD Czech-CAC where nothing
  tells what a wildcard stands for.
- The Cantonese corpus is UD Cantonese-HK five times followed by the UD
  Chinese-GSD train split.
- The Lao corpus comes from HVULao_NLP through `scripts/corpus/corpus_hvulao.py`,
  and the Classical Tibetan corpus from Tibetan in Digital Communication
  through `scripts/corpus/corpus_tibetan.py`, rather than from a treebank.
- The Hindi corpus is the news of UD Hindi-PUD five times, followed by the tagged sentences of
  the Hindi Wikipedia in `resources/train/hindi_wikipedia.tsv`.

The page of each language has the commands that make its bundled models, to copy
and run; [Training Procedure](pre-trained-models.md#training-procedure) has the
settings of all of them and the links to the pages.

## Additional Topics

- [Evaluating Models](training-guide/evaluating-models.md) -- assess model quality
- [Retraining Models](training-guide/retraining-models.md) -- update a model with new data
