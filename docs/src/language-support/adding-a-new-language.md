# Adding a New Language

Litsea's multilingual framework is designed to be easily extensible. This guide explains how to add support for a new language. The code snippets show the addition of Thai (issue #332); the prose also draws on the additions of English (issue #194), Classical Chinese (issue #334) and Lao (issue #388), whose data is not a UD treebank.

## Steps Overview

1. Add the language to `language.rs`
2. Create the language's file with its settings
3. Create a character classification function
4. Define the type codes
5. Decide on WC, TW, QW and SY feature inclusion
6. Choose a corpus protocol (space-separated or space-preserving TSV)
7. Train the bundled segmentation model (binary-perceptron-collapse recipe)
8. Optionally train a two-stage POS model
9. Add held-out evaluation gold files
10. Add tests

## Step 1: Add the Language to `language.rs`

All a language needs is in a file of its own under `litsea/src/language/` (Step 2). `litsea/src/language.rs` only lists the languages. Add the `mod` line, a variant at the end of the `Language` enum, an entry at the end of `Language::ALL`, and an arm of `Language::spec()`:

```rust
mod thai;                                   // ← the file of Step 2

#[non_exhaustive]
pub enum Language {
    #[default]
    Japanese,
    Chinese,
    Korean,
    English,
    Thai,                                   // ← new language
}

impl Language {
    pub const ALL: &'static [Language] = &[
        // ...
        Language::Thai,                     // ← new language
    ];

    fn spec(self) -> &'static LanguageSpec {
        match self {
            // ...
            Language::Thai => &thai::SPEC,  // ← new language
        }
    }
}
```

- The enum is marked `#[non_exhaustive]` precisely because new languages are expected to be added, so adding a variant is not a breaking change for downstream crates.
- `Display`, `FromStr` and the message of `ParseLanguageError` are built from `ALL`, and so are the languages of the bindings and the help of the CLI. Its order must be that of the variants, which is checked at compile time. Always add at the end: the C, Go, .NET and Java bindings number the languages by their place, and a published number must not change.
- `spec()` has no wildcard arm, so a variant without settings does not compile. A language missing in `ALL` does compile; the test `check_listed()` of Step 10 catches it.

## Step 2: Create the Language's File

Create `litsea/src/language/<language>.rs` with the settings of the language, a `LanguageSpec`:

```rust
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "thai",
    code: "th",
    type_codes: TYPE_CODES,
    classify: thai_char_type_id,
    rewrite: None,
    space_type_id: Some(8),
    syllable_mark_type_id: None,
    user_words_at_unit_boundaries: false,
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: true,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    separate_spaces: true,
    capitals_inside_words: true,
};
```

| Field | What it decides |
|-------|-----------------|
| `name`, `code` | The names `FromStr` accepts. `Display` writes `name`. `code` is the ISO 639-1 code, or the ISO 639-3 code for a language without one |
| `type_codes`, `classify`, `space_type_id` | The character types (Steps 3 and 4) |
| `rewrite` | A function of `normalize.rs` that brings characters of the input to the form the models were trained on, such as the Arabic letters that some Persian text has for the Persian ones, or the `ş` of older Romanian text for `ș`. The segmenter scores the text in that form and returns the words as they were written; training reads its corpus in that form too. `None` for most languages. NFC is applied to every language anyway |
| `syllable_mark_type_id` | The type of the mark written after each syllable, such as the tsheg of Tibetan. The `SY` templates then fire at the gap after the mark instead of around a space. `None` for a language without one |
| `user_words_at_unit_boundaries` | Whether a word of the user dictionary must start and end at the edge of a run of letters. True for languages whose words are made of whole units, such as English and Korean |
| `templates` | The optional template groups (Step 5) |
| `joint_spaces` | Whether the two gaps around a space are decided together (Step 6) |
| `separate_spaces` | Whether the segmenter makes every space a token of its own, without asking the model (Step 6). Not together with `joint_spaces` |
| `capitals_inside_words` | Whether the segmenter keeps a capital right behind a small letter in the word (`YouTube`), without asking the model (Step 6). True for every language whose words do not start with such a capital |

`LanguageSpec` has no default values, so a field left out is a compile error, not a silent default. Write the reason for each choice, with the measurement, in a comment next to the field.

## Step 3: Create a Character Classification Function

Define a function that classifies a `char` into a **type id** for the new language. Ids are indices into the language's ordered table of type codes (Step 4): the shared classes occupy fixed indices ("O" = 0, "P" = 1, "A" = 2, "N" = 3) and language-specific classes follow from 4. Classification is a direct `match` on character ranges (no regex), so each class is an arm; the **first matching arm wins**:

```rust
fn thai_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E01}'..='\u{0E2E}' => 4,                           // "C"
        '\u{0E40}'..='\u{0E44}' => 5,                           // "L"
        '\u{0E30}' | '\u{0E32}' | '\u{0E33}' | '\u{0E45}' => 6, // "F"
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0E50}'..='\u{0E59}' => DIGIT_TYPE_ID,               // "N"
        // Thai signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0E2F}'
        | '\u{0E3F}'
        | '\u{0E46}'
        | '\u{0E4F}'
        | '\u{0E5A}'
        | '\u{0E5B}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}
```

