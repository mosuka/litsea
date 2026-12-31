#!/usr/bin/env python3
"""Make resources/train/arabic_wikipedia.tsv and arabic_tatoeba.tsv (issue #540).

The only treebank of Arabic that a model of litsea can use, UD Arabic-PUD, has
500 sentences for training. This script makes more text to train on: sentences
and headings of the Arabic Wikipedia, and sentences of Tatoeba, which have the
first and the second person that an encyclopedia lacks. CAMeLBERT
(https://huggingface.co/CAMeL-Lab/bert-base-arabic-camelbert-msa), a language
model, is first trained on those 500 sentences to cut and tag words, and then
cuts and tags the text. It chooses among the cuts that a dictionary allows, the
one of Camel Morph MSA (https://github.com/CAMeL-Lab/camel_morph).

The files it makes are in the repository, and the models are trained from them.
It takes this script only to make the files again, or to make others. Then it
needs PyTorch and Transformers, and on another machine a few words can differ.
resources/train/README.md has the commands and the sources.

Four steps, each a subcommand:

  choose-wikipedia  takes sentences and headings from a dump of the Wikipedia
  choose-tatoeba    takes sentences from an export of Tatoeba
  train             trains a tagger on the treebank, as `litsea corpus convert`
                    writes it, and on sentences of Tatoeba whose words the
                    dictionary can cut in one way only
  tag               cuts and tags sentences with the mean of several taggers

A unit here is what is left of a text after a cut at spaces and at marks. A
unit of letters is a word with the clitics that are written together with it: a
conjunction, a preposition and a pronoun (وبكتابه: و, ب, كتاب, ه).

Usage:
  corpus_arabic.py choose-wikipedia [--sentences N] [--headings N] [--seed N]
      <out.txt> <articles.txt> <dump.xml.bz2>...
  corpus_arabic.py choose-tatoeba [--sentences N] [--seed N]
      <out.txt> <sources.tsv> <ara_sentences_detailed.tsv.bz2>
  corpus_arabic.py train [--epochs N] [--seed N] [--sure N]
      <camelbert dir> <dictionary.db> <news.tsv> <tatoeba.txt> <tagger.pt>
  corpus_arabic.py tag [--seed N]
      <camelbert dir> <dictionary.db> <sentences.txt> <out.tsv> <tagger.pt>...
"""

import argparse
import bz2
import random
import re
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path

from wikipedia import (
    INVISIBLE,
    MARKUP,
    TAGS,
    Choice,
    fit,
    headings_of,
    mark_tag,
    pages,
    plain,
    read_corpus,
    sentences,
    without_spaces,
    write_corpus,
    write_lines,
)

# ----------------------------------------------------------------------------
# Units
# ----------------------------------------------------------------------------

LETTER = "\u0620-\u063f\u0641-\u064a\u066e\u066f\u0671-\u06d3\u06d5\u06ee\u06ef\u06fa-\u06fc\u06ff"
# What can be on or after a letter and is none: the tatweel, which makes a word
# longer, the vowel marks, and the two joiners.
SIGN = "\u0640\u064b-\u065f\u0670\u200c\u200d"
# Marks that only the text of the Quran has. A line with one is not taken.
QURAN = re.compile("[\u0610-\u061a\u06d6-\u06ed]")

# Letters with a period that are no initial of a name: Dr., Prof., Eng., page, died,
# and the era BC (ق. م.).
TITLE = "دأمصتق"

