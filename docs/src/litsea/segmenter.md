# Segmenter

A `Segmenter` finds the words of a text with a [`Model`](model.md), and with a
POS model their UPOS tags too.

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese.model"))?);
assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
```

## Constructor

### `Segmenter::new`

```rust
pub fn new(model: Model) -> Self
```

Makes a segmenter for the language of the model. The weights are compiled into
the tables that `segment` reads (see [Prediction
Pipeline](../algorithm/prediction-pipeline.md#the-compiled-scoring-tables)), so
make one segmenter and use it for all texts. It never changes while it
segments, and threads can share it.

## Methods

### `segment`

```rust
pub fn segment(&self, sentence: &str) -> Vec<String>
```

Segments a sentence into words. Returns an empty vector for empty input.

```rust
let tokens = segmenter.segment("これはテストです。");
// ["これ", "は", "テスト", "です", "。"]
```

Internally this is a thin wrapper over
[`segment_into`](#segment_into--segmentbuffer) with a fresh buffer per
call, materializing each range as an owned `String` — there is a single
scoring implementation.

### `segment_into` / `SegmentBuffer`

```rust
pub struct SegmentBuffer { /* internal scratch + output storage */ }

impl SegmentBuffer {
    pub fn new() -> Self
}

impl Segmenter {
    pub fn segment_into<'b>(
        &self,
        sentence: &str,
        buf: &'b mut SegmentBuffer,
    ) -> &'b [(usize, usize)]
}
```

The allocation-free variant of `segment` (issue #184). Each returned
`(start, end)` pair is a byte range into `sentence`
(`&sentence[start..end]` is the token), in order, tiling the sentence
exactly. The buffer owns every per-call allocation (context arrays, score
buffer, tag scratch, output ranges); reusing one buffer across a batch of
sentences reaches a steady state where segmentation allocates nothing.
Empty input yields an empty slice.

At the published throughputs this matters: `segment` allocates one
`String` per token (millions per second in batch workloads) plus per-call
scratch, which measured as roughly a quarter of the batch profile. The
buffer holds plain data (no borrows), so it can be reused across
sentences, models, and languages; for parallel processing use one buffer
per thread.

```rust
use litsea::segmenter::{SegmentBuffer, Segmenter};

