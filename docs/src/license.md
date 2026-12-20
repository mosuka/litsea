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

The held-out gold files in `resources/eval/` are derived from the test splits of the UD Japanese-GSD, Chinese-GSD, Chinese-GSDSimp, Korean-GSD, English-EWT, Thai-TUD, Classical_Chinese-Kyoto and Vietnamese-VTB treebanks, and from the whole of the UD Cantonese-HK treebank, which has only a test split (the bundled Cantonese models are trained on it, so its gold files are not held out). They are licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), the license of the source treebanks, not under the licenses above. For Classical_Chinese-Kyoto, the treebank's `LICENSE.txt` is CC BY-SA 4.0 while the metadata in its README says "License: PD"; its gold files follow `LICENSE.txt`. See [`resources/eval/README.md`](https://github.com/mosuka/litsea/blob/main/resources/eval/README.md).

## Full License Text

The complete license text is available in the [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) file in the repository.
