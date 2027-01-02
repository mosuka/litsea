# Prediction Pipeline

This chapter provides a step-by-step walkthrough of how `Segmenter::segment()` processes input text.

## Example: Segmenting "これはテストです。"

### Step 1: Initialize Arrays with Padding

```text
chars: ["B3", "B2", "B1"]
types: ["O",  "O",  "O" ]
tags:  ["U",  "U",  "U", "U"]
```

The tags array gets one extra "U" because `tags[3]` represents the first real character's tag (set to "Unknown" since there is no prior boundary decision).

### Step 2: Scan Input Characters

For each character in the input, determine its type using language-specific patterns and append to the arrays:

```text
chars: ["B3","B2","B1", "こ","れ","は","テ","ス","ト","で","す","。"]
types: ["O", "O", "O",  "I", "I", "I", "K", "K", "K", "I", "I", "P"]
```

### Step 3: Append End Sentinels

```text
chars: [..., "。", "E1", "E2", "E3"]
types: [..., "P",  "O",  "O",  "O" ]
```

### Step 4: Iterate and Predict

For each position `i` from 4 through `len(chars) - 4` (inclusive):

```text
i=4 (れ): Extract features → predict → label=-1 (O) → word="これ"
i=5 (は): Extract features → predict → label=+1 (B) → push "これ", word="は"
i=6 (テ): Extract features → predict → label=+1 (B) → push "は", word="テ"
i=7 (ス): Extract features → predict → label=-1 (O) → word="テス"
i=8 (ト): Extract features → predict → label=-1 (O) → word="テスト"
i=9 (で): Extract features → predict → label=+1 (B) → push "テスト", word="で"
i=10(す): Extract features → predict → label=-1 (O) → word="です"
i=11(。): Extract features → predict → label=+1 (B) → push "です", word="。"
```

### Step 5: Push Final Word

Push the remaining word "。" to the result.

### Result

```text
["これ", "は", "テスト", "です", "。"]
```

## How Prediction Works: Two Passes

`segment()` never builds feature strings. When a model is loaded, the
segmenter compiles the learner's string-keyed weights into integer-indexed
tables once (see below), and each sentence is then scored in **two
passes**, exploiting the fact that only 16 of the 38--46 features depend
on earlier boundary decisions:

1. **Static pass** -- every tag-free feature is accumulated into a
   per-position score buffer in one sweep over the sentence:
   - Each character position makes **one merged `UW` probe** (char code ->
     `[UW1..UW6]` weights) and **one direct `UC` vector load** (type id ->
     `[UC1..UC6]`), scatter-adding the six values to the six neighboring
     decision positions they feed.
   - Each adjacent pair makes one merged `BW` probe and one direct `BC`
     vector load (three values each), and each triple one direct `TC`
     vector load (four values).
   - In languages with the `WC` templates, such as Japanese, each character
     makes one merged `WC` row probe (the row is direct-indexed by type id
     and scatter-added to the two decision positions the character feeds);
     the block is skipped entirely for models without `WC` features.
   - In languages with the `TW` templates, such as Japanese, each character
     triple makes one merged `TW` probe (three char codes -> `[TW1..TW4]`
     weights), scatter-adding the four values to the four decision positions
     it feeds; the block is skipped entirely for models without `TW`
     features.
   - In languages with the `QW` templates, such as Thai, each four-character
     window makes one merged `QW` probe (four char codes -> `[QW1..QW3]`
     weights), scatter-adding the three values to the three decision
     positions it feeds. The loop is a separate function the static pass
     calls only for a model with `QW` features: written inline, it made
     every other model segment with about 1% more instructions, though it
     never ran for them.
   - For Vietnamese, the `SY` weights go to the two gaps around each run
     of spaces: the gap before its first space and the gap after its
     last. One pass finds the sentence's units (a maximal run of letters,
     digits, combining marks and zero-width joiners and non-joiners, or
     any other character on its own) and
     writes them lowercased into a reusable buffer; each run of spaces
     then renders its three feature strings once and probes a
     string-keyed table, adding each weight to both gaps. Like the `QW`
     loop, it is a separate function, called only for a model with `SY`
     features.
   - For Classical Tibetan, the same function goes from tsheg to tsheg
     instead: at the gap after each one, it takes the units on both sides
     and probes for the three strings, and for a model with `SY4` to `SY7`
     features for those four too, so a gap costs seven string probes.
   - For Persian, Indonesian, Hebrew, Italian, Arabic and Polish, each unit of the sentence, with the
     letters as they are scored, is looked up once in a table that has the `WD1` weights of all
     of its gaps, and each weight is added to its gap. This is a separate
     function too, called only for a model with `WD1` features.
   - For Hebrew, Turkish and Arabic, the known words of each unit are then found in a trie, from every
     character of it on and with those of the user dictionary, and kept as the bits
     of one number for each start. The states of the `KW1` and `KW2` of a gap come
     from those bits, and their weights from a table keyed by the letters next to
     the gap. Again a separate function, called only for a model with `KW1` or
     `KW2` features.
