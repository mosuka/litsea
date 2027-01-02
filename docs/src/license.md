# License

Litsea is distributed under a dual license.

## MIT License

The main Litsea codebase is licensed under the MIT License:

```text
MIT License

Copyright (c) 2025 Minoru OSUKA
Copyright (c) 2022 ICHINOSE Shogo
```

## BSD 3-Clause License

Code originally developed by Taku Kudo (TinySegmenter) is licensed under the BSD 3-Clause License:

```text
Copyright (c) 2008, Taku Kudo
All rights reserved.
```

## Evaluation Data (CC BY-SA 4.0)

The held-out gold files in `resources/eval/` are derived from the test splits of the UD Japanese-GSD, Chinese-GSD, Chinese-GSDSimp, Korean-GSD, English-EWT, Thai-TUD, Classical_Chinese-Kyoto, Vietnamese-VTB, French-GSD, Spanish-GSD, Portuguese-Alienista, Russian-GSD, German-PUD, Indonesian-PUD, Hebrew-IAHLTwiki, Turkish-PUD, Romanian-RRT, Dutch-LassySmall, Czech-PUD, Italian-PUD, Hindi-PUD, Arabic-PUD, Afrikaans-AfriBooms, Marathi-UFAL and Polish-PUD treebanks, and from the whole of the UD Cantonese-HK treebank, which has only a test split (the bundled Cantonese models are trained on it, so its gold file is not held out). Except for the Classical Tibetan, the German, the Indonesian, the Turkish, the Italian, the Hindi and the Arabic file (see below), they are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), the license of the source treebanks, not under the licenses above. For Classical_Chinese-Kyoto, the treebank's `LICENSE.txt` is CC BY-SA 4.0 while the metadata in its README says "License: PD"; its gold files follow `LICENSE.txt`. See [`resources/eval/README.md`](https://github.com/mosuka/litsea/blob/main/resources/eval/README.md).

## French Training Data (CC BY-SA 4.0)

The bundled French models (`french.model`, `french_pos.model`) are trained on the train splits of the UD French-GSD, French-ParisStories and French-Rhapsodie treebanks, each licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The README of French-GSD, like those of Japanese-GSD and Korean-GSD, says that Google licenses the annotations and claims no ownership of or copyright over the underlying sentences, which it collected under exceptions to copyright or implied license rights. See [French](language-support/french.md).

## Spanish Training Data (CC BY 4.0 and CC BY-SA 4.0)

The bundled Spanish models (`spanish.model`, `spanish_pos.model`) are trained on the train splits of the UD Spanish-AnCora and Spanish-GSD treebanks.

UD Spanish-GSD is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), and its README makes the same statement on the underlying sentences as that of French-GSD.

