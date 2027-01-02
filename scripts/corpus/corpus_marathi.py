#!/usr/bin/env python3
"""Make resources/train/marathi_wikipedia.tsv and marathi_tatoeba.tsv
(issue #455).

The treebanks of Marathi, UD Marathi-CMUPAN and UD Marathi-UFAL, have few of the
names and of the forms that other text has: no initials of names with a period in
most of their text, few numbers, no Latin words. This script makes more text to
train on: sentences and headings of the Marathi Wikipedia, and sentences of
Tatoeba, which have the first and the second person that an encyclopedia lacks.
They are cut into words by rules and tagged by MuRIL
(https://huggingface.co/google/muril-base-cased), a language model that is first
trained as a tagger on the treebanks.

The files it makes are in the repository, and the models are trained from them.
It takes this script only to make the files again, or to make others. Then it
needs PyTorch and Transformers, and on another machine a few tags can differ.
resources/train/README.md has the commands and the sources.

Four steps, each a subcommand:

  choose-wikipedia  takes sentences and headings from a dump of the Wikipedia and
                    cuts them into words
  choose-tatoeba    takes sentences from an export of Tatoeba and cuts them into
                    words
  train             trains a tagger on corpora with tags
  tag               tags the words with the mean of several taggers

A corpus here is that of `litsea corpus convert`: the words of a line with a
TAB between two, `word/UPOS`, and a space of the text as a word without a tag.

Usage:
  corpus_marathi.py choose-wikipedia [--sentences N] [--headings N] [--seed N]
      <words.tsv> <articles.txt> <dump.xml.bz2>...
  corpus_marathi.py choose-tatoeba [--sentences N] [--seed N]
      <words.tsv> <sources.tsv> <mar_sentences_detailed.tsv.bz2>
  corpus_marathi.py train [--epochs N] [--seed N]
      <language model dir> <tagger dir> <corpus.tsv>...
  corpus_marathi.py tag <words.tsv> <out.tsv> <tagger dir>...
"""

import argparse
import bz2
import random
import re
import sys
import unicodedata
from collections import Counter
from pathlib import Path

