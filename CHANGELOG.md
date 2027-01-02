# Changelog

## Unreleased

### Added

- French (#437): `Language::French` (`french`, `fr`) in the library, the
  CLI, the C API and the ten bindings (`LITSEA_LANGUAGE_FRENCH` = 10 in C,
  `Language.FRENCH` in Python and Java), with English's seven character
  types plus accented Latin letters as letters, the guillemets as
  punctuation and U+202F as a space (`litsea/src/language/latin.rs`, for
  other Latin-script languages), and English's templates (the base
  templates and `TW`). A user-dictionary word must start and end at the
  edge of a run of letters, as in English. The models are trained on the
  train splits of UD French-GSD, French-ParisStories and French-Rhapsodie
  (CC BY-SA 4.0), half of the sentences rewritten with U+2019 apostrophes
  and the no-break spaces of typeset French. `models/french.model` (252 KB, tag-free, not
  pruned) scores word F1 99.79% on the GSD test split, 99.62% on
  ParisStories' and 99.62% on Rhapsodie's, and `models/french_pos.model`
  (4.8 MB, `full`) 99.78% and tagged word F1 94.85% on GSD. The GSD test
  split is in `resources/eval`. `scripts/corpus/download_udtreebank.sh` takes
  `fr`, `fr-parisstories` and `fr-rhapsodie`. The `external_corpus` and
  `segment_into` benches run both models on `resources/madame_bovary.txt`
  (Flaubert, ~713 KB, Project Gutenberg).

