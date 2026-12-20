# ライセンス

Litsea はデュアルライセンスで配布されています。

## MIT License

Litsea のメインコードベースは MIT License の下でライセンスされています:

```text
MIT License

Copyright (c) 2025 Minoru OSUKA
Copyright (c) 2022 ICHINOSE Shogo
```

## BSD 3-Clause License

Taku Kudo 氏が開発したオリジナルのコード（TinySegmenter）は BSD 3-Clause License の下でライセンスされています:

```text
Copyright (c) 2008, Taku Kudo
All rights reserved.
```

## 評価データ（CC BY-SA 4.0）

`resources/eval/` の held-out ゴールドファイルは、UD Japanese-GSD、Chinese-GSD、Chinese-GSDSimp、Korean-GSD、English-EWT、Thai-TUD、Classical_Chinese-Kyoto、Vietnamese-VTB の各ツリーバンクのテスト分割と、テスト分割しかない UD Cantonese-HK ツリーバンクの全体から作成したものです（同梱の広東語のモデルはこの全体で学習しているので、そのゴールドファイルは held-out ではありません）。これらは上記のライセンスではなく、元のツリーバンクのライセンスである [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。Classical_Chinese-Kyoto では、ツリーバンクの `LICENSE.txt` は CC BY-SA 4.0 ですが、README のメタデータには "License: PD" とあります。そのゴールドファイルは `LICENSE.txt` に従います。詳細は [`resources/eval/README.md`](https://github.com/mosuka/litsea/blob/main/resources/eval/README.md) を参照してください。

## ライセンス全文

完全なライセンス文はリポジトリ内の [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) ファイルで確認できます。
