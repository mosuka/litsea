"""What the scripts share that make text to train on from a Wikipedia
(corpus_hindi.py, corpus_arabic.py, corpus_afrikaans.py and corpus_marathi.py): the
articles of a dump, the choice of the lines, the corpus format with its tags, and the
training and the use of a tagger."""

import bz2
import random
import re
import sys
import unicodedata
from collections import Counter

# ----------------------------------------------------------------------------
# From the dump to lines
# ----------------------------------------------------------------------------

# What a stream of bzip2 starts with. A multistream dump has one per 100 pages,
# so that a part of the file can be read from the first one in it.
STREAM = b"BZh91AY&SY"

LINK = re.compile(r"\[\[(?:[^\]|]*\|)?|\]\]")
# What a line of prose does not have: a rest of markup, or a web address.
MARKUP = re.compile(r"[{}|=<>\[\]\x01;\t]|&\w|https?:")
# What can be an e-mail address or a telephone number: some articles tell how to
# reach a person. Other numbers of seven digits without a comma are rare.
CONTACT = re.compile(
    r"\w@\w|(?<![\d.])\d{7}|\+\d\d[ -]?\d|\d\)?[ -]+\d{6}|\d{3}[ -]\d{4}[ -]\d{4}"
)
# Characters that show nothing: a soft hyphen, a zero-width space, marks of the
# direction of the text and a byte order mark. The two joiners are not here,
# which change the letters around them.
INVISIBLE = re.compile("[\u00ad\u200b\u200e\u200f\u202a-\u202e\u2060-\u2069\ufeff]")
# Two or three apostrophes are markup. Three before an `n` are two and that of the
# article of Afrikaans ('''n Man'': 'n Man), as MediaWiki reads them.
ARTICLE = re.compile(r"'{3,}n(?![\w'])")
HEADING = re.compile(r"^==+([^=\n]+)==+\s*$", re.M)


def combining_marks():
    """Returns the combining marks of all scripts as ranges for a character class.

    To `re`, they are not word characters, which alone would cut a word of another
    script at each of its vowel signs (the Bengali মুক is three characters, the second
    one a mark). Those that are written on symbols are left out.
    """
    ranges = []
    for code in range(0x300, 0x1F000):
        on_symbols = 0x20D0 <= code <= 0x20FF or 0xFE00 <= code <= 0xFE0F
        if unicodedata.category(chr(code)).startswith("M") and not on_symbols:
            if ranges and ranges[-1][1] == code - 1:
                ranges[-1][1] = code
            else:
                ranges.append([code, code])
    return "".join(f"{chr(first)}-{chr(last)}" for first, last in ranges)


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
    text = re.sub(r"'''?", "", ARTICLE.sub("\x02n", text)).replace("\x02", "'")
    text = LINK.sub("", text)
    text = text.replace("&amp;nbsp;", "\u00a0").replace("&amp;zwnj;", "\u200c")
    text = text.replace("&quot;", '"').replace("&amp;amp;", "&")
    return unicodedata.normalize("NFC", INVISIBLE.sub("", text))


def headings_of(title, text):
    """Yields the title and the headings of an article without markup."""
    for heading in [title] + [match.strip() for match in HEADING.findall(text)]:
        if not MARKUP.search(heading):
            yield unicodedata.normalize("NFC", INVISIBLE.sub("", heading))


def sentences(words, final, closing):
    """Yields the sentences of a paragraph as lists of words.

    A sentence ends before a space, after a mark of `final` and at most one of
    `closing`.
    """
    sentence = []
    for word in words:
        sentence.append(word)
        if word.isspace() and len(sentence) > 1:
            last = sentence[-3] if sentence[-2] in closing and len(sentence) > 2 else sentence[-2]
            if last in final:
                yield sentence[:-1]
                sentence = []
    if sentence:
        yield sentence


# ----------------------------------------------------------------------------
# The choice
# ----------------------------------------------------------------------------

# At most this many lines may end with the same four words: the Wikipedia has
# many articles that a program wrote.
SAME_END = 3


def without_spaces(words):
    return [word for word in words if not word.isspace()]


class Choice:
    """The lines chosen so far, and what they have."""

    def __init__(self, candidates, forms):
        """candidates are the lines, as tuples of words, and forms gives the forms
        of a line that are rare in text, each with the number of lines to choose
        for it."""
        self.form_list = forms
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
        self.forms.update({form for form, _ in self.form_list(line)}.union(extra))

    def has_rare_words(self, words, few):
        """Whether two of the words are in fewer than `few` of the lines chosen,
        of the ones that the source has five times or more."""
        return sum(self.words[w] < few and self.in_source[w] >= 5 for w in set(words)) >= 2

    def is_usable(self, form):
        """Whether to choose lines for a form."""
        return True

    def take_forms(self, order):
        """Takes sentences with the forms that text seldom has, first those that
        also have words that the choice does not have yet."""
        for only_new in (True, False):
            for line in order:
                if only_new and not self.has_rare_words(without_spaces(line), 1):
                    continue
                for form, enough in self.form_list(line):
                    if self.forms[form] < enough and self.is_usable(form):
                        self.take(line)
                        break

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


