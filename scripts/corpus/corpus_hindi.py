#!/usr/bin/env python3
"""Make resources/train/hindi_wikipedia.tsv (issue #539).

The only treebank of Hindi that a model of litsea can use, UD Hindi-PUD, has
500 sentences for training. This script makes more text to train on: sentences
and headings of the Hindi Wikipedia, cut into words by rules and tagged by
MuRIL (https://huggingface.co/google/muril-base-cased), a language model that
is first trained as a tagger on those 500 sentences.

The file it makes is in the repository, and the models are trained from it. It
takes this script only to make the file again, or to make another one. Then it
needs PyTorch and Transformers, and on another machine a few tags can differ.
resources/train/README.md has the commands and the parts of the dump that the
file is from.

Three steps, each a subcommand:

  choose  takes the sentences from a dump of the Hindi Wikipedia and cuts them
          into words
  train   trains a tagger on the treebank, as `litsea corpus convert` writes it
  tag     tags the sentences with the mean of several taggers

A corpus here is that of `litsea corpus convert`: the words of a line with a
TAB between two, `word/UPOS`, and a space of the text as a word without a tag.

Usage:
  corpus_hindi.py choose [--sentences N] [--headings N] [--seed N]
      <words.tsv> <articles.txt> <dump.xml.bz2>...
  corpus_hindi.py train [--epochs N] [--seed N] <muril dir> <news.tsv> <tagger dir>
  corpus_hindi.py tag <words.tsv> <out.tsv> <tagger dir>...
"""

import argparse
import bz2
import random
import re
import sys
import unicodedata
from collections import Counter
from pathlib import Path

# ----------------------------------------------------------------------------
# From the dump to paragraphs and headings
# ----------------------------------------------------------------------------

# What a stream of bzip2 starts with. A multistream dump has one per 100 pages,
# so that a part of the file can be read from the first one in it.
STREAM = b"BZh91AY&SY"

LINK = re.compile(r"\[\[(?:[^\]|]*\|)?|\]\]")
# What a line of prose does not have: a rest of markup, or a web address.
MARKUP = re.compile(r"[{}|=<>\[\]\x01;\t]|&\w|https?:")
# Characters that show nothing: a soft hyphen, a zero-width space, marks of the
# direction of the text and a byte order mark. The two joiners are not here,
# which change the letters around them.
INVISIBLE = re.compile("[\u00ad\u200b\u200e\u200f\u202a-\u202e\u2060-\u2069\ufeff]")
HEADING = re.compile(r"^==+([^=\n]+)==+\s*$", re.M)


def pages(path):
    """Yields the title and the wikitext of each article of a dump, or of a
    part of a multistream dump."""
    raw = path.read_bytes()
    start = raw.find(STREAM)
    while start >= 0:
        end = raw.find(STREAM, start + len(STREAM))
        stream = bz2.BZ2Decompressor()
        try:
            data = stream.decompress(raw[start : end if end > 0 else len(raw)])
        except OSError:
            data = b""
        # The last stream of a part is cut off.
        if stream.eof:
            for page in re.findall(r"<page>.*?</page>", data.decode("utf-8"), re.S):
                text = re.search(r"<text[^>]*>(.*?)</text>", page, re.S)
                if text and "<ns>0</ns>" in page and "<redirect" not in page:
                    title = re.search(r"<title>(.*?)</title>", page)[1]
                    yield title.replace("&quot;", '"').replace("&amp;", "&"), text[1]
        start = end


def plain(wikitext):
    """Returns the wikitext without references, templates and links."""
    text = re.sub(r"&lt;ref(?:(?!&gt;).)*/&gt;|&lt;ref.*?/ref&gt;", "", wikitext, flags=re.S)
    text = re.sub(r"&lt;!--.*?--&gt;", "", text, flags=re.S)
    text = re.sub(r"&lt;/?(?:small|sub|sup|br|span|div)[^&]*&gt;", "", text)
    # Templates can be in one another. What one stood for is missing from its
    # line, which MARKUP finds then.
    for _ in range(3):
        text = re.sub(r"\{\{[^{}]*\}\}", "\x01", text)
    text = LINK.sub("", re.sub(r"'''?", "", text))
    text = text.replace("&amp;nbsp;", "\u00a0").replace("&amp;zwnj;", "\u200c")
    text = text.replace("&quot;", '"').replace("&amp;amp;", "&")
    return unicodedata.normalize("NFC", INVISIBLE.sub("", text))


