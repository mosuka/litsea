# Tagged text for training

Text that bundled models are trained on and that is not in a treebank. The commands on the page of the
language make the models from it, and `make check-models` compares them with those in `models/`, so
the files are here as they were made.

| File | Content |
|------|---------|
| `hindi_wikipedia.tsv` | 10,000 sentences and 1,000 headings of the Hindi Wikipedia, cut into words and tagged by a language model: 11,000 lines, 273,084 words |
| `hindi_wikipedia_articles.txt` | The title of the article of each line, from 4,418 articles |
| `arabic_wikipedia.tsv` | 10,000 sentences and 1,000 headings of the Arabic Wikipedia, cut and tagged by a language model: 11,000 lines, 305,980 words |
| `arabic_wikipedia_articles.txt` | The title of the article of each line, from 5,517 articles |
| `arabic_tatoeba.tsv` | 5,000 sentences of Tatoeba, cut and tagged by the same language model: 5,000 lines, 40,970 words |
| `arabic_tatoeba_sources.tsv` | The number of each sentence on Tatoeba and the name of its author, 189 in all |
| `afrikaans_wikipedia.tsv` | 10,000 sentences and 1,000 headings of the Afrikaans Wikipedia, cut into words and tagged by a language model: 11,000 lines, 268,849 words |
| `afrikaans_wikipedia_articles.txt` | The title of the article of each line, from 8,353 articles |
| `afrikaans_tatoeba.tsv` | The sentences of Tatoeba in Afrikaans, cut and tagged in the same way: 4,781 lines, 34,313 words |
| `afrikaans_tatoeba_sources.tsv` | The number of each sentence on Tatoeba and the name of its author, 69 in all |
| `marathi_wikipedia.tsv` | 20,000 sentences and 1,000 headings of the Marathi Wikipedia, cut into words and tagged by a language model: 21,000 lines, 418,576 words |
| `marathi_wikipedia_articles.txt` | The title of the article of each line, from 12,748 articles |
| `marathi_tatoeba.tsv` | 5,000 sentences of Tatoeba in Marathi, cut and tagged in the same way: 5,000 lines, 34,746 words |
| `marathi_tatoeba_sources.tsv` | The number of each sentence on Tatoeba and the name of its author, 5 in all |

The corpora have the format of `litsea corpus convert`: the words of a line are separated by tabs, a word
is `word/UPOS`, and a space of the text is a word without a tag.

**These are not gold data.** Nobody has corrected the tags, or the cuts of the Arabic words. The Hindi, the
Afrikaans and the Marathi words are cut by rules. On held-out news of UD Hindi-PUD, the tagger gives 96.7% of the words
the tag of the treebank. On held-out news of UD Arabic-PUD, the tagger has a word F1 of 99.57% and a tagged
word F1 of 96.24%. On the dev split of UD Afrikaans-AfriBooms, the three taggers give 98.7% of the words
the tag of the treebank, and on the dev split of UD Marathi-CMUPAN, those of Marathi 95.3%. Do not use
the files to score a model. The gold data are in [`resources/eval`](../eval/README.md).

## Hindi

The text is from the dump of the Hindi Wikipedia of December 1, 2026
(`hiwiki-20261201-pages-articles-multistream.xml.bz2`, two parts of 30 and 15 MB). The article
`https://hi.wikipedia.org/wiki/<title>` has the text and, in its history, the authors.

`scripts/corpus/corpus_hindi.py` chooses the sentences, cuts them into words, trains the taggers and tags
the words. The taggers are made from [MuRIL](https://huggingface.co/google/muril-base-cased) of Google
(Apache License 2.0), a language model for the languages of India, and are trained on the 500
sentences of UD Hindi-PUD that are from the news. No sentence of the gold file of Hindi is in the text
or was seen by the taggers. The words of other scripts that had been cut at their vowel signs (19 lines)
were joined later, as the script now leaves them, and are `PROPN`.

### License of the Hindi files

Unlike the rest of this repository (MIT), the two Hindi files are derived from the Hindi Wikipedia and are
licensed under **CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>). The changes:
sentences are chosen, the markup is removed, characters that show nothing are removed, the text is
brought to Unicode NFC, some abbreviation signs (`॰`) are written as periods and some dandas (`।`) as
vertical bars, as they are often typed, and the words are cut and tagged.

