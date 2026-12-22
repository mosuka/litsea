#!/usr/bin/env python3
"""Build a space-preserving TSV corpus for Lao from HVULao_NLP (issue #388).

HVULao_NLP (https://github.com/HaHVU/HVULao_NLP, fetched by
`download_hvulao.sh`) gives each split three files: the raw sentences, the
same sentences segmented into words (words separated by spaces), and the
words with POS tags (JSON). The segmented file has the word boundaries but
not the spaces of the text; the raw file has the spaces, but its lines are
not always in step with the segmented ones (a few raw lines are missing or
repeated) and its spelling is sometimes the uncorrected one.

For each segmented line, this script finds the raw line with the same text
(ignoring spaces) nearest to it, or else the most similar raw line within
8 lines of where the previous match puts it (difflib ratio at least 0.8),
aligns the two character by character, and copies a raw space onto the
segmented text wherever the characters on both sides of it match. A line
with no such raw line is left out, since where its spaces go is unknown.

Output: the space-preserving TSV protocol of `corpus_udtreebank.sh -s`, one
sentence per line, tokens joined by TAB, a space between two words being a
token of its own. A raw space inside a word is kept in the word token, as
spaces inside Vietnamese words are; an underscore inside a segmented word
stands for such a space too (names written with spaces) and becomes one.

With --pos, each line is paired with the JSON sentence that has the same
words, and every word token is written as "word/UPOS", a space token
without a suffix. Lines without a JSON sentence are left out. HVULao_NLP's
28 tags are mapped to UPOS by TAG_TO_UPOS, and the few words a tag does not
map as a whole by WORD_TO_UPOS; the mapping follows the UPOS that UD
Thai-TUD gives the Thai cognates of the Lao function words (relative ที่
PRON, negative ไม่ ADV, ก็ ADV, การ and ความ NOUN, พวก NOUN, นี้ and นั้น
DET).

The counts of lines written and left out go to standard error.

Usage: corpus_hvulao.py [--pos] [--split train|test] <HVULao_NLP dir> <out.tsv>
"""

import argparse
import collections
import difflib
import json
import sys
from pathlib import Path

# The files of each split, relative to the HVULao_NLP directory:
# (segmented, raw, POS-tagged JSON).
FILES = {
    "train": (
        "Datatrain10k/10ksegmented.txt",
        "Datatrain10k/10korinsentecces.txt",
        "Datatrain10k/10kcorpustag.json",
    ),
    "test": (
        "Datatest1k/testsegsent_1000.txt",
        "Datatest1k/testorgin1000.txt",
        "Datatest1k/testtag1k.json",
    ),
}

# How far from the expected raw line a similar line is looked for, and how
# similar (difflib ratio) it must be.
WINDOW = 8
MIN_RATIO = 0.8

# Characters of the raw text with no counterpart in the segmented text.
IGNORED = {"\u200b", "\ufeff"}

SPACE = " "

TAG_TO_UPOS = {
    "N": "NOUN",
    "FIX": "NOUN",  # ການ, ຄວາມ: nominalizers
    "CLF": "NOUN",
    "TTL": "NOUN",
    "V": "VERB",
    "PVA": "VERB",  # ໃຫ້
    "ADJ": "ADJ",
    "DAQ": "ADJ",
    "ADV": "ADV",
    "NEG": "ADV",
    "IAC": "ADV",  # ກໍ່
    "DBQ": "ADV",
    "IAQ": "ADV",
    "IBQ": "ADV",
    "PRE": "ADP",
    "COJ": "SCONJ",
    "REL": "PRON",
    "PRS": "PRON",
    "NTR": "PRON",
    "PRA": "AUX",
    "DMN": "DET",
    "DAN": "DET",
    "NUM": "NUM",
    "CNM": "NUM",
    "ONM": "NUM",
    "PRN": "PROPN",
    "PUNCT": "PUNCT",
    "NEL": "PART",
}

WORD_TO_UPOS = {
    ("COJ", "ແລະ"): "CCONJ",
    ("COJ", "ແຕ່"): "CCONJ",
    ("COJ", "ຫຼື"): "CCONJ",
    ("COJ", "ຫລື"): "CCONJ",
    ("CLF", "ພວກເຮົາ"): "PRON",
    ("CLF", "ພວກເຂົາ"): "PRON",
    ("CLF", "ພວກມັນ"): "PRON",
    ("NTR", "ບໍ"): "PART",
    ("NTR", "ແນວໃດ"): "ADV",
    ("NTR", "ເປັນຫຍັງ"): "ADV",
}


def read_lines(path):
    """Returns the lines of a text file, without a BOM or line ends."""
    text = path.read_text(encoding="utf-8").lstrip("\ufeff")
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    return [line.rstrip("\r") for line in lines]


def raw_chars(line):
    """Returns the characters of a raw line without spaces, and per
    character whether a space follows it."""
    chars, space_after = [], []
    for ch in line.strip():
        if ch in IGNORED:
            continue
        if ch.isspace():
            if space_after:
                space_after[-1] = True
            continue
        chars.append(ch)
        space_after.append(False)
    return "".join(chars), space_after


