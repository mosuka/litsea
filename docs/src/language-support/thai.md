# Thai

Litsea supports Thai word segmentation and POS tagging (issue #332). Thai
is written without spaces between most words; spaces separate phrases and
sentences. In the UD Thai-TUD train split, 6,676 of the 59,109 word
boundaries inside a sentence (11.3%) carry a space. The character types
therefore encode where a Thai character can sit in a word, and the models
are trained on text that keeps its spaces.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **C** | Consonants | U+0E01--U+0E2E | ก, ข, น, ฮ |
| **L** | Leading vowels | U+0E40--U+0E44 | เ, แ, โ, ใ, ไ |
| **F** | Following vowels | U+0E30, U+0E32, U+0E33, U+0E45 | ะ, า, ำ, ๅ |
| **M** | Combining marks | U+0E31, U+0E34--U+0E3A, U+0E47--U+0E4E | above and below vowels, maitaikhu, tone marks, thanthakhat, nikhahit, yamakkan |
| **W** | Whitespace | Space, tab, no-break space | ` `, `\t`, U+00A0 |
| **P** | Punctuation | U+0E2F, U+0E3F, U+0E46, U+0E4F, U+0E5A, U+0E5B, ASCII punctuation, General Punctuation U+2010--U+2027, CJK/full-width | ฯ, ๆ, ฿, `.`, `"`, `@`, `“` |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | Thai digits U+0E50--U+0E59, `[0-9０-９]` | ๕, 5, ５ |
| **O** | Other | Fallback | CJK ideographs, unassigned code points of the Thai block |

### Where a Character Sits in a Word

The four Thai classes follow the position constraints of Thai spelling.
In the UD Thai-TUD train split:

| Characters | Word-initial | Word-final | Whole word |
|------------|-------------:|-----------:|-----------:|
| Leading vowels (U+0E40--U+0E44) | 16,618 | 0 | 0 |
| Following vowels (U+0E30, U+0E32, U+0E33, U+0E45) | 0 | 7,117 | 0 |
| Above and below vowels (U+0E31, U+0E34--U+0E3A) | 0 | 2,939 | 0 |
| Maitaikhu and tone marks (U+0E47--U+0E4B) | 0 | 7,700 | 0 |
| Thanthakhat, nikhahit, yamakkan (U+0E4C--U+0E4E) | 0 | 1,184 | 0 |
| Maiyamok (U+0E46) | 0 | 0 | 346 |

A leading vowel never ends a word, and no following vowel or combining
mark ever starts one, so a boundary is ruled out after an `L` and before an
`F` or `M`. Maiyamok (ๆ, the repetition mark) is always a word of its own,
tagged `PUNCT`, and is classified as `P` with the other Thai signs that are
written apart from a syllable.

The classes were chosen on the TUD dev split (Word F1, 30 epochs, with the
tag features and `WC`): no Thai classes 81.85%, two classes splitting the
Thai block at U+0E3A/U+0E40 82.16%, these four classes 82.61%, and a 12-code
variant that splits `M` three ways and gives maiyamok a class of its own
82.79%. The 12-code variant is within one standard error of the 9 codes
above (about 0.43 points on this split), so the simpler table was kept.

### Whitespace and Punctuation

As for English, whitespace gets its own class (`W`), because a space in
Thai text marks a boundary, and ASCII punctuation is `P` rather than `O`:
Thai text uses ASCII periods, commas and quotation marks as punctuation.
The General Punctuation range (dashes, curly quotes, ellipsis) is `P` for
the same reason. `char_type('@')` therefore returns `"P"` for Thai and
English, and `"O"` for Japanese, Chinese and Korean.

### No WC Features

Thai does **not** use WC (word + character-type) features, the same
choice as Korean and English. On the TUD dev split the difference was
within the standard error (82.76% without `WC` and 82.61% with it, at 30
epochs), and the model without them reads fewer features.

### Space-Preserving Training

Real Thai text has spaces at about one boundary in nine, and a model can
use them only if it saw them in training. The Thai models are therefore
trained on the **space-preserving TSV corpus**, like
[Korean](korean.md#space-preserving-training) and
[English](english.md#space-preserving-training): generate it with
`corpus_udtreebank.sh -s` (or `-p -s` for the POS corpus) and extract
features with `litsea extract --format tsv`. On the TUD dev split, with the
12-code variant, tag features and `WC` (30 epochs):

| Training corpus | Dev text with spaces | Dev words without spaces |
|-----------------|---------------------:|-------------------------:|
| Space-preserving TSV | **82.79%** | 81.56% |
| Space-separated words | 76.25% | 82.11% |

The space-separated corpus wins only on input that has no spaces at all,
which is not what Thai text looks like; on the real text it loses 6.5
points. At inference no special handling is needed: `segment()` receives
the text as-is and emits each space as its own token.

## Pre-trained Models

Both models are trained on the train split of UD Thai-TUD r2.18 (2,902
sentences, CC BY-SA 4.0) and evaluated on its test split (363 sentences)
with `litsea evaluate --format tsv`, space tokens excluded from scoring. The
test split shares source documents with the train split (160 of its 187
files also have sentences in the train split), so the
[PUD](#other-test-sets) values below are the ones for text from elsewhere.

### thai.model

- **Training corpus**: UD Thai-TUD (space-preserving TSV corpus)
- **Training options**: `--format tsv` with the tag features, 20 epochs of
  Averaged Perceptron training (dev Word F1 82.49%, 82.76%, 82.76%, 82.62%
  and 82.68% at 10, 20, 30, 50 and 100 epochs), collapsed to AdaBoost
  scalar weights, not pruned (6,206 features) -- see
  [Training Procedure](../pre-trained-models.md#training-procedure)
- **Word F1 (held-out)**: 83.54% (precision 82.40%, recall 84.71%)
- **Boundary F1 (held-out)**: 93.60%
- **File size**: ~178 KB

The model keeps the 16 tag-dependent templates. A tag-free model scored
81.90% on the dev split (30 epochs) against 82.76% with them, a loss of
twice the standard error, for 1.22 times the throughput (42.2M against
34.6M characters per second with `litsea segment` pinned to one core,
30-epoch models); as
for Japanese and Chinese, quality is the default. See
[Tag-Free (Pointwise) Models](../pre-trained-models.md#tag-free-pointwise-models).

### thai_pos.model

- **Algorithm**: two-stage segmentation + POS tagging
- **Stage-2 feature set**: `full`, 20 epochs (dev Tagged Word F1 70.76%
  with `fast`, 70.79% with `balanced` and 71.82% with `full`, all at 20
  epochs)
- **Word F1 (held-out)**: 83.65%
- **Tagged Word F1 (held-out)**: 72.82%
- **File size**: ~2.3 MB
- **Details**: see [Pre-trained Models](../pre-trained-models.md#thai_posmodel)

About 87% of the correctly segmented words also get the right tag
(72.82 / 83.65); segmentation is what holds the tagged score down. Spaces
come back as their own tokens, tagged `X`.

### Other Test Sets

The test split of UD Thai-PUD r2.18 (1,000 sentences of news and
Wikipedia text translated into Thai, CC BY-SA 3.0) is not in the
repository. Rebuild its gold files with:

```sh
git clone --depth 1 --branch r2.18 https://github.com/UniversalDependencies/UD_Thai-PUD.git
bash scripts/corpus_udtreebank.sh -s UD_Thai-PUD/th_pud-ud-test.conllu thai_pud_test.tsv
bash scripts/corpus_udtreebank.sh -p -s UD_Thai-PUD/th_pud-ud-test.conllu thai_pud_test_pos_spaced.tsv
```

| Model | Word F1 | Boundary F1 | Tagged Word F1 |
|-------|--------:|------------:|---------------:|
| thai.model | 75.94% | 90.13% | -- |
| thai_pos.model | 76.02% | -- | 57.36% |

The models split more often than the PUD gold standard does (word
precision 72.81%, recall 79.36% for `thai.model`).

### Comparison with Intl.Segmenter

`Intl.Segmenter("th", { granularity: "word" })` segments Thai with ICU's
dictionary but assigns no parts of speech. Scored with the same rules as
`litsea evaluate` (Node.js 24.19.0, ICU 78.3):

| Gold | Intl.Segmenter Word F1 | thai.model Word F1 |
|------|-----------------------:|-------------------:|
| UD Thai-TUD test | 82.34% | 83.54% |
| UD Thai-PUD test | 75.87% | 75.94% |

### Current Limit

The models stop improving at about 83% Word F1 on TUD whatever the
character types, the epochs or the `WC` setting. The feature templates read
single characters and character pairs, but no character triples, and Thai
words (about four characters on average in TUD) need more context than a
pair. A stand-in perceptron with character trigrams scored about 5 points
higher on the dev split. Adding them is an engine change, tracked in
issue #336; the Thai models will be retrained when it lands.

## Example

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment -l thai ./models/thai.model
# วัน นี้ อากาศ ดี มาก   ฉัน จะ ไป เดิน เล่น

echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment --pos -l thai ./models/thai_pos.model
# วัน/NOUN นี้/DET อากาศ/NOUN ดี/VERB มาก/ADV  /X ฉัน/PRON จะ/AUX ไป/VERB เดิน/VERB เล่น/VERB
```
