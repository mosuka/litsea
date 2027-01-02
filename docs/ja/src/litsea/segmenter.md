# Segmenter

`Segmenter` は、[`Model`](model.md) を使ってテキストを語に分けます。品詞モデルなら、UPOS タグも付けます。

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese.model"))?);
assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
```

## コンストラクタ

### `Segmenter::new`

```rust
pub fn new(model: Model) -> Self
```

モデルの言語の Segmenter を作ります。このとき、重みを `segment` が読む表へ変換します（[予測パイプライン](../algorithm/prediction-pipeline.md#コンパイル済みスコアリングテーブル)を参照）。Segmenter は 1 つだけ作り、すべてのテキストに使ってください。分割しても変化しないので、スレッド間で共有できます。

## メソッド

### `segment`

```rust
pub fn segment(&self, sentence: &str) -> Vec<String>
```

文を単語に分割します。空の入力に対しては空のベクターを返します。

```rust
let tokens = segmenter.segment("これはテストです。");
// ["これ", "は", "テスト", "です", "。"]
```

内部的には [`segment_into`](#segment_into--segmentbuffer) の薄いラッパーで、
呼び出しごとに新しいバッファを使い、各 range を所有 `String` として
実体化します — 採点実装は 1 つだけです。

### `segment_into` / `SegmentBuffer`

```rust
pub struct SegmentBuffer { /* 内部のスクラッチ + 出力ストレージ */ }

impl SegmentBuffer {
    pub fn new() -> Self
}

impl Segmenter {
    pub fn segment_into<'b>(
        &self,
        sentence: &str,
        buf: &'b mut SegmentBuffer,
    ) -> &'b [(usize, usize)]
}
```

`segment` のアロケーションフリー版です（issue #184）。返される各
`(start, end)` ペアは `sentence` へのバイト範囲（`&sentence[start..end]`
がトークン）で、出現順に並び、文を過不足なく敷き詰めます。バッファは
呼び出しごとに必要なアロケーション（コンテキスト配列・スコアバッファ・
タグスクラッチ・出力 range）をすべて所有するため、バッチ処理で 1 つの
バッファを使い回すと、定常状態では分割が一切アロケートしなくなります。
空の入力には空のスライスを返します。

公開スループット水準ではこれが効きます: `segment` はトークンごとに
`String` を 1 つ確保し（バッチ処理では毎秒数百万個）、さらに呼び出し
ごとのスクラッチも確保します — 計測ではバッチプロファイルの約 1/4 が
アロケータ系でした。バッファは借用を持たないプレーンなデータなので、
文・モデル・言語をまたいで再利用できます。並列処理ではスレッドごとに
1 つのバッファを使ってください。

```rust
use litsea::segmenter::{SegmentBuffer, Segmenter};

let mut buf = SegmentBuffer::new();
for line in lines {
    for &(start, end) in segmenter.segment_into(line, &mut buf) {
        let token: &str = &line[start..end];
        // アロケーションなしでトークンを参照・出力
    }
}
```

### 入力の正規化

同梱のモデルは Unicode NFC のテキストで学習しています。ベトナム語のモデルは
VTB で学習しており、VTB は `oa`・`oe`・`uy` で終わる音節の声調記号を 1 つ目の
母音に置きます（`hòa`、`khỏe`、`thủy`）。`segment_into`（したがって
`segment`、`segment_with_pos`、すべてのバインディング）は、各文をこの形にして
から採点します（issue #359）。

- NFC でない文は、採点の前に NFC に正規化します。正規化しないと、分解された
  文字（`e` と結合アクセント）はモデルにとって別の文字になり、NFD のテキストは
  ばらばらに分かれます。
- ベトナム語の Segmenter は、`oa`・`oe`・`uy`（`q` の後の `uy` を除く）で
  終わる開音節の声調記号を、2 つ目の母音から 1 つ目の母音に移します（`hoà` を
  `hòa` に、`khoẻ` を `khỏe` に、`thuỷ` を `thủy` に）。
- ペルシア語の Segmenter は、アラビア語用の文字 `ي`（U+064A）、`ى`（U+0649）、
  `ك`（U+0643）を、学習データの文字であるペルシア語の `ی` と `ک` として読みます
  （issue #463）。
- ヘブライ語とトルコ語の Segmenter は、曲がった二重引用符（`“`、`”`、`„`、`‟`）と
  ヘブライ語のゲルシャイム `״`（U+05F4）を `"` として、曲がった一重引用符（`‘`、`’`、
  `‚`、`‛`）とゲレシュ `׳`（U+05F3）を `'` として読みます。学習データの記号に合わせる
  ためで、`Ankara’da` は `Ankara'da` として読みます（issue #442、#476）。
