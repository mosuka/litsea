# 新しい言語の追加

Litseaの多言語フレームワークは、容易に拡張できるよう設計されています。本ガイドでは、新しい言語のサポートを追加する方法を説明します。コード例はタイ語の追加（issue #332）を示し、本文では英語の追加（issue #194）、古典中国語の追加（issue #334）と、データが UD ツリーバンクではないラオ語の追加（issue #388）も参照します。

## 手順の概要

1. `language.rs` に言語を追加
2. 言語のファイルを作り、設定を書く
3. 文字タイプ判定関数を作成
4. 種別コードを定義
5. WC・TW・QW・SY特徴量の有無を決定
6. コーパスプロトコルを選択（スペース区切りまたは空白保持 TSV）
7. 同梱分割モデルを学習（binary-perceptron 畳み込み手順）
8. 任意で二段構成 POS モデルを学習
9. held-out 評価用ゴールドファイルを追加
10. テストを追加

## 手順1: `language.rs` に言語を追加

言語に必要なものは、すべて `litsea/src/language/` の下にあるその言語のファイル（手順 2）に書きます。`litsea/src/language.rs` は言語を並べるだけです。`mod` の行、`Language` 列挙型の末尾のバリアント、`Language::ALL` の末尾の要素、`Language::spec()` のアームを追加します。

```rust
mod thai;                                   // ← 手順2のファイル

#[non_exhaustive]
pub enum Language {
    #[default]
    Japanese,
    Chinese,
    Korean,
    English,
    Thai,                                   // ← new language
}

impl Language {
    pub const ALL: &'static [Language] = &[
        // ...
        Language::Thai,                     // ← new language
    ];

    fn spec(self) -> &'static LanguageSpec {
        match self {
            // ...
            Language::Thai => &thai::SPEC,  // ← new language
        }
    }
}
```

- この列挙型に `#[non_exhaustive]` が付いているのは、まさに新しい言語の追加が想定されているためです。したがってバリアントの追加は、下流クレートにとって破壊的変更にはなりません。
- `Display`、`FromStr`、`ParseLanguageError` のメッセージに加え、バインディングの言語の一覧と CLI のヘルプも `ALL` から作られます。`ALL` の順序はバリアントの順序と同じでなければならず、コンパイル時に確かめられます。必ず末尾に追加してください。C・Go・.NET・Java のバインディングは言語をその位置で番号付けしており、公開した番号は変えられません。
- `spec()` にはワイルドカードアームがないため、設定のないバリアントはコンパイルできません。`ALL` に書き忘れた言語はコンパイルが通るので、手順 10 のテスト `check_listed()` で検出します。

## 手順2: 言語のファイルを作成

`litsea/src/language/<language>.rs` を作り、その言語の設定（`LanguageSpec`）を書きます。

```rust
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "thai",
    code: "th",
    type_codes: TYPE_CODES,
    classify: thai_char_type_id,
    rewrite: None,
    space_type_id: Some(8),
    syllable_mark_type_id: None,
    user_words_at_unit_boundaries: false,
    templates: TemplateSet {
        wc: false,
        tw: true,
        qw: true,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    separate_spaces: true,
    capitals_inside_words: true,
};
```

| フィールド | 決めること |
|-----------|-----------|
| `name`、`code` | `FromStr` が受け付ける名前。`Display` は `name` を出力する。`code` は ISO 639-1 のコードで、ない言語では ISO 639-3 のコード |
| `type_codes`、`classify`、`space_type_id` | 文字種（手順 3 と 4） |
| `rewrite` | 入力の文字を、モデルの学習に使った形にそろえる `normalize.rs` の関数。たとえば、ペルシア語のテキストに混ざるアラビア語用の文字をペルシア語の文字に、古いルーマニア語のテキストの `ş` を `ș` にする。セグメンターはその形で採点し、語は入力の文字のまま返す。学習も、コーパスをその形にして読む。ほとんどの言語では `None`。NFC への正規化は、これとは別にすべての言語で行う |
| `syllable_mark_type_id` | チベット語の tsheg のように、各音節の後に書く記号の文字種。`SY` テンプレートは、空白の前後ではなくこの記号の後のすき間で働く。そうした記号のない言語では `None` |
| `user_words_at_unit_boundaries` | ユーザー辞書の語が、文字の連なりの端で始まり端で終わる必要があるか。英語や韓国語のように、語が単位の全体からなる言語では true |
| `templates` | 省略可能なテンプレートのグループ（手順 5） |
| `joint_spaces` | 空白の前後の 2 つのすき間をまとめて判定するか（手順 6） |
| `separate_spaces` | どの空白も、モデルに判定させずにセグメンターが独立したトークンにするか（手順 6）。`joint_spaces` と同時には使わない |
| `capitals_inside_words` | 小文字の直後の大文字を、モデルに判定させずにセグメンターが語の途中とするか（`YouTube`。手順 6）。そうした大文字で始まる語がない言語は、どれも true |

`LanguageSpec` には既定値がないため、フィールドを書き忘れるとコンパイルエラーになり、暗黙のデフォルトにはなりません。それぞれを選んだ理由と計測の結果を、フィールドの横のコメントに書いてください。

## 手順3: 文字タイプ判定関数を作成

新しい言語の文字を**種別 ID**（type id）に分類する関数を定義します。ID は言語の種別コードの順序付きテーブル（手順 4）へのインデックスです: 共通クラスは固定インデックス（"O" = 0、"P" = 1、"A" = 2、"N" = 3）を占め、言語固有クラスは 4 から続きます。分類は文字範囲に対する `match` 式で直接行います（正規表現は使いません）。**最初にマッチしたアーム**が種別を決定します。

```rust
fn thai_char_type_id(c: char) -> u8 {
    match c {
        '\u{0E01}'..='\u{0E2E}' => 4,                           // "C"
        '\u{0E40}'..='\u{0E44}' => 5,                           // "L"
        '\u{0E30}' | '\u{0E32}' | '\u{0E33}' | '\u{0E45}' => 6, // "F"
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 7, // "M"
        ' ' | '\t' | '\u{00A0}' => 8,                           // "W"
        '\u{0E50}'..='\u{0E59}' => DIGIT_TYPE_ID,               // "N"
        // Thai signs written apart from a syllable, ASCII punctuation and
        // General Punctuation (U+2010..U+2027)
        '\u{0E2F}'
        | '\u{0E3F}'
        | '\u{0E46}'
        | '\u{0E4F}'
        | '\u{0E5A}'
        | '\u{0E5B}'
        | '!'..='/'
        | ':'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{2010}'..='\u{2027}' => PUNCT_TYPE_ID, // "P"
        _ => punct_latin_digit(c).unwrap_or(OTHER_TYPE_ID),
    }
}
```