2. **Sequential pass** -- at each position *i*, the score starts from the
   bias plus the precomputed static score, adds the weights of the 16
   tag-dependent templates (`UP*`, `BP*`, `UQ*`, `BQ*`, `TQ*`), and
   decides: if `score >= 0`, the character starts a new word; otherwise it
   continues the current one. The decision is pushed to the tags array and
   feeds the next positions' lookups.

   The 16 templates read only the three previous tags `p1..p3` and the
   types `c1..c4` of positions `i-3..i`, so when a model is loaded their
   tables are folded into four (issue #318): one per `(p1, p2, p3)` for
   `UP*`/`BP*`, one per `(p1, c1)` for `UQ1`, and one per `(p2, c1..c4)`
   and per `(p3, c1..c4)` for the templates that read `p2` or `p3` -- four
   direct-indexed array loads per position, no hashing. The terms of
   `p3`, the tag decided at the previous position, are added last.

   ```text
   score = bias + static[i] + fold_p1[p1, c1] + fold_p2[p2, c1..c4]
         + fold_tags[p1, p2, p3] + fold_p3[p3, c1..c4]
   ```

   Each folded entry is the sum of the template weights it covers, so the
   f64 additions happen in a different order than adding the 16 weights
   one by one; the differential tests pin the segmentation to the
   string-keyed reference.

   **Pointwise fast path** (issue #183): if the model has no tag-dependent
   features at all (e.g. it was trained with `litsea train --tag-free`,
   like the bundled `korean.model`/`english.model`), the compiled model records this at
   load time and the sequential pass is skipped entirely -- the decision
   reduces to `bias + static[i] >= 0` with no tag bookkeeping, and the
   folded tables are not built. Output is identical either way (the
   skipped loads would each add `0.0`); only the serial dependency between
   positions disappears.

For Vietnamese and Lao, where a word can contain spaces, one more step runs
between the two passes (issues #333 and #388; see [Vietnamese: Deciding a Space
Once](../language-support/vietnamese.md#deciding-a-space-once)). On a
pointwise model, it rewrites the static scores so that the two gaps of a
single space between two other characters share one decision: both get
`static[a] + static[a + 1] + bias`, so both margins become the sum of the
two margins. Every gap of a space at the edge of the sentence, or of a
run of two or more spaces, has its margin raised to at least zero: a
boundary. A tag-dependent model, such as stage 1 of
`vietnamese_pos.model` or `lao_pos.model`, decides the two gaps of a single space one by one
in the sequential pass, and the boundaries at the edges and in runs are
forced decisions there, set after the user dictionary's. The other
languages skip the step after one check per sentence.

The bias is a cached field (the bias of the model file, or `-sum(model) /
2.0` during training) and is read once per sentence. The packed context
carries parallel `u32` char-code and `u8` type-id arrays plus per-character
byte offsets (the boundary pipeline emits tokens as byte ranges of the
input, #184; `segment()` materializes them as `String`s, `segment_into()`
returns them directly from a reusable buffer); the sentinel entries
(`B3`...`E3`) map to code points just above the Unicode scalar range.

### The Compiled Scoring Tables

The feature template is defined once as a declarative table
(`packed_model::TEMPLATES`), from which three consumers derive: the string
writer used by training and extraction, the load-time parser that
converts each model feature string into an integer key, and the two-pass
scorer's tables. `Segmenter::new` compiles them once from the weights of
the model.

The compiled model splits by key-space size and tag dependence:

- **Merged-vector hash tables** for char n-grams: `UW1..6` collapse into
  one `char -> [f64; 6]` table and `BW1..3` into one
  `(char, char) -> [f64; 3]` table, so a whole family costs one probe.
  `WC1..4` likewise collapse into one `char -> [slot][type_id]` row table
  (one probe per character, type dimension direct-indexed), and `TW1..4`
  into one `(char, char, char) -> [f64; 4]` table, keyed by the three code
  points packed into 21 bits each (the code points and the six sentinels
  stay below 2^21). `QW1..3` collapse into one
  `(char, char, char, char) -> [f64; 3]` table, keyed by the four code
  points packed the same way into 84 bits.
- **A string-keyed hash table** for the `SY1..7` syllable templates, whose
  units have no fixed length: the feature strings themselves, as the
  model file writes them, map to their weights.
- **Dense arrays** for tag/type-only templates: during compilation each of
  the 29 gets a direct-indexed table sized by the exact mixed-radix
  product (3 per tag slot, 7--10 per type slot). The 13 tag-free ones
  (`UC`/`BC`/`TC`) become merged scatter vectors for the static pass, and
  the 16 tag-dependent ones are folded into the four sequential-pass
  tables above (about 190 KB for Japanese, 470 KB for Korean's ten
  types); the per-template tables are dropped once these are built.

A model file with a feature that its language could never generate (for
example a Korean type code in a Japanese model) is refused when it is
loaded, so every weight of a model is in one of the tables.

This table and its three consumers cover the character-level (stage-1)
feature set only. [Two-stage POS
tagging](two-stage-tagging.md)'s stage-2 word tagger is compiled from a
separate, parallel declarative table (`litsea::word_features`, 23
word-level templates) into its own runtime,
`packed_two_stage::PackedTwoStageModel` -- see [Feature
Extraction](feature-extraction.md#word-level-feature-templates-two-stage)
for its template catalog and the section below for how it fits into
`segment_with_pos`.

### Output Equivalence

Scoring accumulates in two-pass order, which differs from the historical
string-keyed accumulation order, so the `f64` sums are no longer
guaranteed bit-for-bit identical. In practice no output difference has
been observed: the exact-equality differential tests (all bundled models,
sentinel stress strings, and a real-text corpus) pass unchanged, and they
remain in the test suite as the detection net for any knife-edge score
flip a future model might expose.

## User Dictionary

With a user dictionary set (`Segmenter::with_user_dictionary` or
`set_user_dictionary`; on the CLI, `--user-words` and `--user-words-gate`),
`segment()` adds one step between the static pass and the decisions
(issue #263):

1. Occurrences of registered words of two or more characters are found in
   the sentence. In some languages, such as English and Korean, only those
   that neither start nor end inside a run of letters, digits, combining marks
   and zero-width joiners and non-joiners are kept (issue #357; see [How Languages
   Differ](../language-support/overview.md#how-languages-differ)).
   Overlapping occurrences are resolved leftmost-longest.
2. With a gate, an occurrence is applied only if its flip ratio (the sum of
   the absolute unconstrained scores at the positions it would flip,
   divided by the sum over all positions it constrains) is at most the
   gate.
3. Each applied occurrence forces a boundary (`B`) at both of its edges and
   no boundary (`O`) inside it. The other positions are decided by the
   model as above; on a tag-dependent model, a forced decision enters the
   tag history like a model decision.
4. For Vietnamese and Lao (issues #333 and #388), on a pointwise model, a decision forced on
   one gap of a single space is copied to its other gap, so the two gaps
   stay one decision. The gate's unconstrained scores are the joint ones.
   On a tag-dependent model, the boundaries at the edges and in runs of
   spaces are forced only at gaps the dictionary left free, so a
   dictionary decision wins over them.

Without a dictionary, or when no registered word occurs in the sentence,
the decisions are the model's alone. See [Segmenter: User
Dictionary](../litsea/segmenter.md#user-dictionary) for the full semantics.

## Spaces

In Japanese, Chinese, Thai, Classical Chinese, Cantonese and Classical Tibetan, a sentence
with a space has a step after that of the user dictionary (issue #594): a boundary
is forced on both sides of every whitespace character, where the dictionary left the gap
free. On a tag-dependent model, these decisions enter the tag history, as those of
the dictionary do. A space is marked in the character table of these languages like a
character that is not stable under NFC, so a sentence without one skips the step after the
check that it needs anyway. See [Spaces in Languages Written without
Them](../language-support/overview.md#spaces-in-languages-written-without-them).

## Emoji

A sentence with an emoji of several characters (`👍🏽`, `🇯🇵`, `👩‍💻`) has a step
after these two (issue #591): the positions inside the emoji
that are still free are no boundaries of the output. Their decisions by the
model still enter the tag history, so this changes no other position. Only a sentence with a
character that is not stable under NFC or that is part of such an emoji is
looked at, and most of these are left after one comparison of each character
code with the first joiner (U+200D). See [Segmenter:
Emoji](../litsea/segmenter.md#emoji).

## Capitals

A sentence with a capital right behind a small letter (`YouTube`) has a last step
(issue #599), in every language but Indonesian, Italian and Spanish: the position of
the capital is no boundary, where the steps above left it free. On a tag-dependent model, this decision enters the
tag history. The character table marks capitals and small letters, and the marks of
each character are compared with those of the next one over the whole sentence at once, so
a sentence without such a pair skips the step. See [Capitals Inside a
Word](../language-support/overview.md#capitals-inside-a-word).

## Segmentation and POS Tagging (`segment_with_pos`)

`segment_with_pos` needs a POS model (issue #147). It segments with the ordinary `segment()` boundary path
described above, then tags each resulting word through
`packed_two_stage::PackedTwoStageModel::tag_into` -- a candidate-tag
lexicon lookup, with a masked-argmax fallback for ambiguous known words
and a full-argmax fallback for unknown words. The tagger reads the
character codes, type ids, and byte offsets that the boundary path left in
the `SegmentBuffer` instead of rebuilding them per word (issue #318), and
the POS layer adds no per-character scoring at all; see [Two-Stage
Tagging](two-stage-tagging.md) for the full explanation of that pipeline
and its cost model. When the user dictionary has tagged words
(issue #264), a word whose surface is a tagged dictionary word gets the
registered tag instead of the lexicon's or the tagger's; a tagged entry of
one character (issue #276) changes no boundary and retags only the words
that are exactly that character.

## Training vs. Prediction

| Aspect | Training (`process_corpus`) | Prediction (`segment`) |
|--------|---------------------------|----------------------|
| Tags source | Pre-computed from the annotated corpus | Dynamically generated by the model |
| First tag | "U" (overrides "B" at position 3) | "U" (no prior decision) |
| First position | Boundary pipeline skips it; stage 1 of a two-stage model is trained on it, always labelled `B` (#100) | Never scored: it always starts the first word, in `segment_with_pos` too |
| Labels | Known from corpus (+1 or -1) | Predicted by AdaBoost |
| Features | Written to file via callback (string form) | Packed `u64` keys, no strings |

During training, tags are derived from the ground-truth corpus segmentation, so the model learns from correct boundary decisions. During prediction, tags are generated on-the-fly, meaning each decision depends on all previous predictions -- this is a **left-to-right greedy** approach.

## Performance Characteristics

The segmentation algorithm is **linear** in the length of the input:

- Each character position is visited once: O(n)
- Feature lookup at each position: O(1) (a fixed number of templates, scored through merged-table probes and direct array loads; no per-template keys or strings are built)
- Prediction at each position: O(f) where f is the number of active features (~38-46, or 16 fewer for a tag-free model), but with families merged -- the static pass costs ~2 hash probes (`UW`, `BW`; 3 with `TW`, 4 with `TW` and `QW`) plus a handful of direct vector loads per character, and with `SY` three string probes per run of spaces (seven per tsheg in Classical Tibetan), and the sequential pass is 4 direct loads from the folded tables, skipped entirely for a tag-free model (such as the bundled `korean.model` and `english.model`)
- Total: O(n * f) which is effectively O(n)
- Allocation profile: the packed context stores no slices of the input, only flat `u32`/`u8` arrays and per-character byte offsets in a reusable `SegmentBuffer`, the bias is cached, and no strings are built anywhere in the hot loop (the packed table itself is compiled once per model load, off the hot path)