let mut buf = SegmentBuffer::new();
for line in lines {
    for &(start, end) in segmenter.segment_into(line, &mut buf) {
        let token: &str = &line[start..end];
        // write/inspect token without allocating
    }
}
```

### Input Normalization

The bundled models were trained on text in Unicode NFC, and the Vietnamese
ones on VTB, which puts the tone mark of a syllable ending in `oa`, `oe` or
`uy` on the first vowel (`hòa`, `khỏe`, `thủy`). `segment_into` (and so
`segment`, `segment_with_pos` and every binding) scores each sentence in
that form (issue #359):

- A sentence that is not NFC is normalized to NFC before it is scored.
  Without this, a decomposed letter (`e` followed by a combining accent)
  is a different character to the model, and NFD text splits apart.
- A Vietnamese segmenter also moves the tone mark of an open syllable
  ending in `oa`, `oe` or `uy` (not `uy` after `q`) from the second vowel
  to the first (`hoà` to `hòa`, `khoẻ` to `khỏe`, `thuỷ` to `thủy`).
- A Persian segmenter also reads the Arabic letters `ي` (U+064A), `ى` (U+0649)
  and `ك` (U+0643) as the Persian `ی` and `ک`, the letters of the
  training data (issue #463).
- A Hebrew or Turkish segmenter also reads the curly double quotation marks
  (`“`, `”`, `„`, `‟`) and the Hebrew gershayim `״` (U+05F4) as `"`, and the
  curly single ones (`‘`, `’`, `‚`, `‛`) and the geresh `׳` (U+05F3) as `'`, the
  marks of the training data: `Ankara’da` is read as `Ankara'da` (issues #442
  and #476).
- A Romanian segmenter also reads `ş` and `ţ`, with a cedilla, as `ș` and `ț`, with a comma
  below, and the hyphens U+2010 and U+2011 as `-` (issue #466).

The input itself is never rewritten: the ranges index the caller's
string and the tokens are its own characters. When composition merges
several input characters into one, the token holding the result holds all
of them; a boundary the model places inside such a group moves to its end.
A sentence that is already NFC, with no tone mark to move and no letter or
mark to replace, is scored as given and segments exactly as before.

```rust
// vietnamese.model. "Việt" written with combining marks (NFD) is one word,
// as in NFC; the token keeps the input's characters.
segmenter.segment("Vie\u{0302}\u{0323}t Nam là một quốc gia .");
// ["Vie\u{0302}\u{0323}t Nam", " ", "là", " ", "một", " ", "quốc gia", " ", "."]
segmenter.segment("Học sinh khoẻ mạnh .");
// ["Học sinh", " ", "khoẻ mạnh", " ", "."]
```

Case and character width are not normalized.

Training brings the sentences of its corpus to the same form (issue #548), so
a corpus can be written in any of them: see [Corpus
Format](../training-guide/preparing-corpus.md#corpus-format).

### Emoji

An emoji can be several characters: with a skin tone (`👍🏽`), a variation
selector (`❤️`), a keycap (`1️⃣`) or a tag, as the two letters of a flag (`🇯🇵`),
or with zero-width joiners between its parts (`👩‍💻`). In every language, no
boundary is placed inside one (issue #591), since the training data has hardly
any. The same holds next to a zero-width joiner between two letters. The model
decides all other gaps, such as the one between two emoji in a row, as if there
were no such rule.

```rust
// japanese.model
segmenter.segment("旅行に行きたい👍🏽👩\u{200D}💻🇯🇵");
// ["旅行", "に", "行き", "たい", "👍🏽", "👩\u{200D}💻", "🇯🇵"]
```

An occurrence of a word of the [user dictionary](#user-dictionary) comes
first: with `👍` and the letter before it registered, the skin tone is a token
of its own.

### `char_type`

```rust
pub fn char_type(&self, c: char) -> &'static str
```

Classifies a character into its language-specific type code (delegates to `Language::char_type`).

```rust
// japanese.model
assert_eq!(segmenter.char_type('あ'), "I");  // Hiragana
assert_eq!(segmenter.char_type('漢'), "H");  // Kanji
assert_eq!(segmenter.char_type('A'), "A");   // ASCII
```

### Accessors

```rust
pub fn language(&self) -> Language
pub fn kind(&self) -> ModelKind
```

The language and the kind of the model. Only a segmenter whose kind is
`ModelKind::Pos` can tag words.

## POS Tagging

### `segment_with_pos`

```rust
pub fn segment_with_pos(&self, sentence: &str) -> Result<Vec<(String, Upos)>>
```

Finds the words of a sentence exactly as `segment` does, and gives each its
UPOS tag (see [Two-Stage Tagging](../algorithm/two-stage-tagging.md)). A word
that a user dictionary registered with a tag gets that tag instead (see
[Tags](#tags)). Any other word that is whitespace alone, be it a full-width space
or a tab, gets `Upos::X` with every model (issue #597).

**Errors** with `LitseaError::PosUnavailable` if the model is a segmentation
model. An empty sentence yields `Ok` with an empty vector for every model.

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese_pos.model"))?);
let tokens = segmenter.segment_with_pos("これはテストです。")?;
// [("これ", Upos::PRON), ("は", Upos::ADP), ("テスト", Upos::NOUN),
//  ("です", Upos::AUX), ("。", Upos::PUNCT)]
```

`segment_with_pos` is a thin wrapper over `segment_with_pos_into` below
with a fresh buffer, as `segment` is over `segment_into`.

### `segment_with_pos_into`

```rust
pub fn segment_with_pos_into<'b>(
    &self,
    sentence: &str,
    buf: &'b mut SegmentBuffer,
) -> Result<(&'b [(usize, usize)], &'b [Upos])>
```

The allocation-free variant of `segment_with_pos` (issue #318), as
`segment_into` is of `segment`. It returns the token byte ranges of
`segment_into` (in order, tiling the sentence) and one tag per range, both
borrowed from the buffer; the tags are those `segment_with_pos` gives,
user-dictionary tags included. The tagger reads the characters and
character types that the boundary classifier left in the buffer instead
of rebuilding them from owned words, and a buffer reused across a batch of
sentences reaches a steady state where tagging allocates nothing. The
`litsea segment` command uses it with one buffer per thread.

**Errors** as `segment_with_pos`: `LitseaError::PosUnavailable` if the model
is a segmentation model. An empty sentence yields `Ok` with two empty slices.

```rust
use litsea::segmenter::{SegmentBuffer, Segmenter};

let mut buf = SegmentBuffer::new();
for line in lines {
    let (ranges, tags) = segmenter.segment_with_pos_into(line, &mut buf)?;
    for (&(start, end), tag) in ranges.iter().zip(tags) {
        let token: &str = &line[start..end];
        // write/inspect token and tag without allocating
    }
}
```

## User Dictionary

A `UserDictionary` (issue #263) is an optional set of words that the
segmenter emits as single tokens where they occur in the input. It is
a constraint on the boundary decisions, not a change to the model: the
model still scores every position, and the dictionary overrides the
decisions at the edges of an occurrence (forced boundaries) and inside it
(forced non-boundaries). A word may also carry a UPOS tag that
`segment_with_pos` gives its tokens (issue #264, see [Tags](#tags)).
Output examples in this section come from `japanese.model`, and from
`japanese_pos.model` for the tags.

### `UserDictionary`

```rust
pub struct UserDictionary { /* private */ }

impl UserDictionary {
    pub fn new() -> Self
    pub fn from_words<I, S>(words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>
    pub fn add(&mut self, word: &str) -> bool
    pub fn add_with_pos(&mut self, word: &str, pos: Upos) -> bool
    pub fn contains(&self, word: &str) -> bool
    pub fn pos(&self, word: &str) -> Option<Upos>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn set_gate(&mut self, gate: Option<f64>) -> Result<()>
    pub fn gate(&self) -> Option<f64>
}
```

Words are stored in a trie keyed by Unicode scalar values, in the form the
segmenter scores its input (see [Input
Normalization](#input-normalization)): in NFC, so a word written in NFD
matches NFC text and the reverse, and for a Vietnamese segmenter with the
tone marks moved the same way, so `hoà` and `hòa` are one word, as `كتاب`
and `کتاب` are for a Persian segmenter (`with_user_dictionary` and
`set_user_dictionary` rebuild the dictionary for that, and two words that
become one count once in `len`). `contains` and
`pos` compare the same way. There is no case folding and no width
normalization. A word may contain a space; for languages whose models emit
spaces as tokens, such as Korean and English, such a word becomes one token
containing the space. Words of one character have no inside to keep
together, so `add` does not store them and returns `false`, while
`add_with_pos` stores them as tag-only entries (see [One-Character
Entries](#one-character-entries)); both return `false` for a word that is
already registered, and `len` and `contains` count the one-character entries
too. The type is re-exported as `litsea::UserDictionary`.

### Semantics

- An occurrence of a registered word is emitted as exactly one token: a
  boundary is forced before its first character and after its last one,
  and no boundary is placed inside it.
- Forced decisions enter the model's boundary-tag history (the
  `UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*` features) exactly like model decisions, so
  the positions after a word are scored with consistent features. On
  tag-free (pointwise) models such as `korean.model` and `english.model`
  the dictionary has no effect beyond the occurrence itself, except for
  Vietnamese: there a decision forced on one gap of a single space is
  copied to its other gap, so the two gaps stay one decision (see
  [Vietnamese: Deciding a Space
  Once](../language-support/vietnamese.md#deciding-a-space-once)). A
  dictionary decision also wins over the boundaries that a Vietnamese
  model puts at the spaces at the edges of a sentence and in runs of
  spaces, and over those that the segmenter puts on both sides of every
  space in Japanese, Chinese and [four other
  languages](../language-support/overview.md#spaces-in-languages-written-without-them):
  a Chinese segmenter with the word `Michael Jackson` keeps it one token. It wins,
  too, where the segmenter keeps a [capital inside a
  word](../language-support/overview.md#capitals-inside-a-word): a Japanese segmenter
  with the word `Tube` gives `You` and `Tube` for `YouTube`.
- Overlapping occurrences are resolved leftmost-longest: scanning from
  the left, the longest registered word starting at the current position
  wins and matching resumes after it.
- In languages whose words are made of whole units, such as English,
  Vietnamese and Korean, an occurrence must start and end at a unit boundary
  (issue #357; [How Languages
  Differ](../language-support/overview.md#how-languages-differ) lists these
  languages). A unit is a maximal run of letters, digits, combining marks
  (U+0300–U+036F, and the Hebrew accents U+0591–U+05AF) and the zero-width
  joiner and non-joiner (U+200D, U+200C), in Hebrew also with a quotation mark
  or an apostrophe between two of them (`צה"ל`),
  so a unit boundary is the start or the end of the
  sentence, or a position next to a space, punctuation or any other
  character. The units are syllables in Vietnamese and eojeols in Korean,
  for example, so an occurrence inside a unit is not a candidate at all: it
  takes part neither in the gate nor in leftmost-longest. With `New York`
  registered, `english.model` gives `New York` as one token in `I visited
  New York, then left.` but leaves `New Yorkshire` alone; `an ninh` does not
  split `ban ninh`, and `현대` does not split the eojeol `현대증권`. A Korean noun
  registered to split it from its particles (`현대` in `현대에서`) is therefore
  not applied either.
- In the other languages, such as Japanese and Chinese, words split runs of
  letters, and matching is context-free: a registered word is applied
  wherever its characters occur, so a two-character fragment such as `って` or
  `いま` registered as a word breaks every other word it occurs in. Register
  whole words, and consider the gate below for dictionaries that contain
  short entries.
- A word registered without a tag is tagged by `segment_with_pos` like any
  other word: through the lexicon if it knows the surface, otherwise by
  the stage-2 tagger's full argmax. A tag registered with `add_with_pos`
  overrides both (see [Tags](#tags)).
- An empty dictionary, one whose words never occur (or occur only inside
  units, in the languages with that rule), or one with only one-character
  entries leaves the output of `segment` byte-identical to segmentation
  without a dictionary.

### Gate

`set_gate(Some(ratio))` applies an occurrence only if its **flip ratio**
is at most `ratio`. The flip ratio is the sum of the model's absolute
scores at the positions whose unconstrained decision the word would
overturn, divided by the sum over every position the word constrains, so
it lies in `0.0..=1.0` and needs no per-model tuning: `0.0` applies a word
only where the model already agrees with it, `1.0` applies it everywhere,
and `None` (the default) skips the check. Values outside `0.0..=1.0` (or
NaN) are rejected with `LitseaError::InvalidInput`.

In the languages where the segmenter puts a boundary on both sides of every
space (see [Spaces in Languages Written without
Them](../language-support/overview.md#spaces-in-languages-written-without-them)),
these boundaries count as decisions of the model with its score. So with
`New York` registered and gate `0.0`, `chinese.model` still gives three tokens.
The same holds for the gaps in front of a [capital inside a
word](../language-support/overview.md#capitals-inside-a-word), which count as
decisions against a boundary.

The gate is for dictionaries that contain short or ambiguous entries:
with `中野` registered and gate `0.0`, `山中野球部` stays `山中 | 野球 | 部`
(the model's margin against `中野` there is large) while
`私の名前は中野です` still yields `中野` as one token (the model agrees).
With no gate the word is applied in both sentences.

On tag-dependent models the gate costs one extra sequential scoring pass
for sentences that contain a candidate — the unconstrained decisions it
compares against are computed without the words an earlier position may
force, a documented approximation; on pointwise models it is free.

### Tags

`add_with_pos(word, pos)` registers a word of two or more characters
exactly as `add` does — it constrains segmentation the same way — and
attaches a UPOS tag to it (issue #264); a word of one character becomes a
tag-only entry (see [One-Character Entries](#one-character-entries)).
Calling it for a word that is already registered sets the
tag, replacing any earlier one; `add` never removes a tag. `pos(word)`
returns the registered tag, or `None` for a word that is unregistered or
untagged.

In `segment_with_pos`, every token whose surface is a tagged word gets the
registered tag, ahead of both the lexicon's fixed tags and the stage-2
tagger; every other token keeps the tagger's tag. The stage-2 tagger
scores each word from its own surface and the neighboring characters,
never from the tags of other words, so a registered tag changes no other
token's tag.

- Without a gate, in the languages where matching is context-free, the tagged tokens are exactly the occurrences the dictionary forces.
- An occurrence the gate rejects, or one refused because it is inside a
  unit, is still tagged if the model emits it exactly as registered anyway —
  for example because the forced boundary of an accepted neighboring word
  completes it, or because `english_pos.model` splits `don't` into `do n't`
  by itself, so `do` registered as `VERB` gets its tag there. An occurrence
  that does not come out as a token is not tagged.
- `segment` and `segment_into` ignore tags, and `segment_with_pos` does no
  extra work for a dictionary without tags.

```rust
use std::path::Path;

use litsea::{Model, Segmenter, Upos, UserDictionary};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;

let mut dictionary = UserDictionary::new();
dictionary.add_with_pos("チャットGPT", Upos::PROPN);
let segmenter = Segmenter::new(model).with_user_dictionary(dictionary);
let tokens = segmenter.segment_with_pos("チャットGPTに聞く")?;
// [("チャットGPT", Upos::PROPN), ("に", Upos::ADP), ("聞く", Upos::VERB)]
// Registered without a tag, the word comes out as ("チャットGPT", Upos::NOUN);
// without the dictionary, as ("チャット", Upos::NOUN), ("GPT", Upos::NOUN).
```

### One-Character Entries

A word of one character has no inside to keep together, so it cannot
constrain segmentation, and `add` ignores it. `add_with_pos` registers it
as a tag-only entry (issue #276):

- It is never matched. It forces no boundary, `segment` and `segment_into`
  give the same output as without it, and the gate does not apply to it.
- In `segment_with_pos`, a token that is exactly that character gets the
  registered tag, while the character inside a longer token keeps the
  tagger's tag. Whether an entry applies therefore depends on the model
  emitting the character as a token of its own.
- Like every tag it is context-free, so it suits a word whose tag does not
  depend on the sentence: a one-character name, or a symbol that the
  training data lacks. An entry for a function word such as `で` or `に`
  retags every occurrence, whatever its role. Tags chosen this way from
  the UD test sets gained nothing on held-out sentences, and lost tagged
  tokens for Chinese and Korean (issue #276).

```rust
use std::path::Path;

use litsea::{Model, Segmenter, Upos, UserDictionary};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;

// The setup of the example above, with this dictionary instead:
let mut dictionary = UserDictionary::new();
dictionary.add_with_pos("楓", Upos::PROPN);
let segmenter = Segmenter::new(model).with_user_dictionary(dictionary);
let tokens = segmenter.segment_with_pos("楓が笑った。")?;
// [("楓", Upos::PROPN), ("が", Upos::ADP), ("笑っ", Upos::VERB),
//  ("た", Upos::AUX), ("。", Upos::PUNCT)]
// Without the entry, the name comes out as ("楓", Upos::NOUN).
```

### `with_user_dictionary` / `set_user_dictionary` / `user_dictionary`

```rust
pub fn with_user_dictionary(self, dictionary: UserDictionary) -> Self
pub fn set_user_dictionary(&mut self, dictionary: Option<UserDictionary>)
pub fn user_dictionary(&self) -> Option<&UserDictionary>
```

Attach, replace or clear the dictionary, or read it back. The compiled
scoring table is not involved, so this is cheap at any time, and without
a dictionary the segmentation hot path is a single check per sentence.

```rust
use std::path::Path;

use litsea::{Model, Segmenter, UserDictionary};

let model = Model::open(Path::new("./models/japanese.model"))?;
let segmenter = Segmenter::new(model)
    .with_user_dictionary(UserDictionary::from_words(["雪だるま", "新幹線"]));
let tokens = segmenter.segment("雪だるまを作る");
// ["雪だるま", "を", "作る"]   (without the dictionary: ["雪", "だる", "ま", "を", "作る"])
```
