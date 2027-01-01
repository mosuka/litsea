#!/usr/bin/env python3
"""Make resources/train/afrikaans_wikipedia.tsv and afrikaans_tatoeba.tsv
(issue #422).

The only treebank of Afrikaans, UD Afrikaans-AfriBooms, has 1,315 sentences for
training, all from documents of the government. This script makes more text to
train on: sentences and headings of the Afrikaans Wikipedia, and sentences of
Tatoeba, which have the first and the second person that an encyclopedia lacks.
They are cut into words by rules and tagged by AfroXLMR
(https://huggingface.co/Davlan/afro-xlmr-base), a language model that is first
trained as a tagger on the treebank and on the corpus that corpus_sadilar.py
converts.

The files it makes are in the repository, and the models are trained from them.
It takes this script only to make the files again, or to make others. Then it
needs PyTorch and Transformers, and on another machine a few tags can differ.
resources/train/README.md has the commands and the sources.

Four steps, each a subcommand:

  choose-wikipedia  takes sentences and headings from a dump of the Wikipedia and
                    cuts them into words
  choose-tatoeba    cuts the sentences of an export of Tatoeba into words
  train             trains a tagger on corpora with tags
  tag               tags the words with the mean of several taggers

A corpus here is that of `litsea corpus convert`: the words of a line with a
TAB between two, `word/UPOS`, and a space of the text as a word without a tag.

Usage:
  corpus_afrikaans.py choose-wikipedia [--sentences N] [--headings N] [--seed N]
      <words.tsv> <articles.txt> <dump.xml.bz2>...
  corpus_afrikaans.py choose-tatoeba
      <words.tsv> <sources.tsv> <afr_sentences_detailed.tsv.bz2>
  corpus_afrikaans.py train [--epochs N] [--seed N]
      <language model dir> <tagger dir> <corpus.tsv>...
  corpus_afrikaans.py tag <words.tsv> <out.tsv> <tagger dir>...
"""

import argparse
import bz2
import random
import re
import sys
import unicodedata
from pathlib import Path

from wikipedia import (
    INVISIBLE,
    MARKUP,
    TAGS,
    Choice,
    headings_of,
    mark_tag,
    pages,
    plain,
    read_corpus,
    sentences,
    tag_words,
    train_tagger,
    without_spaces,
    write_corpus,
    write_lines,
)

# ----------------------------------------------------------------------------
# Words
# ----------------------------------------------------------------------------

LETTER = r"[^\W\d_]"
CAPITAL = "[A-ZÁÉÊËÍÎÏÓÔÖÚÛÜÝ]"

# Abbreviations, with the tags of the words that they stand for. A period after
# one of them is a part of it. Each can start with a capital, too.
ABBREVIATIONS = {
    # Titles, ranks and what stands before a number, and the era of a year
    "NOUN": "aartsb adm adv afd bl ble bls br brig di dr drr drs ds eerw genl genls hfst hoogl "
    "kapt kol lt luit maj me mej mev mnr mnre mr mrs nr nrs nos oudl oudpres pres prof proff prok "
    "ps sen sers subsp uitg var vm",
    # For example, among others, namely, about
    "ADV": "bv ca dws nl ong plm resp",
    "ADJ": "geb gest oorl sg",
    "VERB": "vgl",
    "ADP": "vs",
    # Ned. Geref. Kerk
    "PROPN": "sr Geref Herv Ned",
}
# Those that are words, too (op: on, hand, past: fits), so that only a number
# after them tells.
BEFORE_NUMBER = {
    "NOUN": "art eng fig gem gr hand lat min no op par red reg st vol",
    "ADV": "c",
    # Months, and books of the Bible
    "PROPN": "Jan Feb Febr Mrt Apr Jul Aug Sept Okt Nov Des Gen Jes Joh Kor Matt Rom",
}
# Those that are such words without a capital. With one, they stand before a
# name.
BEFORE_NAME = {"NOUN": "Min Past Prop Rev", "PROPN": "St"}
# Those that a sentence can end with. Their period is then that of the sentence,
# too, and stays with them. `al` (already, all) is one only in `et al.`
AT_END = {"ADV": "ens", "PROPN": "bpk edms inc jr ltd Bros Co", "NOUN": "al ed eds"}
# Those of several words, with a period after each, and no space.
SEVERAL = {
    "ADV": "b.v. d.i. d.w.s. e.a. i.e. m.a.w. o.a. o.m. t.w.",
    "ADP": "a.g.v. d.m.v. i.p.v. i.v.m. m.b.t. m.b.v. n.a.v. t.o.v.",
    "NOUN": "n.C. n.c. n.m. o.p.m. p.j. v.C. v.c. v.m.",
}


