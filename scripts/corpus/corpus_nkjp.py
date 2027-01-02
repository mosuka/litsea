#!/usr/bin/env python3
"""Turn NKJP1M-SGJP into a tagged corpus of Polish (issue #464).

NKJP1M is the part of the National Corpus of Polish that was tagged by hand: 3,889
samples of books, newspapers, magazines, speech and the web. NKJP1M-SGJP
(https://zil.ipipan.waw.pl/NKJP1M-SGJP, CC BY 4.0) is its maintained version, with
the tags of the SGJP dictionary. scripts/corpus/download_nkjp.sh fetches it. Its
text is not in the repository.

- The words get the tags that UD Polish-PUD gives the same words in most places.
- The endings of a verb and `by` are words of their own, as in the corpus and in UD:
  zrobił|em, był|by. Other parts of a word that the corpus cuts off are not:
  doń, cóż.
- Three periods in a row are one word.
- A paragraph is left out if it has two words without the space between them, a
  bracket inside a word, or what can be an e-mail address or a telephone number.

The corpus written has one paragraph per line: the words with a TAB between two,
`word/UPOS`, and a space of the text as a word without a tag.

One text of 20 is not in the corpus, to measure a model on. Another one is left
out with --dev, to choose settings.

Usage: corpus_nkjp.py [--test TSV] [--dev TSV] <archive> <out.tsv>
"""

import argparse
import io
import re
import sys
import tarfile
from collections import Counter, defaultdict, namedtuple
from pathlib import Path

from wikipedia import CONTACT, write_corpus

# Telephone numbers as they are written in Poland, which CONTACT does not have: seven
# digits in groups (625-33-28, 0-22-33-44), and four digits or more that come soon
# after `tel.`, `telefon`, `fax` or `infolinia`.
TELEPHONE = re.compile(
    r"(?<!\d)(?:\d{3}|\d-\d\d)[ -]\d\d[ -]\d\d(?!\d)"
    r"|\b(?:tel\b|(?:telefon|fax|faks|infolini)\w*)\D{0,25}\d(?:[ ()-]*\d){3}",
    re.I,
)

# A word of the corpus. `kind` is the first part of the tag, and `joined` says that
# the text has no space before the word.
Word = namedtuple("Word", "form lemma tag kind joined")

# The UPOS tag for the first part of a tag of SGJP. That of the others depends on
# the word.
TAGS = {
    "adja": "ADJ",
    "adjc": "ADJ",
    "adjp": "ADJ",
    "adv": "ADV",
    "aglt": "AUX",
    "bedzie": "VERB",
    "comp": "SCONJ",
    "conj": "CCONJ",
    "dig": "NUM",
    "fin": "VERB",
    "frag": "X",
    "ign": "X",
    "imps": "VERB",
    "impt": "VERB",
    "inf": "VERB",
    "interj": "INTJ",
    "interp": "PUNCT",
    "numcomp": "NUM",
    "pact": "ADJ",
    "pacta": "ADV",
    "pant": "VERB",
    "pcon": "VERB",
    "ppas": "ADJ",
    "ppron12": "PRON",
    "ppron3": "PRON",
    "praet": "VERB",
    "pred": "VERB",
    "prep": "ADP",
    "romandig": "ADJ",
    "siebie": "PRON",
    "sym": "SYM",
    "winien": "VERB",
    "xxs": "X",
    "xxx": "X",
}
# Nouns that are pronouns in UD.
PRONOUNS = set(
    "co cokolwiek cokolwiekbądź coś kto ktokolwiek ktoś nic nikt niktogo to wszyscy wszystko".split()
)
# Adjectives that are determiners in UD.
DETERMINERS = set(
    "czyj czyjś jaki jakikolwiek jakiś każdy który którykolwiek mój nasz niejaki niektóry ów "
    "pewien swój taki tamten ten twój wasz wszelki wszystek żaden".split()
)
# Numerals that are determiners in UD.
QUANTITIES = set(
    "dużo ile ileś kilka kilkadziesiąt kilkanaście kilkaset mało mniej mnóstwo najmniej najwięcej "
    "niewiele oba obydwa parę trochę tyle tyleż wiele więcej".split()
)
# Abbreviations, by what they stand for. The others have the tag that the word has
# where it is written in full.
ABBREVIATIONS = {
    "bieżący_rok": "NOUN",
    "do_spraw": "ADP",
    "dotyczący": "ADJ",
    "et_cetera": "ADV",
    "habilitowany": "ADJ",
    "i_tak_dalej": "ADV",
    "i_tym_podobne": "ADV",
    "między_innymi": "ADV",
    "na_przykład": "ADV",
    "na_temat": "ADP",
    "najświętszy": "ADJ",
    "odbudowany": "ADJ",
    "patrz": "VERB",
    "pod_tytułem": "ADV",
    "pod_wezwaniem": "ADV",
    "porównaj": "VERB",
    "późniejszy": "ADJ",
    "tak_zwany": "ADJ",
    "to_jest": "VERB",
    "to_znaczy": "VERB",
    "urodzony": "ADJ",
    "w_sprawie": "ADP",
    "wyżej_wymieniony": "ADJ",
    "zmarł": "VERB",
    "zobacz": "VERB",
}
# Endings that stay in the word before them: doń (do niego), cóż, czemuż.
IN_WORD = ("ń", "ż", "że", "ć")
# Marks that end a clause.
CLAUSE_END = set(",;:()-–—.?!„”\"…")
# F-16, MiG-21
MODEL = re.compile(r"[A-Z][A-Za-z]{0,3}-\d+[A-Z]?")
# al-Bahari
ARTICLE_NAME = re.compile(r"[a-z]+-[A-ZŁŚŻ]")


