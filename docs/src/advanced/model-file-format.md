# Model File Format

A Litsea model is one UTF-8 text file. It names its language and says what it can do, so nothing else has to be told to use it.

## Format Specification

A header is followed by sections, each after a line with its name. `\t` is a tab:

```text
litsea-model v1
language\tjapanese
kind\tpos
dominance\t0.99
tags\tADJ ADP ADV ...
[boundary]
<feature>\t<weight>
...
<bias>
[lexicon]
<word>\t<TAG>:<count>[,<TAG>:<count>...]
...
[tagger]
<feature>\t<TAG>\t<weight>
...
[end]
```

| Part | Meaning |
|------|---------|
| `litsea-model v1` | The file is a model, in version 1 of the format |
| `language` | The name of the [language](../language-support/overview.md#supported-languages) |
| `kind` | `segmentation`, or `pos` for a model that also gives the UPOS tags |
| `dominance` | A word whose most frequent tag has at least this share of its occurrences, in `(0.5, 1.0]`, gets that tag without the classifier |
| `tags` | The tags that a word can get that is not in the lexicon, separated by spaces |
| `[boundary]` | The weight of each [feature](../algorithm/feature-extraction.md), and then the bias on a line of its own |
| `[words]` | The known words, one per line, of a segmentation model whose language uses the [`KW` features](../algorithm/feature-extraction.md#language-specific-features) (Hebrew, Turkish and Arabic) |
| `[lexicon]` | The words of the training corpus, each with how often it had which tag, the most frequent tag first |
| `[tagger]` | The weights that decide the tag of a word that the lexicon leaves open |
| `[end]` | The last line of every model. A file without it was cut off |

Only a `pos` model has `dominance`, `tags`, `[lexicon]` and `[tagger]`. The parts have this order, and none can be missing.

A `segmentation` model has `[words]` if its language uses the `KW` features, and no other section after `[boundary]`:

```text
...
<bias>
[words]
<word>
...
[end]
```

A `pos` model of such a language takes the words of its `[lexicon]` instead.

- The lines of a section are sorted by their feature or word, by the bytes, and nothing is there twice
- Weights of zero are left out
- A word can have any character but a tab and a line break. A space is a word too, in the models of languages whose text has spaces

## Example

The start of `japanese_pos.model`, and the lines around its `[lexicon]` marker:

```text
litsea-model v1
language	japanese
kind	pos
dominance	0.99
tags	ADJ ADP ADV AUX CCONJ DET INTJ NOUN NUM PART PRON PROPN PUNCT SCONJ SYM VERB
[boundary]
BC1:AA	8.174654435398052
```

```text
WC4:～P	-5.665660268457828
-0.000000000003680167282027469
[lexicon]
!	PUNCT:125
%	NOUN:80
```

## Scoring

A position starts a word if this is zero or more:

```text
bias + sum(weights of the features of the position)
```

A model has no other parameters, so the text of the file is all there is to it. The segmenter does not look the features up as text: when a model is loaded, they are compiled into tables of numbers (see [Prediction Pipeline](../algorithm/prediction-pipeline.md#the-compiled-scoring-tables)).

## What Is Refused

A file that is not a complete model gives an error that names the line, instead of a model that segments badly:

- A file that was cut off, wherever that was: it has no `[end]`
- A line that is not of the form above, a weight that is not a finite number, or a tag that is not a UPOS tag
- A feature or a word that is there twice, or out of order
- **A feature that the language does not use.** The [features](../language-support/overview.md#how-languages-differ) depend on the language. A feature that this version of Litsea does not know comes from a later version, and the model would segment badly without it. So the version of the format does not change when a language gets new features
- A model of another version of the format

## File Size

Model file sizes vary considerably by model type and language:

| Model | Size | Corpus |
|-------|------|----------|
| japanese.model | ~1.2 MB | UD Japanese-GSD |
| chinese.model | ~1.7 MB | UD Chinese-GSD + Chinese-GSDSimp |
| korean.model | ~86 KB | UD Korean-GSD |
| english.model | ~196 KB | UD English-EWT |
| thai.model | ~581 KB | UD Thai-TUD |
| classical_chinese.model | ~564 KB | UD Classical_Chinese-Kyoto |
| vietnamese.model | ~731 KB | UD Vietnamese-VTB |
| cantonese.model | ~3.6 MB | UD Cantonese-HK + Chinese-GSD |
| lao.model | ~3.1 MB | HVULao_NLP |
| french.model | ~255 KB | UD French-GSD + French-ParisStories + French-Rhapsodie |
| classical_tibetan.model | ~3.7 MB | Tibetan in Digital Communication |
| spanish.model | ~212 KB | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model | ~403 KB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista |
| russian.model | ~675 KB | UD Russian-GSD + Russian-Taiga (without the poems) |
| german.model | ~201 KB | UD German-GSD (without the news) |
| persian.model | ~390 KB | UD Persian-PerDT |
| indonesian.model | ~279 KB | UD Indonesian-GSD + Indonesian-CSUI + Indonesian-PUD (the news) |
| hebrew.model | ~1.3 MB | UD Hebrew-IAHLTwiki + Hebrew-IAHLTknesset |
| turkish.model | ~682 KB | UD Turkish-BOUN + Turkish-Tourism + Turkish-FrameNet + Turkish-PUD (the news) |
| romanian.model | ~193 KB | UD Romanian-RRT (without three of its sources) + Romanian-SiMoNERo |
| dutch.model | ~164 KB | UD Dutch-LassySmall + Dutch-Alpino (without 60 sentences) |
| czech.model | ~52 KB | UD Czech-CAC + the news of UD Czech-PUD |
| italian.model | ~235 KB | UD Italian-TWITTIRO + Italian-MarkIT + Italian-ParlaMint + Italian-PUD (the news) |
| hindi.model | ~147 KB | UD Hindi-PUD (the news) + tagged sentences of the Hindi Wikipedia |
| arabic.model | ~2.0 MB | UD Arabic-PUD (the news) + tagged sentences of the Arabic Wikipedia and Tatoeba |
| afrikaans.model | ~218 KB | UD Afrikaans-AfriBooms + tagged sentences of the Afrikaans Wikipedia and Tatoeba |
| marathi.model | ~93 KB | UD Marathi-CMUPAN and UD Marathi-UFAL + tagged sentences of the Marathi Wikipedia and Tatoeba |
| polish.model | ~982 KB | NKJP1M-SGJP |
| japanese_pos.model | ~8.2 MB | UD Japanese-GSD (POS) |
| chinese_pos.model | ~12 MB | UD Chinese-GSD + Chinese-GSDSimp (POS) |
| korean_pos.model | ~4.1 MB | UD Korean-GSD (POS) |
| english_pos.model | ~3.4 MB | UD English-EWT (POS) |
| thai_pos.model | ~4.3 MB | UD Thai-TUD (POS) |
| classical_chinese_pos.model | ~5.8 MB | UD Classical_Chinese-Kyoto (POS) |
| vietnamese_pos.model | ~2.5 MB | UD Vietnamese-VTB (POS) |
| cantonese_pos.model | ~15.6 MB | UD Cantonese-HK + Chinese-GSD (POS) |
| lao_pos.model | ~5.7 MB | HVULao_NLP (POS) |
| french_pos.model | ~4.8 MB | UD French-GSD + French-ParisStories + French-Rhapsodie (POS) |
| classical_tibetan_pos.model | ~6.7 MB | Tibetan in Digital Communication (POS) |
| spanish_pos.model | ~6.1 MB | UD Spanish-AnCora + Spanish-GSD (POS) |
| portuguese_pos.model | ~5.2 MB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista (POS) |
| russian_pos.model | ~18.6 MB | UD Russian-GSD + Russian-Taiga (without the poems) (POS) |
| german_pos.model | ~4.8 MB | UD German-GSD (without the news) (POS) |
| persian_pos.model | ~4.5 MB | UD Persian-PerDT (POS) |
| indonesian_pos.model | ~2.7 MB | UD Indonesian-GSD + Indonesian-CSUI + Indonesian-PUD (the news) (POS) |
| hebrew_pos.model | ~3.8 MB | UD Hebrew-IAHLTwiki + Hebrew-IAHLTknesset (POS) |
| turkish_pos.model | ~4.5 MB | UD Turkish-BOUN + Turkish-Tourism + Turkish-FrameNet + Turkish-PUD (the news) (POS) |
| romanian_pos.model | ~5.6 MB | UD Romanian-RRT (without three of its sources) + Romanian-SiMoNERo (POS) |
| dutch_pos.model | ~4.8 MB | UD Dutch-LassySmall + Dutch-Alpino (without 60 sentences) (POS) |
| czech_pos.model | ~9.1 MB | UD Czech-CAC + the news of UD Czech-PUD (POS) |
| italian_pos.model | ~2.5 MB | UD Italian-TWITTIRO + Italian-MarkIT + Italian-ParlaMint + Italian-PUD (the news) (POS) |
| hindi_pos.model | ~6.3 MB | UD Hindi-PUD (the news) + tagged sentences of the Hindi Wikipedia (POS) |
| arabic_pos.model | ~7.5 MB | UD Arabic-PUD (the news) + tagged sentences of the Arabic Wikipedia and Tatoeba (POS) |
| afrikaans_pos.model | ~4.5 MB | UD Afrikaans-AfriBooms + tagged sentences of the Afrikaans Wikipedia and Tatoeba (POS) |
| marathi_pos.model | ~14.8 MB | UD Marathi-CMUPAN and UD Marathi-UFAL + tagged sentences of the Marathi Wikipedia and Tatoeba (POS) |
| polish_pos.model | ~17.2 MB | NKJP1M-SGJP (POS) |

The segmentation models (`<language>.model`; see [Pre-trained Models](../pre-trained-models.md)) are ~86 KB-3.7 MB, small enough to embed directly in applications or serve over HTTP, and small compared to the multi-megabyte POS models (`*_pos.model`), which also have the lexicon and the weights of every tag.

## Compatibility

**Use the models that were released with your version of Litsea.** A model of a later version loads as long as the format is the same and Litsea knows its features.

Litsea 0.20 and earlier wrote other formats (`litsea-segmentation`, `litsea-two-stage`, or no first line at all), which did not name the language. These models are refused:

```text
invalid data: the model is one of litsea 0.20 or earlier, which does not name its language; use the model that was released with this version of litsea, or train it again with `litsea train`
```

In turn, Litsea 0.20 and earlier cannot read the models of today. A model you have trained yourself has to be [trained again](../training-guide/training-models.md) from its corpus.