def forms_of(word):
    """Returns an abbreviation as it is, and one in small letters with a capital,
    too. A single letter with a capital is an initial."""
    return {word, word[0].upper() + word[1:]} if word.islower() and len(word) > 1 else {word}


def alternatives(groups):
    """Returns the pattern of the abbreviations of some groups."""
    words = {form for words in groups.values() for word in words.split() for form in forms_of(word)}
    return "|".join(sorted(words - {"al", "Al"}))


TOKEN = re.compile(
    rf"""
    (?P<space>\s+)
    # A web address
    | (?:https?://|www\.)[^\s"”’)]*[^\s"”’).,;:!?]
    # Abbreviations
    | (?<![\w.])(?:
        (?:{alternatives(ABBREVIATIONS)})\.(?=\s|[,;:)\d])
        | (?:{alternatives(BEFORE_NUMBER)})\.(?=\s?\d)
        | (?:{alternatives(BEFORE_NAME)})\.(?=\s{CAPITAL})
        | (?:{alternatives(AT_END)}|(?<=\bet\s)al)\.(?=\s|[,;:)"”’]|$)
        # Several (v.C., d.w.s., J.H., D.Litt.), also without the last period
        # (d.w.s), with a compound (B.A.-graad) or with the ending of the plural
        # (L.V.'s)
        | {LETTER}{{1,3}}\.(?:(?:{LETTER}{{1,4}}\.)+(?:{LETTER}(?![\w.]))?|{LETTER}(?![\w.]))
          (?![a-z])(?:-{LETTER}+|['’]s(?!\w))*
        # An initial, but not the unit of a temperature (90 °C. Die ...)
        | (?<!°){CAPITAL}\.(?=\s?{CAPITAL})
      )
    # The article
    | (?<!\w)['’‘ʼ]n(?!\w) | ŉ
    # The years of a budget or a season (2025-'26, 2025/’26)
    | \d{{4}}[-–/]['’]\d\d(?!\d)(?:-\w+)*
    # A number: 1,5, 10:30, 1990-1999, R50, 10%, 1980's, 20ste, 15-jarige, and the
    # first part of a compound (12- tot 15-jariges)
    | (?:(?<!\w)[-+−])?[$£€]?\d+(?:[.,:]\d+)*(?:[-–−]\d+(?:[.,:]\d+)*)*
      (?:%|['’]s(?!\w)|[-–]?{LETTER}\w*(?:-\w+)*)?-?
    | (?<!\w)[A-Z]\d+(?:[.,:]\d+)*\w*(?:-\w+|['’]s(?!\w))*-?
    # The second part of a compound (-graad)
    | (?<!\w)-(?={LETTER}{{2}})(?:{LETTER}|['’-](?={LETTER}))+
    # A word: foto's, e-pos, AT&T, leerder(s), and the first part of a compound
    | {LETTER}(?:\w|['’.&–-](?=\w))*(?:\((?:e|es|n|s|te)\))?-?
    | \.{{2,}} | … | -{{2,}}
    | .
    """,
    re.VERBOSE | re.DOTALL,
)

# What follows the first part of a compound: `lees-, skryf- en luistertoetse`. A
# hyphen before anything else is a dash (`laat- maar betyds`, `(1941- )`).
AFTER_FIRST_PART = re.compile(r",|\s(?:asook|en|en/of|of|sowel|tot)\s")


def cut(text):
    """Cuts a text into words, a run of spaces being a word of its own, as UD
    Afrikaans-AfriBooms cuts them."""
    words = []
    for match in TOKEN.finditer(text):
        word = match[0]
        if word[-1] == "-" and word[0] != "-" and not AFTER_FIRST_PART.match(text, match.end()):
            words += [word[:-1], "-"]
        else:
            words.append(word)
    return words


TAG_OF = {
    f"{form}.": tag
    for groups in (ABBREVIATIONS, BEFORE_NUMBER, BEFORE_NAME, AT_END)
    for tag, words in groups.items()
    for word in words.split()
    for form in forms_of(word)
}
TAG_OF |= {
    form: tag for tag, words in SEVERAL.items() for word in words.split() for form in forms_of(word)
}
# The article. The taggers have seen `'n` only.
TAG_OF |= {word: "DET" for word in ("'n", "’n", "‘n", "ʼn", "ŉ")}
AMOUNT = re.compile(r"[-+−]?(?:[$£€]\d.*|\d[\d.,:–-]*%)")