- ルーマニア語の Segmenter は、セディーユの付いた `ş`・`ţ` を、コンマの付いた `ș`・`ț` として読み、
  ハイフン U+2010 と U+2011 を `-` として読みます（issue #466）。

入力そのものは書き換えません。範囲は呼び出し元の文字列を指し、トークンは入力の
文字のままです。合成で入力の複数の文字が 1 文字になるときは、その結果を含む
トークンが元の文字をすべて含みます。モデルがそのまとまりの中に境界を置いた
ときは、境界をまとまりの終わりに移します。もとから NFC で、移す声調記号も
置き換える文字や記号も無い文は、そのまま採点され、これまでと同じに分かれます。

```rust
// vietnamese.model。結合記号で書いた（NFD の）"Việt" も、NFC と同じく
// 1 語になり、トークンは入力の文字のままです。
segmenter.segment("Vie\u{0302}\u{0323}t Nam là một quốc gia .");
// ["Vie\u{0302}\u{0323}t Nam", " ", "là", " ", "một", " ", "quốc gia", " ", "."]
segmenter.segment("Học sinh khoẻ mạnh .");
// ["Học sinh", " ", "khoẻ mạnh", " ", "."]
```

大文字・小文字と、全角・半角は正規化しません。

学習も、コーパスの文を同じ形にしてから読みます（issue #548）。そのため、コーパスはどの
書き方でもかまいません（[コーパスの形式](../training-guide/preparing-corpus.md#コーパスの形式)を参照）。

### 絵文字

絵文字には、複数の文字でできたものがあります。肌の色の付いたもの（`👍🏽`）、
異体字セレクターの付いたもの（`❤️`）、キーキャップ（`1️⃣`）、タグの付いたもの、
2 字で表す国旗（`🇯🇵`）、ゼロ幅接合子でつないだもの（`👩‍💻`）です。どの言語でも、
その途中には境界を置きません（issue #591）。学習データにほとんど出てこないためです。
2 つの字の間にあるゼロ幅接合子の両側にも、境界を置きません。続けて書いた別々の絵文字の間など、
ほかの位置は、この規則がないときと同じように、モデルが決めます。

```rust
// japanese.model
segmenter.segment("旅行に行きたい👍🏽👩\u{200D}💻🇯🇵");
// ["旅行", "に", "行き", "たい", "👍🏽", "👩\u{200D}💻", "🇯🇵"]
```

[ユーザー辞書](#ユーザー辞書)の語は、この規則より優先します。`👍` とその前の文字を
1 語として登録すると、肌の色は別のトークンになります。

### `char_type`

```rust
pub fn char_type(&self, c: char) -> &'static str
```

文字を言語固有の文字種コードに分類します（`Language::char_type` に委譲します）。

```rust
// japanese.model
assert_eq!(segmenter.char_type('あ'), "I");  // Hiragana
assert_eq!(segmenter.char_type('漢'), "H");  // Kanji
assert_eq!(segmenter.char_type('A'), "A");   // ASCII
```

### アクセサ

```rust
pub fn language(&self) -> Language
pub fn kind(&self) -> ModelKind
```

モデルの言語と種類を返します。語に品詞を付けられるのは、種類が `ModelKind::Pos` の Segmenter だけです。

## 品詞タグ付け

### `segment_with_pos`

```rust
pub fn segment_with_pos(&self, sentence: &str) -> Result<Vec<(String, Upos)>>
```

`segment` とまったく同じように文を語に分け、それぞれに UPOS タグを付けます（[二段構成タグ付け](../algorithm/two-stage-tagging.md)を参照）。ユーザー辞書がタグ付きで登録した語には、代わりにそのタグを付けます（[タグ](#タグ)を参照）。それ以外の空白だけの語は、全角の空白やタブも含めて、どのモデルでも `Upos::X` になります（issue #597）。

**エラー**: モデルが分割モデルなら `LitseaError::PosUnavailable` を返します。空の文には、どのモデルでも空のベクターを持つ `Ok` を返します。

```rust
use std::path::Path;

use litsea::{Model, Segmenter};

let segmenter = Segmenter::new(Model::open(Path::new("./models/japanese_pos.model"))?);
let tokens = segmenter.segment_with_pos("これはテストです。")?;
// [("これ", Upos::PRON), ("は", Upos::ADP), ("テスト", Upos::NOUN),
//  ("です", Upos::AUX), ("。", Upos::PUNCT)]
```

`segment_with_pos` は、`segment` が `segment_into` を包むのと同じく、呼び出しごとに新しいバッファで下の `segment_with_pos_into` を呼ぶ薄い包みです。

### `segment_with_pos_into`

```rust
pub fn segment_with_pos_into<'b>(
    &self,
    sentence: &str,
    buf: &'b mut SegmentBuffer,
) -> Result<(&'b [(usize, usize)], &'b [Upos])>
```

`segment_with_pos` のアロケーションフリー版です（issue #318）。`segment_into` が `segment` に対してそうであるのと同じ関係です。`segment_into` と同じトークンのバイト範囲（出現順に並び、文を過不足なく敷き詰める）と、範囲ごとに 1 つのタグを、どちらもバッファから借用して返します。タグは、ユーザー辞書のタグも含めて `segment_with_pos` と同じです。タグ付けは、境界分類器がバッファに残した文字と文字種を読み、所有された単語から作り直しません。1 つのバッファをバッチ処理で使い回すと、定常状態ではタグ付けも一切アロケートしなくなります。`litsea segment` コマンドは、スレッドごとに 1 つのバッファでこれを使います。

**エラー**: `segment_with_pos` と同じく、モデルが分割モデルなら `LitseaError::PosUnavailable` を返します。空の文には、空のスライス 2 つを持つ `Ok` を返します。

```rust
use litsea::segmenter::{SegmentBuffer, Segmenter};

let mut buf = SegmentBuffer::new();
for line in lines {
    let (ranges, tags) = segmenter.segment_with_pos_into(line, &mut buf)?;
    for (&(start, end), tag) in ranges.iter().zip(tags) {
        let token: &str = &line[start..end];
        // トークンとタグをアロケーションなしで書き出し・検査
    }
}
```

## ユーザー辞書

`UserDictionary`（issue #263）は、入力に現れた場所で 1 トークンとして出力する語の集合で、任意に設定できます。モデルを変えるものではなく、境界判定への制約です。モデルは引き続きすべての位置を採点し、辞書は出現箇所の両端（境界を強制）と内側（非境界を強制）の判定を上書きします。語には、`segment_with_pos` がそのトークンに付ける UPOS タグを持たせることもできます（issue #264、[タグ](#タグ)を参照）。本節の出力例は `japanese.model` によるもので、タグの例は `japanese_pos.model` によるものです。

### `UserDictionary`

```rust
pub struct UserDictionary { /* private */ }

impl UserDictionary {
    pub fn new() -> Self
    pub fn from_words<I, S>(words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>
    pub fn add(&mut self, word: &str) -> bool
    pub fn add_with_pos(&mut self, word: &str, pos: Upos) -> bool
    pub fn contains(&self, word: &str) -> bool
    pub fn pos(&self, word: &str) -> Option<Upos>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn set_gate(&mut self, gate: Option<f64>) -> Result<()>
    pub fn gate(&self) -> Option<f64>
}
```

語は Unicode スカラー値をキーとする trie に、Segmenter が入力を採点するときの形で格納されます（[入力の正規化](#入力の正規化)を参照）。NFC にそろえるので、NFD で書いた語も NFC のテキストに当たり、その逆も当たります。ベトナム語の Segmenter では声調記号も同じように移すので、`hoà` と `hòa` は 1 つの語で、ペルシア語の Segmenter では `كتاب` と `کتاب` が 1 つの語です（そのために `with_user_dictionary` と `set_user_dictionary` が辞書を作り直し、1 つになった 2 語は `len` で 1 つと数えます）。`contains` と `pos` も同じように比べます。大文字小文字の同一視と、全角半角の正規化は行いません。語に空白を含めることもできます。韓国語や英語のように、モデルが空白をトークンとして出力する言語では、そのような語は空白を含む 1 トークンになります。1 文字の語には結合すべき内側がないため、`add` は格納せずに `false` を返し、`add_with_pos` はタグだけのエントリとして格納します（[1 文字のエントリ](#1-文字のエントリ)を参照）。どちらも、登録済みの語に対しては `false` を返します。`len` と `contains` は 1 文字のエントリも数えます。この型は `litsea::UserDictionary` として再エクスポートされています。

### 意味論

- 登録語の出現箇所は厳密に 1 トークンとして出力されます。先頭文字の前と末尾文字の後に境界を強制し、内側には境界を置きません。
- 強制した判定は、モデルの判定と全く同じようにモデルの境界タグ履歴（`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*` 特徴量）に入るため、語の後ろの位置は一貫した特徴量で採点されます。`korean.model` や `english.model` のようなタグ非依存（pointwise）モデルでは、辞書の影響は出現箇所そのものに限られます。ただしベトナム語は例外で、1 つだけの空白の一方のすき間に強制した判定をもう一方のすき間にも写すので、2 つのすき間は 1 つの判定のままです（[ベトナム語: 空白を 1 回で判定する](../language-support/vietnamese.md#空白を-1-回で判定する)を参照）。また、ベトナム語のモデルが文の端にある空白や連続する空白に置く境界よりも、辞書の判定が優先します。日本語や中国語など [6 つの言語](../language-support/overview.md#空白を入れずに書く言語の空白)で、セグメンターがどの空白の両側にも置く境界よりも優先します。`Michael Jackson` を登録した中国語の Segmenter では、これが 1 つのトークンになります。Segmenter が[語の途中の大文字](../language-support/overview.md#語の途中の大文字)の前を切らない規則よりも優先し、`Tube` を登録した日本語の Segmenter では、`YouTube` が `You` と `Tube` になります。
- 重なった出現箇所は leftmost-longest で解決します。左から走査し、現在位置から始まる最長の登録語が勝ち、その後ろから照合を再開します。
- 英語・ベトナム語・韓国語のように、語が単位を丸ごと組み合わせたものである言語では、出現箇所は単位の境界で始まり、単位の境界で終わる必要があります（issue #357。どの言語かは[言語間の違い](../language-support/overview.md#言語間の違い)にあります）。単位は文字・数字・結合文字（U+0300〜U+036F と、ヘブライ語のアクセント記号 U+0591〜U+05AF）・ゼロ幅接合子と非接合子（U+200D、U+200C）の最長の連なりで、ヘブライ語では、それらにはさまれた引用符とアポストロフィも含みます（`צה"ל`）。単位の境界は文の先頭と末尾、および空白・句読点などの他の文字に接する位置です。単位は、たとえばベトナム語では音節、韓国語では語節なので、単位の中の出現はそもそも候補になりません。gate の比較にも leftmost-longest にも加わりません。`New York` を登録すると、`english.model` は `I visited New York, then left.` では `New York` を 1 トークンにしますが、`New Yorkshire` には手を付けません。`an ninh` は `ban ninh` を分けず、`현대` は語節 `현대증권` を分けません。そのため、韓国語の名詞を助詞から切り離すための登録（`현대에서` の中の `현대`）も適用されません。
- 日本語や中国語などのほかの言語では、語が文字の連なりの中で分かれるため、照合は文脈を見ません。登録語はその文字列が現れる場所すべてに適用されるため、`って` や `いま` のような 2 文字の断片を語として登録すると、それを含む他の語をすべて壊します。語全体を登録し、短い語を含む辞書では後述の gate を検討してください。
- タグなしで登録した語は、`segment_with_pos` で他の語と同じようにタグ付けされます。語彙表がその表層を知っていれば語彙表で、知らなければ stage-2 タガーの全候補 argmax で決まります。`add_with_pos` で登録したタグは、そのどちらよりも優先します（[タグ](#タグ)を参照）。
- 空の辞書、登録語が一度も現れない（単位の境界の規則がある言語では、単位の中にしか現れない）辞書、1 文字のエントリだけの辞書では、`segment` の出力は辞書なしの分割とバイト単位で同一です。

### Gate

`set_gate(Some(ratio))` を設定すると、出現箇所は **flip ratio** が `ratio` 以下のときだけ適用されます。flip ratio は、語が制約する位置のうち制約なしの判定を覆す位置のモデルスコアの絶対値の和を、語が制約するすべての位置の絶対値の和で割ったものです。`0.0..=1.0` に収まり、モデルごとの調整は不要です。`0.0` はモデルがすでに同意している場所だけに語を適用し、`1.0` はすべてに適用し、`None`（既定）は判定を省きます。`0.0..=1.0` の外の値（または NaN）は `LitseaError::InvalidInput` で拒否されます。

Segmenter がどの空白の両側にも境界を置く言語（[空白を入れずに書く言語の空白](../language-support/overview.md#空白を入れずに書く言語の空白)を参照）では、その境界も、モデルのスコアを持つモデルの判定として数えます。そのため、`New York` を登録して gate を `0.0` にしても、`chinese.model` の出力は 3 つのトークンのままです。[語の途中の大文字](../language-support/overview.md#語の途中の大文字)の前の位置も同じで、境界なしの判定として数えます。

gate は短い語や曖昧な語を含む辞書のためのものです。`中野` を登録して gate を `0.0` にすると、`山中野球部` は `山中 | 野球 | 部` のまま（そこではモデルの `中野` に対する margin が大きい）ですが、`私の名前は中野です` では引き続き `中野` が 1 トークンになります（モデルが同意している）。gate なしでは両方の文に語が適用されます。

タグ依存モデルでは、候補を含む文に限り逐次採点パスが 1 回余分にかかります — 比較対象となる制約なしの判定は、前の位置が強制するかもしれない語を考慮せずに計算されるため、近似であることを明記しておきます。pointwise モデルでは追加コストはありません。

### タグ

`add_with_pos(word, pos)` は、2 文字以上の語を `add` と全く同じように登録し（分割への制約も同じです）、その語に UPOS タグを付けます（issue #264）。1 文字の語はタグだけのエントリになります（[1 文字のエントリ](#1-文字のエントリ)を参照）。登録済みの語に対して呼ぶとタグを設定し、前のタグがあれば置き換えます。`add` がタグを消すことはありません。`pos(word)` は登録されたタグを返し、未登録の語やタグなしの語には `None` を返します。

`segment_with_pos` では、表層がタグ付きの語と一致するトークンすべてに、登録されたタグを付けます。語彙表の固定タグと stage-2 タガーのどちらよりも優先し、それ以外のトークンはタガーのタグのままです。stage-2 タガーは各語を、その語自身の表層と前後の文字から採点し、他の語のタグは使わないため、登録したタグが他のトークンのタグを変えることはありません。

- 照合が文脈を見ない言語では、gate なしなら、タグが付くトークンは、辞書が強制した出現箇所とちょうど一致します。
- gate が却下した出現箇所や、単位の中にあるため候補にならない出現箇所でも、モデルが結局登録どおりに切り出せばタグが付きます。たとえば、受理された隣の語の強制した境界で、その語が切り出される場合や、`english_pos.model` が `don't` を自分で `do n't` に分けるので、`VERB` として登録した `do` にそこでタグが付く場合です。トークンとして出てこない出現箇所にはタグは付きません。
- `segment` と `segment_into` はタグを無視します。タグを持たない辞書では、`segment_with_pos` の処理は増えません。

```rust
use std::path::Path;

use litsea::{Model, Segmenter, Upos, UserDictionary};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;

let mut dictionary = UserDictionary::new();
dictionary.add_with_pos("チャットGPT", Upos::PROPN);
let segmenter = Segmenter::new(model).with_user_dictionary(dictionary);
let tokens = segmenter.segment_with_pos("チャットGPTに聞く")?;
// [("チャットGPT", Upos::PROPN), ("に", Upos::ADP), ("聞く", Upos::VERB)]
// タグなしで登録すると ("チャットGPT", Upos::NOUN)、
// 辞書なしでは ("チャット", Upos::NOUN), ("GPT", Upos::NOUN) になります。
```

### 1 文字のエントリ

1 文字の語には結合すべき内側がないので、分割を制約できず、`add` は無視します。`add_with_pos` は、タグだけのエントリとして登録します（issue #276）。

- 照合の対象になりません。境界を強制せず、`segment` と `segment_into` の出力はエントリがない場合と同じで、gate も関係しません。
- `segment_with_pos` では、その 1 文字ちょうどのトークンに登録したタグが付きます。長いトークンの中にある同じ文字はタガーのタグのままです。そのため、エントリが効くかどうかは、モデルがその文字を 1 トークンとして切り出すかで決まります。
- ほかのタグと同じく文脈を見ないので、文によってタグが変わらない語に向いています。1 文字の名前や、学習データにない記号がその例です。`で` や `に` のような機能語を登録すると、文の中での役割にかかわらず、すべての出現のタグが置き換わります。UD の test セットからこの方法でタグを選ぶと、held-out の文では効果がなく、中国語と韓国語ではタグの正しいトークンが減りました（issue #276）。

```rust
use std::path::Path;

use litsea::{Model, Segmenter, Upos, UserDictionary};

let model = Model::open(Path::new("./models/japanese_pos.model"))?;

// 上の例と同じ準備で、辞書だけをこれに替えた場合:
let mut dictionary = UserDictionary::new();
dictionary.add_with_pos("楓", Upos::PROPN);
let segmenter = Segmenter::new(model).with_user_dictionary(dictionary);
let tokens = segmenter.segment_with_pos("楓が笑った。")?;
// [("楓", Upos::PROPN), ("が", Upos::ADP), ("笑っ", Upos::VERB),
//  ("た", Upos::AUX), ("。", Upos::PUNCT)]
// エントリがなければ、名前は ("楓", Upos::NOUN) になります。
```

### `with_user_dictionary` / `set_user_dictionary` / `user_dictionary`

```rust
pub fn with_user_dictionary(self, dictionary: UserDictionary) -> Self
pub fn set_user_dictionary(&mut self, dictionary: Option<UserDictionary>)
pub fn user_dictionary(&self) -> Option<&UserDictionary>
```

辞書の設定・差し替え・解除と参照を行います。コンパイル済みのスコア表には関与しないためいつでも低コストで変更でき、辞書なしの分割ホットパスは 1 文につき 1 回の判定だけです。

```rust
use std::path::Path;

use litsea::{Model, Segmenter, UserDictionary};

let model = Model::open(Path::new("./models/japanese.model"))?;
let segmenter = Segmenter::new(model)
    .with_user_dictionary(UserDictionary::from_words(["雪だるま", "新幹線"]));
let tokens = segmenter.segment("雪だるまを作る");
// ["雪だるま", "を", "作る"]   （辞書なしでは ["雪", "だる", "ま", "を", "作る"]）
```
