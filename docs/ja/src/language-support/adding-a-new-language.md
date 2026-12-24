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
    pub(crate) const ALL: [Language; 5] = [ // ← 1 つ増やす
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
- `Display`、`FromStr`、`ParseLanguageError` のメッセージは `ALL` から作られます。`ALL` の順序はバリアントの順序と同じでなければならず、コンパイル時に確かめられます。
- `spec()` にはワイルドカードアームがないため、設定のないバリアントはコンパイルできません。`ALL` に書き忘れた言語はコンパイルが通るので、手順 10 のテスト `check_listed()` で検出します。

## 手順2: 言語のファイルを作成

`litsea/src/language/<language>.rs` を作り、その言語の設定（`LanguageSpec`）を書きます。

```rust
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "thai",
    code: "th",
    type_codes: TYPE_CODES,
    classify: thai_char_type_id,
    space_type_id: Some(8),
    user_words_at_unit_boundaries: false,
    templates: TemplateSet { wc: false, tw: true, qw: true, sy: false },
    joint_spaces: false,
};
```

| フィールド | 決めること |
|-----------|-----------|
| `name`、`code` | `FromStr` が受け付ける名前。`Display` は `name` を出力する。`code` は ISO 639-1 のコードで、ない言語では ISO 639-3 のコード |
| `type_codes`、`classify`、`space_type_id` | 文字種（手順 3 と 4） |
| `user_words_at_unit_boundaries` | ユーザー辞書の語が、文字の連なりの端で始まり端で終わる必要があるか。英語・韓国語・ベトナム語・フランス語のように、語が単位の全体からなる言語では true |
| `templates` | 省略可能なテンプレートのグループ（手順 5） |
| `joint_spaces` | 空白の前後の 2 つのすき間をまとめて判定するか（手順 6） |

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

## 手順5: WC・TW・QW・SY特徴量の有無を決定

特徴テンプレートは `packed_model.rs`（`TEMPLATES`）に一度だけ定義されています: すべての言語が使う 38 個の基本テンプレートと、省略可能な 4 つのグループ、`WC1`--`WC4`（文字/種別混合テンプレート）、`TW1`--`TW4`（文字 trigram テンプレート、issue #336）、`QW1`--`QW3`（文字 4-gram テンプレート、issue #343）、`SY1`--`SY3`（空白の前後の単位全体を読む音節テンプレート、issue #333）です。言語の設定の `templates` が、どの省略可能なグループを使用するかを決定します。タイ語の例:

```rust
templates: TemplateSet { wc: false, tw: true, qw: true, sy: false },
```

どの言語もすべてのグループを書きます -- どれかの言語の設定にフィールドのないテンプレートグループを追加するとコンパイルエラーになり、暗黙のデフォルトにはなりません。これは意図的な設計です: 以前のバージョンにはワイルドカードのフォールバックがあり、新しい言語は誰も意図的に決めないまま 38 テンプレート（WCなし）構成になってしまっていました。どの判断も明示的に行い、推測ではなく計測で裏付けてください: held-out の dev split で、各グループのありとなしのモデルを同じエポック数と剪定の範囲で学習し、単語 F1 を比較します（英語での WC の比較は[英語](english.md#wc特徴量なし)に記載されており、WC は「役に立たない」どころか実測で「悪化させる」ことが確認されました -- WCなし 98.68% に対し WCあり 98.65%。タイ語の比較では標準誤差を超える差はありませんでした -- WCなし 82.76% に対し WCあり 82.61%。[タイ語](thai.md#wc特徴量なし)を参照）。issue #336 は、dev の最良の単語 F1 を 1 標準誤差より大きく上げた言語でだけ `TW` を採用しました: タイ語は 4.76 ポイント、日本語と英語は 0.26 と 0.18 ポイント上がり、中国語と韓国語は上がりませんでした（[言語サポート概要](overview.md#日本語英語タイ語ラオ語フランス語にtw特徴量がある理由)を参照）。issue #343 は `QW` をタイ語だけで採用しました: 同じ規則を満たしたのはタイ語と英語（0.90 ポイントと 0.09 ポイント）でしたが、`QW` で学習し直した英語のモデルは test split で 0.01 ポイントしか上がらず、分割の命令数が 14% 増えるため、英語では採用しませんでした（[言語サポート概要](overview.md#タイ語ラオ語だけにqw特徴量がある理由)を参照）。issue #333 は、音節と音節の間に空白を入れて書くベトナム語に `SY` を加えました: dev の単語 F1 は 2.74 ポイント上がりました（[言語サポート概要](overview.md#ベトナム語だけにsy特徴量がある理由)を参照）。出発点となるヒューリスティックとして: 対象言語の文字タイプに十分な多様性があり WC 特徴量が有益になりそうであれば含める、韓国語や英語の「SN」/「A」や空白が支配的なような低エントロピーなタイプ体系であれば除外する。`TW` と `QW` が最も効くのは、タイ語のように語が長く、少ない種類の文字から組み立てられる言語です -- ただし、どちらを選ぶ場合も同梱モデルにコミットする前に数値で検証してください。`TW`、`QW`、`SY` の特徴量を持つモデルには 0.16.0 より新しい litsea が必要です（[モデルファイル形式](../advanced/model-file-format.md#互換性)を参照）。

## 手順6: コーパスプロトコルを選択

Litseaは2種類のコーパスプロトコルをサポートしており、どちらを選ぶかは対象言語がスペース区切りで表記されるかどうかで決まります:

- **スペース区切り**（デフォルト）: 単語を1個のスペースでつなぎ、1行1文とする形式。スペースなしで表記される言語（日本語、中国語、古典中国語、広東語）や、スペースが境界シグナルを持たない場合に使用します。
- **空白保持 TSV**（`--format tsv`、issue #152）: トークンをタブで区切り、トークン自体がリテラルなスペース `" "` になり得る形式で、元の空白がそのまま学習用の一級特徴量として残ります。スペース自体が最も強い境界シグナルとなる言語（韓国語、英語、フランス語）と、一部の境界にスペースがあるテキストの言語（タイ語、ラオ語）、語がスペースを含みうる言語（ベトナム語）に使用します。

対象言語が単語間にスペースを入れて表記される場合（英語のように。韓国語の語節間の慣習とは異なりますが、根底にある理由は同じです）は、空白保持プロトコルを使用します:

```sh
conllu_file=$(bash scripts/download_udtreebank.sh -l en -o /tmp)
bash scripts/corpus_udtreebank.sh -s "$conllu_file" corpus.tsv
litsea extract -l english --format tsv --tag-free corpus.tsv features.txt
```

言語が*単語*をスペースで区切るかどうかではなく、実際の入力がどのような形かで
決めてください。タイ語は単語をスペースで区切りませんが、テキストには句と句、
文と文の間にスペースがあります: UD Thai-TUD の train split では、語境界の
11.3% にスペースがあります。空白区切りコーパスで学習したタイ語モデルは
スペースを一度も目にせず、スペースを含む dev のテキストで単語 F1 が
6.5 ポイント低くなりました。勝ったのはスペースをすべて除いた入力だけで、
それはタイ語のテキストの実際の形ではありません（[タイ語](thai.md#空白保持学習space-preserving-training)を参照）。
選ぶ前に、ツリーバンクの語境界のうちスペースのあるもの（`SpaceAfter=No` が
ないもの）を数えてください。

ツリーバンクの文の長さも、実際の入力と比べてください。UD
Classical_Chinese-Kyoto はテキストを平均 5.21 文字の文に分けていますが、
古典中国語のテキストは段落の形で現れます。文だけで学習したモデルは、dev の
段落では dev の文よりタグ付き単語 F1 が 3.67 ポイント低くなりました。`corpus_udtreebank.sh -j` は1行1段落で出力します
（[コーパスの準備](../training-guide/preparing-corpus.md#1行1段落)を参照）。
古典中国語のモデルは、文の後に段落をつないだコーパスで学習しています。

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
ツリーバンクのテキストが実際の入力と同じ形かも確かめてください: VTB のテキストはトークン化
されており、すべての句読点の両側にスペースがあるため、ベトナム語のコーパスでは
文の 4 分の 1 を、句読点を語に付けた形に書き換えています
（`scripts/attach_punctuation.py`。[ベトナム語](vietnamese.md#句読点)を参照）。

`scripts/download_udtreebank.sh` が扱えるのは、スクリプトに列挙されたツリーバンク（`-l` の `ja`・`ko`・`zh`・`zh-hans`・`en`・`th`・`lzh`・`vi`・`yue`・`fr`・`fr-parisstories`・`fr-rhapsodie`）だけで、それ以外のコードは拒否します。新しい言語では、そのツリーバンクの `ud_repo` と `ud_prefix` を設定する `case` アームを追加し、スクリプトの使い方とエラーのメッセージを更新するか、UD ツリーバンクを自分で clone して CoNLL-U ファイルを直接使ってください。スクリプトは、列挙したどのツリーバンクでもリリース r2.19 を clone します。新しいツリーバンクに `r2.19` のタグがない場合（後のリリースで UD に加わった場合など）は、そのツリーバンクにあるリリースのタグを `-r` で指定してください。スクリプトが出力するのは train split のパス（`<ud_prefix>-train.conllu`）です。手順9で使う test split は、同じディレクトリにある `<ud_prefix>-test.conllu` です。test split しかない UD Cantonese-HK では、test split のパスを出力します。

**元のツリーバンクに複数語トークン（短縮形、接語）が含まれる場合は、そのうちいくつを `corpus_udtreebank.sh` が分けずに 1 トークンのまま残すかを確認してください。** UD CoNLL-U では、英語の `don't` のような短縮形を、間にスペースを持たない2つの単語行（`do`、`n't`）をカバーする*範囲*行（例: `3-4  don't`）として表現します。`corpus_udtreebank.sh` は、どのモードでも、全言語に共通の 1 つの規則で範囲行を特別扱いします:

- 範囲を構成する単語形を連結すると範囲自身の表層形になる場合（`do` + `n't` = `don't`）は、構成単語をトークンとして、間にスペースを入れずに出力し、範囲自身の `SpaceAfter` アノテーションを最後の構成単語の後に適用します。
- そうならない場合（フランス語の `du` = `de` + `le`）は、テキストを構成単語に切り分けられないため、範囲の表層形を 1 つのトークンとして出力し、最初の構成単語の UPOS でタグ付けして（`du/ADP`）、その後に範囲の `SpaceAfter` を続けます。

構成単語のタグをつないだタグ（`ADP+DET`）は使えません。モデルは 17 個の UPOS タグだけでタグ付けするためです。フランス語より前に同梱したツリーバンクでは、どの複数語トークンも構成単語の連結が範囲の表層形になります。French-GSD にはそうならないものが 9,521 個あり、どれも最初の構成単語が `ADP` です（[フランス語](french.md#縮約形)を参照）。新しいツリーバンクで、1 トークンのまま残すもののうち、最初の構成単語がタグを決める語でないものが多い場合は、その言語のページにそう書いてください。もう1つの独立したチェックとして、各文の TSV トークン（スペーストークンを含む）を連結して文を再構成し、その結果を CoNLL-U ファイルのその文に対応する `# text =` メタデータ行と diff してください -- これにより、構成単語の連結チェックだけでは見逃すスペースのバグを検出できます。`corpus_udtreebank.sh` 自体を変更した場合は、既存の空白保持ゴールドファイル（例: `resources/eval/korean_gsd_test.tsv`）も再生成し、コミット済みのバージョンと diff してください -- 変更が加法的であれば、バイト単位で同一になるはずです。

## 手順7: 同梱分割モデルを学習

同梱の分割モデルは、プレーンな `litsea train -t/-i`（AdaBoost ブースティング）では学習して**いません**。2クラスの Averaged Perceptron として学習し、無損失で AdaBoost モデル形式へ畳み込んでいます -- 導出の全体と正確な5ステップの手順（抽出 → 境界ラベル `1`/`-1` を `B`/`O` にリマップ → `train --perceptron` → `scripts/collapse_binary_perceptron.py` → 任意で剪定）は[事前学習済みモデル: 学習手順](../pre-trained-models.md#学習手順)を参照してください。空白保持プロトコルの言語の場合:

```sh
litsea extract -l english --format tsv --tag-free corpus.tsv features.txt
sed -i 's/^1\t/B\t/; s/^-1\t/O\t/' features.txt
litsea train --perceptron --num-epochs 100 features.txt perceptron.model
scripts/collapse_binary_perceptron.py perceptron.model collapsed.model
scripts/prune_adaboost_model.py collapsed.model models/english.model 10000
```

エポック数や tag-free/WC/TW/QW/SY の判断を推測で決めないでください -- held-out の**dev** split（最後に一度だけ触れるべき test split には触れない）でいくつかのエポック数のスイープを行い、それぞれの最良エポック数で tag-free とタグありの比較、および（手順5に従って）WC ありとなし、TW ありとなし、QW ありとなし、音節を空白で区切る言語では SY ありとなしの比較を行ってください。例えば `TW` 導入前の英語のスイープでは、品質は20エポックでピークに達し、それ以降はわずかに悪化することがわかりました。`TW` を加えた後（issue #336）は、選ばれた設定が 100 エポック・10,000 特徴量への剪定に移りました -- 一発だけの低エポック実行ではモデルの実際の品質を過小評価してしまい、一発だけの高エポック実行では、すでに通り過ぎた収束点ではなく過学習が天井であるかのように見えてしまいます。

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
タグセットとともに提供しています: `scripts/corpus_hvulao.py` が 2 つを組にし、
生のテキストの空白を分割したテキストに写し、タグを品詞モデルのタグセットである
UPOS に対応付けます（[ラオ語](lao.md#学習コーパス)を参照）。こうした
データセットには dev split がありません。学習データから連続したブロックで
切り出し、1 つの記事の隣り合う文が両側に分かれないようにしてください。

## 手順8: 任意で二段構成 POS モデルを学習

言語に UPOS タグ付きデータが利用可能な場合は、追加で[二段構成](../algorithm/two-stage-tagging.md)モデルを学習できます。英語はスペース区切りの言語なので、空白保持コーパスを使います（下記を参照）:

```sh
bash scripts/corpus_udtreebank.sh -p -s "$conllu_file" pos_corpus.tsv
litsea extract --pos --format tsv -l english --stage2-features full pos_corpus.tsv pos_features
litsea train --pos --num-epochs 50 pos_features models/english_pos.model
```

上記のエポックスイープと同様に、dev split で `--stage2-features`（`fast`/`balanced`/`full`）をスイープしてください。同梱の 10 個の品詞モデルは、`fast`（日本語）、`balanced`（中国語・古典中国語・ラオ語）、`full`（韓国語・英語・タイ語・ベトナム語・広東語・フランス語）を選んでいます（[stage-2 特徴量セットの選び方](../algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)を参照）。

**スペース区切りの言語では、二段構成モデルも空白保持コーパスで学習してください**（issue #198）。上のコマンドのとおり、コーパスは `corpus_udtreebank.sh -p -s` で生成し、`--pos --format tsv` で抽出します。

これは見た目以上に大きな影響があります。空白なしで連結したコーパスで学習すると、単語 F1 は韓国語で約 5.9 ポイント、英語で約 20.8 ポイント低下します。学習と推論の不一致が同時に 2 つ生じるためです: stage-1 はほとんどの語境界を示すスペースを一度も目にせず、stage-2 のコンテキスト特徴量（`L*`/`R*`/`cl*`/`cr*`）は学習時と推論時とで異なる隣接要素を見ることになります。空白トークンには stage-2 の学習行が与えられません（スペース付きコーパスでは行の約 43% を占め、退化した 1 クラスの学習になってしまうため）が、語彙表エントリは与えられます。これにより候補が1つだけになり、packed モデルの固定タグのパスを通じて決定的にタグ付けされます -- トークンの約 43% で分類器をスキップできるため、スループット面でも有利です。

スペースを使わずに表記される言語（日本語、中国語、古典中国語、広東語）では、素の `-p` コーパスを使い、`--format tsv` を付けないでください: 保持すべき空白がなく、スペース区切りの形式がすでに実際の入力と一致しています。

## 手順9: held-out 評価用ゴールドファイルを追加

ツリーバンクの**test** split（dev split のスイープが完了した後にのみ触れる）から held-out ゴールドデータを生成し、既存の命名規則（分割用は `<language>_<treebank>_test.{txt,tsv}`、POS 用は `<language>_<treebank>_test_pos.txt`、スペース区切りの言語の空白保持コーパスでの POS 用は `<language>_<treebank>_test_pos_spaced.tsv`）に従って `resources/eval/` 配下に追加します:

```sh
conllu_file_test="${conllu_file%-train.conllu}-test.conllu"
bash scripts/corpus_udtreebank.sh -s "$conllu_file_test" resources/eval/english_ewt_test.tsv
bash scripts/corpus_udtreebank.sh -p "$conllu_file_test" resources/eval/english_ewt_test_pos.txt
bash scripts/corpus_udtreebank.sh -p -s "$conllu_file_test" resources/eval/english_ewt_test_pos_spaced.tsv
litsea evaluate -l english --format tsv models/english.model resources/eval/english_ewt_test.tsv
litsea evaluate -l english --pos --format tsv models/english_pos.model resources/eval/english_ewt_test_pos_spaced.tsv
```

空白保持コーパスで学習した品詞モデル（手順8）は、`_test_pos_spaced.tsv` ファイルに対して `--pos --format tsv` で評価します。スペース区切りの言語では、空白なしの `_test_pos.txt` ファイルは以前の空白非保持プロトコルを測るもので、韓国語と英語では以前の数値を再現するためだけに残しています（`resources/eval/README.md` を参照）。スペースを使わずに表記される言語では、これが品詞用のゴールドファイルです。

データのライセンスが文の再配布を認めていない場合は、ゴールドファイルを含めず、
代わりにそれを作り直すコマンドを文書に書いてください。出典のウェブサイトが
権利を明示していないラオ語がその例です
（[ラオ語](lao.md#ゴールドファイルの作り直し)を参照）。

`resources/eval/README.md` を新しいファイルとその出所/ライセンス（UD ツリーバンクは通常 CC BY-SA 4.0 であり、リポジトリの他の部分の MIT ライセンスとは異なります）で更新してください。モデルのドキュメント（新しい数値が必要なドキュメントページの一覧は手順10を参照）には、`litsea train` の in-sample の出力ではなく、`litsea evaluate` から得た held-out の数値を記録してください。

## 手順10: テストとドキュメントを追加

この手順はスコープを狭く見積もりがちです: 新しい言語は、その言語のファイルと `segmenter.rs` だけでなく、もっと多くのテストファイルに影響します。以下のチェックリストに沿って確認してください。

**コードテスト:**

- `litsea/src/language/<language>.rs`: バリアント・名前・コードを渡して `check_listed()` を呼ぶ `test_<language>_is_listed` と、全ての種別コードと共通クラス・「O」のケースをいくつかカバーする `test_<language>_char_types`
- `litsea/src/language.rs`: `test_parse_language_error_message`（新しい完全なエラー文字列）。ここにあるほかのテストは `Language::ALL` をループするか、変更が要らない
- `litsea/src/packed_model.rs`: `test_templates_for_language_gating`（新しい言語が使うテンプレートの期待値を追加する: 38 個の基本テンプレートに、その言語の `WC`・`TW`・`QW`・`SY` のグループを加えたもの）
- `litsea/src/segmenter.rs`: 新しい `test_char_type_<language>`（既存の言語ごとのテストを踏襲）
- `litsea/src/word_features.rs`: ラウンドトリップのサンプルリストにケースを追加（低コストで、型コードのエンコーディングのバグを早期に検出できる）
- `litsea-cli/src/main.rs`: `--language` のヘルプ文字列3箇所
- `scripts/download_udtreebank.sh`（手順6）と `.github/workflows/release.yml`（`files:` の一覧が、リリースに添付するすべてのモデルを列挙している）

**バインディング**（各バインディングがサポート言語の一覧を持っています）:

- `litsea-binding-core/src/language.rs`: `SUPPORTED_LANGUAGES` に言語を追加し（配列サイズを増やす。各バインディングの `supported_languages()` / `Language.all()` はこれを使う）、`test_supported_languages_round_trip` の期待する名前の一覧と、`test_parse_language_accepts_names_and_codes` にも言語の名前とコードを追加する
- `litsea-python/src/language.rs`: `PyLanguage` の新しいメンバー（例: `#[pyo3(name = "THAI")] Thai`。型のドキュメントコメントにも名前を書く）と、2 つの `From` 実装それぞれのアーム。`From<Language> for PyLanguage` には未知の言語を日本語に対応付けるワイルドカードアームがあるため、メンバーがなくてもコンパイルは通り、`test_every_supported_language_has_a_member` だけがそれを検出する
- `litsea-python/python/litsea/_litsea.pyi`: 対応する `ClassVar`（例: `THAI: ClassVar[Language]`）
- `litsea-nodejs/src/lib.rs`・`litsea-ruby/src/lib.rs`・`litsea-php/src/lib.rs`・`litsea-wasm/src/lib.rs` の `test_supported_languages` と、バインディングのテストスイート（`litsea-python/tests/test_segmenter.py` の `test_language_enum`、`litsea-nodejs/tests/test-segmenter.mjs` の `supportedLanguages()` のテスト、`litsea-ruby/test/test_segmenter.rb` の `test_module_functions`、`litsea-wasm/tests/web.rs` の `module_functions`）にあるハードコードされた言語の一覧
- `litsea-c/src/language.rs`: 次の番号の定数 `LITSEA_LANGUAGE_*` と、表の行。`litsea-c/tests/c/layout.c` の最後の言語の検査と `litsea-c/tests/c/test_basics.c` の件数も直し、`make header-litsea-c` で `litsea-c/include/litsea.h` を作り直す
- `litsea-go/language.go`: 新しい `Language` の定数（無ければ `TestThePackageUsesTheWholeCAPI` が失敗する）と、`litsea-go/values_test.go` の `TestLanguages` に載せる名前
- `litsea-dotnet/src/Litsea/Values.cs`: `Language` の新しいメンバー（無ければ `litsea-dotnet/tests/Litsea.Tests/CApiTests.cs` の `Every_constant_of_the_header_has_its_value_in_the_package` と `The_names_of_the_values` が失敗する）
- `litsea-java/src/values.rs`: `LANGUAGES` に、その言語と `LITSEA_LANGUAGE_*` の定数の番号（無ければ `every_supported_language_has_a_number` が失敗する）。`litsea-java/src/main/java/io/github/mosuka/litsea/Language.java`: その番号と名前を持つ新しい定数（無ければ `LibraryTest` の `theLanguagesAreThoseOfTheLibrary` が失敗する）。`a_number_of_no_language_is_refused` と `LibraryTest` の `aNumberOfNoLanguageOrTagIsRefused` の、最後の言語の次の番号。`litsea-android` は同じソースをコンパイルするので、直すものは無い

**モデルに依存するテスト（先に学習済みモデルが必要）:**

- モデルファイルの名前は `<name>.model` と `<name>_pos.model` にする（`<name>` は言語の `Display` の名前）。`litsea/src/segmenter.rs` の `test_bundled_models_parse_in_their_template_sets` と `test_bundled_models_declare_the_version_their_features_need` は、`models/` のすべての `*.model` を、ファイル名からパースした言語で検査する。そのため新しい言語のモデルのためにそこへケースを足す必要はなく、`FromStr` が受け付けないファイル名ではこれらのテストが失敗する
- `litsea/tests/golden.rs`: 新しい `golden_segment_<language>`（POS モデルも学習した場合は `golden_segment_with_pos_<language>_two_stage` も）。**理想化した出力ではなく、モデルの実際の出力を固定してください** -- まず実際の出力を `println!` で出力するテストを書き、その出力をアサーションにコピーしてから、デバッグ出力を削除します。直後に**サボタージュ検証**を行ってください: 期待値の1つを一時的に間違った値に変更し、テストが RED になることを確認してから、正しい値に戻します。作成時に一度も失敗しなかった golden テストは、何かを守っていることを証明していません
- `litsea/src/segmenter.rs`: packed スコアラーと文字列キーの参照実装を比較する差分テスト（`test_segment_differential_<language>_model`）、`test_segment_into_tiles_and_matches_segment` のケース、POS モデルがある場合は `test_segment_with_pos_into_ranges_are_segment_into` のケース
- `litsea/src/packed_two_stage.rs`: POS モデルがある場合は `test_tag_differential_bundled_models` のケース
- `litsea-binding-core/src/segmenter.rs`: `segmentation_cases` のケース（`test_segment_matches_litsea_for_every_language` と `test_segment_tokens_offsets_slice_the_input` が読む）、POS モデルがある場合は `test_pos_offsets_slice_the_input` のケース
- バインディングのテストスイートの分割と POS のケース（`litsea-python/tests/test_segmenter.py`、`litsea-nodejs/tests/test-segmenter.mjs`、`litsea-ruby/test/test_segmenter.rb`、`litsea-php/tests/SegmenterTest.php`）。WASM では、`litsea-wasm/tests/web.rs` の `include_bytes!` と `model_bytes` のアーム、`litsea-wasm/tests/generate_fixtures.sh` の行、そのスクリプトで再生成した `litsea-wasm/tests/fixtures.tsv`
- `litsea/benches/bench.rs`: 6つの言語ごとのリストすべてに新しい言語を追加します: `bench_segment_short` の `cases` と `inputs`（`inputs` のエントリがない `cases` のエントリは `unwrap()` で panic します）、`bench_external_corpus` の `segment_cases` と `two_stage_cases`、`bench_segment_into` の `cases` と `two_stage_cases` です。これには `resources/` 配下にコーパスファイル（既存の言語ごとのコーパスと同程度のサイズのパブリックドメインのテキスト）が必要です
- `litsea-cli/tests/cli.rs`: CLI の出力をエンドツーエンドで固定する分割のスモークテストを最低1つ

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
- `language-support/overview.md` と `algorithm/character-type-classification.md` -- どちらも言語ごとのテーブル/セクションを拡張する必要があります
- `pre-trained-models.md` -- 同梱モデルごとのモデルカードに加え、該当する場合は「タグなし（pointwise）モデル」と「二段構成の品詞推定モデル」の比較表
- ルートの `README.md`、バインディングの README（`litsea-*/README.md`）、言語名を含むパッケージのメタデータ（`litsea-nodejs/package.json` の keywords、`litsea-ruby/litsea.gemspec` の description）、`litsea/src/lib.rs` のクレートレベルドキュメント
- `license.md` -- `resources/eval/` のゴールドファイルの出典であるツリーバンクの一覧
- `CHANGELOG.md` -- 未リリースのバージョンの項目
- スイープが完了したとみなす前に `grep -rln "<既存の言語名>" docs/src docs/ja/src` を実行し、見つかった全ファイルを確認してください -- 言語を列挙しているドキュメントは見落としやすいです（本プロジェクト自身の経験: issue #165 はこの確認を一度スキップしてしまい、14 箇所の古い記述が後続の PR でのクリーンアップ待ちになりました）