def known_tag(word):
    """Returns the tag of a mark, a number, an abbreviation or the article, or X for
    a word whose tag its sentence decides."""
    if AMOUNT.fullmatch(word) or word in tuple("/&*+=°%#§~<>|±×−"):
        return "SYM"
    if word in TAG_OF:
        return TAG_OF[word]
    return "NUM" if word in tuple("½¼¾") else mark_tag(word)


def tagged(line):
    """Returns the words of a line with the tags that are known."""
    return [(word, None if word.isspace() else known_tag(word)) for word in line]


# ----------------------------------------------------------------------------
# The choice
# ----------------------------------------------------------------------------

FINAL = ".?!…"
CLOSING = "\"”'’"
# An initial or the last word of a sentence (vitamien C. Die ...), a title or a
# word (50 sen. Die ...), a name or a unit (in 1966 J. Smit, 12 V. Smit): a line
# with one is not clear.
STARTS = (
    "'n ’n ŉ Aan Agter Al Alle Alhoewel As Baie Behalwe By Daar Daarna Daarom Deur Die Dié Dis "
    "Dit Een Eers Ek Elke En Gedurende Haar Hier Hierdie Hierna Hoewel Hulle Hy In Later Maar Met "
    "Na Ná Nadat Nog Nogtans Om Omdat Ons Onder Ook Oor Op Saam Sedert Slegs Sommige Sy Teen "
    "Terwyl Toe Tot Tydens Uit Vanaf Veral Verskeie Vir Volgens Voor Vroeër Wanneer Wat Weens"
).split()
TITLES = f"{alternatives({'NOUN': ABBREVIATIONS['NOUN']})}|{alternatives(BEFORE_NAME)}"
UNCLEAR = re.compile(
    rf"(?<!\w)(?:{CAPITAL}|{TITLES})\.\s(?:{'|'.join(STARTS)})\b|\d\s{CAPITAL}\.\s{CAPITAL}"
)
# The end of a sentence that may be inside one: a single letter (die spesie E. coli),
# or a short word without a vowel, which may be an abbreviation that is not known
# (Chr. Louw). The unit of a number (5 km. Die ...) is none.
MAY_BE_INSIDE = re.compile(
    rf"(?<![\w°.'’])(?<!\d\s)(?:{LETTER}|(?i:[b-df-hj-np-tv-xz])[b-df-hj-np-tv-xz]{{1,3}})\.$"
)
# A period without a space between two sentences (klaar.Die).
JOINED = re.compile(rf"[^\W\d_A-Z]{{2}}\.{CAPITAL}[^\W\d_A-Z]")
# The characters of a word that the choice takes: those of the Latin script, and
# no marks for the stress or the sound of a word.
USUAL = re.compile("[\u0020-\u007e\u00a0-\u024f‘’“”„–—…−ŉ€]+")
# Words that an Afrikaans sentence has. The Wikipedia quotes other languages.
COMMON = set(
    "aan deur die dit en hy het in is met nie om op sy te van vir was wat word 'n ’n ŉ".split()
)


def paragraphs(text):
    """Yields the lines of prose of a text."""
    for line in text.split("\n"):
        line = line.strip()
        starts = line[:1].isalnum() or line[:1] in tuple("\"'“‘’(")
        if len(line) < 60 or not starts or line[-1] not in FINAL + CLOSING:
            continue
        if not MARKUP.search(line) and not UNCLEAR.search(line) and not JOINED.search(line):
            yield line


def whole_sentences(paragraph):
    """Yields the sentences of a paragraph, each as a list of words, without those
    that may be a part of one, cut at the period of an abbreviation."""
    parts = list(sentences(cut(paragraph), FINAL, CLOSING))
    starts_low = [part[0][0].islower() and part[0] != "ŉ" for part in parts]
    is_doubtful = [
        bool(MAY_BE_INSIDE.search("".join(part))) or low
        for part, low in zip(parts, starts_low[1:])
    ]
    around = zip(parts, starts_low, [False] + is_doubtful, is_doubtful + [False])
    for part, low, before, after in around:
        if not (low or before or after):
            yield part


def is_afrikaans(words):
    """Whether most words have letters, one of them is common in Afrikaans, and
    no period is left that may belong to an abbreviation that is not known."""
    for word, following in zip(words, words[1:]):
        if word in tuple(FINAL) and following not in tuple(CLOSING + ")"):
            return False
    named = sum(any(c.isalpha() for c in word) for word in words)
    return (
        named > 0.6 * len(words)
        and all(USUAL.fullmatch(word) for word in words)
        and any(word.lower() in COMMON for word in words)
    )