# ----------------------------------------------------------------------------
# Corpora
# ----------------------------------------------------------------------------

TAGS = "NOUN PROPN VERB AUX ADJ ADV ADP PRON DET CCONJ SCONJ PART NUM INTJ PUNCT SYM X".split()


def mark_tag(word):
    """Returns the tag of a mark or of a number, or X for a word whose tag its
    sentence decides. A tagger sees few marks in 500 sentences."""
    if any(c.isalpha() for c in word):
        return "X"
    if any(c.isdigit() for c in word):
        return "NUM"
    return "SYM" if word in "%٪$£€¥₹+=°×" else "PUNCT"


def read_corpus(path):
    """Returns the lines of a corpus: lists of (word, tag), a space without a
    tag."""
    lines = []
    for line in path.read_text(encoding="utf-8").split("\n"):
        if line:
            tokens = line.split("\t")
            lines.append([(t, None) if t.isspace() else tuple(t.rsplit("/", 1)) for t in tokens])
    return lines


def write_corpus(path, lines):
    """Writes lines as read_corpus returns them."""
    texts = [[f"{word}/{tag}" if tag else word for word, tag in line] for line in lines]
    write_lines(path, ["\t".join(text) for text in texts])


def write_lines(path, lines):
    """Writes lines of text, with the same line ends on every system."""
    with open(path, "w", encoding="utf-8", newline="\n") as file:
        file.writelines(f"{line}\n" for line in lines)


# ----------------------------------------------------------------------------
# Taggers
# ----------------------------------------------------------------------------


def fit(net, body, head, lines, epochs, batch, loss_of):
    """Trains a tagger.

    body is the language model in the tagger and head the layers on top of it,
    and loss_of gives the loss of the tagger on some of the lines.
    """
    import torch

    steps = epochs * -(-len(lines) // batch)
    # The layer that gives the tags is new and has more to learn: at the rate of
    # the others, the loss of a tagger of Hindi after 16 epochs was 1.42, and it
    # is 0.06 with this one.
    groups = [{"params": body.parameters(), "lr": 5e-5}, {"params": head.parameters(), "lr": 1e-3}]
    optimizer = torch.optim.AdamW(groups, weight_decay=0.01)
    # Up for a tenth of the steps, then down to nothing.
    schedule = torch.optim.lr_scheduler.LambdaLR(
        optimizer, lambda step: min((step + 1) / (0.1 * steps), (steps - step) / (0.9 * steps))
    )
    net.train()
    for epoch in range(epochs):
        random.shuffle(lines)
        total = 0.0
        for start in range(0, len(lines), batch):
            part = lines[start : start + batch]
            loss = loss_of(part)
            loss.backward()
            torch.nn.utils.clip_grad_norm_(net.parameters(), 1.0)
            optimizer.step()
            schedule.step()
            optimizer.zero_grad()
            total += loss.item() * len(part)
        print(f"epoch {epoch + 1}: loss {total / len(lines):.4f}", file=sys.stderr)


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


def scores(net, batch, bf16):
    """Returns the scores that a tagger gives the tags of each piece.

    With bf16, it computes in numbers of 16 bits, which takes a processor that
    has them a third of the time.
    """
    import torch

    with torch.autocast("cpu", dtype=torch.bfloat16, enabled=bf16, cache_enabled=False):
        return net(**batch).logits.float()


def train_tagger(net, body, tokenizer, lines, epochs, batch, bf16=False):
    """Trains a tagger of words on the lines of a corpus. body is the language
    model in it."""
    import torch

    def loss_of(part):
        pieces, first = encode(tokenizer, part)
        labels = torch.full(pieces["input_ids"].shape, -100)
        for row, (line, positions) in enumerate(zip(part, first)):
            for position, tag in zip(positions, [tag for _, tag in line if tag]):
                labels[row, position] = TAGS.index(tag)
        logits = scores(net, pieces, bf16)
        return torch.nn.functional.cross_entropy(logits.view(-1, len(TAGS)), labels.view(-1))

    fit(net, body, net.classifier, lines, epochs, batch, loss_of)


def tag_words(nets, tokenizer, lines, batch, bf16=False):
    """Gives the words of the lines that have the tag X a tag, by the mean of
    several taggers, and returns how many words have each tag."""
    import torch

    # Lines of about the same length go together, which takes less padding.
    order = sorted(range(len(lines)), key=lambda i: len(lines[i]))
    counts = Counter()
    with torch.no_grad():
        for start in range(0, len(order), batch):
            part = order[start : start + batch]
            pieces, first = encode(tokenizer, [lines[i] for i in part])
            means = sum(scores(net, pieces, bf16).softmax(-1) for net in nets)
            # Every mark has its tag already, so a word with the tag X is none.
            means[..., TAGS.index("PUNCT")] = -1
            best = means.argmax(-1)
            for row, i in enumerate(part):
                positions = iter(first[row])
                for k, (word, old) in enumerate(lines[i]):
                    if old:
                        new = TAGS[best[row, next(positions)]]
                        lines[i][k] = (word, new if old == "X" else old)
                        counts[lines[i][k][1]] += 1
    return counts