タイ語のクラスは、文字が語の中のどこに置かれうるかを表します: 子音（`C`）、
前置母音（`L`。UD Thai-TUD では語末に来ない）、後置母音（`F`）と結合記号
（`M`。語頭に来ない）です。タイ語を追加する前に本ガイドが示していた例は、
タイ語のクラスが 2 つ（U+0E01--U+0E3A と U+0E40--U+0E4E）で、コードは
6 個しかなく、下記の最小値より 1 つ少ないものでした。dev split でのスコアは
0.45 ポイント低くなりました（30 エポック）。比較は
[タイ語](thai.md#語の中での文字の位置)を参照してください。

英語の `english_char_type_id` は、同じパターンをラテン文字言語に適用した、リポジトリ内のもう 1 つの例です: 「U」（大文字）、「W」（空白）、「Q」（アポストロフィ）を専用クラスとして追加するだけでなく、共通クラス「P」を ASCII 句読点まで**拡張**しています（他の言語では ASCII 句読点は「O」のままです）-- 言語の分類関数は、新しいクラスを `punct_latin_digit()` の後ろに追加するだけでなく、その前段に追加のロジックを自由に重ねることができます。

### 文字タイプ設計のヒント

- 語境界パターンと相関する**言語学的に異なるカテゴリ**を特定する
- **順序は重要** -- 最初にマッチしたものが優先されるため、より具体的なパターンを汎用的なパターンの前に配置する
- **高頻度の機能語**を別のタイプとして検討する（中国語の「F」のように）。あるいは、スペース区切りの言語であれば、実際に境界と相関する句読点・大文字小文字・発音区別符号の違いを検討する（英語の「U」/「W」/「Q」のように）
- 単純な範囲だけでは足りない場合は**アーム本体内の追加ロジック**を使用する（韓国語が받침の有無で音節を分割するためにコードポイント判定を使用しているように）
- 共通の「P」/「A」/「N」クラスには、共有ヘルパー `punct_latin_digit()` を再利用する
- **コード集合は prefix-free に保つ** -- どのコードも他のコードのプレフィックスであってはならない（韓国語の `SN`/`SF` が成立するのは `S` 単独がコードでないためであり、そのため裸の `"S"` は韓国語に限らず**すべての**言語についてユニットテストで拒否されます）。モデルローダは packed 特徴キーへのコンパイル時に連結された種別コードを左から右へデコードするため、prefix-free 性がデコードの一意性を保証します
- **種別テーブルは最低 7 個のコードが必要です。** 共有テストコンテキスト（`packed_model.rs` の `ctx_for`）が `codes.len() >= 7` をアサートしており、英語の 7 コードのテーブルが現状の最小値です。**上限は 16 個です**: 二段構成モデルの stage-2 の単語特徴量は、各 type id を 4 ビットに詰めます（`word_features.rs` の `ts_payload`）。この上限の内側でも、密な特徴量テーブル（`BC`/`UC`/`TC`/`BQ`/`TQ`）はおおよそ `type_count^2` から `type_count^3` に比例して大きくなるため、テーブルを大きくすると分類の粒度と引き換えにモデルサイズとロード時間が増加します
- **ほかの言語の分類を再利用してもよい。** 古典中国語（issue #334）は `chinese_char_type_id` と中国語の種別コードをそのまま使い、テンプレートとモデルは独自のものを持ちます: そのファイルは両方を `super::chinese` から取り込み、設定とテストだけを持ちます。代案はほかの判断と同じく計測で比べてください: 古典中国語では、古典語の機能語の一覧を `F` にしても差はありませんでした。広東語（issue #382）は、中国語の種別コードと分類を、独自の `F` の一覧とともに使います（`cantonese_char_type_id` が一覧を確かめ、なければ `chinese_char_type_id` に任せます）: 広東語の一覧は、中国語の一覧より held-out の単語 F1 を 0.89 ポイント上げました（[広東語](cantonese.md#文字タイプ)を参照）

## 手順4: 種別コードを定義

種別コードの順序付きテーブルを言語のファイルに定義し（インデックス = 種別 ID、共通コードが先頭）、`type_codes` に指定します。`space_type_id` は `"W"` のインデックスで、このクラスのない言語では `None` です。

```rust
const TYPE_CODES: &[&str] = &["O", "P", "A", "N", "C", "L", "F", "M", "W"];
```

`Language::char_type_id()` は、U+FFFF 以下の文字では BMP の表（最初の参照のときに分類関数から作る）を読み、それより上では分類関数を呼びます。`char_type()` は `char_type_id()` と種別コードから導出されるため、文字列コードと数値 ID が乖離することはありません。

## 手順5: WC・TW・QW・SY・WD・KW特徴量の有無を決定

特徴テンプレートは `packed_model.rs`（`TEMPLATES`）に一度だけ定義されています: すべての言語が使う 38 個の基本テンプレートと、省略可能な 6 つのグループ、`WC1`--`WC4`（文字/種別混合テンプレート）、`TW1`--`TW4`（文字 trigram テンプレート、issue #336）、`QW1`--`QW3`（文字 4-gram テンプレート、issue #343）、`SY1`--`SY3`（空白の前後、または各音節の終わりの記号（`syllable_mark_type_id`）の両側の単位全体を読む音節テンプレート、issue #333）です。`sy_wide` は、両側の 2 つ目の単位を読む `SY4`--`SY7`（issue #416）を加えます。5 つ目の `WD1`（issue #463）は、空白や記号で区切られた文字列の全体と、その中でのすき間の位置を読みます。6 つ目の `KW1`--`KW2`（issue #442）は、その文字列の部分が学習コーパスの語かどうかを読みます。`SY`・`WD`・`KW` は、単位の長さが決まっていないため、専用のコード（`syllable.rs`、`whole_word.rs`、`known_words.rs`）を持ちます。`unit_marks` は、`צה"ל` の引用符と `ג'ון` のアポストロフィを、`WD1`・`KW1`・`KW2` が読む文字列に含めます。言語の設定の `templates` が、どの省略可能なグループを使用するかを決定します。タイ語の例:

```rust
templates: TemplateSet {
    wc: false,
    tw: true,
    qw: true,
    sy: false,
    sy_wide: false,
    wd: false,
    kw: false,
    unit_marks: false,
},
```

どの言語もすべてのグループを書きます -- どれかの言語の設定にフィールドのないテンプレートグループを追加するとコンパイルエラーになり、暗黙のデフォルトにはなりません。これは意図的な設計です: 以前のバージョンにはワイルドカードのフォールバックがあり、新しい言語は誰も意図的に決めないまま 38 テンプレート（WCなし）構成になってしまっていました。どの判断も明示的に行い、推測ではなく計測で裏付けてください: held-out の dev split で、各グループのありとなしのモデルを同じエポック数と剪定の範囲で学習し、単語 F1 を比較します（英語での WC の比較は[英語](english.md#wc特徴量なし)に記載されており、WC は「役に立たない」どころか実測で「悪化させる」ことが確認されました -- WCなし 98.68% に対し WCあり 98.65%。タイ語の比較では標準誤差を超える差はありませんでした -- WCなし 82.76% に対し WCあり 82.61%。[タイ語](thai.md#wc特徴量なし)を参照）。issue #336 は、dev の最良の単語 F1 を 1 標準誤差より大きく上げた言語でだけ `TW` を採用しました: タイ語は 4.76 ポイント、日本語と英語は 0.26 と 0.18 ポイント上がり、中国語と韓国語は上がりませんでした（[言語サポート概要](overview.md#tw特徴量を使う言語)を参照）。issue #343 は `QW` をタイ語だけで採用しました: 同じ規則を満たしたのはタイ語と英語（0.90 ポイントと 0.09 ポイント）でしたが、`QW` で学習し直した英語のモデルは test split で 0.01 ポイントしか上がらず、分割の命令数が 14% 増えるため、英語では採用しませんでした（[言語サポート概要](overview.md#タイ語ラオ語だけにqw特徴量がある理由)を参照）。issue #333 は、音節と音節の間に空白を入れて書くベトナム語に `SY` を加えました: dev の単語 F1 は 2.74 ポイント上がりました。issue #416 は、各音節の後に記号を書く古典チベット語に、`sy_wide` とともに `SY` を加えました: 学習から除いたテキストでの単語 F1 は約 3 ポイント上がりました（[言語サポート概要](overview.md#ベトナム語と古典チベット語にsy特徴量がある理由)を参照）。issue #463 は、語の間に空白を入れるものの、代名詞を前の語に続けて書くペルシア語に `WD1` を加えました。こうした言語では、ツリーバンクの語の境界のうち、空白も句読点もないものを数え、その境界だけでもモデルを採点してください: そこでの改善は、単語 F1 にはほとんど表れません（[ペルシア語](persian.md#空白なしで続く語)を参照）。issue #444 はインドネシア語でも `WD1` を使い、ニュースや百科事典にほとんど出てこない付く語のための文を、コーパスに足しています（`litsea-cli/src/corpus/attached.rs`。[インドネシア語](indonesian.md#空白なしで続く語)を参照）。issue #442 は、短い語を次の語に続けて書き、空白で区切られた文字列の 3 分の 1 以上が 2 語以上になるヘブライ語に、`KW1` と `KW2` を加えました: dev の単語 F1 は、`WD1` の上に加えて 1.79 ポイント上がりました（[ヘブライ語](hebrew.md#知っている語)を参照）。issue #476 では、こうした文字列の 5% が 2 語以上であるトルコ語で、より多くの境界を見つけるために、`WD1` なしで使っています（[トルコ語](turkish.md#知っている語)を参照）。動詞の一部の形に代名詞を続けて書くイタリア語は `WD1` を使い（issue #446）、`KW1` と `KW2` は、1 語のままにすべき語を切りすぎるので使いません。こうした差は、小さなツリーバンクの点数には表れにくいので、Wikipedia の文章で、動詞と代名詞からなる語を辞書で見分けて数えました（[イタリア語](italian.md#分割)を参照）。出発点となるヒューリスティックとして: 対象言語の文字タイプに十分な多様性があり WC 特徴量が有益になりそうであれば含める、韓国語や英語の「SN」/「A」や空白が支配的なような低エントロピーなタイプ体系であれば除外する。`TW` と `QW` が最も効くのは、タイ語のように語が長く、少ない種類の文字から組み立てられる言語です -- ただし、どちらを選ぶ場合も同梱モデルにコミットする前に数値で検証してください。

## 手順6: コーパスプロトコルを選択

Litseaは2種類のコーパスプロトコルをサポートしています。同梱のモデルはすべて、1 つ目で学習しています:

- **空白保持 TSV**（`litsea corpus convert` のデフォルト。issue #152）: トークンをタブで区切り、トークン自体がリテラルなスペース `" "` になり得る形式で、元の空白がそのまま学習用の一級特徴量として残ります。単語の間にスペースを入れて書く言語（韓国語、英語など）では、スペースが最も強い境界シグナルです。一部の境界にスペースがある言語（タイ語など）や、語の中にもスペースがある言語（ベトナム語など）もあります。スペースを使わずに書く言語のテキストにも、ラテン文字の語の隣にスペースがあります。
- **スペース区切り**（`--format space`）: 単語を1個のスペースでつなぎ、1行1文とする形式。読みやすい代わりに、テキストの空白が失われます。すると、ラテン文字の 2 語が、途中で切れる 1 語のように並びます。このコーパスで学習した日本語のモデルは `Shakespeare` を（issue #591）、中国語と広東語のモデルは `Microsoft` を途中で切っていました（issue #594。[中国語](chinese.md#学習コーパス)を参照）。

1 つ目の形でコーパスを作り、学習します:

```sh
conllu_file=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
litsea corpus convert "$conllu_file" corpus.tsv
litsea train -l english --tag-free corpus.tsv my.model
```

*単語*をスペースで区切らない言語でも同じです。タイ語のテキストには、句と句、
文と文の間にスペースがあります: UD Thai-TUD の train split では、語境界の
11.3% にスペースがあります。空白区切りコーパスで学習したタイ語モデルは
スペースを一度も目にせず、スペースを含む dev のテキストで単語 F1 が
6.5 ポイント低くなりました。勝ったのはスペースをすべて除いた入力だけで、
それはタイ語のテキストの実際の形ではありません（[タイ語](thai.md#空白保持学習space-preserving-training)を参照）。

ツリーバンクの文の長さも、実際の入力と比べてください。UD
Classical_Chinese-Kyoto はテキストを平均 5.21 文字の文に分けていますが、
古典中国語のテキストは段落の形で現れます。文だけで学習したモデルは、dev の
段落では dev の文よりタグ付き単語 F1 が 3.67 ポイント低くなりました。`litsea corpus convert --paragraphs` は1行1段落で出力します
（[コーパスの準備](../training-guide/preparing-corpus.md#1行1段落)を参照）。
古典中国語のモデルは、文の後に段落をつないだコーパスで学習しています。

英語のように文末の記号の後に空白を置く言語では、`litsea corpus join` で学習用の
文の一部を 1 行につないでください（[コーパスの準備](../training-guide/preparing-corpus.md#1-行に複数の文)を
参照）。つながずに学習した `english.model` は、つないだ test 分割で、行の途中にある
文末のピリオド 965 個のうち 303 個しか切りませんでした。つないで学習すると 958 個に
なります。モデルは、1 行 1 文に加えて、つないだ行でも採点してください。そのうえで、
名前の前の敬称（`Prof. Lee`）を試し、ピリオドが切れるなら、
`litsea corpus augment` の表（`litsea-cli/src/corpus/abbreviations.rs`）にその言語を足し、
文をつなぐ前に実行してください。

ベトナム語（`sinh viên`）のように語がスペースを含みうる場合、その語を
1 トークンのまま保てるのは空白保持コーパスだけで、スペース区切りのコーパス
では分かれてしまいます。ツリーバンクの各スペースの前後の 2 つのすき間を
調べてください: UD Vietnamese-VTB では 2 つのすき間に常に同じラベルが付く
ため、言語の設定の `joint_spaces: true`
がセグメンターにそれらをまとめて判定させます。1 つずつ判定
するモデルはスペースを語にくっつけてしまいます
（[ベトナム語](vietnamese.md#空白を-1-回で判定する)を参照）。
句と句の間にスペースを入れる言語でも、語の中のスペースを語の一部として
残すなら同じことが成り立ちます: 2 つのすき間をまとめて判定すると、ラオ語の
dev の単語 F1 は 0.16 ポイント上がりました（標準誤差 0.03。
[ラオ語](lao.md#特徴量テンプレート)を参照）。

単語の間にスペースを入れずに書く言語で、コーパスにスペースを含む語が 1 つもなければ、代わりに
`separate_spaces: true` にします。どのスペースの両側も、セグメンターが必ず切ります。そうした
コーパスにはスペースが少なく、モデルに任せると一部が語につながります。空白のあるラテン文字の名前のうち、
`classical_chinese.model` が正しく切れたのは 5.2% で、この設定では 89.4% です（issue #594。
[空白を入れずに書く言語の空白](overview.md#空白を入れずに書く言語の空白)を参照）。

`capitals_inside_words` は、小文字の直後の大文字で始まる語がある言語を除いて、`true` にします。語に続けて書く
代名詞を、敬意を表すために大文字で始める言語です（インドネシア語の `kepada` `Nya`、イタリア語の `incontrar`
`La`）。コーパスに 1 つも無いことがあるので、文法も確かめてください。コーパスの中のこうした境界も、すべて見ます。ほかの言語の学習データでは、ほとんどが、
テキストから空白が失われた箇所でした（issue #599。[語の途中の大文字](overview.md#語の途中の大文字)を参照）。

ツリーバンクのテキストが実際の入力と同じ形かも確かめてください: VTB のテキストはトークン化
されており、すべての句読点の両側にスペースがあるため、ベトナム語のコーパスでは
文の 4 分の 1 を、句読点を語に付けた形に書き換えています
（`litsea corpus augment`。[ベトナム語](vietnamese.md#句読点)を参照）。
UD German-GSD は、複合語のハイフンの周りに空白があり、一部の文が日付の数の後で 2 つに
切れているため、ドイツ語のコーパスでは先にテキストを直しています
（`litsea-cli/src/corpus/mend.rs`。[ドイツ語](german.md#ツリーバンクのテキスト)を参照）。
インドネシア語のコーパスでも、同じ理由で先に直しています
（[インドネシア語](indonesian.md#ツリーバンクのテキスト)を参照）。
数も確かめてください: ヘブライ語のツリーバンクには、小数とコンマで桁を区切った数が少ないため、
コーパスの整数の一部をそうした数に変えています
（`litsea-cli/src/corpus/numbers.rs`。[ヘブライ語](hebrew.md#数)を参照）。パーセント記号を数の前に書く
トルコ語には、専用の形があります（[トルコ語](turkish.md#略語順序数数)を参照）。ツリーバンクの dev split での点数を
信じる前に、文をいくつか読んでください: UD Czech-CAC は、数がすべて `#` で、略語がありません。そのまま学習した
モデルのタグ付き単語 F1 は、その dev split で 97.14%、ニュースで 93.59% でした。
`litsea-cli/src/corpus/czech.rs` が、数を補います（[チェコ語](czech.md#ツリーバンクにない数)を参照）。
ツリーバンクが小さいときは、1 つも出てこない形を探してください。イタリア語のツリーバンクには、ピリオドの付いた語が
63 個しかなく、それだけで学習したモデルは、イタリア語版 Wikipedia で、`dott.` などの敬称の 49% の箇所で、
ピリオドを切り離しました。`litsea-cli/src/corpus/italian.rs` が、ツリーバンクの文から、そうした形の文を作ります
（[イタリア語](italian.md#略語などのために加える文)を参照）。

使うツリーバンクのすべてと、そのすべての split で、同じ形の切り方が揃っているかも確かめてください。1 語になる
語尾ごとに、切っている箇所と切っていない箇所を数えます。UD Turkish-BOUN は、動詞の後の `-ken` を、train split では
86%、test split では 11% の箇所で切っています。このツリーバンクをそのまま学習に使った分割モデルの、そのままの
dev split での単語 F1 は 96.64% でした。どちらも切り方を揃えると 99.19% です。規則に、語と品詞だけでなく、CoNLL-U
ファイルの素性（feature）なども要るなら、`litsea corpus convert --language` に入れます
（`litsea-cli/src/corpus/turkish.rs`。[トルコ語](turkish.md#切り方を揃える)を参照）。そうでなければ
`litsea corpus augment` に入れます。数や複合語をつなぐ・切る規則も、ゴールドデータにも効くように、`convert` に
入れます。たとえば EU の法令の番号 `275/2004` は、UD Romanian-RRT の train split では 1 語、test split では 3 語です
（`litsea-cli/src/corpus/romanian.rs`。[ルーマニア語](romanian.md#切り方を揃える)を参照）。
いくつかのツリーバンクを使うなら、品詞も同じように比べてください。UD Italian-PUD では、ほとんどの所有詞と `milioni` の
品詞が、イタリア語のほかのツリーバンクと違います（`litsea-cli/src/corpus/italian.rs`。
[イタリア語](italian.md#切り方と品詞を揃える)を参照）。

使えるツリーバンクが小さいものしかないなら、言語モデルで別のテキストに品詞を付ける方法があります。ヒンディー語で学習に使えるのは
500 文だけで、それだけで学習した品詞モデルの、取り分けたニュースでのタグ付き単語 F1 は 89.69% でした。同じ文で
学習したインドの言語のための言語モデルで Wikipedia の 11,000 行に品詞を付け、両方で学習すると 94.05% に
なりました（`scripts/corpus/corpus_hindi.py`。[ヒンディー語](hindi.md#品詞を付けた-wikipedia-の文)を参照）。この差を測るときは、
品詞を付けるモデルの学習からも、取り分けた文を除いてください。言語モデルのライセンスがその使い方を認めているかを
確かめてください。品詞を付けたテキストは `resources/train/` に置きます。別のマシンでは一部の品詞が変わることがあり、
`make check-models` はモデルをバイト単位で比べるためです。

アラビア語のように短い語を次の語に続けて書く言語では、言語モデルで語の切り方も決めます。アラビア語では、辞書が許す
切り方の中からだけ選ばせ、取り分けたニュースのタグ付き単語 F1 は 85.53% から 92.67% に上がりました
（`scripts/corpus/corpus_arabic.py`。[アラビア語](arabic.md#品詞を付けた文)を参照）。

ツリーバンクに政府の文書しかないアフリカーンス語では、言語モデルの学習に、2 つ目のコーパスも使いました。その権利は、学習に使うことを
認めていますが、文章そのものには疑問が残ります。そのため、2 つ目のコーパスはリポジトリにも同梱モデルにも入れていません。取り分けた
6 種類の文章のタグ付き単語 F1 は、90.4% から 95.0% に上がりました（`scripts/corpus/corpus_afrikaans.py`。
[アフリカーンス語](afrikaans.md#品詞を付けた文)を参照）。

マラーティー語には 2 つのツリーバンクがあり、`या`（この）や `आहे`（である）などの品詞の付け方が違います。`litsea corpus convert` で品詞を
揃えると、大きいほうの dev split のタグ付き単語 F1 は 87.6% から 88.5% に上がり、言語モデルで品詞を付けた 25,000 文を足すと
90.9% になりました（`scripts/corpus/corpus_marathi.py`。[マラーティー語](marathi.md#品詞を付けた文)を参照）。

大きなツリーバンクが商用利用を認めないポーランド語は、独自の品詞の体系を持つコーパスで学習しています。規則で UD の品詞に変えます
（`scripts/corpus/corpus_nkjp.py`）。この規則は、2 つの品詞の付け方が違うところを探すために、UD のツリーバンクのニュースと比べながら
書きました。合わせた後のモデルは、そのニュースで、タグ付き単語 F1 が 94.9% から 96.1% に上がりました
（[ポーランド語](polish.md#品詞)を参照）。

Wikipedia には、個人の電話番号やメールアドレスを載せた記事があります。リポジトリに置く前に、そうした文を除いてください
（`scripts/corpus/wikipedia.py` の `CONTACT`）。

記号（ダイアクリティカルマーク）を付けずに打つことの多い言語なら、記号を外した dev split でもモデルを採点して
ください。`litsea corpus augment -l romanian` は、どの文も、記号を外してもう一度加えます。これで、記号の無い文章での
タグ付き単語 F1 が 86.14% から 93.90% に上がり、記号のある文章では 0.1 ポイント下がりました
（`litsea-cli/src/corpus/diacritics.rs`。[ルーマニア語](romanian.md#記号の無い文章)を参照）。チェコ語では、
記号の無いニュースでの値が 78.60% から 94.21% に上がりました（[チェコ語](czech.md#記号の無い文章)を参照）。
ほかの言語では試していません。

略語のための文を足すなら、短い語の後の文末も数えてください。足す文には、ピリオドの残る短い語が多いためです。
単位や短い名前のための文を一緒に足さないオランダ語のモデルは、`World Cup.` のような箇所の半分以上で、
ピリオドを語に残しました（`litsea-cli/src/corpus/attached.rs`。[オランダ語](dutch.md#略語と文末)を参照）。
ほかの 6 つの言語で短い名前の文を足している手順は、新しい言語でも使えます
（`litsea-cli/src/corpus/augment.rs` の `Recipe` の `short_names`。
[コーパスの準備](../training-guide/preparing-corpus.md#文の終わりの短い名前)を参照）。この文は、表に無い略語の
ピリオドを切ることがあるので、そうした略語も数えてください。

`scripts/corpus/download_udtreebank.sh` が扱えるのは、スクリプトに列挙されたツリーバンク（`-l` の `ja`・`ko`・`zh`・`zh-hans`・`en`・`th`・`lzh`・`vi`・`yue`・`fr`・`fr-parisstories`・`fr-rhapsodie`・`es`・`es-gsd`・`pt`・`pt-bosque`・`pt-petrogold`・`pt-portjur`・`pt-dantestocks`・`pt-alienista`・`ru`・`ru-taiga`・`de`・`de-pud`・`fa`・`id`・`id-csui`・`id-pud`・`he`・`he-knesset`・`tr`・`tr-framenet`・`tr-tourism`・`tr-pud`・`ro`・`ro-simonero`・`nl`・`nl-alpino`・`cs`・`cs-pud`・`it`・`it-markit`・`it-parlamint`・`it-pud`・`hi`・`ar`・`af`・`mr`・`mr-ufal`・`pl`）だけで、それ以外のコードは拒否します。新しい言語では、そのツリーバンクの `ud_repo` と `ud_prefix` を設定する `case` アームを追加し、スクリプトの使い方とエラーのメッセージを更新するか、UD ツリーバンクを自分で clone して CoNLL-U ファイルを直接使ってください。スクリプトは、列挙したどのツリーバンクでもリリース r2.19 を clone します。新しいツリーバンクに `r2.19` のタグがない場合（後のリリースで UD に加わった場合など）は、そのツリーバンクにあるリリースのタグを `-r` で指定してください。スクリプトが出力するのは train split のパス（`<ud_prefix>-train.conllu`）です。手順9で使う test split は、同じディレクトリにある `<ud_prefix>-test.conllu` です。test split しかない UD Cantonese-HK、German-PUD、Indonesian-PUD、Turkish-PUD、Czech-PUD、Italian-PUD、Hindi-PUD、Arabic-PUD では、test split のパスを出力します。

**元のツリーバンクに複数語トークン（短縮形、接語）が含まれる場合は、そのうちいくつを `litsea corpus convert` が分けずに 1 トークンのまま残すかを確認してください。** UD CoNLL-U では、英語の `don't` のような短縮形を、間にスペースを持たない2つの単語行（`do`、`n't`）をカバーする*範囲*行（例: `3-4  don't`）として表現します。`litsea corpus convert` は、全言語に共通の 1 つの規則で範囲行を特別扱いします:

- 範囲を構成する単語形を連結すると範囲自身の表層形になる場合（`do` + `n't` = `don't`）は、構成単語をトークンとして、間にスペースを入れずに出力し、範囲自身の `SpaceAfter` アノテーションを最後の構成単語の後に適用します。
- 違いが最初の構成単語のアキュートアクセントだけの場合（スペイン語の `situándose` = `situando` + `se`）は、範囲の表層形を同じ場所で切り、アクセント記号を残します: `situándo`、`se`。
- 最初の構成単語が動詞（`VERB` か `AUX`）で、2 つ目以降の構成単語のそれぞれの前にハイフンを付けてつないだものが範囲の表層形の末尾と一致し、残りの最初の文字が最初の構成単語と同じ場合（ポルトガル語の `tornou-se` = `tornou` + `se`、`achá-la` = `achar` + `la`）は、範囲の表層形をそのハイフンの前で切ります: `achá`、`-la`。
- どれにも当てはまらない場合（フランス語の `du` = `de` + `le`）は、テキストを構成単語に切り分けられないため、範囲の表層形を 1 つのトークンとして出力し、最初の構成単語の UPOS でタグ付けして（`du/ADP`）、その後に範囲の `SpaceAfter` を続けます。

構成単語のタグをつないだタグ（`ADP+DET`）は使えません。モデルは 17 個の UPOS タグだけでタグ付けするためです。フランス語より前に同梱したツリーバンクでは、どの複数語トークンも構成単語の連結が範囲の表層形になります。French-GSD にはそうならないものが 9,521 個あり、どれも最初の構成単語が `ADP` です（[フランス語](french.md#縮約形)を参照）。スペイン語の 2 つのツリーバンクには、違いがアクセント記号だけのものが 367 個あります（[スペイン語](spanish.md#縮約形と動詞に付く代名詞)を参照）。ポルトガル語の学習データには、ハイフンの後に代名詞が続くものが 1,569 個あります（[ポルトガル語](portuguese.md#縮約形と代名詞)を参照）。新しいツリーバンクで、1 トークンのまま残すもののうち、最初の構成単語がタグを決める語でないものが多い場合は、その言語のページにそう書いてください。もう1つの独立したチェックとして、各文の TSV トークン（スペーストークンを含む）を連結して文を再構成し、その結果を CoNLL-U ファイルのその文に対応する `# text =` メタデータ行と diff してください -- これにより、構成単語の連結チェックだけでは見逃すスペースのバグを検出できます。`litsea corpus convert` 自体を変更した場合は、既存の空白保持ゴールドファイル（例: `resources/eval/korean_gsd_test.tsv`）も再生成し、コミット済みのバージョンと diff してください -- 変更が加法的であれば、バイト単位で同一になるはずです。

## 手順7: 同梱分割モデルを学習

`litsea train` が、コーパスからモデルを作ります。たとえば、テキストに空白がある言語の場合:

```sh
litsea train -l english --tag-free --epochs 100 --prune 7500 corpus.tsv models/english.model
```

同梱モデルそれぞれのオプションは[学習手順](../pre-trained-models.md#学習手順)に、コマンドは各言語のページにあります。

エポック数や tag-free/WC/TW/QW/SY/WD の判断を推測で決めないでください -- held-out の**dev** split（最後に一度だけ触れるべき test split には触れない）でスイープを行ってください。`litsea train --dev` は 1 回の学習ですべてのエポック数を採点します。大きさは、`--prune` の値をいくつか試してください（[剪定](../training-guide/training-models.md#剪定)を参照）。それぞれの最良エポック数で tag-free とタグありの比較、および（手順5に従って）WC ありとなし、TW ありとなし、QW ありとなし、音節を空白や記号で区切る言語では SY ありとなし、語をほかの語に続けて書く言語では WD ありとなしの比較を行ってください。例えば `TW` 導入前の英語のスイープでは、品質は20エポックでピークに達し、それ以降はわずかに悪化することがわかりました。`TW` を加えた後（issue #336）は、選ばれた設定が 100 エポック・10,000 特徴量への剪定に移りました -- 一発だけの低エポック実行ではモデルの実際の品質を過小評価してしまい、一発だけの高エポック実行では、すでに通り過ぎた収束点ではなく過学習が天井であるかのように見えてしまいます。

まず、dev split が同梱モデルの実際の入力を測れているかを確かめてください。
UD Classical_Chinese-Kyoto は 3 つの split を同じ作品から切り出しているため、
dev split の大半はモデルの学習に使った作品で、dev split で選ぶとそれらの
作品を覚え込む設定が有利になりました。そのため古典中国語の設定は、train split
の作品に対する leave-one-document-out（1 作品を除いて学習し、その作品を採点し、
作品の間で平均する）で選びました。[古典中国語](classical-chinese.md#設定の選び方)を参照してください。
選ぶ前に、ツリーバンクの split が共有する文書の数を（`sent_id` のプレフィックスか
`# newdoc` コメントで）数えてください。UD Cantonese-HK には 4 つの文書からなる
test split しかないため、広東語の設定はそのうち 3 つに対する
leave-one-document-out で選び、4 つ目は最後に一度だけ採点しました。
[広東語](cantonese.md#設定の選び方)を参照してください。

同梱モデルがもっと多くのデータで良くなるかも確かめてください。UD
Vietnamese-VTB の train split は dev split より小さく、dev の単語 F1 は使う
train の割合とともにまだ上がり続けていたため、ベトナム語のモデルは train と
dev で学習しています。設定はすべて事前に dev で決め、test split は最終的な
スコアのために残しました（[ベトナム語](vietnamese.md#train-と-dev-での学習)を参照）。
近い言語のツリーバンクも役に立つことがあります: 広東語のデータに UD
Chinese-GSD の train split（書き言葉の標準中国語）を加えると、held-out の
単語 F1 は 5.11 ポイント上がりました（[広東語](cantonese.md#学習データ)を参照）。

データは UD ツリーバンクでなくてもかまいません。ラオ語は HVULao_NLP で学習して
います。このデータセットは、生の文と分割した文を別々のファイルで、独自の
タグセットとともに提供しています: `scripts/corpus/corpus_hvulao.py` が 2 つを組にし、
生のテキストの空白を分割したテキストに写し、タグを品詞モデルのタグセットである
UPOS に対応付けます（[ラオ語](lao.md#学習コーパス)を参照）。こうした
データセットには dev split がありません。学習データから連続したブロックで
切り出し、1 つの記事の隣り合う文が両側に分かれないようにしてください。

## 手順8: 任意で二段構成 POS モデルを学習

言語に UPOS タグ付きデータが利用可能な場合は、追加で[二段構成](../algorithm/two-stage-tagging.md)モデルを学習できます。英語はスペース区切りの言語なので、空白保持コーパスを使います（下記を参照）。分割モデルのコーパスと同じものです:

```sh
litsea train -l english --pos --stage2-features full --epochs 50 corpus.tsv models/english_pos.model
```

上記のエポックスイープと同様に、dev split で `--stage2-features`（`fast`/`balanced`/`full`）をスイープしてください。どのセットにも、最良になった言語があります: `fast` は日本語、`balanced` は中国語、`full` は韓国語です（[stage-2 特徴量セットの選び方](../algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)を参照）。

**スペース区切りの言語では、二段構成モデルも空白保持コーパスで学習してください**（issue #198）。上のコマンドはそうしています。

これは見た目以上に大きな影響があります。空白なしで連結したコーパスで学習すると、単語 F1 は韓国語で約 5.9 ポイント、英語で約 20.8 ポイント低下します。学習と推論の不一致が同時に 2 つ生じるためです: stage-1 はほとんどの語境界を示すスペースを一度も目にせず、stage-2 のコンテキスト特徴量（`L*`/`R*`/`cl*`/`cr*`）は学習時と推論時とで異なる隣接要素を見ることになります。空白トークンには stage-2 の学習行が与えられません（スペース付きコーパスでは行の約 43% を占め、退化した 1 クラスの学習になってしまうため）が、語彙表エントリは与えられます。これにより候補が1つだけになり、packed モデルの固定タグのパスを通じて決定的にタグ付けされます -- トークンの約 43% で分類器をスキップできるため、スループット面でも有利です。

スペースを使わずに表記される言語（日本語、中国語など）でも、ラテン文字の語の隣にあるスペースのために、空白を残したコーパスを使います（[手順 6](#手順6-コーパスプロトコルを選択)を参照）。

## 手順9: held-out 評価用ゴールドファイルを追加

ツリーバンクの**test** split（dev split のスイープが完了した後にのみ触れる）から held-out ゴールドデータを生成し、`<language>_<treebank>_test.tsv` という名前で `resources/eval/` 配下に追加します。分割モデルを評価するとき `litsea evaluate` はタグを使わないので、タグ付きの 1 ファイルが両方のモデルに使えます:

```sh
conllu_file_test="${conllu_file%-train.conllu}-test.conllu"
litsea corpus convert "$conllu_file_test" resources/eval/english_ewt_test.tsv
litsea evaluate models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate models/english_pos.model resources/eval/english_ewt_test.tsv
```

データのライセンスが文の再配布を認めていない場合は、ゴールドファイルを含めず、
代わりにそれを作り直すコマンドを文書に書いてください。出典のウェブサイトが
権利を明示していないラオ語と、ペルシア語がその例です
（[ラオ語](lao.md#ゴールドファイルの作り直し)と[ペルシア語](persian.md#学習済みモデル)を参照）。

`resources/eval/README.md` を新しいファイルとその出所/ライセンス（UD ツリーバンクは通常 CC BY-SA 4.0 であり、リポジトリの他の部分の MIT ライセンスとは異なります）で更新してください。モデルのドキュメント（新しい数値が必要なドキュメントページの一覧は手順10を参照）には、`litsea train` の in-sample の出力ではなく、`litsea evaluate` から得た held-out の数値を記録してください。

## 手順10: テストとドキュメントを追加

言語とモデルの一覧の多くは、`Language::ALL` と `models/` のファイルから作られます。以下の一覧は、今も手で書きます。ほとんどの一覧にはテストがあり、言語を追加するまで、足りないものの名前を示して失敗します。どのテストかは表に示します。

**編集するファイルと、それを検査するもの:**

| ファイル | 追加するもの | 検査するもの |
|------|-------------|------------|
| `litsea-wasm/tests/generate_fixtures.sh` | `sentences` に例文を 1 つ。続けてスクリプトを実行し、`fixtures.tsv` を書き出す。全バインディングのテストがここからケースを読む | `test_the_fixtures_have_every_model_in_the_order_of_the_languages` と、スクリプト自身 |
| `litsea-wasm/tests/web.rs` | `MODELS` に名前 | ブラウザのテスト |
| `litsea/tests/common/bundled.rs` | ベンチマークのコーパス。`resources/` 配下のファイル（ほかの言語と同程度のサイズのパブリックドメインのテキスト）で、ベンチマークと実際のテキストを使うテストが読む | POS モデルがある場合は `test_tag_differential_bundled_models` |
| `litsea/tests/golden.rs` | モデルごとの golden テスト（下記を参照） | `test_every_model_has_a_golden_test` |
| `litsea/src/packed_model.rs` | `test_templates_for_language_gating` に、期待するテンプレート（38 個の基本テンプレートに `WC`・`TW`・`QW` のグループを加えたもの）。`SY`、`WD` と、空白の 2 つの境界をまとめて決める設定は、末尾のループにある | そのテスト自身 |
| `litsea/src/language.rs` | 設定が `separate_spaces: true` なら、`test_separate_spaces` の一覧にその言語 | そのテスト自身 |
| `litsea/src/language.rs` | 設定が `capitals_inside_words: false` なら、`test_capitals_inside_words` の一覧にその言語 | そのテスト自身 |
| `litsea/src/word_features.rs` | `test_writer_parser_round_trip` にテキスト | そのテスト自身 |
| `litsea-c/src/language.rs` | 次の番号の定数 `LITSEA_LANGUAGE_*`。続けて `make header-litsea-c` を実行する | `the_header_has_the_constant_of_every_language` |
| `litsea-go/language.go` | `Language` の定数 | `TestThePackageUsesTheWholeCAPI`、`TestLanguages` |
| `litsea-dotnet/src/Litsea/Values.cs` | `Language` のメンバー | `CApiTests` |
| `litsea-java/src/main/java/io/github/mosuka/litsea/Language.java` | 番号と名前を持つ定数。`litsea-android` も同じファイルをコンパイルする | `LibraryTest` の `theLanguagesAreThoseOfTheLibrary` |
| `litsea-python/src/language.rs` | `PyLanguage` のメンバーと、2 つの `From` 実装それぞれのアーム | `test_every_supported_language_has_a_member` |
| `litsea-python/python/litsea/_litsea.pyi` | `ClassVar` | `test_type_stub_has_every_language` |
| `litsea-nodejs/package.json` | キーワード | `test_the_npm_package_has_every_language_as_a_keyword` |
| Android のサンプルアプリの `Sample.kt` | サンプルと、品詞モデルの名前 | `test_the_android_example_has_every_language` |
| `language-support/overview.md`（英語と日本語） | 3 つの表の、言語の行 | `test_the_documentation_has_every_language`、`test_the_documentation_has_the_character_types_of_every_language`、`test_the_documentation_has_the_properties_of_every_language` |
| `algorithm/character-type-classification.md`（英語と日本語） | 「言語間の比較」の、言語の行 | `test_the_documentation_has_the_character_types_of_every_language` |
| `pre-trained-models.md`（英語と日本語） | モデルごとの節 | `test_the_documentation_has_every_model` |
| `pre-trained-models.md`（英語と日本語） | 「学習手順」の表の、言語の行。下の節へのリンクを付ける | `test_every_language_has_the_commands_of_its_models` |
| `language-support/<language>.md`（英語と日本語） | 「モデルを作る」の節と、その 5 つの手順。[ドイツ語](german.md#モデルを作る)のページと同じ形にする。コマンドは、`models/` のファイルとバイト単位で同じものを作らなければならない。`make check-models LANGUAGES=<language>` が手順 2〜4 を実行して、ファイルを比べる | `test_every_language_has_the_commands_of_its_models` と、CI と各リリースで動く `make check-models` |

**その言語のために書くテスト**（書かなくても、ほかのテストは失敗しません）:

- `litsea/src/language/<language>.rs`: バリアント・名前・コードを渡して `check_listed()` を呼ぶ `test_<language>_is_listed` と、全ての種別コードと共通クラス・「O」のケースをいくつかカバーする `test_<language>_char_types`
- `litsea/src/segmenter.rs`: `test_char_type_<language>`、packed スコアラーと文字列キーの参照実装を比較する差分テスト（`test_segment_differential_<language>_model`）、`test_segment_into_tiles_and_matches_segment` のケース
- `litsea-cli/tests/cli.rs`: CLI の出力をエンドツーエンドで固定する分割のスモークテストを最低 1 つ

**モデルと golden テスト:**

- モデルファイルの名前は `<name>.model` と `<name>_pos.model` にする（`<name>` は言語の `Display` の名前）。テストは `models/` のすべての `*.model` を、ファイル名が示す言語で検査し、言語でない名前のファイルがあれば失敗する。リリースには `models/` のすべてのモデルが添付される
- `litsea/tests/golden.rs` に `golden_segment_<language>` と、POS モデルがある場合は `golden_segment_with_pos_<language>_two_stage` を書く。**理想化した出力ではなく、モデルの実際の出力を固定してください** -- まず実際の出力を `println!` で出力するテストを書き、その出力をアサーションにコピーしてから、デバッグ出力を削除します。直後に**サボタージュ検証**を行ってください: 期待値の1つを一時的に間違った値に変更し、テストが RED になることを確認してから、正しい値に戻します。作成時に一度も失敗しなかった golden テストは、何かを守っていることを証明していません

**検証コマンド**（言語の対応が完了したとみなす前に、すべて実行してください）:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps   # または: make check-docs
cargo test --workspace
cargo bench -- external_corpus   # 新しいベンチケースが実行できることを確認し、剪定が必要か判断する
markdownlint-cli2 "docs/src/**/*.md"
markdownlint-cli2 "docs/ja/src/**/*.md"
mdbook build docs
mdbook build docs/ja
```

**ドキュメント**（本プロジェクトのドキュメント方針に従い、英語のソースを先に、その後 `docs/ja/src/` 配下の日本語ミラーを更新します）:

- 新しい `language-support/<language>.md` ページ（[英語](english.md)または[韓国語](korean.md)をテンプレートとして使用）と `docs/src/SUMMARY.md` のエントリ（および `docs/ja/src/SUMMARY.md` のミラー）
- `algorithm/character-type-classification.md` -- その言語の節
- `pre-trained-models.md` -- モデルカードに加え、該当する場合は「タグなし（pointwise）モデル」と「二段構成の品詞推定モデル」の比較表
- `scripts/corpus/download_udtreebank.sh` -- コーパスが UD ツリーバンクの場合は、そのヘルプ（手順6）
- `license.md` -- `resources/eval/` のゴールドファイルの出典であるツリーバンクの一覧
- `CHANGELOG.md` -- 未リリースのバージョンの項目
- 言語を計測したときは、計測結果の表: `advanced/benchmarking.md`、`advanced/model-file-format.md`、`algorithm/two-stage-tagging.md`、`training-guide/evaluating-models.md`。加えて、`training-guide/preparing-corpus.md` のツリーバンクの表

**ほかの場所で全言語を列挙しないでください。** 対応言語の正本は[言語サポート概要](overview.md)です。ほかのページと README は、いくつかの言語を例として挙げてこのページへリンクするか、`<language>.model` のように書きます。多くの場所に繰り返した一覧は、言語を足すたびに古くなり、検査するものもありません（issue #489）。