def texts_of(archive):
    """Returns the texts of the corpus in the order of their names. A text is a list
    of paragraphs, and a paragraph a list of words."""
    texts = {}
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar:
            if not member.name.endswith("_disamb.dag"):
                continue
            paragraphs = [[]]
            for line in io.TextIOWrapper(tar.extractfile(member), encoding="utf-8"):
                fields = line.rstrip("\n").split("\t")
                if len(fields) == 1:
                    paragraphs.append([])
                elif fields[11] == "disamb":
                    form, lemma, tag = fields[2:5]
                    kind = tag.split(":")[0]
                    # A number tells two words with the same lemma apart (być:v1).
                    lemma = lemma.split(":")[0] or lemma
                    paragraphs[-1].append(Word(form, lemma, tag, kind, "nps" in fields[10]))
            texts[member.name.split("/")[-2]] = [words for words in paragraphs if words]
    return [texts[name] for name in sorted(texts)]


def upos(word):
    """Returns the UPOS tag of a word by its own tag and lemma."""
    kind, lemma = word.kind, word.lemma
    if kind == "subst" and lemma in PRONOUNS:
        return "PRON"
    if kind in ("subst", "ger", "depr"):
        return "PROPN" if lemma[0].isupper() else "NOUN"
    if kind == "adj":
        return "DET" if lemma in DETERMINERS else "ADJ"
    if kind == "num":
        return "DET" if lemma in QUANTITIES else "NUM"
    if kind == "part":
        return {"się": "PRON", "by": "AUX"}.get(lemma, "PART")
    if lemma == "być" and TAGS[kind] == "VERB" or lemma == "to" and kind == "pred":
        return "AUX"
    return TAGS[kind]


def abbreviation_tags(texts):
    """Returns the UPOS tag of every abbreviation, by what it stands for."""
    counts = defaultdict(Counter)
    abbreviations = set()
    for word in (word for text in texts for words in text for word in words):
        if word.kind == "brev":
            abbreviations.add(word.lemma)
        else:
            counts[word.lemma][upos(word)] += 1
    tags = {}
    for lemma in abbreviations:
        if lemma[0].isupper() and lemma != "Celsjusz":
            tags[lemma] = "PROPN"
        elif lemma in ABBREVIATIONS:
            tags[lemma] = ABBREVIATIONS[lemma]
        else:
            tags[lemma] = counts[lemma].most_common(1)[0][0] if counts[lemma] else "NOUN"
    return tags


