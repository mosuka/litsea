# corpus

ツリーバンクから学習用のコーパスを作ります。`convert` がツリーバンクを読み、`augment` と
`join` が、空白を入れて書く言語のコーパスの一部の文を書き換えて、モデルが実際に受け取る
テキストに近づけます。

```sh
litsea corpus convert treebank.conllu corpus.tsv
litsea corpus augment -l english corpus.tsv augmented.tsv
litsea corpus join augmented.tsv joined.tsv
litsea train -l english --epochs 100 joined.tsv my.model
```

どの言語にどれが必要かは[コーパスの準備](../training-guide/preparing-corpus.md)に、同梱モデル
それぞれのコマンドは各言語のページにあります（[学習手順](../pre-trained-models.md#学習手順)を参照）。

## corpus convert

```sh
litsea corpus convert [OPTIONS] <CONLLU>... <CORPUS>
```

Universal Dependencies のツリーバンクの形式である
[CoNLL-U](https://universaldependencies.org/format.html) のファイルから、1 つのコーパスを
作ります。どの単語にも UPOS タグが付くので、このコーパスからどちらの種類のモデルも学習
できます。

| オプション | 説明 | デフォルト |
|--------|-------------|---------|
| `--format <FORMAT>` | 単語を区切るもの。`tsv`（タブ。テキストの空白は 1 つずつ単語 `" "` になる）か `space`（テキストの空白は失われる） | `tsv` |
| `--paragraphs` | 1 行に 1 文ではなく 1 段落を書く。段落は `# newpar` か `# newdoc` のコメントで始まる | |
| `-l`, `--language <LANGUAGE>` | この言語のツリーバンクの語の切り方を揃える（`turkish`、`romanian`、`italian`、`hindi`、`arabic`）か、テキストの空白の位置を直す（`czech`）か、語の品詞を UD の定義や学習データに合わせて直す（`afrikaans`、`polish`）か、その 3 つをすべて行う（`marathi`）。ほかの言語のツリーバンクには要らないので、エラーになる（下を参照） | |

次の文を持つツリーバンクからは:

```text
# text = He was out.
1	He	he	PRON	_	_	3	nsubj	_	_
2	was	be	AUX	_	_	3	cop	_	_
3	out	out	ADV	_	_	0	root	_	SpaceAfter=No
4	.	.	PUNCT	_	_	3	punct	_	_
```

次の行ができます。ここではタブを `→` で表しています。`→` に挟まれた空白が、テキストの空白です:

```text
He/PRON→ →was/AUX→ →out/ADV→./PUNCT
```

`--format space` ではテキストの空白が失われ、次の行になります:

```text
He/PRON was/AUX out/ADV ./PUNCT
```

`don't`（`do` + `n't`）のような複数語トークンは、語をつなぐとトークンの綴りになるときは語に
分け、フランス語の `du`（`de` + `le`）のようにならないときは 1 語のまま残します。規則は
[新しい言語の追加](../language-support/adding-a-new-language.md#手順6-コーパスプロトコルを選択)
にあります。

CoNLL-U ではない行と、UPOS タグのない単語があると、その行の番号を示して止まります。
`--format space` では、空白を含む単語でも止まります。CoNLL-U のファイルにコーパスを上書きする
ことはありません。コーパスの指定を忘れると、最後のツリーバンクが書き出し先になってしまうため
です。

トルコ語のツリーバンクは、同じ形を、ある箇所では切り、別の箇所では切っていません。`-l turkish` を付けると、
すべての切り方を揃えます: `güzeldi` は `güzel` と `di`、`geliyordu` は 1 語です。トルコ語のモデルの採点に使う文にも
付けてください。語の素性（feature）を読むので、素性のあるツリーバンクが必要で、素性のない語がある文の一部は
除きます（[トルコ語](../language-support/turkish.md#切り方を揃える)を参照）。UD Turkish-Tourism では、次のように
表示します:

```text
Sentences: 15473
Left out: 51
```

ルーマニア語のツリーバンクの違いはもっと細かく、多くは数です。`-l romanian` を付けると、`35%`、`20-40`、
`275/2004`、`prim-ministru` はどこでも 1 語になり、動詞の後のハイフンは代名詞の側に入ります（`bazându`、`-se`）。
ほかの文字の代わりの記号がある文は除きます
（[ルーマニア語](../language-support/romanian.md#切り方を揃える)を参照）。

チェコ語のツリーバンク UD Czech-CAC には、空白の位置が違う箇所があります。`-l czech` を付けると、`je- li` は
`je-li` に、`" slovo "` は `"slovo"` になります。語の切り方は変えません。空白の位置が正しい文章は
変わりませんが、`jmenuje se` を `jmenujese` と書いたような、2 語がくっついた箇所には、どのツリーバンクでも空白が入ります
（[チェコ語](../language-support/czech.md#ツリーバンクにない数)を参照）。

イタリア語のツリーバンクは小さく、少しずつ違います。`-l italian` を付けると、`ai`、`Emilia-Romagna`、
`2004-2006`、`4,4` はどこでも 1 語になります。UD Italian-MarkIT の `l' uomo` や `parola ,` からは余分な空白を除き、
UD Italian-PUD の `milioni` や `suo` などの語には、ほかのツリーバンクと同じ品詞を付けます
（[イタリア語](../language-support/italian.md#切り方と品詞を揃える)を参照）。

UD Hindi-PUD には、同じ種類の略語や範囲を 1 語にした箇所と、2 語以上に切った箇所があります。`-l hindi` を付けると、
`डॉ.` と `कि.मी.` はどこでも 1 語になり、`2009-10`、`35%`、`$100` は記号で切れます
（[ヒンディー語](../language-support/hindi.md#切り方を揃える)を参照）。

UD Arabic-PUD には、続けて書く語を 1 語にした箇所と 2 語に切った箇所があります。`-l arabic` を付けると、`بما` は
どこでも 2 語（`ب`、`ما`）、`فيما` と `مما` は 1 語になり、数はその前後の文字から切れ（`الـ84`）、`د.` と `ق.م.` は
ピリオドを語に含めます（[アラビア語](../language-support/arabic.md#切り方を揃える)を参照）。

UD Afrikaans-AfriBooms では、数の品詞が `SYM`、頭字語・略語・複合語の前半の品詞が `X` です。`-l afrikaans` を付けると、
`NUM` や `PROPN` など、UD の定義どおりの品詞にし、空白を含む数を 2 語に切ります
（[アフリカーンス語](../language-support/afrikaans.md#ツリーバンクの品詞)を参照）。

UD Marathi-CMUPAN は、すべての記号の前後に空白があり、略語とピリオドを切り離した箇所があり、短い語の品詞が
UD Marathi-UFAL と違います。`-l marathi` を付けると、記号の空白を直し、語の切り方を揃え、2 つのツリーバンクの品詞を
同じにします。記号の品詞が付いた語を含む文は除きます（[マラーティー語](../language-support/marathi.md#ツリーバンクの品詞)を参照）。

UD Polish-PUD では、年や日の数の品詞が `ADJ` です（`w 1998 roku`）。`-l polish` を付けると、数字で書いた数の品詞は、
ポーランド語のモデルの学習データと同じ `NUM` になります（[ポーランド語](../language-support/polish.md#品詞)を参照）。

## corpus augment

```sh
litsea corpus augment [OPTIONS] --language <LANGUAGE> <CORPUS> <OUTPUT>
```

その言語のテキストにあってツリーバンクにないもののために、一部の文を書き換え、別の文を
足します:

| 言語 | 組版のスタイルに書き換える文 | 句読点を語に付ける文 | 足す文 |
|----------|-----------:|-----------:|-----------|
| `english` | | | 敬称（`Prof.`）、イニシャル（`J.`）、`a.m.` と `p.m.`。文の終わりの短い名前（`World Cup.`） |
| `french` | 50% | | 敬称（`Mme.`）、イニシャル |
| `spanish` | 50% | | 敬称（`Sra.`）。文の終わりの短い名前 |
| `portuguese` | | | 敬称（`Exmo.`）、イニシャル。文の終わりの短い名前 |
| `russian` | 50% | | 地名、住所、敬称、通貨（`ул.`、`проф.`、`руб.`） |
| `german` | 50% | | 序数（`3.`）、イニシャル、ローマ数字（`II.`）、敬称などの略語（`Dr.`、`ca.`、`z.`）、年の後の `n. Chr.` と `v. Chr.`。文の終わりの短い名前 |
| `vietnamese` | | 25% | 敬称（`TS.`） |
| `indonesian` | 50% | | 敬称（`Prof.`）、イニシャル、住所と会社（`Jl.`、`PT.`）。語に付く代名詞と助詞（`rumahku`、`kulihat`、`datanglah`）。文の終わりの短い名前 |
| `hebrew` | | | なし。一部の数を変える（下を参照） |
| `turkish` | | | 順序数（`3.`、`II.`）、イニシャル、敬称などの略語（`Prof.`、`vb.`）。括弧に入れた形（`(d. 1923)`）も足す。数も変える（下を参照） |
| `romanian` | | | 敬称などの略語（`dl.`、`sec.`、`jud.`）、イニシャル。数字の順序数（`3-a`、`9-lea`）、文頭の `Și-a`、語の後の三点（`...`）、文の終わりの単位（`300 m.`）、`e-mail`。さらに、どの文も記号（ダイアクリティカルマーク）を外してもう一度 |
| `dutch` | 50% | | 敬称などの略語（`dr.`、`bijv.`）。一部は数の前にだけ置く（`blz.`、`okt.`）。文の終わりの単位や短い名前（`300 m.`、`World Cup.`）、コンマの前の大文字 1 字（`Karel V,`） |
| `czech` | 50% | | 略語、敬称、単位（`např.`、`Dr.`、`km/h`）、イニシャル、数字のある名前（`F1`）、形容詞の前の数（`53letý`）、範囲とスコア、引用符に入れた語など、合わせて 5,040 文。どの文も、記号（ダイアクリティカルマーク）を外してもう一度加える |
| `italian` | 60% | | 敬称などの略語（`dott.`、`ecc.`、`a.C.`）。一部は数の前にだけ置く（`n.`、`art.`）。イニシャル。動詞の後の代名詞（`farlo`、`andarsene`、`Guardami`）と、そう見えるだけの語（`carne`）、金額と単位（`€ 5`、`50 km/h`）、ハイフンの複合語、文の終わりのローマ数字や 1 文字、文の終わりの短い名前。一部の数も変える（下を参照） |
| `polish` | 10%。ノーブレークスペースだけ | | 語尾の付いた動詞（`usiadłem`）、それに見えるだけの語（`oddziałem`）、ハイフンのある名前、頭字語などの語（`Kowalska-Nowak`、`F-16`）、小さい数字の付いた単位（`km²`）、紀元の付いた年（`44 r. p.n.e.`）、ほかの文字の語（`Сергей`）、大文字の行。どの行も、記号を外してもう一度加える。一部の数も変える（下を参照） |
| `japanese` | | | 句点（`。`）を除いてもう一度加える 100 文 |
| `chinese`、`cantonese` | | | 名詞か名前の位置に、ラテン文字か別の文字の語を置いた 200 文 |
| `thai`、`classical_chinese`、`classical_tibetan` | | | 名詞か名前の位置に別の文字の語（`Сергей`）を置いた 100 文 |
| `lao` | | | 大文字の略語を、1 文字ごとにピリオドが付く略語（`U.S.`）に置き換えた 50 文 |

これは、同梱モデルの学習に使った量です。ほかの言語にはすることがないので、エラーになります。

ドイツ語では、先に文を直します。UD German-GSD のテキストは出所のとおりではないためです:
`Paul - Löbe - Haus` のハイフンやスラッシュの周りの空白を詰め、ツリーバンクが `am 3.` の後で
2 つに切った文と、略語で終わる文を捨てます
（[ドイツ語](../language-support/german.md#ツリーバンクのテキスト)を参照）。インドネシア語でも、
UD Indonesian-GSD のために先に直します: ハイフンとスラッシュの周りとパーセント記号の前の空白を詰め、
略語にピリオドを戻します（[インドネシア語](../language-support/indonesian.md#ツリーバンクのテキスト)を
参照）。ほかのテキストでは、両側に空白のあるハイフンはダッシュなので、`--no-mend` を付けてください。

ヘブライ語では、`1948–1954` のように 1 語になっている数の範囲を、UD Hebrew-IAHLTwiki のほとんどの範囲と同じく
3 語に切ります。続いて、整数の一部を、小数か、コンマと 3 桁を足した数か、範囲に変えます。ツリーバンクに
そうした数が少ないためです（[ヘブライ語](../language-support/hebrew.md#数)を参照）。トルコ語では、整数の半分を、
小数、パーセント、ピリオドで桁を区切った数、範囲、時刻、日付のどれかに変えます
（[トルコ語](../language-support/turkish.md#略語順序数数)を参照）。イタリア語では、整数の 4 割を、
小数、ピリオドで桁を区切った数、範囲、分数、時刻のどれかに変えます
（[イタリア語](../language-support/italian.md#略語などのために加える文)を参照）。ポーランド語では、整数の 4 割を、
小数、空白で桁を区切った数、範囲、時刻、日付のどれかに変えます
（[ポーランド語](../language-support/polish.md#ハイフン単位年ほかの文字数)を参照）。

| オプション | 説明 | デフォルト |
|--------|-------------|---------|
| `-l`, `--language <LANGUAGE>` | コーパスの言語（必須） | |
| `--no-mend` | テキストを直さない。UD German-GSD、UD Indonesian-GSD、UD Czech-CAC 以外のテキストと、数の範囲をそのまま残すときに使う（ドイツ語、インドネシア語、ヘブライ語、チェコ語） | |
| `--typeset <SHARE>` | 組版のスタイルに書き換える文の割合。`0.0..=1.0`（フランス語、スペイン語、ロシア語、ドイツ語、インドネシア語、オランダ語、チェコ語、イタリア語、ポーランド語） | `0.5`。イタリア語は `0.6`、ポーランド語は `0.1` |
| `--style <STYLE>` | 文ごとに無作為に選ぶ代わりに、すべてをこのスタイルにする。フランス語は `curly`、`nbsp`、`nnbsp`、`tight`、スペイン語は `curly`、`angle`、`thin`、ロシア語は `angle`、`nbsp`、`straight`、`curly`、`low`、ドイツ語は `low`、`nbsp`、`angle`、`straight`、`swiss`、インドネシア語は `percent`、オランダ語は `curly`、`single`、`low`、`comma`、チェコ語は `low`、`nbsp`、`angle`、`single`、`curly`、イタリア語は `curly`、`angle`、`accents`、ポーランド語は `nbsp`。`tight`、`swiss` と、ロシア語の `curly`、`low` は、ここで指定したときだけ使う | |
| `--punctuation <SHARE>` | 句読点を語に付ける文の割合。`0.0..=1.0`（ベトナム語） | `0.25` |
| `--abbreviations <N>` | 略語ごとに足す文の数。コーパスに略語と似た語があれば、その語で終わる文も同じ数だけ足す。`0` なら足さない | `10`。ロシア語、ドイツ語、トルコ語、イタリア語は `20`、ルーマニア語は `40` |
| `--attached-words <N>` | `rumahku` の `ku`（インドネシア語）、`3-a` の `-a`（ルーマニア語）、`300 m.` のピリオド（ルーマニア語、オランダ語）のような付く語の種類ごとに足す文の数。チェコ語では、略語ごとに足す文の数で、ほかの形の文も合わせてその 78 倍足す。イタリア語では、代名詞の付いた動詞、金額などの文をその 99 倍足し、動詞に見えるだけの語の文も、語ごとに 3 分の 1 の数だけ足す。ポーランド語では、`żebyś` のような、語尾の付いた語ごとに足す数で、過去形の動詞は付ける語尾ごとにその半分、そう見えるだけの名詞は 2 倍、そう見えるだけの現在形の動詞は 8 倍、ハイフンのある語、単位、紀元、ほかの文字の語、大文字の行は、種類ごとにその 12〜100 倍になる。コーパスにタグが必要。`0` なら足さない | `60`。ルーマニア語は `200`、オランダ語は `600`、チェコ語は `40`、イタリア語は `20`、ポーランド語は `4` |
| `--short-names <N>` | 2 文字か 3 文字の名前で終わる文（`World Cup.`）を足す数。半分ずつ、2 文字と 3 文字の名前にする。ピリオドの残る略語の文と釣り合わせるためのもの（英語、スペイン語、ポルトガル語、ドイツ語、インドネシア語、イタリア語）。`0` なら足さない | `600`。英語とイタリア語は `300`、ドイツ語は `1200` |
| `--without-diacritics <SHARE>` | 記号（ダイアクリティカルマーク）を外して（`făcut` を `facut` にして）もう一度加える文の割合。`0.0..=1.0`（ルーマニア語、チェコ語、ポーランド語）。`0` なら加えない | `1` |
| `--numbers <SHARE>` | 小数、桁を区切った数、範囲のどれかに変える整数の割合。トルコ語ではパーセント、時刻、日付に、イタリア語では分数、時刻に、ポーランド語では時刻、日付にもする。`0.0..=1.0`（ヘブライ語、トルコ語、イタリア語、ポーランド語） | `0.25`。トルコ語は `0.5`、イタリア語とポーランド語は `0.4` |
| `--other-scripts <N>` | 別の文字の語を含む文を足す数。語は、でたらめに並べた字で作る（中国語、広東語、タイ語、古典中国語、古典チベット語）。コーパスにタグが必要。`0` なら足さない | `100`。中国語と広東語は `200` |
| `--open-ends <N>` | 文の終わりの句点を除いて、もう一度加える文の数（日本語）。コーパスのタグは、あってもなくてもよい。`0` なら加えない | `100` |
| `--dotted-abbreviations <N>` | 1 文字ごとにピリオドが付く略語を含む文を足す数。略語は、でたらめに選んだ 2〜3 文字で作り、空白に挟まれた大文字の略語と置き換える（ラオ語）。コーパスのタグは、あってもなくてもよい。`0` なら足さない | `50` |
| `--seed <N>` | 乱数のシード。同じシードからは同じコーパスができる | `0` |

各スタイルの書き方は[フランス語](../language-support/french.md#組版)、
[スペイン語](../language-support/spanish.md#組版)、
[ロシア語](../language-support/russian.md#組版)、
[ドイツ語](../language-support/german.md#組版)、
[インドネシア語](../language-support/indonesian.md#パーセント記号)、
[オランダ語](../language-support/dutch.md#組版)、
[チェコ語](../language-support/czech.md#組版)、
[イタリア語](../language-support/italian.md#組版)、
[ポーランド語](../language-support/polish.md#ハイフン単位年ほかの文字数)に、句読点の付け方は
[ベトナム語](../language-support/vietnamese.md#句読点)に、付く語については
[インドネシア語](../language-support/indonesian.md#空白なしで続く語)、
[ルーマニア語](../language-support/romanian.md#略語順序数ピリオド)、
[オランダ語](../language-support/dutch.md#略語と文末)、
[チェコ語](../language-support/czech.md#略語などのために加える文)、
[イタリア語](../language-support/italian.md#略語などのために加える文)、
[ポーランド語](../language-support/polish.md#加える文)にあります。5 つの言語に別の文字の語を含む文を足す理由は
[別の文字の語](../language-support/overview.md#別の文字の語)と、中国語と広東語については
[中国語](../language-support/chinese.md#学習コーパス)と[広東語](../language-support/cantonese.md#学習データ)に、日本語に句点を除いた文を足す理由は
[日本語](../language-support/japanese.md#学習コーパス)に、ラオ語に略語の入った文を足す理由は
[ラオ語](../language-support/lao.md#ラテン文字の名前と略語)に、略語のための文が必要な
理由は[コーパスの準備](../training-guide/preparing-corpus.md#略語)にあります。

組版したテキストでモデルを採点するには、ゴールドのコーパス全体を 1 つのスタイルに書き換え、文は足しません。
そのために `--abbreviations 0` を付け、スペイン語とドイツ語では `--short-names 0` も、オランダ語では
`--attached-words 0` も、インドネシア語では両方を付けます。チェコ語で付けるのは
`--attached-words 0 --without-diacritics 0`、イタリア語で付けるのは `--abbreviations 0 --short-names 0
--attached-words 0 --numbers 0`、ポーランド語で付けるのは `--attached-words 0 --numbers 0 --without-diacritics 0` です:

```sh
litsea corpus augment -l french --typeset 1 --style nnbsp --abbreviations 0 gold.tsv typeset.tsv
litsea evaluate my.model typeset.tsv
```

コマンドは、書き換えた文と足した文の数を表示します。選んだ文に書き換えるものがなければ、
数に入れません。UD French-GSD の train 分割では次のようになります:

```text
Sentences: 14450
Typeset: 4560
Added: 580
```

## corpus join

```sh
litsea corpus join [OPTIONS] <CORPUS> <OUTPUT>
```

一部の文を、空白を挟んで前の文と同じ行につなぎます。1 行 1 文のコーパスで学習したモデルは、
行の途中にある文末のピリオドを一度も見ないので、前の語に付けたままにします
（`I went home. She stayed.` の `home.`）。最後に実行してください。

| オプション | 説明 | デフォルト |
|--------|-------------|---------|
| `--fraction <SHARE>` | 前の文につなぐ文の割合。`0.0..=1.0` | `0.25` |
| `--max-sentences <N>` | 1 行に入れるコーパスの文の数の上限 | 上限なし |
| `--seed <N>` | 乱数のシード。同じシードからは同じコーパスができる | `0` |

つなぐのは、前の文が `.` `?` `!` `…`、最初の 3 つの全角の形、`؟`、ダンダ `।` のどれかで終わるときだけです。
後ろに閉じ引用符や閉じ括弧があってもかまいません。

`--fraction 1 --max-sentences 5` は、ゴールドのコーパスから 5 文ずつの行を作ります。モデルの
採点に使います。

`augment` と `join` には、`convert` が既定で書き出す、タブで区切ったコーパスが必要です。タグは
あってもなくてもかまわず、元の行にあったタグを保って書き出します。