UNIT = re.compile(
    rf"""
    (?P<space>\s+)
    # Abbreviations and initials keep their periods (ق.م., د., J.), but a period
    # at the end of the text is a unit. A letter after a number is the era of a
    # year (1973 م.), after which a sentence ends, but the ق of ق. م. has one more
    # letter. An "and" before a title is a unit of its own (ود.).
    | (?<![\w.])و(?=[{TITLE}]\.\s?[{LETTER}\d])
    | (?:(?<![^\W\d])(?<!\.)|(?<=^و)|(?<=[^\w.]و))
      [{LETTER}]ـ?(?:\.[{LETTER}]ـ?)+(?![\w{SIGN}])(?:\.(?=.*\w))?
    | (?<![\w.])[A-Z](?:\.[A-Z])+(?!\w)(?:\.(?=.*\w))?
    | (?<![^\W\d])(?<!\.)ق\.(?=\s?م(?![\w{SIGN}]))
    | (?:(?<![\w.])(?<!\d\s)|(?<=^و)|(?<=[^\w.]و))[{LETTER}]\.(?=\s?[{LETTER}\d])
    | (?<![\w.])[A-Z]\.(?=\s?[A-Z])
    # A number: 1.5, 50,000, 11:38, but not that of 3D
    | \d+(?:[.,:٫٬]\d+)+
    | \d+(?![A-Za-z\d])
    # A word, or a unit of measure (كم²)
    | [{LETTER}{SIGN}]+[²³]?
    # Another script: don't, AT&T, CO2
    | (?:(?![{LETTER}{SIGN}])\w)+(?:['’&](?:(?![{LETTER}{SIGN}])\w)+)*
    | \.{{2,}}|-{{2,}}|–{{2,}}|—{{2,}}
    | .
    """,
    re.VERBOSE | re.DOTALL,
)

# The marks that end a sentence, and those that can follow them.
FINAL = ".؟!"
CLOSING = "\"»”"
# Where a line has a period of which it is not clear whether it ends a sentence:
# after a word of another script (Dr., Inc.) or a letter of one (O. megalodon),
# but not after an initial that `UNIT` keeps with its period (J. Rowling).
LATIN = rf"(?![{LETTER}{SIGN}])[^\W\d_]"
UNCLEAR = re.compile(rf"(?:{LATIN}{LATIN}|(?![A-Z]){LATIN}|(?<![\w.])[A-Z](?!\.\s[A-Z]))\.\s")


def units_of(text):
    """Cuts a text into units, a run of spaces being one."""
    return [match[0] for match in UNIT.finditer(text)]


def letters_of(unit):
    """Returns a unit without what is on or after its letters."""
    return re.sub(f"[{SIGN}]", "", unit)


def is_arabic(units):
    """Whether most units with letters are in the Arabic script, and none has
    signs only or a mark of the Quran."""
    if any(not letters_of(unit) or QURAN.search(unit) for unit in units):
        return False
    named = [unit for unit in units if any(c.isalpha() for c in unit)]
    arabic = [unit for unit in named if re.match(f"[{LETTER}{SIGN}]", unit)]
    return len(arabic) > 0.8 * len(named)


# ----------------------------------------------------------------------------
# Clitics
# ----------------------------------------------------------------------------

# A cut of a unit is a triple of what it has before and after the word itself,
# each empty if there is none.
CONJUNCTIONS = ["", "و", "ف"]
PREPOSITIONS = ["", "ب", "ل", "ك", "س"]
PRONOUNS = ["", "ه", "ها", "هم", "هن", "هما", "ي", "ني", "نا", "ك", "كم", "كن", "كما"]
# The tags that UD Arabic-PUD gives them. س is the particle of the future.
CLITIC_TAGS = {"و": "CCONJ", "ف": "PART", "ب": "ADP", "ل": "ADP", "ك": "ADP", "س": "PART"}
NO_CUT = ("", "", "")
# But, as if and that, with what is before and after them. Without a hamza, that is
# a part of other words, too (بانك, a bank).
PARTICLE = re.compile(
    "([وف]?)(?:لكن|كأن|([بل]?)(?:[أإ]ن(?=.)|ان(?=[هن])))"
    f"({'|'.join(filter(None, PRONOUNS))})?"
)


def candidates(unit):
    """Returns the cuts of a unit that its letters allow. The word itself has at
    least one letter."""
    letters = letters_of(unit)
    if not re.match(f"[{LETTER}]", letters):
        return [NO_CUT]
    return [
        (conjunction, preposition, pronoun)
        for conjunction in CONJUNCTIONS
        for preposition in PREPOSITIONS
        for pronoun in PRONOUNS
        if letters.startswith(conjunction + preposition)
        and letters.endswith(pronoun)
        and len(letters) > len(conjunction + preposition + pronoun)
    ]


def words_of(unit, cut, tag):
    """Returns the words of a unit with their tags, tag being that of the word
    itself. The signs on a letter go with it."""
    conjunction, preposition, pronoun = cut
    letters = [i for i, c in enumerate(unit) if letters_of(c)]
    start = len(conjunction + preposition)
    # Where each letter starts, a sign before the first one being a part of it.
    at = [0] + letters[1:] + [len(unit)]
    end = at[len(letters) - len(pronoun)]
    words = [
        (unit[: at[len(conjunction)]], CLITIC_TAGS.get(conjunction)),
        (unit[at[len(conjunction)] : at[start]], CLITIC_TAGS.get(preposition)),
        (unit[at[start] : end], tag),
        (unit[end:], "PRON"),
    ]
    return [(word, tag) for word, tag in words if word]


