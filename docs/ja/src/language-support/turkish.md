# トルコ語

Litsea は、トルコ語（Türkçe）の単語分割と品詞推定に対応しています。モデルは、Universal Dependencies
r2.19 の 4 つのツリーバンクで学習しています（issue #476）。言語は `Language::Turkish` で、名前は `turkish`、
ISO 639-1 のコードでは `tr` です。

トルコ語は語の間に空白を入れて書き、語尾のほとんどは語の一部です: `evlerimizde`（私たちの家々で）は 1 語
です。ただし、「〜である」にあたる語（コピュラ）の活用形と、`evdeki`（家にあるもの）の `ki` は、それだけで
1 語で、前の語に続けて書きます: `güzeldi`（美しかった）は `güzel` と `di` です。同じ文字で終わる語はほかにも
多く、どこで語になるかはモデルが判定します。

| ツリーバンク | テキスト | 使う部分 | 文 | 語 |
|--------------|----------|----------|---:|---:|
| UD Turkish-BOUN | ニュース、伝記、随筆、雑誌、説明書 | train split | 7,803 | 99,589 |
| UD Turkish-Tourism | ホテルとレストランの、利用者による口コミ | train split | 15,422 | 77,278 |
| UD Turkish-FrameNet | トルコ語の話者が作った例文 | すべての split | 2,696 | 19,397 |
| UD Turkish-PUD | ほかの言語から翻訳したニュース | ニュース（`sent_id` が `n` で始まる文） | 500 | 8,212 |

