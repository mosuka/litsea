# segment

学習済みモデルを使用してテキストを単語に分割します。品詞モデルなら、語に UPOS タグも
付けます。言語と種類はモデルが持つので、オプションで指定しません。

## 使い方

```sh
echo "text" | litsea segment [OPTIONS] <MODEL_URI>
```

## 引数

| Argument | Description |
|----------|------------|
| `MODEL_URI` | 学習済みモデルファイルのパスまたはURL。サポート形式: ローカルファイルパス, `file://`, `http://`, `https://` |

## オプション

| Option | Default | Description |
|--------|---------|------------|
| `--no-pos` | off | 品詞モデルのタグを付けず、語だけを出力します。分割モデルには、外すタグがありません |
| `--format <FORMAT>` | `space` | 出力形式（issue #358）。`space` はトークンを空白 1 つで区切り、`tsv` はタブで区切ります。`tsv` は `evaluate` と `train` が読む形式です（[タブ区切りの出力](#タブ区切りの出力--format-tsv)を参照）。`tsv` では、前後の空白を除いた後もタブを含む入力行はエラーになります |
| `--threads <N>` | `1` | バッチ分割のワーカースレッド数（issue #185）。既定値では従来どおりのシングルスレッド動作。`N > 1` では入力行を並列に分割しつつ**入力順で**出力するため、出力はどちらでもバイト単位で同一です（品詞モデルのタグも同じです）。大きな入力の実時間はコア数に応じて短縮されますが、1 行あたりのレイテンシは変わりません。`N` は 1 から 65535 までで、`--threads 0` はエラーになります |
| `--user-words <FILE>` | なし | ユーザー辞書（issue #263、#264、#276）。1 行 1 語の UTF-8 ファイルで、語の後ろに TAB と UPOS タグを続けることもできます。登録語の出現箇所はすべて 1 トークンとして出力されます — 両端に境界を置き、内側には置きません。重なった出現箇所は leftmost-longest で解決します。品詞モデルでは、タグ付きの語のトークンに登録されたタグを付けます。タグ付きの 1 文字の語は境界を変えず、その 1 文字ちょうどのトークンのタグだけを置き換えます。タグのない 1 文字の語と空行は無視されます |
| `--user-words-gate <RATIO>` | なし | `--user-words` の flip ratio による gate（`0.0..=1.0`）。語が覆すモデルの margin の割合が `RATIO` 以下のときだけ出現箇所を適用します（`0` = モデルがすでに同意している場所だけ、`1` = 常に）。`--user-words` が必要です |

## 入力 / 出力