def find_raw_line(seg_text, j, offset, raw, by_text):
    """Returns the index of the raw line for segmented line j, or None.

    The raw line with the same text nearest to where `offset` puts line j
    wins; else the most similar raw line within WINDOW lines of there, if
    its ratio is at least MIN_RATIO.
    """
    expected = j + offset
    if seg_text in by_text:
        return min(by_text[seg_text], key=lambda i: abs(i - expected))
    best = None
    for i in range(expected - WINDOW, expected + WINDOW + 1):
        if not 0 <= i < len(raw):
            continue
        sm = difflib.SequenceMatcher(None, raw[i][0], seg_text, autojunk=False)
        if sm.real_quick_ratio() < MIN_RATIO or sm.quick_ratio() < MIN_RATIO:
            continue
        ratio = sm.ratio()
        if best is None or ratio > best[0]:
            best = (ratio, i)
    if best is None or best[0] < MIN_RATIO:
        return None
    return best[1]


def copy_spaces(raw_line, seg_text):
    """Returns per character of seg_text whether the raw line has a space
    after it, over the characters the two texts share."""
    text, space_after = raw_line
    seg_space = [False] * len(seg_text)
    sm = difflib.SequenceMatcher(None, text, seg_text, autojunk=False)
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag != "equal":
            continue
        for k in range(i2 - i1):
            # A space after the last character of a matching block counts
            # only if the next characters match as well; the block ends at
            # an edit otherwise, and the space may belong to it.
            if k == i2 - i1 - 1 and i2 < len(text) and j2 < len(seg_text):
                if sm.find_longest_match(i2, i2 + 1, j2, j2 + 1).size == 0:
                    continue
            seg_space[j1 + k] = space_after[i1 + k]
    return seg_space


def tokens_of(words, seg_space):
    """Returns the tokens of a line: the words, with their inner spaces,
    and a space token between two words where the raw text has one."""
    tokens = []
    pos = 0
    for n, word in enumerate(words):
        chars = word.replace(SPACE, "")
        # Positions followed by a space of the word itself (an underscore).
        own = set()
        end = pos
        for part in word.split(SPACE)[:-1]:
            end += len(part)
            own.add(end - 1)
        tokens.append(
            "".join(
                ch
                + (SPACE if k < len(chars) - 1 and (pos + k in own or seg_space[pos + k]) else "")
                for k, ch in enumerate(chars)
            )
        )
        pos += len(chars)
        if n < len(words) - 1 and seg_space[pos - 1]:
            tokens.append(SPACE)
    return tokens


def tag_tokens(tokens, tagged):
    """Returns the tokens with "/UPOS" appended to every word token."""
    words = iter(tagged)
    out = []
    for token in tokens:
        if token == SPACE:
            out.append(token)
            continue
        word, tag = next(words)
        upos = WORD_TO_UPOS.get((tag, word), TAG_TO_UPOS.get(tag))
        if upos is None:
            sys.exit(f"Error: HVULao_NLP tag without a UPOS: {tag}")
        out.append(f"{token}/{upos}")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--pos", action="store_true", help="write word/UPOS tokens")
    parser.add_argument("--split", choices=sorted(FILES), default="train")
    parser.add_argument("hvulao_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()

    seg_name, raw_name, json_name = FILES[args.split]
    seg = read_lines(args.hvulao_dir / seg_name)
    raw = [raw_chars(line) for line in read_lines(args.hvulao_dir / raw_name)]
    by_text = collections.defaultdict(list)
    for i, (text, _) in enumerate(raw):
        by_text[text].append(i)

    by_words = collections.defaultdict(list)
    if args.pos:
        sentences = json.loads((args.hvulao_dir / json_name).read_text(encoding="utf-8"))
        for sentence in sentences:
            key = tuple(t["word"].replace("_", "") for t in sentence)
            by_words[key].append([(t["word"], t["label"]) for t in sentence])

    counts = collections.Counter()
    out = []
    offset = 0
    for j, line in enumerate(seg):
        words = [w.replace("_", SPACE) for w in line.split()]
        seg_text = "".join(w.replace(SPACE, "") for w in words)
        i = find_raw_line(seg_text, j, offset, raw, by_text)
        if i is None:
            counts["left out: no raw line"] += 1
            continue
        offset = i - j
        tokens = tokens_of(words, copy_spaces(raw[i], seg_text))
        if args.pos:
            tagged = by_words.get(tuple(w.replace(SPACE, "") for w in words))
            if not tagged:
                counts["left out: no JSON sentence"] += 1
                continue
            tokens = tag_tokens(tokens, tagged[0])
        out.append("\t".join(tokens))
        counts["written"] += 1

    with open(args.output, "w", encoding="utf-8") as f:
        f.writelines(line + "\n" for line in out)
    print(
        f"{args.split}: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())),
        file=sys.stderr,
    )


if __name__ == "__main__":
    main()
