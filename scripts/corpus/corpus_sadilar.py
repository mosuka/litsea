#!/usr/bin/env python3
"""Turn the Afrikaans corpus of the SADiLaR-IV project into a tagged corpus
(issue #422).

The corpus (https://hdl.handle.net/20.500.12185/714, CC BY 4.0) has sentences
of curriculum documents, magazines, news, novels and doctoral theses, cut into
words and tagged with a tag set of its own. It trains the tagger of
corpus_afrikaans.py. No model of litsea is trained on it, and its text is not in
the repository. scripts/corpus/download_sadilar.sh fetches it.

- The words get the tags that UD Afrikaans-AfriBooms, as `litsea corpus convert
  -l afrikaans` writes it, gives the same words in most places.
- The corpus does not say where its texts have spaces. They are put around each
  word but for the marks, which are set as usual.
- A sentence with a contraction of two words that has no tag in UD (metmekaar) is
  left out.

The corpus written has one sentence per line: the words with a TAB between two,
`word/UPOS`, and a space of the text as a word without a tag.

Usage: corpus_sadilar.py [--held-out DIR] <directory of the corpus> <out.tsv>
"""

import argparse
import re
import sys
from pathlib import Path

from wikipedia import write_corpus

PARTS = ("caps", "magazines", "news", "novels", "phd")

# The UPOS tag of a tag of the corpus.
TAGS = {
    "adv_pron": "PRON",
    "adv_rel": "PRON",
    "art_def": "DET",
    "art_indef": "DET",
    "art_neg": "NUM",
    "cconj": "CCONJ",
    "intj": "INTJ",
    "noun_prop": "PROPN",
    "num_carddef": "NUM",
    "num_cardindef": "DET",
    "num_fract": "NUM",
    "num_orddef": "ADJ",
    "num_ordindef": "ADJ",
    "part_comp": "PART",
    "part_conj": "SCONJ",
    "part_gen": "PART",
    "part_infin": "PART",
    "part_lk": "CCONJ",
    "part_neg": "PART",
    "part_part": "DET",
    "part_rel": "PRON",
    "part_sim": "ADV",
    "part_verb": "ADV",
    "pron_dem": "DET",
    "punct": "PUNCT",
    "sconj": "SCONJ",
    "sym": "SYM",
    "verb_auxmod": "AUX",
    "verb_auxtmp": "AUX",
    "verb_auxvoice": "AUX",
    "x_cntrct": "AUX",
    "x_encl": "AUX",
    "x_other": "X",
    "x_xthere": "PRON",
}
# That of the other tags, by what is before the underscore.
KINDS = {
    "adj": "ADJ",
    "adp": "ADP",
    "adv": "ADV",
    "noun": "NOUN",
    "pron": "PRON",
    "verb": "VERB",
}
# Words that the treebank gives another tag, whatever theirs is here.
WORDS = {
    "as": "SCONJ",
    "soos": "SCONJ",
    "geen": "NUM",
    "albei": "NUM",
    "beide": "NUM",
    "laaste": "DET",
    "/": "SYM",
}
# The same for words with one of the tags only.
TAGGED_WORDS = {
    ("om", "sconj"): "ADP",
    ("toe", "sconj"): "ADV",
    ("van", "part_part"): "ADP",
    ("aantal", "num_cardindef"): "NOUN",
    ("een", "pron_indef"): "NUM",
    ("gaan", "verb_auxmod"): "VERB",
    ("wanneer", "adv_rel"): "ADV",
}
TAGGED_WORDS |= {
    (word, "pron_indef"): "DET"
    for word in "al alle baie enkele meer meeste min minder paar party sommige talle".split()
}
# The words inside a name all have the tag of the name here (Dag van die
# Arbeid). The small ones keep their own.
IN_NAMES = {
    "brief": "NOUN",
    "departement": "NOUN",
    "die": "DET",
    "drie": "NUM",
    "drieuur": "NOUN",
    "eenuur": "NOUN",
    "en": "CCONJ",
    "hulle": "PRON",
    "in": "ADP",
    "is": "AUX",
    "jaarkompetisie": "NOUN",
    "jou": "PRON",
    "na": "ADP",
    "oor": "ADP",
    "op": "ADP",
    "seweuur": "NOUN",
    "twintig": "NUM",
    "vakansie": "NOUN",
    "van": "ADP",
    "verlang": "VERB",
    "vir": "ADP",
    "vyf": "NUM",
    "wei": "ADV",
    "wel": "ADV",
}
# What follows the `van` of a family name (van der Merwe).
AFTER_VAN = ("de", "den", "der", "Deventer", "Rensburg")
# Contractions with a verb: dis is `dit is`, hy't is `hy het`.
WITH_VERB = ("dis", "dís", "hy't")

