# Chinese

Litsea supports Chinese word segmentation covering both Simplified and Traditional Chinese. The bundled Chinese models are trained on both scripts: on UD Chinese-GSD (Traditional characters) and UD Chinese-GSDSimp (the same sentences in Simplified characters), and evaluated on the test split of each.

## Character Types

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **F** | Function Words | High-frequency grammatical words | 的, 了, 在, 是, 和 |
| **C** | CJK Unified | U+4E00--U+9FFF | 中, 国, 人 |
| **X** | CJK Extension A | U+3400--U+4DBF | Rare characters |
| **R** | CJK Radicals | U+2E80--U+2FDF | Kangxi radicals |
| **P** | Punctuation | CJK Symbols + Full-width | 。, ，, 《, 》 |
| **B** | Bopomofo | U+3100--U+312F, U+31A0--U+31BF | Zhuyin symbols |
| **A** | ASCII/Latin | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | Digits | `[0-9０-９]` | 0, 5, ５ |
| **O** | Other | Fallback | @, #, $ |

### Chinese Function Words (虚词)

The "F" type captures high-frequency grammatical words that are critical for segmentation:

| Category | Characters |
|----------|-----------|
| Structural particles | 的, 地, 得 |
| Aspect/modal particles | 了, 着, 过, 吗, 呢, 吧, 啊, 嘛 |
| Conjunctions | 和, 与, 或, 但, 而, 且, 及 |
| Prepositions | 在, 从, 到, 把, 被, 对, 向, 给 |
| Grammatical verbs/adverbs | 是, 有, 不, 也, 都, 就, 要, 会, 能, 可 |

These characters appear overwhelmingly in grammatical roles and signal word boundaries differently from content words.

## Pre-trained Models

### chinese.model

- **Training corpus**: UD Chinese-GSD followed by UD Chinese-GSDSimp
- **Training options**: 150 epochs of Averaged Perceptron training,
  collapsed to one weight per feature, pruned to the top 60,000
  features by `|weight|` and trained again with them -- see [Training
  Procedure](../pre-trained-models.md#training-procedure) for the full recipe
- **Word F1 (held-out)**: 90.73% (GSD, Traditional) / 90.62% (GSDSimp, Simplified)
- **Boundary F1 (held-out)**: 95.64% / 95.60%
- **File size**: ~1.7 MB

### chinese_pos.model

- **Algorithm**: two-stage segmentation + POS tagging (a binary boundary
  classifier plus a word-level tagger with a candidate-tag lexicon)
- **Details**: see [Pre-trained Models](../pre-trained-models.md#chinese_posmodel)

## Example

```sh
echo "中文分词测试。" | litsea segment ./models/chinese.model
```