### Making the Hindi files again

You need Python 3, and about 2 GB for the packages and the language model. With other versions of the
packages or on another machine, a few tags can differ, and then the models do too. Wikimedia keeps a
dump for some months only, and another one gives other sentences:

```sh
python3 -m venv data/hindi/venv
data/hindi/venv/bin/pip install torch==2.16.0 --index-url https://download.pytorch.org/whl/cpu
data/hindi/venv/bin/pip install transformers==5.27.1
data/hindi/venv/bin/hf download google/muril-base-cased --local-dir data/hindi/muril
dump=https://dumps.wikimedia.org/hiwiki/20261201/hiwiki-20261201-pages-articles-multistream.xml.bz2
curl -r 60000000-89999999 -o data/hindi/part1.bz2 "$dump"
curl -r 185000000-199999999 -o data/hindi/part2.bz2 "$dump"
corpus=scripts/corpus/corpus_hindi.py
python3 $corpus choose data/hindi/words.tsv data/hindi/articles.txt data/hindi/part1.bz2 data/hindi/part2.bz2
for seed in 1 2 3; do
  data/hindi/venv/bin/python $corpus train --seed $seed data/hindi/muril data/hindi/news.tsv data/hindi/tagger$seed
done
data/hindi/venv/bin/python $corpus tag data/hindi/words.tsv data/hindi/tagged.tsv data/hindi/tagger1 data/hindi/tagger2 data/hindi/tagger3
```