# Where a line has a period of which it is not clear whether it ends a sentence:
# after a word of another script (B.A., Dr.), and, in a line without a danda,
# after a verb that is an abbreviation, too (आई: came, and the letter I).
UNCLEAR = re.compile(r"[^\W\d_\u0900-\u097f]\.\s|^[^।]*(?<![\u0900-\u097f])(?:आई|ले|पी)\.\s[^।]*$")


def paragraphs(text):
    """Yields the lines of prose of a text."""
    for line in text.split("\n"):
        line = line.strip()
        starts = line[:1].isalnum() or line[:1] in tuple("\"'“‘(")
        if len(line) < 60 or not starts or line[-1] not in '।.!?"”':
            continue
        if not MARKUP.search(line) and not UNCLEAR.search(line):
            yield line


# ----------------------------------------------------------------------------
# Words
# ----------------------------------------------------------------------------

# Letters, vowel signs and the two joiners, without the marks (। ॥ ॰) and the
# digits of the script.
LETTER = "\u0900-\u0963\u0971-\u097f\u200c\u200d"
DIGIT = "0-9\u0966-\u096f"
BLOCK = "\u0900-\u097f"

# The names of the letters of the Latin alphabet (ए.पी.जे. is A.P.J.).
LATIN_LETTERS = (
    "ए|बी|सी|डी|ई|एफ|ऍफ|जी|एच|आई|जे|के|एल|एम|एन|ओ|पी|क्यू|आर|एस|टी|यू|वी|"
    "डब्ल्यू|डब्लू|एक्स|वाई|जेड|जैड"
)
# Abbreviations before a name (Dr., Prof., Pt.), which no sentence ends with.
TITLES = "डॉ|डा|प्रो|पं|मो|कु|मि|सु|श्री|ले|कै|मे|स्व"
# Abbreviations of units, of eras, of companies and of what comes before a
# number (page, number).
UNITS = (
    "ई|किमी|सेमी|मिमी|किग्रा|इंक|लि|प्रा|उदा|मृ|पृ|नं|सं|वि|रु|रू|सें|से|मी|जन|फा|ज"
)
# Those that are words, too, so that only a number after them tells.
ALSO_WORDS = "से|ज|मी|वि|रू"
# Those that keep their period at the end of a sentence, where it is both.
ALSO_AT_END = "ई|किमी|सेमी|इंक|लि|उदा"
# The parts of abbreviations that have several (कि.मी., ई.पू., पीएच.डी.).
PART = (
    f"(?:(?:{LATIN_LETTERS}|कि|मि|सें|से|मी|पू|ग्रा|ली|सं|ई|वि|प्र|उ|म|पीएच|एम|बी|फिल|टेक|कॉम|"
    "हे|मै|वा|घं|प्रा)[.॰])"
)
# Words that are often typed with a colon for their visarga (ः): the words that
# end with it (प्राय:), and what words start with that have it inside (दु:ख).
VISARGA_AT_END = (
    "प्राय|अत|पुन|क्रमश|मुख्यत|सामान्यत|सामन्यत|संभवत|सम्भवत|स्वत|वस्तुत|अंतत|अन्तत|विशेषत|"
    "मूलत|साधारणत|पूर्णत|फलत|छ|अधिकांशत|उदाहरणत|अनुमानत|प्रधानत|अंशत|स्पष्टत|शनै|प्रात|"
    "परिणामत|अक्षरश|सिद्धांतत|प्रमुखत|विशिष्टत"
)
VISARGA_INSIDE = "दु|नि|अंत|अन्त|पुन|अध|बहि|मन|प्रात|स्वत"

TOKEN = re.compile(
    rf"""
    (?P<space>\s+)
    | (?<![\w.]){PART}{{2,}}(?:(?:{LATIN_LETTERS}|मी|सं|मि)(?![{LETTER}]))?
    | (?<![\w.]){PART}(?:{LATIN_LETTERS}|मी|मि)(?![{LETTER}.॰])
    # A number: 1.5, 12,000, 10:30, 1/2, 21वीं
    | [{DIGIT}]+(?:[.,:][{DIGIT}]+)*(?:/[{DIGIT}]+)*(?:[{LETTER}]+)?
    | (?<![{LETTER}])(?:(?:{VISARGA_INSIDE}):[{LETTER}]+|(?:{VISARGA_AT_END}):(?=[\s,]))
    | [{LETTER}]+
    # Another script: don't, U.S, AT&T
    | (?:(?![{BLOCK}])[^\W\d_])+(?:['’&.]?(?:(?![{BLOCK}])[^\W_])+)*
    | (?:(?![{BLOCK}])\w)+
    | \.{{2,}}
    | -{{2,}}|–{{2,}}|—{{2,}}
    | (?P<mark>.)
    """,
    re.VERBOSE | re.DOTALL,
)