class Dictionary:
    """The cuts that Camel Morph MSA allows for a unit.

    The file has a table of what words start with, one of stems and one of what
    words end with, each entry with a category, and the pairs of categories that
    go together.
    """

    CONJUNCTIONS = {"wa": "و", "fa": "ف"}
    PREPOSITIONS = {"bi": "ب", "li": "ل", "la": "ل", "ka": "ك", "sa": "س"}
    PRONOUNS = {
        "1s": ("ني", "ي"),
        "1p": ("نا",),
        "2ms": ("ك",),
        "2fs": ("ك",),
        "2d": ("كما",),
        "2mp": ("كم",),
        "2fp": ("كن",),
        "2p": ("كم",),
        "3ms": ("ه",),
        "3fs": ("ها",),
        "3d": ("هما",),
        "3mp": ("هم",),
        "3fp": ("هن",),
        "3p": ("هم",),
    }
    # The preposition and the pronoun of words that have a single cut, where the
    # dictionary has several or another one than the treebank. A conjunction can
    # be before each.
    ONE_CUT = {
        "لي": ("", "ي"),
        "لله": ("ل", ""),
        "الله": ("", ""),
        "لذلك": ("ل", ""),
        "بما": ("ب", ""),
        "فيما": ("", ""),
        "مما": ("", ""),
        "كما": ("", ""),
        "إنما": ("", ""),
        "كأنما": ("", ""),
    }

    def __init__(self, path):
        self.prefixes = defaultdict(set)
        self.stems = defaultdict(set)
        self.suffixes = defaultdict(set)
        # From a category to those that can come after it.
        tables = {f"TABLE {pair}": defaultdict(set) for pair in ("AB", "BC", "AC")}
        self.stem_after, self.suffix_after_stem, self.suffix_after = tables.values()
        self.known = {}
        part = None
        for line in path.read_text(encoding="utf-8").split("\n"):
            if line.startswith("###"):
                part = line.strip("#")
            elif part in tables and line:
                category, other = line.split()
                tables[part][category].add(other)
            elif part in ("PREFIXES", "STEMS", "SUFFIXES") and line:
                form, category, features = line.split("\t")
                form = self.plain(form)
                if part == "STEMS":
                    self.stems[form].add(category)
                    continue
                features = dict(f.split(":", 1) for f in features.split(" ") if ":" in f)
                if part == "PREFIXES":
                    conjunction = features.get("prc2", "").split("_")[0]
                    preposition = features.get("prc1", "").split("_")
                    clitics = (
                        self.CONJUNCTIONS.get(conjunction, ""),
                        self.PREPOSITIONS.get(preposition[0], "") if preposition[1:] else "",
                    )
                    self.prefixes[form].add((category, clitics))
                else:
                    self.suffixes[form].add((category, self.pronoun(form, features)))
        self.longest_prefix = max(map(len, self.prefixes))
        self.longest_suffix = max(map(len, self.suffixes))

    @staticmethod
    def plain(word):
        """Returns a word with one letter for those that are often confused."""
        return letters_of(word).translate(str.maketrans("أإآٱىة", "اااايه"))

    def pronoun(self, form, features):
        """Returns the pronoun at the end of a suffix."""
        person = features.get("enc0", "").split("_")[0]
        forms = [p for p in self.PRONOUNS.get(person, ()) if form.endswith(p)]
        # My: ي after a noun, and ني after a verb, whose ن is no ending.
        last = self.plain(features.get("atbseg", "").replace("_", "").split("+")[-1])
        return last if last in forms else forms[-1] if forms else ""

    def one_cut(self, unit):
        """Returns the cut of a unit of ONE_CUT or of a particle, or None."""
        letters = letters_of(unit)
        if particle := PARTICLE.fullmatch(letters):
            return tuple(part or "" for part in particle.groups())
        for conjunction in CONJUNCTIONS:
            word = letters.removeprefix(conjunction)
            if letters.startswith(conjunction) and word in self.ONE_CUT:
                return (conjunction, *self.ONE_CUT[word])
        return None

    def cuts(self, unit):
        """Returns the cuts of a unit, none if the dictionary does not have it."""
        if unit not in self.known:
            letters = letters_of(unit)
            if cut := self.one_cut(unit):
                # ولي is a word (a guardian), too.
                cuts = [cut, NO_CUT] if letters == "ولي" else [cut]
            else:
                found = self.analyses(self.plain(unit))
                cuts = [cut for cut in candidates(unit) if cut in found]
            self.known[unit] = cuts
        return self.known[unit]

    def analyses(self, word):
        """Returns the cuts of a word in the spelling of `plain`."""
        found = set()
        for start in range(min(len(word), self.longest_prefix) + 1):
            for end in range(max(start, len(word) - self.longest_suffix), len(word) + 1):
                stems = self.stems.get(word[start:end], ())
                for prefix, clitics in self.prefixes.get(word[:start], ()) if stems else ():
                    for stem in stems & self.stem_after[prefix]:
                        for suffix, pronoun in self.suffixes.get(word[end:], ()):
                            if suffix in self.suffix_after_stem[stem] & self.suffix_after[prefix]:
                                found.add((*clitics, pronoun))
        return found


