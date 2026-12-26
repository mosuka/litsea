#!/usr/bin/env python3
"""Join sentences of a space-preserving TSV corpus, so that some lines hold
several sentences, the way running text does.

Context (issue #501): a treebank corpus has one sentence per line, so the
period that ends a sentence is nearly always at the end of a line, and a
period before a space is nearly always that of an abbreviation ("Mrs."). A
model trained on it leaves the period that ends a sentence inside a line in
the word before it ("I went home. She stayed." gives "home."). This script
appends a line to the one before it, with a space token between them, so the
corpus also shows a sentence end before a space.

A line is appended only to a line that ends with a sentence-final mark: a
last token that ends with . ? ! or the ellipsis character, or with the
full-width form of one of the first three. Closing quotation marks and
brackets after the mark are skipped. A no-break space between the mark and
the closing mark, as in typeset French, is not skipped, and nothing is
appended to such a line.

The input is the space-preserving TSV protocol of `corpus_udtreebank.sh -s`
(tokens joined by TAB, a space between words being a token of its own); with
--pos, tokens are "word/POS" (`-p -s`) and the word is the part before the
last "/". Run it after the scripts that rewrite single sentences
(`attach_punctuation.py`, `typeset_french.py`, `typeset_spanish.py`), and
after concatenating the treebanks if there are several.

--fraction is the probability that a line is appended, drawn from a
generator seeded with --seed, so the output is reproducible. The draws do
not depend on --pos, so the plain and the POS corpus of a treebank are joined
at the same lines. --max-sentences limits the input lines joined into one;
with --fraction 1 it turns a test split into lines of several sentences.

Usage: join_sentences.py [--pos] [--fraction F] [--seed N]
                         [--max-sentences K] <in> <out>
"""

import argparse
import random
import sys

FINAL = tuple(".?!…。！？")
CLOSING = set("\"'”’»)]」』）")
SPACE = " "


def surface(token, pos):
    """The surface of a token: the part before the last '/' with --pos."""
    if pos and "/" in token:
        return token.rsplit("/", 1)[0]
    return token


def ends_sentence(tokens, pos):
    """Whether the line ends with a sentence-final mark, maybe before closing
    quotation marks and brackets."""
    for token in reversed(tokens):
        word = surface(token, pos)
        if word not in CLOSING:
            return word.endswith(FINAL)
    return False


def join(lines, fraction, seed, max_sentences, pos):
    """Yield the lines, given and returned as lists of tokens, with some of
    them appended to the line before."""
    rng = random.Random(seed)
    current, sentences = None, 0
    for tokens in lines:
        # Drawn for every line, so that the draws depend on nothing else.
        selected = rng.random() < fraction
        if (
            selected
            and current is not None
            and (max_sentences is None or sentences < max_sentences)
            and ends_sentence(current, pos)
        ):
            current = current + [SPACE] + tokens
            sentences += 1
        else:
            if current is not None:
                yield current
            current, sentences = tokens, 1
    if current is not None:
        yield current


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="tokens are word/POS")
    parser.add_argument(
        "--fraction", type=float, default=1.0, help="probability that a line is appended"
    )
    parser.add_argument("--seed", type=int, default=0, help="seed of the line selection")
    parser.add_argument(
        "--max-sentences", type=int, help="most input lines in one output line (default: no limit)"
    )
    parser.add_argument("input")
    parser.add_argument("output")
    args = parser.parse_args()
    if not 0.0 <= args.fraction <= 1.0:
        sys.exit("--fraction must be in 0.0..=1.0")
    if args.max_sentences is not None and args.max_sentences < 1:
        sys.exit("--max-sentences must be at least 1")

    written = 0
    with open(args.input, encoding="utf-8") as src:
        lines = [line.rstrip("\n").split("\t") for line in src]
    with open(args.output, "w", encoding="utf-8") as dst:
        for tokens in join(lines, args.fraction, args.seed, args.max_sentences, args.pos):
            dst.write("\t".join(tokens) + "\n")
            written += 1
    print(f"{len(lines)} lines, {written} written", file=sys.stderr)


if __name__ == "__main__":
    main()