The Thai classes encode where a character can sit in a word: consonants
(`C`), leading vowels (`L`, which never end a word in UD Thai-TUD),
following vowels (`F`) and combining marks (`M`, which never start one).
The example this guide showed before Thai was added, with two Thai
classes (U+0E01--U+0E3A and U+0E40--U+0E4E), had only 6 codes, one fewer
than the minimum below, and scored 0.45 points lower on the dev split (30
epochs); see [Thai](thai.md#where-a-character-sits-in-a-word)
for the comparison.

English's `english_char_type_id` is another in-tree example of the same pattern, applied to a Latin-script language: it adds "U" (uppercase), "W" (whitespace), and "Q" (apostrophe) as dedicated classes, and additionally *widens* the shared "P" class to cover ASCII punctuation (which the other languages leave as "O") -- a language's classification function is free to layer extra logic in front of `punct_latin_digit()`, not just append new classes after it.

### Design Tips for Character Types

- **Identify linguistically distinct categories** that correlate with word boundary patterns
- **Order matters** -- match arms are tried top to bottom, so put more specific classes before general ones
- **Consider high-frequency function words** as a separate type (as Chinese does with "F"), or, for a space-delimited language, whatever punctuation/case/diacritic distinctions actually correlate with boundaries (as English does with "U"/"W"/"Q")
- **Use extra logic inside an arm body** when a plain range is not enough (as Korean does with a codepoint test to split syllables with/without 받침)
- Reuse the shared `punct_latin_digit()` helper for the common "P"/"A"/"N" classes
- **Keep the code set prefix-free** -- no code may be a prefix of another (Korean's `SN`/`SF` work because `S` alone is not a code; a bare `"S"` is therefore rejected for **every** language by a unit test, not just Korean). The model loader decodes concatenated codes left to right when compiling packed feature keys, and prefix-freeness is what makes that decoding unambiguous
- **The type table needs at least 7 codes.** A shared test context (`packed_model.rs`'s `ctx_for`) asserts `codes.len() >= 7`; English's 7-code table is the current minimum. **At most 16 codes**: the stage-2 word features of a two-stage model pack each type id into 4 bits (`ts_payload` in `word_features.rs`). Below that bound, the dense feature tables (`BC`/`UC`/`TC`/`BQ`/`TQ`) scale roughly with `type_count^2` to `type_count^3`, so a larger table trades model size and load time for classification granularity
- **A language may reuse another's classification.** Classical Chinese (issue #334) uses `chinese_char_type_id` and Chinese's type codes unchanged, with its own templates and models: its file imports both from `super::chinese`, and holds only its settings and tests. Measure the alternatives as for any other choice: a classical function-word list as `F` made no difference there. Cantonese (issue #382) uses Chinese's type codes and classification with its own `F` list (`cantonese_char_type_id` checks the list, then falls back to `chinese_char_type_id`): the Cantonese list raised the held-out Word F1 by 0.89 points over Chinese's (see [Cantonese](cantonese.md#character-types))

## Step 4: Define the Type Codes

Define the ordered table of the type codes in the language's file (index = type id; shared codes first), and name it in `type_codes`. `space_type_id` is the index of `"W"`, or `None` if the language has no such class:

```rust
const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "C", "L", "F", "M", "W"];
```

`Language::char_type_id()` reads a table of the BMP for characters up to U+FFFF, built from the classification function on first use, and calls the function above it. `char_type()` is derived from `char_type_id()` and the type codes, so string codes and numeric ids cannot drift apart.

## Step 5: Decide on WC, TW, QW, SY, WD and KW Feature Inclusion

The feature templates are defined once in `packed_model.rs` (`TEMPLATES`):
38 base templates every language uses, and six optional groups, the
`WC1`--`WC4` char/type mixed templates, the `TW1`--`TW4` character
trigram templates (issue #336), the `QW1`--`QW3` character 4-gram
templates (issue #343), the `SY1`--`SY3` syllable templates
(issue #333), which read the whole units around a space, or on both sides
of a mark that ends each syllable (`syllable_mark_type_id`). `sy_wide` adds
`SY4`--`SY7` (issue #416), which read the second unit on each side. The fifth is
`WD1` (issue #463), which reads the whole string between two spaces or marks and
the place of the gap in it, and the sixth `KW1`--`KW2` (issue #442), which say whether
the parts of that string are words of the training corpus. The `SY`, `WD` and `KW`
templates have code of their own (`syllable.rs`, `whole_word.rs`, `known_words.rs`),
since a unit has no fixed length. `unit_marks` puts the quotation mark of `צה"ל` and the
apostrophe of `ג'ון` into the strings that `WD1`, `KW1` and `KW2` read. The
`templates` field of the language's settings decides which optional groups it uses.
Thai's, for example:

```rust
templates: TemplateSet {
    wc: false,
    tw: true,
    qw: true,
    sy: false,
    sy_wide: false,
    wd: false,
    kw: false,
    unit_marks: false,
},
```

Every language names every group -- adding a template group without a
field in every language's settings is a compile error, not a silent
default. This is intentional: an earlier version had a wildcard fallback,
which meant a new language got the 38-template (no
WC) configuration without anyone deciding that on purpose. Make each
decision explicitly, and back them with a measurement rather than an
assumption: train models with and without each group on a held-out dev
split, over the same epoch and pruning grids, and compare Word F1
(English's WC comparison, documented in
[English](english.md#no-wc-features), found WC measured *worse*, not just
unhelpful -- 98.68% without vs. 98.65% with; Thai's found no difference
beyond the standard error -- 82.76% without vs. 82.61% with, see
[Thai](thai.md#no-wc-features)). Issue #336 adopted `TW` only where it
raised the best dev Word F1 by more than one standard error: Thai gained
4.76 points, Japanese and English 0.26 and 0.18, and Chinese and Korean
none (see [Language Support
Overview](overview.md#which-languages-have-tw-features)).
Issue #343 adopted `QW` for Thai alone: Thai and English passed the same
rule (by 0.90 and 0.09 points), but the English model retrained with
`QW` scored 0.01 points higher on the test split for 14% more
segmentation instructions, so English was left out (see [Language Support
Overview](overview.md#why-only-thai-and-lao-have-qw-features)). Issue #333 added
`SY` for Vietnamese, which puts a space between syllables: it raised the
dev Word F1 by 2.74 points. Issue #416 added it, with `sy_wide`, for
Classical Tibetan, which writes a mark after each syllable: it raised the
Word F1 on texts held out of training by about 3 points (see [Language
Support
Overview](overview.md#why-vietnamese-and-classical-tibetan-have-sy-features)).
Issue #463 added `WD1` for Persian, which is written with spaces but attaches
pronouns to the word before them. For such a language, count the word boundaries
of the treebank that have no space and no punctuation, and score a model on those
alone too: a gain there hardly shows in the Word F1 (see
[Persian](persian.md#words-that-meet-without-a-space)). Issue #444 uses it for
Indonesian too, and adds sentences to the corpus for the attached words that
news and encyclopedia articles hardly have (`litsea-cli/src/corpus/attached.rs`;
see [Indonesian](indonesian.md#words-that-meet-without-a-space)).
Issue #442 added `KW1` and `KW2` for Hebrew, where more than a third of the strings
between two spaces are two words or more, since short words are written together with
the next one: they raised the dev Word F1 by 1.79 points on top of `WD1` (see
[Hebrew](hebrew.md#known-words)). Issue #476 uses them for Turkish without `WD1`, where
5% of these strings are two words, to find more of them (see
[Turkish](turkish.md#known-words)). Issue #446 uses `WD1` for Italian, which attaches pronouns to
some forms of the verb, and there `KW1` and `KW2` cut too many words that should stay whole. A gain or a
loss of this kind is hard to see in small treebanks: it was counted in text of the Wikipedia, with a
lexicon that says which words are a verb and a pronoun (see [Italian](italian.md#segmentation)).
As a starting heuristic: if your language's character types have enough
variety to make WC features informative, include them; if your type
system is low-entropy (like Korean's/English's dominant "SN"/"A" or
whitespace-dominated distribution), exclude them. `TW` and `QW` help most
where words are long and built from few distinct characters, as in
Thai -- but verify with numbers before committing bundled models to either
choice.

## Step 6: Choose a Corpus Protocol

Litsea supports two corpus protocols. All the bundled models are trained on the first:

- **Space-preserving TSV** (the default of `litsea corpus convert`, issue #152): tab-separated tokens where a token may itself be a literal space `" "`, so the original spacing survives into training as a first-class feature. The space is the strongest boundary signal in a language written with spaces between words (such as Korean and English). Other text has spaces at some boundaries (such as Thai) or inside words (such as Vietnamese), and text of languages written without spaces has them next to words in Latin letters.
- **Space-separated** (`--format space`): words joined with a single space, one sentence per line. It is easier to read, but the spaces of the text are lost. Two words in Latin letters then stand next to each other like one word that is cut. Trained on such a corpus, the Japanese models cut `Shakespeare` (issue #591) and the Chinese and Cantonese ones `Microsoft` (issue #594; see [Chinese](chinese.md#training-corpus)).

Make the corpus with the first one, and train on it:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
litsea corpus convert "$conllu_file" corpus.tsv
litsea train -l english --tag-free corpus.tsv my.model
```

This holds for a language that does not separate *words* with spaces as
well. Thai text has spaces
between phrases and sentences: 11.3% of the word boundaries in the UD
Thai-TUD train split carry one. A Thai model trained on the space-separated
corpus never saw a space and scored 6.5 points of Word F1 lower on the dev
text with its spaces; it won only on input with every space removed,
which is not what Thai text looks like (see
[Thai](thai.md#space-preserving-training)).

Compare the treebank's sentences with the real input in length, too. UD
Classical_Chinese-Kyoto splits its text into sentences of 5.21
characters on average, while Classical Chinese text comes in paragraphs;
models trained on the sentences alone scored 3.67 points of Tagged Word
F1 lower on the dev paragraphs than on the dev sentences. `litsea corpus convert --paragraphs` writes one paragraph per line
(see [Preparing a Corpus](../training-guide/preparing-corpus.md#one-paragraph-per-line)),
and the Classical Chinese models are trained on the sentences followed
by the paragraphs.

If the language puts a space after the mark that ends a sentence, as English
does, join some of the training sentences into one line with
`litsea corpus join` (see [Preparing a
Corpus](../training-guide/preparing-corpus.md#several-sentences-per-line)).
Without it, `english.model` cut only 303 of the 965 periods that end a
sentence inside a line of the joined test split; with it, 958. Score the
model on joined lines as well as on lines of one sentence. Then try common
titles before a name (`Prof. Lee`): if they lose their period, add the
language to the tables of `litsea corpus augment`
(`litsea-cli/src/corpus/abbreviations.rs`), and run it before joining.

If a word can contain a space, as in Vietnamese (`sinh viên`), only the
space-preserving corpus keeps it one token; the space-separated one splits
it. Look at both gaps around each space in the treebank: in UD
Vietnamese-VTB they always carry the same label, so `joint_spaces: true` in
the language's settings makes the segmenter
decide them together, and a model that decides them one by one glues
spaces to words (see [Vietnamese](vietnamese.md#deciding-a-space-once)).
The same holds for a language whose spaces fall between phrases, if a
space inside a word is kept as part of the word: deciding the two gaps
together raised the Lao dev Word F1 by 0.16 points (standard error 0.03;
see [Lao](lao.md#feature-templates)).

If the language is written without spaces between words and no word of the
corpus has a space inside, set `separate_spaces: true` instead. The
segmenter then puts a boundary on both sides of every space itself. Such a
corpus has few spaces, and a model that learns from them joins some to a
word: `classical_chinese.model` cut 5.2% of the Latin names with a space
right, and 89.4% with this setting (issue #594; see [Spaces in Languages
Written without
Them](overview.md#spaces-in-languages-written-without-them)).

Set `capitals_inside_words: true` unless the language has words that start with a capital right
behind a small letter: a pronoun attached to a word, which some texts write with a capital out of
respect (`kepada` `Nya` in Indonesian, `incontrar` `La` in Italian). The corpus may have none
of them, so look at the grammar too. Look at every such boundary in the corpus: in the data of
the other languages, nearly all are places where the text lost a space (issue #599; see
[Capitals Inside a Word](overview.md#capitals-inside-a-word)).

Check, too, that the treebank's text looks like the real input: VTB's
text is tokenized, with a space on both sides of every punctuation mark,
so the Vietnamese corpus rewrites a quarter of its sentences with the
punctuation attached (`litsea corpus augment`; see
[Vietnamese](vietnamese.md#punctuation)). UD German-GSD has spaces around the
hyphens of compounds, and sentences cut in two after the number of a day, so
the German corpus is mended first (`litsea-cli/src/corpus/mend.rs`; see
[German](german.md#the-text-of-the-treebank)), and so is the Indonesian one (see
[Indonesian](indonesian.md#the-text-of-the-treebanks)).
Check the numbers too: the Hebrew treebanks have few decimals and few numbers with a
comma before the thousands, so some of the integers of the corpus are changed into
them (`litsea-cli/src/corpus/numbers.rs`; see [Hebrew](hebrew.md#numbers)). The Turkish
one, whose percent sign stands before the number, has its own forms there (see
[Turkish](turkish.md#abbreviations-ordinals-and-numbers)). Read some sentences of the treebank
before you trust a score on its dev split: UD Czech-CAC has `#` for every number and no abbreviations,
and a model trained on it as it is had a Tagged Word F1 of 97.14% there and 93.59% on news.
`litsea-cli/src/corpus/czech.rs` writes numbers for them (see
[Czech](czech.md#numbers-that-the-treebank-lacks)). If the treebanks are small, look for what they do
not have at all: those of Italian have 63 words with a period, and models trained on them alone cut
off the period of `dott.` and other titles in 49% of their places in the Italian Wikipedia.
`litsea-cli/src/corpus/italian.rs` makes sentences for such forms from those of the treebanks (see
[Italian](italian.md#abbreviations-and-other-added-sentences)).

Check that the treebank cuts the same form in the same way everywhere, in all of its
splits and in every treebank that you use: count how often each ending that is a word is
cut off, and how often not. UD Turkish-BOUN cuts `-ken` off a verb in 86% of the places
of its train split and in 11% of those of its test split. Trained on this treebank as it
is, a segmentation model scored a Word F1 of 96.64% on the dev split as it is, and, with
both cut in one way, 99.19%. If the rule needs more than the word and its tag, such as the
features of the CoNLL-U file, it belongs into `litsea corpus convert --language`
(`litsea-cli/src/corpus/turkish.rs`; see [Turkish](turkish.md#one-way-to-cut)), and
otherwise into `litsea corpus augment`. A rule that joins or cuts numbers and compounds
belongs into `convert` as well, so that the gold data get it too: the number of an EU act,
`275/2004`, is one word in the train split of UD Romanian-RRT and three in its test split
(`litsea-cli/src/corpus/romanian.rs`; see [Romanian](romanian.md#one-way-to-cut)). If several
treebanks are used, compare their tags in the same way: most possessives and `milioni` have another
one in UD Italian-PUD than in the other treebanks of Italian (`litsea-cli/src/corpus/italian.rs`; see
[Italian](italian.md#one-way-to-cut-and-to-tag)).

If the only treebank that may be used is small, a language model can tag more text. Those of Hindi
have 500 sentences for training, and POS models trained on them alone scored a Tagged Word F1 of
89.69% on held-out news. A language model for the languages of India, trained as a tagger on the same
sentences, tagged 11,000 lines of the Wikipedia, and models trained on both scored 94.05%
(`scripts/corpus/corpus_hindi.py`; see [Hindi](hindi.md#tagged-text-of-the-wikipedia)). To measure
this, train the tagger without the held-out sentences too. Check that the license of the model
allows the use, and keep the tagged text in `resources/train/`, since another machine can tag
some words otherwise and `make check-models` compares the models byte for byte.

In Arabic, where short words are written together with the next one, the language model has to cut the words
as well. There, it chooses only among the cuts that a dictionary allows, and the Tagged Word F1 on
held-out news rose from 85.53% to 92.67% (`scripts/corpus/corpus_arabic.py`; see
[Arabic](arabic.md#tagged-text)).

In Afrikaans, whose treebank has text of the government only, the language model was trained on a second corpus
as well, whose rights allow that but leave its own text in doubt. The second corpus is neither in the repository
nor in the models, and the Tagged Word F1 on six kinds of held-out text rose from 90.4% to 95.0%
(`scripts/corpus/corpus_afrikaans.py`; see [Afrikaans](afrikaans.md#tagged-text)).

Marathi has two treebanks that tag small words in two ways. `litsea corpus convert` gives both the same tags,
which raised the Tagged Word F1 on the dev split of the larger one from 87.6% to 88.5%, and 25,000 tagged
sentences raised it to 90.9% (`scripts/corpus/corpus_marathi.py`; see [Marathi](marathi.md#tagged-text)).

Polish, whose large treebank allows no commercial use, is trained on a corpus with a tag set of its own. Rules
turn the tags into those of UD (`scripts/corpus/corpus_nkjp.py`). They were written by comparing the two on news
of a UD treebank, to find where the same use of a word gets another tag. This raised the Tagged Word F1 on that
news from 94.9% to 96.1% (see [Polish](polish.md#tags)).

Some articles of a Wikipedia have the telephone number or the e-mail address of a person. Leave such sentences
out before the text goes into the repository (`CONTACT` in `scripts/corpus/wikipedia.py`).

If people often type the language without its diacritics, score the models on the dev split
without them too. `litsea corpus augment -l romanian` adds every sentence again without
diacritics: this raised the Tagged Word F1 on such text from 86.14% to 93.90%, and cost 0.1
points on text with them (`litsea-cli/src/corpus/diacritics.rs`; see
[Romanian](romanian.md#text-without-diacritics)). For Czech it raised that on news without
diacritics from 78.60% to 94.21% (see [Czech](czech.md#text-without-diacritics)). No other
language was tried with this.

If you add sentences for abbreviations, count the ends of sentences after short words too:
the sentences show many short words whose period stays. Dutch models trained with them, and
without others for units and short names, left the period of `World Cup.` in its word in half
of the places or more (`litsea-cli/src/corpus/attached.rs`; see
[Dutch](dutch.md#abbreviations-and-the-ends-of-sentences)). The step that adds sentences with
short names for six other languages can be used for a new one (`short_names` of its `Recipe` in
`litsea-cli/src/corpus/augment.rs`; see [Preparing a
Corpus](../training-guide/preparing-corpus.md#short-names-at-the-end-of-a-sentence)). Look at the
abbreviations that are not in the table too: these sentences can cut their period.

`scripts/corpus/download_udtreebank.sh` knows only the treebanks it lists (`-l` `ja`, `ko`, `zh`, `zh-hans`, `en`, `th`, `lzh`, `vi`, `yue`, `fr`, `fr-parisstories`, `fr-rhapsodie`, `es`, `es-gsd`, `pt`, `pt-bosque`, `pt-petrogold`, `pt-portjur`, `pt-dantestocks`, `pt-alienista`, `ru`, `ru-taiga`, `de`, `de-pud`, `fa`, `id`, `id-csui`, `id-pud`, `he`, `he-knesset`, `tr`, `tr-framenet`, `tr-tourism`, `tr-pud`, `ro`, `ro-simonero`, `nl`, `nl-alpino`, `cs`, `cs-pud`, `it`, `it-markit`, `it-parlamint`, `it-pud`, `hi`, `ar`, `af`, `mr`, `mr-ufal`, `pl`) and rejects any other code. For a new language, add a `case` arm that sets the treebank's `ud_repo` and `ud_prefix` and update the script's usage and error messages, or clone the UD treebank yourself and use its CoNLL-U file directly. The script clones release r2.19 of every treebank it lists; if the new treebank has no `r2.19` tag (for example, because it joined UD in a later release), pass `-r` with a release tag it has. The script prints the path of the train split (`<ud_prefix>-train.conllu`); the test split used in Step 9 is the `<ud_prefix>-test.conllu` file next to it. For UD Cantonese-HK, German-PUD, Indonesian-PUD, Turkish-PUD, Czech-PUD, Italian-PUD, Hindi-PUD and Arabic-PUD, which have only a test split, it prints the path of the test split.

**If the source treebank has multiword tokens (contractions, clitics),
check how many of them `litsea corpus convert` keeps whole.** UD CoNLL-U
represents a contraction like English's `don't` as a *range* line (e.g.
`3-4  don't`) covering two word lines (`do`, `n't`) that carry no space
between them. `litsea corpus convert` treats a range line specially, by one rule for all languages:

- When its member word forms, concatenated, spell the range's own form
  (`do` + `n't` = `don't`), it emits the members as tokens, with no space
  between them, and applies the range's own `SpaceAfter` annotation after
  the last one.
- When they do but for acute accents of the first member (Spanish
  `situándose` = `situando` + `se`), it cuts the range's form at the same
  places and keeps the accent: `situándo`, `se`.
- When the first member is a verb (`VERB` or `AUX`), the later members, each
  with a hyphen before it, end the range's form, and the rest starts with the
  first letter of the first member (Portuguese `tornou-se` = `tornou` + `se`,
  `achá-la` = `achar` + `la`), it cuts the range's form before those hyphens:
  `achá`, `-la`.
- When none of these holds (French `du` = `de` + `le`), the text cannot be cut
  into them, so it emits the range's form as one token, tagged with the
  UPOS of its first member (`du/ADP`), followed by the range's
  `SpaceAfter`.

A tag that joins the members' tags (`ADP+DET`) is not possible, since a
model tags with the 17 UPOS tags only. Every multiword token of the
treebanks bundled before French spells its range; French-GSD has 9,521
that do not, all with an `ADP` first member (see
[French](french.md#contractions)), the two Spanish treebanks 367 that
do but for an accent (see
[Spanish](spanish.md#contractions-and-attached-pronouns)), and the
Portuguese training data 1,569 with a pronoun after a hyphen (see
[Portuguese](portuguese.md#contractions-and-pronouns)). If a new treebank has many tokens
kept whole whose first member is not the word that matters for its
tag, say so in its page. As a second, independent check,
reconstruct each sentence by concatenating its TSV tokens (space tokens
included) and diff the result against the CoNLL-U file's `# text =`
metadata line for that sentence -- this catches any spacing bug the
member-concatenation check alone would miss. When you change
`litsea corpus convert` itself, also regenerate an existing space-preserving
gold file (e.g. `resources/eval/korean_gsd_test.tsv`) and diff it
against the committed version -- it should come out byte-identical if your change
is additive.

## Step 7: Train the Bundled Segmentation Model

`litsea train` makes the model from the corpus. For a language whose text
has spaces, for example:

```sh
litsea train -l english --tag-free --epochs 100 --prune 7500 corpus.tsv models/english.model
```

[Training Procedure](../pre-trained-models.md#training-procedure) has the
options of every bundled model, and the page of each language its commands.

Do not guess the epoch count or the tag-free/WC/TW/QW/SY/WD/KW decisions -- run a
sweep on a held-out **dev** split (never the test split, which should be
touched only once at the end). `litsea train --dev` scores every epoch count
in one run; for the size, try several values of `--prune` (see
[Pruning](../training-guide/training-models.md#pruning)). Compare
tag-free vs. tagged and (per Step 5) WC vs. no-WC, TW vs. no-TW, QW vs.
no-QW and, for a language that separates syllables with spaces or a mark, SY vs.
no-SY, or, for one that attaches words to others, WD vs. no-WD and KW vs. no-KW at the best epoch
count for each. English's sweep before `TW`, for example, found
quality peaking at 20 epochs and degrading slightly beyond it, and with
`TW` (issue #336) the pick moved to 100 epochs pruned to 10,000 features
-- a one-shot low-epoch run would
have understated the model's real quality, and a one-shot high-epoch run
would have looked like overfitting was the ceiling rather than a
convergence point already passed.

Check first that the dev split measures what the bundled model will see.
UD Classical_Chinese-Kyoto cuts its three splits from the same works, so
its dev split mostly holds works the model was trained on, and choosing on
it favored settings that memorize them. The Classical Chinese settings
were therefore chosen by leave-one-document-out over the works of the
train split (train on all but one work, score that one, average over the
works); see [Classical Chinese](classical-chinese.md#how-the-settings-were-chosen).
Count the documents a treebank's splits share (by the `sent_id` prefix or
the `# newdoc` comments) before choosing. UD Cantonese-HK has only a test
split of four documents, so the Cantonese settings were chosen by
leave-one-document-out over three of them, and the fourth was scored once
at the end; see [Cantonese](cantonese.md#how-the-settings-were-chosen).

Check also whether the bundled model would gain from more data. UD
Vietnamese-VTB's train split is smaller than its dev split, and the dev
Word F1 was still rising with the share of train used, so the Vietnamese
models are trained on train and dev, with every setting fixed on dev
beforehand and the test split kept for the final score (see
[Vietnamese](vietnamese.md#training-on-train-and-dev)). A treebank of a
closely related language can help too: adding the UD Chinese-GSD train
split (written Mandarin) to the Cantonese data raised the held-out Word F1
by 5.11 points (see [Cantonese](cantonese.md#training-data)).

The data need not be a UD treebank. Lao is trained on HVULao_NLP, which
gives the raw sentences and the segmented ones in separate files, with
a tag set of its own: `scripts/corpus/corpus_hvulao.py` pairs the two, copies
the spaces of the raw text onto the segmented one, and maps the tags to
UPOS, the tag set of the POS models (see
[Lao](lao.md#training-corpus)). Such a data set comes without a dev
split; carve one out of the training data in contiguous blocks, so that
neighbouring sentences of one article do not land on both sides.

## Step 8: Optionally Train a Two-Stage POS Model

If UPOS-tagged data is available for the language, you can additionally
train a [two-stage](../algorithm/two-stage-tagging.md) model. English is
space-delimited, so it uses the space-preserving corpus (see below), which is
the corpus of the segmentation model:

```sh
litsea train -l english --pos --stage2-features full --epochs 50 corpus.tsv models/english_pos.model
```

Sweep `--stage2-features` (`fast`/`balanced`/`full`) on a dev split the same
way as the epoch sweep above; each set won for some language: `fast` for
Japanese, `balanced` for Chinese, `full` for Korean (see [Choosing a stage-2
feature
set](../algorithm/two-stage-tagging.md#choosing-a-stage-2-feature-set)).

**For a space-delimited language, train two-stage on the space-preserving
corpus too** (issue #198), as the command above does.

This matters far more than it might look. Training on an unspaced
concatenation costs Korean ~5.9pt of Word F1 and English ~20.8pt, because
it creates two train/inference mismatches at once: stage 1 never sees the
spaces that mark most word boundaries, and stage 2's context features
(`L*`/`R*`/`cl*`/`cr*`) see a different neighbour during training than at
inference. Whitespace tokens get no stage-2 row (they would be ~43% of
rows for one degenerate class) but do get a lexicon entry, which makes
them single-candidate and therefore tagged deterministically through the
packed model's fixed-tag path — also skipping the classifier for ~43% of
tokens, which is a throughput win.

A language written without spaces, such as Japanese or Chinese, needs the
space-preserving corpus too, for the spaces next to words in Latin letters
(see [Step 6](#step-6-choose-a-corpus-protocol)).

## Step 9: Add Held-out Evaluation Gold Files

Generate held-out gold data from the treebank's **test** split (touched
only after your dev-split sweeps are done) and add it under
`resources/eval/` as `<language>_<treebank>_test.tsv`. One file with tags is
enough for both models, since `litsea evaluate` leaves the tags out for a
segmentation model:

```sh
conllu_file_test="${conllu_file%-train.conllu}-test.conllu"
litsea corpus convert "$conllu_file_test" resources/eval/english_ewt_test.tsv
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/english_pos.model resources/eval/english_ewt_test.tsv
```

If the license of the data does not allow redistributing its sentences,
leave the gold files out and document the commands that rebuild them
instead, as for Lao, whose source websites gave no stated rights (see
[Lao](lao.md#rebuilding-the-gold-files)), and for Persian (see
[Persian](persian.md#pre-trained-models)).

Update `resources/eval/README.md` with the new file(s) and their
provenance/license (UD treebanks are typically CC BY-SA 4.0, distinct from
the rest of the repository's MIT license). Record the
held-out numbers you get from `litsea evaluate` -- not numbers from
`litsea train`'s in-sample printout -- in the model's documentation
(Step 10 lists every doc page that needs the new numbers).

## Step 10: Add Tests and Documentation

Most lists of languages and models are built from `Language::ALL` and from
the files in `models/`. The lists below are still written by hand. Nearly
all of them have a test that fails, and names what is missing, until the
language is added; the table says which.

**Files to edit, and what checks them:**

| File | What to add | Checked by |
|------|-------------|------------|
| `litsea-wasm/tests/generate_fixtures.sh` | One example sentence in `sentences`; then run the script, which writes `fixtures.tsv`. The tests of every binding read their cases from it | `test_the_fixtures_have_every_model_in_the_order_of_the_languages`, and the script itself |
| `litsea-wasm/tests/web.rs` | The name in `MODELS` | The browser tests |
| `litsea/tests/common/bundled.rs` | The benchmark corpus, a file under `resources/` (a public-domain text of a similar size to the others). The benchmarks and the tests on real text use it | `test_tag_differential_bundled_models`, with a POS model |
| `litsea/tests/golden.rs` | A golden test for each model (see below) | `test_every_model_has_a_golden_test` |
| `litsea/src/packed_model.rs` | The expected templates in `test_templates_for_language_gating`: the 38 base templates plus the `WC`, `TW` and `QW` groups; `SY`, `WD` and the joint decision of spaces are in the loop at its end | The test itself |
| `litsea/src/language.rs` | The language in `test_separate_spaces`, if its settings have `separate_spaces: true` | The test itself |
| `litsea/src/language.rs` | The language in `test_capitals_inside_words`, if its settings have `capitals_inside_words: false` | The test itself |
| `litsea/src/word_features.rs` | A text in `test_writer_parser_round_trip` | The test itself |
| `litsea-c/src/language.rs` | The next `LITSEA_LANGUAGE_*` constant; then run `make header-litsea-c` | `the_header_has_the_constant_of_every_language` |
| `litsea-go/language.go` | A `Language` constant | `TestThePackageUsesTheWholeCAPI`, `TestLanguages` |
| `litsea-dotnet/src/Litsea/Values.cs` | A member of `Language` | `CApiTests` |
| `litsea-java/src/main/java/io/github/mosuka/litsea/Language.java` | A constant with the number and the name. `litsea-android` compiles the same file | `theLanguagesAreThoseOfTheLibrary` of `LibraryTest` |
| `litsea-python/src/language.rs` | A member of `PyLanguage`, and an arm in both `From` impls | `test_every_supported_language_has_a_member` |
| `litsea-python/python/litsea/_litsea.pyi` | A `ClassVar` | `test_type_stub_has_every_language` |
| `litsea-nodejs/package.json` | A keyword | `test_the_npm_package_has_every_language_as_a_keyword` |
| `Sample.kt` of the Android example app | A sample, with the POS model | `test_the_android_example_has_every_language` |
| `language-support/overview.md`, in English and Japanese | The row of the language in the three tables | `test_the_documentation_has_every_language`, `test_the_documentation_has_the_character_types_of_every_language`, `test_the_documentation_has_the_properties_of_every_language` |
| `algorithm/character-type-classification.md`, in English and Japanese | The row of the language in "Cross-Language Comparison" | `test_the_documentation_has_the_character_types_of_every_language` |
| `pre-trained-models.md`, in English and Japanese | A section for each model | `test_the_documentation_has_every_model` |
| `pre-trained-models.md`, in English and Japanese | The row of the language in the table of "Training Procedure", with a link to the section below | `test_every_language_has_the_commands_of_its_models` |
| `language-support/<language>.md`, in English and Japanese | The section "Build the Models" with its five steps, as on the page of [German](german.md#build-the-models). Its commands have to make the files in `models/`, byte for byte: `make check-models LANGUAGES=<language>` runs steps 2 to 4 and compares the files | `test_every_language_has_the_commands_of_its_models`, and `make check-models` in the CI and in each release |

**Tests to write for the language itself** (nothing else asks for them):

- `litsea/src/language/<language>.rs`: `test_<language>_is_listed`, which calls `check_listed()` with the variant, the name and the code, and `test_<language>_char_types`, covering every type code plus a couple of shared-class and "O" cases
- `litsea/src/segmenter.rs`: a `test_char_type_<language>`, a differential test (`test_segment_differential_<language>_model`) comparing the packed scorer against the string-keyed reference, and a case in `test_segment_into_tiles_and_matches_segment`
- `litsea-cli/tests/cli.rs`: at least one segmentation smoke test pinning CLI output end-to-end

**The models and their golden tests:**

- Name the model files `<name>.model` and `<name>_pos.model`, where `<name>` is the language's `Display` name. The tests check every `*.model` in `models/` with the language its name gives, and fail for a name that is not a language. A release attaches every model in `models/`
- In `litsea/tests/golden.rs`, write a `golden_segment_<language>` and, with a POS model, a `golden_segment_with_pos_<language>_two_stage`. **Pin the model's actual output, not an idealized one** -- write the test with a `println!` of the real output first, copy that into the assertion, then delete the debug print. Immediately after, **sabotage-check it**: temporarily change one expected value to something wrong, confirm the test goes RED, then restore the correct value. A golden test that never failed during its own creation has not proven it protects anything

**Verification commands** (run all of these before considering the language done):

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps   # or: make check-docs
cargo test --workspace
cargo bench -- external_corpus   # sanity-check the new bench cases run; decide if pruning is needed
markdownlint-cli2 "docs/src/**/*.md"
markdownlint-cli2 "docs/ja/src/**/*.md"
mdbook build docs
mdbook build docs/ja
```

**Documentation** (English source first, then the Japanese mirror under `docs/ja/src/`, per this project's documentation policy):

- A new `language-support/<language>.md` page (use [English](english.md) or [Korean](korean.md) as the template) plus a `docs/src/SUMMARY.md` entry (and its `docs/ja/src/SUMMARY.md` mirror)
- `algorithm/character-type-classification.md` -- a section for the language
- `pre-trained-models.md` -- besides the model cards, the "Tag-Free (Pointwise) Models" and "Two-Stage POS Tagging Models" comparison tables if applicable
- `scripts/corpus/download_udtreebank.sh` -- its help, if the corpus is a UD treebank (Step 6)
- `license.md` -- the list of treebanks the gold files in `resources/eval/` come from
- `CHANGELOG.md` -- an entry under the unreleased version
- The tables of measured results, if you measured the language: `advanced/benchmarking.md`, `advanced/model-file-format.md`, `algorithm/two-stage-tagging.md` and `training-guide/evaluating-models.md`; and the treebanks of `training-guide/preparing-corpus.md`

**Do not name every language anywhere else.** The [Language Support Overview](overview.md) is the reference: another page or a README names a few languages as examples and links to it, or writes `<language>.model`. A list repeated in many places goes stale with each new language, and nothing checks it (issue #489).