# ----------------------------------------------------------------------------
# Units that are cut and tagged by rule
# ----------------------------------------------------------------------------

# After a number: the eras (م, هـ, ق, ق.م) and units of measure.
AFTER_NUMBERS = "م ه ق كم سم مم كلم ملم كغ كجم مل غ".split()
# What is written together with a number or a word in another script (الـ84,
# وبـ25, لGoogle), with a quotation (بـ"الفوز") or a title (ود.): a conjunction, a preposition
# and the article, or some of them. The article has no alef after ل (لل).
ATTACHED = {
    conjunction + preposition + article: (conjunction, preposition, article)
    for conjunction in CONJUNCTIONS
    for preposition in ("", "ب", "ل", "ك")
    for article in ("", "ل" if preposition == "ل" else "ال")
    if conjunction + preposition + article
}


def is_initial(unit):
    """Whether an abbreviation is an initial of a name, or several in the Latin
    script. Those with several letters in the Arabic script (ق.م) are not."""
    return unit[0] < "\u0600" or (len(unit) == 2 and unit[0] not in TITLE)


def words_by_rule(units, at):
    """Returns the words of a unit with their tags, or None if the taggers decide.

    A tagger sees few marks, numbers and abbreviations in 500 sentences.
    """
    unit = units[at]
    if (tag := mark_tag(unit)) != "X":
        return [(unit, tag)]
    if "." in unit:
        return [(unit, "PROPN" if is_initial(unit) else "NOUN")]
    before = [u for u in units[max(0, at - 4) : at] if not u.isspace()]
    letters = letters_of(unit)
    if before and before[-1][0].isdigit() and letters.rstrip("²³") in AFTER_NUMBERS:
        return [(unit, "NOUN")]
    # The era BC: ق. م., 210 ق م
    is_bc = before[-1:] == ["ق"] and before[-2:-1] and before[-2][0].isdigit()
    if letters == "م" and (is_bc or before[-1:] == ["ق."]):
        return [(unit, "NOUN")]
    if re.fullmatch(r"[A-Za-z]+\d\w*", unit):
        # V6, CO2
        return [(unit, "PROPN")]
    if with_what := re.fullmatch("([وف]?)بما", letters):
        # As `litsea corpus convert -l arabic` has it.
        return words_of(unit, (with_what[1], "ب", ""), "PRON")
    after = units[at + 1] if at + 1 < len(units) else " "
    is_other = after[0].isalnum() and (after[-1] == "." or not re.match(f"[{LETTER}]", after))
    if letters in ATTACHED and (after[0] in "\"«“" or is_other):
        conjunction, preposition, article = ATTACHED[letters]
        if article:
            return words_of(unit, (conjunction, preposition, ""), "DET")
        if preposition:
            return words_of(unit, (conjunction, "", ""), CLITIC_TAGS[preposition])
        return [(unit, CLITIC_TAGS[conjunction])]
    return None


# ----------------------------------------------------------------------------
# The choice
# ----------------------------------------------------------------------------