NUMBER = re.compile(r"[-+±]?\d[\d.,:–/h-]*")
ORDINAL = re.compile(r"\d+(?:ste|de|e)")


def sentences_of(path):
    """Returns the sentences of a file: lists of (word, tag)."""
    sentences = []
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        if line.startswith("<LINE"):
            sentences.append([])
        elif line.strip():
            word, tag = line.split("\t")
            sentences[-1].append((word, tag.strip()))
    return sentences


def mend(sentence):
    """Cuts the bracket off a number (1.2.1)), joins a number with its percent
    sign, and writes the ligatures of the fonts as letters."""
    words = []
    for word, tag in sentence:
        if re.fullmatch(r"[^(]*\d\)", word):
            words += [(word[:-1], tag), (")", "punct")]
        elif word == "%" and words and words[-1][0][-1].isdigit():
            words[-1] = (words[-1][0] + "%", "sym")
        else:
            words.append((word.replace("\ufb01", "fi").replace("\ufb02", "fl"), tag))
    return words


def upos(word, tag, following):
    """Returns the UPOS tag of a word, by its tag and the word after it."""
    lower = word.lower()
    if tag != "punct" and NUMBER.fullmatch(word):
        return "NUM"
    if ORDINAL.fullmatch(word):
        return "ADJ"
    if tag == "noun_prop":
        if word[0].islower() and not (lower == "van" and following in AFTER_VAN):
            return IN_NAMES.get(lower, "PROPN")
        return "PROPN"
    if lower in ("is", "was", "wees", "gewees") and tag.startswith("verb"):
        return "AUX"
    if lower in WORDS:
        return WORDS[lower]
    if (lower, tag) in TAGGED_WORDS:
        return TAGGED_WORDS[lower, tag]
    return TAGS.get(tag) or KINDS[tag.split("_")[0]]


def spaces_after(words):
    """Says of each word whether the text has a space after it."""
    after = [True] * len(words)
    is_open = {'"': False, "'": False}
    for i, word in enumerate(words):
        before = word in (".", ",", ";", ":", "?", "!", ")", "]", "...", "/", "\\", "_")
        if word in is_open:
            # The first quotation mark opens, the next one closes.
            before = is_open[word]
            is_open[word] = not before
            after[i] = before
        elif word in ("(", "[", "/", "\\", "_"):
            after[i] = False
        if before and i:
            after[i - 1] = False
    after[-1] = False
    return after


def line_of(sentence):
    """Returns the line of a sentence, as write_corpus takes it, or None to leave
    it out."""
    if any(tag == "x_cntrct" and word.lower() not in WITH_VERB for word, tag in sentence):
        return None
    sentence = mend(sentence)
    words = [word for word, _ in sentence]
    line = []
    for (word, tag), following, space in zip(sentence, words[1:] + [""], spaces_after(words)):
        line.append((word, upos(word, tag, following)))
        if space:
            line.append((" ", None))
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument(
        "--held-out",
        type=Path,
        help="a directory for the last tenth of each part, which is left out of the corpus",
    )
    parser.add_argument("directory", type=Path, help="what download_sadilar.sh fetched")
    parser.add_argument("output", type=Path, help="where to write the corpus")
    args = parser.parse_args()

    corpus = []
    for part in PARTS:
        sentences = sentences_of(args.directory / f"{part}.txt")
        lines = [line for line in map(line_of, sentences) if line]
        kept = len(lines) * 9 // 10 if args.held_out else len(lines)
        corpus += lines[:kept]
        if args.held_out:
            args.held_out.mkdir(parents=True, exist_ok=True)
            write_corpus(args.held_out / f"{part}.tsv", lines[kept:])
        print(
            f"{part}: {len(sentences)} sentences, {len(sentences) - len(lines)} left out, "
            f"{len(lines) - kept} held out",
            file=sys.stderr,
        )
    write_corpus(args.output, corpus)


if __name__ == "__main__":
    main()