- Classical Tibetan (#416): `Language::ClassicalTibetan`
  (`classical_tibetan`, `xct`) in the library, the CLI, the C API and the
  ten bindings (`LITSEA_LANGUAGE_CLASSICAL_TIBETAN` = 11 in C,
  `Language.CLASSICAL_TIBETAN` in Python and Java), with seven character
  types, `TW`, and the syllable templates. The `SY1` to `SY3` templates,
  which Vietnamese uses around a space, also work after a mark that ends
  each syllable, the tsheg, and the new `SY4` to `SY7` read the second
  syllable on each side. The models are trained on the four texts of the
  corpus of Tibetan in Digital Communication (CC BY 4.0), which
  `scripts/corpus/download_tibetan.sh` and `scripts/corpus/corpus_tibetan.py` prepare.
  `models/classical_tibetan.model` (3.7 MB, tag-free, not pruned) scores
  word F1 91.47% on texts held out of training, and
  `models/classical_tibetan_pos.model` (6.7 MB, `full`) 91.69% and tagged
  word F1 87.00%. The last fifth of the pages is in `resources/eval`; the
  bundled models are trained on it too. The `external_corpus` and
  `segment_into` benches run both models on `resources/jatakanidana.txt`
  (the Jātaka-nidāna of the Derge Kangyur, ~659 KB, public domain).

- Spanish (#474): `Language::Spanish` (`spanish`, `es`) in the library, the
  CLI, the C API and the ten bindings (`LITSEA_LANGUAGE_SPANISH` = 12 in C,
  `Language.SPANISH` in Python and Java), with French's character types and
  templates. `del` and `al` are one word each, and a pronoun attached to its
  verb is a word of its own (`hacer`, `se`). The models are trained on the
  train splits of UD Spanish-AnCora (CC BY 4.0) and Spanish-GSD (CC BY-SA
  4.0), half of the sentences rewritten with guillemets or curly quotation
  marks, dashes and no-break spaces. `models/spanish.model` (205 KB, tag-free, not
  pruned) scores word F1 99.81% on the GSD test split and 99.94% on
  AnCora's, and `models/spanish_pos.model` (6.1 MB, `full`) tagged word F1
  93.29% and 96.17%. The GSD test split is in `resources/eval`.
  `scripts/corpus/download_udtreebank.sh` takes `es` and `es-gsd`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/los_pazos_de_ulloa.txt` (Pardo Bazán, ~505 KB, Project
  Gutenberg).

- Portuguese (#465): `Language::Portuguese` (`portuguese`, `pt`) in the
  library, the CLI, the C API and the ten bindings
  (`LITSEA_LANGUAGE_PORTUGUESE` = 13 in C, `Language.PORTUGUESE` in Python
  and Java), with French's character types and templates. `do`, `na` and
  other contractions are one word each, `ao` is two (`a`, `o`), and a
  pronoun after a hyphen is a word of its own (`tornou`, `-se`). The models
  are trained on the train splits of UD Portuguese-Porttinari, -PetroGold,
  -PortJur, -DANTEStocks, -Alienista and, of -Bosque, the sentences from
  Folha de S. Paulo; see the License chapter of the documentation for what
  is known of the rights to the texts. `models/portuguese.model` (402 KB,
  tag-free, not pruned) scores word F1 99.81% on the Alienista test split
  and 99.93% on Porttinari's, and `models/portuguese_pos.model` (5.2 MB,
  `full`) tagged word F1 92.46% and 94.92%. The Alienista test split is in
  `resources/eval`. `scripts/corpus/download_udtreebank.sh` takes `pt`,
  `pt-bosque`, `pt-petrogold`, `pt-portjur`, `pt-dantestocks` and
  `pt-alienista`. The `external_corpus` and `segment_into` benches run both
  models on `resources/dom_casmurro.txt` (Machado de Assis, ~379 KB, Project
  Gutenberg).

- Russian (#467): `Language::Russian` (`russian`, `ru`) in the library, the
  CLI, the C API and the ten bindings (`LITSEA_LANGUAGE_RUSSIAN` = 14 in C,
  `Language.RUSSIAN` in Python and Java), with French's character types and
  templates, and the Cyrillic letters in the classes of the Latin ones
  (`litsea/src/language/cyrillic.rs`, for other languages written in
  Cyrillic). The models are trained on the train splits of UD Russian-GSD and,
  without its poems, UD Russian-Taiga (both CC BY-SA 4.0); see the License
  chapter of the documentation for what is known of the rights to the texts.
  `models/russian.model` (664 KB, tag-free, not pruned) scores word F1 99.25%
  on the GSD test split and 99.22% on Taiga's, and `models/russian_pos.model`
  (18.6 MB, `full`, the largest of the bundled models) tagged word F1 94.26%
  and 94.25%. The GSD test split is in `resources/eval`. `litsea corpus
  augment -l russian` writes the quotation marks and dashes of real text and
  adds sentences for abbreviations such as `ул.`, and
  `scripts/corpus/download_udtreebank.sh` takes `ru` and `ru-taiga`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/step_istoriya_odnoy_poezdki.txt` (Chekhov, ~321 KB,
  ru.wikisource).

- German (#439): `Language::German` (`german`, `de`) in the library, the CLI,
  the C API and the ten bindings (`LITSEA_LANGUAGE_GERMAN` = 15 in C,
  `Language.GERMAN` in Python and Java), with French's character types and
  templates. The models are trained on the reviews and the web text of the
  train split of UD German-GSD (CC BY-SA 4.0), without its news, which are
  from a corpus for research only. `models/german.model` (202 KB, tag-free,
  not pruned) scores word F1 99.84% on the Wikipedia sentences of UD
  German-PUD and 99.90% on the GSD test split, and `models/german_pos.model`
  (4.8 MB, `full`) tagged word F1 91.16% and 93.25%. Those sentences of PUD
  are in `resources/eval` (CC BY-SA 3.0). `litsea corpus augment -l german`
  first mends the text of the treebank, which has spaces around the hyphens
  of compounds and sentences cut in two (`--no-mend` leaves it as it is), and
  then writes the quotation marks and dashes of real text and adds sentences
  for ordinals (`3.`) and abbreviations such as `bzw.`.
  `scripts/corpus/download_udtreebank.sh` takes `de` and `de-pud`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/der_prozess.txt` (Kafka, ~463 KB, Project Gutenberg).

- Persian (#463): `Language::Persian` (`persian`, `fa`) in the library, the CLI,
  the C API and the ten bindings (`LITSEA_LANGUAGE_PERSIAN` = 16 in C,
  `Language.PERSIAN` in Python and Java), with French's character types plus the
  letters, digits and marks of the Arabic script
  (`litsea/src/language/arabic.rs`, for other languages written in it). A pronoun
  or a form of the copula attached to a word is a word of its own: `کتابش` (his
  book) is `کتاب` and `ش`. For these, the new template `WD1` reads the whole
  string between two spaces or marks. In every language that
  applies user words at unit boundaries, a zero-width joiner or non-joiner is now
  inside a unit, so a registered `کتاب` is not applied in `کتاب‌ها`. The segmenter reads
  the Arabic letters `ي`, `ى` and `ك` as the Persian `ی` and `ک`, and returns the
  words as they were written. The models are trained on the train split of UD
  Persian-PerDT (CC BY-SA 4.0); see the License chapter of the documentation for
  the terms of the treebank it was made from. `models/persian.model` (390 KB,
  tag-free, not pruned) scores word F1 99.76% on the test split, and
  `models/persian_pos.model` (4.5 MB, `full`) tagged word F1 94.66%. The test
  split is not in `resources/eval`: the documentation has the commands that
  rebuild it. `scripts/corpus/download_udtreebank.sh` takes `fa`, and `litsea corpus
  join` also puts a sentence after one that ends with `؟`. The `external_corpus`
  and `segment_into` benches run both models on
  `resources/masalek_al_mohsenin.txt` (Talibov, ~552 KB, Persian Wikisource).

- Indonesian (#444): `Language::Indonesian` (`indonesian`, `id`) in the library,
  the CLI, the C API and the ten bindings (`LITSEA_LANGUAGE_INDONESIAN` = 17 in C,
  `Language.INDONESIAN` in Python and Java), with French's character types and
  Persian's templates (`TW` and `WD1`). A pronoun or a particle attached to a word
  is a word of its own: `rumahnya` (his house) is `rumah` and `nya`, and `apakah`
  is `apa` and `kah`. The models are trained on the train splits of UD
  Indonesian-GSD and Indonesian-CSUI (CC BY-SA 4.0) and on the news of UD
  Indonesian-PUD (CC BY-SA 3.0); see the License chapter of the documentation for
  the terms of the treebank that CSUI was made from. `models/indonesian.model`
  (274 KB, tag-free, not pruned) scores word F1 99.61% on the Wikipedia
  sentences of PUD, 99.53% on the GSD test split and 99.38% on CSUI's, and
  `models/indonesian_pos.model` (2.7 MB, `full`) tagged word F1 92.47%,
  92.86% and 92.59%. Those sentences of PUD are in `resources/eval`.
  `litsea corpus augment -l indonesian` mends the text of GSD, which has spaces
  around its hyphens and before its percent signs, writes `7,3%` for
  `7,3 persen`, and adds sentences for abbreviations and, with the new option
  `--attached-words`, for attached words that the treebanks hardly have, such as
  the `ku` of `rumahku` (my house). `scripts/corpus/download_udtreebank.sh` takes `id`,
  `id-csui` and `id-pud`. The `external_corpus` and `segment_into` benches run both
  models on `resources/azab_dan_sengsara.txt` (Merari Siregar, ~281 KB, Indonesian
  Wikisource).

- Hebrew (#442): `Language::Hebrew` (`hebrew`, `he`) in the library, the CLI, the
  C API and the ten bindings (`LITSEA_LANGUAGE_HEBREW` = 18 in C,
  `Language.HEBREW` in Python and Java). The article, prepositions and `ו` (and)
  that Hebrew writes together with the next word are words of their own, and so
  are the pronouns written after a word: `ובבית` (and at home) is `ו`, `ב` and
  `בית`. The segmenter reads the Hebrew marks `״` and `׳` and curly quotation
  marks as `"` and `'`, and returns the words as they were written. The models are
  trained on the train splits of UD Hebrew-IAHLTwiki and Hebrew-IAHLTknesset (CC
  BY-SA 4.0); see the License chapter of the documentation for the source of the
  latter, minutes of the parliament. `models/hebrew.model` (1.3 MB, tag-free, not
  pruned) scores word F1 96.47% on the test split of IAHLTwiki and 96.83% on
  that of IAHLTknesset, and `models/hebrew_pos.model` (3.8 MB, `full`) tagged word
  F1 89.74% and 91.44%. The test split of IAHLTwiki is in `resources/eval`,
  without one article. `litsea corpus augment -l hebrew` cuts the ranges of
  numbers that the treebank keeps as one word, and changes some integers to
  decimals, numbers with a comma, and ranges (`--numbers`).
  `scripts/corpus/download_udtreebank.sh` takes `he` and `he-knesset`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/tel_aviv.txt` (Herzl's "Altneuland" in Sokolow's translation, ~587 KB,
  Project Ben-Yehuda).

- Turkish (#476): `Language::Turkish` (`turkish`, `tr`) in the library, the CLI,
  the C API and the ten bindings (`LITSEA_LANGUAGE_TURKISH` = 19 in C,
  `Language.TURKISH` in Python and Java). The forms of "to be" that Turkish writes
  together with a noun or an adjective are words of their own, and so is the `ki`
  of `evdeki`: `güzeldi` (was beautiful) is `güzel` and `di`, while `geliyordu` (was
  coming) is one word. The segmenter reads curly quotation marks as `"` and `'`,
  and returns the words as they were written. The models are trained on UD
  Turkish-BOUN, Turkish-Tourism and Turkish-FrameNet (CC BY-SA 4.0) and the news
  of UD Turkish-PUD (CC BY-SA 3.0); see the License chapter of the documentation
  for the sources of their text and the treebanks that were left out.
  `models/turkish.model` (682 KB, tag-free, not pruned) scores word F1 99.43%
  on the Wikipedia sentences of PUD and 99.27% on the test split of BOUN, and
  `models/turkish_pos.model` (4.5 MB, `full`) tagged word F1 83.88% and
  90.26%. The former are in `resources/eval`. The treebanks do not cut words
  in one way: the new option `--language turkish` of `litsea corpus convert` does.
  `litsea corpus augment -l turkish` adds sentences for ordinals (`19.`, `II.`),
  initials and abbreviations, and changes half of the integers to decimals,
  percentages, larger numbers, ranges, times and dates.
  `scripts/corpus/download_udtreebank.sh` takes `tr`, `tr-framenet`, `tr-tourism`
  and `tr-pud`. The `external_corpus` and `segment_into` benches run both models on
  `resources/kutuk.txt` (59 short stories of Ömer Seyfettin, ~602 KB, Turkish
  Wikisource).

- Romanian (#466): `Language::Romanian` (`romanian`, `ro`) in the library, the CLI,
  the C API and the ten bindings (`LITSEA_LANGUAGE_ROMANIAN` = 20 in C,
  `Language.ROMANIAN` in Python and Java), with French's character types and
  templates. The words that a hyphen joins are words of their own: `s-a` is `s-` and
  `a`, `să-l` is `să` and `-l`, and `nord-vest` is one word. The segmenter reads `ş`
  and `ţ`, with a cedilla, as `ș` and `ț`, and the hyphens U+2010 and U+2011 as `-`, and
  returns the words as they were written. The models are trained on UD Romanian-RRT,
  without three of its sources, and UD Romanian-SiMoNERo (CC BY-SA 4.0); see the
  License chapter of the documentation for the sources of their text. Each training
  sentence is there again without its diacritics, as Romanian is often typed.
  `models/romanian.model` (191 KB, tag-free, not pruned) scores word F1 99.72% on
  the test split of RRT and 99.93% on that of SiMoNERo, and
  `models/romanian_pos.model` (5.6 MB, `full`) tagged word F1 94.30% and 95.69%.
  The sentences of the former from EU law, the European Medicines Agency and
  Wikipedia are in `resources/eval`. `litsea corpus convert --language romanian` cuts
  the words of the two treebanks in one way, and `litsea corpus augment -l romanian`
  adds sentences for abbreviations, for ordinals such as `3-a` and for text without
  diacritics (`--without-diacritics`). `scripts/corpus/download_udtreebank.sh` takes
  `ro` and `ro-simonero`. The `external_corpus` and `segment_into` benches run both
  models on `resources/moara_cu_noroc.txt` (a novella of Ioan Slavici, ~226 KB,
  Romanian Wikisource).

- Dutch (#432): `Language::Dutch` (`dutch`, `nl`) in the library, the CLI, the C API
  and the ten bindings (`LITSEA_LANGUAGE_DUTCH` = 21 in C, `Language.DUTCH` in Python
  and Java), with French's character types and templates. A word keeps its apostrophe
  (`'s avonds`, `foto's`), an abbreviation its period (`blz.`, `12 okt.`) and a number
  its marks (`9%`, `1914-1918`). The models are trained on UD Dutch-LassySmall and UD
  Dutch-Alpino, without 60 sentences (CC BY-SA 4.0); see the License chapter of the
  documentation for the sources of their text. `models/dutch.model` (164 KB, tag-free,
  not pruned) scores word F1 99.95% on the test split of LassySmall (Wikipedia) and
  99.92% on that of Alpino, and `models/dutch_pos.model` (4.8 MB, `full`) tagged
  word F1 94.05% and 93.22%. The test split of LassySmall is in `resources/eval`.
  `litsea corpus augment -l dutch` rewrites sentences as typeset text, and adds
  sentences for abbreviations and for the ends of sentences after units and short
  names. `scripts/corpus/download_udtreebank.sh` takes `nl` and `nl-alpino`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/een_nagelaten_bekentenis.txt` (a novel of Marcellus Emants, ~434 KB,
  Dutch Wikisource).

- Czech (#430): `Language::Czech` (`czech`, `cs`) in the library, the CLI, the C API
  and the ten bindings (`LITSEA_LANGUAGE_CZECH` = 22 in C, `Language.CZECH` in Python
  and Java), with French's character types and one more for small letters with a diacritic, and the
  base templates. As in the Czech treebanks, an abbreviation and an ordinal lose their period
  (`např` `.`, `31` `.`), a hyphen is a word (`je` `-` `li`), and a letter is cut from the
  digit next to it (`53` `letý`, `F` `1`). The models are trained on UD Czech-CAC and the news
  of UD Czech-PUD (CC BY-SA 4.0); see the License chapter of the documentation for the sources of
  their text. CAC has a mark in place of every number, so numbers, units and initials are
  written into it first, and each training sentence is there again without its diacritics.
  `models/czech.model` (52 KB, tag-free, not pruned) scores word F1 99.83% on the
  Wikipedia sentences of PUD, which are in `resources/eval`, and 100.00% on the test split of
  CAC, and `models/czech_pos.model` (9.1 MB, `full`) tagged word F1 95.11% and 97.14%.
  `litsea corpus convert --language czech` puts the spaces of CAC in their places, and `litsea
  corpus augment -l czech` writes the numbers and adds sentences for abbreviations, titles,
  units and other forms. `scripts/corpus/download_udtreebank.sh` takes `cs` and `cs-pud`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/tovarna_na_absolutno.txt` (a novel of Karel Čapek, ~249 KB, Czech Wikisource).

- Italian (#446): `Language::Italian` (`italian`, `it`) in the library, the CLI, the C
  API and the ten bindings (`LITSEA_LANGUAGE_ITALIAN` = 23 in C, `Language.ITALIAN` in
  Python and Java), with French's character types and templates and `WD1`. An elided word is
  a word (`l'` `uomo`), and so are the pronouns after a verb (`andar` `se` `ne`) and a
  percent sign. A preposition with its article (`del`, `ai`) is one word, tagged `ADP`. The
  models are trained on UD Italian-TWITTIRO, -ParlaMint (CC BY-SA 4.0), -MarkIT (CC BY 4.0) and
  the news of -PUD (CC BY-SA 3.0): the larger treebanks of Italian allow no commercial use.
  `models/italian.model` (235 KB, tag-free, not pruned) scores word F1 99.86% on the
  Wikipedia sentences of PUD, which are in `resources/eval`, and 99.48% on the tweets of
  the test split of TWITTIRO, and `models/italian_pos.model` (2.5 MB, `full`) tagged word F1
  90.77% and 89.17%. `litsea corpus convert --language italian` cuts and tags the words
  of the four treebanks in one way, and `litsea corpus augment -l italian` rewrites sentences as
  typeset text, writes other forms of numbers, and adds sentences for abbreviations (`dott.`), verbs
  with pronouns, amounts, compounds and other forms that the treebanks lack.
  `scripts/corpus/download_udtreebank.sh` takes `it`, `it-markit`, `it-parlamint` and `it-pud`. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/le_avventure_di_pinocchio.txt` (Collodi, ~241 KB, Italian Wikisource).

- Hindi (#539): `Language::Hindi` (`hindi`, `hi`) in the library, the CLI, the C API and the
  ten bindings (`LITSEA_LANGUAGE_HINDI` = 24 in C, `Language.HINDI` in Python and Java), with
  character types of its own for the Devanagari script. A mark is a word (`है` `।`), and so are the
  parts around a hyphen (`माता` `-` `पिता`); an abbreviation keeps its period (`डॉ.`, `कि.मी.`). The
  models are trained on the news of UD Hindi-PUD (CC BY-SA 3.0), 500 sentences, and on
  `resources/train/hindi_wikipedia.tsv` (CC BY-SA 4.0), 11,000 lines of the Hindi Wikipedia that
  MuRIL, a language model trained on the same news, tagged: the larger treebank of Hindi allows no
  commercial use. With this file, the tagged word F1 on held-out news rose from 89.69% to
  94.05%. `scripts/corpus/corpus_hindi.py` makes it. `models/hindi.model` (105 KB, tag-free, not
  pruned) scores word F1 100.00% on the Wikipedia sentences of PUD, which are in
  `resources/eval`, and `models/hindi_pos.model` (6.2 MB, `full`) tagged word F1 93.42%.
  `litsea corpus convert --language hindi` cuts the abbreviations, ranges and amounts of the treebank
  in one way, and `litsea corpus join` takes a danda (`।`) for the end of a sentence.
  `scripts/corpus/download_udtreebank.sh` takes `hi`. The `external_corpus` and `segment_into`
  benches run both models on `resources/chandrakanta_santati.txt` (Devaki Nandan Khatri, ~328 KB,
  Hindi Wikisource).

- Arabic (#540): `Language::Arabic` (`arabic`, `ar`) in the library, the CLI, the C API and the
  ten bindings (`LITSEA_LANGUAGE_ARABIC` = 25 in C, `Language.ARABIC` in Python and Java), with
  the character types of Persian and the templates of Hebrew. A conjunction, a preposition and a pronoun
  that are written together with a word are words of their own (`وبكتابه` is `و` `ب` `كتاب` `ه`), and the
  article is not. The models are trained on the news of UD Arabic-PUD (CC BY-SA 3.0), 500 sentences,
  on `resources/train/arabic_wikipedia.tsv` (CC BY-SA 4.0), 11,000 lines of the Arabic Wikipedia, and on
  `resources/train/arabic_tatoeba.tsv` (CC BY 2.0 FR), 5,000 sentences of Tatoeba. CAMeLBERT, a language
  model trained on the same news, cut and tagged these two with the help of a dictionary: the larger
  treebank of Arabic allows no commercial use. With them, the tagged word F1 on held-out news rose from
  85.53% to 92.67%. `scripts/corpus/corpus_arabic.py` makes them. `models/arabic.model`
  (2.0 MB, tag-free, not pruned) scores word F1 99.47% on the Wikipedia sentences of PUD, which are
  in `resources/eval`, and `models/arabic_pos.model` (7.5 MB, `full`) tagged word F1 93.09%.
  `litsea corpus convert --language arabic` cuts the words of the treebank in one way.
  `scripts/corpus/download_udtreebank.sh` takes `ar`. The `external_corpus` and `segment_into`
  benches run both models on `resources/al_ajniha_al_mutakassira.txt` (Kahlil Gibran, ~167 KB,
  Arabic Wikisource).

- Afrikaans (#422): `Language::Afrikaans` (`afrikaans`, `af`) in the library, the CLI, the C API and
  the ten bindings (`LITSEA_LANGUAGE_AFRIKAANS` = 26 in C, `Language.AFRIKAANS` in Python and Java),
  with the character types of French and the templates of Dutch. The article `'n`, a compound such as
  `Suid-Afrika` and an abbreviation such as `ds.` are one word. The models are trained on UD
  Afrikaans-AfriBooms (CC BY-SA 4.0), 1,315 sentences of documents of the government, on
  `resources/train/afrikaans_wikipedia.tsv` (CC BY-SA 4.0), 11,000 lines of the Afrikaans Wikipedia, and
  on `resources/train/afrikaans_tatoeba.tsv` (CC BY 2.0 FR), 4,781 sentences of Tatoeba. Rules cut
  these two, and AfroXLMR, a language model trained on the treebank and on a corpus of the SADiLaR-IV
  project, tagged them. With them, the tagged word F1 on six kinds of held-out text rose from 90.4% to
  95.0%. `scripts/corpus/corpus_afrikaans.py` makes them, and `download_sadilar.sh` and
  `corpus_sadilar.py` the corpus of SADiLaR, which is not in the repository. `models/afrikaans.model`
  (218 KB, tag-free, not pruned) scores word F1 99.92% on the test split of the treebank without two
  sentences, which is in `resources/eval`, and `models/afrikaans_pos.model` (4.5 MB, `full`) tagged word
  F1 96.46%. `litsea corpus convert --language afrikaans` corrects the tags of the treebank.
  `scripts/corpus/download_udtreebank.sh` takes `af`. The `external_corpus` and `segment_into` benches
  run both models on `resources/kampstories.txt` (C. Louis Leipoldt, ~48 KB, Project Gutenberg).

- Marathi (#455): `Language::Marathi` (`marathi`, `mr`) in the library, the CLI, the C API and the ten
  bindings (`LITSEA_LANGUAGE_MARATHI` = 27 in C, `Language.MARATHI` in Python and Java), with the
  character types and the templates of Hindi. A word keeps its case ending and postposition, and an
  abbreviation such as `कि.मी.` its periods. The models are trained on UD Marathi-CMUPAN and UD
  Marathi-UFAL (CC BY-SA 4.0), on `resources/train/marathi_wikipedia.tsv` (CC BY-SA 4.0), 21,000 lines of
  the Marathi Wikipedia, and on `resources/train/marathi_tatoeba.tsv` (CC BY 2.0 FR), 5,000 sentences of
  Tatoeba. Rules cut these two, and MuRIL, a language model trained on the treebanks, tagged them. With
  them, the tagged word F1 on the dev split of CMUPAN rose from 88.7% to 90.9%.
  `scripts/corpus/corpus_marathi.py` makes them. `models/marathi.model` (93 KB, tag-free, not pruned)
  scores word F1 100.00% on the test split of UFAL, which is in `resources/eval`, and
  `models/marathi_pos.model` (14.8 MB, `full`) tagged word F1 87.77%, and 90.88% on the test split of
  CMUPAN. `litsea corpus convert --language marathi` puts the marks of CMUPAN in their places and gives
  the words of both treebanks the same tags. `scripts/corpus/download_udtreebank.sh` takes `mr` and
  `mr-ufal`. The `external_corpus` and `segment_into` benches run both models on
  `resources/sphut_goshti.txt` (Hari Narayan Apte, ~578 KB, Marathi Wikisource).

- Polish (#464): `Language::Polish` (`polish`, `pl`) in the library, the CLI, the C API and the ten
  bindings (`LITSEA_LANGUAGE_POLISH` = 28 in C, `Language.POLISH` in Python and Java), with the
  character types of French, `TW` and `WD1`. The ending of a verb is a word: `zrobiłem` is `zrobił` and
  `em`. The models are trained on NKJP1M-SGJP (CC BY 4.0), 3,889 samples of the National Corpus of
  Polish that were tagged by hand, without 194 of them. Its text is not in the repository:
  `scripts/corpus/download_nkjp.sh` fetches it, and `scripts/corpus/corpus_nkjp.py` gives its words the
  tags of UD. `litsea corpus augment --language polish` adds sentences with verbs with an ending and
  with words that look like one (`oddziałem`), words with a hyphen, units and lines in capital letters,
  writes some numbers in other forms, and adds each paragraph again without its diacritics. With the added
  sentences, the words of the Polish Wikipedia that are cut wrongly fell from 474 to 313 in 1.7 million,
  and 99.8% of the verbs in `-ście` are cut instead of 51.5%. `models/polish.model`
  (974 KB, not pruned) scores word F1 99.87% on the 500 Wikipedia sentences of UD
  Polish-PUD, which are in `resources/eval`, and `models/polish_pos.model` (17.3 MB, `full`) tagged
  word F1 95.81%. Unlike those of the other languages with spaces between words, `polish.model` is
  not tag-free: without the features of the boundaries before, it cut on one side of a hyphen only.
  `scripts/corpus/download_udtreebank.sh` takes `pl`. The `external_corpus` and `segment_into` benches
  run both models on `resources/nad_niemnem.txt` (Eliza Orzeszkowa, ~339 KB, Polish Wikisource).

- The feature templates `KW1` and `KW2` (#442), which Hebrew, Turkish and Arabic use: they read
  whether the parts of a run of letters are words that the model knows. A
  segmentation model of such a language has the words of its training corpus in a
  `[words]` section, a POS model uses its lexicon, and the words of a user
  dictionary are added to both.

- `Language::ALL`, every supported language in the order of the variants
  (#489).

- `litsea corpus` makes a training corpus from a treebank (#504), in place of
  the scripts that did (see below):

  - `convert` reads one or more CoNLL-U files. It names the line of a file
    that is not CoNLL-U, and does not write over a treebank. With `--language
    turkish`, `romanian`, `italian`, `hindi` or `arabic`, it cuts the words of these treebanks in
    one way (#476, #466, #446, #539, #540), with `czech` it puts the spaces of UD Czech-CAC in their places (#430),
    with `afrikaans` it corrects the tags of UD Afrikaans-AfriBooms (#422), with `polish` it gives the
    numbers of UD Polish-PUD the tag of the training data (#464), and with `marathi` it does all three
    for the two treebanks of Marathi (#455)
  - `augment` makes the corpus of a language written with spaces more like
    real text: it attaches the punctuation of tokenized text (Vietnamese),
    rewrites sentences as typeset text (French, Spanish, Russian, German,
    Indonesian, Dutch, Czech, Italian, Polish), changes some numbers (Hebrew, Turkish, Italian, Polish) or
    writes those that are missing (Czech), adds the sentences again without diacritics (Romanian, Czech,
    Polish), and
    adds sentences from which a model learns
    common titles (`Prof.`, `Sra.`), initials and other abbreviations (#501). To
    the corpora of Thai, Classical Chinese, Classical Tibetan (#591), Chinese and Cantonese (#594) it
    adds sentences with a word of another script (`--other-scripts`), and to that of Japanese
    sentences without their full stop (`--open-ends`) (#591), and to that of Lao sentences with
    abbreviations such as `U.S.` (`--dotted-abbreviations`) (#598)
  - `join` puts some sentences into one line, for training, or for scoring a
    model on lines of several sentences (#501)

- `litsea train --dev <gold>` scores the model on a gold corpus after every
  epoch, to choose the number of epochs from one run, and `litsea train`
  takes several corpora (#504).
- `litsea evaluate` reads the form of the gold corpus from the file, as
  `litsea train` does with its corpora, so it needs no `--format tsv`, and
  scores a segmentation model on a tagged corpus (#504). Before, a corpus of
  another form than the options said gave a score near 0% without an error.
- `litsea model info` shows what a model file holds, and `litsea model prune`
  keeps only the features with the largest weights (#504).
- `litsea train --prune <N>` and the `prune` option of the bindings and of
  `litsea::train` make a smaller segmentation model (#504). They train a
  second time with the features that are kept alone, so half of the features
  can give the same quality: on the dev split of UD Japanese-GSD, 40,000
  features score word F1 96.94%, and 96.30% without the second training.
- `litsea::Corpus` and `litsea::train` (`segmentation`, `pos`, `adaboost`)
  train a model from a corpus in the library, without features files (#504).
- `litsea::Model` is a model as its file holds it: its language, its kind and
  its size can be asked for, and it can be pruned and written (#504). A model
  that is written takes the place of an older file when it is complete.
- The bindings are tested on Python 3.14 and 3.15, Node.js 26, Ruby 4.0,
  PHP 8.6 and .NET 11 too, and releases carry prebuilt extensions for PHP 8.6
  (#516).

### Changed

- The lists of languages and of bundled models in the bindings, the CLI,
  the benchmarks and the tests are built from `Language::ALL` and from the
  files in `models/`, and tests check the lists still written by hand, so a
  new language that misses one fails a test (#489). The tests of every
  binding now also run `chinese_pos.model` and `english_pos.model`.
- The documentation and the READMEs no longer name every language in many
  places: they link to the language support overview, whose tables now have
  one row for each language and say which languages use which templates,
  match user words at unit boundaries, are trained on a space-preserving
  corpus and have a tag-free segmentation model. Tests check these tables
  (#489).
- The conversion of a treebank keeps a multiword token whole when its
  words do not spell it, such as French `du` (`de` + `le`), with the tag
  of its first word, and handles multiword tokens the same way in every
  mode (#437). Before, it wrote the words of such a token, whose text is
  not that of the sentence. No treebank of the earlier bundled languages
  has such a token, so their corpora and gold files are unchanged.
- The conversion of a treebank cuts a multiword token whose words spell it
  but for acute accents of the first one, such as Spanish `situándose`
  (`situando` + `se`), at the same places, and keeps the accent:
  `situándo`, `se` (#474). The corpora of the other bundled languages are
  unchanged.
- The conversion of a treebank cuts a pronoun after a hyphen off its verb,
  with the hyphen, when they are the words of a multiword token, as in
  Portuguese `achá-la` (`achar` + `la`): `achá`, `-la` (#465). The corpora
  of the other bundled languages are unchanged.

- The Android example app downloads the model of a language when it is
  first chosen, from the release of its version, and keeps it, instead of
  carrying every model (#496). It shows the progress, and a failure with a
  button to try again; `-Plitsea.modelsUrl` builds it with another source.
  A new language needs one entry in `Sample.kt`, and no expected words in
  the tests of the app, which serve a few models to it on the device.

- The bundled models are trained again with `litsea corpus` and `litsea
  train` (#504), and the commands of the documentation give the same files
  byte for byte. The five segmentation models that are pruned are smaller:

  | Model | File size | Word F1 on the test split |
  |-------|-----------|---------------------------|
  | `japanese.model` | 1.2 MB (2.5 MB) | 97.18% (97.20%) |
  | `chinese.model` | 1.7 MB (2.3 MB) | 90.94% (90.46%), Simplified 91.05% (90.33%) |
  | `english.model` | 196 KB (266 KB) | 98.52% (98.59%) |
  | `thai.model` | 580 KB (1.2 MB) | 88.63% (89.05%) |
  | `classical_chinese.model` | 567 KB (1.2 MB) | 98.32% (98.31%) |

  In parentheses are the values of 0.20.0. The scores are those after the change
  for words of other scripts (#591, below), for which all of these but
  `english.model` are trained once more, and for `chinese.model` also after that
  for words in Latin letters (#594).

- The English, Korean and Vietnamese models, for segmentation and POS, are
  trained with some of the training sentences joined into one line, as are the
  new French, Spanish, Portuguese, Russian, German, Persian, Indonesian,
  Hebrew, Turkish, Romanian, Dutch, Czech, Italian, Hindi and Arabic ones (#501), and
  cut the period that ends a sentence inside a line: `english.model` split `I went
  home. She stayed.` with `home.` as one word. On the test splits with up to five
  sentences per line, word F1 rose from 94.54% to 98.42% in English, from
  99.82% to 99.90% in Korean and from 90.42% to 90.96% in Vietnamese. On lines
  of one sentence it is 98.52% (98.59%), 99.91% (99.91%) and 90.93% (91.07%),
  and word and tagged word F1 of the POS models are 98.58% and 90.78% (98.59%
  and 90.82%), 99.89% and 94.07% (99.88% and 94.00%), and 91.14% and 80.43%
  (91.08% and 80.41%). Common titles (`Mrs.`, `Prof.`) stay whole, but another
  abbreviation that the training corpus has rarely or never before a
  capitalized word (`Bros.` in English, initials in Vietnamese) can lose its
  period there; a user dictionary (`--user-words`) keeps it whole. A sentence
  that ends with a single capital letter (`It was plan B.`) can still keep its
  period in the word.

- The English, Spanish, Portuguese, German and Indonesian models are also trained
  with sentences that end with a name of two or three letters (#536): those that
  are added for abbreviations had taught them to leave the period of `We met Ed.
  They left.` in its word. After such a name at the end of a paragraph of the
  Wikipedia, with another sentence behind it, the period is now cut in 80.6%
  (Portuguese) to 97.1% (English) of the places instead of 72.6% to 95.8%, as means
  over models of eight seeds. Abbreviations stay whole as often as before or more
  often, except in English, where up to 0.2 points fewer of them and 0.6 points
  fewer of the initials do. `litsea corpus augment` adds the sentences, and
  `--short-names` sets how many. Its tables have a few more abbreviations, such as
  `Av.` in Spanish and Portuguese and `n. Chr.` after a year in German.

- Each gold corpus of `resources/eval` is one tagged file, such as
  `english_ewt_test.tsv`, for both kinds of models (#504). The files with
  `_pos` or `_pos_spaced` in their names are gone: the tagged words are now in
  the file without it. So are `korean_gsd_test_pos.txt` and
  `english_ewt_test_pos.txt`, which had no spaces and served only to measure
  the models from before #198. `japanese_gsd_test.tsv` (#591),
  `chinese_gsd_test.tsv`, `chinese_gsdsimp_test.tsv` and `cantonese_hk_test.tsv`
  (#594) have the spaces of their text as words of their own, as the files of the
  languages with spaces have.

- The page of each language has the commands that make its two bundled models,
  from the download of the data to the segmentation of a text, to copy and run
  (#524). They write to `data/`, which git ignores. "Training Procedure" keeps
  the options of all models and links to the pages.

- Training with the perceptron takes between a quarter and a twelfth of the
  memory, and about a quarter of the time (#528), in the library, the CLI and
  the bindings. The text of each distinct feature is in memory once, and each
  time the corpus has it a number of 4 bytes, in place of a string.
  `russian_pos.model` is trained in 2.7 GB, in place of 33.6 GB, and the other
  bundled models in 1.5 GB or less. The models are the same, byte for byte.

- A release trains the bundled models with its own code and attaches what it
  made, after a comparison with `models/`, byte for byte (#529). The CI does
  the same for a change of the training or of the models, and `make
  check-models` by hand.

- Litsea needs Rust 1.101 or later (#542). `rust-version` said 1.87, but the
  code of 0.20.0 already used `if ... && let ...`, which is stable since 1.88,
  so no crate built with 1.87. All crates have the same minimum, the one that
  `litsea-c` needs, and Cargo refuses an older Rust for each of them.

### Changed (breaking)

- A model file names its language and says whether it gives POS tags, so
  nothing else has to be told to use it (#504). Before, a model used with
  another language than its own segmented badly without an error.

  - There is one [format](docs/src/advanced/model-file-format.md) for both
    kinds of models, which starts with the line `litsea-model v1`. The
    bundled models are in it
  - The models of litsea 0.20 and earlier do not load: the error says to use
    the model released with this version, or to train again. Nor does an
    earlier litsea load the new ones
  - A model with a feature that its language does not have does not load,
    instead of segmenting without it. Nor does a file that was cut off:
    a POS model of 0.20 that was cut off in its last section gave worse tags
    without an error

- `litsea segment` and `litsea evaluate` have no `-l` and no `--pos` (#504):

  ```sh
  # Before
  litsea segment -l japanese --pos japanese_pos.model
  litsea evaluate -l japanese --pos japanese_pos.model gold_pos.txt

  # Now
  litsea segment japanese_pos.model
  litsea evaluate japanese_pos.model gold_pos.txt
  ```

  - `segment` tags the words when the model can; `--no-pos` leaves the tags
    out. Before, it left them out without `--pos`
  - `evaluate` scores the tags when the model gives them and the gold corpus
    has them

- The bindings load a model without its language (#504). The trainings still
  take one:

  ```python
  # Before
  litsea.Segmenter.open("japanese", "japanese.model")

  # Now
  litsea.Segmenter.open("japanese.model")
  ```

  - It is so for every way to load a model (`open`, `from_bytes`, `from_uri`
    and their like) in every binding, and for `litsea_segmenter_from_path`,
    `_from_bytes` and `_from_uri` in C. The `language` of a segmenter is that
    of the model
  - The error for a failed download (`ModelError` in Python, `model` in
    Node.js) is for nothing else now. A model of an earlier litsea is a
    `ParseError`
  - `litsea-wasm/cache.js` keeps the models in a new cache and removes the
    one of the earlier versions, whose models no longer load

- The library has one type for a model, `Model`, and `Segmenter::new` takes
  it (#504):

  ```rust
  // Before
  let mut learner = AdaBoost::new(0.01, 100);
  learner.load_model("japanese.model").await?;
  let segmenter = Segmenter::with_learner(Language::Japanese, learner);

  // Now
  let segmenter = Segmenter::new(Model::open("japanese.model".as_ref())?);
  ```

  - `Model::load` reads a model from a path or a URL, and `Model::from_bytes`
    from memory
  - `Segmenter::with_two_stage_learner` is `Segmenter::new` too, and
    `segment_with_pos` with a model that gives no tags is the error
    `LitseaError::PosUnavailable` (`PosLearnerNotSet` before)
  - `AdaBoost`, `AveragedPerceptron`, `TwoStageLearner` and `SegmentLabel`
    are private, and so are the modules `adaboost`, `perceptron`,
    `two_stage` and `model_io`. `Segmenter` has no `learner`, `learner_mut`
    and `add_corpus` with its variants. `litsea::train` trains the models
  - `evaluate_segmentation` and `evaluate_pos` take a `Corpus`, which
    `Corpus::read` and `Corpus::parse` make, in place of the sentences that
    `parse_gold_line` and `parse_gold_pos_line` made
  - `litsea-binding-core`: the constructors of `CoreSegmenter` take no
    language, `build_segmenter` and `build_segmenter_with` are gone, and the
    module `model` is `dictionary`

- `litsea train` makes a finished model from a corpus in one command (#504).
  It took `litsea extract`, a `sed`, `litsea train --perceptron` and two
  Python scripts before:

  ```sh
  # Before
  litsea extract -l english --format tsv --tag-free corpus.tsv features.txt
  sed -i 's/^1\t/B\t/; s/^-1\t/O\t/' features.txt
  litsea train --perceptron --num-epochs 100 features.txt perceptron.model
  scripts/collapse_binary_perceptron.py perceptron.model collapsed.model
  scripts/prune_adaboost_model.py collapsed.model english.model 10000

  # Now
  litsea train -l english --tag-free --epochs 100 --prune 10000 corpus.tsv english.model
  ```

  The models have the same weights as before, except with `--prune`: it
  keeps the features that the script kept, and trains again with them. What
  changed in the command:

  - `litsea extract` is gone, and `litsea train` takes corpora, not
    features files. `-l` is required
  - The form of a corpus (spaces or tabs, tagged or not) is read from the
    file. A tagged corpus also trains a segmentation model
  - `litsea extract --pos --stage2-features <set>` followed by `litsea
    train --pos --num-epochs <n>` is `litsea train --pos --stage2-features
    <set> --epochs <n>`
  - Without an option, `train` trains an averaged perceptron. Boosting,
    which was the default, is `--adaboost`; `--num-iterations` is
    `--iterations` and `--load-model-uri` is `--load-model` (`-i` and `-m`
    are as before)
  - `--perceptron`, and with it `-m` for a perceptron, are gone
  - `scripts/collapse_binary_perceptron.py` and
    `scripts/prune_adaboost_model.py` are gone; the second is `litsea model
    prune`, or `litsea train --prune` for a better model of the same size

- `scripts/corpus_udtreebank.sh` and `scripts/attach_punctuation.py` are
  gone (#504). Use `litsea corpus`:

  ```sh
  # Before
  bash scripts/corpus_udtreebank.sh -p treebank.conllu corpus.txt
  bash scripts/corpus_udtreebank.sh -p -s treebank.conllu corpus.tsv
  scripts/attach_punctuation.py --pos --fraction 0.25 corpus.tsv attached.tsv

  # Now
  litsea corpus convert --format space treebank.conllu corpus.txt
  litsea corpus convert treebank.conllu corpus.tsv
  litsea corpus augment -l vietnamese --abbreviations 0 corpus.tsv attached.tsv
  ```

  - A corpus always has the tags, since `litsea train` makes a segmentation
    model from one too
  - `-j` is `--paragraphs`
  - The random choices differ from those of the scripts, for every seed

- The bindings train a finished model from a corpus in one call, with the
  options of `litsea train` (#504). The extractors and the trainers, which
  worked on features files, are gone. In Python:

  ```python
  # Before
  litsea.Extractor("japanese").extract("corpus.txt", "features.txt")
  metrics = litsea.Trainer(0.01, 10000, "features.txt").train("japanese.model")

  # Now, trained as the bundled models are
  metrics = litsea.train_segmentation("japanese", "corpus.txt", "japanese.model")
  # Now, by boosting as before
  metrics = litsea.train_adaboost("japanese", "corpus.txt", "japanese.model", iterations=10000)
  ```

  | Binding | Functions |
  |---------|-----------|
  | Python, Ruby (`Litsea.`), PHP (`Litsea\`) | `train_segmentation`, `train_pos`, `train_adaboost` |
  | Node.js | `trainSegmentation`, `trainPos`, `trainAdaBoost` |
  | C | `litsea_train_segmentation`, `litsea_train_pos`, `litsea_train_adaboost` |
  | Go | `TrainSegmentation`, `TrainPOS`, `TrainAdaBoost` |
  | .NET (`Trainer.`) | `TrainSegmentation`, `TrainPos`, `TrainAdaBoost` |
  | Java, Android (`Trainer.`) | `trainSegmentation`, `trainPos`, `trainAdaBoost` |

  - `PerceptronTrainer` with a script that collapsed its model is
    `train_segmentation`, and `TwoStageTrainer` is `train_pos`
  - They take one corpus or several, and find out the form of each
  - A model file that is already there stays until the new model is complete
  - A training that is cancelled before it has learned anything fails, and
    writes no model. It wrote an empty one before. A training that is
    cancelled later still writes the model as far as it was trained
  - PHP: `Litsea\CancelToken` is gone. No PHP code runs during a training, so
    it could only be cancelled before it started
  - C: `LITSEA_ABI_VERSION` is 2

- `litsea::extractor` (`Extractor`) and `litsea::trainer` (`Trainer`,
  `PerceptronTrainer`, `TwoStageTrainer`) are removed, and so are
  `initialize_features` and `initialize_instances` of `AdaBoost` with their
  `_from_str` forms (#504). Use `litsea::train`. In `litsea-binding-core`,
  `TrainingFiles` and `train_segmentation`, `train_pos` and `train_adaboost`
  take the place of `CoreExtractor` and the three `Core*Trainer`.

- `litsea evaluate` refuses a gold corpus in which at least half of the words
  have a UPOS tag but not all (#504). It counted a word without one as `X`.

- `litsea-binding-core`: `SUPPORTED_LANGUAGES` is removed (#489). Use
  `litsea::Language::ALL`, which has the same languages in the same order.
- PHP: `litsea-php` needs PHP 8.3 or later (#411). PHP 8.1 has had no
  security fixes since the end of 2025, and PHP 8.2 has none after the end
  of 2026. Releases carry prebuilt extensions for PHP 8.3 to 8.6; 0.20.0 is
  the last version for PHP 8.1 and 8.2.

- Python, Node.js and Ruby: `litsea-python` needs Python 3.11 or later,
  `litsea-nodejs` Node.js 22 or later and `litsea-ruby` Ruby 3.3 or later
  (#516). Python 3.10, Node.js 20, Ruby 3.1 and Ruby 3.2 get no security
  fixes any more; 0.20.0 is the last version for them. The wheels are built
  for the stable ABI of Python 3.11 (`cp311-abi3`).

- The scripts for corpora are in `scripts/corpus/` (#521), with their names
  and options as before: `download_udtreebank.sh`, `download_hvulao.sh`,
  `download_tibetan.sh`, `download_wikidump.sh`, `corpus_hvulao.py`,
  `corpus_tibetan.py`, `corpus_wikidump.sh` and `split_sentences.sh`. The
  scripts that build, test and release the bindings stay in `scripts/`.

- The models of a release have its tag in their names (#529):
  `litsea-japanese-v0.21.0.model`, in place of `japanese.model`. The URL of a
  model is `https://github.com/mosuka/litsea/releases/download/<tag>/` with
  `litsea-<model>-<tag>.model` after it. The files of earlier releases, and
  those in `models/`, keep their names.

### Fixed

- A word of another script is one word in every language (#591). Before, most
  bundled models cut it into its letters, and the POS models tagged each of
  them as a symbol or a mark: `Сергей` in a Czech sentence was six words. The
  letters of another script had the character type `"O"`, as `€` and emoji
  have, and the models learned to cut around those. Now they have the types
  of Latin letters: `"U"` for a capital and for a letter of a script without
  capitals, `"A"` for the others, and `"A"` for all of them in the languages
  without `"U"`. Of names and other words in 13 scripts, between 98.1% and
  100% stay whole with each bundled model. The type codes and the format of
  the models are the same, so models of earlier versions and your own can be
  used without training them again; they also cut text with words of other
  scripts in another way than before.
- An emoji that is several characters (`👍🏽`, `❤️`, `1️⃣`, `🇯🇵`, `👩‍💻`) is not cut in
  two, in any language and with any model (#591), and neither are two letters
  with a zero-width joiner between them, unless a word of a user dictionary
  ends there. Whether two emoji in a row are one word is still up to the
  model.
- The Japanese models keep the last word of a sentence without a full stop
  whole more often (#591): `japanese_pos.model` cut the `です` of `これは辞書です` into `で`
  and `す`, since nearly every sentence of the training corpus ends with a mark. They also keep words
  in Latin letters such as `Shakespeare` whole, which `japanese.model` cut into `Shakes`
  and `peare`: the corpus had lost the spaces between two such words, and now
  has them.
- The Chinese and Cantonese models keep words in Latin letters whole, and cut names
  at their spaces (#594): `我在Microsoft工作。` had `Micros` and `oft`, and `Michael
  Jackson` was one word, or `Michael J` and `ackson`. Their corpora had lost the spaces of
  the text, as that of Japanese had, and now have them, and 200 more
  sentences with a word of another script. `Michael J. Fox` is now `Michael`, `J.` and
  `Fox`, with a space between them. `chinese.model`, `chinese_pos.model`, `cantonese.model` and
  `cantonese_pos.model` are trained again with the same settings. On the test splits, whose
  files now have the spaces too, the word F1 of `chinese.model` is 90.94% (90.50% before) and
  91.05% for Simplified characters (90.56%). That of Cantonese models on documents held out of
  training is 86.32% (86.84%); over nine orders of the corpus, the mean did not change.
  A mark such as the `&` of `AT&T` is not in these corpora, and is cut more often than before.
- The Lao models cut names in Latin letters at their spaces, and keep words in Latin letters
  whole (#598): `Michael Jackson` was one word, with the space inside, `JavaScript` was
  `Java` and `Script`, and `Windows10` was `Windows` and `10`. HVULao_NLP has most such names
  as one word, and has lost some of the spaces inside them. `scripts/corpus/corpus_hvulao.py`
  now makes each word of a name a word of its own, in the test data too, and 50 added sentences
  teach the models that `U.S.` is one word. Words in Lao letters can have a space inside, as
  before. `lao.model` and `lao_pos.model` are trained again with the same settings. On the test
  split with the names cut, the word F1 of `lao.model` is 85.94% (85.22% before), and word and
  tagged word F1 of `lao_pos.model` are 85.99% and 78.36% (85.17% and 77.52%).
- A space is always a token of its own in Japanese, Chinese, Thai, Classical Chinese,
  Cantonese and Classical Tibetan, with any model (#594), unless a word of a user dictionary has
  it inside. The segmenter puts the boundaries there itself. Before, the model decided, and joined
  some spaces to a word, such as the full-width ones in Thai and Classical Tibetan, and most of those
  next to a Latin word in Classical Chinese. In text without spaces nothing changes.
- A capital right behind a small letter is always inside a word, in every language but
  Indonesian, Italian and Spanish and with any model (#599), unless a word of a user
  dictionary starts or ends there. `YouTube` was `You` and `Tube` in Japanese, `ChatGPT` was
  `Chat` and `GPT` in English, and `turkish_pos.model` cut a third of such words. The segmenter
  decides this itself, and the bundled models are the same as before. Two words that lost the
  space between them (`worldThis`) are not cut any more, which the Turkish models did in nine
  places of ten. In the three other languages, a pronoun attached to a word can have a capital
  (`kepadaNya`, `incontrarLa`, `decirLe`), and the models decide as before.
- A token that is whitespace alone always has the tag `X`, with any model and for every space
  character (#597), unless a user dictionary gives it another tag. Before, only the spaces of the
  training data had it, and the tagger guessed for the others: a full-width space was mostly
  `PUNCT` in Japanese and Chinese, and a no-break space could be a `NOUN` or a `PRON`. Code that
  drops the tokens with `PUNCT` to get rid of full-width spaces now has to drop those with `X`, or
  those of whitespace. A model trained on a corpus that gives its spaces another tag returns `X`
  as well. The bundled models are the same as before.
- For the changes of #591, 38 of the bundled models are trained again with the same
  settings, those of the 19 languages other than Afrikaans, Czech, Dutch, English,
  Italian, Marathi, Persian, Turkish and Vietnamese, whose models are the same as before.
  The word F1 on the test splits changed by 0.1 points or less for most of them. It is
  lower for `thai.model`, 88.63% (89.00%), which is within the range of models
  that differ only in the order of the training sentences. Word and tagged word F1 of the POS
  models of 0.20.0 are now, with the values before in parentheses, and for Chinese with the
  change of #594:

  | Model | Word F1 | Tagged Word F1 |
  |-------|---------|----------------|
  | `japanese_pos.model` | 97.19% (97.12%) | 93.16% (93.20%) |
  | `chinese_pos.model` | 90.97% (90.70%) | 82.29% (81.99%) |
  | `thai_pos.model` | 89.12% (89.09%) | 78.06% (77.79%) |
  | `classical_chinese_pos.model` | 98.03% (98.04%) | 87.72% (87.83%) |

- Training reads its corpus in the form in which the segmenter reads a
  sentence (#548): in Unicode NFC, and with the letters and marks that it
  replaces in Persian, Hebrew, Turkish, Romanian and Vietnamese. Before, it
  took the characters as the corpus has them, so a model trained on text in
  another form, such as NFD or Persian with the Arabic `ي`, did not find in a
  text the words it had learned. Such a model is right once it is trained
  again; the corpus can stay as it is. This applies to `litsea train`, to
  `litsea::train` and to the training of the bindings. The corpora of five
  bundled languages have a few such sentences, so `hebrew.model`,
  `hebrew_pos.model`, `lao.model`, `lao_pos.model`, `romanian_pos.model`,
  `turkish.model`, `turkish_pos.model`, `vietnamese.model` and
  `vietnamese_pos.model` are trained again with the same settings. On the test
  splits, the word F1 of `lao.model` is now 85.31% (85.36%) and that of
  `vietnamese.model` 91.05% (90.93%), and word and tagged word F1 of the POS
  models 85.26% and 77.61% (85.12% and 77.52%) and 91.01% and 80.33% (91.14%
  and 80.43%).
- The conversion of a treebank keeps the space of the text after a word with
  `CorrectSpaceAfter=No`, which says that the space is a mistake of the text
  (#504). `scripts/corpus_udtreebank.sh -s` took it for `SpaceAfter=No` and
  left the space out. Of the treebanks of the bundled models, 14 sentences of
  French-GSD and one of Portuguese-DANTEStocks have such a word in the train
  split.
- `litsea train --adaboost -m` goes on from the state that the model left
  off with, and so does the boosting of the bindings. Before, `litsea train
  -m` and the `Trainer` of the library and the bindings took the weights of
  the model but weighted all positions as if no model had been loaded, so
  boosting for 500 rounds twice did not give the model of 1,000 rounds
  (#504).
- The bias of a loaded segmentation model is the one in the file (#504). It
  was recomputed as a sum of all weights, which left a rest such as `3.7e-12`
  for `0`. The rest decided the positions whose score is exactly zero, those
  of which a model knows nothing: `classical_chinese.model` left some letters
  of an English text together, and now cuts before each, as the format says
  (a score of zero is a boundary). The scores of the bundled models on the
  gold files are unchanged.

- A character that NFC replaces by others or by another one, such as the
  Tibetan letter U+0F57 or a CJK compatibility ideograph, keeps the word
  boundary before it (#416). Before, the boundary moved behind the
  character: `japanese.model` split `は` and U+FA47 (`漢`) `字` as `は漢`,
  `字`.

- The download of a model stops as soon as more than 256 MiB have arrived
  (#510). From a server that sends no `Content-Length`, the whole body was
  read into memory before its size was compared with the limit, so that only
  the timeout of 60 seconds bounded it. This applies to `Model::load`, the
  CLI and the bindings.

## 0.20.0 (2026-12-23)

### Added

- An Android library (#393): `litsea-android` builds the AAR
  `io.github.mosuka:litsea-android`, for apps in Kotlin or Java on
  Android 8.0 (API level 26) and later, with the native library for
  `arm64-v8a`, `armeabi-v7a`, `x86_64` and `x86`. It compiles the Java
  sources and the crate of `litsea-java`, so the API is the same, but for
  `http(s)://` model URIs, which it does not fetch: an app passes the bytes
  of a model to `Segmenter.fromBytes`. The 64-bit libraries support memory
  pages of 16 KB, and the AAR carries the R8 rules the library needs.
  `litsea-android/example` is an app to show it with (#402): it segments
  and tags what one types, in the nine languages.
- Lao (#388): `Language::Lao` (`lao`, `lo`) in the library, the CLI, the C
  API and the nine bindings (`LITSEA_LANGUAGE_LAO` = 9 in C, `Language.LAO`
  in Python and Java), with Thai's nine character types, the Lao letters in
  the classes of their Thai counterparts, and Thai's templates (the base
  templates, `TW` and `QW`). As for Vietnamese, the segmenter decides the
  two gaps around a space together. The models are trained on HVULao_NLP
  (CC BY 4.0) rather than a UD treebank: `scripts/download_hvulao.sh`
  fetches the commit they were built from, and `scripts/corpus_hvulao.py`
  pairs its segmented sentences with its raw ones, copies the spaces of
  the raw text onto them, and maps its 28 tags to UPOS.
  `models/lao.model` (3.1 MB, tag-free, not pruned) scores word F1 85.36%
  on the dataset's test split, and `models/lao_pos.model` (5.7 MB,
  `balanced`) 85.12% and tagged word F1 77.52%. The test sentences come
  from Lao websites that gave no stated rights to redistribute them, so
  they are not in `resources/eval`; the script rebuilds them. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/kotmai_aya.txt`, the Lao Criminal Law of 2005 (~251 KB,
  wikisource.org).

### Changed

- The bundled models and the gold files in `resources/eval` come from UD
  release r2.19, and `scripts/download_udtreebank.sh` clones it by default
  (#387). r2.19 changes the part-of-speech tags of a few Korean-GSD and
  English-EWT words and removes one word from the Korean-GSD train split,
  so `models/korean.model`, `models/korean_pos.model`
  and `models/english_pos.model` are retrained on it with the same
  settings, and `resources/eval/korean_gsd_test_pos.txt` and
  `korean_gsd_test_pos_spaced.tsv` are rebuilt (three tags each).
  `korean_pos.model`'s held-out tagged word F1 is now 94.00% (93.95%);
  the other figures do not change. The other models' training corpora
  are byte for byte the same in both releases, so they stay as they are.

### Fixed

- Go: `SegmentBatch` and `SegmentWithPOSBatch` could stop the program
  with the runtime's fatal error "found pointer to free object" (#389).
  They write the array of texts into memory from `C.malloc`, and while
  the garbage collector was marking, Go's write barrier took what that
  memory held before for Go pointers (golang/go#19928). The array is now
  cleared before it is written.

## 0.19.0 (2026-12-21)

### Added

- Cantonese (#382): `Language::Cantonese` (`cantonese`, `yue`) in the
  library, the CLI, the C API and the nine bindings
  (`LITSEA_LANGUAGE_CANTONESE` = 8 in C, `Language.CANTONESE` in Python
  and Java), with Chinese's character types and templates (the base
  templates and `WC`), except the function-word class `F`, which lists 36
  Cantonese characters (嘅, 咗, 喺, …) in place of Chinese's 36 Mandarin
  ones. UD Cantonese-HK r2.18, spoken Cantonese from three films and the
  Legislative Council, has only a test split of four documents, so the
  settings were chosen by leave-one-document-out over three of them, and
  models trained on those three scored the fourth once: word F1 85.22%
  for segmentation, and 85.11% and tagged word F1 73.25% for POS
  (`chinese.model`: 61.76%; `chinese_pos.model`: 45.26% tagged).
  `models/cantonese.model` (3.7 MB, tag-free, not pruned) and
  `models/cantonese_pos.model` (15.6 MB, `full`, the largest bundled
  model) are trained on the whole treebank five times followed by the UD
  Chinese-GSD r2.18 train split, which raised the held-out word F1 by 5.11
  points. `scripts/download_udtreebank.sh -l yue` clones the treebank
  (and prints its test file), and `resources/eval` holds it as
  `cantonese_hk_test.txt` and `cantonese_hk_test_pos.txt`; the bundled
  models are trained on these files, so they are not held out. The
  `external_corpus` and `segment_into` benches run both models on
  `resources/zukwaa_kingtaam.txt`, 俗話傾談 (~253 KB, zh.wikisource,
  public domain).

### Changed

- The pages of the C API and of the Go, .NET and Java bindings install them
  from where 0.18.0 published them (#369): the archives of the C API on the
  GitHub release, the Go module tag, nuget.org and Maven Central. Building
  from the sources stays as a section of each page.

### Fixed

- .NET: a `Segmenter` call that starts after `Dispose` throws
  `ObjectDisposedException`, as documented, even while other calls are
  running (#384). It went on to segment whenever another call held the
  segmenter at that moment, because a disposed `SafeHandle` is closed only
  when no call holds it, so threads that segment back to back could keep
  segmenting after the `Dispose`, and the segmenter was freed only when
  they stopped. `Threads_share_a_segmenter` failed on the macOS runners this
  way (`a thread did not end in a minute`).

## 0.18.0 (2026-12-19)

### Added

- A C API (#365): the crate `litsea-c`, a header (`litsea.h`) and a shared
  and a static library, for C and C++ programs. It loads models, segments
  and tags (one text or several in one call), takes a user dictionary, and
  trains. It is experimental: `LITSEA_ABI_VERSION` changes when the
  interface does.
- A Go binding (#366): the module `github.com/mosuka/litsea/litsea-go`, over
  the C API through cgo. It loads models, segments and tags (one text or
  several in one call), takes a user dictionary, and trains; a
  `context.Context` stops a training. It is experimental, as the C API is,
  and needs the library of `litsea-c` beside it.
- A .NET binding (#367): the package `Litsea`, for .NET 10 and later, over
  the C API through P/Invoke. It loads models, segments and tags (one text
  or several in one call), with the offsets in UTF-16 and in UTF-8, takes a
  user dictionary, and trains; a `CancellationToken` stops a training. It is
  experimental, as the C API is.
- A Java binding (#368): the jar `io.github.mosuka:litsea`, for Java 21 and
  later, over `litsea-binding-core` through JNI. It loads models, segments
  and tags (one text or several in one call), with the offsets in UTF-16
  and in UTF-8, takes a user dictionary, and trains; a `CancelToken` stops a
  training. It is experimental.
- Releases of the C API and of the Go, .NET and Java bindings (#369): the
  release workflow builds the library of the C API and the JNI library for six
  targets (Linux on glibc 2.17 or later, macOS 13.0 or later, and Windows, on
  x86_64 and on aarch64), runs each package from a project of its own on five
  of them, attaches the archives of `litsea-c` to the release, and publishes
  the package `Litsea` to nuget.org, the jar to Maven Central and the tag
  `litsea-go/v<version>` of the Go module. A manual run builds and checks all
  of them, and tries the login to nuget.org and the validation of the upload
  by Maven Central, without publishing.
- `CoreSegmenter::visit_tokens` in `litsea-binding-core` (#365): lends the
  byte ranges and the tags of each sentence to a closure, for the bindings
  that copy the tokens into memory of their own.

## 0.17.0 (2026-12-12)

### Added

- `Segmenter::segment_with_pos_into` (#318): the allocation-free variant
  of `segment_with_pos`, as `segment_into` is of `segment`. It returns the
  token byte ranges and one tag per range, both borrowed from a reusable
  `SegmentBuffer`. `segment_with_pos` is now a wrapper over it, and
  `litsea segment --pos` uses it with one buffer per thread.
- `scripts/download_udtreebank.sh -l zh-hans` clones UD Chinese-GSDSimp,
  the sentences of UD Chinese-GSD in Simplified characters (#331).
  `resources/eval` holds its test split as `chinese_gsdsimp_test.txt` and
  `chinese_gsdsimp_test_pos.txt`.
- Thai (#332): `Language::Thai` (`thai`, `th`) in the library, the CLI and
  the five bindings (`Language.THAI` in Python), with nine character types
  (consonants, leading vowels, following vowels, combining marks and
  whitespace, plus the shared ones) and the 38 base templates plus the
  `TW` character trigrams of #336 and the `QW` character 4-grams of
  #343, without `WC`. `models/thai.model` (1.2 MB) and
  `models/thai_pos.model` (4.3 MB) are trained on the space-preserving
  corpus of the UD Thai-TUD r2.18 train split; on its test split,
  held-out word F1 is 89.05% and 89.09%, and tagged word F1 77.79%
  (88.40%, 88.46% and 77.31% without the 4-grams, and 83.54%, 83.65%
  and 72.82% without either).
  `scripts/download_udtreebank.sh -l th` clones UD Thai-TUD,
  `resources/eval` holds its test split as `thai_tud_test.tsv` and
  `thai_tud_test_pos_spaced.tsv`, and
  `resources/phraratchaphongsawadan.txt` (a public-domain chronicle from
  th.wikisource) feeds the `thai` and `thai-two-stage` benches.
- Classical Chinese (#334): `Language::ClassicalChinese`
  (`classical_chinese`, `lzh`) in the library, the CLI and the five
  bindings (`Language.CLASSICAL_CHINESE` in Python), with Chinese's
  character types and the base templates only (no `WC`, `TW` or `QW`).
  `models/classical_chinese.model` (1.2 MB, tag-free) and
  `models/classical_chinese_pos.model` (5.8 MB) are trained on the UD
  Classical_Chinese-Kyoto r2.18 train split, as its sentences followed
  by its paragraphs. Kyoto's dev and test splits share their works with
  the train split, so the settings were chosen by leave-one-document-out
  over the 8 works of the train split. Averaged over held-out works, the
  segmentation model scores 95.21% word F1 (81.69% to 99.15% per work)
  and the POS model 95.10% word F1 and 80.71% tagged word F1; on the test
  split, 98.31%, 98.04% and 87.83%. `scripts/download_udtreebank.sh -l lzh` clones the
  treebank, `scripts/corpus_udtreebank.sh -j` writes one paragraph per
  line, `resources/eval` holds the test split per sentence and per
  paragraph (`classical_chinese_kyoto_test*.txt`), and
  `resources/shiji.txt` (史記 from zh.wikisource, without punctuation)
  feeds the `classical_chinese` and `classical_chinese-two-stage`
  benches.
- Vietnamese (#333): `Language::Vietnamese` (`vietnamese`, `vi`) in the
  library, the CLI and the five bindings (`Language.VIETNAMESE` in
  Python), with English's character types and the base templates plus
  the `SY` syllable templates (no `WC`, `TW` or `QW`). Vietnamese puts a
  space between syllables, and a word can contain spaces (`sinh viên`).
  On a model without tag-dependent features, the segmenter decides the
  two gaps around a single space together, by the sum of their margins;
  on any Vietnamese model, a space at the start or the end of a sentence
  or in a run of spaces is a token of its own. A user-dictionary decision
  on one gap of a single space is copied to the other, and a dictionary
  decision wins over the boundaries at the edges and in runs.
  `models/vietnamese.model` (725 KB, tag-free, not pruned) and
  `models/vietnamese_pos.model` (2.4 MB) are trained on the train **and
  dev** splits of UD Vietnamese-VTB r2.18, a quarter of the sentences
  rewritten with their punctuation attached; every setting was chosen on
  dev with models trained on train alone. On the test split, word F1 is
  91.07% and 91.08%, and tagged word F1 80.41%; looking up the pair of
  syllables around each space in the same training data scores 90.75%.
  `scripts/download_udtreebank.sh -l vi` clones the treebank,
  `scripts/attach_punctuation.py` attaches the punctuation of a
  space-preserving corpus to the neighboring words, `resources/eval`
  holds the test split as `vietnamese_vtb_test.tsv` and
  `vietnamese_vtb_test_pos_spaced.tsv`, and
  `resources/viet_nam_phong_tuc.txt` (Việt Nam phong tục by Phan Kế
  Bính, from vi.wikisource) feeds the `vietnamese` and
  `vietnamese-two-stage` benches.
- Character trigram feature templates `TW1`–`TW4` for the boundary
  classifier (#336). Each reads three consecutive characters, in the
  windows of `TC1`–`TC4`. Japanese, English and Thai use them: on the
  UD r2.18 dev splits they raised the best word F1 by more than one
  standard error (Thai by 4.76 points, Japanese by 0.26 and English by
  0.18). Chinese and Korean, which did not gain, do not use them. A
  segmentation model with `TW` features starts with the line
  `litsea-segmentation v2`, and a two-stage model whose stage 1 has them
  with the magic line `litsea-two-stage v2`; models without them are
  written as before. litsea 0.16.0 and earlier refuse such a model
  (`Invalid bias at line 1`, or `unsupported two-stage model version`)
  instead of loading it without its trigrams, and the loader refuses a
  `TW` line in a file that does not declare version 2.
  `scripts/collapse_binary_perceptron.py` writes the version line and
  `scripts/prune_adaboost_model.py` keeps it.
- Character 4-gram feature templates `QW1`–`QW3` for the boundary
  classifier (#343). Each reads four consecutive characters, in the
  three four-character windows that span a boundary. Only Thai uses
  them. On the UD r2.18 dev splits they raised the best word F1 by more
  than one standard error for Thai (by 0.90 points) and English (by
  0.09), and not for Japanese, Chinese or Korean; English, whose model
  retrained with them scored 98.60% on the test split against 98.59%,
  for 14% more segmentation instructions and twice the file size, does
  not use them. They need a larger model: `thai.model` keeps 35,000
  features instead of 20,000. In `cargo bench -- external_corpus` on
  one core of the development machine, alternating with the Thai models
  trained without them (medians of four runs each), `thai.model` ran at
  0.82 times and `thai_pos.model` at 0.90 times their throughput. A
  segmentation model with `QW` features starts with the line
  `litsea-segmentation v3`, and a two-stage model whose stage 1 has them
  with `litsea-two-stage v3`. litsea 0.16.0 and earlier refuse such a
  model, and the loader refuses a `QW` line in a file that does not
  declare version 3. Models without `QW` features segment with the same
  number of instructions as before and load with up to 1.9% more
  (counted with `perf stat` on the other eight bundled models).
- Syllable feature templates `SY1`–`SY3` for the boundary classifier
  (#333): the unit before a space, the unit after it, and both, at the
  gaps on both sides of the space (for a run of spaces, at the gap before
  the run and the gap after it). A unit is a maximal run of letters,
  digits and combining marks, or any other character on its own,
  lowercased. Only Vietnamese uses them: on the UD Vietnamese-VTB dev
  split they raised word F1 by 2.74 points. A segmentation model with
  `SY` features starts with the line `litsea-segmentation v4`, and a
  two-stage model whose stage 1 has them with `litsea-two-stage v4`.
  litsea 0.16.0 and earlier refuse such a model, and the loader refuses
  an `SY` line in a file that does not declare version 4. The other
  twelve bundled models extract the same features as before, and segment
  with between 0.13% fewer and 0.18% more instructions and load with
  0.10% to 0.27% more (counted with `perf stat`).
- `litsea segment --format space|tsv` (#358). `tsv` writes the tokens
  separated by tabs instead of spaces, so a space inside a Vietnamese
  word and a space token between two words read apart. The output is
  the space-preserving TSV that `evaluate --format tsv` and
  `extract --format tsv` read, with `--pos` as `word/POS` tokens. With
  `tsv`, an input line that still contains a tab once trimmed is an
  error (exit code 1) after the lines before it are written, since no
  token can hold a tab. The default output is unchanged, and segments
  with between 0.001% and 0.061% more instructions on the bench corpora
  of the bundled models (counted with `perf stat`).

### Changed

- The bundled Chinese models are trained on Simplified as well as
  Traditional characters (#331). `chinese.model` and `chinese_pos.model`
  were trained on UD Chinese-GSD alone, whose text is in Traditional
  characters; they are now trained on its train split followed by that of
  UD Chinese-GSDSimp. On the GSDSimp test split, word F1 of
  `chinese.model` rose from 80.68% to 90.33% and tagged word F1 of
  `chinese_pos.model` from 67.27% to 82.04%; on the GSD test split they
  moved from 90.69% to 90.46% and from 82.29% to 81.99%. `chinese.model`
  is trained for 150 epochs instead of 100 and pruned to 80,000 features
  instead of 70,000. It grew from 2.0 MB to 2.3 MB, and
  `chinese_pos.model` from 8.3 MB to 12 MB. In
  `cargo bench -- external_corpus` on one core of the development
  machine, alternating with the previous models, `chinese.model` ran at
  0.98 times and `chinese_pos.model` at 0.97 times their throughput.
- `japanese.model`, `english.model`, `japanese_pos.model` and
  `english_pos.model` are retrained with the `TW` templates (#336), and
  need a litsea newer than 0.16.0. On the test splits, word F1 of
  `japanese.model` rose from 96.70% to 97.20% and of `english.model` from
  98.31% to 98.59%; word and tagged word F1 of `japanese_pos.model` from
  96.78% and 92.95% to 97.11% and 93.20%, and of `english_pos.model` from
  98.30% and 90.55% to 98.59% and 90.82%. `japanese.model` is trained for
  100 epochs instead of 50 and pruned to 80,000 features instead of
  40,000, and `english.model` for 100 epochs instead of 20 and pruned to
  10,000 features. The files grew: `japanese.model` from 1.1 MB to
  2.5 MB, `english.model` from 125 KB to 266 KB, `japanese_pos.model`
  from 5.7 MB to 8.2 MB and `english_pos.model` from 3.1 MB to 3.4 MB.
  In `cargo bench -- external_corpus` on one core of the development
  machine, alternating with the previous models (medians of four runs
  each), `japanese.model` ran at 0.81 times, `english.model` at 0.87
  times, and `japanese_pos.model` and `english_pos.model` at 0.86 times
  their throughput; single pairs of runs ranged from 0.60 to 1.32 times.
- Loading a model takes fewer instructions (#336): the loader finds the
  template of a feature line by the prefix before its first `:` instead
  of trying every template. Counted with `perf stat` on the bundled
  models as they were before this change, loading a segmentation model
  takes 10.6% to 14.0% fewer instructions and a two-stage model 0.4%
  to 6.2% fewer.

- Segmentation and POS tagging are faster, with the same output (#318).
  On one core of the development machine, over the benchmark corpora,
  `segment_with_pos` with the bundled `*_pos.model` files runs 1.45 to 1.6
  times as fast as before, `segment_with_pos_into` 1.9 to 2.0 times as
  fast as `segment_with_pos` did, and `segment` with the bundled
  segmentation models 1.1 to 1.3 times as fast. Stage 2 of POS tagging reads the characters and types that
  stage 1 left in the buffer instead of rebuilding them per word, and
  scores with dense per-class rows; the sequential pass of the boundary
  classifier reads four folded tables instead of sixteen; and character
  types of the Basic Multilingual Plane come from a table built per
  language. A loaded two-stage model takes 1.4 to 3.5 MiB more memory.
- In every binding, POS tagging reuses the segmenter's scratch buffer, and
  no call waits for that buffer any more (#319). The output is the same.
  On one core of the development machine, over the benchmark corpora,
  `segment_with_pos` runs 1.03 to 1.08 times and `segment_with_pos_batch`
  1.10 to 1.15 times as fast as before. A call that finds the buffer in
  use runs on a fresh one instead of waiting for it, so concurrent
  `segment_batch` calls on one segmenter (the Python and Ruby bindings run
  them with the GIL or GVL released) no longer run one at a time: with 8
  threads they segmented 5.8 to 5.9 times as much text per second.
- In English, Vietnamese and Korean, a user-dictionary word is applied
  only where it starts and ends at a unit boundary: not inside a run of
  letters, digits and combining marks (#357). With `New York` registered,
  `New Yorkshire` is no longer split into `New York shire`; `an ninh` no
  longer splits `ban ninh`, and `현대` no longer splits the eojeol
  `현대증권`. This changes the output of an existing dictionary wherever
  one of its words occurred inside such a run, in every binding and in the
  CLI, and has no option. Japanese, Chinese, Classical Chinese and Thai,
  whose words split runs of letters, match as before. In `evaluate
  --format tsv` on the test splits, with the first two letters of every
  gold token of three or more letters as the dictionary, Word F1 rose from
  35.94% to 99.91% in Korean (99.91% without a dictionary) and from
  20.40% to 98.18% in English (98.59%). With every gold token of two or
  more characters it moved from 99.40% to 99.44% in Vietnamese, stayed at
  99.99% in Korean, and fell from 99.45% to 99.32% in English, whose gold
  also splits inside runs (`it|s`, `398,487|MMBTU`). A start inside a run
  skips the dictionary lookup, and ASCII, Latin and Hangul letters are
  classified without the Unicode tables: on the bench corpora, `segment`
  with those dictionaries ran 7.0% fewer instructions in English, 10.2%
  fewer in Vietnamese and 0.07% more in Korean, and Vietnamese `segment`
  without a dictionary 10.7% fewer (its syllable features classify the
  same characters).
- The segmenter normalizes its input to the form the bundled models were
  trained on (#359). A sentence that is not in Unicode NFC is scored in
  NFC, and a Vietnamese segmenter also moves the tone mark of an open
  syllable ending in `oa`, `oe` or `uy` (not after `q`) from the second
  vowel to the first, as VTB writes it (`hoà` to `hòa`, `khoẻ` to `khỏe`,
  `thuỷ` to `thủy`). The input is not rewritten: ranges and tokens are the
  caller's own characters, and a boundary inside a group of characters
  that NFC composed moves to its end. User-dictionary words and lookups
  are normalized the same way, so a word matches in either form. This
  applies in the library, the CLI and every binding, with no option. NFD
  input used to split decomposed letters apart: on the test splits in NFD,
  Word F1 rose from 4.62% to 99.91% in Korean, from 80.01% to 97.20% in
  Japanese and from 75.20% to 91.07% in Vietnamese, the NFC values, and
  the Vietnamese split with its tone marks moved to the second vowel from
  91.02% to 91.07%. Output for NFC input is unchanged on every bundled
  model and bench corpus, with and without a dictionary of gold words. The
  check reads one more bit of the character type table: on the bench
  corpora, `segment` of NFC text ran 0.43% (English) to 0.84% (Classical
  Chinese) more instructions, 2.17% more in Vietnamese (the tone marks)
  and 2.82% more in Thai (whose vowel and tone marks need the quick
  check). The library depends on `unicode-normalization` (MIT or
  Apache-2.0, and Unicode-3.0).

### Fixed

- `scripts/download_udtreebank.sh` clones UD release r2.18, the release
  the bundled POS models (`models/*_pos.model`) and the gold files in
  `resources/eval` were built from, instead of the default branch of the
  treebank (#321). The default
  branch had moved past r2.18: it tags three words of the Korean-GSD test
  split differently, so the Korean POS gold built from it did not match
  `resources/eval`, and a few lines of the Korean training corpora and of
  the English POS training corpus differ. A new `-r` option clones another
  release. An existing treebank directory is reused only if it is a
  checkout of the release; any other directory, such as a checkout the
  script made before, stops it with an error.
- `cargo bench` writes the HTML report in `target/criterion/` on a
  machine without gnuplot (#326). The workspace declared criterion
  without its default features, which turned off `plotters`, the plotting
  backend criterion falls back to, so without gnuplot it wrote only JSON.
  The workspace now enables `plotters`.
- `make test-litsea-php-pie` passes in a checkout whose path contains
  `cargo` (#329). To check that a second `make` would not rebuild the
  module, it grepped the output of `make -n` for `cargo`, which also
  matched the checkout path in make's `Entering directory` line. It now
  asks `make -q modules/litsea.so`, which exits with 0 only when the
  module is up to date.
- `litsea segment --threads N` writes the lines before an input line it
  cannot read, such as a line of invalid UTF-8, as the single-threaded
  path does (#358). It dropped the lines already read into the chunk
  being filled, so with the bad line third it wrote none of the two lines
  before it.

### Documentation

- The API documentation of every crate builds with rustdoc warnings as
  errors (#320). Two public items of `litsea` linked to private ones,
  `Language::char_type` and `evaluation::parse_gold_pos_line`; their docs
  now name the private item in plain text or link to a public one. The
  `litsea-wasm` crate documentation linked to `Segmenter::from_bytes`
  without a path rustdoc could resolve, and the `litsea-php` crate
  documentation gave a link a redundant target. The Format job of the
  regression workflow now runs `cargo doc --workspace --no-deps` with
  `RUSTDOCFLAGS="-D warnings"`, and `make check-docs` runs the same
  command.

## 0.16.0 (2026-11-09)

### Changed (breaking)

- **Node.js types:** `index.d.ts` declares the training metrics as
  `BinaryMetrics`, `MulticlassMetrics` and `TwoStageMetrics` instead of
  `JsBinaryMetrics`, `JsMulticlassMetrics` and `JsTwoStageMetrics` (#286).
  The new names are the ones the `train()` signatures already used, and
  they match the classes (`Segmenter`, `Trainer` and so on) and the Python
  binding. TypeScript code that imports a `Js…Metrics` type must import the
  new name; JavaScript is unaffected.

### Changed

- `scripts/wikitexts.sh` is removed (#288). Nothing referenced it: it
  fetched the plain text of random Wikipedia articles through the
  MediaWiki API, one request per title, and built no training corpus. Build
  a corpus from a Wikipedia dump with `scripts/corpus_wikidump.sh`.
  `scripts/split_sentences.sh`, which it called, stays.

### Fixed

- Node.js: the return types of `Trainer`, `PerceptronTrainer` and
  `TwoStageTrainer` `train()` in `index.d.ts` named types the file did not
  declare, so TypeScript could not resolve them (`Cannot find name
  'BinaryMetrics'`) (#286). `make test-litsea-nodejs` now type-checks
  `index.d.ts` with `tsc`.
- WebAssembly: the `litsea-wasm` npm package ships the `cache.js` helper and
  its `cache.d.ts`; import it as `litsea-wasm/cache.js` (#286). None of the
  published versions (0.13.0 to 0.15.0) did: `make build-litsea-wasm`
  copied the two files into `pkg/`, but the `files` list of the
  `package.json` that wasm-pack writes left them out. Regression now builds
  the package and checks its file list (`make check-litsea-wasm-package`).
- `litsea segment --user-words` and `litsea evaluate --user-words`: a line
  of the dictionary that cannot be read, such as one that is not valid
  UTF-8, is reported with the file and the line (`cannot read user
  dictionary words.txt, line 2: stream did not contain valid UTF-8`)
  (#287). The error used to be `stream did not contain valid UTF-8` alone.
- `scripts/corpus_wikidump.sh -l ja` no longer fails at the tokenizer
  (#288). The Japanese token filter reached lindera as
  `-t '-t japanese_compound_word:…'`, which lindera 6.0.0 rejects
  (`a value is required for '--token-filter'`), so
  the script stopped after the extraction and left an empty corpus. The
  filter is now passed as one argument, without `eval`, and the numeral
  compounds (`三百二十五`) are built as documented.
- `scripts/prune_adaboost_model.py` copies the bias line through, as its
  docstring says, instead of always writing `0`, and breaks ties at the
  top-N cut by feature name instead of by file order (#288). The bundled
  collapsed models have a bias of `0`, so pruning them gives the same bias.

### Documentation

- PHP: the docs describe a source build that stops with `Unable to
  generate bindings for PHP` after errors in clang's `xmmintrin.h` and
  `emmintrin.h` (#299). With several LLVM versions installed, bindgen can
  take libclang from one and clang's headers from another; setting
  `LIBCLANG_PATH` and `CLANG_PATH` to one version fixes the build.
- The `litsea-php` README no longer says that there is no prebuilt
  package (#289): PIE 1.4 or later downloads a prebuilt `litsea.so` from
  the GitHub release when one matches the PHP version, thread-safety mode
  and platform, and otherwise compiles the extension.
- The repository is licensed under MIT only. `resources/eval/README.md`
  and the guide for adding a language called it "MIT / Apache-2.0"
  (#289).
- The corpus guide lists what `scripts/corpus_wikidump.sh` needs: `wicket`,
  `shuf`, bash 4 or later, and a lindera that embeds the dictionary of the
  language (`cargo install lindera-cli --features embed-unidic`, and
  `embed-ko-dic` or `embed-cc-cedict`); a plain `cargo install lindera-cli`
  has no embedded dictionary (#288). The usage text of
  `scripts/corpus_udtreebank.sh` says that `-p -s` also produces the
  two-stage POS training corpus for `litsea extract --pos --format tsv`.

## 0.15.0 (2026-10-28)

### Added

- `litsea segment --user-words FILE` and `litsea evaluate --user-words FILE`
  (#263): a user dictionary that forces registered words into single
  tokens at runtime, without retraining. The file is UTF-8 with one word
  per line; a byte order mark at its start is ignored (#275). An
  occurrence of a registered word gets a boundary at each edge and none
  inside, overlapping occurrences are resolved leftmost-longest, and the
  forced decisions enter the model's boundary-tag history like model
  decisions, so tag-dependent models keep consistent features. The optional
  `--user-words-gate RATIO` applies an occurrence only if the share of
  the model's margin it would overturn is at most `RATIO`, which guards
  dictionaries that contain short entries without per-model tuning. In
  the library the dictionary is `litsea::UserDictionary`, attached with
  `Segmenter::with_user_dictionary` / `set_user_dictionary` and honored
  by `segment`, `segment_into` and `segment_with_pos`;
  `litsea-binding-core` adds `build_user_dictionary`,
  `build_segmenter_with` and the `*_with` constructors of
  `CoreSegmenter` for the bindings. Without a dictionary the segmentation
  hot path is one check per sentence and the differential tests still pin
  bit-identical output. Measured with `litsea evaluate` on the 543
  sentences of the UD Japanese GSD test set with `japanese.model` (Word F1
  96.70 without a dictionary): an oracle dictionary of the 259 gold words
  of two or more characters that the model misses scores 96.54 as is
  (two-character fragments break other words) and 98.20 with gate 0.5;
  its 126 words of three or more characters score 98.14 as is and 98.07
  with gate 0.5.
- The user dictionary in all five bindings (#263): every segmenter
  constructor accepts the words and the gate — keyword arguments
  `user_words=` / `user_words_gate=` in Python and `user_words:` /
  `user_words_gate:` in Ruby, optional trailing arguments `userWords` /
  `userWordsGate` in Node.js and WebAssembly (`fromBytes`), and
  `$user_words` / `$user_words_gate` in PHP, where named arguments work
  too. A gate outside `0.0..=1.0` raises each host's invalid-argument
  error. Each binding's parity test compares its output with
  `litsea segment --user-words` (the WebAssembly fixtures gain a
  dictionary column), and the Node.js typings and PHP stubs are
  regenerated.
- UPOS tags on user dictionary entries (#264): `segment --pos` and
  `evaluate --pos` give every token that is a tagged dictionary word the
  registered tag, ahead of both the model's lexicon and its stage-2
  tagger, while every other token keeps the tagger's tag (the stage-2
  tagger never reads another word's tag). In the `--user-words` file a
  word may be followed by a TAB and one of the 17 UPOS tags; an empty
  word, an extra column, an empty or unknown tag, and a word tagged
  differently on two lines are errors that name the line, with or without
  `--pos`. In the library, `UserDictionary::add_with_pos(word, Upos)`
  registers a tagged word and `UserDictionary::pos(word)` reads the tag
  back; `Segmenter::segment_with_pos` applies the tags, and `segment` /
  `segment_into` ignore them (their code is unchanged). Without a gate the
  tagged tokens are exactly the occurrences the dictionary forces; with a
  gate, a rejected occurrence that the model emits exactly as registered
  anyway is tagged too. `litsea-binding-core` adds
  `build_user_dictionary_with_tags(words, word_tags, gate)`. Measured with
  `litsea evaluate --pos` on the 543 sentences of the UD Japanese GSD test
  set with `japanese_pos.model` (Word F1 96.78 and Tagged Word F1 92.95
  without a dictionary): an oracle dictionary of the 531 gold words of two
  or more characters that the model does not produce at the gold span with
  the gold tag scores Tagged Word F1 92.30 untagged and 94.09 with each
  word's most frequent gold tag (93.82 and 95.58 with gate 0.5); its 213
  words of three or more characters score 94.13 and 94.97. Word F1 is the
  same with and without the tags.
- UPOS tags on user dictionary entries in all five bindings (#264): every
  segmenter constructor accepts a word-to-tag mapping next to the user
  words — the keyword argument `user_word_tags=` (a dict) in Python and
  `user_word_tags:` (a Hash) in Ruby, the optional trailing argument
  `userWordTags` (an object) in Node.js and WebAssembly (`fromBytes`), and
  `$user_word_tags` (an array) in PHP, where named arguments work too.
  Those words are registered like the user words, and `segment_with_pos`
  gives their tokens the registered tag; a tag that is not one of the 17
  UPOS tags raises each host's invalid-argument error. Each binding's
  parity test compares its output with `litsea segment --pos` on a tagged
  `--user-words` file (the WebAssembly fixtures gain tagged rows), and the
  Python typings, the Node.js typings and the PHP stubs are updated.
- Tags for one-character user dictionary words (#276): a word of one
  character with a tag (`楓<TAB>PROPN` in a `--user-words` file,
  `UserDictionary::add_with_pos("楓", Upos::PROPN)` in the library, or an
  entry of the bindings' word-to-tag mapping) is a tag-only entry. It
  changes no boundary, and `segment_with_pos` gives its tag only to the
  tokens that are exactly that character; an untagged one-character word
  is still ignored, and `len` and `contains` count the entries. It suits
  one-character names (`楓/NOUN` becomes `楓/PROPN` with
  `japanese_pos.model`) and symbols that the training data lacks
  (`★/PUNCT` becomes `★/SYM`). Tags chosen this way from the UD test sets
  gained nothing on held-out sentences and lost tagged tokens for Chinese
  and Korean, since most one-character errors are function words whose
  tag depends on the context; the docs warn against such entries.

### Changed (breaking)

- The legacy TinySegmenter models `models/RWCP.model` and
  `models/JEITA_Genpaku_ChaSen_IPAdic.model` are removed (#267). litsea
  did not reproduce TinySegmenter with them: on the 543 sentences of the
  UD Japanese GSD test set, `RWCP.model` matched TinySegmenter 0.2 on 51
  sentences (Word F1 73.13 against TinySegmenter's 87.19), because of the
  bias line below, the `TW*` features removed in #59 and the character
  classes changed in #56, #58 and #134. Neither file was a release asset.
  Migration: use `models/japanese.model` (Word F1 96.70 on the same
  sentences); the examples in the docs and READMEs now run it.
- `AdaBoost::load_model_from_reader` rejects a model file with a weight
  line after its bias line, returning `LitseaError::InvalidData` that
  names the line (#267). The loader rebuilt the bias from the weights read
  before the bias line, so such a file silently loaded with a different
  bias: `RWCP.model`, whose bias line was first, got -0.43255 instead of
  -0.0332. #101 had kept that behavior for legacy files. Every loader
  built on it is affected, including the `[stage1]` section of two-stage
  models, the CLI and the bindings. `save_model` has always written the
  bias line last, and every bundled model loads unchanged. Migration: put
  the bias line last in a hand-written model file.

### Fixed

- A UTF-8 byte order mark (U+FEFF) at the start of the standard input of
  `litsea segment`, the gold corpus of `litsea evaluate` or the corpus of
  `litsea extract` is ignored (#281). It was read as text: `segment`
  printed it as a token of its own, a one-sentence gold that
  `japanese.model` reproduces exactly scored Word F1 72.73% instead of
  100.00%, and `extract` wrote it into the features and the lexicon. In
  the library, every `Extractor` method ignores it: the path-based ones,
  which the bindings' extractors call, and their in-memory `*_to_writer`
  twins, which stay byte-identical to them. A U+FEFF anywhere else is
  still read as text.

### Documentation

- Model file sizes in the docs, the binding READMEs and code comments are
  stated in decimal units (1 MB = 1,000,000 bytes) and match the files in
  `models/` (#269): the two-stage models are ~3.1-8.3 MB
  (`japanese_pos.model` ~5.7 MB, `chinese_pos.model` ~8.3 MB,
  `korean_pos.model` ~4.1 MB, `english_pos.model` ~3.1 MB), all models
  86 KB-8.3 MB and 25 MB together. Some figures were binary units
  written as MB, and `korean_pos.model` (~5.0 MB) and `english_pos.model`
  (~3.6 MB) in the model file format page were stale.

## 0.14.3 (2026-09-25)

### Fixed

- The `litsea` gem on RubyGems can now be installed (#247). None of the
  published gems (0.13.0, 0.14.0, 0.14.1 and 0.14.2) could: they shipped the
  binding's workspace member `Cargo.toml`, which inherits from a workspace
  root the gem does not contain, so `gem install` stopped with
  `failed to find a workspace root`. `rake build` now builds the gem from
  the crate as `cargo package` normalizes it, with `litsea` and
  `litsea-binding-core` pinned to the gem's own version on crates.io, and
  ships the LICENSE. The release workflow installs the gem in a clean
  container on Linux and on macOS before pushing it, and the regression
  workflow does the same on every change. The docs now list every
  prerequisite of `gem install litsea`: libclang and a C compiler with
  `make`, besides a Rust toolchain.

## 0.14.2 (2026-09-25)

### Fixed

- A tag push whose non-PHP test jobs fail no longer publishes a GitHub
  release that holds only the PIE binaries (#242). `create-release` is
  skipped in that case, and `build-php-binaries` accepted a skipped
  `create-release` so that a `workflow_dispatch` from a branch could run it
  as a dry run; its upload step then created the release itself. It now
  accepts a skipped `create-release` only off a tag.
- `./configure` for `litsea-php` no longer prints
  `shtool:mkdir:Error: invalid number of arguments` on PHP 8.1–8.3 (#244),
  which showed up in every `pie install mosuka/litsea` that builds from
  source and made a successful install look broken. `config.m4` does not
  call `PHP_NEW_EXTENSION`, so no build directory was registered; it now
  registers `modules/` with `PHP_ADD_BUILD_DIR`. The build itself was never
  affected.

## 0.14.1 (2026-09-23)

### Added

- Prebuilt PIE binaries for `litsea-php` (#238). Every release now attaches
  `php_litsea-<tag>_php<8.1..8.5>-<x86_64|arm64>-<linux-glibc|darwin-bsdlibc>-<nts|zts>.zip`
  assets (Linux x86_64 and arm64, macOS on Apple silicon), and `composer.json` lists `pre-packaged-binary` ahead of
  `composer-default`, so `pie install mosuka/litsea` on PIE 1.4 or later
  downloads the module instead of compiling it: no Rust toolchain on the
  user's machine. The Linux builds run on Ubuntu 22.04 and therefore need
  glibc 2.35 or newer; musl, older glibc, Intel Macs and older PIE releases fall
  back to the source build as before. The release job also checks that every
  module loads, reports the release version and links nothing beyond libc,
  and CI now builds the extension on macOS, which 0.14.0 never did.

### Changed

- The PHP docs now say what a source build needs beyond Rust and libclang:
  PIE's build tools (`autoconf`, `libtool`, `make`) and `unzip` (#238).

### Fixed

- `litsea-php` links on macOS (#238). The cdylib references Zend symbols
  that the `php` binary provides at load time; Apple's linker rejects
  those unless told to resolve them lazily, so every macOS build failed
  with "Undefined symbols for architecture arm64". `build.rs` now passes
  `-undefined dynamic_lookup` for the cdylib, the way PyO3 does for Python
  extension modules.
- `litsea-php/config.m4` no longer rejects installations whose
  `php-config --php-binary` is `NONE`, as Homebrew's `php@X.Y-zts` formulae
  report (#238). It falls back to the `php` on PATH when that binary has
  the version `php-config` describes, and says which installation to
  point `--with-php-config` at otherwise.

## 0.14.0 (2026-09-23)

### Added

- `litsea-php` can be published on Packagist and installed with PIE (#227).
  The package manifest moved from `litsea-php/composer.json` to the
  repository root as `mosuka/litsea` -- Packagist only reads a root
  `composer.json`, and PIE's `php-ext.build-path` points it back at
  `litsea-php/`. New `litsea-php/config.m4` and `Makefile.frag` turn PIE's
  `phpize` / `configure` / `make` sequence into `cargo build --release -p
  litsea-php` and install the result as `litsea.so`; `make
  test-litsea-php-pie` exercises that path in CI. Composer itself ignores
  `php-ext` packages, so `composer require` is not an installation route.
- `litsea-php/stubs/litsea.stubs.php` declares the extension's classes and
  functions for IDEs, PHPStan and Psalm (#227). It is generated from the
  compiled extension by `litsea-php/tools/generate-stubs.php` (`make
  stubs-litsea-php`), and `StubsTest` fails when it is out of date.

### Changed

- **Breaking (PHP):** the extension registers as `litsea` instead of the
  crate name `litsea-php` (#227). PIE does not allow hyphens in an extension
  name, and `php -m`, `extension_loaded()`, `extension=litsea` and the
  installed `litsea.so` now agree on one name. Code that checked
  `extension_loaded('litsea-php')` must check `'litsea'`. The Cargo artifact
  is still `liblitsea_php.so`.
- The 0.13.0 notes below say `litsea-php` was distributed on Packagist as
  `litsea/litsea`. It never was (#227); the package is `mosuka/litsea`, and
  the first version on Packagist is the first one tagged with the root
  `composer.json`.
- `litsea-nodejs` pins `@napi-rs/cli` to an exact version (3.10.4) and
  regenerates its committed `index.js` / `index.d.ts` with it (#234). With
  the previous `^3.0.0` range, CI compared the committed entry points
  against whatever CLI npm served that day, so the upstream template
  changes in 3.9.1 and 3.10.0 failed every PR. The regenerated loader also
  exports `__napiBindingTarget`, the artifact it loaded, as every napi-rs
  3.10 loader does.

## 0.13.0 (2026-08-23)

### Added

- In-memory extraction and training APIs (#218), so the whole pipeline can
  run without a filesystem -- for embedders that have none, or that already
  hold the corpus in memory. (The WebAssembly binding deliberately still
  does not train; see #221.) Every path-based method gained a twin: `Extractor`'s
  six `extract*` methods gained `*_to_writer` forms (the two-stage one
  writing its three outputs to three writers), `Trainer` /
  `PerceptronTrainer` / `TwoStageTrainer` gained `from_features`
  constructors and `train_to_writer`, `Trainer` and `PerceptronTrainer`
  gained `load_model_from_reader`, and `AdaBoost` gained
  `initialize_features_from_str` / `initialize_instances_from_str`. Features
  are taken as `&str` rather than a reader because `AdaBoost` scans them
  twice. The in-memory route produces byte-identical output to the path
  route, which the tests assert; the path methods are now thin wrappers over
  the in-memory ones and are compiled out on `wasm32-unknown-unknown`, where
  the twins still work.

- New crate `litsea-wasm` (#206): the WebAssembly binding for browsers, Deno,
  and bundlers, built with wasm-bindgen and published to npm as
  `litsea-wasm` (the Node.js binding keeps the short `litsea` name). The
  release module is 178 KB, 82 KB gzipped. Exposes `Segmenter.fromBytes`,
  `segment`, `segmentBatch`, `segmentTokens`, `segmentWithPos`,
  `segmentWithPosBatch`, and `Token` with byte offsets; errors carry
  `err.code` as in the Node.js binding. Ships an optional
  `js/cache.js` helper that keeps fetched models in Cache Storage, since a
  model crosses the network once per visitor.
  Three things this host cannot do, each measured rather than assumed:
  **no `fromUri`** (reqwest's wasm backend has no `connect_timeout`, which
  `litsea::model_io` sets, so `--features remote_model` does not build for
  wasm32 -- the page fetches the model instead), **no training** (the
  extractor and trainers are path-based and wasm32 has no filesystem; #218
  tracks the in-memory APIs that would lift this), and consequently
  **no `CancelToken`**. Browser tests compare against fixtures
  generated by the `litsea` CLI, keeping the reference implementation as the
  source of truth.

- New crate `litsea-ruby` (#205): the Ruby binding for Ruby 3.1+, built with
  magnus and rb-sys and published to RubyGems as `litsea` (source-only; the
  extension compiles on install). Exposes `Litsea::Segmenter`
  (`open` / `from_bytes` / `from_uri`, `segment`, `segment_batch`,
  `segment_tokens`, `segment_with_pos`, `segment_with_pos_batch`),
  `Litsea::Token`, and the training pipeline, with an error hierarchy rooted
  at `Litsea::Error` matching the Python and PHP bindings. Language arguments
  accept a Symbol or a String. Byte offsets pair with `String#byteslice`.
  Long-running work **releases the GVL**, so other Ruby threads keep running
  and one of them can cancel a training run that is already going -- neither
  magnus nor rb-sys wraps `rb_thread_call_without_gvl`, so the binding
  declares it itself behind a panic-catching trampoline (`src/gvl.rs`), and
  two tests pin the behaviour. The gem embeds no models.

- New crate `litsea-php` (#204): the PHP binding for PHP 8.1+, built with
  ext-php-rs and distributed on Packagist as `litsea/litsea` (source plus
  build instructions -- a PHP extension is built against a specific PHP ABI,
  so there is no prebuilt package). Exposes `Litsea\\Segmenter`
  (`open` / `fromBytes` / `fromUri`, `segment`, `segmentBatch`,
  `segmentTokens`, `segmentWithPos`, `segmentWithPosBatch`), `Litsea\\Token`,
  and the training pipeline, with an exception hierarchy rooted at
  `Litsea\\LitseaException` that mirrors the Python binding's. ext-php-rs
  renames methods and properties to camelCase, so the PHP surface reads as
  `segmentWithPos()` and `$metrics->numInstances`. Byte offsets work directly
  with `substr()`, since PHP strings are byte strings. **Cancellation is
  pre-call only here**: a PHP request is single-threaded and `pcntl` handlers
  cannot interrupt a blocking native call, so unlike Python (GIL release) and
  Node.js (worker thread) there is no in-flight cancellation -- documented in
  the README and the docs. The extension embeds no models.

- New crate `litsea-nodejs` (#203): the Node.js binding, published to npm as
  `litsea` with prebuilt binaries for Linux, macOS, and Windows on x64 and
  arm64 (Node.js 20+). Built with napi-rs 3. `Segmenter.open` /
  `fromBytes` are synchronous; `fromUri`, `Extractor.extract*`, and every
  `train` return promises backed by `AsyncTask`, so the work runs on
  libuv's threadpool and the event loop keeps turning -- which is what lets
  a `CancelToken` stop a training run that is already in flight. Errors
  carry `err.code` (`invalid_argument`, `pos_unavailable`, ...) on both the
  thrown and the rejected path. Byte offsets on tokens are exact; note they
  are byte offsets, not UTF-16 indices. TypeScript definitions are generated
  by napi-rs and committed. The package embeds no models.

- New crate `litsea-python` (#202): the Python binding, published to PyPI
  as `litsea`. Built with PyO3 0.29 + maturin against the stable ABI
  (`abi3-py310`), so one wheel per platform covers Python 3.10+. It exposes
  `Segmenter` (`open` / `from_bytes` / `from_uri`, `segment`,
  `segment_batch`, `segment_tokens`, `segment_with_pos`,
  `segment_with_pos_batch`), `Language` / `Upos` / `Token`, the training
  pipeline (`Extractor`, `Trainer`, `PerceptronTrainer`, `TwoStageTrainer`)
  with an explicit `CancelToken`, and an exception hierarchy rooted at
  `LitseaError`. The model kind is detected from the file, so there is no
  `--pos`-style flag; language arguments accept a `Language` member or its
  name (`"ja"`, `"japanese"`). `segment_batch`, `segment_with_pos_batch`,
  `extract`, and every `train` release the GIL, so training can be cancelled
  from another thread. Ships type stubs and `py.typed`. The package embeds
  no models: supply one by path, bytes, or URL.

- New crate `litsea-binding-core` (#201): the FFI-independent logic shared
  by the upcoming language bindings (#200) -- Python, Node.js, PHP, Ruby,
  and WebAssembly. It provides `CoreSegmenter` (segmentation and POS
  tagging, single and batch, over a shared `Arc<Segmenter>` with a
  `Mutex<SegmentBuffer>`), model loading that detects the model kind from
  the file itself via `ModelKind::detect` (so bindings need no `--pos`-style
  flag, and a remote model is fetched only once), `TokenView` with exact
  byte offsets for both segmentation and POS output, `CoreExtractor` /
  `CoreTrainer` / `CorePerceptronTrainer` / `CoreTwoStageTrainer` driven by
  an explicit `CancelToken` (the crate never installs a signal handler, as
  the CLI's `ctrlc` handler is process-global), and `CoreError` /
  `ErrorKind` categories that each binding maps onto one native exception
  hierarchy. Builds for `wasm32-unknown-unknown`, where training and the
  blocking loaders are compiled out.
- `litsea::model_io::read_model_bytes` is now public. It resolves a model
  URI (path, `file://`, or `http(s)://` with `remote_model`) to raw bytes,
  which callers need in order to inspect a model before choosing a learner;
  `litsea-binding-core` uses it to detect the model kind without fetching a
  remote model twice.

- English language support (#194): `Language::English` (`"english"` /
  `"en"`), plus bundled `models/english.model` (tag-free segmentation,
  trained on UD English-EWT's space-preserving TSV corpus, held-out Word
  F1 98.31%) and `models/english_pos.model` (two-stage POS, held-out Word
  F1 70.33% / Tagged Word F1 65.83% -- trained and evaluated on unspaced
  text, same protocol as `korean_pos.model`; see
  [English](docs/src/language-support/english.md#english_posmodel) for
  why this is a much larger quality gap than Korean's). English adds a
  7-code character type table (`O`/`P`/`A`/`N`/`U`/`W`/`Q`; uppercase,
  whitespace, and the apostrophe are new dedicated classes) and, like
  Korean, ships without `WC*` feature templates (measured worse on a
  dev-split comparison, not just unhelpful). `corpus_udtreebank.sh -s`
  gained multiword-token (contraction) support so its space-preserving
  protocol handles English correctly (e.g. `don't` -> `do` + `n't` with
  no inserted space token); Korean's existing gold TSV is byte-identical
  after the change. New benchmark corpus `resources/pride_and_prejudice.txt`
  (Project Gutenberg #1342, public domain).
- `litsea evaluate --pos --format tsv` measures a two-stage POS model's
  real-world quality on natural, spaced input for space-delimited
  languages (issue #196), as opposed to the unspaced protocol `--pos`
  alone has always used (which matches how the two-stage pipeline itself
  trains, but doesn't reflect what `segment --pos` actually produces on
  real Korean/English text). No training or extraction code changed --
  `evaluate_pos` already reconstructs its input text from the gold token
  sequence, so a space-preserving `word/POS` gold format (new
  `resources/eval/{korean_gsd,english_ewt}_test_pos_spaced.tsv`, generated
  by a new combined `corpus_udtreebank.sh -p -s` mode) was all that was
  needed. Real-world quality: `korean_pos.model` 94.01% Word F1 (up from
  83.24% unspaced) / `english_pos.model` 77.55% Word F1 (up from 70.33%
  unspaced) -- both still well short of their dedicated space-preserving
  segmentation models (`korean.model` 99.91%, `english.model` 98.31%), and
  the gap is roughly 3.5x larger for English than for Korean.
  `evaluation::parse_gold_pos_line` gained a `tsv: bool` parameter
  (**breaking**, matching `parse_gold_line`'s existing shape) to support
  the new gold format.

- The two-stage POS pipeline can train on a space-preserving corpus
  (`litsea extract --pos --format tsv`, issue #198), and the bundled
  Korean and English POS models are retrained on it. Until now stage 1
  trained on an unspaced concatenation of the `word/POS` corpus, throwing
  away the spaces those languages' input actually contains; that also
  meant stage 2's context features (`L*`/`R*`/`cl*`/`cr*`) saw different
  neighbours during training than at inference. Both mismatches are gone,
  and held-out quality on real spaced input improves sharply:
  `korean_pos.model` 94.01% -> **99.88%** Word F1 (83.20% -> **93.95%**
  tagged), `english_pos.model` 77.55% -> **98.30%** Word F1 (69.89% ->
  **90.55%** tagged) -- within 0.03pt and 0.01pt of the dedicated
  `korean.model` / `english.model` segmentation models. English tagging is
  also ~3.6x faster (2.05M -> 7.32M chars/s), because whitespace now gets
  a single-candidate lexicon entry and ~43% of tokens skip the stage-2
  classifier through the fixed-tag path. Retraining re-chose Korean's
  stage-2 feature set (`balanced` -> `full`) and epoch count (50 -> 20)
  from a dev-split sweep. Japanese and Chinese are unchanged: their text
  has no spaces, so the space-separated corpus already matched their real
  input. New API: `Extractor::extract_two_stage_tsv` and
  `Segmenter::add_corpus_tsv_with_pos_writer` (both additive).

### Fixed

- Training is now reproducible: the same features trained twice produce the
  same model. `AveragedPerceptron::add_instance` stored its features in
  `HashSet` iteration order, which varies between sets, and perceptron
  updates are order-sensitive -- so two-stage training (and the collapse
  recipe behind the bundled segmentation models) produced a different model
  on every run, even from identical input. The features are now stored
  sorted. Found while adding the in-memory APIs (#218), whose
  "both routes produce the same model" test was flaky until this was fixed.
  Inference is unaffected, and the bundled models are unchanged; only future
  training runs differ.

- `litsea` no longer warns about an unused `BufReader` import when built for
  `wasm32-unknown-unknown`: only `load_model_from_path` uses it, and that is
  compiled out there. Noticed while adding `litsea-wasm` (#206).

### Changed (breaking)

- The joint POS tagging architecture is removed; two-stage (#147) is now
  the only segmentation + POS pipeline (#190). Removed:
  `Segmenter::with_pos_learner` / `pos_learner` / `pos_learner_mut` /
  `add_corpus_with_pos`, `Extractor::extract_with_pos`, `AnyPosModel`,
  CLI `extract --pos`, the private `packed_pos_model` scoring module, and
  the bundled `models/{japanese,chinese,korean}_pos.model` files (~39 MB;
  the blobs remain in git history). Migration: load a `litsea-two-stage
  v1` model with `TwoStageLearner::load_model*` and build the segmenter
  with `Segmenter::with_two_stage_learner`; retrain via `litsea extract
  --pos` + `litsea train --pos`. The bundled two-stage models
  already beat the removed joint models on both word and tagged-word F1
  in every language (#190).
- `segment --pos` / `evaluate --pos` keep their flag names but now
  require a two-stage model. An old joint (standalone Averaged
  Perceptron) file fails with "joint POS models are no longer supported —
  retrain with `litsea train --pos`"; the rejection lives in
  `TwoStageLearner::load_model_from_reader`, so library callers get the
  same message (#190).
- The training flags `extract --two-stage` / `train --two-stage` are
  renamed to `extract --pos` / `train --pos` (#192, no alias — the old
  spelling is rejected at argument parsing). With a single POS
  architecture, the flags now express intent and match the runtime
  `segment --pos` / `evaluate --pos`; "two-stage" remains the
  architecture's name in the docs, the library API, and the
  `litsea-two-stage v1` model format. The advanced flags
  `--stage2-features` and `--dominance` are unchanged.
- The bundled POS models are renamed from
  `models/{japanese,chinese,korean}_two_stage.model` to
  `models/{japanese,chinese,korean}_pos.model` (#192, same files — a
  `git mv`). Note the `*_pos.model` names previously (≤0.12) referred to
  the removed joint models; both mix-ups fail safe (the current loader
  rejects old joint-format files with the migration error above, and a
  0.12 binary auto-detects the `litsea-two-stage` magic in the new
  files).
- `PosTrainer` is renamed to `PerceptronTrainer`, and CLI `train --pos`
  to `train --perceptron` (#190). It always was a label-agnostic Averaged
  Perceptron trainer and remains the training step of the bundled
  segmentation models' collapse recipe (extract → relabel `1`/`-1` →
  `B`/`O` → `train --perceptron` →
  `scripts/collapse_binary_perceptron.py`); `-m`/`--load-model-uri` is
  still supported. Migration: `PosTrainer::new(...)` →
  `PerceptronTrainer::new(...)` (same signature and behavior).
- `LitseaError::PosLearnerNotSet` is kept, but its message now points to
  `with_two_stage_learner()` only (#190).

### Documentation

- Docs, READMEs, and mdBook pages (English and Japanese) are consolidated
  on the two-stage architecture (#190): "Two-Stage vs. Joint Tagging"
  becomes a standalone "Two-Stage Tagging" page (same URL), the joint
  model catalog / training walkthroughs are removed, and the two-stage
  model tables now report absolute throughput instead of joint-relative
  ratios.

## 0.12.0

### Added

- `litsea segment --threads N` (#185): parallel batch segmentation in
  the CLI. Lines are read in chunks, segmented across `N` worker threads
  (each with its own reusable `SegmentBuffer`, #184), and written
  strictly in input order, so the output is byte-identical to the
  single-threaded default for both the plain and `--pos` pipelines
  (pinned by an order-sensitive CLI test). The default (`--threads 1`)
  uses exactly the previous sequential loop. `Segmenter` and
  `SegmentBuffer` now carry a compile-time `Send + Sync` assertion at
  the definition site so a future non-thread-safe field fails the build
  rather than a caller. Measured on the 8-logical-core development
  machine under background load: 2 threads ~1.5x, 4 threads ~2.2x,
  8 threads ~2.5x wall-clock on a 10.6M-char Japanese batch; Korean
  (pointwise model + buffer reuse compounding) reached ~22.9M chars/s
  end-to-end single-threaded and ~53M chars/s at 8 threads.

- `Segmenter::segment_into` and `SegmentBuffer` (#184): an
  allocation-free segmentation API returning tokens as byte ranges into
  the input, with every per-call allocation (context arrays, score
  buffer, tag scratch, output ranges) owned by a caller-reusable buffer.
  `segment()` is now a thin wrapper over the same single scoring
  implementation, so the whole differential/golden suite pins both entry
  points; the CLI's `segment` loop reuses one buffer and its output is
  byte-identical (pinned by the CLI golden test). Paired same-run
  benchmarks (`cargo bench -- segment_into`, two runs each) measured the
  buffer-reusing API at japanese +40-81%, korean +67-78%, chinese
  +32-39% over `segment()` on the bench corpora — allocator traffic had
  measured at roughly a quarter of the batch profile (#183's
  investigation). With the pointwise `korean.model` (#183) the two
  effects compound to ~23.7-23.9M chars/s on the Korean bench corpus on
  the development machine.

- A pointwise fast path for `segment()` (#183): `PackedModel` records at
  compile time whether any of the 16 tag-dependent templates
  (`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`, which read the previous boundary
  decisions) carries a non-zero weight, and when none does, the sequential
  scoring pass and its tag bookkeeping are skipped entirely. Output is
  unchanged in both directions -- the skipped loads would each add `0.0` --
  pinned by a tag-free differential test against the string-keyed
  reference; models with tag features are unaffected. The serial
  dependency between positions was measured at ~10-25% of `segment()`
  runtime (patch experiment, paired runs), so a pointwise model recovers
  that in full.
- `litsea extract --tag-free` and the backing
  `Extractor::extract_tag_free` / `Extractor::extract_tsv_tag_free`
  methods: extract boundary features with the 16 tag-dependent templates
  dropped, producing training data for pointwise models. Composable with
  `--format tsv`; rejected with `--pos` / `--two-stage`.

### Changed

- `models/korean.model` is retrained tag-free (#183): with the
  space-preserving corpus the tag features measured as contributing
  nothing (held-out Word F1 99.91% vs. 99.90%, Boundary F1 99.96% vs.
  99.95%), and the model shrinks from 3,994 features / ~110 KB to 3,132
  features / ~86 KB while becoming eligible for the pointwise fast path.
  Segmentation output on the golden-test sentences is unchanged. The
  bundled Japanese and Chinese models keep their tag features -- the
  measured trade-off (ja: -0.37pt Word F1 for ~+45-50% throughput, zh:
  -0.51pt for ~+12%) is documented in Pre-trained Models for users who
  prefer to retrain for speed.

## 0.11.0

### Added

- The `litsea-two-stage v1` model file format and its container type
  `TwoStageLearner` (#166, part of the two-stage segmentation + per-word
  POS tagging architecture, #147): a single headered text file bundling a
  stage-1 boundary classifier (embedded AdaBoost format), a candidate-tag
  lexicon with occurrence counts, a stage-2 word-level tagger (embedded
  Averaged Perceptron format), and an optional `dominance` classifier-skip
  threshold. A `ModelKind::detect` helper identifies the three model
  formats for loader dispatch. The format is purely additive: existing
  model files load unchanged and the existing loaders reject two-stage
  files with an explicit error.
- `AdaBoost::save_model_to_writer` and
  `AveragedPerceptron::save_model_to_writer` (the format-producing cores of
  the existing `save_model` methods, enabling section embedding), and an
  `AveragedPerceptron::classes()` accessor.
- The two-stage runtime behind the unchanged `segment_with_pos()` signature
  (#167): `Segmenter::with_two_stage_learner` installs a two-stage model's
  stage-1 boundary classifier as the segmenter's AdaBoost-path learner and
  tags each segmented word through the candidate-tag lexicon
  (single-candidate and dominance-dominant surfaces skip the classifier
  entirely) and a packed word-level stage-2 tagger (candidate-masked argmax
  for ambiguous surfaces, full argmax fallback for unknown surfaces). On
  the held-out UD GSD test the runtime reproduces the #147 prototype:
  Japanese word F1 96.48 (joint: 96.56) with tagged-word F1 92.71-93.41
  depending on the stage-2 feature set (joint: 92.51) at 1.5-2.5x the
  joint throughput. Word-level feature templates live in a single
  crate-private module shared with the training extractor below.
- The two-stage training pipeline and CLI support (#168):
  `Extractor::extract_two_stage` derives stage-1 boundary features, stage-2
  word-level features, and the candidate-tag lexicon from a single
  POS-tagged corpus pass, with a `TwoStageFeatureSet` (`Full` / `Balanced`
  / `Fast`, default `Fast`) selecting which stage-2 templates to write;
  `TwoStageTrainer` trains both stages, collapses the stage-1 boundary
  perceptron to scalar AdaBoost-format weights (a lossless transformation —
  see the `litsea::trainer` module docs), and assembles + saves a
  `litsea-two-stage v1` model, reporting `TwoStageMetrics` for both stages.
  `AnyPosModel::load` fetches a POS-capable model once and auto-detects
  whether it is a joint or two-stage model. The `litsea` CLI gains
  `extract --two-stage [--stage2-features full|balanced|fast]` and
  `train --two-stage [--dominance 0.99]`; `segment --pos` and
  `evaluate --pos` now auto-detect joint vs. two-stage models via
  `AnyPosModel`, with no new flags. Verified end-to-end on UD
  Japanese-GSD: `extract --two-stage` + `train --two-stage` (fast set)
  reproduces the #167 runtime numbers exactly (held-out word F1 96.48,
  tagged F1 92.71) in a 5.1 MB model file (vs. 11 MB for the joint model).
- Bundled two-stage models, cross-language validation, benches, and docs
  (#169): `models/{japanese,chinese,korean}_two_stage.model`, trained at
  50 epochs (chosen from an epoch sweep -- see below) with `fast`
  (Japanese) or `balanced` (Chinese, Korean) stage-2 features. As bundled,
  every language beats the currently published joint model on both Word
  F1 and Tagged F1: Japanese 96.78/92.95 (joint 96.56/92.51), Chinese
  90.82/82.29 (joint 90.52/81.18), Korean 83.24/78.86 (joint 80.51/71.03),
  at 1.8-2.8x the joint throughput on `cargo bench -- external_corpus`
  (three-run ranges: Japanese 2.65-3.05x, Chinese 2.13-2.44x, Korean
  1.75-1.90x). An epoch sweep (10-150 epochs) run during bundling found
  that stage-1 segmentation quality continues improving well past the
  joint models' original 10-epoch convention and plateaus around 50; at
  matched epoch counts, joint retains a small (~0.5-0.9pt), reproducible
  Chinese segmentation edge, documented rather than papered over. Korean
  two-stage uses the same unspaced `word/POS` protocol as `korean_pos.model`
  (not the space-preserving protocol `korean.model` uses), also documented
  explicitly. New docs: `docs/src/algorithm/two-stage-tagging.md` (+ JA)
  compares the two architectures and their tradeoffs; `pre-trained-models.md`
  and `training-guide/training-models.md` (+ JA mirrors) gain two-stage
  sections; `litsea/benches/bench.rs`'s `external_corpus` group gains
  `{japanese,chinese,korean}-two-stage` cases alongside the existing
  AdaBoost/joint ones.

### Changed

- `japanese.model`, `chinese.model`, and `korean.model` are retrained as a
  2-class (boundary/non-boundary) Averaged Perceptron and collapsed to
  scalar per-feature weights in the existing AdaBoost model format (#165)
  -- a lossless transform (see `scripts/collapse_binary_perceptron.py`'s
  docstring for the derivation), not an approximation; the file format and
  `Segmenter`/`AdaBoost` loading are unchanged. Held-out Word F1: Japanese
  91.48 -> 96.70 (+5.22), Chinese 77.56 -> 90.69 (+13.13), Korean 99.91 ->
  99.90 (space-preserving protocol, unchanged within measurement noise --
  Korean's space signal already made the task nearly deterministic for the
  prior AdaBoost model). An epoch sweep (10-200) and a magnitude-pruning
  sweep were run per language before settling on the shipped
  hyperparameters (Japanese: 50 epochs, pruned to the top 40,000 features;
  Chinese: 100 epochs, pruned to the top 70,000; Korean: 30 epochs,
  unpruned at 3,994 features) -- see `docs/src/pre-trained-models.md`'s
  new "Training Procedure" section for the reproducible recipe (two new
  scripts, `scripts/collapse_binary_perceptron.py` and
  `scripts/prune_adaboost_model.py`, no crate changes). Model files grow
  substantially (Japanese ~20 KB -> ~1.1 MB, Chinese ~18 KB -> ~2.0 MB,
  Korean ~9.4 KB -> ~110 KB), but a paired `cargo bench --
  external_corpus` comparison against the previous bundled files showed no
  measurable throughput regression (within run-to-run noise on this
  project's development machine) after pruning -- substantially better
  than the ~20% regression anticipated when this issue was filed. Two
  `litsea/tests/golden.rs` segmentation snapshots changed accordingly
  (`"こんにちは"` and `"我喜欢吃中国菜。"`) and were updated to the new,
  measurably better output.

## 0.10.0

### Added

- A `litsea evaluate` subcommand and a public `litsea::evaluation` module
  for held-out quality measurement (#161): word/boundary precision, recall,
  and F1 over exact character-offset spans (whitespace tokens excluded —
  the Korean space-preserving protocol), plus tagged-word metrics with
  `--pos`. The UD GSD test splits ship as gold data in `resources/eval/`
  (CC BY-SA 4.0, attributed in its README), so every documented held-out
  figure is reproducible with one command. First held-out POS measurements:
  word / tagged-word F1 96.56 / 92.51 (japanese_pos), 80.51 / 71.03
  (korean_pos), 90.52 / 81.18 (chinese_pos).
- An `external_corpus` Criterion benchmark group reproducing the seven
  litsea benches of the external tokenizer-speed-bench harness in-repo
  (#159): the same corpora (wagahaiwa_nekodearu / mujeong / rulin_waishi,
  vendored byte-identical into `resources/`), the same per-line workload,
  and `Throughput::Elements` so Criterion reports chars/sec directly.
  Throughput regressions can now be caught with `cargo bench` alone.

### Performance

- `segment()` scores the `WC*` (char + type) templates with one merged row
  probe per character instead of four keyed hash probes per decision
  position (#157). Weights and outputs are unchanged (pinned by the
  packed-vs-reference differential tests, including a new full-corpus
  sweep over every bundled Japanese model). On the external benchmark
  corpus this recovers most of the WC cost the retrained `japanese.model`
  pays for its 96 `WC` features: ~10.6M → ~11.8M chars/s (interleaved
  A/B, medians); models without `WC` features (e.g. `RWCP.model`) are
  unaffected. The POS path keeps the keyed gather: its per-class rows
  would make per-character merged rows memory-heavy, and its throughput
  is bounded by 17-class scoring (#147).

## 0.9.0

### Added

- Space-preserving TSV corpus format for word-segmentation training (#152):
  `Segmenter::add_corpus_tsv` / `add_corpus_tsv_with_writer`,
  `Extractor::extract_tsv`, the `litsea extract --format tsv` CLI flag, and
  a `-s` flag on `scripts/corpus_udtreebank.sh` that reconstructs the
  original spacing from `SpaceAfter` annotations. Tokens are tab-separated
  and a token may be a literal space, so the training text keeps the
  sentence's original spaces.

### Changed

- `korean.model` is retrained on the space-preserving TSV corpus (#152).
  The previous pipeline concatenated the training words without spaces, so
  the model never saw the inter-eojeol space — Korean's strongest boundary
  signal — during training. Held-out word F1 on real spaced text improves
  from 92.91 to 99.91 (boundary F1 97.30 → 99.96) and the model shrinks
  from ~20 KB to ~9.4 KB. The previously documented word F1 of 65.37
  measured a space-stripped protocol that does not reflect real input;
  metrics are now reported on the original spaced text (space tokens
  excluded from scoring). Golden test expectations were updated
  (이것은 / 고양이를 are now single words).

- The bundled AdaBoost segmentation models were retrained with more boosting
  iterations (#151). The previous models were trained with the CLI defaults
  (`-t 0.01 -i 100`); AdaBoost selects one feature per boosting iteration, so
  they contained only 40-50 features and performed far below their potential
  on held-out text. All three models are retrained on their existing UD GSD
  training corpora with `-t 0.0001 -i 20000`. Held-out test-split word F1:
  `japanese.model` 75.44 → 91.48, `korean.model` 40.96 → 65.37, and
  `chinese.model` 64.39 → 77.56. The model files grow from ~1.1-1.4 KB to
  ~18-20 KB each; the file format is unchanged. Golden test expectations were
  updated for the retrained models.

### Documentation

- The documentation (English and Japanese) now reports held-out word and
  boundary F1 for the bundled models together with the training options used,
  and clarifies that the `train` command prints in-sample metrics (#151).
- The mdbook documentation and source doc comments are re-synchronized with
  the current implementation (#153). The architecture "Workspace Structure"
  page is removed: it duplicated `Cargo.toml` and the repository layout and
  went stale on every release.

## 0.8.0

### Performance

`segment_with_pos()` on the packed two-pass pipeline (#144):
`segment_with_pos()` still ran the pre-#137 string-keyed pipeline — 42
feature strings built and double-copied per character, 42 string-keyed hash
probes, and a per-character class-name parse. The Averaged Perceptron is now
compiled once at model load into a `PackedPosModel`, the multiclass
counterpart of the `segment()` scoring tables: char-bearing templates become
one packed-u64-key hash map with sparse per-class weight rows (perceptron
updates touch only the gold/predicted pair, so features average 3.3 non-zero
classes), tag/type-only templates become direct-indexed dense tables with a
presence bitset so the sequential pass skips rows of absent features
entirely, and class labels are parsed once at build time. Each sentence is
scored in two passes: a static pass scatter-adds every tag-free feature into
an n × n_classes score matrix, and a sequential pass adds the 16
tag-dependent dense rows and takes the argmax. Long Japanese text:
198.1 ms → 54.6 ms (3.6x raw, ~3.2x normalized by the untouched AdaBoost
benchmark). The string-keyed path is kept test-only, and differential tests
over all three bundled POS models, bocchan lines, and stress sentences
measure zero output divergence.

An f32 variant of the scoring tables was evaluated and rejected (#145): it
also measured zero output divergence, but an A/B benchmark in matched
machine states showed no speedup beyond noise, so the f64 tables stay.

### Documentation

- The prediction-pipeline page describes the packed two-pass POS scorer, and
  the `packed_model` / `packed_pos_model` private modules were added to the
  module-design pages and the `lib.rs` listing (English and Japanese) (#144).

## 0.7.0

This release completes the `segment()` scoring rework begun with the packed
u64 feature keys of #137. There are no API changes, and the on-disk model
files are unchanged.

### Performance

Packed u64 feature keys (#137; merged as the final commit of v0.6.0 and not
covered by the 0.6.0 entry below, so described here with the rest of the
campaign): the AdaBoost model's string feature keys are compiled into packed
u64 keys (template id in the top byte, tag/type ids in 8 bits, char codes in
24 bits with sentinels just above the Unicode scalar range) once at model
load, and `segment()`'s hot loop scores by integer map probes instead of
formatting 42 `String`s per character and hashing them. The feature strings
are derived from a declarative 42-entry template table (`packed_model.rs`),
and `Language::char_type` became a table lookup over numeric char-type ids.
The compiled table is invalidated by the two learner-mutation gateways
(`learner_mut`, `add_corpus`) and lazily rebuilt. A miss adds 0.0, so the
f64 accumulation sequence matches the string-keyed reference bit for bit;
differential tests pin equality across all bundled models. Throughput on
the local tinysegmenter comparison harness rose from 698K to ~3.6M chars/s
(~5x). The on-disk model format is unchanged.

Direct-indexed dense tables for tag/type-only templates (#140): 29 of the 42
feature templates contain only tag/type slots, whose mixed-radix key spaces
are tiny (about 9.3K entries / 74 KB total for Japanese). Their weights are
compiled into per-template dense f64 arrays at model load and scored with a
single array load instead of a hashed map probe; the 13 char-bearing
templates (UW/BW/WC) keep the packed-u64 map. Unset dense entries hold 0.0
and the template iteration order is unchanged, so the segmentation output
stays bit-for-bit identical.

Two-pass scatter-add scoring (#141): only 16 of the 38-42 feature templates
depend on earlier boundary decisions. The model is compiled into
merged-vector tables (char → [UW1..6], char pair → [BW1..3],
(char, type) → WC, plus scatter-vector views of the UC/BC/TC dense tables),
and each sentence is scored in two passes: a static pass scatter-adds every
tag-free feature into a per-position buffer in one sweep, and a sequential
pass adds the 16 tag-dependent dense loads and decides boundaries.
Per-position hash probes drop from 13 to about 2 plus WC. The f64
accumulation order now differs from the string-keyed reference, so
bit-for-bit output identity is no longer structural; the exact-equality
differential suite (all bundled models, sentinel stress strings, 100 lines
of bocchan.txt) passes unchanged and remains the detection net. In-process
A/B against the previous stage: japanese.model 3.00x, RWCP.model 4.11x
(11-12M chars/s under load); instruction count drops 3.1x and cycles 3.25x.

### Documentation

- The prediction-pipeline, adaboost, feature-extraction, model-file-format,
  and adding-a-new-language pages (English and Japanese) were rewritten for
  the compiled scoring tables and the two-pass scorer (#137, #140, #141).

## 0.6.0

Note: crates.io already had 0.5.0 published, so the accumulated changes
below (originally drafted under a "0.5.0 (unreleased)" heading) shipped
as 0.6.0. This release contains the breaking API changes from
Phase 3 of the refactoring plan (`REFACTORING_PLAN.md`) plus the #97
quality campaign. Model files remain fully compatible: all pre-trained
models in `models/` load unchanged.

### Added

- `Language::char_type(char) -> &'static str`: allocation-free, match-based
  character classification (replaces the regex-based `CharTypePatterns`).
- `litsea::error::LitseaError` and `litsea::error::Result<T>`: a proper
  error enum (`Io`, `InvalidData`, `InvalidInput`, `Unsupported`, and
  `Download` with the `remote_model` feature) replacing the previous mix of
  `std::io::Error` and `Box<dyn Error>`.
- Synchronous model loading: `AdaBoost::load_model_from_path` /
  `load_model_from_reader` and `AveragedPerceptron::load_model_from_path` /
  `load_model_from_reader`. The async `load_model(uri)` remains for URI-based
  loading (`file://`, plain paths, and `http(s)://` with the `remote_model`
  feature). Local workflows no longer need an async runtime.
- Top-level re-exports: `litsea::{AdaBoost, AveragedPerceptron, Extractor,
  Language, LitseaError, PosTrainer, Result, Segmenter, SegmentLabel,
  Trainer, Upos, BinaryMetrics, MulticlassMetrics}`.
- `Segmenter` accessors: `language()`, `learner()`, `learner_mut()`,
  `pos_learner()`, `pos_learner_mut()`.
- `Debug` implementations for `Segmenter`, `Extractor`, `Trainer`, and
  `PosTrainer`; `Extractor::extract` / `extract_with_pos` take `&self`
  (they never mutate); CLI help texts are in English and subcommands
  inherit the version via `propagate_version` (#129).

### Fixed

- Incremental training (`litsea train -m <model>`): loading a model after
  training data had been initialized rebuilt the feature index from the
  model file, leaving the already-built instance data pointing at stale
  indices. `AdaBoost::load_model_from_reader` now merges weights by feature
  name into the existing index, and `AveragedPerceptron::load_model_from_reader`
  merges model classes with classes already registered from training data.
- `AdaBoost` assumed the bias bucket (the empty-string feature `""`) always
  occupied feature index 0, but the `add_instance` path (used by
  `Segmenter::add_corpus`) let an arbitrary real feature claim that slot:
  training could then silently corrupt or never select that feature
  (nondeterministically, depending on `HashSet` iteration order), and
  `save_model` dropped it from the saved file. The bias feature is now
  registered at index 0 on every construction path, `save_model` identifies
  the bias bucket by name instead of by index, and `train()` no longer
  panics on a learner with no instances (#98).
- Feature and model files are now parsed strictly as tab-separated.
  `AdaBoost::initialize_features` / `initialize_instances` and
  `AdaBoost::load_model_from_reader` previously split lines on any Unicode
  whitespace, silently mangling features that embed characters such as the
  ideographic space (U+3000) — common inside Japanese corpus tokens — so
  their trained weights were unreachable at inference time.
  `PosTrainer::new` similarly trimmed Unicode whitespace off line edges,
  destroying a trailing U+3000 in the last feature. Blank lines are now
  skipped consistently by both feature-file passes. Note: legacy
  hand-written space-separated features files are no longer accepted; the
  `extract` command has always produced tab-separated output (#99).
- `litsea segment` now treats a downstream consumer closing stdout early
  (e.g. `litsea segment model | head -1`) as normal termination instead of
  reporting `Error: Broken pipe` and exiting 1, and explicitly flushes its
  output buffer so real I/O errors are surfaced instead of being lost in
  the writer's drop (#102).
- Model loading now fails loudly on corrupt data instead of silently
  producing a broken model: both loaders reject non-finite weights
  (`NaN`/`inf`, which poisoned every score comparison), and the AdaBoost
  loader validates the file format — empty files, files without a bias
  line (the typical symptom of a truncated download), duplicate bias
  lines, and duplicate feature lines are rejected. Weight lines after the
  bias line remain accepted for legacy models (e.g. `RWCP.model`).
  `AveragedPerceptron::load_model_from_reader` also resets the averaging
  accumulators so an incremental train after a load no longer mixes stale
  state into the averaged weights. Remote downloads gained a 10 s connect /
  60 s request timeout, a 256 MiB size cap, and Content-Length
  verification (#101).
- The POS training pipeline never emitted the first character position of a
  sentence, while `segment_with_pos` predicts at that position to derive
  the first word's POS (since the Phase 2 fix). Sentence-initial sentinel
  features therefore had zero weight and first-word POS relied on right
  context only. The POS pipeline now emits the first position (the
  AdaBoost boundary pipeline is unchanged), and the shipped POS models
  were retrained: first-word POS accuracy on the UD-GSD dev sets improved
  from 85.6% to 91.8% (Japanese), 85.2% to 90.9% (Chinese), and 73.2% to
  85.2% (Korean), with first-word boundary accuracy unchanged (#100).
- `japanese_char_type` classified kanji as `'\u{4E00}'..='\u{9FA0}'`, 95 code
  points short of the full CJK Unified Ideographs block
  (`'\u{4E00}'..='\u{9FFF}'`) already used by `chinese_char_type` and
  `korean_char_type`. Characters in U+9FA1..U+9FFF were classified as `"O"`
  (Other) for Japanese only. The range is now unified across all three
  languages. The UD Japanese-GSD corpus that trained `japanese.model` and
  `japanese_pos.model` contains no characters in the affected range, so this
  introduces no train/inference asymmetry; the shipped models are unchanged
  (#130).

### Changed (breaking)

- `AdaBoost::threshold` / `num_iterations` are private; read them via the
  new `threshold()` / `num_iterations()` accessors (set them via `new`) (#129).
- All `train` methods take `running: &AtomicBool` instead of
  `Arc<AtomicBool>`. Migration: pass `&running` (keep the `Arc` only if you
  share the flag with e.g. a signal handler) (#129).
- `Segmenter::char_type` takes `char` and returns `&'static str`, aligned
  with `Language::char_type`; the empty-string case no longer exists (#129).
- The `remote_model` feature is no longer a default feature: the library
  default is local model loading only. Enable it explicitly for
  `http(s)://` model URIs (`features = ["remote_model"]`); the CLI enables
  it and is unchanged (#129).
- `FromStr` for `Language`, `Upos`, and `SegmentLabel` now uses dedicated
  thiserror-derived error types (`ParseLanguageError`, `ParseUposError`,
  `ParseSegmentLabelError`, re-exported at the crate root) instead of
  `type Err = String`. Display messages are unchanged (including the
  clap-rendered CLI message), so only code that relied on the error being a
  `String` needs updating (#128).
- `Language` and `LitseaError` are now `#[non_exhaustive]`: external
  exhaustive matches need a wildcard arm. `Upos` (fixed 17-tag UD standard)
  and `SegmentLabel` (structurally complete) deliberately stay exhaustive
  (#128).
- `Segmenter::new(language, Option<AdaBoost>)` is now
  `Segmenter::new(language)` (default learner) plus
  `Segmenter::with_learner(language, learner)`; the 0.01/100 default lives
  in `impl Default for AdaBoost`. Migration:
  `Segmenter::new(lang, None)` → `Segmenter::new(lang)`;
  `Segmenter::new(lang, Some(l))` → `Segmenter::with_learner(lang, l)` (#127).
- `Segmenter::segment_with_pos` returns
  `litsea::Result<Vec<(String, Upos)>>` instead of panicking when no POS
  learner is set (`LitseaError::PosLearnerNotSet`). Migration: append `?`
  or `unwrap()` at call sites that previously relied on the panic (#127).
- All fallible APIs now return `litsea::Result<T>` instead of
  `std::io::Result<T>` / `Result<T, Box<dyn Error>>`.
- `AdaBoost::predict` takes `&HashSet<String>` instead of consuming the set.
- Renames: `AdaBoost::get_bias` → `bias`, `AdaBoost::get_metrics` → `metrics`,
  `AveragedPerceptron::get_metrics` → `metrics`,
  `Segmenter::get_type` → `char_type`.
- `adaboost::Metrics` → `litsea::metrics::BinaryMetrics`,
  `perceptron::Metrics` → `litsea::metrics::MulticlassMetrics`.
- `Segmenter` fields (`language`, `learner`, `pos_learner`) are private;
  use the new accessors.
- `Segmenter::get_attributes` is no longer public.
- The `litsea::util` module was removed (`ModelScheme` is now internal).
- `parse_model_content` was renamed to the public `load_model_from_reader`.
- `CharTypePatterns` and `Language::char_type_patterns()` were removed in
  favor of `Language::char_type(char)`; the `regex` dependency is gone.
  `Segmenter::char_type` is unchanged.

### Performance

Release profile tuning (#105): the workspace now sets `lto = "thin"` and
`codegen-units = 1` for release builds, enabling cross-codegen-unit
inlining of the per-character feature-scoring call chain. Long-text
segmentation improved a further 10-13% and short-sentence segmentation up
to 14% on the bundled criterion suite; a leaf release rebuild grows from
~2.5 s to ~49 s as the compile-time cost. One nanobenchmark off the
segmentation hot path (`AdaBoost::predict` on a `HashSet`, ~190 ns →
~230 ns) regressed from changed inlining decisions and is accepted as a
trade-off. `panic = "abort"` was considered and rejected: it cannot be
scoped to the CLI binary alone and would complicate release-profile tests
and benches that rely on unwinding.

Training and model I/O (#104): the perceptron's three parallel training
maps (`weights`/`accumulated`/`timestamps`) are merged into one slot map,
so a weight update costs a single hashed lookup with no allocation on the
hit path, and the averaging pass no longer clones every feature key —
`litsea train --pos` on the UD-Japanese-GSD features (277k instances,
10 epochs) went from 8.7 s to 6.2 s (−29%). Both `save_model`
implementations now write through a `BufWriter` (previously one syscall
per line — ~540k for chinese_pos.model), and the perceptron writes weight
lines in sorted feature order, making saved models byte-reproducible and
diffable (loading is order-independent; existing models stay compatible).
Model loading parses lines without per-line vector allocations. The slot
layout keeps averaging state lazily materialized so inference-only loads
do not pay for it (loaded-model RSS +18 MB for the 19 MB Chinese POS
model from the slot struct itself; load time unchanged). AdaBoost's
training loop also reuses its error buffer across boosting iterations.

Inference hot path, second pass (#103): internal feature maps switched from
the default SipHash to `rustc_hash::FxHashMap` (keys are internally
generated, so HashDoS resistance is unnecessary); the AdaBoost bias is
cached instead of recomputed as an O(model-size) sum per sentence;
`sentence_context` borrows characters from the input instead of allocating
a `String` per character; and the perceptron's per-prediction scores vector
is reused across positions. Short-sentence segmentation improved a further
21-39% and long-text segmentation ~16% across all three languages on the
bundled criterion suite, with golden-test outputs unchanged. Adds the
`rustc-hash` dependency (MIT OR Apache-2.0, no transitive dependencies).

Measured on the bundled models (criterion, medians, vs v0.4.0):

- `segment()`: 65–70% faster (long Japanese text: 611 ms → 215 ms).
  The bias term is computed once per sentence instead of once per character,
  and attribute scoring sums weights directly without building a `HashSet`.
- `segment_with_pos()`: 88–91% faster (long Japanese text: 4.48 s → 0.40 s).
  The perceptron weight layout is transposed to feature → per-class vector,
  reducing hash lookups per position from features × classes to features,
  and attribute buffers are reused across positions.
- Character classification: 61 ns → 9 ns per call (regex scan → `match` on
  `char` ranges).
- `AveragedPerceptron::train`: no longer clones all instances per call and
  no longer rebuilds a `HashSet` per instance per epoch.

### Documentation

- All source doc comments are now in English (Japanese documentation lives
  in the `docs/ja` mdbook).
- The mdbook documentation (English and Japanese) and README are updated to
  the v0.5.0 API; README model paths now point at `models/`.
- Re-synced the Japanese documentation mirror (`docs/ja/src/`, 34 of 41
  pages) with `docs/src/`, which had drifted since 2026-06-13 through the
  entire #97 quality campaign (#98-#130): stale API signatures (the old
  `Segmenter::new(language, Option<AdaBoost>)` constructor, `char_type(&str)`,
  `Arc<AtomicBool>`), stale benchmark/accuracy numbers, and missing sections
  (POS-mode API, `PosTrainer`, `extract_with_pos`, model validation, feature
  hygiene) are now current (#124).

### Migration notes

- Replace `learner.load_model(path).await?` with
  `learner.load_model_from_path(Path::new(path))?` for local files; keep
  `load_model` for URLs.
- Replace `segmenter.learner` / `segmenter.pos_learner` field access with
  `learner()` / `learner_mut()` / `pos_learner()` / `pos_learner_mut()`.
- Error matching: handle `LitseaError` variants instead of
  `std::io::ErrorKind`.
