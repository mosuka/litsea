# Tagged text for training

Text that bundled models are trained on and that is not in a treebank. The commands on the page of the
language make the models from it, and `make check-models` compares them with those in `models/`, so
the files are here as they were made.

| File | Content |
|------|---------|
| `hindi_wikipedia.tsv` | 10,000 sentences and 1,000 headings of the Hindi Wikipedia, cut into words and tagged by a language model: 11,000 lines, 273,187 words |
| `hindi_wikipedia_articles.txt` | The title of the article of each line, from 4,418 articles |

`hindi_wikipedia.tsv` has the format of `litsea corpus convert`: the words of a line are separated by
tabs, a word is `word/UPOS`, and a space of the text is a word without a tag.

**These are not gold data.** Nobody has corrected the tags, and the words are cut by rules. On held-out
news of UD Hindi-PUD, the tagger gives 96.7% of the words the tag of the treebank. Do not use the
file to score a model. The gold data are in [`resources/eval`](../eval/README.md).

## Source

The text is from the dump of the Hindi Wikipedia of December 1, 2026
(`hiwiki-20261201-pages-articles-multistream.xml.bz2`, two parts of 30 and 15 MB). The article
`https://hi.wikipedia.org/wiki/<title>` has the text and, in its history, the authors.

`scripts/corpus/corpus_hindi.py` chooses the sentences, cuts them into words, trains the taggers and tags
the words. The taggers are made from [MuRIL](https://huggingface.co/google/muril-base-cased) of Google
(Apache License 2.0), a language model for the languages of India, and are trained on the 500
sentences of UD Hindi-PUD that are from the news. No sentence of the gold file of Hindi is in the text
or was seen by the taggers.

## License

Unlike the rest of this repository (MIT), the two files are derived from the Hindi Wikipedia and are
licensed under **CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>). The changes:
sentences are chosen, the markup is removed, characters that show nothing are removed, the text is
brought to Unicode NFC, some abbreviation signs (`॰`) are written as periods and some dandas (`।`) as
vertical bars, as they are often typed, and the words are cut and tagged.

## Making the files again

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