# The marks that end a sentence, and those that can follow them.
FINAL = "।?!."
CLOSING = "\"”'"


def belongs(word, before, after, last):
    """Whether the period after a word is a part of it.

    before is the word before it and its space, after what follows the period,
    and last says that no word follows it in the text.
    """
    next_letter = re.match(rf"\s?[{LETTER}]", after)
    next_number = re.match(rf"\s?[{DIGIT}]", after)
    if word == "जी" and not re.match(rf"\s?(?:{LATIN_LETTERS})\.", after):
        # The letter G, or the word that shows respect, after a name.
        if not re.fullmatch(rf"(?:{LATIN_LETTERS})\.", before[0]):
            return False
    if not last:
        if re.fullmatch(f"{TITLES}|{LATIN_LETTERS}", word) and next_letter:
            return True
        if re.fullmatch(UNITS, word):
            if next_number or not re.fullmatch(ALSO_WORDS, word):
                return True
    return bool(re.fullmatch(ALSO_AT_END, word)) and (not before[1] or before[1].isspace())


def cut(text):
    """Cuts a text into words, a run of spaces being a word of its own.

    It is what `litsea corpus convert -l hindi` makes of UD Hindi-PUD: a mark is
    a word, and so are the parts around a hyphen; an abbreviation keeps its
    period, and a number what is inside it.
    """
    words = []
    # Where only marks and spaces are left.
    end = len(re.sub(r"[\s।.?!\"'”’)]+$", "", text))
    for match in TOKEN.finditer(text):
        word = match[0]
        if match["mark"] and word in ".॰" and words and not words[-1].isspace():
            after = text[match.end() :]
            last = match.start() >= end or not re.match(r"\s*[\w(]", after)
            before = (words[-3] if len(words) > 2 else "", words[-2] if len(words) > 1 else "")
            if word == "॰" or belongs(words[-1], before, after, last):
                words[-1] += word
                continue
        words.append(word)
    return words


def sentences(paragraph):
    """Yields the sentences of a paragraph as lists of words."""
    sentence = []
    for word in cut(paragraph):
        sentence.append(word)
        if word.isspace() and len(sentence) > 1:
            final = sentence[-3] if sentence[-2] in CLOSING and len(sentence) > 2 else sentence[-2]
            if final in FINAL:
                yield sentence[:-1]
                sentence = []
    if sentence:
        yield sentence


# ----------------------------------------------------------------------------
# The choice
# ----------------------------------------------------------------------------

ABBREVIATION = re.compile(rf"(?:[{LETTER}]+[.॰])+(?:[{LETTER}]+)?")
# At most this many lines may end with the same four words: the Wikipedia has
# many articles that a program wrote.
SAME_END = 3


def without_spaces(words):
    return [word for word in words if not word.isspace()]


def is_hindi(words):
    """Whether most words with letters or digits are in the Devanagari script,
    and no word is a joiner alone, which a tagger does not see."""
    if any(not word.strip("\u200c\u200d") for word in words):
        return False
    named = [word for word in words if any(c.isalnum() for c in word)]
    hindi = [word for word in named if re.match(f"[{LETTER}]", word)]
    return len(hindi) > 0.7 * len(named)