`data/hindi/news.tsv` is what step 3 of [Build the
Models](../../docs/src/language-support/hindi.md#build-the-models) makes. Without a GPU, training the
three taggers took 40 minutes and tagging 4 minutes on a machine with 32 threads.

## Arabic

The text of `arabic_wikipedia.tsv` is from the dump of the Arabic Wikipedia of December 1, 2026
(`arwiki-20261201-pages-articles-multistream.xml.bz2`, two parts of 40 and 30 MB). The article
`https://ar.wikipedia.org/wiki/<title>` has the text and, in its history, the authors. The text of
`arabic_tatoeba.tsv` is from the export of [Tatoeba](https://tatoeba.org/) of December 31, 2026. The
sentence with the number N is at `https://tatoeba.org/sentences/show/N`.

`scripts/corpus/corpus_arabic.py` chooses the sentences, trains the taggers, and cuts and tags the words. The
taggers are made from [CAMeLBERT-MSA](https://huggingface.co/CAMeL-Lab/bert-base-arabic-camelbert-msa) of
the CAMeL Lab of New York University Abu Dhabi (Apache License 2.0), a language model for Arabic. They are
trained on the 500 sentences of UD Arabic-PUD that are from the news, and on 1,500 sentences of Tatoeba,
for the words that the dictionary [Camel Morph MSA](https://github.com/CAMeL-Lab/camel_morph) of the same
lab (CC BY 4.0) can cut in one way only. They choose among the cuts that this dictionary allows. No
sentence of the gold file of Arabic is in the text or was seen by the taggers.

### License of the Arabic files

- `arabic_wikipedia.tsv` and `arabic_wikipedia_articles.txt` are derived from the Arabic Wikipedia and are
  licensed under **CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>).
- `arabic_tatoeba.tsv` and `arabic_tatoeba_sources.tsv` are derived from Tatoeba and are licensed under
  **CC BY 2.0 FR** (<https://creativecommons.org/licenses/by/2.0/fr/>). The authors of the sentences are in
  the second file.

The changes: sentences are chosen, the markup is removed, characters that show nothing are removed, the text
is brought to Unicode NFC, the words are cut and tagged, and some lines are written in another way:
without the hamza of an alef (20% of the lines), with a final `ى` for `ي`, `ي` for `ى` or `ه` for `ة` (5%
each), with vowel marks (3%), or without the period at the end (20%).

### Making the Arabic files again

You need Python 3, and about 2 GB for the packages and the language model. As for Hindi, a few cuts and
tags can differ on another machine, and Wikimedia keeps a dump for some months only. Tatoeba keeps its
last export only, which has other sentences each week:

```sh
python3 -m venv data/arabic/venv
data/arabic/venv/bin/pip install torch==2.16.0 --index-url https://download.pytorch.org/whl/cpu
data/arabic/venv/bin/pip install transformers==5.27.1
data/arabic/venv/bin/hf download CAMeL-Lab/bert-base-arabic-camelbert-msa \
  config.json vocab.txt tokenizer_config.json special_tokens_map.json model.safetensors \
  --revision 5f73f6d061ac7c07950d8f55a9b17dcc7ff8033f --local-dir data/arabic/camelbert
db=https://raw.githubusercontent.com/CAMeL-Lab/camel_morph/aaa39653c2a53ebacf087f0b98e7f7cfb55cca81
db=$db/official_releases/lrec-coling2024_release/databases/camel-morph-msa/camel_morph_msa_v1.0.db
curl -o data/arabic/msa.db "$db"
dump=https://dumps.wikimedia.org/arwiki/20261201/arwiki-20261201-pages-articles-multistream.xml.bz2
curl -r 200000000-239999999 -o data/arabic/part1.bz2 "$dump"
curl -r 900000000-929999999 -o data/arabic/part2.bz2 "$dump"
tatoeba=https://downloads.tatoeba.org/exports/per_language/ara/ara_sentences_detailed.tsv.bz2
curl -o data/arabic/export.tsv.bz2 "$tatoeba"
corpus=scripts/corpus/corpus_arabic.py
python3 $corpus choose-wikipedia data/arabic/wikipedia.txt data/arabic/articles.txt data/arabic/part1.bz2 data/arabic/part2.bz2
python3 $corpus choose-tatoeba data/arabic/tatoeba.txt data/arabic/sources.tsv data/arabic/export.tsv.bz2
for seed in 1 2 3; do
  data/arabic/venv/bin/python $corpus train --seed $seed data/arabic/camelbert data/arabic/msa.db \
    data/arabic/news.tsv data/arabic/tatoeba.txt data/arabic/tagger$seed.pt
done
for text in wikipedia tatoeba; do
  data/arabic/venv/bin/python $corpus tag data/arabic/camelbert data/arabic/msa.db \
    data/arabic/$text.txt data/arabic/$text.tsv data/arabic/tagger{1,2,3}.pt
done
```

`data/arabic/news.tsv` is what step 3 of [Build the
Models](../../docs/src/language-support/arabic.md#build-the-models) makes. Without a GPU, training the three
taggers took 40 minutes and tagging 5 minutes on a machine with 32 threads.

The revision of CAMeLBERT in the command has the weights in the safetensors format, converted by a bot of
Hugging Face. They are the weights of the authors' Flax file. PyTorch 2.16 does not load the older file of
the authors as it is.

## Afrikaans

The text of `afrikaans_wikipedia.tsv` is from the dump of the Afrikaans Wikipedia of December 1, 2026
(`afwiki-20261201-pages-articles-multistream.xml.bz2`, 170 MB). The article
`https://af.wikipedia.org/wiki/<title>` has the text and, in its history, the authors. The text of
`afrikaans_tatoeba.tsv` is from the export of [Tatoeba](https://tatoeba.org/) of December 26, 2026, all
of its sentences with an author that have 3 to 50 words. The sentence with the number N is at
`https://tatoeba.org/sentences/show/N`.

`scripts/corpus/corpus_afrikaans.py` chooses the sentences, cuts them into words, trains the taggers and
tags the words. Sentences that may be a part of one, cut at the period of an abbreviation, are left out.
Marks, numbers and the abbreviations that it knows are tagged by rule. The taggers are made from
[AfroXLMR-base](https://huggingface.co/Davlan/afro-xlmr-base) (MIT), a language model for the
languages of Africa. They are trained on two corpora:

- the train split of UD Afrikaans-AfriBooms (1,315 sentences)
- 2,995 sentences of curriculum documents, magazines, news, novels and doctoral theses, the first nine
  tenths of each part of the [Afrikaans corpus](https://hdl.handle.net/20.500.12185/714) of the SADiLaR-IV
  project (South African Centre for Digital Language Resources, CC BY 4.0). `scripts/corpus/corpus_sadilar.py`
  gives its words the tags of UD

The text of the SADiLaR corpus is not in this repository, and no model of Litsea is trained on it. No
sentence of the gold file of Afrikaans is in the text or was seen by the taggers.

### License of the Afrikaans files

- `afrikaans_wikipedia.tsv` and `afrikaans_wikipedia_articles.txt` are derived from the Afrikaans Wikipedia
  and are licensed under **CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>).
- `afrikaans_tatoeba.tsv` and `afrikaans_tatoeba_sources.tsv` are derived from Tatoeba and are licensed under
  **CC BY 2.0 FR** (<https://creativecommons.org/licenses/by/2.0/fr/>). The authors of the sentences are in
  the second file.

The changes: sentences are chosen, the markup is removed, characters that show nothing are removed, the text
is brought to Unicode NFC, and the words are cut and tagged.

### Making the Afrikaans files again

You need Python 3, and about 6 GB for the packages, the language model and the taggers. As for Hindi, a few
tags can differ on another machine, and Wikimedia keeps a dump for some months only. Tatoeba keeps its last
export only, which has other sentences each week:

```sh
python3 -m venv data/afrikaans/venv
data/afrikaans/venv/bin/pip install torch==2.16.0 --index-url https://download.pytorch.org/whl/cpu
data/afrikaans/venv/bin/pip install transformers==5.27.1
data/afrikaans/venv/bin/hf download Davlan/afro-xlmr-base \
  config.json model.safetensors sentencepiece.bpe.model special_tokens_map.json tokenizer.json tokenizer_config.json \
  --revision 25f27299c247a6b73a767bd82d12444138b19337 --local-dir data/afrikaans/afroxlmr
sadilar=$(bash scripts/corpus/download_sadilar.sh -o data/afrikaans)
python3 scripts/corpus/corpus_sadilar.py --held-out data/afrikaans/held_out "$sadilar" data/afrikaans/sadilar.tsv
curl -o data/afrikaans/dump.xml.bz2 \
  https://dumps.wikimedia.org/afwiki/20261201/afwiki-20261201-pages-articles-multistream.xml.bz2
curl -o data/afrikaans/export.tsv.bz2 \
  https://downloads.tatoeba.org/exports/per_language/afr/afr_sentences_detailed.tsv.bz2
corpus=scripts/corpus/corpus_afrikaans.py
python3 $corpus choose-wikipedia data/afrikaans/wikipedia_words.tsv data/afrikaans/articles.txt data/afrikaans/dump.xml.bz2
python3 $corpus choose-tatoeba data/afrikaans/tatoeba_words.tsv data/afrikaans/sources.tsv data/afrikaans/export.tsv.bz2
for seed in 1 2 3; do
  data/afrikaans/venv/bin/python $corpus train --seed $seed data/afrikaans/afroxlmr data/afrikaans/tagger$seed \
    data/afrikaans/treebank.tsv data/afrikaans/sadilar.tsv
done
for text in wikipedia tatoeba; do
  data/afrikaans/venv/bin/python $corpus tag data/afrikaans/${text}_words.tsv data/afrikaans/$text.tsv \
    data/afrikaans/tagger{1,2,3}
done
```

`data/afrikaans/treebank.tsv` is what step 3 of [Build the
Models](../../docs/src/language-support/afrikaans.md#build-the-models) makes. Without a GPU, training the
three taggers took 46 minutes and tagging 2 minutes on a machine with 32 threads.

## Marathi

The text of `marathi_wikipedia.tsv` is from the dump of the Marathi Wikipedia of December 1, 2026
(`mrwiki-20261201-pages-articles-multistream.xml.bz2`, 114 MB). The article
`https://mr.wikipedia.org/wiki/<title>` has the text and, in its history, the authors. The text of
`marathi_tatoeba.tsv` is from the export of [Tatoeba](https://tatoeba.org/) of December 26, 2026. The
sentence with the number N is at `https://tatoeba.org/sentences/show/N`.

`scripts/corpus/corpus_marathi.py` chooses the sentences, cuts them into words, trains the taggers and tags
the words. It first takes sentences with forms of which the treebanks have few, such as abbreviations, ranges
and Latin words, and then sentences with words that are not chosen yet. It leaves out sentences that may
have an e-mail address or a telephone number. Marks, numbers and some abbreviations are tagged by rule. The taggers are made from
[MuRIL](https://huggingface.co/google/muril-base-cased) of Google (Apache License 2.0), a language model
for the languages of India, and are trained on the train splits of UD Marathi-CMUPAN and UD
Marathi-UFAL. No sentence of the gold file of Marathi is in the text or was seen by the taggers.

### License of the Marathi files

- `marathi_wikipedia.tsv` and `marathi_wikipedia_articles.txt` are derived from the Marathi Wikipedia and are
  licensed under **CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>).
- `marathi_tatoeba.tsv` and `marathi_tatoeba_sources.tsv` are derived from Tatoeba and are licensed under
  **CC BY 2.0 FR** (<https://creativecommons.org/licenses/by/2.0/fr/>). The authors of the sentences are in
  the second file.

The changes: sentences are chosen, the markup is removed, characters that show nothing are removed, the text
is brought to Unicode NFC, and the words are cut and tagged.

### Making the Marathi files again

You need Python 3, and about 5 GB for the packages, the language model and the taggers. As for
Hindi, a few tags can differ on another machine, and Wikimedia keeps a dump for some months only. Tatoeba
keeps its last export only, which has other sentences each week:

```sh
python3 -m venv data/marathi/venv
data/marathi/venv/bin/pip install torch==2.16.0 --index-url https://download.pytorch.org/whl/cpu
data/marathi/venv/bin/pip install transformers==5.27.1
data/marathi/venv/bin/hf download google/muril-base-cased \
  config.json pytorch_model.bin special_tokens_map.json tokenizer_config.json vocab.txt \
  --revision afd9f36c7923d54e97903922ff1b260d091d202f --local-dir data/marathi/muril
curl -o data/marathi/dump.xml.bz2 \
  https://dumps.wikimedia.org/mrwiki/20261201/mrwiki-20261201-pages-articles-multistream.xml.bz2
curl -o data/marathi/export.tsv.bz2 \
  https://downloads.tatoeba.org/exports/per_language/mar/mar_sentences_detailed.tsv.bz2
corpus=scripts/corpus/corpus_marathi.py
python3 $corpus choose-wikipedia data/marathi/wikipedia_words.tsv data/marathi/articles.txt data/marathi/dump.xml.bz2
python3 $corpus choose-tatoeba data/marathi/tatoeba_words.tsv data/marathi/sources.tsv data/marathi/export.tsv.bz2
for seed in 1 2 3; do
  data/marathi/venv/bin/python $corpus train --seed $seed data/marathi/muril data/marathi/tagger$seed \
    data/marathi/cmupan.tsv data/marathi/ufal.tsv
done
for text in wikipedia tatoeba; do
  data/marathi/venv/bin/python $corpus tag data/marathi/${text}_words.tsv data/marathi/$text.tsv \
    data/marathi/tagger{1,2,3}
done
```

`data/marathi/cmupan.tsv` and `ufal.tsv` are what step 3 of [Build the
Models](../../docs/src/language-support/marathi.md#build-the-models) makes. Without a GPU, training the
three taggers took 25 minutes and tagging 3 minutes on a machine with 32 threads.
