#!/usr/bin/env python3
"""Rewrite a space-preserving TSV corpus of French in the typography of
typeset or word-processed text.

Context (issue #437): the UD French treebanks write every apostrophe as
U+0027 and every space as U+0020, also before : ; ! ? and inside guillemets
and numbers ("10 000"). Typeset French writes U+2019 for the apostrophe and
a no-break space at those places. A model trained only on the treebank text
never sees those characters, and its Word F1 on typeset text drops. This
script rewrites lines in one of these styles:

- curly: U+2019 for the apostrophe;
- nbsp: as curly, and U+00A0 for the space before : ; ! ? %, after « and
  before », and inside numbers (word processors);
- nnbsp: as nbsp, with U+202F before ; ! ? % and inside numbers (typeset
  text);
- tight: no space next to : ; ! ? and the guillemets (the space before %
  stays), and U+0027 for the apostrophe.

Only a token that is exactly one space is rewritten or removed, and the
apostrophes and spaces inside a word. The input is the space-preserving TSV
protocol of `corpus_udtreebank.sh -s` (tokens joined by TAB, a space
between words being a token of its own); with --pos, tokens are "word/POS"
(`-p -s`) and the word is the part before the last "/". The rewrite of a
line does not depend on its tags, so a corpus and its `-p` version give the
same text.

With --style, every line is rewritten in that style. With --fraction, each
line is rewritten with that probability, in the curly, nbsp or nnbsp style
with equal chance, drawn from a generator seeded with --seed, so the output
is reproducible. Lines not selected are copied unchanged.

Usage: typeset_french.py [--pos] (--style S | --fraction F [--seed N]) <in> <out>
"""

import argparse
import random
import re
import sys

STYLES = ("curly", "nbsp", "nnbsp", "tight")
MIXED = ("curly", "nbsp", "nnbsp")
# The no-break space of the nnbsp style before each mark (nbsp uses U+00A0
# for all of them).
BEFORE = {":": "\u00a0", ";": "\u202f", "!": "\u202f", "?": "\u202f", "%": "\u202f", "»": "\u00a0"}
SPACE = " "
NUMBER = re.compile(r"[\d ]+")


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
    out = []
    for i, token in enumerate(tokens):
        if token == SPACE:
            nxt = words[i + 1] if i + 1 < len(words) else ""
            prv = words[i - 1] if i else ""
            mark = BEFORE.get(nxt[:1]) if nxt else None
            if mark is None and prv == "«":
                mark = "\u00a0"
            if mark is None or style == "curly":
                out.append(token)
            elif style == "tight":
                if nxt[:1] == "%":
                    out.append(token)
            else:
                out.append("\u00a0" if style == "nbsp" else mark)
            continue
        word, tag = split(token, pos)
        if style != "tight":
            word = word.replace("'", "\u2019")
        if style in ("nbsp", "nnbsp") and NUMBER.fullmatch(word):
            word = word.replace(" ", "\u00a0" if style == "nbsp" else "\u202f")
        out.append(word + tag)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="tokens are word/POS")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--style", choices=STYLES, help="rewrite every line in this style")
    group.add_argument("--fraction", type=float, help="share of lines to rewrite in a mixed style")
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
                style = rng.choice(MIXED)
            new = rewrite(tokens, style, args.pos) if style else tokens
            lines += 1
            rewritten += new != tokens
            dst.write("\t".join(new) + "\n")
    print(f"{lines} lines, {rewritten} rewritten", file=sys.stderr)


if __name__ == "__main__":
    main()
