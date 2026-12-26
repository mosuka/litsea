# Held-out evaluation gold data

Gold-standard segmentation and POS corpora for `litsea evaluate`, converted
from the **test** splits of the Universal Dependencies GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK
treebanks, UD French-GSD, UD Spanish-GSD and UD Portuguese-Alienista, release r2.19 (the bundled models are trained on the
corresponding **train** splits, and the Vietnamese ones on the train and
**dev** splits of VTB, so these files are held-out for them).
UD Classical_Chinese-Kyoto cuts its test split from the same works as its
train split, so the Classical Chinese files measure text from works the
models have seen.
UD Cantonese-HK has only a test split, and the bundled Cantonese models
are trained on it (with the UD Chinese-GSD train split), so the Cantonese
files are **not** held out for them: they score the models on their own
training text. The held-out numbers, from models trained without the
scored document, are in
[Cantonese](../../docs/src/language-support/cantonese.md).
There are no Lao files: the Lao models are trained on HVULao_NLP, whose
sentences come from Lao websites that gave no stated rights to
redistribute them, so `scripts/download_hvulao.sh` and
`scripts/corpus_hvulao.py` rebuild its test split instead (see
[Lao](../../docs/src/language-support/lao.md#rebuilding-the-gold-files)).
The Classical Tibetan files are not from a UD treebank but from the corpus
of the project Tibetan in Digital Communication: the last fifth of the pages
of its four texts. The bundled models are trained on the whole corpus, so
these files are **not** held out for them either. The held-out numbers, from
models trained without the scored texts, are in
[Classical Tibetan](../../docs/src/language-support/classical-tibetan.md#pre-trained-models).

| File | Format | Source |
|------|--------|--------|
| `japanese_gsd_test.txt` | space-separated words | [UD_Japanese-GSD](https://github.com/UniversalDependencies/UD_Japanese-GSD) `ja_gsd-ud-test.conllu` |
| `chinese_gsd_test.txt` | space-separated words | [UD_Chinese-GSD](https://github.com/UniversalDependencies/UD_Chinese-GSD) `zh_gsd-ud-test.conllu` (Traditional characters) |
| `chinese_gsdsimp_test.txt` | space-separated words | [UD_Chinese-GSDSimp](https://github.com/UniversalDependencies/UD_Chinese-GSDSimp) `zh_gsdsimp-ud-test.conllu` (the same sentences in Simplified characters) |
| `korean_gsd_test.tsv` | space-preserving TSV | [UD_Korean-GSD](https://github.com/UniversalDependencies/UD_Korean-GSD) `ko_gsd-ud-test.conllu` |
| `english_ewt_test.tsv` | space-preserving TSV | [UD_English-EWT](https://github.com/UniversalDependencies/UD_English-EWT) `en_ewt-ud-test.conllu` |
| `*_gsd_test_pos.txt` / `chinese_gsdsimp_test_pos.txt` / `english_ewt_test_pos.txt` | `word/POS` | same sources |
| `korean_gsd_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_Korean-GSD `ko_gsd-ud-test.conllu` |
| `english_ewt_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_English-EWT `en_ewt-ud-test.conllu` |
| `thai_tud_test.tsv` | space-preserving TSV | [UD_Thai-TUD](https://github.com/UniversalDependencies/UD_Thai-TUD) `th_tud-ud-test.conllu` |
| `thai_tud_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_Thai-TUD `th_tud-ud-test.conllu` |
| `classical_chinese_kyoto_test.txt` | space-separated words | [UD_Classical_Chinese-Kyoto](https://github.com/UniversalDependencies/UD_Classical_Chinese-Kyoto) `lzh_kyoto-ud-test.conllu` |
| `classical_chinese_kyoto_test_pos.txt` | `word/POS` | same source |
| `classical_chinese_kyoto_test_par.txt` / `classical_chinese_kyoto_test_par_pos.txt` | the same, one paragraph per line | same source |
| `vietnamese_vtb_test.tsv` | space-preserving TSV | [UD_Vietnamese-VTB](https://github.com/UniversalDependencies/UD_Vietnamese-VTB) `vi_vtb-ud-test.conllu` |
| `vietnamese_vtb_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_Vietnamese-VTB `vi_vtb-ud-test.conllu` |
| `cantonese_hk_test.txt` | space-separated words | [UD_Cantonese-HK](https://github.com/UniversalDependencies/UD_Cantonese-HK) `yue_hk-ud-test.conllu` (the whole treebank, Traditional characters) |
| `cantonese_hk_test_pos.txt` | `word/POS` | same source |
| `french_gsd_test.tsv` | space-preserving TSV | [UD_French-GSD](https://github.com/UniversalDependencies/UD_French-GSD) `fr_gsd-ud-test.conllu` |
| `french_gsd_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_French-GSD `fr_gsd-ud-test.conllu` |
| `spanish_gsd_test.tsv` | space-preserving TSV | [UD_Spanish-GSD](https://github.com/UniversalDependencies/UD_Spanish-GSD) `es_gsd-ud-test.conllu` |
| `spanish_gsd_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_Spanish-GSD `es_gsd-ud-test.conllu` |
| `portuguese_alienista_test.tsv` | space-preserving TSV | [UD_Portuguese-Alienista](https://github.com/UniversalDependencies/UD_Portuguese-Alienista) `pt_alienista-ud-test.conllu` |
| `portuguese_alienista_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens | UD_Portuguese-Alienista `pt_alienista-ud-test.conllu` |
| `classical_tibetan_tidc_test.tsv` | space-preserving TSV, one page per line | [classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) at commit ef1be0ab (`mdzangs_blun`, `bu_ston`, `mila`, `marpa`) |
| `classical_tibetan_tidc_test_pos_spaced.tsv` | space-preserving TSV of `word/POS` tokens, one page per line | same source |

The `*_pos_spaced.tsv` files evaluate the Korean and English two-stage POS
models via `litsea evaluate --pos --format tsv`. Since issue #198 those
models are also *trained* on this space-preserving protocol, so these are
the gold files that match both their training and their real input -- use
them for current quality. The `*_gsd_test_pos.txt` / `english_ewt_test_pos.txt`
files measure the older unspaced protocol and are kept for reproducing
previously published numbers. Space tokens in the `_spaced.tsv` files
carry no `/POS` suffix -- CoNLL-U has no UPOS annotation for whitespace,
and they are excluded from scoring regardless (see
[Pre-trained Models](../../docs/src/pre-trained-models.md#korean_posmodel)).
The Thai models are trained and evaluated on the same space-preserving
protocol (issue #332): Thai writes no space between most words, but its
real text does have spaces, between phrases and sentences, so Thai has
only the `.tsv` files.
Japanese and Chinese don't need an equivalent: their real text has no
spaces, so their existing `*_gsd_test_pos.txt` (and
`chinese_gsdsimp_test_pos.txt`) already represents real-world usage.
Cantonese is written without spaces too, so it has the `.txt` files only.
Neither does Classical Chinese, but Kyoto's sentences are short (5.2
characters on average), so its gold also comes with the sentences of a
paragraph on one line (`*_par*.txt`, issue #334), the shape of real
text.
Vietnamese has only the `.tsv` files too (issue #333): it puts a space
between syllables, and a word can span several of them (`sinh viên`), so
only a format that separates the tokens with tabs keeps such a word whole.
A space between two words is a token of its own there, as in the Korean,
English and Thai files.
French has only the `.tsv` files too (issue #437), like English. A token
such as `du` (`de` + `le`), which UD splits into words that do not spell
it, is one token in them, with the tag of its first word (`du/ADP`), as
`scripts/corpus_udtreebank.sh` writes it. The French models are also
trained on UD French-ParisStories and UD French-Rhapsodie (spoken French),
whose test-split numbers are in
[French](../../docs/src/language-support/french.md); their files are not
here.
Spanish has only the `.tsv` files too (issue #474). `del` and `al` are one
token each, as `du` is for French, and a pronoun attached to its verb is a
token of its own, also where the verb gains an accent (`situándo`, `se`).
The Spanish models are also trained on UD Spanish-AnCora, whose license has
unclear points, so its files are not here;
[Spanish](../../docs/src/language-support/spanish.md#pre-trained-models)
gives the commands that rebuild them.
Portuguese has only the `.tsv` files too (issue #465). Contractions such as
`do` are one token each, as `du` is for French, and a pronoun after a hyphen
is a token of its own, with the hyphen (`tornou`, `-se`). The Portuguese
models are trained on five other UD treebanks as well. Their files are not
here, since the rights to their texts are unclear or, for UD
Portuguese-PortJur, they name private persons;
[Portuguese](../../docs/src/language-support/portuguese.md#pre-trained-models)
gives the commands that rebuild them.

## License

Unlike the rest of this repository (MIT), the files in this
directory, but for the Classical Tibetan ones, are derived from the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK, French-GSD, Spanish-GSD and Portuguese-Alienista treebanks and are licensed under
**CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>), the
license of the source treebanks. See each treebank's repository for the
full attribution history. UD Classical_Chinese-Kyoto's `LICENSE.txt` is
CC BY-SA 4.0, while the metadata in its README says "License: PD"; its
files here follow `LICENSE.txt`.

The two Classical Tibetan files are made from the classical-tibetan-corpus
of Edward Garrett, Nathan Hill, Samyo Rode, Nikolai Solmsdorf and Sonam
Wangyal and are licensed under **CC BY 4.0**
(<https://creativecommons.org/licenses/by/4.0/>), the license its README
gives. The changes: the CoNLL-U files are converted to tab-separated tokens,
the spaces of the raw text are put back, and words without a tag get the tag
`X`.

## Regenerating

With a UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK/French-GSD/Spanish-GSD/Portuguese-Alienista checkout of release r2.19 (e.g. via
`scripts/download_udtreebank.sh`, which clones that release unless `-r`
names another; `-l zh-hans` clones GSDSimp, `-l th` clones TUD,
`-l lzh` clones Kyoto, `-l vi` clones VTB, `-l yue` clones
Cantonese-HK, `-l fr` clones French-GSD, `-l es-gsd` clones
Spanish-GSD and `-l pt-alienista` clones Portuguese-Alienista), these commands rebuild the
files byte for byte. Other
releases need not: r2.18 tags three words of the Korean-GSD test split
differently, which changes `korean_gsd_test_pos.txt` and
`korean_gsd_test_pos_spaced.tsv` (issue #387).

```sh
bash scripts/corpus_udtreebank.sh    <ud>/ja_gsd-ud-test.conllu resources/eval/japanese_gsd_test.txt
bash scripts/corpus_udtreebank.sh    <ud>/zh_gsd-ud-test.conllu resources/eval/chinese_gsd_test.txt
bash scripts/corpus_udtreebank.sh    <ud>/zh_gsdsimp-ud-test.conllu resources/eval/chinese_gsdsimp_test.txt
bash scripts/corpus_udtreebank.sh -s <ud>/ko_gsd-ud-test.conllu resources/eval/korean_gsd_test.tsv
bash scripts/corpus_udtreebank.sh -s <ud>/en_ewt-ud-test.conllu resources/eval/english_ewt_test.tsv
bash scripts/corpus_udtreebank.sh -s <ud>/th_tud-ud-test.conllu resources/eval/thai_tud_test.tsv
bash scripts/corpus_udtreebank.sh -p <ud>/ja_gsd-ud-test.conllu resources/eval/japanese_gsd_test_pos.txt
# (likewise -p for zh / zh_gsdsimp / ko / en, the last two writing
# chinese_gsdsimp_test_pos.txt and english_ewt_test_pos.txt)
bash scripts/corpus_udtreebank.sh -p -s <ud>/ko_gsd-ud-test.conllu resources/eval/korean_gsd_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/en_ewt-ud-test.conllu resources/eval/english_ewt_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/th_tud-ud-test.conllu resources/eval/thai_tud_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh       <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test.txt
bash scripts/corpus_udtreebank.sh -p    <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test_pos.txt
bash scripts/corpus_udtreebank.sh -j    <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test_par.txt
bash scripts/corpus_udtreebank.sh -p -j <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test_par_pos.txt
bash scripts/corpus_udtreebank.sh -s    <ud>/vi_vtb-ud-test.conllu resources/eval/vietnamese_vtb_test.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/vi_vtb-ud-test.conllu resources/eval/vietnamese_vtb_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh       <ud>/yue_hk-ud-test.conllu resources/eval/cantonese_hk_test.txt
bash scripts/corpus_udtreebank.sh -p    <ud>/yue_hk-ud-test.conllu resources/eval/cantonese_hk_test_pos.txt
bash scripts/corpus_udtreebank.sh -s    <ud>/fr_gsd-ud-test.conllu resources/eval/french_gsd_test.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/fr_gsd-ud-test.conllu resources/eval/french_gsd_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh -s    <ud>/es_gsd-ud-test.conllu resources/eval/spanish_gsd_test.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/es_gsd-ud-test.conllu resources/eval/spanish_gsd_test_pos_spaced.tsv
bash scripts/corpus_udtreebank.sh -s    <ud>/pt_alienista-ud-test.conllu resources/eval/portuguese_alienista_test.tsv
bash scripts/corpus_udtreebank.sh -p -s <ud>/pt_alienista-ud-test.conllu resources/eval/portuguese_alienista_test_pos_spaced.tsv
# The same -p -s mode produces the *training* corpora for the Korean,
# English and Thai POS models, and -s the one for thai.model; run them
# over the train split instead (issues #198 and #332). The Vietnamese
# training corpora take the train and dev splits and two more steps
# (issue #333, see Pre-trained Models).
```

The Classical Tibetan files come from their own scripts:

```sh
tib=$(bash scripts/download_tibetan.sh -o /tmp)
scripts/corpus_tibetan.py --part tail --lines pages "$tib" resources/eval/classical_tibetan_tidc_test.tsv
scripts/corpus_tibetan.py --pos --part tail --lines pages "$tib" resources/eval/classical_tibetan_tidc_test_pos_spaced.tsv
```