def forms(line):
    """Returns the forms of a sentence that the treebank has seldom or never,
    each with the number of sentences to choose for it."""
    words = without_spaces(line)
    found = []
    for before, word, after in zip([""] + words, words, words[1:] + [""]):
        if re.fullmatch(rf"(?:{CAPITAL}\.)+", word):
            found.append((f"{'initial' if len(word) == 2 else 'initials'}", 200))
        elif re.fullmatch(rf"(?:{LETTER}+\.)+(?:-.*)?", word):
            found.append((f"abbreviation {word}", 15))
        elif word == "ŉ":
            found.append(("article ŉ", 300))
        elif re.fullmatch("[’‘ʼ]n", word):
            found.append((f"article {word}", 600 if word == "’n" else 150))
        elif re.search("['’]s$", word):
            found.append((f"{'year' if word[0].isdigit() else 'word'} with {word[-2:]}", 75))
        elif AMOUNT.fullmatch(word) or re.fullmatch(r"R\d.*", word):
            found.append((f"amount with {re.sub('[^%$£€R]', '', word)[:1]}", 60))
        elif word[-1] == "-" and len(word) > 1:
            kind = "compound" if word[0].isalpha() else "compound with a number"
            found.append((f"first part of a {kind}", 100))
            # Most are before `en`.
            if after in ("asook", "of", "sowel", "tot"):
                found.append((f"first part of a compound before {after}", 40))
        elif word[0].isdigit():
            for mark in sorted(set(word) & set(".,:-–/")):
                found.append((f"number with {mark}", 75))
            if word[-1].isalpha():
                found.append(("number with letters", 100))
            if before[-1:].isdigit():
                found.append(("number with a space", 75))
        elif word in tuple("…–—/°;“”„‘’!-") or word == "...":
            found.append((f"mark {word}", 100))
        # “geldsteel”-dienste
        if word in tuple(CLOSING) and re.match(f"-{LETTER}", after):
            found.append((f"mark {word} before the rest of a compound", 40))
    # Without this, the numbers that `corpus join` draws decided whether the
    # period stays.
    if words[-1] == "n.C.":
        found.append(("n.C. at the end", 10))
    if not words[0][0].isalpha():
        found.append((f"starts with {'a digit' if words[0][0].isdigit() else 'a mark'}", 150))
    if words[-1] == "?":
        found.append(("question", 150))
    return found


class AfrikaansChoice(Choice):
    """The lines chosen so far."""

    def is_usable(self, form):
        word = form.removeprefix("abbreviation ")
        # An abbreviation that is hardly used can be a misspelling.
        return word == form or self.in_source[word] >= 3


def choose_wikipedia(args):
    """Writes the chosen sentences and headings, cut into words, and the title of
    the article of each. Words whose tag is not known have the tag X."""
    prose, headings = {}, {}
    for title, wikitext in (page for dump in args.dumps for page in pages(dump)):
        text = plain(wikitext)
        for paragraph in paragraphs(text):
            for sentence in whole_sentences(paragraph):
                words = without_spaces(sentence)
                ends = words and words[-1][-1] in FINAL + CLOSING
                if ends and 5 <= len(words) <= 50 and is_afrikaans(words):
                    prose.setdefault(tuple(sentence), title)
        for heading in headings_of(title, text):
            line = tuple(cut(heading))
            words = without_spaces(line)
            if 2 <= len(words) <= 12 and words[-1][-1].isalnum():
                if all(USUAL.fullmatch(word) for word in words):
                    headings.setdefault(line, title)

    rng = random.Random(args.seed)
    order = sorted(prose)
    rng.shuffle(order)
    choice = AfrikaansChoice(prose, forms)
    choice.take_forms(order)
    of_forms = len(choice.lines)
    choice.take_rare_words(order, args.sentences)
    lines = [(line, prose[line]) for line in choice.lines]
    # No two headings with the same last word. They show how a line ends that has
    # no mark at its end.
    order = sorted(headings)
    rng.shuffle(order)
    chosen = list({line[-1]: line for line in order}.values())[: args.headings]
    lines += [(line, headings[line]) for line in chosen]
    rng.shuffle(lines)

    write_corpus(args.words, [tagged(line) for line, _ in lines])
    write_lines(args.articles, [title for _, title in lines])
    print(
        f"{len(prose)} sentences and {len(headings)} headings; chosen: {len(choice.lines)} "
        f"sentences ({of_forms} for their forms) and {len(chosen)} headings, "
        f"{len({title for _, title in lines})} articles",
        file=sys.stderr,
    )
    for form, number in sorted(choice.forms.items(), key=lambda item: (-item[1], item[0])):
        if number > 1:
            print(f"{number:6} {form}", file=sys.stderr)