def forms(line):
    """Returns the forms of a line that are rare in text, each with the number of
    lines to choose for it."""
    found = []
    for n, unit in enumerate(line):
        before = line[n - 1][-1] if n else " "
        after = line[n + 1][0] if n + 1 < len(line) else " "
        letters = letters_of(unit)
        if "." in unit and unit[0].isalpha():
            script = "Latin" if unit[0] < "\u0600" else "Arabic"
            found.append((f"initial in {script}" if is_initial(unit) else unit, 150))
        elif before.isdigit() and re.match(f"[{LETTER}]", unit):
            known = letters.rstrip("²³") in AFTER_NUMBERS
            found.append((f"number|{letters if known else 'word'}", 75))
        elif letters in AFTER_NUMBERS and re.search(r"\d $", "".join(line[:n])[-2:]):
            # Where the sentence ends after it, its period is not that of an initial.
            ends = after == "." and n + 2 == len(line)
            found.append(("number, unit and period", 150) if ends else ("number and unit", 100))
        elif letters in ATTACHED and after != " ":
            is_title = re.match(f"[{LETTER}]", after)
            kind = "title" if is_title else "quotation" if after in "\"«“" else "word"
            kind = "number" if after.isdigit() else kind
            found.append((f"{unit}|{kind}", 75 if after.isdigit() else 40))
        elif unit in "-–/" and before.isdigit() and after.isdigit():
            found.append((f"number|{unit}|number", 100))
        elif unit in "-–/" and before.isalpha() and after.isalpha():
            found.append((f"word|{unit}|word", 50))
        elif unit in "%٪$£€؛:؟!…«“\"" or re.fullmatch(r"\.{2,}", unit):
            found.append((unit, 75))
        elif unit[0].isdigit():
            for mark in sorted(set(unit) & set(".,:٫٬")):
                found.append((f"number with {mark}", 75))
            if re.search("[٠-٩]", unit):
                found.append(("Arabic digits", 100))
        elif len(unit) - len(letters) > 2:
            found.append(("vowel marks", 100))
    if not line[0][0].isalpha():
        found.append((f"starts with {'a digit' if line[0][0].isdigit() else 'a mark'}", 100))
    return found


def report(choice, candidates_count):
    """Prints what a choice has."""
    print(f"{candidates_count} sentences; chosen: {len(choice.lines)}", file=sys.stderr)
    for form, number in sorted(choice.forms.items(), key=lambda item: (-item[1], item[0])):
        if number > 1:
            print(f"{number:6} {form}", file=sys.stderr)


def choose_wikipedia(args):
    """Writes the chosen sentences and headings, and the title of the article of
    each."""
    prose, headings = {}, {}
    for title, wikitext in (page for dump in args.dumps for page in pages(dump)):
        text = plain(wikitext)
        for line in text.split("\n"):
            line = re.sub(r"\s+", " ", line.strip())
            if len(line) < 60 or line[-1] not in FINAL + CLOSING:
                continue
            if MARKUP.search(line) or UNCLEAR.search(line):
                continue
            if not line[0].isalnum() and line[0] not in "\"«“(":
                continue
            for sentence in sentences(units_of(line), FINAL, CLOSING):
                units = without_spaces(sentence)
                if 5 <= len(units) <= 45 and units[-1] in FINAL + CLOSING and is_arabic(units):
                    prose.setdefault(tuple(sentence), title)
        for heading in headings_of(title, text):
            line = tuple(units_of(heading))
            units = without_spaces(line)
            if 2 <= len(units) <= 12 and is_arabic(units) and units[-1][-1].isalnum():
                headings.setdefault(line, title)

    rng = random.Random(args.seed)
    order = sorted(prose)
    rng.shuffle(order)
    choice = Choice(prose, forms)
    choice.take_forms(order)
    print(f"{len(choice.lines)} sentences for their forms", file=sys.stderr)
    choice.take_rare_words(order, args.sentences)
    lines = [(line, prose[line]) for line in choice.lines]
    # No two headings with the same last word. They show how a line ends that has
    # no mark at its end.
    order = sorted(headings)
    rng.shuffle(order)
    chosen = list({line[-1]: line for line in order}.values())[: args.headings]
    lines += [(line, headings[line]) for line in chosen]
    rng.shuffle(lines)
    write_lines(args.output, ["".join(line) for line, _ in lines])
    write_lines(args.articles, [title for _, title in lines])
    report(choice, len(prose))
    print(f"{len(chosen)} headings; {len({t for _, t in lines})} articles", file=sys.stderr)


