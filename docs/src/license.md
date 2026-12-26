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

The held-out gold files in `resources/eval/` are derived from the test splits of the UD Japanese-GSD, Chinese-GSD, Chinese-GSDSimp, Korean-GSD, English-EWT, Thai-TUD, Classical_Chinese-Kyoto, Vietnamese-VTB and French-GSD treebanks, and from the whole of the UD Cantonese-HK treebank, which has only a test split (the bundled Cantonese models are trained on it, so its gold files are not held out). Except for the Classical Tibetan files (see below), they are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), the license of the source treebanks, not under the licenses above. For Classical_Chinese-Kyoto, the treebank's `LICENSE.txt` is CC BY-SA 4.0 while the metadata in its README says "License: PD"; its gold files follow `LICENSE.txt`. See [`resources/eval/README.md`](https://github.com/mosuka/litsea/blob/main/resources/eval/README.md).

## French Training Data (CC BY-SA 4.0)

The bundled French models (`french.model`, `french_pos.model`) are trained on the train splits of the UD French-GSD, French-ParisStories and French-Rhapsodie treebanks, each licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The README of French-GSD, like those of Japanese-GSD and Korean-GSD, says that Google licenses the annotations and claims no ownership of or copyright over the underlying sentences, which it collected under exceptions to copyright or implied license rights. See [French](language-support/french.md).

## Lao Training Data (CC BY 4.0)

The bundled Lao models (`lao.model`, `lao_pos.model`) are trained on HVULao_NLP, published on Mendeley Data (doi:10.17632/5zwym7kwn8.2) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Its sentences were collected from seven Lao government, news and institutional websites, and neither the dataset nor its paper says what rights the websites gave, so no Lao gold file is in `resources/eval/`: `scripts/download_hvulao.sh` and `scripts/corpus_hvulao.py` rebuild them from the dataset (see [Lao](language-support/lao.md#rebuilding-the-gold-files)).

## Classical Tibetan Data (CC BY 4.0)

The bundled Classical Tibetan models (`classical_tibetan.model`, `classical_tibetan_pos.model`) and the gold files `classical_tibetan_tidc_test.tsv` and `classical_tibetan_tidc_test_pos_spaced.tsv` in `resources/eval/` are made from the [classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) of Edward Garrett, Nathan Hill, Samyo Rode, Nikolai Solmsdorf and Sonam Wangyal, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The changes: the CoNLL-U files are converted to tab-separated tokens, the spaces of the raw text are put back, and words without a tag get the tag `X`. See [Classical Tibetan](language-support/classical-tibetan.md).

## Full License Text

The complete license text is available in the [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) file in the repository.