def forms(words):
    """Returns the forms of a sentence that are rare in text, each with the
    number of sentences to choose for it."""
    found = []
    for before, word, after in zip([""] + words, words, words[1:] + [""]):
        if ABBREVIATION.fullmatch(word):
            found.append((f"abbreviation {word.replace('॰', '.')}", 15))
        elif word == ":":
            if re.match(f"[{LETTER}]", before):
                # What the model sees best is the end of the word, and the
                # words with a visarga teach it the opposite.
                found.append((f"colon after {before[-2:]}", 5))
        elif ":" in word and not word[0].isdigit():
            found.append((f"visarga {word}", 5))
        elif word in "-–" and before[-1:].isdigit() and after[:1].isdigit():
            found.append((f"range with {word}{' and Devanagari digits' * (before[-1] > '9')}", 50))
        elif word in "$£€₹":
            found.append((f"amount with {word}", 40))
        elif word == "%":
            found.append(("percentage", 50))
        elif re.fullmatch(r"\.{2,}|-{2,}|–{2,}|—{2,}", word):
            found.append((f"several {word[0]}", 50))
        elif re.fullmatch(f"[{DIGIT}]+(?:[.,:/][{DIGIT}]+)+", word):
            # 1.5, 12,000, 10:30, 12/05/2020
            for mark in sorted(set(word) & set(".,:/")):
                found.append((f"number with {mark}", 75))
        elif re.search("[०-९]", word):
            found.append(("Devanagari digits", 150))
        elif re.search("[\u200c\u200d]", word):
            found.append(("joiner", 50))
    if not words[0][0].isalpha():
        found.append((f"starts with {'a digit' if words[0][0].isdigit() else 'a mark'}", 100))
    if words[-1] == "?":
        found.append(("question", 100))
    return found


class Choice:
    """The lines chosen so far, and what they have."""

    def __init__(self, candidates):
        # From the words of a line to the title of its article.
        self.candidates = candidates
        self.in_source = Counter(w for words in candidates for w in set(words))
        self.lines = []
        self.chosen = set()
        self.ends = Counter()
        self.words = Counter()
        self.forms = Counter()

    def take(self, line, extra=()):
        """Chooses a line, unless it is chosen or its end is that of others."""
        words = without_spaces(line)
        end = tuple(words[-4:])
        if line in self.chosen or self.ends[end] >= SAME_END:
            return
        self.lines.append(line)
        self.chosen.add(line)
        self.ends[end] += 1
        self.words.update(words)
        self.forms.update({form for form, _ in forms(words)}.union(extra))

    def has_rare_words(self, words, few):
        """Whether two of the words are in fewer than `few` of the lines chosen,
        of the ones that the source has five times or more."""
        return sum(self.words[w] < few and self.in_source[w] >= 5 for w in set(words)) >= 2

    def take_forms(self, order):
        """Takes sentences with the forms that text seldom has, first those that
        also have words that the choice does not have yet."""
        for only_new in (True, False):
            for line in order:
                words = without_spaces(line)
                if only_new and not self.has_rare_words(words, 1):
                    continue
                for form, enough in forms(words):
                    word = form.removeprefix("abbreviation ")
                    # An abbreviation that is hardly used can be a misspelling.
                    seen = self.in_source[word] + self.in_source[word.replace(".", "॰")]
                    if self.forms[form] < enough and (word == form or seen >= 3):
                        self.take(line)
                        break

    def take_periods(self, order, count):
        """Takes sentences that end with a period and not with a danda, a few
        for each last word."""
        most = len(self.lines) + count
        for line in order:
            if len(self.lines) >= most:
                break
            if line[-1] == "." and len(line) > 1 and self.in_source[line[-2]] >= 3:
                form = f"period after {line[-2]}"
                if self.forms[form] < 8:
                    self.take(line, [form])

    def take_rare_words(self, order, count):
        """Takes sentences until there are `count` lines, first those with words
        that the choice does not have yet, and then those with words that it has
        seldom."""
        for few in (1, 2, 4, 8, 16):
            for line in order:
                if len(self.lines) >= count:
                    return
                if self.has_rare_words(without_spaces(line), few):
                    self.take(line)


def as_typed(words, rng):
    """Writes some of the abbreviations with a period for their own sign, and
    some of the dandas as a vertical bar, as they are often typed."""
    bar, period = rng.random() < 0.03, rng.random() < 0.5
    result = []
    for word in words:
        if bar and word == "।":
            word = "|"
        elif period and ABBREVIATION.fullmatch(word):
            word = word.replace("॰", ".")
        result.append(word)
    return result