def choose_tatoeba(args):
    """Writes the sentences, cut into words, and the number and the author of
    each."""
    prose = {}
    with bz2.open(args.export, "rt", encoding="utf-8", newline="\n") as file:
        for line in file:
            number, _, text, author = line.rstrip("\n").split("\t")[:4]
            text = unicodedata.normalize("NFC", INVISIBLE.sub("", text))
            sentence = tuple(cut(re.sub(r"\s+", " ", text.strip())))
            words = without_spaces(sentence)
            # A sentence without an author (\N) cannot name them.
            if author == "\\N" or not 3 <= len(words) <= 50 or MARKUP.search(text):
                continue
            if words[-1][-1] in FINAL + CLOSING and all(USUAL.fullmatch(w) for w in words):
                prose.setdefault(sentence, f"{number}\t{author}")
    write_corpus(args.words, [tagged(line) for line in prose])
    write_lines(args.sources, list(prose.values()))
    print(f"{len(prose)} sentences", file=sys.stderr)


# ----------------------------------------------------------------------------
# Tags
# ----------------------------------------------------------------------------


def train(args):
    """Trains a tagger on corpora."""
    import torch
    from transformers import AutoModelForTokenClassification, AutoTokenizer

    random.seed(args.seed)
    torch.manual_seed(args.seed)
    tokenizer = AutoTokenizer.from_pretrained(args.language_model)
    net = AutoModelForTokenClassification.from_pretrained(
        args.language_model, num_labels=len(TAGS), dtype=torch.float32
    )
    lines = [line for corpus in args.corpora for line in read_corpus(corpus)]
    train_tagger(net, net.roberta, tokenizer, lines, args.epochs, args.batch, bf16=True)
    net.save_pretrained(args.tagger)
    tokenizer.save_pretrained(args.tagger)


def tag(args):
    """Tags the words of a corpus that have the tag X."""
    import torch
    from transformers import AutoModelForTokenClassification, AutoTokenizer

    tokenizer = AutoTokenizer.from_pretrained(args.taggers[0])
    nets = [
        AutoModelForTokenClassification.from_pretrained(path, dtype=torch.float32).eval()
        for path in args.taggers
    ]
    lines = read_corpus(args.words)
    counts = tag_words(nets, tokenizer, lines, args.batch, bf16=True)
    write_corpus(args.output, lines)
    print(", ".join(f"{t}: {n}" for t, n in counts.most_common()), file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("choose-wikipedia", help="choose sentences and headings")
    command.add_argument("--sentences", type=int, default=10000)
    command.add_argument("--headings", type=int, default=1000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("words", type=Path, help="where to write the words")
    command.add_argument("articles", type=Path, help="where to write the title of each line")
    command.add_argument(
        "dumps", type=Path, nargs="+", help="a dump of the Wikipedia, or parts of one"
    )
    command.set_defaults(run=choose_wikipedia)

    command = commands.add_parser("choose-tatoeba", help="cut the sentences of Tatoeba")
    command.add_argument("words", type=Path, help="where to write the words")
    command.add_argument(
        "sources", type=Path, help="where to write the number and the author of each line"
    )
    command.add_argument("export", type=Path, help="afr_sentences_detailed.tsv.bz2")
    command.set_defaults(run=choose_tatoeba)

    command = commands.add_parser("train", help="train a tagger")
    command.add_argument("--epochs", type=int, default=5)
    command.add_argument("--batch", type=int, default=16)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("language_model", type=Path, help="the directory of AfroXLMR")
    command.add_argument("tagger", type=Path, help="the directory to write the tagger to")
    command.add_argument("corpora", type=Path, nargs="+", help="corpora with tags")
    command.set_defaults(run=train)

    command = commands.add_parser("tag", help="tag words with the mean of taggers")
    command.add_argument("--batch", type=int, default=32)
    command.add_argument("words", type=Path, help="what a `choose` command wrote")
    command.add_argument("output", type=Path, help="where to write the corpus")
    command.add_argument("taggers", type=Path, nargs="+", help="the directories of the taggers")
    command.set_defaults(run=tag)

    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