def choose_tatoeba(args):
    """Writes the chosen sentences, and the number and the author of each."""
    prose = {}
    with bz2.open(args.export, "rt", encoding="utf-8", newline="\n") as file:
        for line in file:
            number, _, text, author = line.rstrip("\n").split("\t")[:4]
            text = unicodedata.normalize("NFC", INVISIBLE.sub("", text))
            sentence = tuple(units_of(re.sub(r"\s+", " ", text.strip())))
            units = without_spaces(sentence)
            # A sentence without an author (\N) cannot name them.
            if author == "\\N" or not 3 <= len(units) <= 30 or MARKUP.search(text):
                continue
            if units[-1] in FINAL + CLOSING and is_arabic(units):
                prose.setdefault(sentence, f"{number}\t{author}")

    rng = random.Random(args.seed)
    order = sorted(prose)
    rng.shuffle(order)
    choice = Choice(prose, lambda line: [])
    choice.take_rare_words(order, args.sentences)
    lines = [(line, prose[line]) for line in choice.lines]
    rng.shuffle(lines)
    write_lines(args.output, ["".join(line) for line, _ in lines])
    write_lines(args.sources, [source for _, source in lines])
    report(choice, len(prose))


# ----------------------------------------------------------------------------
# The tagger
# ----------------------------------------------------------------------------

# What a tagger says of a unit, each with the values it chooses from.
CLASSES = [CONJUNCTIONS, PREPOSITIONS, PRONOUNS, TAGS]
# The tags of a word with letters.
WORD_TAGS = [tag for tag in TAGS if tag not in ("PUNCT", "SYM", "X")]
# The tag of a unit of which only the cut is known.
UNKNOWN = -100


def load_tagger(camelbert, weights=None):
    """Returns a tagger, CAMeLBERT with one layer on top, new or trained."""
    import torch
    from transformers import AutoModel

    class Tagger(torch.nn.Module):
        def __init__(self):
            super().__init__()
            self.bert = AutoModel.from_pretrained(camelbert)
            self.drop = torch.nn.Dropout(0.1)
            size = sum(map(len, CLASSES))
            self.out = torch.nn.Linear(2 * self.bert.config.hidden_size, size)

        def forward(self, batch, spans):
            pieces = self.bert(**batch).last_hidden_state
            # The first and the last piece of a unit show what it starts and ends
            # with.
            units = [torch.cat([pieces[r, a], pieces[r, b]]) for r, a, b in spans]
            return self.out(self.drop(torch.stack(units))).split([len(c) for c in CLASSES], -1)

    net = Tagger()
    if weights:
        net.load_state_dict(torch.load(weights, weights_only=True))
        net.eval()
    return net


def encode(tokenizer, lines):
    """Returns the input of a tagger for some lines of units, and the row, the
    first piece and the last piece of each unit."""
    batch = tokenizer(
        [[letters_of(unit) or unit for unit in units] for units in lines],
        is_split_into_words=True,
        padding=True,
        return_tensors="pt",
    )
    spans = []
    for row, units in enumerate(lines):
        pieces = defaultdict(list)
        for piece, unit in enumerate(batch.word_ids(row)):
            pieces[unit].append(piece)
        for unit in range(len(units)):
            # A unit that the tokenizer drops has the piece that starts the line.
            of_unit = pieces.get(unit, [0])
            spans.append((row, of_unit[0], of_unit[-1]))
    return batch, spans


def labels_of(line):
    """Returns the units of a line of a corpus without its spaces, and what a
    tagger has to say of each: the indices of its cut and of its tag in CLASSES,
    or None if the words are cut in another way."""
    units, labels = [], []
    words = iter(line)
    for unit in units_of("".join(word for word, _ in line)):
        inside = []
        while sum(len(word) for word, _ in inside) < len(unit):
            inside.append(next(words))
        if sum(len(word) for word, _ in inside) > len(unit):
            sys.exit(f"error: a word goes across units: {inside} in {unit}")
        if unit.isspace():
            continue
        units.append(unit)
        labels.append(None)
        for cut in candidates(unit):
            if [word for word, _ in words_of(unit, cut, "X")] == [word for word, _ in inside]:
                tag = inside[sum(map(bool, cut[:2]))][1]
                labels[-1] = [values.index(v) for values, v in zip(CLASSES, (*cut, tag))]
                break
    return units, labels


