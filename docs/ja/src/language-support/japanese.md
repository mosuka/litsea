# 日本語

日本語はLitseaのデフォルト言語です。

## 文字タイプ

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **M** | 漢数字 | `[一二三四五六七八九十百千万億兆]` | 一, 三, 千, 億 |
| **H** | 漢字 / CJK | U+4E00--U+9FFF, plus 々〆ヵヶ | 漢, 字, 学, 々 |
| **I** | ひらがな | `[ぁ-ん]` | あ, い, う, を |
| **K** | カタカナ | `[ァ-ヴーｱ-ﾝﾞﾟ]` | ア, カ, ー, ﾊ |
| **P** | 句読点 | CJK記号 + 全角 | 。, 、, 「, 」 |
| **A** | ASCII/ラテン文字 | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z, Ｂ |
| **N** | 数字 | `[0-9０-９]` | 0, 5, ５ |
| **O** | その他 | フォールバック | @, #, $ |

### パターンの優先順位

パターンは順番に評価されます。特に注意すべき点は以下の通りです。

- **MはHより先に評価**: 一や百などの文字は、汎用的な「漢字」(H)ではなく「漢数字」(M)に分類されます
- この区別により、モデルは数字特有の境界パターンを学習できます

## 学習済みモデル

### japanese.model

- **学習コーパス**: UD Japanese-GSD
- **学習オプション**: `TW` 文字 trigram（issue #336）を含む全46テンプレートで、
  Averaged Perceptron を100エポック学習し、特徴量ごとに1つの重みへ
  畳み込み、`|weight|` 上位40,000特徴量に剪定した後、その特徴量だけで
  学習し直し -- 詳しい手順は
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: 97.16%（`TW` 導入前は 96.70%、80,000特徴量だった
  issue #504 より前は 97.20%）
- **境界 F1（held-out）**: 98.79%
- **ファイルサイズ**: 約 1.2 MB

### japanese_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定（二値境界分類器 + 候補タグ語彙表付き単語単位タガー）
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#japanese_posmodel)を参照

## モデルを作る

ツリーバンクから `japanese.model` と `japanese_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/japanese` に入ります。
手順 4 の 2 つの学習は、それぞれ 0.8 GB と 0.9 GB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD Japanese-GSD のリリース r2.19 を取得します:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l ja -o data/japanese)
```

### 3. コーパスを作る

コーパスは train 分割で、単語を空白で区切ります:

```sh
litsea corpus convert --format space "$gsd" data/japanese/corpus.txt
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l japanese --epochs 100 --prune 40000 data/japanese/corpus.txt data/japanese/japanese.model
litsea train -l japanese --pos --epochs 50 --stage2-features fast data/japanese/corpus.txt data/japanese/japanese_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment data/japanese/japanese.model
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment data/japanese/japanese_pos.model
```

## 使用例

```sh
echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment ./models/japanese.model
# Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 、 Rust で 実装 さ れ た 極めて コンパクト な 単語 分割 ソフトウェア です 。

echo "LitseaはTinySegmenterを参考に開発された、Rustで実装された極めてコンパクトな単語分割ソフトウェアです。" | litsea segment ./models/japanese_pos.model
# Litsea/PROPN は/ADP Tiny/PROPN Segmenter/NOUN を/ADP 参考/NOUN に/ADP 開発/VERB さ/AUX れ/AUX た/AUX 、/PUNCT Rust/NOUN で/ADP 実装/VERB さ/AUX れ/AUX た/AUX 極めて/ADV コンパクト/ADJ な/AUX 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```