from wikipedia import (
    CONTACT,
    INVISIBLE,
    MARKUP,
    TAGS,
    Choice,
    combining_marks,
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

# Letters, vowel signs and the two joiners, without the marks (। ॥ ॰) and the
# digits of the script.
LETTER = "\u0900-\u0963\u0971-\u097f\u200c\u200d"
DIGIT = "0-9\u0966-\u096f"
MARK = combining_marks()
CONSONANT = "[\u0915-\u0939\u0958-\u095f]\u093c?"
# A letter with the consonants before it and the vowel sign after it: वि, प्र, न्या.
# One with a period is a part of a name or of an abbreviation (पु. ल. देशपांडे).
SYLLABLE = (
    f"(?:(?:{CONSONANT}\u094d[\u200c\u200d]?)*{CONSONANT}|[\u0904-\u0914\u0960\u0961\u0972-\u0977])"
    "[\u093e-\u094c\u0962\u0963]?[\u0900-\u0903\u0945]?"
)
# The names of the letters of the Latin alphabet (एस.टी. is S.T.).
LATIN_LETTERS = (
    "ए|बी|सी|डी|ई|एफ|जी|एच|आय|आई|जे|के|एल|एम|एन|ओ|पी|क्यू|आर|एस|टी|यू|यु|व्ही|वी|"
    "डब्ल्यू|डब्ल्यु|एक्स|वाय|झेड|एम्|एस्|एल्|आर्|एच्|एन्"
)
# Abbreviations of more than one syllable: titles, months, units, for example.
LONG = (
    "पीएच|ॲड|ऍड|अॅड|अ‍ॅड|एड|रेव्ह|जाने|फेब्रु|सप्टें|ऑक्टो|नोव्हें|डिसें|उदा|संपा|अनु|मर्या|"
    "सेंमी|सेंमि|किग्रॅ|मिमी|किमी|सेमी|मिली"
)
# Units that are words, too (मी: I, metre), so that only a number before them
# tells, and the words that can stand between the two (square, cubic).
UNITS = "मी|सें|से|मि|कि|ग्रॅ|ग्रा|ली|लि|फू"
BEFORE_UNIT = rf"[{DIGIT}.,:/]+|(?:चौ|कि|मि|सें|से)\.|वर्ग|घन|चौरस"
# The words of one syllable, आई (mother, also the letter I), and the endings that
# stand alone after a number (१९३० चा). After them, a period is that of the sentence.
WORDS = set(
    "मी का ना ते ती या ही हे हा हो तो जा दे ये रे ने ला च न व की द्या घ्या व्हा स्त्री तू हि "
    "कि पण री गं खा धू घे आई चा ची चे च्या".split()
)
PART = f"(?:(?:{LATIN_LETTERS}|{SYLLABLE}|पीएच|फिल|लिट|टेक|कॉम|एड|एस्सी|एससी)[.॰])"
# The case endings and postpositions that are written together with a word.
SUFFIX = (
    "च्या|चे|ची|चा|चं|मध्ये|मधील|मधून|मधे|ने|नी|नं|ला|ना|त|तील|तून|साठी|वर|वरील|वरून|पर्यंत|"
    "पासून|पेक्षा|शी|कडे|कडून|तर्फे|मुळे|सह|पूर्वी|नंतर|प्रमाणे|विरुद्ध"
)
# Words that are often typed with a colon for their visarga (ः).
VISARGA_AT_END = (
    "सामान्यत|मुख्यत|विशेषत|स्वत|साधारणत|सर्वसाधारणत|मूळत|मूलत|प्रथमत|क्रमश|जन्मत|तत्त्वत|"
    "निसर्गत|संभाव्यत|संभवत|प्रमुखत|अंशत|पूर्णत|वस्तुत|प्राय|पुन|अक्षरश|शब्दश"
)
VISARGA_INSIDE = "स्वत|दु|नि|अंत|पुन|मन|जन्मत|निसर्गत|प्रात"

TOKEN = re.compile(
    rf"""
    (?P<space>\s+)
    # A web address
    | (?:https?://|www\.)[^\s"”’)]*[^\s"”’).,;:!?]
    # Abbreviations of several parts, without the last period (पीएच.डी,
    # एल.एल.बीच्या) and with it (इ.स., पीएच.डी.), also with an ending (इ.स.च्या),
    # and those of one part with an ending (किमी.च्या). A name after a title or
    # initials is a word of its own (डॉ.माने, एस.एम.जोशी), and can look like an
    # initial with an ending.
    | (?<![{LETTER}\w.]){PART}+(?:{LATIN_LETTERS}|{SYLLABLE})(?![{LETTER}.॰])
    | (?<![{LETTER}\w.])(?:(?:{LATIN_LETTERS}|पीएच)[.॰])+(?:{LATIN_LETTERS})(?:{SUFFIX})(?![{LETTER}.॰])
    | (?<![{LETTER}\w.]){PART}{{2,}}(?:(?:{SUFFIX})(?![{LETTER}]))?
    | (?<![{LETTER}\w.])(?:{LONG}|मी|ई|इ)\.(?:{SUFFIX})(?![{LETTER}])
    # A number: १.५, १२,०००, १०:३०, १/२, ५०%, १९९०मध्ये, २५°से, 4G
    | [{DIGIT}]+(?:[.,:][{DIGIT}]+)*(?:/[{DIGIT}]+)*[%°]?(?:[{LETTER}]|[^\W_])*
    | (?<![{LETTER}])(?:(?:{VISARGA_INSIDE}):[{LETTER}]+|(?:{VISARGA_AT_END}):(?=[\s,]))
    # A word, also with a number: टी२०
    | [{LETTER}]+(?:[{DIGIT}]+[{LETTER}]*)*
    # Another script, also with an ending: don't, AT&T, H1N1, ICARच्या, মুক
    | (?:(?![{LETTER}])[^\W\d_])+(?:['’&.]?(?:(?![{LETTER}])(?:[^\W_]|[{MARK}]))+)*[{LETTER}]*
    | \.{{2,}} | -{{2,}} | –{{2,}} | —{{2,}}
    | (?P<mark>.)
    """,
    re.VERBOSE | re.DOTALL,
)

# The marks that end a sentence, and those that can follow them.
FINAL = ".?!।"
CLOSING = "\"”'’"


def belongs(word, before, after):
    """Whether the period after a word is a part of it.

    before is the word before it, and after the text that follows the period, in
    which there is a word.
    """
    bare = word.strip("\u200c\u200d")
    if not re.match(rf"\s?[{LETTER}{DIGIT}A-Za-z\-–(\"'‘“]|[,)]", after):
        return bool(re.fullmatch(f"{LONG}|इ", bare))
    if re.fullmatch(UNITS, bare) and re.fullmatch(BEFORE_UNIT, before):
        return True
    # कि. मी., मि. ली.
    if re.fullmatch("कि|मि|सें|से", bare) and re.match(
        rf"\s?(?:मी|ग्रॅ|ग्रा|ली|लि)(?![{LETTER}])", after
    ):
        return True
    if bare in WORDS:
        return False
    return bool(re.fullmatch(f"{LONG}|{LATIN_LETTERS}|{SYLLABLE}", bare))


def cut(text):
    """Cuts a text into words, a run of spaces being a word of its own.

    It is what `litsea corpus convert -l marathi` makes of the treebanks: a mark is
    a word, and so are the parts around a hyphen; an abbreviation keeps its
    period, and a number what is inside it and what is written together with it.
    """
    words = []
    # Where only marks and spaces are left.
    end = len(re.sub(r"[\s।.?!\"'”’)]+$", "", text))
    for match in TOKEN.finditer(text):
        word = match[0]
        if match["mark"] and word in ".॰" and words and not words[-1].isspace():
            before = next((w for w in reversed(words[:-1]) if not w.isspace()), "")
            after = text[match.end() :]
            if word == "॰" or (match.start() < end and belongs(words[-1], before, after)):
                words[-1] += word
                continue
        words.append(word)
    return words


# ----------------------------------------------------------------------------
# Tags that are known
# ----------------------------------------------------------------------------

# Words that the treebanks do not have, or hardly.
TAG_OF = {
    word: tag
    for tag, words in {
        "ADV": "उदा.",
        "INTJ": "अरे अरेरे अगं अहो वाह हॅलो छे ओह",
        "NOUN": "इ.स. ई.स. इ.स.पू. ई.पू. क्र.",
    }.items()
    for word in words.split()
}


# The ordinal numbers (१ला, २री, ४थ्या, १२व्या). Others are NUM (१२, १९९०मध्ये, १९९१ला).
ORDINAL = re.compile(
    "[1१](?:ला|ली|ले|ल्या)|[23२३](?:रा|री|रे|ऱ्या|र्\u200dया)|[4४](?:था|थी|थे|थ्या)"
    f"|[{DIGIT}]+(?:व्या|वा|वी|वे)"
)


def known_tag(word):
    """Returns the tag of a mark, of a number or of a word that always has the same
    one, or X for a word whose tag its sentence decides."""
    if word in TAG_OF:
        return TAG_OF[word]
    if re.match(f"[{DIGIT}]", word):
        return "ADJ" if ORDINAL.fullmatch(word) else "NUM"
    return "PUNCT" if word == "/" else mark_tag(word)


def tagged(line):
    """Returns the words of a line with the tags that are known."""
    return [(word, None if word.isspace() else known_tag(word)) for word in line]


# ----------------------------------------------------------------------------
# The choice
# ----------------------------------------------------------------------------

# The number or the letter of an item of a list.
LISTED = re.compile(rf"\(?[{DIGIT}]+[.)]|\(?[{LETTER}]{{1,3}}\)")
# A word of one syllable before a period, where the syllable can be that of a name,
# too. The imperatives (द्या, घ्या) end many sentences, and no abbreviation.
UNCLEAR = re.compile(
    rf"(?<![{LETTER}.])(?<![{DIGIT}]\s)"
    rf"(?:{'|'.join(sorted(WORDS - set('द्या घ्या व्हा स्त्री'.split())))})\.\s"
)
# The characters of a word that the choice takes.
USUAL = re.compile(
    "[\u0020-\u007e\u0900-\u097f\u00a0\u00b0\u00b1\u00d7\u200c\u200d‘’“”–—…−₹£€]+"
)
# Words that a Marathi sentence has, and words of the Hindi and the Sanskrit that
# the Wikipedia quotes.
COMMON = set(
    "आहे आहेत होते होता होती होत्या व आणि या हे ही हा ते तो ती त्या त्यांनी त्याने तिने यांनी "
    "येथे असे असते असतात नाही केले केली केला झाले झाली झाला एक मी तू काय का".split()
)
OTHER = set(
    "है हैं में और था थे थी नहीं इस उस यह वह भी पर किया गया जाता अस्ति भवति इति एव तु".split()
)


def paragraphs(text):
    """Yields the lines of prose of a text."""
    for line in text.split("\n"):
        line = line.strip()
        starts = line[:1].isalnum() or line[:1] in tuple("\"'“‘(")
        if len(line) < 40 or not starts or line[-1] not in FINAL + CLOSING:
            continue
        # Prose has no danda in Marathi, only verses have.
        if LISTED.match(line) or "।" in line or "॥" in line:
            continue
        if not MARKUP.search(line) and not UNCLEAR.search(line) and not CONTACT.search(line):
            yield line


def last_word(sentence):
    """Returns the last word of a sentence that is not a mark."""
    words = [w for w in without_spaces(sentence) if w not in tuple(FINAL + CLOSING + ")")]
    return words[-1] if words else ""


def is_marathi(words):
    """Whether most words have letters of the script, one of them is common in
    Marathi, and no period is left that may belong to an abbreviation that is not
    known."""
    for word, following in zip(words, words[1:]):
        if word in tuple(FINAL) and following not in tuple(CLOSING + ")"):
            return False
    named = [w for w in words if any(c.isalnum() for c in w)]
    own = [w for w in named if re.match(f"[{LETTER}{DIGIT}]", w)]
    return (
        len(named) > 0.6 * len(words)
        and len(own) > 0.8 * len(named)
        # A tagger does not see a joiner alone.
        and all(USUAL.fullmatch(w) and w.strip("\u200c\u200d") for w in words)
        and any(w in COMMON for w in words)
        and not any(w in OTHER for w in words)
    )


# The abbreviations of several parts that are common. There are thousands of others.
COMMON_SEVERAL = re.compile(r"(?:इ\.स|ई\.स|इ\.स\.पू|ई\.पू|कि\.मी|मि\.मी|सें\.मी|पीएच\.डी)\.")


def forms(line):
    """Returns the forms of a sentence that the treebanks have seldom or never,
    each with the number of sentences to choose for it."""
    words = without_spaces(line)
    text = "".join(line)
    found = []
    for before, word, after in zip([""] + words, words, words[1:] + [""]):
        if re.fullmatch(rf"(?:[{LETTER}]+[.॰])+(?:[{LETTER}]+)?", word):
            usual = re.fullmatch(f"[{LETTER}]+\\.", word) or COMMON_SEVERAL.fullmatch(word)
            found.append((f"abbreviation {word}", 15 if usual else 3))
        elif word == ":" and re.match(f"[{LETTER}]", before):
            # What the model sees best is the end of the word, and the words with
            # a visarga teach it the opposite.
            found.append((f"colon after {before[-2:]}", 5))
        elif ":" in word and word[0].isalpha():
            found.append((f"visarga {word}", 20))
        elif word in tuple("-–—") and before[-1:].isdigit() and after[:1].isdigit():
            found.append((f"range with {word}{' and spaces' * (f' {word}' in text)}", 60))
        elif word in tuple("-–—") and re.search(rf"[{LETTER}]{word}[{LETTER}]", text):
            found.append((f"compound with {word}", 200))
        elif word in tuple("$£€₹%°"):
            found.append((f"sign {word}", 40))
        elif re.fullmatch(r"\.{2,}|-{2,}|–{2,}|—{2,}|…", word):
            found.append((f"several {word[0]}", 50))
        elif word[0].isdigit():
            for mark in sorted(set(word) & set(".,:/%°")):
                found.append((f"number with {mark}", 75))
            if re.match("[0-9]", word):
                found.append(("ASCII digits", 200))
            if re.search(f"[{LETTER}]$", word):
                found.append(("number with an ending", 100))
        elif re.match("[A-Za-z]", word):
            found.append((f"Latin word{' with an ending' * (word[-1] > 'z')}", 60))
        elif re.search("[\u200c\u200d]", word):
            found.append(("joiner", 50))
        elif word in tuple("\"'‘’“”();/!"):
            found.append((f"mark {word}", 150))
        # ‘सकाळ’ने, (अमेरिका)च्या
        if word in tuple("\"'’”)") and re.fullmatch(SUFFIX, after) and word + after in text:
            found.append((f"{word} before an ending", 60))
    if not words[0][0].isalpha():
        found.append((f"starts with {'a digit' if words[0][0].isdigit() else 'a mark'}", 100))
    if words[-1] == "?":
        found.append(("question", 150))
    return found


class MarathiChoice(Choice):
    """The lines chosen so far."""

    def is_usable(self, form):
        word = form.removeprefix("abbreviation ")
        # An abbreviation that is hardly used can be a misspelling.
        return word == form or self.in_source[word] >= 3


def whole_sentences(paragraphs_of):
    """Yields the sentences of some paragraphs, which are pairs of a title and a
    list of sentences, without those that may be a part of one, cut at the period
    of an abbreviation that is not known.

    Such an abbreviation is before many periods, but hardly ever the last word of
    a paragraph.
    """
    ends = Counter(last_word(parts[-1]) for _, parts in paragraphs_of)
    inside = Counter(last_word(part) for _, parts in paragraphs_of for part in parts[:-1])
    for title, parts in paragraphs_of:
        is_doubtful = [
            not (word := last_word(part)) or ends[word] < 3 or ends[word] * 50 <= inside[word]
            for part in parts[:-1]
        ]
        for part, before, after in zip(parts, [False] + is_doubtful, is_doubtful + [False]):
            if not (before or after):
                yield title, part


def choose_wikipedia(args):
    """Writes the chosen sentences and headings, cut into words, and the title of
    the article of each. Words whose tag is not known have the tag X."""
    paragraphs_of, headings, prose = [], {}, {}
    for title, wikitext in (page for dump in args.dumps for page in pages(dump)):
        text = plain(wikitext)
        for paragraph in paragraphs(text):
            parts = [tuple(part) for part in sentences(cut(paragraph), FINAL, CLOSING)]
            paragraphs_of.append((title, parts))
        for heading in headings_of(title, text):
            line = tuple(cut(heading))
            words = without_spaces(line)
            # A vowel sign is not alnum() for Python.
            if 2 <= len(words) <= 12 and re.search(rf"[\w{LETTER}]$", words[-1]):
                if all(USUAL.fullmatch(word) for word in words):
                    headings.setdefault(line, title)
    for title, sentence in whole_sentences(paragraphs_of):
        words = without_spaces(sentence)
        ends = words and words[-1][-1] in FINAL + CLOSING
        if ends and 5 <= len(words) <= 50 and is_marathi(words):
            prose.setdefault(sentence, title)

    rng = random.Random(args.seed)
    order = sorted(prose)
    rng.shuffle(order)
    choice = MarathiChoice(prose, forms)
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
    """Writes the chosen sentences, cut into words, and the number and the author
    of each."""
    prose = {}
    with bz2.open(args.export, "rt", encoding="utf-8", newline="\n") as file:
        for line in file:
            number, _, text, author = line.rstrip("\n").split("\t")[:4]
            text = unicodedata.normalize("NFC", INVISIBLE.sub("", text))
            sentence = tuple(cut(re.sub(r"\s+", " ", text.strip())))
            words = without_spaces(sentence)
            # A sentence without an author (\N) cannot name them.
            if author == "\\N" or not 3 <= len(words) <= 50:
                continue
            if MARKUP.search(text) or CONTACT.search(text):
                continue
            if words[-1][-1] in FINAL + CLOSING:
                if all(USUAL.fullmatch(w) and w.strip("\u200c\u200d") for w in words):
                    prose.setdefault(sentence, f"{number}\t{author}")
    order = sorted(prose)
    random.Random(args.seed).shuffle(order)
    choice = MarathiChoice(prose, forms)
    choice.take_rare_words(order, args.sentences)
    write_corpus(args.words, [tagged(line) for line in choice.lines])
    write_lines(args.sources, [prose[line] for line in choice.lines])
    print(f"{len(prose)} sentences; chosen: {len(choice.lines)}", file=sys.stderr)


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
    # The vectors of the 197,285 pieces of words stay as they are. To change them
    # took most of the time of a step, and the tagger was not better for it.
    net.bert.embeddings.word_embeddings.weight.requires_grad_(False)
    lines = [line for corpus in args.corpora for line in read_corpus(corpus)]
    train_tagger(net, net.bert, tokenizer, lines, args.epochs, args.batch, bf16=True)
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
    command.add_argument("--sentences", type=int, default=20000)
    command.add_argument("--headings", type=int, default=1000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("words", type=Path, help="where to write the words")
    command.add_argument("articles", type=Path, help="where to write the title of each line")
    command.add_argument(
        "dumps", type=Path, nargs="+", help="a dump of the Wikipedia, or parts of one"
    )
    command.set_defaults(run=choose_wikipedia)

    command = commands.add_parser("choose-tatoeba", help="choose sentences of Tatoeba")
    command.add_argument("--sentences", type=int, default=5000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("words", type=Path, help="where to write the words")
    command.add_argument(
        "sources", type=Path, help="where to write the number and the author of each line"
    )
    command.add_argument("export", type=Path, help="mar_sentences_detailed.tsv.bz2")
    command.set_defaults(run=choose_tatoeba)

    command = commands.add_parser("train", help="train a tagger")
    command.add_argument("--epochs", type=int, default=4)
    command.add_argument("--batch", type=int, default=16)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("language_model", type=Path, help="the directory of MuRIL")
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
