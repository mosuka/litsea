#!/usr/bin/env python3
"""Attach punctuation to the neighboring word in a space-preserving TSV
corpus, the way running text writes it.

Context (issue #333): UD_Vietnamese-VTB writes its text tokenized, with a
space on both sides of every punctuation mark ("... hôm nay ."), and has no
SpaceAfter=No. A model trained on it never sees a boundary without a space,
so it never splits "nay." in running text. This script removes the space
token before a closing mark and after an opening mark, so the corpus also
shows those boundaries:

- closing marks , . : ; ? ! ... ) lose the space token before them;
- the opening mark ( loses the space token after it;
- straight double quotes alternate between opening and closing within a
  line (the first opens); a line with an odd number of them keeps its
  quotes as they are, since which one is unpaired is unknown.

Only a token that is exactly one space is removed. The input is the
space-preserving TSV protocol of `corpus_udtreebank.sh -s` (tokens joined by
TAB, a space between words being a token of its own); with --pos, tokens are
"word/POS" (`-p -s`) and the mark is the part before the last "/".

--fraction selects which lines are rewritten: each line is rewritten with
that probability, drawn from a generator seeded with --seed, so the output
is reproducible. Lines not selected are copied unchanged. Training on a
corpus where only part of the lines are rewritten keeps the instances of
the other gaps at their original count (a full second copy would double
them, the same as doubling the epochs).

Usage: attach_punctuation.py [--pos] [--fraction F] [--seed N] <in> <out>
"""

import argparse
import random
import sys

CLOSING = {",", ".", ":", ";", "?", "!", "...", ")"}
OPENING = {"("}
QUOTE = '"'
SPACE = " "


def surface(token, pos):
    """The surface of a token: the part before the last '/' with --pos."""
    if pos and "/" in token:
        return token.rsplit("/", 1)[0]
    return token


def attach(tokens, pos):
    """Return the tokens of one line with the punctuation attached."""
    surfaces = [surface(t, pos) for t in tokens]
    quotes = [i for i, s in enumerate(surfaces) if s == QUOTE]
    opening_quotes = set()
    closing_quotes = set()
    if len(quotes) % 2 == 0:
        opening_quotes = set(quotes[0::2])
        closing_quotes = set(quotes[1::2])
    drop = set()
    for i, s in enumerate(surfaces):
        if s in CLOSING or i in closing_quotes:
            if i > 0 and tokens[i - 1] == SPACE:
                drop.add(i - 1)
        if s in OPENING or i in opening_quotes:
            if i + 1 < len(tokens) and tokens[i + 1] == SPACE:
                drop.add(i + 1)
    return [t for i, t in enumerate(tokens) if i not in drop]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="tokens are word/POS")
    parser.add_argument("--fraction", type=float, default=1.0, help="share of lines to rewrite")
    parser.add_argument("--seed", type=int, default=0, help="seed of the line selection")
    parser.add_argument("input")
    parser.add_argument("output")
    args = parser.parse_args()
    if not 0.0 <= args.fraction <= 1.0:
        sys.exit("--fraction must be in 0.0..=1.0")

    rng = random.Random(args.seed)
    lines = rewritten = 0
    with open(args.input, encoding="utf-8") as src, open(args.output, "w", encoding="utf-8") as dst:
        for line in src:
            line = line.rstrip("\n")
            lines += 1
            if rng.random() < args.fraction:
                tokens = line.split("\t")
                new = attach(tokens, args.pos)
                if len(new) != len(tokens):
                    rewritten += 1
                line = "\t".join(new)
            dst.write(line + "\n")
    print(f"{lines} lines, {rewritten} rewritten", file=sys.stderr)


if __name__ == "__main__":
    main()