数は、語の切り方を[1 つに揃えた](#切り方を揃える)後のものです。

## 何を 1 語とするか

- 名詞、形容詞、`var`、`yok` に続く**コピュラ**は 1 語です: `güzel` と `di`（美しかった）、`başarılı` と `ydı`
  （成功だった）、`yok` と `muş`（なかったそうだ）、`memnun` と `um`（私は満足だ）。名詞として使う動詞の後でも
  同じです: `yapmak` と `tır`（することである）。ただし `yoksa`（さもないと）、`öyleyse`（それなら）、
  `nedense`（なぜか）、`neredeyse`（ほとんど）は 1 語です。
- **動詞**の時制の後では、コピュラも語尾です: `geliyordu`（来ていた）、`gelirken`（来るときに）、`olsaydı`
  （もしそうだったら）、`gelmiştir`（来た）。否定と疑問の語に付くものも同じです: `değildi`（〜ではなかった）、
  `mıydı`（〜だったか）。
- **期間**の後の `-dır` は、「〜の間」を表す語尾です: `yıllardır`（何年も）。
- 場所・時・持ち主に続く **`ki`** は、自分の語尾も含めて 1 語です: `evde` と `ki`（家にあるもの）、`önce` と
  `ki`（前の）、`evde` と `kiler`（家にいる人たち）。`öteki`（ほかの）と `çünkü`（なぜなら）は 1 語です。
- **それ以外の語尾**は、語の中に残ります: `evlerimizde`、`yapamadım`。アポストロフィの後の語尾も同じです:
  `Türkiye'nin`、`1453'te`。
- **`de`**・**`da`**（〜も）と疑問の **`mi`** は、空白を入れて書くので、それぞれ 1 語です: `sen de`、`geldi mi`。
- **順序数**と**略語**は、ピリオドも含めて 1 語です: `19. yüzyıl`、`II. Mehmed`、`Dr. Ali`、`vb.`
- **数**は、区切りの記号、パーセント記号、語尾も含めて 1 語です: `1,5`、`1.250`、`%50`、`%50'si`。
- **ハイフン**と範囲の記号は、それだけで 1 語です: `İstanbul`、`-`、`Ankara`、また `1939`、`-`、`1945`。

## 切り方を揃える

上の最初の 3 つは、ツリーバンクによって切り方が違います。UD Turkish-BOUN の中でも、同じ形を train split では
切り、ほかの split ではほとんど切っていません:

| 形 | train split で切る割合 | dev split | test split |
|----|-----------------------:|----------:|-----------:|
| 動詞の後の `-ken`（`gelirken`） | 86% | 14% | 11% |
| 動詞の後の `-sa`（`olsa`） | 84% | 18% | 0% |
| `-ki`（`evdeki`） | 91% | 56% | 40% |

UD Turkish-FrameNet と UD Turkish-Tourism はどれも切らず、`güzeldi` は 1 語です。そこで `litsea corpus convert`
に `-l turkish` を付けると、すべてを[上のとおり](#何を-1-語とするか)に切ります。コピュラについては、Universal
Dependencies のトルコ語のガイドラインと UD Turkish-PUD も、この切り方です。

綴りだけでは形を区別できません。`fiyatı`（その値段）は、コピュラの付いた名詞と同じ終わり方をします。この
コマンドは、CoNLL-U ファイルにある語の素性（feature）を読んで区別します。素性はコーパスには残らないので、後の
手順ではなく、ここで行います。ほかに、次のことも行います:

- ツリーバンクが記号のところで切った順序数・略語・数をつなぎ、ハイフンのある複合語を切る
- FrameNet と Tourism では記号の前後に空白があるので、記号を語に付ける
- `de`、`ki`、`ise`、`olarak`、`var`、`yok` の品詞を、BOUN でいちばん多いものに揃える
- `gibiydi` のように、ツリーバンクが分析していない語や、別の語の分析が付いている語のある文を除く（Tourism の
  51 文、FrameNet の 2 文）

字と字の間の境界は、BOUN の train split で 1,675 が消えて 506 が増え、Tourism で 6,677、FrameNet で 190 が
増えます。

BOUN だけで学習した 2 つの分割モデルを、dev split の 979 文で比べると、違いが分かります:

| 学習に使ったもの | 単語 F1、揃えた正解 | 単語 F1、公開されたままの正解 |
|------------------|--------------------:|------------------------------:|
| 公開されたままの train split | 96.13% | 96.64% |
| **切り方を揃えた train split** | 99.19% | 97.23% |

## 続けて書く語

学習データでは、空白か記号で区切られた文字と数字の列 161,758 のうち、8,761 が 2 語以上です。前の語に続けて
書かれているのは、次のものです:

| 語尾 | 箇所 | 多いもの |
|------|-----:|----------|
| `-dı`、`-ydı`（〜だった） | 6,910 | `güzel`+`di`、`iyi`+`ydi`、`yok`+`tu` |
| `-ki`（〜にあるもの、〜の） | 796 | `arasında`+`ki`、`önce`+`ki`、`bugün`+`kü` |
| `-dır`（〜である） | 603 | `var`+`dır`、`yok`+`tur`、`önemli`+`dir` |
| `-ım`、`-sın`、`-ız`（私は〜だ、など） | 258 | `memnun`+`um`、`memnun`+`uz`、`kararsız`+`ım` |
| `-sa`、`-ysa`（〜なら） | 66 | `var`+`sa`、`yok`+`sa`、`öyle`+`yse` |
| `-mış`、`-ymış`（〜だそうだ） | 53 | `var`+`mış`、`yeri`+`ymiş` |
| `-ken`、`-yken`（〜のとき） | 34 | `yok`+`ken`、`çocuk`+`ken` |

最初の行のほとんどは、Tourism の口コミのものです。

### 知っている語

`di` が語かどうかは、その前が何かで決まります: `güzeldi` は `güzel` と `di` ですが、`geldi`（来た）は 1 語です。
多くの言語のテンプレートが読むのは、すき間の前後の 3 文字ずつです。ヘブライ語のために作った `KW1` と `KW2` は、
文字列の部分が学習データの語かどうかを調べます。語はモデルが持っていて、`turkish.model` の 40,412 語は
[モデルファイル](../advanced/model-file-format.md)の `[words]` セクションにあり、`turkish_pos.model` は
語彙表を使います（[特徴量抽出](../algorithm/feature-extraction.md#言語固有の特徴量)を参照）。

[取り分けた文](#設定の選び方)では、この 2 つのテンプレートで、字と字の間の境界のうちモデルが見つける割合が、
UD Turkish-BOUN で 81% から 85% に、UD Turkish-PUD のニュースで 85% から 90% に、学習データに入っていない
UD Turkish-Kenet で 72% から 78% に上がりました。

### 残る誤り

- 学習データにない語の後では、コピュラが切れずに残ることが多くあります: `Burası bir manastırdır.`
  （ここは修道院である）の `manastırdır` は、1 語のままです。
- 動詞の形には、コピュラの付いた名詞に見えるものがあります: `almaktaydı`（買っていた）は `almakta` と `ydı` に
  切れます。
- 名詞の後では、人称の語尾が持ち主を表すこともあります。`öğretmenim` は「私の先生」とも「私は先生だ」とも
  読め、`Ben öğretmenim.`（私は先生だ）では 1 語のままです。
- `Hanım'dı` のような、アポストロフィの後のコピュラは切れません。
- `vardı` は、ほとんどが `var` と `dı`（あった）なので、1 語の `vardı`（着いた）も同じように切れます:
  `Eve vardı.`（家に着いた）も、`Evde su vardı.`（家に水があった）と同じく `var` と `dı` になります。
- コピュラが付くと動詞に見える形容詞は、学習データで切れていても、1 語のままになります: `Hava sıcaktı.`（暑かった）の
  `sıcaktı` は `olacaktı`（〜だろう）と、`Merkeze yakındı.`（中心街に近かった）の `yakındı` は `bulundu`
  （見つかった）と、終わりの形が同じです。
- 間の空白が失われた 2 語は、後の語が大文字で始まると、1 語のままになります: `vererekTürkiye`。以前のモデルは
  ほとんどを切っていましたが、ずっと多く現れる `PlayStation` のような名前も切っていました（issue #599。
  [語の途中の大文字](overview.md#語の途中の大文字)を参照）。

## 引用符とアポストロフィ

ツリーバンクは、名前の語尾の前のアポストロフィ（`Ankara'da`）と引用符を、ほとんど ASCII で書いています。ほかの
テキストには、曲がったもの（`Ankara’da`、`“Evet”`）もあります。セグメンターはどちらも ASCII のものとして読み、
語はテキストにある記号のまま返します。この処理がないと、曲がった記号で書いた取り分けた文の単語 F1 は、
0.2〜0.4 ポイント低くなりました。

## 略語、順序数、数

トルコ語では、順序数の後にピリオドを、小数の前にコンマを、桁の区切りにピリオドを、数の前にパーセント記号を
書きます。ツリーバンクには、どれもわずかしかありません。UD Turkish-BOUN の train split にあるパーセントは 6 つ、
コンマの小数は 1 つで、順序数はほとんどが小文字の語の前にあります。そのため、1 行に複数の文があるコーパスで
学習したモデルは、`Prof.` のピリオドを文の終わりとみなします。`litsea corpus augment -l turkish` は、足りないものを
BOUN のコーパスだけに足します:

- 表にある略語ごとに 20 文。文の終わりを示す文も合わせて 4,920 文です。順序数（`1.`、`II.`）、イニシャル（`A.`）、
  敬称（`Prof.`、`Doç.`）、単位（`km.`）、会社（`A.Ş.`）、`vb.`（など）、`örn.`（たとえば）、`bkz.`（参照）と
  いった語があります。`d.`（生まれ）、`ö.`（没）、`M.Ö.`（紀元前）などは、半分を、括弧の中で数の前に置きます:
  `(d. 1923)`。
- 単独で書かれた整数の半分にあたる 322 個を、別の形に変えます（`--numbers`）。小数（`7,3`）、桁区切りのある数
  （`7.315`）、パーセント（`%7`、`%7,3`。括弧に入れることもある）、時刻（`7:31`、`7.31`）、範囲（`7-9`）です。
  4 桁の数はほとんどが年なので、範囲か日付（`12.05.1923`）にします。

次の表は、トルコ語版 Wikipedia の段落で正しく切れた割合です。「なし」は、コーパスを
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) でつなぐだけにした分割モデルです。どちらも、無作為な
選択の 3 つのシードの平均です。種類ごとに最大 200 か所を、3 回読みました:

| 箇所 | なし | あり |
|------|-----:|-----:|
| 小文字の語の前の順序数: `19. yüzyıl` | 86.4% | 98.9% |
| 大文字の前の順序数: `1. Dünya Savaşı` | 21.9% | 92.9% |
| ローマ数字の順序数: `II. Mehmed` | 7.8% | 99.6% |
| イニシャル: `A. Kaya` | 2.8% | 93.4% |
| `M.Ö.`、`A.Ş.`、`T.C.` | 30.4% | 98.1% |
| `Prof.`、`örn.`、`bkz.`、`km.` | 0.3% | 100.0% |
| `vb.` | 23.7% | 100.0% |
| `(d. 1923)` | 5.8% | 100.0% |
| コンマの小数: `1,5` | 66.4% | 92.3% |
| パーセント: `%50` | 76.3% | 99.2% |
| 行の途中の文末 | 100.0% | 100.0% |

[取り分けた文](#設定の選び方)には、こうした形がわずかしかありません。「あり」のモデルの単語 F1 は、
UD Turkish-BOUN で 0.03 ポイント、UD Turkish-Kenet で 0.05 ポイント低く、UD Turkish-PUD のニュースで
0.01 ポイント高くなりました（3 つのシードの平均）。

## 文字タイプ

トルコ語は、フランス語の 7 つのコード（`latin_char_type_id`）を使います。点のある i と点のない ı は、大文字か
小文字かで分類する文字で、`ç`、`ğ`、`ö`、`ş`、`ü` と、曲折アクセントの付いた文字も同じです。英語の文字タイプを
使っても、語尾の形を決める母音に専用のコードを作っても、取り分けた文でのスコアの差はばらつきより小さいもの
でした。

## ユーザー辞書

[ユーザー辞書](../litsea-cli/segment.md#ユーザー辞書--user-words)の語が 1 語になるのは、英語と同じく、空白か
記号で区切られた文字列の全体と一致するときです。登録した語は `KW1` と `KW2` の知っている語にも加わるので、
その後のコピュラが見つかりやすくなりますが、いつも見つかるわけではありません。`turkish_pos.model` は、
`Bu bir podcastti.`（これはポッドキャストだった）の `podcastti` を、`podcast` を登録したときだけ `podcast` と `ti`
に切ります。一方、`Bu bir vlogdu.` の `vlogdu` は、`vlog` を登録しても、どちらのモデルでも 1 語のままです。

名前の語尾の前のアポストロフィは記号なので、登録した名前は語尾から切り離されます。`Litsea'nin`（Litsea の）は、
モデルだけならツリーバンクと同じく 1 語ですが、登録すると `Litsea` と `'nin` になります。BOUN の取り分けた文で、
学習データにない名前 346 個を登録すると、146 か所でこうなり、単語 F1 は 99.15% から 97.42% に下がりました。名前を
語尾なしで見つけたいときに登録するか、語尾の付いた形も登録してください。一致するもののうち、いちばん長いものを
使います。

## 設定の選び方

設定は、モデルの学習に使っていない 3 つの文の組で選びました。どれも、学習データと同じく切り方を揃えてあります:

- UD Turkish-BOUN の dev split: 979 文、12,220 語、字と字の間の境界 187
- UD Turkish-PUD のニュースの半分: 250 文、4,186 語、同じ境界 72。残りの半分は、選択のときの学習データに
  入れました。同梱のモデルは、両方で学習しています
- UD Turkish-Kenet（辞書の例文）の 3 文に 1 文: 6,163 文、59,636 語、同じ境界 1,172。このツリーバンクで学習した
  モデルはありません

トルコ語版 Wikipedia の段落も使いました。BOUN の test split と、PUD の Wikipedia の半分は、同梱のモデルの採点
だけに使いました。SE は、文に対する対にした差の標準誤差です。

### 分割

単語 F1 と、「検出」（字と字の間の境界のうち、モデルが見つけた割合）です。コーパスの無作為な選択の、3 つの
シードの平均です:

| テンプレート | エポック | BOUN | 検出 | PUD ニュース | 検出 | Kenet | 検出 | サイズ |
|--------------|---------:|-----:|-----:|-------------:|-----:|------:|-----:|-------:|
| `TW` | 10 | 99.07% | 81% | 99.36% | 85% | 98.91% | 72% | 0.25 MB |
| `TW` と `WD1` | 10 | 99.11% | 82% | 99.36% | 85% | 98.97% | 72% | 0.35 MB |
| `TW` と `KW` | 5 | 99.13% | 84% | 99.39% | 90% | 99.05% | 76% | 0.65 MB |
| **`TW` と `KW`** | **10** | 99.13% | 85% | 99.38% | 90% | 99.10% | 78% | 0.67 MB |
| `TW` と `KW` | 20 | 99.14% | 87% | 99.45% | 90% | 99.11% | 79% | 0.69 MB |
| `TW`、`KW`、`QW` | 10 | 99.16% | 87% | 99.48% | 90% | 99.12% | 79% | 0.86 MB |

- `KW1` と `KW2` は、3 つのどれでも、より多くの境界を見つけます。こうした境界は少ないので、単語 F1 にはほとんど
  出ません。BOUN では同じ程度（3 つのシードで +0.01〜+0.14 ポイント、SE 0.08〜0.09）、Kenet では 0.16〜0.22
  ポイント（SE 0.04）上がりました。
- ペルシア語とインドネシア語が使う `WD1` は、それだけでは、`KW1` と `KW2` よりずっと小さい効果でした。
- `QW` と 20 エポックは、太字の設定を最大 0.10 ポイント上回っただけで、`QW` ではモデルが 4 分の 1 大きくなります。
- モデルが字と字の間に置いた境界のうち、正しいものは、BOUN で 90%、PUD で 93%、Kenet で 90% です。`KW1` と
  `KW2` がないと、境界の数が減り、正しいものは 92%、98%、90% です。

### 品詞推定

タグ付き単語 F1 です。シードは 1 つです:

| テンプレート | stage-2 特徴量 | エポック | BOUN | PUD ニュース | Kenet | サイズ |
|--------------|----------------|---------:|-----:|-------------:|------:|-------:|
| `TW` と `KW` | `fast` | 10 | 89.01% | 83.19% | 84.33% | 4.30 MB |
| `TW` と `KW` | `balanced` | 10 | 89.17% | 83.04% | 84.62% | 4.21 MB |
| `TW` と `KW` | `full` | 5 | 89.73% | 83.14% | 84.89% | 4.07 MB |
| **`TW` と `KW`** | **`full`** | **10** | 89.91% | 83.33% | 85.07% | 4.45 MB |
| `TW` と `KW` | `full` | 20 | 89.96% | 83.21% | 85.18% | 4.77 MB |
| `TW` | `full` | 10 | 89.86% | 83.32% | 84.85% | 4.42 MB |
| `TW` と `WD1` | `full` | 10 | 89.91% | 83.30% | 84.93% | 4.54 MB |

`full` は `balanced` を、BOUN で 0.74 ポイント（SE 0.17）、Kenet で 0.44 ポイント（SE 0.07）上回り、PUD のニュース
では同じ程度でした。20 エポックでは、Kenet で 0.12 ポイント（SE 0.04）上がり、ほかの 2 つでは上がりませんでした。
`KW1` と `KW2` で、Kenet では 0.22 ポイント（SE 0.04）上がり、ほかの 2 つでは同じ程度でした。

PUD と Kenet のスコアが低いのは、学習データにほとんどない、またはまったくない種類のテキストだからです。Kenet の
品詞を付けたのも、Tourism や FrameNet と同じく、BOUN や PUD とは別のチームです。

### ツリーバンク

一部のデータだけで学習したときのタグ付き単語 F1 です。2 つのシードの平均です:

| 学習に使ったもの | BOUN | PUD ニュース | Kenet |
|------------------|-----:|-------------:|------:|
| BOUN | 89.76% | 82.84% | 83.61% |
| BOUN と FrameNet | 89.88% | 82.78% | 84.37% |
| BOUN、FrameNet、PUD | 89.89% | 83.41% | 84.46% |
| BOUN、FrameNet、Tourism | 89.99% | 82.54% | 85.05% |
| **4 つすべて** | 89.90% | 83.29% | 85.09% |

いちばん大きい UD Turkish-Penn は使っていません。Kenet、UD Turkish-GB、UD Turkish-Atis も同じです。元のテキストを
このように使ってよいかが、はっきりしないためです（[ライセンス](../license.md#トルコ語の学習データcc-by-sa-40-と-cc-by-sa-30)を
参照）。Penn がないので、経済ニュースの語や形は、学習データにわずかしかありません。

## 実際の文章

設定の選択に使っていない、トルコ語版 Wikipedia の段落を、同梱のモデルがどう切るかです。箇所はテキストから
パターンで探したもので、人の目では確かめていません:

| 箇所 | 数 | `turkish.model` | `turkish_pos.model` |
|------|---:|----------------:|--------------------:|
| 段落の途中の文末: 記号が語から切れる | 83,259 | 100.0% | 100.0% |
| 小文字の語の前の順序数: 1 語のまま | 2,812 | 98.4% | 99.1% |
| `Dünya`、`Lig` などの名前の前の順序数: 1 語のまま | 225 | 96.4% | 97.8% |
| ローマ数字の順序数: 1 語のまま | 1,713 | 100.0% | 100.0% |
| イニシャル: 1 語のまま | 937 | 98.1% | 90.7% |
| `vb.` など、表にある略語: 1 語のまま | 8,081 | 100.0% | 99.8% |
| コンマの小数: 1 語のまま | 556 | 93.7% | 95.5% |
| パーセント: 1 語のまま | 1,143 | 97.7% | 98.4% |
| `1939-1945` のような範囲: 3 語になる | 4,246 | 98.1% | 98.2% |
| `Ankara'dan` のような語尾の付いた名前: 1 語のまま | 68,595 | 99.7% | 99.7% |
| `Ankara'daki` のような名前の後の `ki`: `ki` の前だけで切れる | 2,878 | 100.0% | 100.0% |

## 学習済みモデル

どちらのモデルも、4 つのツリーバンクで学習しています。BOUN には[上](#略語順序数数)の文と数を加え（12,723 文。
一部をつないで 10,035 行）、ほかの 3 つには加えていません（18,618 文、13,993 行）。採点は `litsea evaluate` の値で、
空白のトークンは採点に含みません。「規則」は、モデルを使わずに、空白と、句読点や記号の 1 文字ごとに切ったもの
です（語の中のアポストロフィと、数の中の記号では切りません）。「つないだ行」は、1 行に最大 5 文までつないだ
ときの `turkish.model` の単語 F1 です。

| 採点に使った文 | 文 | 規則 | `turkish.model` の単語 F1 | つないだ行 | `turkish_pos.model` の単語 F1 | タグ付き単語 F1 |
|----------------|---:|-----:|--------------------------:|-----------:|------------------------------:|----------------:|
| PUD の Wikipedia（`resources/eval/` のファイル） | 500 | 95.75% | 99.43% | 99.45% | 99.57% | 83.88% |
| BOUN の test split | 979 | 96.37% | 99.27% | 99.25% | 99.33% | 90.26% |
| BOUN の test split、公開されたまま | 979 | 96.16% | 97.60% | 97.57% | 97.65% | 88.17% |

最初の 2 つは、学習データと同じく切り方を揃えてあります。最後の行は揃えていないので、ツリーバンクがそこだけ
別の切り方をしている語も、モデルの誤りに数えています。

空白にも記号にも現れない、字と字の間の境界は、次のとおりです:

| 採点に使った文 | 箇所 | `turkish.model` の検出 | 正しい割合 | `turkish_pos.model` の検出 | 正しい割合 |
|----------------|-----:|-----------------------:|-----------:|---------------------------:|-----------:|
| PUD の Wikipedia | 180 | 94% | 93% | 94% | 96% |
| BOUN の test split | 195 | 89% | 91% | 89% | 93% |

「検出」は、この箇所のうちモデルが切った割合、「正しい割合」は、モデルが字と字の間で切った箇所のうち、この箇所で
あるものの割合です。

`resources/eval/` のファイル（`turkish_pud_wiki_test.tsv`）は、UD Turkish-PUD の文のうち Wikipedia のものです。
次のコマンドで、BOUN の test split を作り直し、モデルを採点できます:

```sh
boun=$(bash scripts/corpus/download_udtreebank.sh -l tr -o /tmp)
litsea corpus convert -l turkish "${boun%-train.conllu}-test.conllu" /tmp/turkish_test.tsv
litsea evaluate models/turkish.model /tmp/turkish_test.tsv
litsea evaluate models/turkish_pos.model /tmp/turkish_test.tsv
```

### turkish.model

- **学習コーパス**: UD Turkish-BOUN と UD Turkish-Tourism の train split、UD Turkish-FrameNet、UD Turkish-PUD の
  ニュース。切り方を揃え、略語のための文を加え、一部の数を変え、一部の文をつないだもの（24,028 行、空白保持 TSV
  コーパス）
- **学習オプション**: `--tag-free`、ベーステンプレートと `TW`・`KW1`・`KW2`、平均化パーセプトロンの学習を
  10 エポック、特徴量ごとに 1 つの重みに集約、剪定なし（9,798 特徴量、知っている語 40,412） --
  [モデルを作る](#モデルを作る)を参照
- **単語 F1（held-out）**: PUD の Wikipedia で 99.43%（適合率 99.40%、再現率 99.46%）、BOUN で
  99.27%
- **境界 F1（held-out）**: PUD の Wikipedia で 99.79%、BOUN で 99.72%
- **ファイルサイズ**: 約 682 KB

### turkish_pos.model

- **アルゴリズム**: 二段構成の分割と品詞推定
- **stage-2 特徴量セット**: `full`、stage 1 は `TW`・`KW1`・`KW2` あり、10 エポック
- **単語 F1（held-out）**: PUD の Wikipedia で 99.57%、BOUN で 99.33%
- **タグ付き単語 F1（held-out）**: PUD の Wikipedia で 83.88%、BOUN で 90.26%
- **ファイルサイズ**: 約 4.5 MB
- **詳細**: [事前学習済みモデル](../pre-trained-models.md#turkish_posmodel)を参照

知っている語を調べるには時間がかかります。`resources/kutuk.txt` で、モデルの読み込みを除いた命令数は、
`KW1` と `KW2` の特徴量を除いた同じモデルと比べて、`turkish.model` で 1.45 倍、`turkish_pos.model` で 1.26 倍です。

## モデルを作る

ツリーバンクから `turkish.model` と `turkish_pos.model` を作る手順です。同梱モデルと同じファイルができます。
1 つのシェルに、上から順に貼り付けてください。後のコマンドは、前のコマンドが設定した変数を使います。
できるファイルはすべて、git が無視する `data/turkish` に入ります。
手順 4 の 2 つの学習は、それぞれ 250 MB と 440 MB ほどのメモリを使います。

### 1. Litsea を用意する

git、bash、[Rust](../getting-started/installation.md#前提条件)が必要です。
ほかの言語の手順で済ませていれば、ここは飛ばし、clone したディレクトリで続けてください:

```sh
git clone https://github.com/mosuka/litsea.git
cd litsea
cargo install --path litsea-cli
```

### 2. データを取得する

4 つのツリーバンクのリリース r2.19 を取得します:

```sh
boun=$(bash scripts/corpus/download_udtreebank.sh -l tr -o data/turkish)
framenet=$(bash scripts/corpus/download_udtreebank.sh -l tr-framenet -o data/turkish)
tourism=$(bash scripts/corpus/download_udtreebank.sh -l tr-tourism -o data/turkish)
pud=$(bash scripts/corpus/download_udtreebank.sh -l tr-pud -o data/turkish)
```

### 3. コーパスを作る

[`litsea corpus convert -l turkish`](../litsea-cli/corpus.md#corpus-convert) が、語の
[切り方を揃えます](#切り方を揃える)。BOUN では、[`litsea corpus augment`](../litsea-cli/corpus.md#corpus-augment) が
略語のための文を加えて一部の数を変え（[略語、順序数、数](#略語順序数数)を参照）、
[`litsea corpus join`](../litsea-cli/corpus.md#corpus-join) が一部の文を 1 行につなぎます。ほかの 3 つは、FrameNet は
すべての split を、Tourism は train split を、PUD はニュースを使います。PUD の Wikipedia の文は、モデルの採点に使う
ので入れません:

```sh
litsea corpus convert -l turkish "$boun" data/turkish/boun.tsv
litsea corpus augment -l turkish data/turkish/boun.tsv data/turkish/augmented.tsv
litsea corpus join data/turkish/augmented.tsv data/turkish/corpus1.tsv
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > data/turkish/pud_news.conllu
litsea corpus convert -l turkish "$(dirname "$framenet")"/*.conllu "$tourism" data/turkish/pud_news.conllu data/turkish/others.tsv
litsea corpus join data/turkish/others.tsv data/turkish/corpus2.tsv
```

### 4. モデルを学習する

1 つ目のコマンドが分割モデルを、2 つ目が品詞も付けるモデルを作ります:

```sh
litsea train -l turkish --epochs 10 --tag-free data/turkish/corpus1.tsv data/turkish/corpus2.tsv data/turkish/turkish.model
litsea train -l turkish --pos --epochs 10 --stage2-features full data/turkish/corpus1.tsv data/turkish/corpus2.tsv data/turkish/turkish_pos.model
```

### 5. テキストを分割する

[使用例](#使用例)と同じ出力になります:

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment data/turkish/turkish.model
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment data/turkish/turkish_pos.model
```

## 学習データのライセンス

UD Turkish-BOUN、UD Turkish-FrameNet、UD Turkish-Tourism は CC BY-SA 4.0、UD Turkish-PUD は CC BY-SA 3.0 で
ライセンスされています。BOUN のテキストは Turkish National Corpus のもので、このコーパス自体の規約は読めて
いません。このリポジトリに入れているのは、PUD の Wikipedia の文だけです。
[ライセンス](../license.md#トルコ語の学習データcc-by-sa-40-と-cc-by-sa-30)を参照してください。

## 使用例

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
# Dün   evde ki   kitabı   okuyordum ,   çok   güzel di .

echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish_pos.model
# Dün/NOUN  /X evde/NOUN ki/PART  /X kitabı/NOUN  /X okuyordum/VERB ,/PUNCT  /X çok/ADV  /X güzel/ADJ di/AUX ./PUNCT
```

`güzeldi`（美しかった）は 2 語、`okuyordum`（読んでいた）は 1 語です。