def sure_labels(dictionary, texts, count):
    """Returns sentences like labels_of, with a label for the units that the
    dictionary can cut in one way only, and no tags. First come the sentences
    with a pronoun of the first or second person, which news lack."""
    found = []
    for text in texts:
        units = without_spaces(units_of(text))
        cuts = [dictionary.cuts(unit) for unit in units]
        sure = [c[0] if len(c) == 1 else None for c in cuts]
        if any(sure):
            persons = any(cut and cut[2] and cut[2][0] != "ه" for cut in sure)
            labels = [
                cut and [values.index(v) for values, v in zip(CLASSES, cut)] + [UNKNOWN]
                for cut in sure
            ]
            found.append((not persons, len(found), units, labels))
    return [(units, labels) for _, _, units, labels in sorted(found)[:count]]


def train(args):
    """Trains a tagger."""
    import torch
    from transformers import AutoTokenizer

    random.seed(args.seed)
    torch.manual_seed(args.seed)
    tokenizer = AutoTokenizer.from_pretrained(args.camelbert)
    net = load_tagger(args.camelbert)
    lines = [labels_of(line) for line in read_corpus(args.corpus)]
    other = sum(label is None for _, labels in lines for label in labels)
    print(f"{len(lines)} sentences; units that are cut in another way: {other}", file=sys.stderr)
    texts = args.sentences.read_text(encoding="utf-8").splitlines()
    lines += sure_labels(Dictionary(args.dictionary), texts, args.sure)

    def loss_of(part):
        labels = [label for _, labels in part for label in labels]
        known = [n for n, label in enumerate(labels) if label]
        outputs = net(*encode(tokenizer, [units for units, _ in part]))
        loss = 0
        for output, values in zip(outputs, zip(*(labels[n] for n in known))):
            if any(value != UNKNOWN for value in values):
                target = torch.tensor(values)
                loss += torch.nn.functional.cross_entropy(output[known], target)
        return loss

    fit(net, net.bert, net.out, lines, args.epochs, args.batch, loss_of)
    torch.save(net.state_dict(), args.tagger)


# Vowel marks, about as often as text has them, and the letters that have one:
# not a long vowel, an alef with a hamza or a final ة.
VOWELS = "\u064e\u064e\u064e\u0650\u0650\u064f\u0652\u0652"
WITH_VOWEL = "ءؤئبتثجحخدذرزسشصضطظعغفقكلمنهوي"


def as_typed(words, rng):
    """Writes some of the lines as people type: without the hamza of an alef (20%
    of the lines), with ى for a final ي, ي for a final ى or ه for a final ة (5%
    each), with a vowel mark, any, on most letters (3%), or without the period at
    the end (20%).

    Without the last, only headings would end without a mark, and they hardly
    ever end with a pronoun."""
    typed = [word for word, _ in words]
    # Whether a word is at the end of its unit, so that its last letter is final.
    ends = [not after[0].isalpha() for after in typed[1:] + [" "]]
    if rng.random() < 0.2:
        typed = [word.translate(str.maketrans("أإآٱ", "اااا")) for word in typed]
    for letter, other in ("ي", "ى"), ("ى", "ي"), ("ة", "ه"):
        if rng.random() < 0.05:
            typed = [re.sub(f"{letter}$", other, w) if end else w for w, end in zip(typed, ends)]
    if rng.random() < 0.03:
        for n, word in enumerate(typed):
            typed[n] = ""
            for c in re.sub("[\u064b-\u0652]", "", word):
                marked = c in WITH_VOWEL and rng.random() < 0.8
                typed[n] += c + rng.choice(VOWELS) if marked else c
    result = [(word, tag) for word, (_, tag) in zip(typed, words)]
    if rng.random() < 0.2 and result and result[-1][0] == ".":
        result.pop()
        if result and result[-1][1] is None:  # a space before the period
            result.pop()
    return result


