# Feature Extraction

Litsea uses character n-gram features to capture the local context around each potential word boundary. This chapter catalogs all feature types: the character-level boundary templates shared by the AdaBoost and two-stage stage-1 pipelines, and the word-level templates used by two-stage's stage-2 tagger.

## Feature Categories

For each character position *i* in the input, the segmenter extracts features from a sliding window of characters, their type codes, and previous boundary decisions.

### Base Features (38 features)

| Category | IDs | Description | Window |
|----------|-----|-------------|--------|
| **UW** (Unary Word) | UW1--UW6 | Individual characters at positions i-3 to i+2 | 6 |
| **BW** (Bigram Word) | BW1--BW3 | Adjacent character pairs | 3 |
| **UC** (Unary Char-type) | UC1--UC6 | Character type codes at positions i-3 to i+2 | 6 |
| **BC** (Bigram Char-type) | BC1--BC3 | Adjacent type code pairs | 3 |
| **TC** (Trigram Char-type) | TC1--TC4 | Type code triples | 4 |
| **UP** (Unary Previous-tag) | UP1--UP3 | Previous 3 boundary decisions | 3 |
| **BP** (Bigram Previous-tag) | BP1--BP2 | Boundary decision pairs | 2 |
| **UQ** (Unary tag+type) | UQ1--UQ3 | Combined boundary decision + type code | 3 |
| **BQ** (Bigram tag+type) | BQ1--BQ4 | Combined decision + type code bigrams | 4 |
| **TQ** (Trigram tag+type) | TQ1--TQ4 | Combined decision + type code trigrams | 4 |

### Language-Specific Features

| Category | IDs | Description | Count |
|----------|-----|-------------|-------|
| **WC** (Word+Char-type) | WC1--WC4 | Character + type code mixed features | 4 |
| **TW** (Trigram Word) | TW1--TW4 | Character triples | 4 |
| **QW** (Quadrigram Word) | QW1--QW3 | Character 4-grams | 3 |
| **SY** (Syllable) | SY1--SY3 | The units around a space, or on both sides of a tsheg | 3 |
| **SY**, wide | SY4--SY7 | The second unit on each side | 4 |
| **WD** (Word) | WD1 | The whole string between two spaces or marks, and the place of the gap in it | 1 |
| **KW** (Known Word) | KW1--KW2 | Whether the parts of that string are known words | 2 |

