# 中国語

Litseaは簡体字・繁体字の両方を対象とした中国語の単語分割をサポートしています。同梱の中国語のモデルは両方の字体で学習しています。UD Chinese-GSD（繁体字）と UD Chinese-GSDSimp（同じ文の簡体字）で学習し、それぞれの test 分割で評価しています。

## 文字タイプ

| Code | Name | Pattern | Examples |
|------|------|---------|----------|
| **F** | 機能語 | 高頻度の文法語 | 的, 了, 在, 是, 和 |
| **C** | CJK統合漢字 | U+4E00--U+9FFF | 中, 国, 人 |
| **X** | CJK拡張A | U+3400--U+4DBF | 稀少文字 |
| **R** | CJK部首 | U+2E80--U+2FDF | 康熙部首 |
| **P** | 句読点 | CJK記号 + 全角 | 。, ，, 《, 》 |
| **B** | 注音符号 | U+3100--U+312F, U+31A0--U+31BF | 注音記号 |
| **A** | ASCII/ラテン文字 | `[a-zA-Zａ-ｚＡ-Ｚ]` | A, z |
| **N** | 数字 | `[0-9０-９]` | 0, 5, ５ |
| **O** | その他 | フォールバック | @, #, $ |

### 中国語の機能語（虚词）

「F」タイプは、分割において重要な高頻度の文法語を捉えます。

| Category | Characters |
|----------|-----------|
| 構造助詞 | 的, 地, 得 |
| アスペクト・語気助詞 | 了, 着, 过, 吗, 呢, 吧, 啊, 嘛 |
| 接続詞 | 和, 与, 或, 但, 而, 且, 及 |
| 前置詞 | 在, 从, 到, 把, 被, 对, 向, 给 |
| 文法動詞・副詞 | 是, 有, 不, 也, 都, 就, 要, 会, 能, 可 |

これらの文字は圧倒的に文法的な役割で出現し、内容語とは異なる形で語境界を示します。

## 学習コーパス

コーパスは、UD Chinese-GSD の train 分割の後に UD Chinese-GSDSimp の train 分割をつないだもので、合わせて
7,994 文です。ラテン文字の語のために、次の 2 つのことをしています（issue #594）:

- **文中の空白を、1 つの単語として残します。** 単語はタブで区切ります。空白は 358 文に 556 個あり、そのうち
  518 個はラテン文字の 2 語の間です。以前は単語を空白で区切っていたので、文中の空白が失われていました。
  そのため `James B` は `JamesB` という、途中で切れる 1 語のように並び、モデルは `Microsoft` を `Micros` と
  `oft` に切っていました。
- **作った語のある 200 文を足します。** 名詞か名前の位置に、ラテン文字か別の文字の 2〜10 字をでたらめに
  並べた語を置いた文です。数字や別の文字に接する位置は使いません。ツリーバンクでは `160cm` が 1 語だからです。
  語の品詞は、ツリーバンクのラテン文字の語のほとんどと同じ `X` です。この文がないと、
  `chinese.model` は `Michael J. Fox是演员。` の `是` のような語を、前の名前につなげることがあります。文の並び順を
  変えた 9 個のモデルでは、こうした名前を正しく切れた割合が平均 91.7% で、200 文を足すと 98.5% になりました。
  `litsea corpus augment` がこれらの文を足します。

どちらも、dev 分割の点数をゆらぎより大きくは下げませんでした。

分割するときは、どの空白も独立したトークンになります（[空白を入れずに書く言語の空白](overview.md#空白を入れずに書く言語の空白)を
参照）。そのため名前は空白の所だけで切れ、イニシャルにはピリオドが残ります:

```sh
echo "我喜欢Michael J. Fox。" | litsea segment --format tsv ./models/chinese.model | tr '\t' '|'
# 我|喜欢|Michael| |J.| |Fox|。
```

残る制限もあります。文の終わりが `。` ではなく ASCII のピリオドのとき（`我喜欢Microsoft.`）、ピリオドは
ラテン文字の語についたままになります。また、ラテン文字の語のすぐ隣にある `……` は、その語につながることが
あります。すぐ隣の数字は、ツリーバンクと同じく、ふつうその語につながります（`160cm`）。`AT&T` の `&`、`C++` の `+`、メールアドレスの `@` のような記号は、学習
データにほとんどないので、そこで切れることがあります。

## 学習済みモデル

### chinese.model

- **学習コーパス**: UD Chinese-GSD の後に UD Chinese-GSDSimp をつなぎ、別の文字の語のある 200 文を足したもの
  （8,194 行、空白保持 TSV コーパス）
- **学習オプション**: Averaged Perceptron を150エポック学習し、特徴量ごとに1つの重みへ
  畳み込み、`|weight|` 上位60,000特徴量に剪定した後、その特徴量だけで学習し直し
  -- 詳しい手順は[モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: 90.94%（GSD、繁体字）/ 91.05%（GSDSimp、簡体字）
- **境界 F1（held-out）**: 95.71% / 95.82%
- **ファイルサイズ**: 約 1.7 MB

### chinese_pos.model

- **アルゴリズム**: 二段構成の単語分割＋品詞推定（二値境界分類器 + 候補タグ語彙表付き単語単位タガー）
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#chinese_posmodel)を参照

## モデルを作る

ツリーバンクから `chinese.model` と `chinese_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/chinese` に入ります。
手順 4 の 2 つの学習は、それぞれ 130 MB と 210 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

UD Chinese-GSD と UD Chinese-GSDSimp のリリース r2.19 を取得します:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o data/chinese)
gsdsimp=$(bash scripts/corpus/download_udtreebank.sh -l zh-hans -o data/chinese)
```

### 3. コーパスを作る

1 つ目のコマンドは、GSD の train 分割（繁体字）の後に、GSDSimp の train 分割（同じ文の簡体字）を
つないで書き出します（issue #331）。2 つ目は、別の文字の語のある 200 文を足します
（[学習コーパス](#学習コーパス)を参照）:

```sh
litsea corpus convert "$gsd" "$gsdsimp" data/chinese/train.tsv
litsea corpus augment -l chinese data/chinese/train.tsv data/chinese/corpus.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l chinese --epochs 150 --prune 60000 data/chinese/corpus.tsv data/chinese/chinese.model
litsea train -l chinese --pos --epochs 50 --stage2-features balanced data/chinese/corpus.tsv data/chinese/chinese_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "他昨天去了北京。" | litsea segment data/chinese/chinese.model
echo "他昨天去了北京。" | litsea segment data/chinese/chinese_pos.model
```

## 使用例

```sh
echo "他昨天去了北京。" | litsea segment ./models/chinese.model
# 他 昨天 去 了 北京 。

echo "他昨天去了北京。" | litsea segment ./models/chinese_pos.model
# 他/PRON 昨天/NOUN 去/VERB 了/AUX 北京/PROPN 。/PUNCT
```
