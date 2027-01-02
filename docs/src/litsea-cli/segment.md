# segment

Segment text into words using a trained model. A POS model gives each word its
UPOS tag too. The model knows its language and its kind, so neither is an
option.

## Usage

```sh
echo "text" | litsea segment [OPTIONS] <MODEL_URI>
```

## Arguments

| Argument | Description |
|----------|------------|
| `MODEL_URI` | Path or URL to the trained model file. Supports: local file paths, `file://`, `http://`, `https://` |

## Options

| Option | Default | Description |
|--------|---------|------------|
| `--no-pos` | off | Leave out the tags of a POS model, so that it gives the words alone. A segmentation model has none to leave out |
| `--format <FORMAT>` | `space` | Output format (issue #358): `space` separates the tokens with single spaces; `tsv` separates them with tabs, the format that `evaluate` and `train` read (see [Tab-Separated Output](#tab-separated-output---format-tsv)). With `tsv`, an input line that still contains a tab once trimmed is an error |
| `--threads <N>` | `1` | Number of worker threads for batch segmentation (issue #185). The default keeps the single-threaded behavior; with `N > 1`, input lines are segmented in parallel and written in input order, so the output is byte-identical either way (with the tags of a POS model too). Wall-clock time for large inputs drops with core count; single-line latency is unchanged. `N` must be from 1 to 65535; `--threads 0` is rejected |
| `--user-words <FILE>` | none | User dictionary (issues #263, #264, #276): a UTF-8 file with one word per line, optionally followed by a TAB and a UPOS tag. Every occurrence of a registered word is emitted as one token — a boundary at each edge, none inside; overlapping occurrences are resolved leftmost-longest. With a POS model, a token that is a tagged word gets the registered tag; a tagged word of one character changes no boundary and retags only the tokens that are exactly that character. Untagged words of one character and empty lines are ignored |
| `--user-words-gate <RATIO>` | none | Flip-ratio gate for `--user-words`, in `0.0..=1.0`: an occurrence is applied only if the share of the model's margin it would overturn is at most `RATIO` (`0` = only where the model already agrees, `1` = always). Requires `--user-words` |

## Input / Output

- **Input**: Reads from stdin line by line; a line can hold one sentence or
  several. A byte order mark at
  the start of the input is ignored (issue #281). Each line is trimmed of
  leading and trailing whitespace; empty and whitespace-only lines are
  skipped.
- **Output**: Writes to stdout, one line per non-empty input line, with the
  tokens separated by a single space. With the model of a language whose
  text has spaces, such as Korean or English, a space between two words is a
  token of its own, so it appears between two separator spaces (see the
  English example below). A Vietnamese word can contain spaces, and prints
  with them as one space each (see the Vietnamese example below). With
  `--format tsv` the tokens are separated by tabs instead, so the two read
  apart (see [Tab-Separated Output](#tab-separated-output---format-tsv)).
- **Pipelines**: A downstream consumer closing the pipe early (e.g.
  `litsea segment model | head -1`) terminates the command successfully
  (exit code 0), so `segment` composes cleanly in shell pipelines.

## Examples

**Japanese:**

```sh
echo "LitseaはTinySegmenterを参考に開発された。" \
  | litsea segment ./models/japanese.model
```

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 。
```

**Chinese:**

```sh
echo "中文分词测试。" | litsea segment ./models/chinese.model
```

**Korean:**

```sh
echo "한국어 단어 분할 테스트입니다." \
  | litsea segment ./models/korean.model
```

**English:**

```sh
echo "I don't know." | litsea segment ./models/english.model
```

```text
I   do n't   know .
```

**Thai:**

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai.model
```

```text
วัน นี้ อากาศ ดี มาก   ฉัน จะ ไป เดิน เล่น
```

**Classical Chinese:**

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
```

```text
學 而 時 習 之 不 亦 說 乎
```

**Vietnamese:**

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment ./models/vietnamese.model
```

```text
Tôi   là   sinh viên   trường   Đại học   Kinh tế   Hà Nội .
```

`sinh viên`, `Đại học`, `Kinh tế` and `Hà Nội` are words of two
syllables: one space inside a word, three between two words. With
a POS model, the tag after each word marks where it ends (see
[Vietnamese](../language-support/vietnamese.md#words-that-contain-spaces)),
and with `--format tsv`, the tabs between the tokens (see
[Tab-Separated Output](#tab-separated-output---format-tsv)).

**Cantonese:**

```sh
echo "佢唔係我嘅朋友。" | litsea segment ./models/cantonese.model
```

```text
佢 唔 係 我 嘅 朋友 。
```

**Lao:**

```sh
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment ./models/lao.model
```

```text
ມື້ນີ້ ອາກາດ ດີ ຫຼາຍ   ຂ້ອຍ ຈະ ໄປ ຫຼິ້ນ
```

**French:**

```sh
echo "L’école est fermée aujourd’hui." | litsea segment ./models/french.model
```

```text
L’ école   est   fermée   aujourd’hui .
```

As in Thai, the space of the input is a token of its own, printed between
two separators.

**Spanish:**

```sh
echo "Voy a comprarlo mañana." | litsea segment ./models/spanish.model
```

```text
Voy   a   comprar lo   mañana .
```

A pronoun attached to its verb is a token of its own.

**Portuguese:**

```sh
echo "Ela tornou-se médica em 2010." | litsea segment ./models/portuguese.model
```

```text
Ela   tornou -se   médica   em   2010 .
```

A pronoun after a hyphen is a token of its own, with the hyphen.

**Russian:**

```sh
echo "Он родился в 1990 году в Москве." | litsea segment ./models/russian.model
```

```text
Он   родился   в   1990   году   в   Москве .
```

**German:**

```sh
echo "Sie kam am 3. Mai 1990 nach Köln." | litsea segment ./models/german.model
```

```text
Sie   kam   am   3.   Mai   1990   nach   Köln .
```

**Persian:**

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment ./models/persian.model
```

```text
این   چی ست ؟   آن   کتاب   من   است .
```

`چیست` (what is) is two words, `چی` and `ست`.

**Indonesian:**

```sh
echo "Rumahnya terletak di Jakarta." | litsea segment ./models/indonesian.model
```

```text
Rumah nya   terletak   di   Jakarta .
```

`Rumahnya` (his house) is two words, `Rumah` and `nya`.

**Hebrew:**

```sh
echo "הילדים הלכו לבית הספר." | litsea segment ./models/hebrew.model
```

```text
ה ילדים   הלכו   ל בית   ה ספר .
```

**Turkish:**

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
```

```text
Dün   evde ki   kitabı   okuyordum ,   çok   güzel di .
```

`güzeldi` (was beautiful) is two words, `güzel` and `di`.

**Romanian:**

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian.model
```

```text
Ana   și- a   luat   cartea .   Mi- a   dat -o   ieri .
```

The words that a hyphen joins are words of their own: `și-a` is `și-` and `a`, and `dat-o`
is `dat` and `-o`.

**Dutch:**

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
```

```text
's   Avonds   las   dr.   Bos   zo'n   boek .   Hij   vond   het   mooi .
```

A word keeps its apostrophe (`'s`, `zo'n`) and an abbreviation its period (`dr.`), and the
period that ends a sentence is a word of its own.

**Czech:**

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech.model
```

```text
Dne   31 .   října   přijel   dr .   Novák ,   je - li   to   pravda .
```

As in the Czech treebanks, the period of an abbreviation (`dr.`) or an ordinal (`31.`) is a word of
its own, and so is a hyphen.

**Italian:**

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian.model
```

```text
Dopo   l' esame   il   dott.   Rossi   vuole   andar se ne .
```

An elided word keeps its apostrophe (`l'`) and an abbreviation its period (`dott.`), and each
pronoun after a verb is a word of its own (`andar`, `se`, `ne`).

**Hindi:**

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi.model
```

```text
डॉ.   शर्मा   अपने   माता - पिता   के   साथ   दिल्ली   गए ।
```

An abbreviation keeps its period (`डॉ.`), and the danda at the end of a sentence (`।`) and a hyphen are
words of their own.

**Arabic:**

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic.model
```

```text
و قال   د.   سامي   إن ه   س يكتب   ل هم   رسالة   بعد   عودت ه   إلى   بيت ه .
```

"And" (`و`), the `س` of the future and the pronouns after a word (`ه`, `هم`) are words of their own, though they
are written together with it. The article (`ال`) is not.

**Afrikaans:**

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
```

```text
Ds.   Botha   het   nie   'n   foto   van   die   Suid-Afrikaanse   skool   gekry   nie .
```

The article `'n`, the abbreviation `Ds.` (reverend) and the compound `Suid-Afrikaanse` (South African) are one word
each.

**Marathi:**

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi.model
```

```text
डॉ.   पाटील   यांनी   काल   पुण्यात   आई - वडिलांना   एक   पुस्तक   दिले .
```

The abbreviation `डॉ.` (Dr.) is one word with its period, and `आई-वडिलांना` (to the parents) is two words and a
hyphen. The ending of `पुण्यात` (in Pune) is a part of the word.

**Polish:**

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish.model
```

```text
Kupił em   książkę   przed   oddziałem   banku   i   chciał by m   ją   przeczytać .
```

`Kupiłem` (I bought) is the verb and its ending, and `chciałbym` (I would like) is `chciał`, `by` and `m`, while
`oddziałem` (by a branch), with the same last letters, is one word.

**Classical Tibetan:**

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment ./models/classical_tibetan.model
```

```text
འདི་ སྐད་ བདག་ གིས་ ཐོས་པ འི་ དུས་ གཅིག་ ན །
```

**Processing a file:**

```sh
cat input.txt | litsea segment ./models/japanese.model > output.txt
```

**Loading a model from a URL:**

```sh
echo "テスト文です。" \
  | litsea segment https://example.com/models/japanese.model
```

## POS-Tagged Segmentation

A POS model, which `train --pos` makes, gives every word its UPOS tag. With
`--no-pos` it gives the words alone.

### Output Format

Each token is output in `word/POS` format, with a tag of the UPOS tag set.

```sh
echo "今日はいい天気ですね。" \
  | litsea segment ./models/japanese_pos.model
```

```text
今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

```sh
echo "今日はいい天気ですね。" \
  | litsea segment --no-pos ./models/japanese_pos.model
```

```text
今日 は いい 天気 です ね 。
```

### Processing a File

```sh
cat input.txt | litsea segment ./models/japanese_pos.model > output.txt
```

## Tab-Separated Output (`--format tsv`)

With `--format tsv`, `segment` writes the same tokens separated by tabs
instead of spaces, so a space inside a word and a space token between
two words read apart in every language. Here the tabs are shown as `|`:

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." \
  | litsea segment --format tsv ./models/vietnamese.model | tr '\t' '|'
```

```text
Tôi| |là| |sinh viên| |trường| |Đại học| |Kinh tế| |Hà Nội|.
```

With a POS model, every token is `word/POS`, the space tokens included:

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." \
  | litsea segment --format tsv ./models/vietnamese_pos.model | tr '\t' '|'
```

```text
Tôi/PRON| /X|là/AUX| /X|sinh viên/NOUN| /X|trường/NOUN| /X|Đại học/NOUN| /X|Kinh tế/PROPN| /X|Hà Nội/PROPN|./PUNCT
```

The output is the space-preserving TSV that
[`evaluate`](evaluate.md) and
[`train`](train.md) read (tagged with a POS model), so a model's output can be scored as, or corrected into, a
gold or training corpus.

A tab cannot be written inside a token, and no litsea corpus format can
hold one. With `--format tsv`, an input line that still contains a tab
once trimmed ends the command with exit code 1 and an error on stderr;
the lines before it are written, with or without `--threads`:

```sh
printf 'I am here.\nWe\tgo.\n' | litsea segment --format tsv ./models/english.model | tr '\t' '|'
```

```text
I| |am| |here|.
Error: input line 2 contains a tab, which --format tsv cannot write inside a token; replace the tabs first (for example with tr '\t' ' ')
```

Replace the tabs first, for example with
`tr '\t' ' ' < input.txt | litsea segment --format tsv ...`. Without
`--format tsv`, a tab is segmented like any other character.

## Parallel Batch Segmentation (`--threads`)

Sentences are independent, so batch throughput scales with cores without
any engine change: lines are read in chunks, each chunk is split across
the workers (each holding its own reusable segmentation buffer), and the
outputs are written strictly in input order.

```sh
litsea segment --threads 8 ./models/japanese.model < corpus.txt > segmented.txt
```

`--threads 1` (the default) uses exactly the previous sequential loop.
Note `cargo bench -- external_corpus` remains a single-threaded *engine*
measurement — CLI-level thread scaling and engine throughput are different
numbers and should not be compared directly (see
[Benchmarking](../advanced/benchmarking.md)).

## User Dictionary (`--user-words`)

A user dictionary forces registered words to come out as single tokens
without retraining (issue #263). The file is UTF-8 with one word per line.
A byte order mark at the start of the file is ignored (issue #275);
otherwise only the line terminator is stripped, so a word keeps every
character as written (it is compared in Unicode NFC, like the input; see
[Input Normalization](../litsea/segmenter.md#input-normalization)), empty
lines are skipped, and there is no comment syntax. Words of one character are ignored unless they carry a tag. A word
may be followed by a TAB and a UPOS tag for a POS model (see [Tagged
Entries](#tagged-entries)).

```sh
printf '雪だるま\n新幹線\n' > words.txt
printf '雪だるまを作る\n新幹線で帰る\n' \
  | litsea segment --user-words words.txt ./models/japanese.model
```

```text
雪だるま を 作る
新幹線 で 帰る
```

Without the dictionary `japanese.model` produces `雪 だる ま を 作る` and
`新 幹線 で 帰る`. The dictionary works with a POS model (an untagged word is
tagged like any other word: `雪だるま/NOUN を/ADP 作る/VERB` here) and with
`--threads`, whose output stays byte-identical to the sequential run.

In languages whose words split runs of letters, such as Japanese and
Chinese, matching is context-free: a registered word is applied wherever its
characters occur, so a two-character fragment such as `って` registered as a
word breaks every other word it occurs in. For dictionaries with short or
ambiguous entries, `--user-words-gate RATIO` applies an occurrence only if
the share of the model's margin it would overturn is at most `RATIO`. With
`--user-words-gate 0` the example above comes out as the model's own `雪 だる ま
を 作る`, because the model disagrees with the word there.

In languages whose words are made of whole runs of letters, digits,
combining marks and zero-width joiners and non-joiners, such as English and
Korean, an occurrence must start and end at the edge of such a run (issue #357; [How Languages
Differ](../language-support/overview.md#how-languages-differ) lists them):
`New York` is applied next to a comma but not inside `New Yorkshire`.

```sh
printf 'New York\n' > words.txt
printf 'I visited New York, then left.\nI visited New Yorkshire.\n' \
  | litsea segment --user-words words.txt ./models/english.model
```

```text
I   visited   New York ,   then   left .
I   visited   New   Yorkshire .
```

See [Segmenter](../litsea/segmenter.md) ("User Dictionary") for the full
semantics.

### Tagged Entries

A line may carry a UPOS tag after a TAB (`word<TAB>UPOS`, issue #264).
With a POS model, every token that is a tagged word gets the registered tag
instead of the tagger's — whether the model's lexicon would have fixed the
tag or its tagger would have decided it — and every other token keeps the
tagger's tag. Without tags in the output, the tags change nothing.

```sh
printf 'チャットGPT\tPROPN\nポケモン\tPROPN\n雪だるま\n' > words.txt
printf 'チャットGPTに聞く\nポケモンを集める\n雪だるまを作る\n' \
  | litsea segment --user-words words.txt ./models/japanese_pos.model
```

```text
チャットGPT/PROPN に/ADP 聞く/VERB
ポケモン/PROPN を/ADP 集める/VERB
雪だるま/NOUN を/ADP 作る/VERB
```

Registered without tags, `チャットGPT` and `ポケモン` come out as `NOUN`. An
occurrence that `--user-words-gate` rejects, or one that is refused because
it is inside such a run, still gets its tag if the model emits it exactly as
registered anyway.

A tagged word of one character (issue #276) changes no boundary: only a
token that is exactly that character gets the tag, while the character
inside a longer token keeps the tagger's. It suits a one-character name or
a symbol that the training data lacks:

```sh
printf '楓\tPROPN\n★\tSYM\n' > words.txt
printf '楓が笑った。\n★が三つ付いた。\n' \
  | litsea segment --user-words words.txt ./models/japanese_pos.model
```

```text
楓/PROPN が/ADP 笑っ/VERB た/AUX 。/PUNCT
★/SYM が/ADP 三/NUM つ/NOUN 付い/VERB た/AUX 。/PUNCT
```

Without the file, the model gives `楓/NOUN` and `★/PUNCT`. A tag is
context-free, so an entry for a function word such as `で` or `に` retags
it in every sentence, whatever its role there. An untagged word of one
character is ignored.

A line is split at its first TAB. The tag is trimmed of surrounding
whitespace (so a trailing CR or space is accepted) and must be one of the
17 UPOS tags, written in upper case; the word itself is still taken as
written. A word may appear on several lines, but giving it two different
tags is an error, while an untagged repetition keeps the tag. The file is
validated with every model, and every error names the line:

| Line | Error |
| --- | --- |
| `<TAB>NOUN` | empty word before the TAB |
| `word<TAB>NOUN<TAB>X` | too many columns |
| `word<TAB>` | empty UPOS tag |
| `word<TAB>Noun` | unknown UPOS tag |
| `word<TAB>NOUN` after `word<TAB>PROPN` | the word is tagged differently on two lines |

```text
Error: user dictionary words.txt, line 2: unknown UPOS tag "Noun" (expected one of ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X)
```

## Notes

- A model of Litsea 0.20 or earlier does not name its language and is refused (see [Compatibility](../advanced/model-file-format.md#compatibility))
- The CLI loads models through the async URI API and supports HTTP/HTTPS with TLS (rustls); the library also offers synchronous local loading (`Model::open`)
- The model URI may be a plain file path, a `file://` URI, or an `http://` / `https://` URL; any other scheme fails with `Error: invalid input: Invalid model scheme: <scheme>`