def has_participle(words, index):
    """Whether the clause of a word has a passive participle: została wybrana (was
    elected), but została prezydentem (became president)."""

    def is_end(word):
        return word.form in CLAUSE_END or word.kind == "comp" or word.lemma == "który"

    start = end = index
    while start > 0 and not is_end(words[start - 1]):
        start -= 1
    while end + 1 < len(words) and not is_end(words[end + 1]):
        end += 1
    return any(word.kind == "ppas" for word in words[start : end + 1])


def tag_of(words, index, abbreviations):
    """Returns the UPOS tag of a word in its paragraph. Where UD Polish-PUD has
    another tag for the same use than that of the corpus, it is the one of PUD."""
    word = words[index]
    lower = word.form.lower()
    following = words[index + 1] if index + 1 < len(words) else Word("", "", "", "", False)
    if word.kind == "brev":
        return abbreviations[word.lemma]
    tag = upos(word)
    if lower in ("jako", "niż") and tag in ("CCONJ", "ADP") or lower == "gdy":
        return "SCONJ"
    if lower == "jednak" and tag == "CCONJ":
        return "PART"
    if lower == "jak" and word.kind in ("adv", "conj", "prep", "comp"):
        if following.form.lower() in ("i", "też", "również", "także"):
            return "CCONJ"
        end = next((after.form for after in words[index:] if after.form in (".", "?", "!")), "")
        asks = end == "?" or following.kind in ("adj", "adv", "num")
        return "ADV" if word.kind == "adv" and asks else "SCONJ"
    if tag == "X" and (MODEL.fullmatch(word.form) or word.kind == "xxs" and word.form[0].isupper()):
        return "PROPN"
    if tag == "NOUN" and word.kind == "subst" and ARTICLE_NAME.match(word.lemma):
        return "PROPN"
    if tag == "VERB" and word.lemma in ("zostać", "zostawać") and has_participle(words, index):
        return "AUX"
    if word.kind == "inf" and lower == "być" and following.form.lower() == "może":
        return "VERB"
    return tag


def line_of(words, abbreviations):
    """Returns the line of a paragraph, as write_corpus takes it, or the reason to
    leave it out."""
    line = []
    for index, word in enumerate(words):
        form, tag = word.form, tag_of(words, index, abbreviations)
        joined = word.joined and line
        if " " in form or len(form) > 1 and ("(" in form or "[" in form):
            return "a mark inside a word"
        before = line[-1][0] if joined else ""
        if before[-1:].isalpha() and form[0].isalpha():
            if form.lower() in IN_WORD and word.kind != "aglt":
                line[-1] = (before + form, line[-1][1])
                continue
            if word.kind != "aglt" and form.lower() != "by":
                return "two words without a space"
        if before == "°" and form in ("C", "c"):
            line[-1] = (before + form, "NOUN")
            continue
        if line and not joined:
            line.append((" ", None))
        line += [(".", tag), (".", tag)] if form == ".." else [(form, tag)]
        if [text for text, _ in line[-3:]] == [".", ".", "."]:
            line[-3:] = [("...", tag)]
    text = "".join(text for text, _ in line)
    if CONTACT.search(text) or TELEPHONE.search(text):
        return "contact data"
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--test", type=Path, help="where to write the texts to measure a model on")
    parser.add_argument(
        "--dev",
        type=Path,
        help="where to write as many texts to choose settings on; they are then not in the corpus",
    )
    parser.add_argument("archive", type=Path, help="what download_nkjp.sh fetched")
    parser.add_argument("output", type=Path, help="where to write the corpus")
    args = parser.parse_args()

    texts = texts_of(args.archive)
    abbreviations = abbreviation_tags(texts)
    parts = defaultdict(list)
    left_out = Counter()
    for number, text in enumerate(texts):
        part = {7: "dev" if args.dev else "train", 17: "test"}.get(number % 20, "train")
        for words in text:
            line = line_of(words, abbreviations)
            if isinstance(line, str):
                left_out[line] += 1
            else:
                parts[part].append(line)
    for part, path in (("train", args.output), ("dev", args.dev), ("test", args.test)):
        if path:
            write_corpus(path, parts[part])
        words = sum(tag is not None for line in parts[part] for _, tag in line)
        print(f"{part}: {len(parts[part])} paragraphs, {words} words", file=sys.stderr)
    print(f"Left out: {dict(left_out)}", file=sys.stderr)


if __name__ == "__main__":
    main()