The table of [How Languages Differ](../language-support/overview.md#how-languages-differ) shows which language uses which group.

- `WC1`: character at i-1 + type code at i
- `WC2`: type code at i-1 + character at i
- `WC3`: character at i-1 + type code at i-1
- `WC4`: character at i + type code at i

- `TW1`: characters at i-3, i-2, i-1
- `TW2`: characters at i-2, i-1, i
- `TW3`: characters at i-1, i, i+1
- `TW4`: characters at i, i+1, i+2

- `QW1`: characters at i-3, i-2, i-1, i
- `QW2`: characters at i-2, i-1, i, i+1
- `QW3`: characters at i-1, i, i+1, i+2

- `SY1`: the unit before the space next to the gap at i
- `SY2`: the unit after that space
- `SY3`: both units, separated by a space
- `SY4`: the second unit before the gap
- `SY5`: the second unit after it
- `SY6`: the two units before the gap, separated by a space
- `SY7`: the two units after it, separated by a space

- `WD1`: the parts before and after the gap of the unit that the gap at i is inside of, separated by a space

- `KW1`: the part of that unit before the gap, and whether the part after the gap and the whole unit are known words
- `KW2`: the part after the gap, and whether the part before the gap and the whole unit are known words

The `TW` windows are those of `TC1`--`TC4`, over characters instead of
type codes. The `QW` windows are the three four-character windows of the
six-character context, and each of them spans the boundary between i-1
and i. Sentinels (`B1`--`B3`, `E1`--`E3`) take part like any other
character, so `TW4:いうE1` reads the last two characters of a sentence and
its end.

The `SY` templates read whole units instead of a fixed window. A unit
is a syllable, a maximal run of letters and digits (Unicode
alphanumerics), combining marks (U+0300 to U+036F, and the Hebrew accents
U+0591 to U+05AF) and the zero-width joiner and non-joiner (U+200D, U+200C), or any other character on its own; `<s>`
and `</s>` stand for the start and the end of the sentence. Units are
lowercased. The templates fire only at the
two gaps around a space -- for a run of spaces, at the gap before the run
and the gap after it -- and give both gaps the same features: at either
gap of `Hôm nay`, `SY1:hôm`, `SY2:nay` and `SY3:hôm nay`.

In Classical Tibetan, a mark ends each syllable, the tsheg (`་`), and the
`SY` templates fire at the gap after it instead. The tsheg is not part of a unit, and neither is a space. The
letters, signs and digits of the Tibetan block count as letters. Only
Classical Tibetan uses `SY4` to `SY7`, which read one unit further on each
side: at the gap between `ཐོས་པའི་` and `དུས་གཅིག་`, `SY1:པའི`, `SY2:དུས`,
`SY4:ཐོས` and `SY5:གཅིག`.

The `WD1` template (issue #463) reads one unit of the same kind, the one that
the gap is inside of, without lowercasing it, and fires at no other gap. The four gaps
inside `کتابش` have the features `WD1:ک تابش`, `WD1:کت ابش`, `WD1:کتا بش` and
`WD1:کتاب ش`. In a language written with spaces, such a gap is a boundary only
in a string that is two words, and a model learns which are.

In Hebrew, a quotation mark `"` or an apostrophe between two characters of a unit is a
part of it too, as in `צה"ל` and `ג'ון`. In every other language it ends the unit.

The `KW1` and `KW2` templates (issue #442) look the parts of the same unit up in the
words of the training corpus, which the model has for this. Each has the letters on
one side of the gap, or `*` if they are more than three, and two states. For `KW1`, they
are those of the part after the gap and of the whole unit: how many characters, up to
three, have to go from its end until a known word is left (`0` if it is one), or `-` if
none is. `KW2` is the mirror image: the part before the gap and the whole unit, and what
has to go from the start. At the gap after the `ל` of `לעיר` (to a city), where `עיר`
is a known word and `לעיר` is not, they are `KW1:ל 0-` and `KW2:עיר 01`.

Of a word that is cut to find a known one, at least two characters have to be left. In
training, the words of the unit itself are not known unless the corpus has them
elsewhere. The words of a [user
dictionary](../litsea/segmenter.md#user-dictionary) are known too.

> **Why no WC for Korean, English and Thai?** Korean Hangul syllables are classified into only three types (E for six frequent particles, SN and SF), so WC features would add noise rather than useful signal. English measured the same outcome directly: a dev-split comparison scored 98.68% Word F1 with the 38 base templates versus 98.65% with the 38 plus WC -- see [English](../language-support/english.md#no-wc-features). For Thai the difference was within the standard error on the UD Thai-TUD dev split (82.76% without, 82.61% with) -- see [Thai](../language-support/thai.md#no-wc-features).
>
> **Which languages use TW?** The character trigrams were tried in every language of the time on the UD r2.18 dev splits, with the same epoch and pruning grids with and without them (issue #336). They raised the best Word F1 by more than one standard error for Japanese (96.56% to 96.82%), English (98.68% to 98.86%) and Thai (82.76% to 87.52%). For Chinese (90.19% to 90.05%) and Korean (99.88% to 99.87%) they did not help, so those two languages do not use them. Thai gains most: the UD Thai-TUD train split has only 148 distinct characters, so character pairs carry little word knowledge. Lao, French, Classical Tibetan, Spanish, Portuguese, Russian, German, Persian, Indonesian, Hebrew, Turkish, Romanian and Dutch, added later, use them too (see below), and so do Italian, Arabic, Afrikaans and Polish. Czech, Hindi and Marathi do not.
>
> **Why QW for Thai and Lao only?** The character 4-grams were tried in every language of the time on the same dev splits, on top of each language's other templates and with the same grids with and without them (issue #343). They raised the best Word F1 by more than one standard error for Thai (87.54% to 88.44%) and English (98.86% to 98.95%), but not for Japanese (96.82% to 96.71%), Chinese (90.25% to 90.09%) or Korean (99.88% to 99.87%). On the test split, the English model retrained with them scored 98.60% against 98.59% without, for 14% more segmentation instructions and twice the file size, so English does not use them. Their gain comes with larger models: at the feature counts of the models trained without them (10,000 for English, 20,000 for Thai), they did not help.
>
> **Why none of them for Classical Chinese?** Classical Chinese (issue #334) was tried with each group on works held out of training rather than on the dev split, which mostly holds works the train split also has. None of `WC`, `TW` and `QW` raised the Word F1 of the tag-free base templates (95.21%) by more than one standard error (-0.06, -0.01 and -0.02 points), so it uses the base templates only -- see [Classical Chinese](../language-support/classical-chinese.md#feature-templates).
>
> **Why SY for Vietnamese?** Vietnamese (issue #333) puts a space between syllables, and a word can span several of them, so the question at most spaces is whether the syllables around it form a word. A three-character window sees a syllable only in part. On the UD Vietnamese-VTB dev split, the `SY` templates raised the Word F1 by 2.74 points (standard error 0.18). On the settings finally chosen, none of `WC`, `TW` and `QW` raised the Vietnamese dev Word F1 by more than one standard error (`TW` lowered it by 0.44 points), so Vietnamese uses none of them -- see [Vietnamese](../language-support/vietnamese.md#how-the-settings-were-chosen).
>
> **Why Chinese's templates for Cantonese?** Cantonese (issue #382) was tried with each group on documents of UD Cantonese-HK held out of training, since the treebank has only a test split. On the Cantonese data alone, dropping `WC` lowered the Word F1 by 0.79 points (standard error 0.29); with the UD Chinese-GSD train split in the training data, as for the bundled models, `TW` and `QW` each lowered it by 0.32 points. So Cantonese uses Chinese's templates, the base templates and `WC` -- see [Cantonese](../language-support/cantonese.md#feature-templates).
>
> **Why Thai's templates for Lao?** Lao (issue #388) is written like Thai, and was tried with each group on a dev split of HVULao_NLP. Without any of them the Word F1 was 8.47 points below the model with `TW` alone (standard error 0.32), and `QW` on top of `TW` raised it by 0.85 points (0.16); `WC` on top of both was within one standard error (+0.09, 0.10). So Lao uses Thai's templates, the base templates, `TW` and `QW` -- see [Lao](../language-support/lao.md#feature-templates).
>
> **Why English's templates for French?** French (issue #437) is written like English, with spaces between words. It uses English's templates, the base templates and `TW`, without `WC`, `QW` or `SY` -- see [French](../language-support/french.md#how-the-settings-were-chosen) for how they were chosen. Spanish (issue #474), Portuguese (issue #465), Russian (issue #467) and German (issue #439) use the same ones -- see [Spanish](../language-support/spanish.md#how-the-settings-were-chosen), [Portuguese](../language-support/portuguese.md#how-the-settings-were-chosen), [Russian](../language-support/russian.md#how-the-settings-were-chosen) and [German](../language-support/german.md#how-the-settings-were-chosen).
>
> **Why SY and TW for Classical Tibetan?** Classical Tibetan (issue #416) writes a mark after each syllable, which takes one of the three characters a template sees before the gap. On texts held out of training, the best settings without `SY` scored 90.03% Word F1, with `SY1` to `SY3` 91.61%, and with `SY1` to `SY7` 93.01%. On top of those, leaving out `TW` lowered it by 0.35 points (standard error 0.04), and `QW` and `WC` did not raise it -- see [Classical Tibetan](../language-support/classical-tibetan.md#how-the-settings-were-chosen). The languages that do not mark the ends of syllables were not tried with `SY`.
>
> **Why WD1 for Persian?** Persian (issue #463) is written with spaces between words, but a pronoun or a form of the copula is attached to the word before it: `کتابش` (his book) is two words, and `دانش` (knowledge) is one. The three characters on each side of a gap are not enough to tell the two apart. On the UD Persian-PerDT dev split, `WD1` raised the F1 of the boundaries without a space from 87.3% to 89.6%, and the Word F1 from 99.47% to 99.58%. On top of it, `QW` and `WC` gained nothing beyond the standard error -- see [Persian](../language-support/persian.md#how-the-settings-were-chosen).
>
> **Why WD1 for Indonesian?** Indonesian (issue #444) attaches pronouns and particles to words in the same way: the `ku` of `rumahku` (my house) is a word, and that of `buku` (book) is not. On held-out sentences, `WD1` raised the F1 of the boundaries without a space from 90.5% to 92.6% on UD Indonesian-GSD and from 91.5% to 92.6% on the news of UD Indonesian-PUD. On top of it, `QW` and `WC` gained nothing beyond the standard error here either -- see [Indonesian](../language-support/indonesian.md#how-the-settings-were-chosen).
>
> **Why WD1, KW1 and KW2 for Hebrew?** Hebrew (issue #442) writes the article, many prepositions and the conjunction "and" together with the next word, so more than a third of its units are two words or more. Whether a first letter is such a word depends on whether the rest is a word: `לעיר` (to a city) is `ל` and `עיר`, and `לשון` (language) is one word. On the dev split of UD Hebrew-IAHLTwiki, `WD1` raised the Word F1 from 93.48% to 95.19%, and `KW1` and `KW2` to 96.98%. On top of them, `QW` and `WC` gained nothing beyond two standard errors -- see [Hebrew](../language-support/hebrew.md#how-the-settings-were-chosen). Arabic (issue #540) writes conjunctions, prepositions and pronouns together with a word in the same way, and uses all three: on held-out news of UD Arabic-PUD, the Word F1 of the POS model was 98.59% with `TW` alone, 98.76% with `WD1` as well and 99.08% with all of them -- see [Arabic](../language-support/arabic.md#segmentation). Of the other languages, only Turkish, Romanian, Dutch, Czech, Italian and Hindi were tried with `WD1`, `KW1` and `KW2`. Romanian (issue #466) does not use them: on the dev split of UD Romanian-RRT, neither raised the Word F1 of 99.77% by more than 0.01 points, since a hyphen shows where its words are written together -- see [Romanian](../language-support/romanian.md#segmentation). Nor does Dutch (issue #432), where only punctuation is written together with a word -- see [Dutch](../language-support/dutch.md#segmentation). Nor does Czech (see below), and nor does Hindi (issue #539), where no two words with letters are written together -- see [Hindi](../language-support/hindi.md#segmentation). Italian uses `WD1` only (see the last of these notes).
>
> **Why KW1 and KW2 for Turkish?** Turkish (issue #476) writes the forms of "to be" together with the noun or adjective before them: `güzeldi` (was beautiful) is `güzel` and `di`, and `geldi` (came) is one word. Only 5% of its units are two words or more, so this hardly shows in the Word F1, but `KW1` and `KW2` raised the share of the boundaries inside a unit that the model finds from 81% to 85% on the dev split of UD Turkish-BOUN, from 85% to 90% on held-out news of UD Turkish-PUD, and from 72% to 78% on UD Turkish-Kenet. `WD1` alone gained much less there, so Turkish does not use it, and `QW` made the model a quarter larger for nothing beyond the noise -- see [Turkish](../language-support/turkish.md#how-the-settings-were-chosen).
>
> **Why none of them for Czech?** Czech (issue #430) is written with spaces between words, and its treebanks cut every period and hyphen, and a letter from the digit next to it, so the characters at a gap nearly always tell whether it is a boundary. With the base templates, segmentation models missed 81 of 778,757 cuts in paragraphs of the Czech Wikipedia, and between 77 and 82 with `TW`, `WC`, `QW`, `WD1` or `KW1` and `KW2` as well -- see [Czech](../language-support/czech.md#segmentation).
>
> **Why WD1 for Italian?** Italian (issue #446) attaches pronouns to some forms of the verb: `farlo` (do it) is `far` and `lo`, and `parlo` (I speak) is one word. In paragraphs of the Italian Wikipedia, models with `TW` and `WD1` cut 97 words in a million that should stay whole, those with either of the two 175 and 197, and those with neither 369. `KW1` and `KW2` on top of both raised the share of the pronouns that are cut off from 94.9% to 98.3%, but cut 2,277 whole words in a million -- see [Italian](../language-support/italian.md#segmentation).
>
> **Why WD1 for Polish?** Polish (issue #464) writes the ending of a verb together with it: `wiedziałem` (I knew) is `wiedział` and `em`, and `oddziałem` (by a department) is one word. In 1.7 million words of the Polish Wikipedia, models with `TW` cut 761 words that should stay whole, and those with `WD1` as well 474. With sentences added for such words, it was 872 and 313. `KW1` and `KW2` in place of `WD1` cut more than twice as many -- see [Polish](../language-support/polish.md#how-the-settings-were-chosen).

### Total Feature Count

A language has the 38 base templates and those of the groups it uses: 46 for Japanese (38, 4 `WC` and 4 `TW`), 38 for Korean, which uses none. [Supported Languages](../language-support/overview.md#supported-languages) has the total of every language.

The Vietnamese `SY` features occur only at the gaps next to a space;
every other gap has the 38 base features. Those of Classical Tibetan occur
only at the gap after a tsheg, and the `WD1` of Persian, Indonesian, Hebrew, Italian, Arabic and Polish
and the `KW1` and `KW2` of Hebrew, Turkish and Arabic only at the gaps inside a unit.

Litsea refuses to load a model with a feature that it does not have for the language of the model, such as one from a later version with more templates (see [Compatibility](../advanced/model-file-format.md#compatibility)).

With `litsea train --tag-free` (segmentation models only), the 16 tag-dependent templates (`UP*`, `BP*`, `UQ*`, `BQ*`, `TQ*`) are dropped, leaving 30 templates for Japanese, for example, and 22 for Korean. A model trained on such features is pointwise, so `segment()` skips its sequential scoring pass (see [Prediction Pipeline](prediction-pipeline.md)). Many of the bundled segmentation models, such as `korean.model` and `english.model`, are trained this way (see [How Languages Differ](../language-support/overview.md#how-languages-differ)).

## Single Source of Truth

The whole template above is defined once as a declarative table
(`packed_model::TEMPLATES` -- prefix plus an ordered list of tag/char/type
slots, in a fixed emission order). Both feature representations derive from
it:

- the **string form** below, used for training data extraction, corpus
  processing, and model files;
- the **integer-indexed scoring tables** used by the two-pass scorers of
  `segment()` and `segment_with_pos()`, into which model files are
  compiled at load time (see
  [Prediction Pipeline](prediction-pipeline.md#the-compiled-scoring-tables)).

Adding or reordering a template therefore changes every consumer
consistently. The table order defines the string writer's emission
sequence, which model files and training data depend on.

The `SY` templates, `WD1`, `KW1` and `KW2` are the exception: a unit has no fixed slot, so
they are not in the table. Their own code finds the units, shared by the
string writer, which emits them after the table's templates, and the
compiled model. It keeps the weights of `SY` in a table keyed by the feature
string, and those of `WD1` in one keyed by the unit.

## Feature Format

Each feature is represented as a string in the format `PREFIX:VALUE`:

```text
UW4:は        ← The character at position i is "は"
UC4:I         ← The type code at position i is "I" (Hiragana)
BW2:はテ      ← The bigram at position i-1..i is "はテ"
BC2:IK        ← The type bigram is Hiragana + Katakana
UP3:B         ← The previous boundary decision was "B" (boundary)
WC1:はK       ← Character "は" combined with type "K"
TW3:はテス    ← The characters at positions i-1..i+1 are "はテス"
SY3:hôm nay   ← The units around the space are "hôm" and "nay" (Vietnamese)
SY6:ཐོས པའི   ← The two units before the tsheg's gap are "ཐོས" and "པའི" (Classical Tibetan)
WD1:کتاب ش    ← The gap is inside the unit "کتابش", before "ش" (Persian)
WD1:rumah ku  ← The gap is inside the unit "rumahku", before "ku" (Indonesian)
KW1:ל 0-      ← "ל" is before the gap; the rest is a known word, the unit is not (Hebrew)
KW2:di 0-     ← "di" is after the gap; the part before it is a known word, the unit is not (Turkish)
KW1:ب 0-      ← "ب" is before the gap; the rest is a known word, the unit is not (Arabic)
```

## Sliding Window Layout

The segmenter pads the input with sentinel characters:

```text
Index:   0    1    2    3    4    5    ...  n+2  n+3  n+4  n+5
Chars:   B3   B2   B1   c1   c2   c3  ...  cn   E1   E2   E3
Types:   O    O    O    t1   t2   t3  ...  tn   O    O    O
Tags:    U    U    U    U    ?    ?   ...  ?
```

- **B3, B2, B1** -- Begin sentinels (padding)
- **E1, E2, E3** -- End sentinels (padding)
- **O** -- "Other" type for padding positions
- **U** -- "Unknown" tag for initial positions
- **B** -- "Boundary" tag (word start)
- **O** -- "Other" tag (continuation)

A segmentation model is trained on positions 4 through len-4 (inclusive); stage 1 of a POS model is also trained on position 3, the first real character, always labelled `B`. This is a leftover of the removed joint POS model, whose `segment_with_pos` predicted there to derive the first word's POS (#100); `segment()` and `segment_with_pos()` never score position 3, because it always starts the first word. Positions run 4 (or 3) through len-4 (inclusive), where the full window of i-3 to i+2 is available.

## Training Rows

[Training](../litsea/train.md) makes a row of each position of a corpus: a label, and the features that fire there. The rows go to the learner one by one, without a file in between. For the corpus line `これ は テスト です 。`, the first two are:

```text
-1	BC1:OI	BC2:II	BC3:II	BP1:UU	BP2:UU	BQ1:UOI	BQ2:UII	BQ3:UOI	BQ4:UII	BW1:B1こ	...
1	BC1:II	BC2:II	BC3:IK	BP1:UU	BP2:UO	BQ1:UII	BQ2:UII	BQ3:OII	BQ4:OII	BW1:これ	...
```

The label is `1` for a boundary and `-1` for any other position. The features are shown in alphabetical order, not in the order of the templates.

## Word-Level Feature Templates (Two-Stage)

Everything above is the character-level template set scored at each
boundary decision. [Two-stage POS tagging](two-stage-tagging.md)'s stage-2
word tagger scores a separate, unrelated template set defined in
`word_features.rs` (`N_WORD_TEMPLATES = 23`) -- one row of features
per already-segmented *word*, not per character position. It is a
different declarative table from `packed_model::TEMPLATES` above, compiled
into its own runtime, `packed_two_stage::PackedTwoStageModel` (see
[Prediction Pipeline](prediction-pipeline.md#the-compiled-scoring-tables)).

For a word spanning `[start, end)` of a sentence (`w` = surface,
`n = end - start`):

| Prefix | Value | Representation |
|--------|-------|-----------------|
| `WS` | The word surface itself | Hashed string |
| `WL` | `min(n, 4)` | Dense (word length) |
| `FC` / `LC` | First / last character | Hashed char |
| `ft` / `lt` | First / last character's type code | Dense (type) |
| `TS` | Type codes of the first <= 8 characters | Hashed string |
| `L1`-`L3` / `R1`-`R3` | Context characters at distance 1-3 to the left/right | Hashed char |
| `cl1`-`cl3` / `cr1`-`cr3` | Context character types at distance 1-3 | Dense (type) |
| `LB` / `RB` | Context bigrams (distance 2+1 left / 1+2 right) | Hashed pair |
| `P2` / `S2` | First / last two characters (words with `n >= 2` only) | Hashed pair |

That is 23 templates in total. Context positions beyond the sentence use
begin/end sentinel characters, analogous to the character-level pipeline's
`B1`-`B3` / `E1`-`E3` padding above.

Not every model reads all of them: which subset it is trained with is
chosen with `litsea train --stage2-features` (`full` / `balanced` /
`fast`) -- see [Training
Models](../training-guide/training-models.md#word-segmentation-and-pos-tagging)
for what each variant includes.