UD Spanish-AnCora, converted from the AnCora corpus of the University of Barcelona, is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) since UD v2.9. According to the paper on the corpus (M. Taulé, M. A. Martí and M. Recasens, "AnCora: Multilevel Annotated Corpora for Catalan and Spanish", LREC 2008), its text comes from the news agency EFE (225,000 words), the newspaper El Periódico (200,000 words) and the Lexesp corpus (75,000 words). Three points are unclear as of December 2026: the DOI that the UD README cites for the license (10.5281/zenodo.4762030) is that of the Catalan corpus, AnCora Catalan 2.0.0; the [page of the Spanish corpus](https://huggingface.co/datasets/CLiC-UB/AnCora-ES) of the same university gives `cc-by-4.0` as its license, while its text says "This data is delivered under GNU Public License and you may use it freely"; and no statement on the rights to the news texts themselves was found. So no gold file made from AnCora is in `resources/eval/`: the scripts rebuild it from the treebank (see [Spanish](language-support/spanish.md#pre-trained-models)).

## Portuguese Training Data (CC BY-SA 4.0 and CC BY 4.0)

The bundled Portuguese models (`portuguese.model`, `portuguese_pos.model`) are trained on the train splits of six UD treebanks. UD Portuguese-Bosque, -PetroGold, -PortJur and -Alienista are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), and -Porttinari and -DANTEStocks under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **Bosque**: its sentences come from two newspapers. Those of PÚBLICO are from the corpus CETEMPúblico, whose [terms](https://www.linguateca.pt/CETEMPublico/cetempublico/Readme.html) say that "direct commercial exploitation [...] is forbidden", and no statement was found that reconciles this with the license in UD, so they are not in the training data. Those of Folha de S. Paulo are from the corpus CETENFolha, for which no such terms were found; the models are trained on them.
- **Porttinari**: texts of Folha de S. Paulo too, by way of a Kaggle data set that a third party labeled CC0. No statement of the newspaper was found.
- **PetroGold**: theses on oil and gas. No statement on the rights to the texts was found.
- **PortJur**: laws and court decisions, which article 8, IV of the Brazilian copyright law (Lei 9.610/1998) excludes from its protection.
- **DANTEStocks**: posts from Twitter. The rights to them were not looked into.
- **Alienista**: *O Alienista* by Machado de Assis, who died in 1908.

Only the test split of Alienista is in `resources/eval/`. Those of the others are not, for the unclear rights above and, for PortJur, because its court decisions name private persons; the scripts rebuild them from the treebanks (see [Portuguese](language-support/portuguese.md#pre-trained-models)).

## Russian Training Data (CC BY-SA 4.0)

The bundled Russian models (`russian.model`, `russian_pos.model`) are trained on the train splits of the UD Russian-GSD and Russian-Taiga treebanks, without the poems of Taiga. Both treebanks are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **GSD**: its text is from Wikipedia. Its README says that the license does not cover "the underlying content, of which Google claims no ownership or copyright".
- **Taiga, books**: encyclopedias, books on language and literature and children's books, most of them by authors of the 20th and 21st centuries. The README does not mention a permission of the authors or the publishers, and no statement that forbids a use was found. The models are trained on them.
- **Taiga, short texts**: reviews, questions and answers, posts from social media, news and stories. No statement on the rights to them was found either.
- **Poems**: those of Taiga, most of them, and all of UD Russian-Poetry come from the Russian National Corpus, whose [FAQ](https://ruscorpora.ru/en/page/faq/) says that its data "are available exclusively for non-commercial use for research and educational purposes". No statement was found that reconciles this with the license in UD, so they are not in the training data.

Only the test split of GSD is in `resources/eval/`; the scripts rebuild that of Taiga from the treebank (see [Russian](language-support/russian.md#pre-trained-models)).

## German Training Data (CC BY-SA 4.0)

The bundled German models (`german.model`, `german_pos.model`) are trained on two of the three parts of the train split of the UD German-GSD treebank, which is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Its README tells the parts apart by the numbers of the sentences. What was found, as of December 2026, on the rights to the texts themselves:

- **Reviews and web text**: the README says that the license covers the annotations, and that Google claims no ownership or copyright of "the underlying content". The models are trained on them.
- **News**: 695 sentences from the TIGER Corpus, that is, from the newspaper Frankfurter Rundschau. Its [license agreement](https://www.ims.uni-stuttgart.de/documents/ressourcen/korpora/tiger-corpus/license/htmlicense.html) allows its users "to use the corpus only for non-commercial, non-profit research purposes". The README of UD German-GSD says that permission was given "to use the underlying sentences in this data as part of this release", and says nothing on what is made from them, so they are not in the training data.

The German file in `resources/eval/` has the 500 sentences of UD German-PUD that are from Wikipedia. UD German-PUD is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), and so is this file. The test split of GSD, most of which is from the TIGER Corpus too, and the news of PUD are not in this repository; the scripts rebuild them from the treebanks (see [German](language-support/german.md#pre-trained-models)).

## Persian Training Data (CC BY-SA 4.0)

The bundled Persian models (`persian.model`, `persian_pos.model`) are trained on the train split of the UD Persian-PerDT treebank, which its authors published under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Its sentences are, according to its README, "sampled from contemporary Persian text in different genres including: news, academic papers, magazine articles and fictions". What was found, as of December 2026, on the rights:

- **The treebank before UD**: UD Persian-PerDT was made from the Persian Dependency Treebank (PerDT) of the Dadegan Research Group. The terms of its version 1.1.1 of 2015, copyright of the Supreme Council of Information and Communication Technology (SCICT) of Iran, are in the [repository of the UD treebank](https://github.com/UniversalDependencies/UD_Persian-PerDT) too, among the files that are not released: "PerDT may only be used for scientific and non-commercial purposes", and it "may not be redistributed in whole or in part, without specific permission from SCICT".
- **The permission**: the README of the UD treebank thanks Morteza Rezaei-Sharifabadi "for helping with the copyright of this data", and the [paper on it](https://arxiv.org/abs/2009.10205) thanks him "for his efforts in getting copyright permissions and making our treebank publicly available". What the permission says was not found.
- **The texts themselves**: no statement of their authors or publishers was found.

The models are trained on the UD treebank under the license it was published with. Its sentences, some of which name persons in the news, are not in this repository: the scripts rebuild the gold file from the treebank (see [Persian](language-support/persian.md#pre-trained-models)).

## Indonesian Training Data (CC BY-SA 4.0 and CC BY-SA 3.0)

The bundled Indonesian models (`indonesian.model`, `indonesian_pos.model`) are trained on the train splits of the UD Indonesian-GSD and Indonesian-CSUI treebanks, which are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), and on the news of UD Indonesian-PUD, which is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **GSD**: its README says that Google licenses the annotations and claims no ownership of or copyright over the underlying content.
- **CSUI**: news, most of it on the economy. The treebank comes from an [earlier one](https://github.com/famrashel/idn-treebank) of the University of Indonesia, licensed under [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/), which does not allow commercial use, by way of [Kethu](https://github.com/ialfina/kethu), whose terms do not allow others to share copies of it without permission. The authors of both are among the contributors of the release in UD, whose license is CC BY-SA 4.0. No statement was found that explains the difference. The models are trained on the release in UD.
- **PUD**: sentences of the news and of Wikipedia, translated for the treebank. Its README says that Google claims no ownership of or copyright over the sentences and their translations, some of which may be copyrighted in some jurisdictions, and makes them available under CC BY-SA 3.0.

The Indonesian file in `resources/eval/` has the 500 sentences of UD Indonesian-PUD that are from Wikipedia, and is licensed under CC BY-SA 3.0. The test splits of GSD and CSUI are not in this repository; the scripts rebuild them from the treebanks (see [Indonesian](language-support/indonesian.md#pre-trained-models)).

## Hebrew Training Data (CC BY-SA 4.0)

The bundled Hebrew models (`hebrew.model`, `hebrew_pos.model`) are trained on the train splits of the UD Hebrew-IAHLTwiki and Hebrew-IAHLTknesset treebanks, which are both licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **IAHLTwiki**: sentences of the Hebrew Wikipedia, whose text is under CC BY-SA too.
- **IAHLTknesset**: records of the Knesset, the Israeli parliament: 1,259 training sentences from its sessions and 1,103 from its committees. [Section 6 of the Copyright Act of 2007](https://www.wipo.int/wipolex/en/text/202010) takes "Knesset Protocols" out of copyright, in the English translation. The [Hebrew text](https://fs.knesset.gov.il/17/law/17_lsr_300007.pdf) has the name of the record of the sessions (דברי הכנסת) there, so it is not certain that the records of the committees are meant too. The authors of the [Knesset Corpus](https://arxiv.org/abs/2405.18115), which has both kinds, call the records "copyright-free". The present terms of use of the website of the Knesset were not consulted.

The models are trained on both treebanks under the license they were published with. The Hebrew file in `resources/eval/` has sentences of IAHLTwiki only, without the 81 of an article on a criminal case that names many private persons. The scripts rebuild the test splits from the treebanks (see [Hebrew](language-support/hebrew.md#pre-trained-models)).

## Turkish Training Data (CC BY-SA 4.0 and CC BY-SA 3.0)

The bundled Turkish models (`turkish.model`, `turkish_pos.model`) are trained on the train splits of the UD Turkish-BOUN and Turkish-Tourism treebanks and on UD Turkish-FrameNet, which are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), and on the news of UD Turkish-PUD, which is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **BOUN**: newspapers, magazines, biographies, essays and instructions from the [Turkish National Corpus](https://www.tnc.org.tr/). The README of the treebank thanks the team of that corpus "for their tremendous help in providing us with sentences". The website of the corpus refuses automated requests, so its terms were not read, and what the team allowed was not found. The models are trained on the treebank under the license it was published with.
- **FrameNet**: the README says that they are "made-up full sentences created by native speakers of Turkish".
- **Tourism**: the README says that they are from "hotel/restaurant reviews of a booking company", and has nothing on the rights to them.
- **PUD**: sentences of the news and of Wikipedia, translated for the treebank. Its README says that Google claims no ownership of or copyright over the sentences and their translations, some of which may be copyrighted in some jurisdictions, and makes them available under CC BY-SA 3.0.

Four treebanks are not in the training data, though UD has them under CC BY-SA 4.0 too, since no statement was found that the text they were made from may be used in this way:

- **Penn**: sentences of the Penn Treebank, from the Wall Street Journal, translated into Turkish.
- **Kenet**: the examples of the dictionary of the Turkish Language Association, among them sentences from novels. It was used to choose the settings, as described in [Turkish](language-support/turkish.md#how-the-settings-were-chosen).
- **GB**: the examples of a grammar book of 2005.
- **Atis**: translations of the English ATIS corpus.

The Turkish file in `resources/eval/` has the 500 sentences of UD Turkish-PUD that are from Wikipedia, and is licensed under CC BY-SA 3.0. The test split of BOUN is not in this repository; the scripts rebuild it from the treebank (see [Turkish](language-support/turkish.md#pre-trained-models)).

## Romanian Training Data (CC BY-SA 4.0)

The bundled Romanian models (`romanian.model`, `romanian_pos.model`) are trained on the train splits of the UD Romanian-RRT and Romanian-SiMoNERo treebanks, which are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). RRT has text from many sources. Three of them are not in the training data:

- **`1984Orwell`**: the Romanian translation of George Orwell's *1984*. The [license of MULTEXT-East](https://nl.ijs.si/ME/mte-licence.txt), which has this text with annotations, is for research only and "excludes the development or commercial exploitation of any product or prototype product".
- **`Agenda`**: a newspaper. The [paper on the ROMBAC corpus](https://www.lrec-conf.org/proceedings/lrec2012/pdf/218_Paper.pdf), which has text of it, thanks for "making the data available for research purposes".
- **`FirstUDRelease-ICIA`**: sentences without a source, among them news like that of Agenda.

What was found, as of December 2026, on the rights to the texts that are used:

- **`Acquis`, `JRC`**: EU law. The names are those of the [JRC-Acquis](https://joint-research-centre.ec.europa.eu/language-technology-resources/jrc-acquis_en) corpus. Its page says that the corpus "can be given to research partners for non-commercial use", and, in the section on the conditions of use, that the Commission gives its rights "for all kinds of use which comply with the conditions laid down in the Commission Decision of 12 December 2011 on the re-use of Commission documents", and that legislative documents of the Official Journal are considered "to be in the public domain". Article 4 of that [decision](https://www.legislation.gov.uk/eudn/2011/833) has documents available for reuse "for commercial or non-commercial purposes".
- **`EMEA`**: documents of the European Medicines Agency, whose [legal notice](https://www.ema.europa.eu/en/about-us/about-website/legal-notice) allows reproduction "for non-commercial and commercial purposes" if the agency is named as the source.
- **`Wikipedia`**: under CC BY-SA.
- **`FrameNet`**: translated examples of FrameNet, whose release 1.7 is under CC BY 3.0.
- **The rest of RRT**: fiction, dictionaries, medicine, science, and `FirstUDRelease-UAIC`, a mix without sources that has two sentences of *1984*. No terms of these texts were found. The models are trained on them under the license of the treebank.
- **SiMoNERo**: medical papers, books and blogs. The [paper on it](https://aclanthology.org/W19-5008/) of 2019 says that the texts are "IPR cleared" and that the corpus is for "non-commercial use". The same authors have released it in UD, under CC BY-SA 4.0.

The Romanian file in `resources/eval/` has only the sentences of the test split of RRT from `Acquis`, `JRC`, `EMEA` and `Wikipedia`. The commands in [Romanian](language-support/romanian.md#pre-trained-models) rebuild the whole split from the treebank.

## Dutch Training Data (CC BY-SA 4.0)

The bundled Dutch models (`dutch.model`, `dutch_pos.model`) are trained on the train splits of the UD Dutch-LassySmall and Dutch-Alpino treebanks, which are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). What was found, as of December 2026, on the rights to their texts:

- **LassySmall**: text of the Dutch Wikipedia. The README of the treebank says that "only the material from the Wikipedia (wiki) section" of the Lassy Small corpus is in it, since not all of the corpus "can be made freely available", and the metadata of the sentences say `Wikipedia`, but for 4 of the 13,817 training sentences, which have none. The [paper on the conversion to UD](https://aclanthology.org/W17-0403/) names "reasons of intellectual property rights". The `LICENSE.txt` of the treebank names CC BY-SA 4.0, as its README does, but its two links lead to the non-commercial license CC BY-NC-SA 4.0.
- **Alpino**: more than half of its training sentences are from the Eindhoven corpus, text of newspapers of 1969 and 1970. The others are questions, sentences of test suites and examples of a grammar. The treebank was under the GPL first. The README of the UD releases 1.4 to 2.1 quotes the permission of its author, Gertjan van Noord, of September 8, 2016, to use the Creative Commons license. No statement on the rights to the text of the newspapers was found. The models are trained on it under the license of the treebank.
- **60 sentences of Alpino** are not in the training data. Their `sent_id` starts with `WR-`: they are newspaper text of the Lassy Small corpus, which is distributed for non-commercial use. The dev and the test split of Alpino, newspapers and reports, are from there too, and were only used to score models.

The Dutch file in `resources/eval/` has the test split of LassySmall, text of Wikipedia. The commands in [Dutch](language-support/dutch.md#pre-trained-models) rebuild that of Alpino from the treebank.

## Czech Training Data (CC BY-SA 4.0)

The bundled Czech models (`czech.model`, `czech_pos.model`) are trained on the train split of the UD Czech-CAC treebank and on the news of UD Czech-PUD, which are both licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). What was found, as of December 2026, on the rights to the texts themselves:

- **CAC**: articles of newspapers and magazines, administrative and scientific texts of the 1970s and 1980s. The treebank is a conversion of the Czech Academic Corpus 2.0 of Charles University, and its README says that the corpus "has now been converted to Universal Dependencies and made freely available under the CreativeCommons license". Before that, the corpus was distributed under [a license of 2008](https://ufal.mff.cuni.cz/corp-lic/cac20-reg-en.html) that allows its use for research only, and no commercial use of works derived from it. The models use the text of the UD release, under the license of that release. Nothing was found on the rights of the newspapers and the authors.
- **PUD**: sentences of the news and of Wikipedia, translated for the treebank, those into Czech by Charles University.

The Czech file in `resources/eval/` has the 500 sentences of UD Czech-PUD that are from Wikipedia, and is licensed under CC BY-SA 4.0. No sentence of CAC is in this repository: its newspaper texts name private persons. The commands in [Czech](language-support/czech.md#pre-trained-models) rebuild its test data from the treebank.

## Italian Training Data (CC BY-SA 4.0, CC BY 4.0, CC BY-SA 3.0)

The bundled Italian models (`italian.model`, `italian_pos.model`) are trained on four treebanks of Universal Dependencies. What was found, as of December 2026, on the rights to the texts themselves:

- **UD Italian-TWITTIRO** (train and dev splits), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 1,424 ironic tweets in all three splits. Their README says that the identifiers and the names of users are replaced by others.
- **UD Italian-MarkIT** (train and dev splits), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): sentences from essays of high-school students, published by the Fondazione Bruno Kessler.
- **UD Italian-ParlaMint** (train split), CC BY-SA 4.0: speeches in the Italian Senate between 2013 and 2020, from the ParlaMint corpora.
- **UD Italian-PUD** (the 500 sentences from the news), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): sentences of the news and of Wikipedia, translated for the treebank.

The changes: the CoNLL-U files are converted to tab-separated tokens, words are cut and tagged in one way, spaces are put in their places, and sentences are rewritten and added (see [Italian](language-support/italian.md#build-the-models)). UD Italian-ISDT, -VIT, -PoSTWITA and -ParTUT are not used, since their licenses (CC BY-NC-SA) allow no commercial use.

The Italian file in `resources/eval/` has the 500 sentences of UD Italian-PUD that are from Wikipedia, and is licensed under CC BY-SA 3.0. No sentence of the other three is in this repository, since they are tweets, essays and speeches of single persons. The commands in [Italian](language-support/italian.md#pre-trained-models) rebuild their test data from the treebanks.

## Hindi Training Data (CC BY-SA 3.0, CC BY-SA 4.0)

The bundled Hindi models (`hindi.model`, `hindi_pos.model`) are trained on two texts. What was found, as of December 2026, on the rights to them:

- **UD Hindi-PUD** (the 500 sentences from the news), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): sentences of the news and of Wikipedia, translated for the treebank.
- **`resources/train/hindi_wikipedia.tsv`**, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 11,000 lines from articles of the [Hindi Wikipedia](https://hi.wikipedia.org/), whose authors are in the history of each article. `resources/train/hindi_wikipedia_articles.txt` has the title of the article of each line. The changes: sentences are chosen, cut into words and tagged. The tags come from a tagger made from [MuRIL](https://huggingface.co/google/muril-base-cased) (Apache License 2.0) and the sentences of UD Hindi-PUD. See [`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md).

UD Hindi-HDTB is not used for training, since its license (CC BY-NC-SA 4.0) allows no commercial use.

The Hindi file in `resources/eval/` has the 500 sentences of UD Hindi-PUD that are from Wikipedia, and is licensed under CC BY-SA 3.0.

## Arabic Training Data (CC BY-SA 3.0, CC BY-SA 4.0, CC BY 2.0 FR)

The bundled Arabic models (`arabic.model`, `arabic_pos.model`) are trained on three texts. What was found, as of December 2026, on the rights to them:

- **UD Arabic-PUD** (the 500 sentences from the news), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): sentences of the news and of Wikipedia, translated for the treebank.
- **`resources/train/arabic_wikipedia.tsv`**, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 11,000 lines from articles of the [Arabic Wikipedia](https://ar.wikipedia.org/), whose authors are in the history of each article. `resources/train/arabic_wikipedia_articles.txt` has the title of the article of each line.
- **`resources/train/arabic_tatoeba.tsv`**, [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): 5,000 sentences of [Tatoeba](https://tatoeba.org/). `resources/train/arabic_tatoeba_sources.tsv` has the number of each sentence and the name of its author.

The changes to the second and the third: sentences are chosen, cut into words and tagged, and some are written in another spelling. The cuts and the tags come from a tagger made from [CAMeLBERT-MSA](https://huggingface.co/CAMeL-Lab/bert-base-arabic-camelbert-msa) (Apache License 2.0), the sentences of UD Arabic-PUD and the dictionary [Camel Morph MSA](https://github.com/CAMeL-Lab/camel_morph) (CC BY 4.0). Neither the language model nor the dictionary is in this repository. See [`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md).

UD Arabic-PADT is not used for training, since its license (CC BY-NC-SA) allows no commercial use, and neither is the BAREC treebank, since the rights to its texts are not clear.

The Arabic file in `resources/eval/` has the 500 sentences of UD Arabic-PUD that are from Wikipedia, and is licensed under CC BY-SA 3.0.

## Afrikaans Training Data (CC BY-SA 4.0, CC BY 2.0 FR)

The bundled Afrikaans models (`afrikaans.model`, `afrikaans_pos.model`) are trained on three texts. What was found, as of January 2027, on the rights to them:

- **UD Afrikaans-AfriBooms** (the train split), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): public documents of the South African government. The README of the treebank names them as its source, and makes no other statement on the rights to them.
- **`resources/train/afrikaans_wikipedia.tsv`**, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 11,000 lines from articles of the [Afrikaans Wikipedia](https://af.wikipedia.org/), whose authors are in the history of each article. `resources/train/afrikaans_wikipedia_articles.txt` has the title of the article of each line.
- **`resources/train/afrikaans_tatoeba.tsv`**, [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): 4,781 sentences of [Tatoeba](https://tatoeba.org/). `resources/train/afrikaans_tatoeba_sources.tsv` has the number of each sentence and the name of its author.

The changes to the second and the third: sentences are chosen, cut into words and tagged. The tags come from a tagger made from [AfroXLMR-base](https://huggingface.co/Davlan/afro-xlmr-base) (MIT), UD Afrikaans-AfriBooms and the Afrikaans corpus of the SADiLaR-IV project. Neither the language model nor that corpus is in this repository. See [`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md).

The [SADiLaR corpus](https://hdl.handle.net/20.500.12185/714) (CTexT, North-West University, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)) has sentences of curriculum documents, magazines, news, novels and doctoral theses. Its license file says that the provider guarantees not to infringe the rights of others. It does not say whether the authors of the texts agreed. So only the tagger is trained on it, and the models are not.

The Afrikaans file in `resources/eval/` is the test split of UD Afrikaans-AfriBooms without two sentences on the private matters of persons who are not public figures, and is licensed under CC BY-SA 4.0.

## Marathi Training Data (CC BY-SA 4.0, CC BY 2.0 FR)

The bundled Marathi models (`marathi.model`, `marathi_pos.model`) are trained on four texts. What was found, as of January 2027, on the rights to them:

- **UD Marathi-CMUPAN** (the train split), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): text on agriculture, news, drama and travel. It is a corrected version of a treebank of the [KCIS](https://kcis.iiit.ac.in/LT/) of IIIT Hyderabad, whose page asks for a registration, so the terms of that treebank could not be read. The news seem to come from a newspaper. The release of Universal Dependencies makes no statement on the rights to the text itself. The models are trained on it under the license of that release, and its text is not in this repository.
- **UD Marathi-UFAL** (the train split), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): stories for children from the Marathi Wikisource.
- **`resources/train/marathi_wikipedia.tsv`**, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 21,000 lines from articles of the [Marathi Wikipedia](https://mr.wikipedia.org/), whose authors are in the history of each article. `resources/train/marathi_wikipedia_articles.txt` has the title of the article of each line.
- **`resources/train/marathi_tatoeba.tsv`**, [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): 5,000 sentences of [Tatoeba](https://tatoeba.org/). `resources/train/marathi_tatoeba_sources.tsv` has the number of each sentence and the name of its author.

The changes to the third and the fourth: sentences are chosen, cut into words and tagged. The tags come from a tagger made from [MuRIL](https://huggingface.co/google/muril-base-cased) (Apache License 2.0) and the two treebanks. The language model is not in this repository. See [`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md).

The Marathi file in `resources/eval/` is the test split of UD Marathi-UFAL, and is licensed under CC BY-SA 4.0.

## Polish Training Data (CC BY 4.0)

The bundled Polish models (`polish.model`, `polish_pos.model`) are trained on [NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP), version of March 1, 2026, by the Institute of Computer Science of the Polish Academy of Sciences: 3,889 samples of the [National Corpus of Polish](http://nkjp.pl/) that were tagged by hand. Its page says that it is available under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), "since this is the license of NKJP1M", the corpus that it is made from. The README of NKJP1M has CC BY 3.0.

The samples are from books, newspapers, magazines, speech and the web, by many authors and publishers. Whether all of them agreed to this license could not be confirmed, as of January 2027, from what is public. The models are trained on the corpus under the license of its makers. None of its text is in this repository: `scripts/corpus/download_nkjp.sh` fetches it from their site.

The changes: the tags are turned into those of UD, paragraphs with a missing space, a mark inside a word or contact data are left out, and sentences are changed and added (see [Polish](language-support/polish.md#added-sentences)).

The Polish file in `resources/eval/` has the sentences of UD Polish-PUD that are from Wikipedia, and is licensed under CC BY-SA 4.0. The models are not trained on it.

## Lao Training Data (CC BY 4.0)

The bundled Lao models (`lao.model`, `lao_pos.model`) are trained on HVULao_NLP, published on Mendeley Data (doi:10.17632/5zwym7kwn8.2) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Its sentences were collected from seven Lao government, news and institutional websites, and neither the dataset nor its paper says what rights the websites gave, so no Lao gold file is in `resources/eval/`: `scripts/corpus/download_hvulao.sh` and `scripts/corpus/corpus_hvulao.py` rebuild them from the dataset (see [Lao](language-support/lao.md#rebuilding-the-gold-files)).

## Classical Tibetan Data (CC BY 4.0)

The bundled Classical Tibetan models (`classical_tibetan.model`, `classical_tibetan_pos.model`) and the gold file `classical_tibetan_tidc_test.tsv` in `resources/eval/` are made from the [classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) of Edward Garrett, Nathan Hill, Samyo Rode, Nikolai Solmsdorf and Sonam Wangyal, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The changes: the CoNLL-U files are converted to tab-separated tokens, the spaces of the raw text are put back, and words without a tag get the tag `X`. See [Classical Tibetan](language-support/classical-tibetan.md).

## Full License Text

The complete license text is available in the [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) file in the repository.