- **入力**: stdinから1行ずつ読み取ります。1行に複数の文があってもかまいません。入力の先頭のバイトオーダーマーク（BOM）は無視します（issue #281）。各行は前後の空白を取り除いてから分割します。空行と空白だけの行はスキップされます。
- **出力**: stdoutに書き込み、空でない入力行ごとに1行。トークンは空白 1 つで区切ります。韓国語や英語のようにテキストに空白がある言語のモデルでは、語と語の間の空白がそれ自体 1 つのトークンになるため、区切りの空白 2 つの間に現れます（下の英語の例を参照）。ベトナム語の語は空白を含むことがあり、語の中の空白はそれぞれ空白 1 つとして出力されます（下のベトナム語の例を参照）。`--format tsv` ではトークンをタブで区切るので、この 2 つを区別できます（[タブ区切りの出力](#タブ区切りの出力--format-tsv)を参照）。
- **パイプライン**: 後段の処理がパイプを早期に閉じた場合（例:
  `litsea segment model | head -1`）、コマンドは正常終了します（終了コード0）。
  そのため `segment` はシェルのパイプライン内で問題なく連携できます。

## 使用例

**日本語:**

```sh
echo "LitseaはTinySegmenterを参考に開発された。" \
  | litsea segment ./models/japanese.model
```

```text
Litsea は Tiny Segmenter を 参考 に 開発 さ れ た 。
```

**中国語:**

```sh
echo "中文分词测试。" | litsea segment ./models/chinese.model
```

**韓国語:**

```sh
echo "한국어 단어 분할 테스트입니다." \
  | litsea segment ./models/korean.model
```

**英語:**

```sh
echo "I don't know." | litsea segment ./models/english.model
```

```text
I   do n't   know .
```

**タイ語:**

```sh
echo "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น" | litsea segment ./models/thai.model
```

```text
วัน นี้ อากาศ ดี มาก   ฉัน จะ ไป เดิน เล่น
```

**古典中国語:**

```sh
echo "學而時習之不亦說乎" | litsea segment ./models/classical_chinese.model
```

```text
學 而 時 習 之 不 亦 說 乎
```

**ベトナム語:**

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." | litsea segment ./models/vietnamese.model
```

```text
Tôi   là   sinh viên   trường   Đại học   Kinh tế   Hà Nội .
```

`sinh viên`、`Đại học`、`Kinh tế`、`Hà Nội` は 2 音節の語です。語の中の空白は
1 つ、語と語の間の空白は 3 つになります。品詞モデルでは、各語の後ろのタグが語の
終わりを示します（[ベトナム語](../language-support/vietnamese.md#空白を含む語)を参照）。
`--format tsv` では、トークンの間のタブが語の境を示します（[タブ区切りの出力](#タブ区切りの出力--format-tsv)を参照）。

**広東語:**

```sh
echo "佢唔係我嘅朋友。" | litsea segment ./models/cantonese.model
```

```text
佢 唔 係 我 嘅 朋友 。
```

**ラオ語:**

```sh
echo "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ" | litsea segment ./models/lao.model
```

```text
ມື້ນີ້ ອາກາດ ດີ ຫຼາຍ   ຂ້ອຍ ຈະ ໄປ ຫຼິ້ນ
```

**フランス語:**

```sh
echo "L’école est fermée aujourd’hui." | litsea segment ./models/french.model
```

```text
L’ école   est   fermée   aujourd’hui .
```

タイ語と同じく、入力の空白はそれだけで 1 トークンになり、2 つの区切りの間に
出力されます。

**スペイン語:**

```sh
echo "Voy a comprarlo mañana." | litsea segment ./models/spanish.model
```

```text
Voy   a   comprar lo   mañana .
```

動詞に付く代名詞は、それだけで 1 トークンになります。

**ポルトガル語:**

```sh
echo "Ela tornou-se médica em 2010." | litsea segment ./models/portuguese.model
```

```text
Ela   tornou -se   médica   em   2010 .
```

ハイフンの後の代名詞は、ハイフンを含めて 1 トークンになります。

**ロシア語:**

```sh
echo "Он родился в 1990 году в Москве." | litsea segment ./models/russian.model
```

```text
Он   родился   в   1990   году   в   Москве .
```

**ドイツ語:**

```sh
echo "Sie kam am 3. Mai 1990 nach Köln." | litsea segment ./models/german.model
```

```text
Sie   kam   am   3.   Mai   1990   nach   Köln .
```

**ペルシア語:**

```sh
echo "این چیست؟ آن کتاب من است." | litsea segment ./models/persian.model
```

```text
این   چی ست ؟   آن   کتاب   من   است .
```

`چیست`（何であるか）は、`چی` と `ست` の 2 語です。

**インドネシア語:**

```sh
echo "Rumahnya terletak di Jakarta." | litsea segment ./models/indonesian.model
```

```text
Rumah nya   terletak   di   Jakarta .
```

`Rumahnya`（彼の家）は、`Rumah` と `nya` の 2 語です。

**ヘブライ語:**

```sh
echo "הילדים הלכו לבית הספר." | litsea segment ./models/hebrew.model
```

```text
ה ילדים   הלכו   ל בית   ה ספר .
```

`הילדים`（その子どもたち）は、冠詞の `ה` と `ילדים` の 2 語です。

**トルコ語:**

```sh
echo "Dün evdeki kitabı okuyordum, çok güzeldi." | litsea segment ./models/turkish.model
```

```text
Dün   evde ki   kitabı   okuyordum ,   çok   güzel di .
```

`güzeldi`（美しかった）は、`güzel` と `di` の 2 語です。

**ルーマニア語:**

```sh
echo "Ana și-a luat cartea. Mi-a dat-o ieri." | litsea segment ./models/romanian.model
```

```text
Ana   și- a   luat   cartea .   Mi- a   dat -o   ieri .
```

ハイフンでつながった語は、それぞれ 1 語です: `și-a` は `și-` と `a`、`dat-o` は `dat` と `-o` に
分かれます。

**オランダ語:**

```sh
echo "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi." | litsea segment ./models/dutch.model
```

```text
's   Avonds   las   dr.   Bos   zo'n   boek .   Hij   vond   het   mooi .
```

語のアポストロフィ（`'s`、`zo'n`）と、略語のピリオド（`dr.`）は、語に含めます。文末のピリオドは、
独立した語です。

**チェコ語:**

```sh
echo "Dne 31. října přijel dr. Novák, je-li to pravda." | litsea segment ./models/czech.model
```

```text
Dne   31 .   října   přijel   dr .   Novák ,   je - li   to   pravda .
```

チェコ語のツリーバンクと同じく、略語（`dr.`）と序数（`31.`）のピリオドも、ハイフンも、独立した語です。

**イタリア語:**

```sh
echo "Dopo l'esame il dott. Rossi vuole andarsene." | litsea segment ./models/italian.model
```

```text
Dopo   l' esame   il   dott.   Rossi   vuole   andar se ne .
```

母音を省いた語はアポストロフィを（`l'`）、略語はピリオドを（`dott.`）語に含めます。動詞の後の代名詞は、
それぞれ独立した語です（`andar`、`se`、`ne`）。

**ヒンディー語:**

```sh
echo "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।" | litsea segment ./models/hindi.model
```

```text
डॉ.   शर्मा   अपने   माता - पिता   के   साथ   दिल्ली   गए ।
```

略語はピリオドを語に含めます（`डॉ.`）。文末のダンダ（`।`）とハイフンは、独立した語です。

**アラビア語:**

```sh
echo "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته." | litsea segment ./models/arabic.model
```

```text
و قال   د.   سامي   إن ه   س يكتب   ل هم   رسالة   بعد   عودت ه   إلى   بيت ه .
```

接続詞の `و`、未来を表す `س`、語の後の代名詞（`ه`、`هم`）は、続けて書きますが、独立した語です。冠詞（`ال`）は
切り離しません。

**アフリカーンス語:**

```sh
echo "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie." | litsea segment ./models/afrikaans.model
```

```text
Ds.   Botha   het   nie   'n   foto   van   die   Suid-Afrikaanse   skool   gekry   nie .
```

冠詞の `'n`、略語の `Ds.`（牧師）、複合語の `Suid-Afrikaanse`（南アフリカの）は、それぞれ 1 語です。

**マラーティー語:**

```sh
echo "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले." | litsea segment ./models/marathi.model
```

```text
डॉ.   पाटील   यांनी   काल   पुण्यात   आई - वडिलांना   एक   पुस्तक   दिले .
```

略語の `डॉ.`（Dr.）はピリオドも含めて 1 語、`आई-वडिलांना`（両親に）は 2 つの語とハイフンです。`पुण्यात`（プネーで）の語尾は、
語の一部です。

**ポーランド語:**

```sh
echo "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać." | litsea segment ./models/polish.model
```

```text
Kupił em   książkę   przed   oddziałem   banku   i   chciał by m   ją   przeczytać .
```

`Kupiłem`（私は買った）は動詞とその語尾の 2 語、`chciałbym`（私は…したい）は `chciał`、`by`、`m` の 3 語で、同じ文字で終わる
`oddziałem`（支店〔造格〕）は 1 語です。

**古典チベット語:**

```sh
echo "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།" | litsea segment ./models/classical_tibetan.model
```

```text
འདི་ སྐད་ བདག་ གིས་ ཐོས་པ འི་ དུས་ གཅིག་ ན །
```

**ファイルの処理:**

```sh
cat input.txt | litsea segment ./models/japanese.model > output.txt
```

**URLからモデルを読み込み:**

```sh
echo "テスト文です。" \
  | litsea segment https://example.com/models/japanese.model
```

## 品詞推定付き分割

`train --pos` で作る品詞モデルは、すべての語に UPOS タグを付けます。`--no-pos` を
付けると、語だけを出力します。

### 出力形式

各単語が `単語/品詞` の形式で出力されます。品詞は UPOS タグセットに準拠します。

```sh
echo "今日はいい天気ですね。" \
  | litsea segment ./models/japanese_pos.model
```

```text
今日/NOUN は/ADP いい/ADJ 天気/NOUN です/AUX ね/PART 。/PUNCT
```

```sh
echo "今日はいい天気ですね。" \
  | litsea segment --no-pos ./models/japanese_pos.model
```

```text
今日 は いい 天気 です ね 。
```

### ファイルの処理

```sh
cat input.txt | litsea segment ./models/japanese_pos.model > output.txt
```

## タブ区切りの出力（`--format tsv`）

`--format tsv` を付けると、`segment` は同じトークンを、空白の代わりにタブで
区切って書き出します。どの言語でも、語の中の空白と、2 つの語の間の空白
トークンを区別できます。次の例では、タブを `|` で表示しています:

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." \
  | litsea segment --format tsv ./models/vietnamese.model | tr '\t' '|'
```

```text
Tôi| |là| |sinh viên| |trường| |Đại học| |Kinh tế| |Hà Nội|.
```

品詞モデルでは、空白トークンも含めて、すべてのトークンが `word/POS` の形になります:

```sh
echo "Tôi là sinh viên trường Đại học Kinh tế Hà Nội." \
  | litsea segment --format tsv ./models/vietnamese_pos.model | tr '\t' '|'
```

```text
Tôi/PRON| /X|là/AUX| /X|sinh viên/NOUN| /X|trường/NOUN| /X|Đại học/NOUN| /X|Kinh tế/PROPN| /X|Hà Nội/PROPN|./PUNCT
```

この出力は、[`evaluate`](evaluate.md) と
[`train`](train.md) が読む空白保持 TSV そのものです
（品詞モデルでは、タグ付きの形式）。モデルの出力を、そのまま
ゴールドとして採点したり、直してゴールドや学習用のコーパスにしたりできます。

トークンの中にタブは書けず、litsea のどのコーパス形式もタブを含むトークンを
表せません。`--format tsv` では、前後の空白を除いた後もタブを含む入力行が
あると、stderr にエラーを出して終了コード 1 で終わります。その前の行は、
`--threads` の有無にかかわらず書き出します:

```sh
printf 'I am here.\nWe\tgo.\n' | litsea segment --format tsv ./models/english.model | tr '\t' '|'
```

```text
I| |am| |here|.
Error: input line 2 contains a tab, which --format tsv cannot write inside a token; replace the tabs first (for example with tr '\t' ' ')
```

先にタブを置き換えてください（例:
`tr '\t' ' ' < input.txt | litsea segment --format tsv ...`）。
`--format tsv` を付けなければ、タブもほかの文字と同じように分割します。

## バッチ分割の並列化（`--threads`）

文どうしは独立なので、エンジンを変更することなくバッチスループットを
コア数でスケールできます: 入力行をチャンク単位で読み込み、各チャンクを
ワーカーへ分配し（各ワーカーは自分専用の再利用バッファを保持）、出力は
厳密に入力順で書き出します。

```sh
litsea segment --threads 8 ./models/japanese.model < corpus.txt > segmented.txt
```

`--threads 1`（既定値）は従来の逐次ループそのものを使います。
なお `cargo bench -- external_corpus` はシングルスレッドの**エンジン**
計測のままです — CLI レベルのスレッドスケーリングとエンジンスループットは
別の数値であり、直接比較しないでください
（[ベンチマーク](../advanced/benchmarking.md)を参照）。

## ユーザー辞書（`--user-words`）

ユーザー辞書は、再学習なしで登録語を 1 トークンとして出力させます（issue #263）。
ファイルは 1 行 1 語の UTF-8 です。ファイル先頭のバイトオーダーマーク（BOM）は
無視します（issue #275）。それ以外は行末の改行だけを取り除くので語は書かれた文字を
すべて保ちます（入力と同じく Unicode NFC で比べます。[入力の正規化](../litsea/segmenter.md#入力の正規化)を参照）。
空行は読み飛ばし、コメント構文はありません。1 文字の語は、タグがなければ
無視されます。語の後ろに TAB と、品詞モデル用の UPOS タグを続けることもできます
（[タグ付きの語](#タグ付きの語)を参照）。

```sh
printf '雪だるま\n新幹線\n' > words.txt
printf '雪だるまを作る\n新幹線で帰る\n' \
  | litsea segment --user-words words.txt ./models/japanese.model
```

```text
雪だるま を 作る
新幹線 で 帰る
```

辞書なしでは `japanese.model` は `雪 だる ま を 作る` と `新 幹線 で 帰る` を
出力します。辞書は品詞モデルでも使え（タグなしの語は他の語と同じようにタグ付け
されます。この例では `雪だるま/NOUN を/ADP 作る/VERB`）、`--threads` でも
出力は逐次実行とバイト単位で同一です。

日本語や中国語のように、語が文字の連なりの中で分かれる言語では、照合は文脈を見ません。登録語はその文字列が
現れる場所すべてに適用されるため、`って` のような 2 文字の断片を語として登録
すると、それを含む他の語をすべて壊します。短い語や曖昧な語を含む辞書には
`--user-words-gate RATIO` を使うと、語が覆すモデルの margin の割合が `RATIO`
以下のときだけ出現箇所を適用します。`--user-words-gate 0` では上の例はモデル
自身の `雪 だる ま を 作る` になります。そこではモデルがこの語に同意していない
ためです。

英語や韓国語のように、語が文字・数字・結合文字・ゼロ幅接合子と非接合子の連なりを丸ごと組み合わせたもの
である言語（[言語間の違い](../language-support/overview.md#言語間の違い)を参照）では、出現はそうした連なりの端で始まり、端で終わる必要があります
（issue #357）。`New York` は読点の前では適用されますが、`New Yorkshire` の
中では適用されません。

```sh
printf 'New York\n' > words.txt
printf 'I visited New York, then left.\nI visited New Yorkshire.\n' \
  | litsea segment --user-words words.txt ./models/english.model
```

```text
I   visited   New York ,   then   left .
I   visited   New   Yorkshire .
```

意味論の全体は [Segmenter](../litsea/segmenter.md)（「ユーザー辞書」）を参照
してください。

### タグ付きの語

行には、TAB の後ろに UPOS タグを書けます（`語<TAB>UPOS`、issue #264）。
品詞モデルでは、タグ付きの語のトークンすべてに、タガーのタグの代わりに登録された
タグを付けます。モデルの語彙表がタグを固定していても、タガーが決めるはずでも
同じです。それ以外のトークンはタガーのタグのままです。タグを出力しないときは、登録したタグは
何も変えません。

```sh
printf 'チャットGPT\tPROPN\nポケモン\tPROPN\n雪だるま\n' > words.txt
printf 'チャットGPTに聞く\nポケモンを集める\n雪だるまを作る\n' \
  | litsea segment --user-words words.txt ./models/japanese_pos.model
```

```text
チャットGPT/PROPN に/ADP 聞く/VERB
ポケモン/PROPN を/ADP 集める/VERB
雪だるま/NOUN を/ADP 作る/VERB
```

タグなしで登録すると、`チャットGPT` と `ポケモン` は `NOUN` になります。
`--user-words-gate` が却下した出現箇所や、そうした連なりの中にあるため候補にならない出現箇所でも、モデルが結局登録どおりに切り出せば
タグが付きます。

タグ付きの 1 文字の語（issue #276）は境界を変えません。その 1 文字ちょうどの
トークンだけにタグが付き、長いトークンの中にある同じ文字はタガーのタグのままです。
1 文字の名前や、学習データにない記号に向いています:

```sh
printf '楓\tPROPN\n★\tSYM\n' > words.txt
printf '楓が笑った。\n★が三つ付いた。\n' \
  | litsea segment --user-words words.txt ./models/japanese_pos.model
```

```text
楓/PROPN が/ADP 笑っ/VERB た/AUX 。/PUNCT
★/SYM が/ADP 三/NUM つ/NOUN 付い/VERB た/AUX 。/PUNCT
```

このファイルがなければ、モデルは `楓/NOUN` と `★/PUNCT` を出力します。タグは
文脈を見ないので、`で` や `に` のような機能語を登録すると、文の中での役割に
かかわらず、すべての文でタグが置き換わります。タグのない 1 文字の語は無視されます。

行は最初の TAB で分けます。タグは前後の空白を取り除いてから（末尾の CR や空白は
受け付けます）解釈し、大文字で書いた 17 個の UPOS タグのどれかでなければなりません。
語そのものは今までどおり書かれたとおりに扱います。同じ語を複数の行に書けますが、異なる
タグを付けるとエラーになり、タグなしで繰り返した行はタグを保ちます。ファイルは
どのモデルでも検査し、エラーには行番号が付きます:

| 行 | エラー |
| --- | --- |
| `<TAB>NOUN` | TAB の前の語が空 |
| `word<TAB>NOUN<TAB>X` | 列が多すぎる |
| `word<TAB>` | UPOS タグが空 |
| `word<TAB>Noun` | 未知の UPOS タグ |
| `word<TAB>PROPN` の後の `word<TAB>NOUN` | 同じ語に 2 つの行で異なるタグ |

```text
Error: user dictionary words.txt, line 2: unknown UPOS tag "Noun" (expected one of ADJ, ADP, ADV, AUX, CCONJ, DET, INTJ, NOUN, NUM, PART, PRON, PROPN, PUNCT, SCONJ, SYM, VERB, X)
```

## 注意事項

- Litsea 0.20 以前のモデルは言語名を持たないので、エラーになります（[互換性](../advanced/model-file-format.md#互換性)を参照）
- CLIは非同期のURI APIを通じてモデルを読み込み、TLS（rustls）を使用したHTTP/HTTPSをサポートしています。ライブラリには同期的なローカル読み込み（`Model::open`）も用意されています
- モデルURIには、ファイルパス、`file://` の URI、`http://` / `https://` の URL を使えます。それ以外のスキームは `Error: invalid input: Invalid model scheme: <scheme>` で失敗します
