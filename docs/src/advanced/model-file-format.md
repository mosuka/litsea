# Model File Format

Litsea models are stored as simple plain-text files.

## Format Specification

```text
litsea-segmentation v<N>      <- optional, only for N >= 2
<feature_name>\t<weight>
<feature_name>\t<weight>
...
<bias>
```

- The optional **first line** `litsea-segmentation v<N>` declares the model format version the file needs; a file without it is version 1. `save_model` writes it only when a feature with a non-zero weight needs version 2 or later, and then with the highest version its features need: 2 for the `TW*` character trigram features (issue #336), 3 for the `QW*` character 4-gram features (issue #343), 4 for the `SY1` to `SY3` syllable features (issue #333), 5 for `SY4` to `SY7` (issue #416). The templates of the language decide the version of a bundled model (see [How Languages Differ](../language-support/overview.md#how-languages-differ)): `classical_tibetan.model`, for example, starts with `litsea-segmentation v5`, `vietnamese.model` with `litsea-segmentation v4`, `thai.model` with `litsea-segmentation v3` and `japanese.model` with `litsea-segmentation v2`, while `chinese.model` has no version line
- Each other line (except the last) contains a **feature name** and its **weight**, separated by a tab character
- **Zero-weight features** are omitted to keep the file compact
- The **last line** contains the bias term as a single number

## Example

```text
BC1:IK	0.3456
BC2:KI	-0.1234
UW4:は	0.5678
UC4:I	0.2345
...
-0.0891
```

## Bias Reconstruction

When loading a model, the bias is reconstructed using:

```text
bias_bucket_weight = -bias_value * 2 - sum(feature_weights)
```

The bias line must be the last line of the file, as `save_model` writes it,
so that every feature weight has been read when the bias bucket is
reconstructed; with this, the model's bias equals the bias line's value.

## Validation

The loader rejects malformed files with an explicit error instead of loading
them silently:

- an **empty file**
- a **blank line** anywhere in the file
- a file **without a bias line** (the typical symptom of a truncated
  download or interrupted copy)
- **more than one** bias line
- a **weight line after the bias line** (the bias line must be last)
- **duplicate** feature lines
- **non-finite** weights or bias values (`NaN`, `inf`, `-inf`), which would
  otherwise poison every score comparison
- a **version line** that is not the first line, that is malformed (it must
  be `litsea-segmentation v<N>` with `N >= 1` in digits), or whose version
  is newer than this litsea reads; the error names the version and asks to
  upgrade litsea
- a feature that needs a **newer format version than the file declares**,
  for example a `TW*` line in a file without the version line, or a `QW*`
  line in a file that declares `v2`; the error names the feature and its
  line. A writer that forgets the version line is caught here instead of
  producing a file that older engines would load without those features

The Averaged Perceptron model loader likewise validates its class-count
header and rejects non-finite weights.

During prediction:

```text
bias = -sum(all_model_weights) / 2.0    (cached; read once per sentence)
score = bias + sum(model[feature] for feature in input_attributes)
```

The on-disk format is string-keyed and unchanged, but the segmenter does
not score against the strings directly: at load time each feature line is
parsed into a packed integer key (a template id and the slot values) and
compiled into the hot loop's tables (see
[Prediction Pipeline](../algorithm/prediction-pipeline.md#the-compiled-scoring-tables)).
Features that the segmenter's language could never generate (for example
type codes of another language) are ignored by that compilation -- exactly
as they could never match an input attribute before -- while the bias is
always computed over every weight in the file.

## Two-Stage Model Format (`litsea-two-stage`)

A two-stage model bundles a stage-1 boundary classifier, a candidate-tag
lexicon, and a stage-2 word-level tagger into a single plain-text file with
a magic first line and marker-delimited sections in a fixed order:

```text
litsea-two-stage v<N>
[params]
dominance\t0.99
[stage1]
<AdaBoost model format: optional "litsea-segmentation v<N>" line,
 "feature\tweight" lines + one bias line>
[lexicon]
<surface>\t<TAG>:<count>[,<TAG>:<count>...]
[stage2]
<Averaged Perceptron model format: class count, class names, weights>
```

- The magic line's `<N>` is the format version the `[stage1]` section needs:
  `v5` when stage 1 has `SY4` to `SY7` features, as in the bundled
  `classical_tibetan_pos.model`, `v4` when it has `SY*` features but none of
  those, as in `vietnamese_pos.model`, `v3` when it has `QW*` features but no `SY*`
  features, as in `thai_pos.model`, `v2` when it has `TW*` features but
  neither, as in `japanese_pos.model`, and `v1` otherwise, as in
  `chinese_pos.model`. It equals the version line of the `[stage1]` section,
  which is written only for versions above 1.
- The `[stage1]` and `[stage2]` sections embed the existing formats
  described above verbatim and are parsed by the existing loaders.
- Each `[lexicon]` line maps a word surface to the UPOS tags observed for
  it in the training corpus with their occurrence counts, most frequent
  first (ties broken by tag name). Surfaces may contain any character
  except tab and newline and are not trimmed, so whitespace tokens stay
  representable.
- The `[params]` section is optional. Its only key, `dominance`, is the
  classifier-skip threshold in `(0.5, 1.0]`: a known surface whose most
  frequent tag covers at least this fraction of its training occurrences is
  tagged without invoking the stage-2 classifier. It defaults to `0.99`
  when the section is absent.
- Stage-2 class names must be valid UPOS tags; together with every weight
  and lexicon line containing a tab, and the stage-1 version line starting
  with `litsea-segmentation`, this guarantees no content line can collide
  with a section marker.

The format is **purely additive**: the magic line is neither a valid
AdaBoost weight/bias line nor a perceptron class count, so the existing
loaders reject two-stage files with an explicit error, and existing model
files keep loading unchanged. The loader accepts the magic line's versions
up to the newest it reads and rejects a newer one as an unsupported
version; litsea 0.16.0 and earlier read only `v1`. It also rejects a
`[stage1]` section that needs a newer version than the magic line
declares. It validates section order, the lexicon rules
above, and the parameter range, and reports errors with the section name
(e.g. `[stage2] section: ...`).

## Averaged Perceptron Model Format

The standalone Averaged Perceptron format (a class-count line, the class
names in sorted order, then `feature\tclass\tweight` lines; see [Averaged
Perceptron](../algorithm/averaged-perceptron.md#model-file-format)) is what
a two-stage model embeds in its `[stage2]` section, and what the library's
`PerceptronTrainer` writes. A standalone file in this format cannot be used as a
POS model: it is also the format of the removed joint POS model, so the
two-stage loader and the language bindings reject it with an error that
asks you to retrain with `litsea train --pos`. The bindings detect the
model kind from the first line: the `litsea-two-stage` magic line means a
two-stage model, a bare integer means a standalone Averaged Perceptron
file, and anything else (including the `litsea-segmentation` version line)
is read as the AdaBoost format.

## File Size

Model file sizes vary considerably by model type and language:

| Model | Size | Features |
|-------|------|----------|
| japanese.model | ~2.5 MB | UD Japanese-GSD |
| chinese.model | ~2.3 MB | UD Chinese-GSD + Chinese-GSDSimp |
| korean.model | ~85 KB | UD Korean-GSD |
| english.model | ~265 KB | UD English-EWT |
| thai.model | ~1.2 MB | UD Thai-TUD |
| classical_chinese.model | ~1.2 MB | UD Classical_Chinese-Kyoto |
| vietnamese.model | ~729 KB | UD Vietnamese-VTB |
| cantonese.model | ~3.7 MB | UD Cantonese-HK + Chinese-GSD |
| lao.model | ~3.1 MB | HVULao_NLP |
| french.model | ~263 KB | UD French-GSD + French-ParisStories + French-Rhapsodie |
| classical_tibetan.model | ~3.7 MB | Tibetan in Digital Communication |
| spanish.model | ~206 KB | UD Spanish-AnCora + Spanish-GSD |
| portuguese.model | ~402 KB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista |
| japanese_pos.model | ~8.2 MB | UD Japanese-GSD (two-stage) |
| chinese_pos.model | ~12 MB | UD Chinese-GSD + Chinese-GSDSimp (two-stage) |
| korean_pos.model | ~4.1 MB | UD Korean-GSD (two-stage) |
| english_pos.model | ~3.4 MB | UD English-EWT (two-stage) |
| thai_pos.model | ~4.3 MB | UD Thai-TUD (two-stage) |
| classical_chinese_pos.model | ~5.8 MB | UD Classical_Chinese-Kyoto (two-stage) |
| vietnamese_pos.model | ~2.5 MB | UD Vietnamese-VTB (two-stage) |
| cantonese_pos.model | ~15.6 MB | UD Cantonese-HK + Chinese-GSD (two-stage) |
| lao_pos.model | ~5.7 MB | HVULao_NLP (two-stage) |
| french_pos.model | ~4.8 MB | UD French-GSD + French-ParisStories + French-Rhapsodie (two-stage) |
| classical_tibetan_pos.model | ~6.7 MB | Tibetan in Digital Communication (two-stage) |
| spanish_pos.model | ~6.1 MB | UD Spanish-AnCora + Spanish-GSD (two-stage) |
| portuguese_pos.model | ~5.2 MB | UD Portuguese-Bosque (Folha) + -Porttinari + -PetroGold + -PortJur + -DANTEStocks + -Alienista (two-stage) |

The segmentation models (`<language>.model`; see [Pre-trained Models](../pre-trained-models.md)) are ~85 KB-3.7 MB, small enough to embed directly in applications or serve over HTTP, and small compared to the multi-megabyte two-stage (`*_pos.model`) models, which are larger because they carry per-class and per-stage weights.

## Compatibility

- Model files are **UTF-8** text: feature names are stored as-is (any character except tab and newline), and a file that is not valid UTF-8 fails to load
- The format is **deterministic** for the usual training workflow: `save_model` writes features in the learner's feature order, which is sorted (via `BTreeMap`) for learners initialized from a features file or loaded from disk. A learner populated only via `add_instance()` writes features in insertion order instead
- Models are **forward-compatible** -- new features in the input that are not in the model are simply ignored during prediction
- A model with `TW*` features (format version 2, issue #336), `QW*` features (format version 3, issue #343) or `SY*` features (format version 4, issue #333) needs a litsea newer than 0.16.0. litsea 0.16.0 and earlier refuse it rather than load it without those features: a segmentation model fails with `Invalid bias at line 1` (the version line is not a number), a two-stage model with `unsupported two-stage model version: 'litsea-two-stage v2'` (or `v3`, `v4`). Models with none of them, such as the bundled `chinese.model` and `korean.model`, remain version 1 and load in both
- A model with `SY4` to `SY7` features (format version 5, issue #416), such as the bundled `classical_tibetan.model`, needs a litsea newer than 0.20.0. Versions 0.17.0 to 0.20.0 refuse it with an error that names the version, and earlier ones as above
