#!/usr/bin/env python3
"""Add sentences with common titles and initials to a space-preserving TSV
corpus, made from its own sentences.

Context (issue #501): a model trained on lines of several sentences
(`join_sentences.py`) cuts a period before a space unless the training corpus
shows that the word before it is an abbreviation. The treebanks have "Mr."
and "Dr." but rarely or never "Prof." or "Mrs.", or "Sra." in Spanish. For
each abbreviation of ABBREVIATIONS, this script adds --copies copies of
sentences that have a frequent one before a capitalized word ("Mr. Smith"),
with the abbreviation replaced and the word after it taken from another
sentence ("Prof. Jones"). Every other copy starts at the abbreviation.

A model sees three characters before the period, so these copies alone teach
it to leave the period of "It was made of. She" in its word as well. For each
of them the script therefore adds a sentence cut after a word that looks like
the abbreviation ("of", "proof"; for one that ends in a capital letter, words
such as "TV" and "I"), a period, and another sentence. An abbreviation whose
last three letters are those of common words cannot be told from them and is
not in the table: "Mlle." ("belle."), "Srta." ("puerta.", "aberta."), "Sres." ("tres."),
"dra." ("pedra.").

The choices come from a generator seeded with --seed. The additions are spread
over the corpus, whose own lines are unchanged and in the same order.

The input is the space-preserving TSV protocol of `corpus_udtreebank.sh -s`;
with --pos, tokens are "word/POS" (`-p -s`), and the abbreviation gets the tag
of the table. The choice does not depend on --pos. Run it after the scripts
that rewrite single sentences and before `join_sentences.py`.

Usage: add_abbreviations.py [--pos] [--copies N] [--seed N] -l LANG <in> <out>
"""

import argparse
import random
import sys

INITIALS = [f"{c}." for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"]

# Per language: (the frequent abbreviations to replace, the ones to add, their tag).
ABBREVIATIONS = {
    "english": [
        (
            ["Mr.", "Dr."],
            "Mr. Mrs. Ms. Dr. Prof. Capt. Sgt. Gen. Sen. Rep. Rev. Lt. Col. Maj. Gov. Hon.".split(),
            "PROPN",
        ),
        # Without "I.", which also ends sentences.
        (INITIALS, [c for c in INITIALS if c != "I."], "PROPN"),
        (["a.m.", "p.m."], ["a.m.", "p.m."], "NOUN"),
    ],
    "french": [
        (["M.", "Dr."], "M. Mme. MM. Dr. Pr.".split(), "NOUN"),
        (INITIALS, [c for c in INITIALS if c != "M."], "PROPN"),
    ],
    "spanish": [
        (["Sr.", "Dr."], "Sr. Sra. Dr. Dra. Dña. Prof. Lic. Ing.".split(), "NOUN"),
    ],
    "portuguese": [
        (
            ["Sr.", "Dr."],
            "Sr. Sra. Srs. Dr. Dra. Prof. Profa. Eng. Exmo. "
            "Dep. Sen. Gov. Gen. Cel. Cap. Des. Min. Pe. "
            "sr. sra. srs. dr. prof.".split(),
            "NOUN",
        ),
        (INITIALS, INITIALS, "PROPN"),
    ],
    "vietnamese": [(["TP.", "tp."], "TS. ThS. GS. PGS. BS. KS. LS.".split(), "NOUN")],
}


def surface(token, pos):
    """The surface of a token: the part before the last '/' with --pos."""
    if pos and "/" in token:
        return token.rsplit("/", 1)[0]
    return token


def positions(words, wanted):
    """The indexes of the words in `wanted` before a space and a capitalized word."""
    return [
        i
        for i in range(len(words) - 2)
        if words[i] in wanted and words[i + 1].isspace() and words[i + 2][:1].isupper()
    ]


def name_positions(words):
    """The indexes of the capitalized words after a space and a lowercase word."""
    return [
        i
        for i in range(2, len(words))
        if words[i][:1].isupper()
        and len(words[i]) > 2
        and words[i].isalpha()
        and words[i - 1].isspace()
        and words[i - 2].isalpha()
        and words[i - 2].islower()
    ]


def looks_like(word, abbreviation):
    """Whether a word before a sentence-final period looks like the
    abbreviation: the same last two letters, or, after a capital letter, any
    word that ends in one."""
    stem = abbreviation[:-1]
    if stem[-1].isupper():
        return word[-1:].isupper() and (len(word) > 1 or word == "I")
    return word != stem and word[-1:].isalpha() and word[-2:] == stem[-2:]


def additions(lines, groups, copies, seed, pos):
    """Yield the added lines, as lists of tokens."""
    rng = random.Random(seed)
    surfaces = [[surface(t, pos) for t in tokens] for tokens in lines]
    names = [(n, i) for n, words in enumerate(surfaces) for i in name_positions(words)]
    periods = [n for n, words in enumerate(surfaces) if words[-1] == "." and len(words) > 1]
    starts = [n for n in periods if surfaces[n][0][:1].isupper()]
    for carriers, targets, tag in groups:
        carriers = set(carriers)
        found = [(n, i) for n, words in enumerate(surfaces) for i in positions(words, carriers)]
        if not found or not names:
            sys.exit(f"no sentence with {' or '.join(sorted(carriers))} before a name")
        for target in targets:
            token = f"{target}/{tag}" if pos else target
            alike = {}
            for n, words in enumerate(surfaces):
                for i, word in enumerate(words[:-1]):
                    if i and words[i + 1].isspace() and looks_like(word, target):
                        alike.setdefault(word, []).append((n, i))
            for copy in range(copies):
                line, index = rng.choice(found)
                other, at = rng.choice(names)
                tokens = list(lines[line])
                tokens[index] = token
                tokens[index + 2] = lines[other][at]
                yield tokens[index:] if copy % 2 else tokens
            for _ in range(copies if alike else 0):
                line, index = rng.choice(alike[rng.choice(sorted(alike))])
                end, after = lines[rng.choice(periods)][-1], lines[rng.choice(starts)]
                yield lines[line][: index + 1] + [end, lines[line][index + 1]] + after


def spread(lines, added, seed):
    """The lines with the added ones inserted at random places. Training reads
    the corpus in order and averages the weights over it, so most of what a
    block at the end teaches would be averaged away."""
    rng = random.Random(seed)
    places = sorted(rng.randrange(len(lines) + 1) for _ in added)
    result, start = [], 0
    for place, tokens in zip(places, rng.sample(added, len(added))):
        result += lines[start:place]
        result.append(tokens)
        start = place
    return result + lines[start:]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="tokens are word/POS")
    parser.add_argument("-l", "--language", required=True, choices=sorted(ABBREVIATIONS))
    parser.add_argument(
        "--copies", type=int, default=10, help="sentences to add for each abbreviation"
    )
    parser.add_argument("--seed", type=int, default=0, help="seed of the sentence selection")
    parser.add_argument("input")
    parser.add_argument("output")
    args = parser.parse_args()
    if args.copies < 0:
        sys.exit("--copies must not be negative")

    with open(args.input, encoding="utf-8") as src:
        lines = [line.rstrip("\n").split("\t") for line in src]
    added = list(
        additions(lines, ABBREVIATIONS[args.language], args.copies, args.seed, args.pos)
    )
    with open(args.output, "w", encoding="utf-8") as dst:
        for tokens in spread(lines, added, args.seed):
            dst.write("\t".join(tokens) + "\n")
    print(f"{len(lines)} lines, {len(added)} added", file=sys.stderr)


if __name__ == "__main__":
    main()
