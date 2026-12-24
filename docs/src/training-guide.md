# Training Guide

This guide walks you through training custom word segmentation and POS tagging models with Litsea.

Both workflows use [Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks as the data source.

## Word Segmentation (AdaBoost)

1. [Prepare a corpus](training-guide/preparing-corpus.md) from a UD Treebank: `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp) && bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt`
2. [Extract features](training-guide/extracting-features.md) from the corpus
3. [Train a model](training-guide/training-models.md) using AdaBoost

## POS Tagging (Two-Stage)

1. [Prepare a POS corpus](training-guide/preparing-corpus.md) from a UD Treebank: `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp) && bash scripts/corpus_udtreebank.sh -p "$conllu_file" pos_corpus.txt`
2. [Extract two-stage features](training-guide/extracting-features.md): `litsea extract --pos -l japanese pos_corpus.txt features`
3. [Train a two-stage POS model](training-guide/training-models.md): `litsea train --pos --num-epochs 50 features model.model`

## Per-Language Differences

The pipeline (prepare → extract → train) and the scripts are shared by all
ten languages. Only two things are language-specific:

1. **The `-l` flag on `extract`** selects the language's character-type
   classification and feature templates (Japanese 8 types, Chinese 9,
   Korean 10, English 7, Thai 9, Classical Chinese Chinese's 9,
   Vietnamese English's 7, Cantonese Chinese's 9 with its own function
   words, Lao Thai's 9 with Lao letters, French English's 7 with accented
   Latin letters; Korean, English, Thai, Classical Chinese, Vietnamese, Lao
   and French use no WC features, and Vietnamese alone uses the `SY`
   syllable features — see the
   [language support overview](language-support/overview.md)). Models are
   therefore language-specific.
2. **Korean, English, Thai, Vietnamese, Lao and French use the
   space-preserving TSV corpus format.** Korean, English and French are
   written with spaces between
   words, and those spaces are the strongest boundary signal; Thai and Lao
   have spaces between phrases; Vietnamese puts a space between syllables,
   inside words as well as between them. Their corpora keep the spaces as
   tokens
   (`corpus_udtreebank.sh -s` + `litsea extract --format tsv`). Japanese,
   Chinese, Classical Chinese and Cantonese are written without spaces, so they use
   the plain space-separated format. The Classical Chinese corpus adds
   the same text as paragraphs after the sentences
   (`corpus_udtreebank.sh -j`; see [Preparing a Corpus](training-guide/preparing-corpus.md#one-paragraph-per-line)),
   and the Vietnamese corpus rewrites a quarter of its sentences with the
   punctuation attached (`attach_punctuation.py`; see [Preparing a
   Corpus](training-guide/preparing-corpus.md#punctuation-attached-to-words)),
   the Cantonese corpus is UD Cantonese-HK five times followed by the
   UD Chinese-GSD train split, the Lao corpus comes from HVULao_NLP
   through `scripts/corpus_hvulao.py` rather than `corpus_udtreebank.sh`,
   and the French corpus joins three treebanks and rewrites half of its
   sentences in typeset styles (`scripts/typeset_french.py`; see
   [French](language-support/french.md#typography))
   (see [Training Procedure](pre-trained-models.md#training-procedure)).

```sh
# Japanese / Chinese / Classical Chinese / Cantonese: space-separated corpus
bash scripts/corpus_udtreebank.sh "$conllu_file" corpus.txt
litsea extract -l japanese corpus.txt features.txt

# Korean / English / Thai / Vietnamese / Lao / French: space-preserving TSV corpus
bash scripts/corpus_udtreebank.sh -s "$conllu_file" corpus.tsv
litsea extract -l korean --format tsv corpus.tsv features.txt
```

The `train` step's command shape is the same for all ten languages, but
the actual hyperparameters differ. `-t 0.0001 -i 20000` (see [Training
Models](training-guide/training-models.md)) is a good starting point when
training a plain AdaBoost model from scratch with `litsea train`, but it is
not what the bundled `japanese`/`chinese`/`korean`/`english`/`thai`/`classical_chinese`/`vietnamese`/`cantonese`/`lao`/`french` models use --
those go through a different procedure with per-language epoch counts and,
for all but Korean, Vietnamese, Cantonese, Lao and French, pruning. See [Training Procedure](pre-trained-models.md#training-procedure)
for the actual recipe.

## Additional Topics

- [Evaluating Models](training-guide/evaluating-models.md) -- assess model quality
- [Retraining Models](training-guide/retraining-models.md) -- fine-tune existing models