def choose_headings(headings, count, rng):
    """Chooses headings, no two with the same last word, up to a third of them
    with a colon. They show how a line ends that has no mark at its end."""
    order = sorted(headings)
    rng.shuffle(order)
    last, chosen = set(), []
    with_colon = [line for line in order if ":" in line]
    for lines, most in (with_colon, count // 3), (order, count):
        for line in lines:
            if len(chosen) < most and line[-1] not in last:
                last.add(line[-1])
                chosen.append(line)
    return chosen


def choose(args):
    """Writes the chosen sentences and headings, cut into words, and the title
    of the article of each. Marks have the tag that they keep, words X."""
    prose, headings = {}, {}
    for title, wikitext in (page for dump in args.dumps for page in pages(dump)):
        text = plain(wikitext)
        for paragraph in paragraphs(text):
            for sentence in sentences(paragraph):
                words = without_spaces(sentence)
                if 5 <= len(words) <= 45 and words[-1] in '।.?!"”' and is_hindi(words):
                    prose.setdefault(tuple(sentence), title)
        for heading in [title] + [match.strip() for match in HEADING.findall(text)]:
            line = tuple(cut(unicodedata.normalize("NFC", INVISIBLE.sub("", heading))))
            words = without_spaces(line)
            if not MARKUP.search(heading) and is_hindi(words) and 2 <= len(words) <= 12:
                if re.search(rf"[\w{LETTER}]$", words[-1]) or ABBREVIATION.fullmatch(words[-1]):
                    headings.setdefault(line, title)

    rng = random.Random(args.seed)
    order = sorted(prose)
    rng.shuffle(order)
    choice = Choice(prose)
    choice.take_forms(order)
    of_forms = len(choice.lines)
    choice.take_periods(order, args.sentences // 6)
    periods = len(choice.lines) - of_forms
    choice.take_rare_words(order, args.sentences)
    lines = [(line, prose[line]) for line in choice.lines]
    lines += [(line, headings[line]) for line in choose_headings(headings, args.headings, rng)]
    rng.shuffle(lines)

    with (
        open(args.words, "w", encoding="utf-8", newline="\n") as words_file,
        open(args.articles, "w", encoding="utf-8", newline="\n") as articles_file,
    ):
        for line, title in lines:
            typed = as_typed(line, rng)
            words_file.write("\t".join(w if w.isspace() else f"{w}/{mark_tag(w)}" for w in typed))
            words_file.write("\n")
            articles_file.write(f"{title}\n")
    print(
        f"{len(prose)} sentences and {len(headings)} headings; chosen: {len(choice.lines)} "
        f"sentences ({of_forms} for their forms, {periods} for their period) and "
        f"{len(lines) - len(choice.lines)} headings, {len({t for _, t in lines})} articles",
        file=sys.stderr,
    )
    for form, number in sorted(choice.forms.items(), key=lambda item: (-item[1], item[0])):
        if not form.startswith(("period after ", "colon after ")) and number > 1:
            print(f"{number:6} {form}", file=sys.stderr)


# ----------------------------------------------------------------------------
# Tags
# ----------------------------------------------------------------------------

TAGS = (
    "NOUN PROPN VERB AUX ADJ ADV ADP PRON DET CCONJ SCONJ PART NUM INTJ PUNCT SYM X".split()
)


def mark_tag(word):
    """Returns the tag of a mark or of a number, or X for a word whose tag its
    sentence decides. A tagger sees few marks in 500 sentences."""
    if any(c.isalpha() for c in word):
        return "X"
    if any(c.isdigit() for c in word):
        return "NUM"
    return "SYM" if word in "%$£€₹+=°×" else "PUNCT"


def read_corpus(path):
    """Returns the lines of a corpus: lists of (word, tag), a space without a
    tag."""
    lines = []
    for line in path.read_text(encoding="utf-8").split("\n"):
        if line:
            tokens = line.split("\t")
            lines.append([(t, None) if t.isspace() else tuple(t.rsplit("/", 1)) for t in tokens])
    return lines


def encode(tokenizer, lines):
    """Returns the input of a tagger for some lines, and for each line the
    positions of the first piece of its words."""
    words = [[word for word, tag in line if tag] for line in lines]
    batch = tokenizer(
        words,
        is_split_into_words=True,
        padding=True,
        truncation=True,
        max_length=512,
        return_tensors="pt",
    )
    first = []
    for i in range(len(lines)):
        ids = batch.word_ids(i)
        first.append([k for k, w in enumerate(ids) if w is not None and w != ids[k - 1]])
        if len(first[-1]) != len(words[i]):
            sys.exit(f"error: the tagger does not see all words of: {' '.join(words[i])}")
    return batch, first


def train(args):
    """Trains a tagger on a corpus."""
    import torch
    from transformers import BertForTokenClassification, BertTokenizerFast

    random.seed(args.seed)
    torch.manual_seed(args.seed)
    tokenizer = BertTokenizerFast.from_pretrained(args.muril)
    net = BertForTokenClassification.from_pretrained(args.muril, num_labels=len(TAGS))
    lines = read_corpus(args.corpus)
    steps = args.epochs * -(-len(lines) // args.batch)
    # The layer that gives the tags is new and has more to learn: at the rate of
    # the others, the loss after 16 epochs was 1.42, and it is 0.06 with this one.
    groups = [
        {"params": net.bert.parameters(), "lr": 5e-5},
        {"params": net.classifier.parameters(), "lr": 1e-3},
    ]
    optimizer = torch.optim.AdamW(groups, weight_decay=0.01)
    # Up for a tenth of the steps, then down to nothing.
    schedule = torch.optim.lr_scheduler.LambdaLR(
        optimizer, lambda step: min((step + 1) / (0.1 * steps), (steps - step) / (0.9 * steps))
    )
    net.train()
    for epoch in range(args.epochs):
        random.shuffle(lines)
        total = 0.0
        for start in range(0, len(lines), args.batch):
            part = lines[start : start + args.batch]
            batch, first = encode(tokenizer, part)
            labels = torch.full(batch["input_ids"].shape, -100)
            for row, (line, positions) in enumerate(zip(part, first)):
                for position, tag in zip(positions, [tag for _, tag in line if tag]):
                    labels[row, position] = TAGS.index(tag)
            loss = net(**batch, labels=labels).loss
            loss.backward()
            torch.nn.utils.clip_grad_norm_(net.parameters(), 1.0)
            optimizer.step()
            schedule.step()
            optimizer.zero_grad()
            total += loss.item() * len(part)
        print(f"epoch {epoch + 1}: loss {total / len(lines):.4f}", file=sys.stderr)
    net.save_pretrained(args.tagger)
    tokenizer.save_pretrained(args.tagger)


def tag(args):
    """Tags the words of a corpus that have the tag X."""
    import torch
    from transformers import BertForTokenClassification, BertTokenizerFast

    tokenizer = BertTokenizerFast.from_pretrained(args.taggers[0])
    nets = [BertForTokenClassification.from_pretrained(path).eval() for path in args.taggers]
    lines = read_corpus(args.words)
    # Lines of about the same length go together, which takes less padding.
    order = sorted(range(len(lines)), key=lambda i: len(lines[i]))
    counts = Counter()
    with torch.no_grad():
        for start in range(0, len(order), args.batch):
            part = order[start : start + args.batch]
            batch, first = encode(tokenizer, [lines[i] for i in part])
            best = sum(net(**batch).logits.softmax(-1) for net in nets).argmax(-1)
            for row, i in enumerate(part):
                positions = iter(first[row])
                for k, (word, old) in enumerate(lines[i]):
                    if old:
                        new = TAGS[best[row, next(positions)]]
                        lines[i][k] = (word, new if old == "X" else old)
                        counts[lines[i][k][1]] += 1
    with open(args.output, "w", encoding="utf-8", newline="\n") as f:
        for line in lines:
            f.write("\t".join(f"{word}/{t}" if t else word for word, t in line) + "\n")
    print(", ".join(f"{t}: {n}" for t, n in counts.most_common()), file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("choose", help="choose sentences and cut them into words")
    command.add_argument("--sentences", type=int, default=10000)
    command.add_argument("--headings", type=int, default=1000)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("words", type=Path, help="where to write the words")
    command.add_argument("articles", type=Path, help="where to write the title of each line")
    command.add_argument(
        "dumps", type=Path, nargs="+", help="a dump of the Wikipedia, or parts of one"
    )
    command.set_defaults(run=choose)

    command = commands.add_parser("train", help="train a tagger")
    # After 8 epochs, taggers gave no word the tag ADV, which is rare in the news.
    command.add_argument("--epochs", type=int, default=16)
    command.add_argument("--batch", type=int, default=8)
    command.add_argument("--seed", type=int, default=1)
    command.add_argument("muril", type=Path, help="the directory of MuRIL")
    command.add_argument("corpus", type=Path, help="a corpus with tags")
    command.add_argument("tagger", type=Path, help="the directory to write the tagger to")
    command.set_defaults(run=train)

    command = commands.add_parser("tag", help="tag words with the mean of taggers")
    command.add_argument("--batch", type=int, default=32)
    command.add_argument("words", type=Path, help="what `choose` wrote")
    command.add_argument("output", type=Path, help="where to write the corpus")
    command.add_argument("taggers", type=Path, nargs="+", help="the directories of the taggers")
    command.set_defaults(run=tag)

    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
