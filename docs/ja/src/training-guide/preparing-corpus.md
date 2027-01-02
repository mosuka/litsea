# コーパスの準備

良質な学習コーパスは、モデルの精度にとって不可欠です。このガイドでは、[Universal Dependencies (UD)](https://universaldependencies.org/) Treebanks を使用したコーパスの準備方法を説明します。

## スクリプト

コーパス用のスクリプトは `scripts/corpus/` にあります。データを取得し、UD
ツリーバンクではないデータからはコーパスも作ります:

| スクリプト | すること |
|------------|----------|
| `download_udtreebank.sh` | UD ツリーバンクをダウンロードする |
| `download_hvulao.sh`、`corpus_hvulao.py` | HVULao_NLP（ラオ語）をダウンロードし、コーパスを作る |
| `download_tibetan.sh`、`corpus_tibetan.py` | Tibetan in Digital Communication のコーパス（古典チベット語）について、同じことをする |
| `download_wikidump.sh`、`corpus_wikidump.sh` | Wikipedia のダンプについて、同じことをする |
| `corpus_hindi.py` | ヒンディー語版 Wikipedia の文を選び、言語モデルで品詞を付ける |
| `corpus_arabic.py` | アラビア語版 Wikipedia と Tatoeba の文を選び、言語モデルで語に切って品詞を付ける |
| `download_sadilar.sh`、`corpus_sadilar.py` | SADiLaR-IV プロジェクトのアフリカーンス語のコーパスを取得し、語の品詞を UPOS にする。次のスクリプトで品詞を付けるモデルの学習に使う |
| `corpus_afrikaans.py` | アフリカーンス語版 Wikipedia と Tatoeba の文を選び、言語モデルで品詞を付ける |
| `corpus_marathi.py` | マラーティー語版 Wikipedia と Tatoeba の文を選び、言語モデルで品詞を付ける |
| `download_nkjp.sh`、`corpus_nkjp.py` | NKJP1M-SGJP（ポーランド語）を取得し、UD の品詞を付けたコーパスにする |
| `wikipedia.py` | ヒンディー語、アラビア語、アフリカーンス語、マラーティー語のスクリプトに共通の処理。Wikipedia のダンプの読み取り、文の選択、品詞を付けるモデルの学習。連絡先のある文を見つける処理は、`corpus_nkjp.py` も使う |
| `split_sentences.sh` | テキストを文に分割する |

略語の文を足すなど、学習の前にコーパスへ手を加える処理は、スクリプトではなく
[`litsea corpus`](../litsea-cli/corpus.md) が行います。同梱モデルごとのコマンドは
各言語のページにあります（[学習手順](../pre-trained-models.md#学習手順)を参照）。`scripts/` の直下にある
スクリプトはコーパスとは関係がなく、Litsea とバインディングのビルド、テスト、
リリースに使います。

## データソース: UD Treebanks

Litsea は単語分割と品詞推定の両方のデータソースとして UD Treebanks を使用します。UD Treebanks は、多くの言語に対して CoNLL-U 形式の高品質な手動アノテーション済みデータを提供しています。

### 利用可能な Treebanks

| 言語 | ツリーバンク | リポジトリ |
|----------|----------|------------|
| 日本語 | UD Japanese-GSD | `UD_Japanese-GSD` |
| 中国語（繁体字） | UD Chinese-GSD | `UD_Chinese-GSD` |
| 中国語（簡体字） | UD Chinese-GSDSimp（GSD の文を簡体字にしたもの） | `UD_Chinese-GSDSimp` |
| 韓国語 | UD Korean-GSD | `UD_Korean-GSD` |
| 英語 | UD English-EWT | `UD_English-EWT` |
| タイ語 | UD Thai-TUD | `UD_Thai-TUD` |
| 古典中国語 | UD Classical_Chinese-Kyoto | `UD_Classical_Chinese-Kyoto` |
| ベトナム語 | UD Vietnamese-VTB | `UD_Vietnamese-VTB` |
| 広東語 | UD Cantonese-HK（test 分割だけ） | `UD_Cantonese-HK` |
| フランス語 | UD French-GSD、UD French-ParisStories、UD French-Rhapsodie | `UD_French-GSD`, `UD_French-ParisStories`, `UD_French-Rhapsodie` |
| スペイン語 | UD Spanish-AnCora、UD Spanish-GSD | `UD_Spanish-AnCora`, `UD_Spanish-GSD` |
| ポルトガル語 | UD Portuguese-Bosque、-Porttinari、-PetroGold、-PortJur、-DANTEStocks、-Alienista | `UD_Portuguese-Bosque`, `UD_Portuguese-Porttinari`, `UD_Portuguese-PetroGold`, `UD_Portuguese-PortJur`, `UD_Portuguese-DANTEStocks`, `UD_Portuguese-Alienista` |
| ロシア語 | UD Russian-GSD、UD Russian-Taiga | `UD_Russian-GSD`, `UD_Russian-Taiga` |
| ドイツ語 | UD German-GSD | `UD_German-GSD` |
| ペルシア語 | UD Persian-PerDT | `UD_Persian-PerDT` |
| インドネシア語 | UD Indonesian-GSD、UD Indonesian-CSUI、UD Indonesian-PUD のニュース | `UD_Indonesian-GSD`、`UD_Indonesian-CSUI`、`UD_Indonesian-PUD` |
| ヘブライ語 | UD Hebrew-IAHLTwiki と UD Hebrew-IAHLTknesset | `UD_Hebrew-IAHLTwiki`、`UD_Hebrew-IAHLTknesset` |
| トルコ語 | UD Turkish-BOUN、UD Turkish-Tourism、UD Turkish-FrameNet と、UD Turkish-PUD のニュース | `UD_Turkish-BOUN`、`UD_Turkish-Tourism`、`UD_Turkish-FrameNet`、`UD_Turkish-PUD` |
| ルーマニア語 | 3 つの出典を除いた UD Romanian-RRT と、UD Romanian-SiMoNERo | `UD_Romanian-RRT`、`UD_Romanian-SiMoNERo` |
| オランダ語 | UD Dutch-LassySmall と、60 文を除いた UD Dutch-Alpino | `UD_Dutch-LassySmall`、`UD_Dutch-Alpino` |
| チェコ語 | UD Czech-CAC と、UD Czech-PUD のニュース | `UD_Czech-CAC`、`UD_Czech-PUD` |
| イタリア語 | UD Italian-TWITTIRO、UD Italian-MarkIT、UD Italian-ParlaMint と、UD Italian-PUD のニュース | `UD_Italian-TWITTIRO`、`UD_Italian-MarkIT`、`UD_Italian-ParlaMint`、`UD_Italian-PUD` |
| ヒンディー語 | UD Hindi-PUD のニュースと、[`resources/train/hindi_wikipedia.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Hindi-PUD` |
| アラビア語 | UD Arabic-PUD のニュースと、[`resources/train/arabic_wikipedia.tsv`、`arabic_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Arabic-PUD` |
| アフリカーンス語 | UD Afrikaans-AfriBooms と、[`resources/train/afrikaans_wikipedia.tsv`、`afrikaans_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Afrikaans-AfriBooms` |
| マラーティー語 | UD Marathi-CMUPAN、UD Marathi-UFAL と、[`resources/train/marathi_wikipedia.tsv`、`marathi_tatoeba.tsv`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) | `UD_Marathi-CMUPAN`、`UD_Marathi-UFAL` |

ラオ語には、このような UD ツリーバンクがありません。ラオ語のモデルは代わりに
HVULao_NLP で学習しています（[UD ツリーバンクではないデータセット](#ud-ツリーバンクではないデータセット)を参照）。
古典チベット語にもなく、Tibetan in Digital Communication というプロジェクトの
コーパスで学習しています（同じ節を参照）。
現代ポーランド語の UD ツリーバンクは、小さいか、商用利用を認めていません。ポーランド語のモデルは
NKJP1M-SGJP で学習しています（同じ節を参照）。

### ステップ 1: UD Treebank のダウンロード

`scripts/corpus/download_udtreebank.sh` を使用して UD Treebank をダウンロードします。スクリプトは学習用 CoNLL-U ファイルのパスを標準出力に出力します（test 分割しかない `yue`、`de-pud`、`id-pud`、`tr-pud`、`cs-pud`、`it-pud`、`hi`、`ar`、`pl` では、test のファイルのパス）:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)
```

対応言語: `ja`（日本語、デフォルト）、`ko`（韓国語）、`zh`（中国語、UD Chinese-GSD）、`zh-hans`（中国語、UD Chinese-GSDSimp）、`en`（英語）、`th`（タイ語、UD Thai-TUD）、`lzh`（古典中国語、UD Classical_Chinese-Kyoto）、`vi`（ベトナム語、UD Vietnamese-VTB）、`yue`（広東語、UD Cantonese-HK）、`fr`（フランス語、UD French-GSD）、`fr-parisstories`（フランス語、UD French-ParisStories）、`fr-rhapsodie`（フランス語、UD French-Rhapsodie）、`es`（スペイン語、UD Spanish-AnCora）、`es-gsd`（スペイン語、UD Spanish-GSD）、`pt`（ポルトガル語、UD Portuguese-Porttinari）、`pt-bosque`（ポルトガル語、UD Portuguese-Bosque）、`pt-petrogold`（ポルトガル語、UD Portuguese-PetroGold）、`pt-portjur`（ポルトガル語、UD Portuguese-PortJur）、`pt-dantestocks`（ポルトガル語、UD Portuguese-DANTEStocks）、`pt-alienista`（ポルトガル語、UD Portuguese-Alienista）、`ru`（ロシア語、UD Russian-GSD）、`ru-taiga`（ロシア語、UD Russian-Taiga。train split は `train-a` から `train-e` までの 5 つのファイルに分かれていて、出力するのは最初のファイルのパス）、`de`（ドイツ語、UD German-GSD）、`de-pud`（ドイツ語、UD German-PUD。test split しかない）、`fa`（ペルシア語、UD Persian-PerDT）、`id`（インドネシア語、UD Indonesian-GSD）、`id-csui`（インドネシア語、UD Indonesian-CSUI）、`id-pud`（インドネシア語、UD Indonesian-PUD。test 分割だけ）、`he`（ヘブライ語、UD Hebrew-IAHLTwiki）、`he-knesset`（ヘブライ語、UD Hebrew-IAHLTknesset）、`tr`（トルコ語、UD Turkish-BOUN）、`tr-framenet`（トルコ語、UD Turkish-FrameNet）、`tr-tourism`（トルコ語、UD Turkish-Tourism）、`tr-pud`（トルコ語、UD Turkish-PUD。test 分割だけ）、`ro`（ルーマニア語、UD Romanian-RRT）、`ro-simonero`（ルーマニア語、UD Romanian-SiMoNERo）、`nl`（オランダ語、UD Dutch-LassySmall）、`nl-alpino`（オランダ語、UD Dutch-Alpino）、`cs`（チェコ語、UD Czech-CAC）、`cs-pud`（チェコ語、UD Czech-PUD。split は test だけ）、`it`（イタリア語、UD Italian-TWITTIRO）、`it-markit`（イタリア語、UD Italian-MarkIT）、`it-parlamint`（イタリア語、UD Italian-ParlaMint）、`it-pud`（イタリア語、UD Italian-PUD。split は test だけ）、`hi`（ヒンディー語、UD Hindi-PUD。split は test だけ）、`ar`（アラビア語、UD Arabic-PUD。split は test だけ）、`af`（アフリカーンス語、UD Afrikaans-AfriBooms）、`mr`（マラーティー語、UD Marathi-CMUPAN）、`mr-ufal`（マラーティー語、UD Marathi-UFAL）、`pl`（ポーランド語、UD Polish-PUD。split は test だけ）。`-l` を指定しない場合、環境変数 `LANG_CODE` が設定されていれば、その値がデフォルトの `ja` に代わります。`-o` で出力ディレクトリを指定できます（デフォルト: カレントディレクトリ）。

スクリプトは、ツリーバンクの UD リリース r2.19 を clone します。同梱モデルと、`resources/eval/` の gold ファイルを作ったリリースです。ツリーバンクのデフォルトブランチはリリースのたびに進み、リリースどうしでも中身が違います。たとえば r2.18 では Korean-GSD の test split で 3 語の品詞が違っていて、そこから作った韓国語の gold ファイルは `resources/eval/` のものと一致しません。別のリリースのタグを clone するには、`-r r2.18` のように `-r` を指定します。出力ディレクトリにツリーバンクのディレクトリがすでにある場合、スクリプトはそれがそのリリースの checkout のときだけ使い回します。そうでなければ、ディレクトリに手を加えずにエラーで止まります。そのリリースをダウンロードするには、ディレクトリを削除するか、別の `-o` を指定してください。

### ステップ 2: コーパスへの変換

[`litsea corpus convert`](../litsea-cli/corpus.md#corpus-convert) で、ツリーバンクの CoNLL-U ファイルからコーパスを作ります:

```sh
# 英語など、空白のあるテキスト
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
litsea corpus convert "$conllu_file" en_corpus.tsv

# 中国語など、空白のないテキスト
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
litsea corpus convert --format space "$conllu_file" zh_hant_corpus.txt
```

複数のファイルは、渡した順に 1 つのコーパスになります。たとえば中国語のモデルは、繁体字と簡体字の両方のツリーバンクで学習しています:

```sh
traditional=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
simplified=$(bash scripts/corpus/download_udtreebank.sh -l zh-hans -o /tmp)
litsea corpus convert --format space "$traditional" "$simplified" zh_corpus.txt
```

2 つの形式の違いと、言語によってはコーパスに加える手順を、以下の節で説明します。

## コーパスの形式

コーパスは、1 行に 1 文を書いたテキストファイルです（複数の文があってもかまいません: [1 行に複数の文](#1-行に複数の文)を参照）。どの単語も、後ろに品詞タグが付きます:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
Litsea/PROPN は/ADP 単語/NOUN 分割/NOUN ソフトウェア/NOUN です/AUX 。/PUNCT
```

タグは [Universal POS (UPOS)](https://universaldependencies.org/u/pos/) タグセットの 17 個です: ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X。

このコーパスから、どちらの種類のモデルも学習できます。`litsea train` は、分割モデルには単語だけを使い、`--pos` を付けるとタグも使います。タグがまったくないコーパスでもかまいません。その場合に学習できるのは分割モデルだけです:

```text
太郎 は 走っ た 。
Litsea は コンパクト な 単語 分割 ソフトウェア です 。
```

タグがあるかどうかと、単語を何で区切っているかは、`litsea train` がファイルから判定します。ファイル先頭のバイトオーダーマーク（BOM。エディタで「UTF-8 (BOM 付き)」として保存すると付く）は無視します（issue #281）。

文字を前もってそろえておく必要はありません。学習は、どの文も Segmenter が入力を読むときの形にしてから使います。Unicode NFC にし、言語によっては文字や記号を置き換えます。たとえばペルシア語では、アラビア語用の `ي` を `ی` にします（[入力の正規化](../litsea/segmenter.md#入力の正規化)を参照）。ほかの書き方のコーパスからも、1 バイトも違わない同じモデルができます（issue #548）。ただし、ベトナム語の声調記号には、テキストの空白が必要です。ベトナム語のコーパスには、もともと空白を残すことになっています（[空白保持 TSV コーパス](#空白保持-tsv-コーパス)を参照）。空白がないと `hoá học` は `hoáhọc` になり、記号は動きません。語の先頭の文字が前の語の末尾と結合するとき（母音記号だけで始まる語など）は、結合した文字を前の語に入れます。`litsea corpus` と `litsea evaluate` は、文字をそのまま残します。

### 空白保持 TSV コーパス

単語は、上の例のように空白で区切るか、タブで区切ります。空白で区切ったコーパスでは、元のテキストの空白は失われ、学習時には単語が続けて並びます。韓国語、英語、フランス語、スペイン語、ポルトガル語、ロシア語、ドイツ語、ペルシア語、インドネシア語、ヘブライ語、トルコ語、ルーマニア語、オランダ語、チェコ語、イタリア語、ヒンディー語、アラビア語、アフリカーンス語、マラーティー語、ポーランド語では、最も強力な境界シグナル（韓国語の語節間の空白、ほかの 19 言語の単語間の空白）が失われます。タイ語では句と句の間の空白（UD Thai-TUD の train split の語境界の 11.3%）が、ベトナム語では語と語の間だけでなく語の中にもある音節間の空白が失われます（`sinh viên` が 2 語に分かれてしまいます）。そのため、テキストに空白がある言語（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）のコーパスはタブで区切り、テキストの空白（ツリーバンクの `SpaceAfter` アノテーションから分かります）を 1 つずつ、タグのない単語として残します。`litsea corpus convert` は、既定でこの形式を書き出します。タブを `→` で表すと、次のようになります:

```text
I/PRON→ →do/AUX→n't/PART→ →know/VERB→./PUNCT
```

空白を入れずに書く言語では、`--format space` を付けると、失うものがほとんどなく、読みやすいコーパスになります。「ほとんど」と書いたのは、そうしたテキストにも空白が少しあり、その多くがラテン文字の語の間にあるためです。空白がなくなると、2 つの語は途中で切れる 1 語のように並び、モデルは `Shakespeare` を 2 語に切ります。そのため、日本語のモデルのコーパスでは空白を残します（issue #591。[日本語](../language-support/japanese.md#学習コーパス)を参照）。`litsea corpus augment` にも、タブで区切ったコーパスが必要です。

### 複数語トークン

CoNLL-U では、英語の `don't` のような短縮形は、2 つの単語を表す 1 つのトークンになっています。コーパスにはその 2 語を、間に空白を入れずに書き、トークンの後の空白は最後の語の後に書きます（[英語](../language-support/english.md#空白保持学習space-preserving-training)を参照）。語をつないでもトークンの綴りにならないもの（フランス語の `du`（`de` + `le`）など）は、分けずに 1 語として残し、最初の語のタグを付けます（issue #437。[フランス語](../language-support/french.md#縮約形)を参照）。綴りの違いが最初の語の鋭アクセントだけのとき（スペイン語の `situándose`（`situando` + `se`））は、アクセントを残して `situándo`、`se` に分けます（issue #474。[スペイン語](../language-support/spanish.md#縮約形と動詞に付く代名詞)を参照）。ハイフンの後の代名詞（ポルトガル語の `achá-la`（`achar` + `la`））は、ハイフンごと切り離して `achá`、`-la` にします（issue #465。[ポルトガル語](../language-support/portuguese.md#縮約形と代名詞)を参照）。

## 切り方の揃っていない語（トルコ語、ルーマニア語、イタリア語、ヒンディー語、アラビア語）

`litsea corpus convert` は、語をツリーバンクのとおりに切ります。トルコ語のツリーバンクは、1 つのツリーバンクの split の間でも、同じ形を、ある箇所では切り、別の箇所では切っていません。そのため、先に切り方を揃えます。ゴールドデータも同じです:

```sh
litsea corpus convert -l turkish "$conllu_file" corpus.tsv
```

issue #476 と[トルコ語](../language-support/turkish.md#切り方を揃える)を参照してください。

ルーマニア語の 2 つのツリーバンクは、数（`35%` か、`35` と `%` か）、複合語、一部のハイフンの切り方が違い、`-l romanian` で揃えます。issue #466 と[ルーマニア語](../language-support/romanian.md#切り方を揃える)を参照してください。

イタリア語のモデルに使う 4 つのツリーバンクは、一部の前置詞と冠詞（`ai` か、`a` と `i` か）、中に記号のある複合語と数の切り方、`suo` や `milioni` などよく出る語の品詞が違います。UD Italian-MarkIT には、イタリア語では入れない空白（`l' uomo`）もあります。`-l italian` で、これらを揃えます。issue #446 と[イタリア語](../language-support/italian.md#切り方と品詞を揃える)を参照してください。

UD Hindi-PUD には、一部の略語（`डॉ.`）、範囲（`2009-10`）、金額（`$100`）に 2 通りの切り方があり、`-l hindi` で揃えます。issue #539 と[ヒンディー語](../language-support/hindi.md#切り方を揃える)を参照してください。

UD Arabic-PUD には、続けて書く語（`بما`、`فيما`）、冠詞の付いた数（`الـ84`）、略語（`د.`）に 2 通りの切り方があり、`-l arabic` で揃えます。issue #540 と[アラビア語](../language-support/arabic.md#切り方を揃える)を参照してください。

UD Afrikaans-AfriBooms は、空白を含む 2 つの数を除いて、切り方が揃っています。ただし、数が `SYM`、頭字語が `X` など、UD の定義と違う品詞があり、`-l afrikaans` で直します。issue #422 と[アフリカーンス語](../language-support/afrikaans.md#ツリーバンクの品詞)を参照してください。

UD Marathi-CMUPAN と UD Marathi-UFAL は、短い語の品詞の付け方が違い、CMUPAN は記号の前後に空白があります。`-l marathi` で両方を揃えます。issue #455 と[マラーティー語](../language-support/marathi.md#ツリーバンクの品詞)を参照してください。

UD Polish-PUD の語は、そのままで切り方が揃っています。数字で書いた年と日の品詞だけが、ポーランド語のモデルの学習データと違い、`-l polish` で揃えます。issue #464 と[ポーランド語](../language-support/polish.md#品詞)を参照してください。

## ツリーバンクにないもの

モデルは学習コーパスにあるものしか知りません。そして、ツリーバンクのテキストは、モデルが実際に受け取るテキストとは違います。空白を入れて書く 15 の言語では、[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が一部の文を書き換え、ヘブライ語以外では別の文も足します:

```sh
litsea corpus augment -l english en_corpus.tsv en_augmented.tsv
```

既定では、同梱のモデルの学習に使った量で書き換えます。量はオプションで、どの文を選ぶかは `--seed` で変えられます。

### 句読点を語に付ける

UD Vietnamese-VTB のテキストはトークン化されていて、すべての句読点の両側に空白があります（`... 40 gia đình .`）。一方、実際の文章では句読点を隣の語に付けて書きます（`gia đình.`）。`-l vietnamese` では、文の 4 分の 1（`--punctuation`）を実際の文章の書き方に書き換えます: `,` `.` `:` `;` `?` `!` `...` `)` の前と `(` の後の空白を取り除き、ストレートの二重引用符は、1 行の中で開きと閉じが交互に現れるものとして、内側の空白を取り除きます（引用符の数が奇数の行は、引用符をそのまま残します）。issue #333 と[ベトナム語](../language-support/vietnamese.md#句読点)を参照してください。

### 組版のアポストロフィと空白（フランス語）

UD のフランス語のツリーバンクは、アポストロフィをすべて U+0027 で、空白をすべて U+0020 で書いています。一方、組版したフランス語は、アポストロフィに U+2019 を使い、`:` `;` `!` `?` `%` の前、ギユメの内側、数の中にノーブレークスペース（U+00A0 か U+202F）を入れます。`-l french` では、文の半分（`--typeset`）を、等しい確率で選んだ `curly`、`nbsp`、`nnbsp` のどれかのスタイルで書き換えます。`--style` を付けると、書き換える文をすべて 1 つのスタイルにします。`tight` は採点のためのスタイルで、`--style` で指定したときだけ使います。issue #437 と[フランス語](../language-support/french.md#組版)を参照してください。

### 組版の引用符とダッシュ（スペイン語）

`-l spanish` は、スペイン語で同じことをします。スペイン語のツリーバンクには、組版したテキストの記号がほとんど、またはまったくないためです: `"` をギユメか曲がった引用符で、空白の隣にあるハイフンをエムダッシュで、`...` を `…` で書き、`%` の前と数の桁の区切りに空白を入れます。スタイルは `curly`、`angle`、`thin` です。issue #474 と[スペイン語](../language-support/spanish.md#組版)を参照してください。

### 引用符とダッシュ（ロシア語）

`-l russian` も文の半分を書き換えます。ツリーバンクの引用符（UD Russian-GSD では、ほとんどがグレーブアクセント 2 つと `&#39;&#39;`）をギユメか `"` に、ほとんどが `--` のダッシュをエムダッシュかエンダッシュに、`...` を `…` にします。混ぜるスタイルは `angle`、`nbsp`、`straight` で、`curly` と `low` は採点のためのスタイルです。issue #467 と[ロシア語](../language-support/russian.md#組版)を参照してください。

### テキストそのもの、引用符とダッシュ（ドイツ語）

`-l german` は、まずすべての文を直します。UD German-GSD は `Paul-Löbe-Haus` を `Paul - Löbe - Haus` と書き、一部の文を日付の序数の後で 2 つに切っているためです（[ドイツ語](../language-support/german.md#ツリーバンクのテキスト)を参照）。その後、文の半分で記号を書き換えます: `"` を `„` と `“` か、`»` と `«` に、`--` をエンダッシュに、`...` を `…` にします。混ぜるスタイルは `low`、`nbsp`、`angle`、`straight` で、`swiss`（`«` と `»`）は採点のためのスタイルです。issue #439 と[ドイツ語](../language-support/german.md#組版)を参照してください。

### テキストそのもの、パーセント記号と付く語（インドネシア語）

`-l indonesian` も、まずすべての文を直します。UD Indonesian-GSD は `2008 - 2012`、`K - pop`、`95 %` のように空白を入れて書き、`Dr.` を 2 語にしているためです（[インドネシア語](../language-support/indonesian.md#ツリーバンクのテキスト)を参照）。その後、文の半分で `7,3 persen` を `7,3%` と書きます（スタイル `percent`）。ツリーバンクにパーセント記号が少ないためです。最後に、語に付く代名詞と助詞のうち、ニュースや百科事典にほとんど出てこないもののための文を足します（`--attached-words`）: `rumahnya`（彼の家）から `rumahku`（私の家）を、`dilihat`（見られる）から `kulihat`（私が見る）を作り、動詞の後に `lah` を付けます。issue #444 と[インドネシア語](../language-support/indonesian.md#空白なしで続く語)を参照してください。

### 範囲などの数（ヘブライ語）

`-l hebrew` は、まず、ツリーバンクが 1 語にしている数の範囲を、ほとんどの範囲と同じく 3 語に切ります（`1948`、`–`、`1954`）。続いて、単独で書かれた整数の 4 分の 1 を（`--numbers`）、小数（`7.3`）か、コンマと 3 桁を足した数（`7,315`）か、範囲に変えます。ツリーバンクには、中に記号のある数が 120 しかなく、直後に記号が続く数のほうが多いため、そのまま学習したモデルは、こうした数の最大 4% を途中で切りました。文は足しません。issue #442 と[ヘブライ語](../language-support/hebrew.md#数)を参照してください。

### パーセントなどの数（トルコ語）

`-l turkish` は、単独で書かれた整数の半分を、コンマの小数（`7,3`）、ピリオドと 3 桁を足した数（`7.315`）、パーセント記号を前に付けた数（`%7`）、時刻、範囲、日付のどれかに変えます。BOUN の train split にはコンマの小数が 1 つしかなく、この手順なしで学習したモデルは、Wikipedia のテキストにある小数の 38% を途中で切りました。この手順を加えると 7% です。issue #476 と[トルコ語](../language-support/turkish.md#略語順序数数)を参照してください。

### 記号の無い文章（ルーマニア語）

ルーマニア語は記号（ダイアクリティカルマーク）を付けずに打つことが多いため、`-l romanian` は、どの文も記号を外してもう一度加えます（`s-a făcut` を `s-a facut` に。`--without-diacritics`）。記号を外した UD Romanian-RRT の dev split で、タグ付き単語 F1 が 86.14% から 93.90% に上がりました。issue #466 と[ルーマニア語](../language-support/romanian.md#記号の無い文章)を参照してください。

ツリーバンクに少ない形の文も足します（`--attached-words`）。数字の順序数（`a 3-a`、`al 9-lea`）、文頭の `Și-a`、語の後の三点（`...`）、文の終わりの単位（`300 m.`）、`e-mail` です。[ルーマニア語](../language-support/romanian.md#略語順序数ピリオド)を参照してください。

### 引用符、アポストロフィ、文末（オランダ語）

オランダ語のツリーバンクには曲がった引用符とアポストロフィがないので、`-l dutch` は、書き換える所のある文の半分を書き換えます。`"` を “ ”、‘ ’、„ ”、または新聞の `,,` と `''` に、`'s avonds` を `’s avonds` か、ワープロが書く形の `‘s avonds` に、`10 procent` を `10%` にします。スタイルは `curly`、`single`、`low`、`comma` です。さらに、単位（`300 m.`）や短い名前（`World Cup.`）で終わる文と、コンマの前に大文字 1 字のある文（`Karel V,`）を足します（`--attached-words`）。[略語](#略語)のための文だけを足すと、短い語にはピリオドが付いたままになることを教えてしまうためです。issue #432 と[オランダ語](../language-support/dutch.md#略語と文末)を参照してください。

### 数、略語、記号の無い文章（チェコ語）

`-l czech` は、まず、UD Czech-CAC の目印の所に数、単位、イニシャルを書きます。このツリーバンクでは、数がすべて `#` になっているためです。`roce`（年）の後には年、月の前には序数、のように前後の語に合わせます。目印が何を表すか分からない文は除きます。続いて、書き換える所のある文の半分を、`low`、`nbsp`、`angle`、`single`、`curly` のスタイルに書き換えます。ツリーバンクにない形のための 5,040 文も足します。略語（`například` の所に `např.`）、敬称、単位、数字のある名前などです。最後に、どの文も、記号（ダイアクリティカルマーク）を外してもう一度加えます。UD Czech-PUD の学習データも合わせて、ニュースでのタグ付き単語 F1 が 93.59% から 95.62% に上がりました。issue #430 と[チェコ語](../language-support/czech.md#ツリーバンクにない数)を参照してください。

### 略語、代名詞、数（イタリア語）

用途を問わず使えるイタリア語のツリーバンクは小さく、略語、金額、命令形がほとんどありません。`-l italian` は、書き換える所のある文の 6 割を、`curly`、`angle`、`accents` のスタイルに書き換えます。`accents` は、`perché` を `perche'` と書く形です。整数の 4 割は、小数、桁を区切った数、範囲、分数、時刻のどれかに変えます（`--numbers`）。略語（`dott.`、`ecc.`、`S.p.A.`）のための文に加えて、`--attached-words` で、動詞の後の代名詞（`farlo`、`andarsene`、`Guardami`）、そう見えるだけで 1 語の語（`carne`）、金額、単位、複合語、文末のための文を足します。イタリア語版 Wikipedia で、名前の前の敬称にピリオドが残る割合は、これで 50.94% から 98.40% に上がり、品詞モデルが誤って切る語は、100 万語あたり 351 語から 68 語に減りました。issue #446 と[イタリア語](../language-support/italian.md#略語などのために加える文)を参照してください。

### 略語

空白の前のピリオドは、文の終わりのことも、略語の一部のこともあります。ところが、ツリーバンクにはよく使う敬称もほとんど出てきません。名前の前にある敬称は、UD English-EWT では `Mr.` が 46 回、`Mrs.` が 1 回で、`Prof.` は 1 回もありません。[1 行に複数の文](#1-行に複数の文)があるコーパスで学習したモデルは、その語が略語だと分かる例がコーパスにない限り、そうしたピリオドを文末とみなします。そこで、ヘブライ語とチェコ語を除く 12 の言語で、表にある略語ごとに文を足します。表にあるのは、英語、フランス語、スペイン語、ポルトガル語、ベトナム語、ロシア語、ドイツ語、インドネシア語、トルコ語、ルーマニア語、オランダ語、イタリア語の敬称、英語、フランス語、ポルトガル語、ドイツ語、インドネシア語、トルコ語、ルーマニア語、イタリア語のイニシャル（`J.`）、英語の `a.m.` と `p.m.`、ロシア語の地名・住所・通貨（`г.`、`ул.`、`руб.`）です。ドイツ語は序数の後にもピリオドを書くので（`am 3. Oktober`）、1 から 31 までの数、ローマ数字、`bzw.` や `ca.` のような語も表にあります。年の後の `n. Chr.` と `v. Chr.` も足します。トルコ語も同じで（`19. yüzyıl`、`II. Mehmed`、`vb.`）、`(d. 1923)` のように括弧の中で数の前に置くことの多い略語では、足す文の半分をその形で始めます。ルーマニア語の `(cca. 1500` も同じです。オランダ語の表には、数の前にだけ置く略語（`blz. 12`、`12 okt. 1990`）もあります。イタリア語の表も同じで（`n. 5`、`art. 3`）、語の後に置く略語（`ecc.`、`S.p.A.`）もあります。足す文のうち 10 文（`--abbreviations`）は、よく出てくる敬称のある文を写し、敬称と後ろの名前を置き換えたもので、半分は敬称から始まります。コーパスに略語と似た語があれば、さらに同じ数だけ、その語で終わる文を足します。`Prof.` なら `of` や `proof`、`TS.` なら `TV` です。モデルに見えるのはピリオドの前の 3 文字だけなので、敬称の文だけを足すと、`made of. She` のピリオドまで前の語に付いたままになりました。ロシア語、ドイツ語、トルコ語、イタリア語の既定は 10 文ではなく 20 文ずつで、ルーマニア語は 40 文ずつです。ロシア語の小文字 1 文字の略語（`г.`、`о.`）は、語の後ろにあるイニシャル（`Там был А. Иванов.`）と置き換えます。`г.` そのものは、年の後ろにあることが多いからです。学習はコーパスを順に読んで重みを平均するため、末尾にまとめて置いた文はほとんど効きません。そのため、足す文はコーパス全体に散らします。

### 文の終わりの短い名前

略語のための文には、ピリオドの残る短い語が多く出てきます。モデルに見えるのはピリオドの前の 3 文字だけなので、短い名前にもピリオドが付いたままになることを覚えてしまい、`We met Ed. They left.` の `Ed.` は 1 語でした。そこで、英語、スペイン語、ポルトガル語、ドイツ語、インドネシア語の `litsea corpus augment` は、2 文字か 3 文字の名前で終わる文を足します（`--short-names`）。既定は 600 文で、英語は 300 文、ドイツ語は 1,200 文です。ドイツ語は名詞も大文字で始まるので、名詞も名前に数えます。足す文は、コーパスの文をそうした名前の後で切ったものです。ツリーバンクには、`Jr` や `Rt` のようにピリオドの無い形で書かれた略語があるため、略語の表にある語、コーパスにピリオドの付いた形もある語、母音の無い語は、名前として使いません。`Ex-Minister` の `Ex` のような、複合語の前半も使いません。

次の表は、Wikipedia で 2 文字か 3 文字の名前で終わる段落の後ろに別の文をつなぎ、ピリオドが切れた割合を、この文を足す前と足した後で比べたものです。設定を選ぶのに使っていないテキストで測った、8 つのシードの平均です（issue #536）:

| 言語 | 箇所 | 分割モデル | 品詞モデル |
|------|-----:|-----------:|-----------:|
| 英語 | 359 | 93.1% → 95.0% | 95.8% → 97.1% |
| スペイン語 | 450 | 92.1% → 94.9% | 93.2% → 96.3% |
| ポルトガル語 | 271 | 72.8% → 80.6% | 72.6% → 80.7% |
| ドイツ語 | 320 | 84.6% → 96.2% | 85.3% → 97.0% |
| インドネシア語 | 229 | 89.4% → 95.8% | 89.4% → 95.1% |

同じテキストで、表にある略語が 1 語のまま残る割合は、英語では 0.2 ポイント（分割モデル）と 0.1 ポイント（品詞モデル）下がり、ほかの言語では 0.2 から 2.6 ポイント上がりました。イニシャルの割合は、英語で最大 0.6 ポイント、スペイン語で最大 0.3 ポイント下がり、ほかの 3 言語では最大 0.2 ポイント上がりました。

短い名前で終わる文は、同じ終わり方をする略語とは逆のことを教えます。そこで、Wikipedia に出てくる略語のうち、一部のシードだけでもピリオドが切れやすくなったものを、表に足しました。ドイツ語の `Dt.` や、スペイン語とポルトガル語の `Vs.` のように、まれなものは足していません:

| 言語 | 表に足した略語 |
|------|----------------|
| 英語 | `Inc.`、`Mar.` |
| スペイン語 | `Av.`、`Mr.`、`Mrs.`、`Ms.`、`Bs.`、`Co.`、`Cap.`、`Fr.`、`Lt.`、`Sgt.`、`Vol.` |
| ポルトガル語 | `Av.`、`Mr.`、`Co.`、`séc.`、`Vol.`、`vol.` |
| ドイツ語 | `Ca.`、`No.`、`vs.`、`Jr.`、`Sr.`、`Sg.`、`Mrs.`、`Ms.`、`Lt.`、`Joh.`、`Th.`、`Fa.`、`Jan.`、`Az.`、`Vol.` |
| インドネシア語 | `Bp.`、`Bpk.`、`Dg.`、`Kel.`、`Tk.`、`Ch.`、`Fr.`、`Vol.` |

`Vol.`、`vol.`、`Mar.`、`Jan.`、`Az.` のための文では、これらを数の前にだけ置きます。`Vol.` を名前の前に置くと、スペイン語とポルトガル語のモデルで、`Sol.` のピリオドが付いたままになりやすくなりました。ドイツ語には、年の後に `n. Chr.` と `v. Chr.` を置いた文も 20 ずつ足しています。これだけを足すと 1 文字の単位の後の文末（`28 m.`）が切れにくくなるので、そうした単位で終わる文も同じ数だけ足します。

略語のための文を足すほかの言語には、短い名前の文を足しません。フランス語、ロシア語、ルーマニア語、ベトナム語のモデルは、足さなくてもこうした箇所の 96% 以上を切り、トルコ語では、短い名前で終わる段落が試料に 4 つしかないためです。オランダ語のコーパスには、もともと入っています（[上](#引用符アポストロフィ文末オランダ語)を参照）。チェコ語では、ピリオドは必ず独立した語です。後から加えたイタリア語（issue #446）のモデルは、300 文を足して学習しています。

## 1 行に複数の文

ツリーバンクのコーパスは 1 行 1 文なので、文末のピリオドはほとんどが行の終わりに
あり、空白の前のピリオドはほとんどが略語のもの（`Mrs.`）です。そのまま学習した
モデルは、行の途中にある文末のピリオドを前の語に付けたままにします
（`I went home. She stayed.` の `home.`）。[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join)
は、無作為に選んだ 4 分の 1 の文（`--fraction`）を、前の文が文末の記号（`.` `?`
`!` `…` とその全角の形、`؟`、`।`。後ろに閉じ引用符や閉じ括弧があってもよい）で終わるとき、
空白を挟んで前の文と同じ行につなぎます。`--max-sentences` は 1 行の文の数を
制限します。最後に実行してください:

```sh
litsea corpus join en_augmented.tsv en_joined.tsv
```

韓国語、英語、ベトナム語、フランス語、スペイン語のモデルは、こうしてつないだ
コーパスで学習しています（issue #501）。韓国語以外は[略語](#略語)のための文も
足しています（英語とスペイン語には、issue #536 から、[短い名前](#文の終わりの短い名前)で終わる文も
足しています）。
後から加えたポルトガル語（issue #465）、ロシア語（issue #467）、ドイツ語（issue #439）、
インドネシア語（issue #444）、トルコ語（issue #476）、ルーマニア語（issue #466）、
オランダ語（issue #432）、チェコ語（issue #430）、イタリア語（issue #446）のモデルも、こうしたコーパスで学習しています。
下の数字には含まれていません
（[ポルトガル語](../language-support/portuguese.md#略語)、
[ロシア語](../language-support/russian.md#略語)、
[ドイツ語](../language-support/german.md#略語と序数)、
[インドネシア語](../language-support/indonesian.md#略語)、
[トルコ語](../language-support/turkish.md#略語順序数数)、
[ルーマニア語](../language-support/romanian.md#略語順序数ピリオド)、
[オランダ語](../language-support/dutch.md#略語と文末)、
[チェコ語](../language-support/czech.md#略語などのために加える文)、
[イタリア語](../language-support/italian.md#略語などのために加える文)を参照）。
ペルシア語（issue #463）、ヘブライ語（issue #442）、ヒンディー語（issue #539）、アラビア語（issue #540）、アフリカーンス語（issue #422）、マラーティー語（issue #455）のモデルのコーパスは、一部の文をつないでいますが、文は
足していません。
ポーランド語（issue #464）のモデルのコーパスは、文を足していますが、1 行がもともと段落なので、つないでいません。

次の表は、この 2 つの手順を使わない場合と使った場合（韓国語は文をつなぐだけ）の、
分割モデルの test 分割での単語 F1 で、issue #501 で測った値です。同梱モデルはその後に
学習し直しており（issue #504）、そのスコアは
[事前学習済みモデル](../pre-trained-models.md#モデルカタログ)にあります。
「つないだ行」は、同じ test 分割を 1 行に
最大 5 文までつないだもの（`--fraction 1 --max-sentences 5`）です。最後の 2 列は、
そこで空白の前にある文末のピリオドのうち、前の語から切れたものの数です:

| test 分割 | 1 行 1 文: 使わない | 使う | つないだ行: 使わない | 使う | 切れたピリオド: 使わない | 使う |
|-----------|------:|------:|------:|------:|------:|------:|
| 英語、EWT | 98.59% | 98.55% | 94.54% | 98.51% | 965 個のうち 303 | 958 |
| 韓国語、GSD | 99.91% | 99.88% | 99.82% | 99.88% | 620 個のうち 615 | 620 |
| ベトナム語、VTB（つないだ行では句読点を語に付ける） | 91.07% | 90.88% | 90.42% | 90.83% | 563 個のうち 513 | 561 |
| フランス語、GSD | 99.77% | 99.77% | 97.79% | 99.76% | 285 個のうち 157 | 285 |
| スペイン語、GSD | 99.81% | 99.81% | 99.03% | 99.80% | 320 個のうち 259 | 319 |

1 行 1 文では、10 本のモデルの点のうち 5 つが、標準誤差（SE）を超えて下がりました。
単語 F1 で、`korean.model`（0.03 ポイント、SE 0.03）、`korean_pos.model`（0.04、
SE 0.03）、ParisStories での `french_pos.model`（0.06、SE 0.05）、UD Spanish-PUD での
`spanish.model`（0.09、SE 0.03）、`vietnamese_pos.model`（0.39、SE 0.26）です。
タグ付き単語 F1 で標準誤差を超えて下がったものはありません。

つなぐ確率は、敬称を足す前に dev 分割で選びました。英語では、10% から 90% までの点の
差は標準誤差の 2 倍ほどに収まりました（1 行 1 文で 98.65%〜98.79%）。比べた 3 つの
言語（英語、フランス語、スペイン語）のすべてでピリオドの 99% 以上を切る確率のうち、
コーパスを変える量が最も少ないのが 25% でした。モデルが読む特徴量の種類は変わらず、
ベンチマークのコーパスを分割する命令数の増加は最大で 1.0% です。

敬称を足さないと、`Prof.`、`Capt.`、`Sra.`、`Mme.` は名前の前でピリオドが切れました。
足した後も、次の 2 つの制限が残ります:

- 表になく、学習コーパスで大文字の語の前にほとんど出てこない略語は、そこで
  ピリオドが切れることがあります。英語の `Bros.`（`Warner Bros. Pictures`）、`Ave.`、
  `Jan.`、ベトナム語のイニシャル（`N. V. Linh`）、スペイン語の `a. C.` と `Srta.`、
  ポルトガル語の `Srta.`、`dra.`、`Ltda.`、ロシア語の `стр.` と `тел.`、ドイツ語の `Art.`、インドネシア語の `hlm.` がその例です。`Srta.` は、最後の 3 文字が
  `puerta.` や `aberta.` と同じなので、表に入れていません。スペイン語のモデルの学習に使っていないツリーバンクの PUD は `a. C.` と
  空白を入れて書くため、点が下がりました。そうした略語を登録したユーザー辞書
  （[`--user-words`](../litsea-cli/segment.md#ユーザー辞書--user-words)）を使えば、
  1 語のまま残ります。
- 文末のピリオドが、語に付いたまま残ることがあります。イニシャルに見える大文字 1 字の
  後（`vitamin C. It helped.`、`It was plan B. They left.`）と、敬称と同じ終わり方をする、
  あまり出てこない語の後（`Capt.` に似た `Hard to adapt. She left.`）と、一部の
  名前の後（ポルトガル語の `Sol.` と `Pop.`）です。

文末の記号の後に空白を置かない言語では不要です。日本語、中国語、タイ語、古典中国語の
分割モデルでは、dev 分割の文をつないでも、単語 F1 の変化は最大で 0.13 ポイントでした。

## 1行1段落

`litsea corpus convert` に `--paragraphs` を付けると、1行1文ではなく1行1段落で書き出します。段落は CoNLL-U ファイルの `# newpar` か `# newdoc` コメントで始まり、文と文は、テキストでその間にある空白でつなぎます。

このフラグは、文がモデルの実際の入力よりずっと短いツリーバンクのためのものです。UD Classical_Chinese-Kyoto の文は平均 5.21 文字、段落は平均 96.70 文字（train split）なので、同梱の古典中国語のモデルは、文の後に段落をつないだコーパスで学習しています（issue #334。[古典中国語](../language-support/classical-chinese.md#文と段落)を参照）:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l lzh -o /tmp)
litsea corpus convert "$conllu_file" lzh_sentences.tsv
litsea corpus convert --paragraphs "$conllu_file" lzh_paragraphs.tsv
litsea train -l classical_chinese --epochs 20 lzh_sentences.tsv lzh_paragraphs.tsv my.model
```

## test 分割しかないツリーバンク

UD Cantonese-HK には test 分割しかない（1,004 文、13,918 語）ため、
`download_udtreebank.sh -l yue` は test のファイルのパスを出力します。同梱の
広東語のモデルは、このツリーバンク全体を 5 回繰り返した後に UD Chinese-GSD の
train 分割を続けたもので学習しています。GSD を加えると、学習から除いた文書での
単語 F1 は 5.11 ポイント上がりました（issue #382。[広東語](../language-support/cantonese.md#学習データ)を参照）:

```sh
hk=$(bash scripts/corpus/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
litsea corpus convert --format space "$hk" "$hk" "$hk" "$hk" "$hk" "$gsd" yue_corpus.txt
```

## UD ツリーバンクではないデータセット

ラオ語のモデルは [HVULao_NLP](https://github.com/HaHVU/HVULao_NLP)（issue #388）で
学習しています。このデータセットは、10,000 文の学習用の分割と 1,000 文の test 分割を
持ち、それぞれを生の文、分割した文、タグ付きの文として別々のファイルで、独自の
28 個のタグとともに提供しています。`scripts/corpus/download_hvulao.sh` は同梱のモデルを
作った commit を取得し、`scripts/corpus/corpus_hvulao.py` は空白保持 TSV コーパスを
書き出します（`--pos` を付けると、タグを UPOS に対応付けた `word/POS` の形）:

```sh
hvu=$(bash scripts/corpus/download_hvulao.sh -o /tmp)
scripts/corpus/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
scripts/corpus/corpus_hvulao.py --split test "$hvu" lao_test.tsv
```

スクリプトは、分割した各文をその生の文と組にし、生のテキストの空白を写します。
生の文が見つからない文（学習用の分割で 27 文）は除き、書き出した文の数を標準
エラー出力に報告します。[ラオ語](../language-support/lao.md#学習コーパス)を参照
してください。

古典チベット語のモデルは
[classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus)
（issue #416）で学習しています。UPOS タグの付いた 4 つのテキストを CoNLL-U で
収めたものです。CoNLL-U のファイルにはテキストの空白が欠けているため、
`scripts/corpus/corpus_tibetan.py` が、同じリポジトリの生のテキストから空白を写します。
`scripts/corpus/download_tibetan.sh` は、同梱のモデルを作った commit を取得します:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o /tmp)
scripts/corpus/corpus_tibetan.py "$tib" tibetan_corpus.tsv
scripts/corpus/corpus_tibetan.py --pos "$tib" tibetan_corpus_pos.tsv
```

コーパスは各テキストを 2 回含みます: shad の後の空白で切ったものと、ページ全体
です。`--part head` と `--part tail` は各テキストの最初の 5 分の 4 と最後の 5 分の 1 の
ページを、`--lines units` と `--lines pages` は 2 つの形の片方を、`--text` は 1 つの
テキストだけを書き出します。
[古典チベット語](../language-support/classical-tibetan.md#学習コーパス)を参照して
ください。

ヒンディー語のモデルは、小さなツリーバンクと、言語モデルで品詞を付けたヒンディー語版 Wikipedia の
文で学習しています（issue #539）。この文はリポジトリの `resources/train/hindi_wikipedia.tsv` に
あるので、学習に必要なほかのデータはツリーバンクだけです。このファイルは
`scripts/corpus/corpus_hindi.py` で作りました。
[ヒンディー語](../language-support/hindi.md#品詞を付けた-wikipedia-の文)を参照してください。

アラビア語のモデルも同じ方法で学習しています（issue #540）。使う文は `resources/train/arabic_wikipedia.tsv` と
`arabic_tatoeba.tsv` で、品詞だけでなく語の切り方も言語モデルで付けました。`scripts/corpus/corpus_arabic.py` で
作りました。[アラビア語](../language-support/arabic.md#品詞を付けた文)を参照してください。

アフリカーンス語のモデルも同じ方法で学習しています（issue #422）。使う文は `resources/train/afrikaans_wikipedia.tsv` と
`afrikaans_tatoeba.tsv` です。ここでは、言語モデルの学習に、リポジトリに置いていない 2 つ目のコーパスも使いました。
`scripts/corpus/corpus_afrikaans.py` で作りました。[アフリカーンス語](../language-support/afrikaans.md#品詞を付けた文)を参照してください。

マラーティー語のモデルは、2 つのツリーバンクと、`resources/train/marathi_wikipedia.tsv`、`marathi_tatoeba.tsv` で学習しています
（issue #455）。この 2 つのファイルは `scripts/corpus/corpus_marathi.py` で作りました。
[マラーティー語](../language-support/marathi.md#品詞を付けた文)を参照してください。

ポーランド語のモデルは、[NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP) で学習しています（issue #464）。独自の体系の品詞を人手で
付けたコーパスです。`scripts/corpus/corpus_nkjp.py` が、品詞を UD のものに変え、空白の抜けた段落と連絡先のある段落を除きます。
20 テキストにつき 1 つは、`--test` のファイルに入ります:

```sh
nkjp=$(bash scripts/corpus/download_nkjp.sh -o /tmp)
python3 scripts/corpus/corpus_nkjp.py --test polish_test.tsv "$nkjp" polish_corpus.tsv
```

[ポーランド語](../language-support/polish.md#品詞)を参照してください。

## Wikipedia ダンプからのコーパス作成

大規模な学習データが必要な場合、Wikipedia の全文ダンプから `scripts/corpus/corpus_wikidump.sh` を使ってコーパスを作成できます。このスクリプトは [wicket](https://github.com/mosuka/wicket) でプレーンテキストを抽出し、文章のみをフィルタリングした後、[lindera](https://github.com/lindera/lindera) でトークナイズします。

### 使い方

ダンプは `scripts/corpus/download_wikidump.sh` でダウンロードできます（`-l lang`: `ja`、`ko`、`zh`。デフォルトは `ja` で、`LANG_CODE` が設定されていればその値。`-o output_dir`: デフォルトはカレントディレクトリ）。このスクリプトは `dumps.wikimedia.org` から `<lang>wiki-latest-pages-articles.xml.bz2` を保存し、そのファイルが既にあればダウンロードを省略して、ファイルのパスを出力します:

```sh
dump_file=$(bash scripts/corpus/download_wikidump.sh -l ja -o /tmp)
bash scripts/corpus/corpus_wikidump.sh "$dump_file" corpus_ja.txt
```

手元にあるダンプファイルを渡すこともできます:

```sh
# 日本語（デフォルト）
bash scripts/corpus/corpus_wikidump.sh jawiki-latest-pages-articles.xml.bz2 corpus_ja.txt

# 韓国語
bash scripts/corpus/corpus_wikidump.sh -l ko kowiki-latest-pages-articles.xml.bz2 corpus_ko.txt

# 中国語
bash scripts/corpus/corpus_wikidump.sh -l zh zhwiki-latest-pages-articles.xml.bz2 corpus_zh.txt
```

### オプション

| オプション | 説明 | デフォルト |
|--------|-------------|---------|
| `-l lang` | 言語コード: `ja`, `ko`, `zh` | `ja` |
| `-n max_lines` | 処理する最大文数（0 = 無制限） | `100000` |

このスクリプトには、`wicket`、`shuf`、bash 4 以降と、言語の辞書（下の表）を埋め込んだ `lindera` が `PATH` 上に必要です。`cargo install lindera-cli` だけでは辞書が埋め込まれないため、`ja` なら `--features embed-unidic`、`ko` なら `embed-ko-dic`、`zh` なら `embed-cc-cedict` を付けてインストールしてください。wicket の出力ファイルは、フィルタと `-n` の上限を適用する前にランダムな順序（`shuf`）で連結されます。そのため上限を付けたコーパスはダンプからのランダムな抽出になり、実行のたびに変わります。

### 文章フィルタリング

スクリプトは以下の2つのフィルタを適用し、整形された文章のみを抽出します:

1. **文末記号** -- 行が `。`、`.`、`!`、`?` で終わる必要があります。これにより、セクション見出し（例: 「参考文献」）、箇条書き項目、メタデータが除外されます。
2. **最小文字数** -- 行は20文字以上である必要があります。長さは `awk` の `length` で測ります: マルチバイト対応の awk（UTF-8 ロケールの gawk など）では文字数ですが、マルチバイトに対応していない awk ではバイト数になり、20 バイトは CJK の文字でおよそ 7 文字です。これにより、短い断片や孤立したラベルが除外されます。

### トークナイザー辞書

| 言語 | 辞書 | トークンフィルタ |
|----------|------------|-------------|
| 日本語 (`ja`) | `embedded://unidic` | `japanese_compound_word`（数詞複合語） |
| 韓国語 (`ko`) | `embedded://ko-dic` | なし |
| 中国語 (`zh`) | `embedded://cc-cedict` | なし |

## コーパスサイズのガイドライン

推奨されるコーパスサイズは用途によって異なります:

| サイズ（文数） | 用途 |
|------------------------|----------|
| ~10,000 | プロトタイピングや動作確認の最小限 |
| 50,000 -- 100,000 | モデル学習の実用的な範囲 |
| 100,000 -- 500,000 | 高品質でロバストなモデル |
| 無制限 | 最大精度を目指す場合は全量使用 |

`corpus_wikidump.sh` のデフォルト `max_lines=100000` は、実用〜高品質の範囲を想定しています。

## コーパスの品質に関するヒント

- **多様性** -- さまざまな分野のテキストを含める（ニュース、文学、ウェブなど）
- **データ量** -- 推奨サイズは[コーパスサイズのガイドライン](#コーパスサイズのガイドライン)を参照
- **一貫性** -- コーパス全体で一貫したトークン化を確保する
- **重複排除** -- 偏りを避けるために重複文を除去する
- **クリーニング** -- HTML タグ、特殊なフォーマット、非テキストコンテンツを除去する
