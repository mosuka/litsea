# Evaluating Models

Understanding model quality is essential for producing good segmentation results.

## Metrics

`litsea train` prints accuracy, precision and recall after training. These are
**in-sample** metrics: they are measured on the training data itself, so
they overestimate how the model performs on unseen text. For a realistic
picture, always evaluate on a held-out corpus that was not used for
training (see the benchmarks below).

### Accuracy

```text
Accuracy = (TP + TN) / Total Instances
```

The percentage of all character positions that were correctly classified (both boundaries and non-boundaries). This is the broadest measure of model quality.

### Precision

```text
Precision = TP / (TP + FP)
```

Of the boundaries the model **predicted**, what fraction was **correct**. High precision means few false boundaries (over-segmentation).

### Recall

```text
Recall = TP / (TP + FN)
```

Of the **actual** boundaries, what fraction did the model **find**. High recall means few missed boundaries (under-segmentation).

## Confusion Matrix

| | Predicted Boundary (+1) | Predicted Non-boundary (-1) |
|---|---|---|
| **Actual Boundary** | True Positive (TP) | False Negative (FN) |
| **Actual Non-boundary** | False Positive (FP) | True Negative (TN) |

## Pre-trained Model Benchmarks

The bundled segmentation models (`<language>.model`) are trained with a
binary-perceptron-collapse procedure, not plain AdaBoost `-t`/`-i` training
-- see [Training Procedure](../pre-trained-models.md#training-procedure) for
the exact recipe. All but `cantonese.model` and `classical_tibetan.model` are evaluated on the held-out
test split of each treebank they are trained on. **Word F1** scores exact
word matches; **Boundary F1** scores individual boundary decisions.

| Model | Word F1 | Boundary F1 | Training Corpus |
|-------|---------|-------------|-----------------|
| japanese.model | 97.18% | 98.78% | UD Japanese-GSD |
| korean.model | 99.91% | 99.96% | UD Korean-GSD |
| chinese.model (on GSD, Traditional) | 90.94% | 95.71% | UD Chinese-GSD + Chinese-GSDSimp |
| chinese.model (on GSDSimp, Simplified) | 91.05% | 95.82% | UD Chinese-GSD + Chinese-GSDSimp |
| english.model | 98.52% | 99.25% | UD English-EWT |
| thai.model | 88.63% | 95.63% | UD Thai-TUD |
| classical_chinese.model | 98.32% | 99.29% | UD Classical_Chinese-Kyoto |
| vietnamese.model | 91.05% | 96.54% | UD Vietnamese-VTB (train and dev) |
| french.model (on GSD) | 99.79% | 99.90% | UD French-GSD + French-ParisStories + French-Rhapsodie |
| spanish.model (on GSD) | 99.81% | 99.93% | UD Spanish-AnCora + Spanish-GSD |
| spanish.model (on AnCora) | 99.94% | 99.98% | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model (on Alienista) | 99.81% | 99.93% | six UD Portuguese treebanks (see below) |
| russian.model (on GSD) | 99.25% | 99.67% | UD Russian-GSD + Russian-Taiga (without the poems) |
| german.model (on PUD, Wikipedia) | 99.84% | 99.94% | UD German-GSD (without the news) |

Korean and English are trained and evaluated on text that preserves the
original spaces (space-preserving TSV corpus; space tokens are excluded
from the F1 computation). Since spaces mark most word boundaries in these
two languages, this makes the task easier than for Japanese and Chinese,
which are written without spaces between words — the scores are not directly comparable
across languages. Korean's near-deterministic 99.91% and English's lower
98.52% both come from this same space-preserving protocol; the remaining
gap is residual ambiguity English keeps even with spaces present
(contractions, hyphenated compounds, abbreviations). Thai uses the same
protocol, but its text has spaces only between phrases (11.3% of the word
boundaries in the UD Thai-TUD train split), so the spaces settle few of its
boundaries. Its Word F1 rose from 83.54% to 88.40% when the feature
templates gained character triples (issue #336, see
[Thai](../language-support/thai.md#character-trigrams)), and to 89.05%
with character 4-grams (issue #343, see
[Thai](../language-support/thai.md#character-4-grams)). Of the languages
with a held-out test split, only Lao scores lower (85.94%, on the test
split of HVULao_NLP, whose segmentation is less consistent than UD
Thai-TUD's; see [Lao](../language-support/lao.md#pre-trained-models));
Cantonese, which has no train split, scores lower on documents held out
of training.

Vietnamese uses the same protocol too, but its spaces separate syllables,
inside words as well as between them, and segmenting it is mostly deciding
which spaces are boundaries: cutting at every space scores 75.25% Word F1
on the test split. `vietnamese.model` is trained on the train **and dev**
splits of UD Vietnamese-VTB, so its test split is the only held-out data
(see [Vietnamese](../language-support/vietnamese.md#training-on-train-and-dev)).

French uses the same protocol, and is trained on the train splits of
three treebanks, UD French-GSD, French-ParisStories and
French-Rhapsodie. The table scores it on the GSD test split, the only
one with a gold file in `resources/eval/`; on the ParisStories and
Rhapsodie test splits `french.model` scores 99.62% and 99.62% Word F1
(see [French](../language-support/french.md#pre-trained-models)).

Spanish uses the same protocol too, and is trained on the train splits of
UD Spanish-AnCora and Spanish-GSD. Only the GSD test split has a gold file
in `resources/eval/`; [Spanish](../language-support/spanish.md#pre-trained-models)
gives the commands that rebuild AnCora's.

Portuguese uses the same protocol too, and is trained on the train splits of
six treebanks: UD Portuguese-Bosque (the sentences from Folha de S. Paulo
only), -Porttinari, -PetroGold, -PortJur, -DANTEStocks and -Alienista. Only
the Alienista test split has a gold file in `resources/eval/`;
[Portuguese](../language-support/portuguese.md#pre-trained-models) has the
scores on the others and the commands that rebuild their files.

Russian uses the same protocol too, and is trained on the train splits of UD
Russian-GSD and Russian-Taiga, without the poems of Taiga. Only the GSD test
split has a gold file in `resources/eval/`; on that of Taiga,
`russian.model` scores 99.22% Word F1 (see
[Russian](../language-support/russian.md#pre-trained-models)).

German uses the same protocol too, and is trained on the reviews and the web
text of the train split of UD German-GSD. Its gold file has the Wikipedia half
of UD German-PUD instead of the test split of GSD, most of which is news from
a corpus for research only. On that test split, mended as the training data are,
`german.model` scores 99.90% Word F1 (see
[German](../language-support/german.md#pre-trained-models)).

Persian uses the same protocol too, and is not in the table: the test split of UD
Persian-PerDT is not in `resources/eval/`. `persian.model` scores 99.76% Word F1
and 99.91% Boundary F1 on it, where cutting at the spaces and around the
punctuation scores 98.10% Word F1 (see
[Persian](../language-support/persian.md#pre-trained-models) for the commands).

Indonesian uses the same protocol too, and is trained on the train splits of UD
Indonesian-GSD and Indonesian-CSUI and the news of UD Indonesian-PUD. Its gold
file has the other half of PUD, from Wikipedia. On the test split of GSD, mended as
the training data are, `indonesian.model` scores 99.53% Word F1, and on that of
CSUI 99.38% (see
[Indonesian](../language-support/indonesian.md#pre-trained-models)).

Hebrew uses the same protocol too, and is trained on the train splits of UD
Hebrew-IAHLTwiki and Hebrew-IAHLTknesset. Its gold file is the test split of the first
without one article: `hebrew.model` scores 96.67% Word F1 on it, 96.47% on the
whole split and 96.85% on that of the second. Cutting at the spaces and around the
punctuation scores 55.04% on the whole split, since short words are written
together with the next one (see
[Hebrew](../language-support/hebrew.md#pre-trained-models)).

Turkish uses the same protocol too, and is trained on UD Turkish-BOUN, Turkish-Tourism,
Turkish-FrameNet and the news of UD Turkish-PUD. Its gold file has the other half of PUD,
from Wikipedia: `turkish.model` scores 99.43% Word F1 on it, and 99.27% on the
test split of BOUN. Convert Turkish gold data with `litsea corpus convert -l turkish`, as
the training data were: on the test split of BOUN as it was released, whose words are not
cut in one way, the same model scores 97.60% (see
[Turkish](../language-support/turkish.md#pre-trained-models)).

Romanian uses the same protocol too, and is trained on UD Romanian-RRT, without three of its
sources, and UD Romanian-SiMoNERo. Its gold file has the sentences of the test split of RRT
that are from sources with open terms: `romanian.model` scores 99.58% Word F1 on it,
99.67% on the whole test split, and 99.94% on that of SiMoNERo. Convert Romanian gold data
with `litsea corpus convert -l romanian`, as the training data were: on the test split of
RRT as it was released, the same model scores 99.21% (see
[Romanian](../language-support/romanian.md#pre-trained-models)).

Dutch uses the same protocol too, and is trained on UD Dutch-LassySmall and UD Dutch-Alpino,
without 60 sentences. Its gold file is the test split of LassySmall: `dutch.model` scores
99.95% Word F1 on it, and 99.92% on that of Alpino, which is not in the repository (see
[Dutch](../language-support/dutch.md#pre-trained-models)). Dutch gold data need no option of
`litsea corpus convert`.

Czech uses the same protocol too, and is trained on UD Czech-CAC and the news of UD Czech-PUD. Its
gold file has the other half of PUD, from Wikipedia: `czech.model` scores 99.83% Word F1 on it. The
test split of CAC has `#` in place of every number, so the models are scored on its 575
sentences without such a mark, 100.00% (see
[Czech](../language-support/czech.md#pre-trained-models)). Convert gold data of CAC with `litsea
corpus convert -l czech`, which puts its spaces in their places.

Italian uses the same protocol too, and is trained on UD Italian-TWITTIRO, -MarkIT and -ParlaMint and
the news of UD Italian-PUD. Its gold file has the other half of PUD, from Wikipedia: `italian.model`
scores 99.86% Word F1 on it, 99.95% on the test split of ParlaMint, 99.89% on
that of MarkIT and 99.48% on that of TWITTIRO (see
[Italian](../language-support/italian.md#pre-trained-models)). Convert Italian gold data with
`litsea corpus convert -l italian`, as the training data were.

Hindi uses the same protocol too, and is trained on the news of UD Hindi-PUD and on tagged sentences of
the Hindi Wikipedia. Its gold file has the other half of PUD, from Wikipedia: `hindi.model` scores
100.00% Word F1 on it (see [Hindi](../language-support/hindi.md#pre-trained-models)). Convert Hindi
gold data with `litsea corpus convert -l hindi`, as the training data were.

Arabic uses the same protocol too, and is trained on the news of UD Arabic-PUD and on tagged sentences of
the Arabic Wikipedia and of Tatoeba. Its gold file has the other half of PUD, from Wikipedia: `arabic.model`
scores 99.47% Word F1 on it (see [Arabic](../language-support/arabic.md#pre-trained-models)). Convert
Arabic gold data with `litsea corpus convert -l arabic`, as the training data were.

Afrikaans uses the same protocol too, and is trained on UD Afrikaans-AfriBooms and on tagged sentences of the
Afrikaans Wikipedia and of Tatoeba. Its gold file is the test split of AfriBooms without two sentences:
`afrikaans.model` scores 99.92% Word F1 on it (see
[Afrikaans](../language-support/afrikaans.md#pre-trained-models)). Convert Afrikaans gold data with `litsea corpus
convert -l afrikaans`, as the training data were.

Marathi uses the same protocol too, and is trained on UD Marathi-CMUPAN, on UD Marathi-UFAL and on tagged
sentences of the Marathi Wikipedia and of Tatoeba. Its gold file is the test split of UFAL, 47 sentences:
`marathi.model` scores 100.00% Word F1 on it (see
[Marathi](../language-support/marathi.md#pre-trained-models)). Convert Marathi gold data with `litsea corpus
convert -l marathi`, as the training data were.

Polish uses the same protocol too, and is trained on NKJP1M-SGJP, which is not a UD treebank. Its gold file has the
500 sentences of UD Polish-PUD that are from Wikipedia: `polish.model` scores 99.87% Word F1 on it (see
[Polish](../language-support/polish.md#pre-trained-models)). Convert gold data of UD Polish-PUD with `litsea corpus
convert -l polish`, which gives the numbers the tag that they have in the training data.

Classical Chinese is scored per sentence here. Its test split shares its
works with the train split, so the score is that of works the model has
seen; on works held out of training, `classical_chinese.model` scores
95.16% on average, from 81.59% to 99.07% per work (see
[Classical Chinese](../language-support/classical-chinese.md#how-the-settings-were-chosen)).

Cantonese is not in the table. UD Cantonese-HK has only a test split, and
`cantonese.model` is trained on all of it (five times, followed by the UD
Chinese-GSD train split), so its gold file in `resources/eval/`
(`cantonese_hk_test.tsv`) scores text the
model has seen: 99.90% Word F1. On documents of the treebank held out of
training, models trained the same way score 86.32% Word F1 pooled over
three documents and 85.07% on a fourth, held out of every choice, below
Thai (see
[Cantonese](../language-support/cantonese.md#how-the-settings-were-chosen)).

Classical Tibetan is not in the table either. `classical_tibetan.model` is
trained on the whole of its corpus, so its gold file in `resources/eval/`
(`classical_tibetan_tidc_test.tsv`), the last fifth of the pages of
each text, scores text the model has seen: 97.62% Word F1. Models trained the
same way without the texts they are scored on get 91.47% on these pages,
from 87.75% to 96.71% per group of texts (see
[Classical Tibetan](../language-support/classical-tibetan.md#pre-trained-models)).

### Reproducing the Benchmarks

Every figure in the table above but that of `spanish.model` on AnCora is reproducible with one command using the
bundled gold data (`resources/eval/`, converted from the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/Alienista **test**
splits — held-out for the bundled models, which are trained on the train
splits, the Vietnamese ones on the train and dev splits):

```sh
litsea evaluate models/japanese.model resources/eval/japanese_gsd_test.tsv
litsea evaluate models/korean.model resources/eval/korean_gsd_test.tsv
litsea evaluate models/chinese.model resources/eval/chinese_gsd_test.tsv
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/thai.model resources/eval/thai_tud_test.tsv
litsea evaluate models/classical_chinese.model resources/eval/classical_chinese_kyoto_test.txt
litsea evaluate models/vietnamese.model resources/eval/vietnamese_vtb_test.tsv
litsea evaluate models/french.model resources/eval/french_gsd_test.tsv
litsea evaluate models/spanish.model resources/eval/spanish_gsd_test.tsv
litsea evaluate models/portuguese.model resources/eval/portuguese_alienista_test.tsv
litsea evaluate models/russian.model resources/eval/russian_gsd_test.tsv
litsea evaluate models/german.model resources/eval/german_pud_wiki_test.tsv
```

The Classical Chinese gold also comes per paragraph
(`classical_chinese_kyoto_test_par.txt`), the shape of real text.

The other gold files have one sentence per line. For a language with a space
after the period, score lines of several sentences too, since a model can do
well on the first and leave the periods inside a line uncut (issue #501):

```sh
litsea corpus join --fraction 1 --max-sentences 5 resources/eval/english_ewt_test.tsv /tmp/english_joined.tsv
litsea evaluate models/english.model /tmp/english_joined.tsv
```

`english.model` scores 98.42% Word F1 there; [Preparing a
Corpus](preparing-corpus.md#several-sentences-per-line) has the figures of
other languages.

The gold files have tags, so the same files score the POS models, on their
tags too:

```sh
litsea evaluate models/japanese_pos.model resources/eval/japanese_gsd_test.tsv
litsea evaluate models/english_pos.model resources/eval/english_ewt_test.tsv
```

The held-out figures of the POS models are listed in [Pre-trained
Models](../pre-trained-models.md#two-stage-pos-tagging-models). See
[evaluate](../litsea-cli/evaluate.md) for the command reference.

The gold files keep the spaces of the text (`.tsv`) for a language that has
them, as the corpora of the bundled models do. That is the shape of the text
that a model will segment: trained on a corpus without the spaces, the Korean
and English POS models scored 5.9 and 20.8 points of Word F1 lower on these
files (issue #198).

## Improving Model Quality

If the quality is not good enough, consider:

1. **More epochs** -- find the best number with `litsea train --dev` (see
   [Choosing the Number of Epochs](training-models.md#choosing-the-number-of-epochs))
2. **More training data** -- a larger and more diverse corpus, closer to the
   text that the model will see
3. **A better corpus** -- consistent word boundaries, and the spaces of the
   original text for a language that has them (see [Preparing a
   Corpus](preparing-corpus.md))
4. **No pruning, or less** -- `--prune` costs quality below a size that depends
   on the language (see [Pruning](training-models.md#pruning))
5. **Not `--adaboost`** -- the bundled models gained 5 to 13 points when
   they moved from AdaBoost to the perceptron
