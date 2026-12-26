#!/usr/bin/env python3
"""Rewrite a space-preserving TSV corpus of Spanish in the typography of
typeset or word-processed text.

Context (issue #474): UD Spanish-AnCora writes every quotation mark as
U+0022, a dash as a hyphen, an ellipsis as three periods, a percentage
without a space ("40%") and thousands with a period ("19.100"). Spanish text
elsewhere has guillemets or curly quotation marks, the em dash (raya), "…",
and a space in "40 %" and "19 100", often a no-break one. A model trained
only on the treebank text never sees those characters, and its scores on
such text drop. This script rewrites lines in one of these styles:

- curly: “ ” for the quotation marks, and U+0020 before % and between the
  digit groups of a number;
- angle: « » for the quotation marks, and U+00A0 at those places;
- thin: as angle, with U+202F at those places.

All three write U+2019 for the apostrophe, U+2026 for "..." and U+2014 for a
hyphen that stands next to a space. A number is regrouped only if it has five
digits or more and a period before each group of three ("1.500" is left
alone). A quotation mark opens if there is a space, the start of the line or
an opening mark before it and neither a space nor a closing mark after it,
and closes in the opposite case; if its neighbors do not tell, it opens when
the last one closed.

The input is the space-preserving TSV protocol of `corpus_udtreebank.sh -s`
(tokens joined by TAB, a space between words being a token of its own); with
--pos, tokens are "word/POS" (`-p -s`) and the word is the part before the
last "/". The rewrite of a line does not depend on its tags, so a corpus and
its `-p` version give the same text.

With --style, every line is rewritten in that style. With --fraction, each
line is rewritten with that probability, in one of the three styles with
equal chance, drawn from a generator seeded with --seed, so the output is
reproducible. Lines not selected are copied unchanged.

Usage: typeset_spanish.py [--pos] (--style S | --fraction F [--seed N]) <in> <out>
"""

import argparse
import random
import re
import sys

STYLES = ("curly", "angle", "thin")
QUOTES = {"curly": ("\u201c", "\u201d"), "angle": ("\u00ab", "\u00bb"), "thin": ("\u00ab", "\u00bb")}
# The space before % and between the digit groups of a number.
NUMBER_SPACE = {"curly": " ", "angle": "\u00a0", "thin": "\u202f"}
SPACE = " "
THOUSANDS = re.compile(r"\d{2,3}(?:\.\d{3})+|\d(?:\.\d{3}){2,}")
# What stands before an opening quotation mark, and after a closing one,
# without a space.
BEFORE_OPENING = ("(", "¿", "¡", "-")
AFTER_CLOSING = (".", ",", ";", ":", "…", ")", "?", "!")


def split(token, pos):
    """Split a token into its word and its "/POS" suffix ("" without one)."""
    if pos:
        k = token.rfind("/")
        if k > 0:
            return token[:k], token[k:]
    return token, ""


def rewrite(tokens, style, pos):
    """Return the tokens of one line rewritten in the style."""
    words = [split(t, pos)[0] for t in tokens]
    number_space = NUMBER_SPACE[style]
    out = []
    quote_open = False
    for i, token in enumerate(tokens):
        before = words[i - 1] if i else SPACE
        after = words[i + 1] if i + 1 < len(words) else SPACE
        if token == SPACE:
            out.append(number_space if after == "%" else token)
            continue
        word, tag = split(token, pos)
        if word == '"':
            starts = before == SPACE or before in BEFORE_OPENING
            ends = after == SPACE or after.startswith(AFTER_CLOSING)
            quote_open = starts if starts != ends else not quote_open
            word = QUOTES[style][0 if quote_open else 1]
        elif word == "...":
            word = "\u2026"
        elif word == "-" and SPACE in (before, after):
            word = "\u2014"
        elif word == "%" and before[-1].isdigit():
            out.append(number_space)
        elif THOUSANDS.fullmatch(word):
            word = word.replace(".", number_space)
        else:
            word = word.replace("'", "\u2019")
        out.append(word + tag)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="tokens are word/POS")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--style", choices=STYLES, help="rewrite every line in this style")
    group.add_argument("--fraction", type=float, help="share of lines to rewrite in a style drawn at random")
    parser.add_argument("--seed", type=int, default=0, help="seed of the line and style selection")
    parser.add_argument("input")
    parser.add_argument("output")
    args = parser.parse_args()
    if args.fraction is not None and not 0.0 <= args.fraction <= 1.0:
        sys.exit("--fraction must be in 0.0..=1.0")

    rng = random.Random(args.seed)
    lines = rewritten = 0
    with open(args.input, encoding="utf-8") as src, open(args.output, "w", encoding="utf-8") as dst:
        for line in src:
            tokens = line.rstrip("\n").split("\t")
            style = args.style
            if style is None and rng.random() < args.fraction:
                style = rng.choice(STYLES)
            new = rewrite(tokens, style, args.pos) if style else tokens
            lines += 1
            rewritten += new != tokens
            dst.write("\t".join(new) + "\n")
    print(f"{lines} lines, {rewritten} rewritten", file=sys.stderr)


if __name__ == "__main__":
    main()