def best_cut(unit, dictionary, scores, tag):
    """Returns the cut of a unit that is the most likely of those that the
    dictionary allows, or of all if it does not have the unit.

    scores has, for each part of a cut, the logarithms of the probabilities of its
    values, and tag is the most likely tag of the word itself.
    """

    def score(cut):
        return sum(values[part] for values, part in zip(scores, cut))

    cuts = dictionary.cuts(unit)
    best = max(cuts or candidates(unit), key=score)
    # A foreign name can look like a word with a clitic (فيسبوك, Facebook), and the
    # dictionary has only that.
    if tag == "PROPN" and score(NO_CUT) > score(best) + 4:
        return NO_CUT
    return best


def tag(args):
    """Cuts and tags sentences."""
    import torch
    from transformers import AutoTokenizer

    tokenizer = AutoTokenizer.from_pretrained(args.camelbert)
    nets = [load_tagger(args.camelbert, weights) for weights in args.taggers]
    dictionary = Dictionary(args.dictionary)
    lines = [units_of(text) for text in args.sentences.read_text(encoding="utf-8").splitlines()]
    results = [None] * len(lines)
    # Lines of about the same length go together, which takes less padding.
    order = sorted(range(len(lines)), key=lambda i: len(lines[i]))
    with torch.no_grad():
        for start in range(0, len(order), args.batch):
            part = order[start : start + args.batch]
            inputs = encode(tokenizer, [without_spaces(lines[i]) for i in part])
            outputs = [net(*inputs) for net in nets]
            means = [sum(o.softmax(-1) for o in several) / len(nets) for several in zip(*outputs)]
            scores = zip(*(mean.clamp_min(1e-9).log().tolist() for mean in means))
            for i in part:
                results[i] = []
                for n, unit in enumerate(lines[i]):
                    if unit.isspace():
                        results[i].append((unit, None))
                        continue
                    of_unit = [dict(zip(values, s)) for values, s in zip(CLASSES, next(scores))]
                    words = words_by_rule(lines[i], n)
                    if not words:
                        tag = max(WORD_TAGS, key=of_unit[3].get)
                        words = words_of(unit, best_cut(unit, dictionary, of_unit, tag), tag)
                    results[i] += words
    rng = random.Random(args.seed)
    write_corpus(args.output, [as_typed(words, rng) for words in results])
    counts = Counter(tag for words in results for _, tag in words if tag)
    print(", ".join(f"{t}: {n}" for t, n in counts.most_common()), file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("choose-wikipedia", help="choose sentences and headings")
    command.add_argument("--sentences", type=int, default=10000)
    command.add_argument("--headings", type=int, default=1000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("output", type=Path, help="where to write the text")
    command.add_argument("articles", type=Path, help="where to write the title of each line")
    command.add_argument(
        "dumps", type=Path, nargs="+", help="a dump of the Wikipedia, or parts of one"
    )
    command.set_defaults(run=choose_wikipedia)

    command = commands.add_parser("choose-tatoeba", help="choose sentences of Tatoeba")
    command.add_argument("--sentences", type=int, default=5000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("output", type=Path, help="where to write the text")
    command.add_argument(
        "sources", type=Path, help="where to write the number and the author of each line"
    )
    command.add_argument("export", type=Path, help="ara_sentences_detailed.tsv.bz2")
    command.set_defaults(run=choose_tatoeba)

    command = commands.add_parser("train", help="train a tagger")
    command.add_argument("--epochs", type=int, default=12)
    command.add_argument("--batch", type=int, default=8)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument(
        "--sure", type=int, default=1500, help="how many sentences without tags to add"
    )
    command.add_argument("camelbert", type=Path, help="the directory of CAMeLBERT")
    command.add_argument("dictionary", type=Path, help="camel_morph_msa_v1.0.db")
    command.add_argument("corpus", type=Path, help="a corpus with tags")
    command.add_argument("sentences", type=Path, help="what `choose-tatoeba` wrote")
    command.add_argument("tagger", type=Path, help="where to write the tagger")
    command.set_defaults(run=train)

    command = commands.add_parser("tag", help="cut and tag text with the mean of taggers")
    command.add_argument("--batch", type=int, default=16)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("camelbert", type=Path, help="the directory of CAMeLBERT")
    command.add_argument("dictionary", type=Path, help="camel_morph_msa_v1.0.db")
    command.add_argument("sentences", type=Path, help="lines of text")
    command.add_argument("output", type=Path, help="where to write the corpus")
    command.add_argument("taggers", type=Path, nargs="+", help="what `train` wrote")
    command.set_defaults(run=tag)

    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
