# Held-out evaluation gold data

Gold-standard segmentation and POS corpora for `litsea evaluate`, converted
from the **test** splits of the Universal Dependencies GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK
treebanks, UD French-GSD, UD Spanish-GSD, UD Portuguese-Alienista, UD Russian-GSD, UD German-PUD, UD Indonesian-PUD, UD Hebrew-IAHLTwiki, UD Turkish-PUD, UD Romanian-RRT, UD Dutch-LassySmall, UD Czech-PUD, UD Italian-PUD, UD Hindi-PUD, UD Arabic-PUD, UD Afrikaans-AfriBooms, UD Marathi-UFAL and UD Polish-PUD, release r2.19 (the bundled models are trained on the
corresponding **train** splits, and the Vietnamese ones on the train and
**dev** splits of VTB, so these files are held-out for them).
UD Classical_Chinese-Kyoto cuts its test split from the same works as its
train split, so the Classical Chinese files measure text from works the
models have seen.
UD Cantonese-HK has only a test split, and the bundled Cantonese models
are trained on it (with the UD Chinese-GSD train split), so the Cantonese
file is **not** held out for them: it scores the models on their own
training text. The held-out numbers, from models trained without the
scored document, are in
[Cantonese](../../docs/src/language-support/cantonese.md).
There is no Lao file: the Lao models are trained on HVULao_NLP, whose
sentences come from Lao websites that gave no stated rights to
redistribute them, so `scripts/corpus/download_hvulao.sh` and
`scripts/corpus/corpus_hvulao.py` rebuild its test split instead (see
[Lao](../../docs/src/language-support/lao.md#rebuilding-the-gold-files)).
There is no Persian file either: the terms of the treebank that UD
Persian-PerDT was made from did not allow redistribution, and its sentences name
persons in the news. The commands that rebuild the test split are in
[Persian](../../docs/src/language-support/persian.md#pre-trained-models).
The Classical Tibetan file is not from a UD treebank but from the corpus
of the project Tibetan in Digital Communication: the last fifth of the pages
of its four texts. The bundled models are trained on the whole corpus, so
this file is **not** held out for them either. The held-out numbers, from
models trained without the scored texts, are in
[Classical Tibetan](../../docs/src/language-support/classical-tibetan.md#pre-trained-models).

| File | Source |
|------|--------|
| `japanese_gsd_test.tsv` | [UD_Japanese-GSD](https://github.com/UniversalDependencies/UD_Japanese-GSD) `ja_gsd-ud-test.conllu` |
| `chinese_gsd_test.tsv` | [UD_Chinese-GSD](https://github.com/UniversalDependencies/UD_Chinese-GSD) `zh_gsd-ud-test.conllu` (Traditional characters) |
| `chinese_gsdsimp_test.tsv` | [UD_Chinese-GSDSimp](https://github.com/UniversalDependencies/UD_Chinese-GSDSimp) `zh_gsdsimp-ud-test.conllu` (the same sentences in Simplified characters) |
| `classical_chinese_kyoto_test.txt` | [UD_Classical_Chinese-Kyoto](https://github.com/UniversalDependencies/UD_Classical_Chinese-Kyoto) `lzh_kyoto-ud-test.conllu` |
| `classical_chinese_kyoto_test_par.txt` | the same source, one paragraph per line |
| `cantonese_hk_test.tsv` | [UD_Cantonese-HK](https://github.com/UniversalDependencies/UD_Cantonese-HK) `yue_hk-ud-test.conllu` (the whole treebank, Traditional characters) |
| `korean_gsd_test.tsv` | [UD_Korean-GSD](https://github.com/UniversalDependencies/UD_Korean-GSD) `ko_gsd-ud-test.conllu` |
| `english_ewt_test.tsv` | [UD_English-EWT](https://github.com/UniversalDependencies/UD_English-EWT) `en_ewt-ud-test.conllu` |
| `thai_tud_test.tsv` | [UD_Thai-TUD](https://github.com/UniversalDependencies/UD_Thai-TUD) `th_tud-ud-test.conllu` |
| `vietnamese_vtb_test.tsv` | [UD_Vietnamese-VTB](https://github.com/UniversalDependencies/UD_Vietnamese-VTB) `vi_vtb-ud-test.conllu` |
| `french_gsd_test.tsv` | [UD_French-GSD](https://github.com/UniversalDependencies/UD_French-GSD) `fr_gsd-ud-test.conllu` |
| `spanish_gsd_test.tsv` | [UD_Spanish-GSD](https://github.com/UniversalDependencies/UD_Spanish-GSD) `es_gsd-ud-test.conllu` |
| `portuguese_alienista_test.tsv` | [UD_Portuguese-Alienista](https://github.com/UniversalDependencies/UD_Portuguese-Alienista) `pt_alienista-ud-test.conllu` |
| `russian_gsd_test.tsv` | [UD_Russian-GSD](https://github.com/UniversalDependencies/UD_Russian-GSD) `ru_gsd-ud-test.conllu` |
| `german_pud_wiki_test.tsv` | [UD_German-PUD](https://github.com/UniversalDependencies/UD_German-PUD) `de_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `indonesian_pud_wiki_test.tsv` | [UD_Indonesian-PUD](https://github.com/UniversalDependencies/UD_Indonesian-PUD) `id_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `hebrew_iahltwiki_test.tsv` | [UD_Hebrew-IAHLTwiki](https://github.com/UniversalDependencies/UD_Hebrew-IAHLTwiki) `he_iahltwiki-ud-test.conllu`, 312 of its 393 sentences (all but one article) |
| `turkish_pud_wiki_test.tsv` | [UD_Turkish-PUD](https://github.com/UniversalDependencies/UD_Turkish-PUD) `tr_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `romanian_rrt_test.tsv` | [UD_Romanian-RRT](https://github.com/UniversalDependencies/UD_Romanian-RRT) `ro_rrt-ud-test.conllu`, the 206 sentences from EU law, the European Medicines Agency and Wikipedia |
| `dutch_lassysmall_test.tsv` | [UD_Dutch-LassySmall](https://github.com/UniversalDependencies/UD_Dutch-LassySmall) `nl_lassysmall-ud-test.conllu` |
| `czech_pud_wiki_test.tsv` | [UD_Czech-PUD](https://github.com/UniversalDependencies/UD_Czech-PUD) `cs_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `italian_pud_wiki_test.tsv` | [UD_Italian-PUD](https://github.com/UniversalDependencies/UD_Italian-PUD) `it_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `hindi_pud_wiki_test.tsv` | [UD_Hindi-PUD](https://github.com/UniversalDependencies/UD_Hindi-PUD) `hi_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `arabic_pud_wiki_test.tsv` | [UD_Arabic-PUD](https://github.com/UniversalDependencies/UD_Arabic-PUD) `ar_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `afrikaans_afribooms_test.tsv` | [UD_Afrikaans-AfriBooms](https://github.com/UniversalDependencies/UD_Afrikaans-AfriBooms) `af_afribooms-ud-test.conllu`, without the sentences `test-s160` and `test-s162` |
| `marathi_ufal_test.tsv` | [UD_Marathi-UFAL](https://github.com/UniversalDependencies/UD_Marathi-UFAL) `mr_ufal-ud-test.conllu` |
| `polish_pud_wiki_test.tsv` | [UD_Polish-PUD](https://github.com/UniversalDependencies/UD_Polish-PUD) `pl_pud-ud-test.conllu`, the 500 sentences from Wikipedia (`sent_id` starting with `w`) |
| `classical_tibetan_tidc_test.tsv` | [classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) at commit ef1be0ab (`mdzangs_blun`, `bu_ston`, `mila`, `marpa`), one page per line |

Every word has a tag (`word/POS`). One file scores both models of a language:
`litsea evaluate` leaves the tags out for a segmentation model.

The `.txt` files, those of Classical Chinese, have a space between two words:
the text has no spaces of its own. The `.tsv` files have a tab between two tokens and
keep the spaces of the text as tokens of their own, as the training corpora
of these languages do. A space token has no tag, since CoNLL-U has none for
it, and is not scored.

- Japanese, Chinese and Cantonese write no space between their own words, but
  real text has them between Latin words (`DEATH NOTE`, issues #591 and #594).
- Thai writes no space between most words, but real text has spaces between
  phrases and sentences (issue #332).
- Vietnamese puts a space between syllables, and a word can span several of
  them (`sinh viên`, issue #333).
- The sentences of Kyoto are short (5.2 characters on average), so the
  Classical Chinese gold also comes with the sentences of a paragraph on one
  line, the shape of real text (issue #334).
- A French token such as `du` (`de` + `le`), which UD splits into words that
  do not spell it, is one token, with the tag of its first word (`du/ADP`),
  and so are `del` in Spanish and `do` in Portuguese. A Spanish pronoun
  attached to its verb is a token of its own, also where the verb gains an
  accent (`situándo`, `se`), and so is a Portuguese one after a hyphen, with
  the hyphen (`tornou`, `-se`).
- The French, Spanish, Portuguese and Russian models are trained on other UD
  treebanks as well, whose files are not here: UD Spanish-AnCora has a license
  with unclear points, the rights to the texts of the Portuguese ones and of UD
  Russian-Taiga are unclear, or, for UD Portuguese-PortJur, they name private
  persons.
  [French](../../docs/src/language-support/french.md),
  [Spanish](../../docs/src/language-support/spanish.md#pre-trained-models),
  [Portuguese](../../docs/src/language-support/portuguese.md#pre-trained-models)
  and [Russian](../../docs/src/language-support/russian.md#pre-trained-models)
  have the scores on them, the last three the commands that rebuild them.
- The German models are trained on UD German-GSD, whose test split is not here:
  most of it is from the TIGER Corpus, for research only. UD German-PUD has no
  other split, and the models are not trained on it.
  [German](../../docs/src/language-support/german.md#pre-trained-models) has the
  scores on both and the commands that rebuild them.
- The Indonesian models are trained on UD Indonesian-GSD, UD Indonesian-CSUI and
  the news of UD Indonesian-PUD. The Wikipedia half of PUD, which they are not
  trained on, is here. The test split of CSUI is not: the treebank that it was
  made from does not allow commercial use.
  [Indonesian](../../docs/src/language-support/indonesian.md#pre-trained-models) has
  the scores on the others and the commands that rebuild them.
- The Hebrew file leaves out the 81 sentences of one article of the test split of UD
  Hebrew-IAHLTwiki, on a case of embezzlement at a bank, which names many private
  persons. The models are trained on UD Hebrew-IAHLTknesset too, whose sentences,
  records of the Israeli parliament, are not here.
  [Hebrew](../../docs/src/language-support/hebrew.md#pre-trained-models) has the scores
  on both test splits and the commands that rebuild them.
- The words of the Turkish file are not always those of the treebank: `litsea corpus
  convert -l turkish` cuts them in one way, as those of the training data. It has only the
  sentences of UD Turkish-PUD that are from Wikipedia, since the models are trained on the
  others. [Turkish](../../docs/src/language-support/turkish.md#pre-trained-models) has the
  scores on UD Turkish-BOUN and the commands that rebuild its test split.
- The words of the Romanian file are cut in one way too (`litsea corpus convert -l
  romanian`). It has only the sentences from sources whose terms allow it. The models are
  trained on UD Romanian-SiMoNERo as well, whose sentences are not here.
  [Romanian](../../docs/src/language-support/romanian.md#pre-trained-models) has the scores
  on the whole test splits of both and the commands that rebuild that of RRT.
- The Dutch file has the text of Wikipedia only. The models are trained on UD Dutch-Alpino as
  well, whose test split is newspapers and reports and is not here.
  [Dutch](../../docs/src/language-support/dutch.md#pre-trained-models) has the scores on both
  test splits and the commands that rebuild that of Alpino.
- The Czech file has only the sentences of UD Czech-PUD that are from Wikipedia, since the models are
  trained on the others. They are trained on UD Czech-CAC as well, whose test split, newspaper,
  administrative and scientific texts with a mark for every number, is not here.
  [Czech](../../docs/src/language-support/czech.md#pre-trained-models) has the scores on both and the
  commands that rebuild the sentences of CAC that were scored.
- The Italian file has only the sentences of UD Italian-PUD that are from Wikipedia, since the models
  are trained on the others. Its words are cut and tagged in one way (`litsea corpus convert -l
  italian`). The models are trained on UD Italian-TWITTIRO, -MarkIT and -ParlaMint as well, whose test
  splits, tweets, essays and speeches, are not here.
  [Italian](../../docs/src/language-support/italian.md#pre-trained-models) has the scores on all of
  them and the commands that rebuild them.
- The Hindi file has only the sentences of UD Hindi-PUD that are from Wikipedia, since the models are
  trained on the others. Its words are cut in one way (`litsea corpus convert -l hindi`). The models
  are trained on other sentences of the Hindi Wikipedia as well, which are in
  [`resources/train`](../train/README.md).
- The Arabic file has only the sentences of UD Arabic-PUD that are from Wikipedia, since the models are
  trained on the others. Its words are cut in one way (`litsea corpus convert -l arabic`). The models
  are trained on other sentences of the Arabic Wikipedia and on sentences of Tatoeba as well, which are in
  [`resources/train`](../train/README.md).
- The Afrikaans file has the test split of UD Afrikaans-AfriBooms, documents of the government, without two
  sentences on the private matters of persons who are not public figures. Its tags are corrected (`litsea corpus
  convert -l afrikaans`). [Afrikaans](../../docs/src/language-support/afrikaans.md#pre-trained-models) has
  scores on other kinds of text, too, and the commands that rebuild that text. The models are trained on
  sentences of the Afrikaans Wikipedia and of Tatoeba as well, which are in
  [`resources/train`](../train/README.md).
- The Marathi file has the whole test split of UD Marathi-UFAL: 47 sentences of stories for children, 376
  words. One word is 0.27 points of a score.
  [Marathi](../../docs/src/language-support/marathi.md#pre-trained-models) has scores on the test split of UD
  Marathi-CMUPAN, too, whose text is not in this repository. The models are trained on sentences of the
  Marathi Wikipedia and of Tatoeba as well, which are in [`resources/train`](../train/README.md).
- The Polish file has the 500 sentences of UD Polish-PUD that are from Wikipedia. The news of PUD served to choose the
  settings. The models are trained on NKJP1M-SGJP, which is not in this repository, and on nothing of PUD.

Until Litsea 0.20, the files without tags and those with tags were separate
(`*_test_pos.txt`, `*_test_pos_spaced.tsv`), and there were Korean and English
files without the spaces of the text (`korean_gsd_test_pos.txt`,
`english_ewt_test_pos.txt`), the shape that their POS models were trained on
before issue #198.

## License

Unlike the rest of this repository (MIT), the files in this
directory, but for the Classical Tibetan, the German, the Indonesian, the Turkish, the Italian, the Hindi and the Arabic one, are derived from the UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK, French-GSD, Spanish-GSD, Portuguese-Alienista, Russian-GSD, Hebrew-IAHLTwiki, Romanian-RRT, Dutch-LassySmall, Czech-PUD, Afrikaans-AfriBooms, Marathi-UFAL and Polish-PUD treebanks and are licensed under
**CC BY-SA 4.0** (<https://creativecommons.org/licenses/by-sa/4.0/>), the
license of the source treebanks. See each treebank's repository for the
full attribution history. UD Classical_Chinese-Kyoto's `LICENSE.txt` is
CC BY-SA 4.0, while the metadata in its README says "License: PD"; its
files here follow `LICENSE.txt`. The README of UD Dutch-LassySmall says CC BY-SA 4.0, and so
does the text of its `LICENSE.txt`, whose links lead to CC BY-NC-SA 4.0 (see
[License](../../docs/src/license.md#dutch-training-data-cc-by-sa-40)).

The German file is derived from the UD German-PUD treebank and is licensed under
**CC BY-SA 3.0** (<https://creativecommons.org/licenses/by-sa/3.0/>), the license
of that treebank. The changes: only the sentences from Wikipedia are here, and
the CoNLL-U file is converted to tab-separated tokens.

The Indonesian file is derived from the UD Indonesian-PUD treebank in the same way,
with the same changes and under the same license, **CC BY-SA 3.0**.

So is the Turkish file, which is derived from the UD Turkish-PUD treebank, with one more
change: words that the treebank does not cut in one way are cut in one way, and some of
their tags are changed with them.

And so is the Italian file, which is derived from the UD Italian-PUD treebank under **CC BY-SA 3.0**, with
two more changes: words that the treebanks do not cut in one way are cut in one way, and some frequent
words get the tag that they have in the other treebanks of Italian.

The Hindi file is derived from the UD Hindi-PUD treebank under **CC BY-SA 3.0** too, with one change
besides those of the German file: words that the treebank does not cut in one way are cut in one way,
and an abbreviation that is joined has one tag.

The Arabic file is derived from the UD Arabic-PUD treebank under **CC BY-SA 3.0** too, with the same
kinds of changes as the Hindi one.

The Classical Tibetan file is made from the classical-tibetan-corpus
of Edward Garrett, Nathan Hill, Samyo Rode, Nikolai Solmsdorf and Sonam
Wangyal and is licensed under **CC BY 4.0**
(<https://creativecommons.org/licenses/by/4.0/>), the license its README
gives. The changes: the CoNLL-U files are converted to tab-separated tokens,
the spaces of the raw text are put back, and words without a tag get the tag
`X`.

## Regenerating

With a UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK/French-GSD/Spanish-GSD/Portuguese-Alienista/Russian-GSD/German-PUD/Indonesian-PUD/Hebrew-IAHLTwiki/Turkish-PUD/Romanian-RRT/Dutch-LassySmall/Czech-PUD/Italian-PUD/Hindi-PUD/Arabic-PUD/Afrikaans-AfriBooms/Marathi-UFAL/Polish-PUD checkout of release r2.19 (e.g. via
`scripts/corpus/download_udtreebank.sh`, which clones that release unless `-r`
names another; `-l zh-hans` clones GSDSimp, `-l th` clones TUD,
`-l lzh` clones Kyoto, `-l vi` clones VTB, `-l yue` clones
Cantonese-HK, `-l fr` clones French-GSD, `-l es-gsd` clones
Spanish-GSD, `-l pt-alienista` clones Portuguese-Alienista, `-l ru` clones Russian-GSD,
`-l de-pud` clones German-PUD, `-l id-pud` clones Indonesian-PUD, `-l he` clones Hebrew-IAHLTwiki, `-l tr-pud` clones Turkish-PUD, `-l ro` clones Romanian-RRT, `-l nl` clones Dutch-LassySmall, `-l cs-pud` clones Czech-PUD, `-l it-pud` clones Italian-PUD, `-l hi` clones Hindi-PUD, `-l ar` clones Arabic-PUD, `-l af` clones Afrikaans-AfriBooms, `-l mr-ufal` clones Marathi-UFAL and `-l pl` clones Polish-PUD), these commands rebuild the files byte for byte. Other releases
need not: r2.18 tags three words of the Korean-GSD test split differently
(issue #387).

```sh
# Text without spaces
litsea corpus convert --format space <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test.txt
litsea corpus convert --format space --paragraphs <ud>/lzh_kyoto-ud-test.conllu resources/eval/classical_chinese_kyoto_test_par.txt
# Text with spaces
litsea corpus convert <ud>/zh_gsd-ud-test.conllu resources/eval/chinese_gsd_test.tsv
litsea corpus convert <ud>/zh_gsdsimp-ud-test.conllu resources/eval/chinese_gsdsimp_test.tsv
litsea corpus convert <ud>/yue_hk-ud-test.conllu resources/eval/cantonese_hk_test.tsv
litsea corpus convert <ud>/ja_gsd-ud-test.conllu resources/eval/japanese_gsd_test.tsv
litsea corpus convert <ud>/ko_gsd-ud-test.conllu resources/eval/korean_gsd_test.tsv
litsea corpus convert <ud>/en_ewt-ud-test.conllu resources/eval/english_ewt_test.tsv
litsea corpus convert <ud>/th_tud-ud-test.conllu resources/eval/thai_tud_test.tsv
litsea corpus convert <ud>/vi_vtb-ud-test.conllu resources/eval/vietnamese_vtb_test.tsv
litsea corpus convert <ud>/fr_gsd-ud-test.conllu resources/eval/french_gsd_test.tsv
litsea corpus convert <ud>/es_gsd-ud-test.conllu resources/eval/spanish_gsd_test.tsv
litsea corpus convert <ud>/pt_alienista-ud-test.conllu resources/eval/portuguese_alienista_test.tsv
litsea corpus convert <ud>/ru_gsd-ud-test.conllu resources/eval/russian_gsd_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/de_pud-ud-test.conllu > /tmp/de_pud_wiki.conllu
litsea corpus convert /tmp/de_pud_wiki.conllu resources/eval/german_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/id_pud-ud-test.conllu > /tmp/id_pud_wiki.conllu
litsea corpus convert /tmp/id_pud_wiki.conllu resources/eval/indonesian_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# sent_id = iahltwiki_hameila-babank-lemishar/' \
  <ud>/he_iahltwiki-ud-test.conllu > /tmp/he_wiki.conllu
litsea corpus convert /tmp/he_wiki.conllu resources/eval/hebrew_iahltwiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/tr_pud-ud-test.conllu > /tmp/tr_pud_wiki.conllu
litsea corpus convert -l turkish /tmp/tr_pud_wiki.conllu resources/eval/turkish_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# newdoc id = / { keep = /# newdoc id = (Acquis|JRC|EMEA|Wikipedia)/ } keep' \
  <ud>/ro_rrt-ud-test.conllu > /tmp/ro_rrt.conllu
litsea corpus convert -l romanian /tmp/ro_rrt.conllu resources/eval/romanian_rrt_test.tsv
litsea corpus convert <ud>/nl_lassysmall-ud-test.conllu resources/eval/dutch_lassysmall_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/cs_pud-ud-test.conllu > /tmp/cs_pud_wiki.conllu
litsea corpus convert /tmp/cs_pud_wiki.conllu resources/eval/czech_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/it_pud-ud-test.conllu > /tmp/it_pud_wiki.conllu
litsea corpus convert -l italian /tmp/it_pud_wiki.conllu resources/eval/italian_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/hi_pud-ud-test.conllu > /tmp/hi_pud_wiki.conllu
litsea corpus convert -l hindi /tmp/hi_pud_wiki.conllu resources/eval/hindi_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/ar_pud-ud-test.conllu > /tmp/ar_pud_wiki.conllu
litsea corpus convert -l arabic /tmp/ar_pud_wiki.conllu resources/eval/arabic_pud_wiki_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# sent_id = test-s16[02]\n/' <ud>/af_afribooms-ud-test.conllu > /tmp/af_afribooms.conllu
litsea corpus convert -l afrikaans /tmp/af_afribooms.conllu resources/eval/afrikaans_afribooms_test.tsv
litsea corpus convert -l marathi <ud>/mr_ufal-ud-test.conllu resources/eval/marathi_ufal_test.tsv
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = w/' <ud>/pl_pud-ud-test.conllu > /tmp/pl_pud_wiki.conllu
litsea corpus convert -l polish /tmp/pl_pud_wiki.conllu resources/eval/polish_pud_wiki_test.tsv
```

The Classical Tibetan file comes from its own scripts:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o /tmp)
scripts/corpus/corpus_tibetan.py --pos --part tail --lines pages "$tib" resources/eval/classical_tibetan_tidc_test.tsv
```
