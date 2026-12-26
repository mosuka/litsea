#!/usr/bin/env python3
"""Build a space-preserving TSV corpus for Classical Tibetan (issue #416).

The source is classical-tibetan-corpus
(https://github.com/tibetan-nlp/classical-tibetan-corpus, fetched by
`download_tibetan.sh`): four texts whose words and POS tags were annotated by
hand. Its CoNLL-U files have the words, but say SpaceAfter=No between two
shads where the text has a space. The raw text of each page (`brat/`) has the
spaces, and is otherwise the same, character for character, so the spaces are
copied from there. The script stops if a page differs.

The fifth text of the repository, taranatha, is not offered: its tags come
from a tagger trained on these four texts, so a model trained on it has seen
something of the text it is scored on.

Output: the space-preserving TSV protocol of `corpus_udtreebank.sh -s`,
tokens joined by TAB, a space between two words being a token of its own.
A line is a unit or a page:

- a unit ends at a space after a shad that a word follows
- a page holds the units of a page of the text, with a space between two

A model trained on units alone is less accurate on longer input, so the
default is both: the units of the texts and then their pages.

With --pos, every word token is written as "word/UPOS", a space token without
a suffix. The tags are those of the CoNLL-U; NOTAG, a word without one,
becomes X.

--part takes the pages of each text apart: "tail" is the last fifth of them
and "head" is the rest.

The counts go to standard error.

Usage: corpus_tibetan.py [--pos] [--part all|head|tail]
           [--lines both|units|pages] [--text NAME]...
           <classical-tibetan-corpus dir> <out.tsv>
"""

import argparse
import sys
from pathlib import Path

TEXTS = ("mdzangs_blun", "bu_ston", "mila", "marpa")

SPACE = " "

# The pages of the tail are one in this many.
TAIL = 5


def read_pages(path):
    """Returns the (word, tag) pairs of a CoNLL-U file by page, in order.

    The page is the second field of the Tokenid of a word.
    """
    pages = {}
    for line in path.read_text(encoding="utf-8").split("\n"):
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        misc = dict(item.split("=", 1) for item in fields[9].split("|") if "=" in item)
        page = misc["Tokenid"].split(":")[1]
        tag = "X" if fields[3] == "NOTAG" else fields[3]
        pages.setdefault(page, []).append((fields[1], tag))
    return pages


def space_positions(raw):
    """Returns the text without its spaces, and the numbers of characters
    after which it has one."""
    chars = []
    spaces = set()
    for c in raw.strip():
        if c.isspace():
            spaces.add(len(chars))
        else:
            chars.append(c)
    return "".join(chars), spaces


def units_of(words, raw):
    """Returns the units of a page: lists of (word, tag) pairs, a space
    being (SPACE, None). Returns None if the words are not the raw text."""
    text, spaces = space_positions(raw)
    if "".join(word for word, _ in words) != text:
        return None
    units, unit = [], []
    end = 0
    for i, (word, tag) in enumerate(words):
        unit.append((word, tag))
        if any(end < p < end + len(word) for p in spaces):
            return None  # A space inside a word.
        end += len(word)
        if i == len(words) - 1:
            break
        if end in spaces:
            if tag == "PUNCT" and words[i + 1][1] != "PUNCT":
                units.append(unit)
                unit = []
            else:
                unit.append((SPACE, None))
    units.append(unit)
    return units


def write_line(tokens, pos):
    """Returns a line of the corpus."""
    return "\t".join(f"{word}/{tag}" if pos and tag else word for word, tag in tokens)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="write word/UPOS tokens")
    parser.add_argument("--part", choices=("all", "head", "tail"), default="all")
    parser.add_argument("--lines", choices=("both", "units", "pages"), default="both")
    parser.add_argument(
        "--text", choices=TEXTS, action="append", help="a text to use (default: all four)"
    )
    parser.add_argument("corpus_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()

    units, pages = [], []
    for name in args.text or TEXTS:
        by_page = read_pages(args.corpus_dir / f"conllu/{name}.conllu")
        cut = len(by_page) - len(by_page) // TAIL
        words = 0
        for i, (page, tokens) in enumerate(by_page.items()):
            if args.part != "all" and (i >= cut) != (args.part == "tail"):
                continue
            raw = (args.corpus_dir / f"brat/{name}/{page}.txt").read_text(encoding="utf-8")
            page_units = units_of(tokens, raw)
            if page_units is None:
                sys.exit(f"Error: page {page} of {name} is not the raw text")
            units += page_units
            whole = page_units[0]
            for unit in page_units[1:]:
                whole = whole + [(SPACE, None)] + unit
            pages.append(whole)
            words += len(tokens)
        print(f"{name}: {words} words", file=sys.stderr)

    lines = (units if args.lines != "pages" else []) + (pages if args.lines != "units" else [])
    with open(args.output, "w", encoding="utf-8", newline="\n") as f:
        f.writelines(write_line(line, args.pos) + "\n" for line in lines)
    print(f"{len(units)} units, {len(pages)} pages: {len(lines)} lines written", file=sys.stderr)


if __name__ == "__main__":
    main()
