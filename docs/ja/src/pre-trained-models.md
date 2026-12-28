# 事前学習済みモデル

Litsea は `models/` ディレクトリに複数の事前学習済みモデルを同梱しています。

## モデルの入手

モデルはリポジトリの [`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリにあります。加えて、各リリースでは、すべての言語モデルを個別のアセットとして添付しています。

```text
https://github.com/mosuka/litsea/releases/download/<tag>/japanese.model
https://github.com/mosuka/litsea/releases/download/<tag>/japanese_pos.model
...
```

これらの URL はリリースごとに固定で、必要な言語だけを取得できます（1 つあたり 86KB〜16MB）。これにより次の 2 つが可能になります。

- CLI は URL を直接受け取れます（CLI は常に `remote_model` feature 付きでビルドされます）。ライブラリも `remote_model` feature を有効にすれば受け取れます: `litsea segment https://github.com/mosuka/litsea/releases/download/<tag>/japanese.model`
- `fromUri` を持たない [WebAssembly バインディング](bindings/wasm.md)でも、ページ側で `fetch` してバイト列を `Segmenter.fromBytes` に渡せます

モデルは、使っている Litsea と同じ版のリリースのものを使ってください。モデルの形式は版によって変わることがあり、Litsea 0.20 以前のモデルは読み込めません（[互換性](advanced/model-file-format.md#互換性)を参照）。また、`main` ではなくリリースタグを指定しておくと、デプロイ先のモデル重みが固定されます。モデルはリリース間で再学習されることがあり、held-out スコアもそれに伴って変わります。

## モデルカタログ

単語分割モデルは、学習コーパスの held-out テスト分割（学習に使用していない文）で
評価しています。ただし `cantonese.model` のツリーバンクには test 分割しかないため、
学習から除いた文書で評価しています（[広東語](language-support/cantonese.md#設定の選び方)を参照）。
同じく test 分割のないコーパスで学習した `classical_tibetan.model` は、学習から除いた
テキストで評価しています（[古典チベット語](language-support/classical-tibetan.md#学習済みモデル)を参照）。
`lao.model` は、ツリーバンクではなくデータセットである HVULao_NLP の test 分割で評価しています。**単語 F1（Word F1）** は単語の完全一致、**境界 F1（Boundary F1）**
は個々の境界判定のスコアです。なお `train` コマンドが出力するのは学習データ自身で
測った *in-sample* 指標であり、ここに示す held-out の値より高くなる点に注意して
ください。

**アルゴリズムについての注記**: 単語分割モデル（`<language>.model`）は 2 クラス（境界／非境界）の Averaged Perceptron として学習した後、
特徴量ごとの 2 つの重みを 1 つに畳み込んでいます（issue #165）。この畳み込みで判定は変わりません:
境界のクラスの重みがもう一方の重み以上なら、その位置から語が始まるので、意味を持つのは
2 つの重みの差だけです。この方法で学習した perceptron は、
同じコーパス・同じテンプレートで AdaBoost の presence-stump 弱学習器より
大幅に高い held-out 品質に達します。代わりにモデルファイルは大きくなります
（非ゼロ重みを持つ特徴量が増えるため）。ここまでのすべてを `litsea train` が行います
（下記の[学習手順](#学習手順)を参照）。

### japanese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 日本語 |
| 学習コーパス | UD Japanese-GSD |
| エポック数 | 100 |
| 特徴量テンプレート | `WC` と `TW` 文字 trigram（issue #336）を含む全 46 個 |
| 剪定後の特徴量数 | \|重み\| 上位 40,000（2 回目の学習の後は 39,501） |
| 単語 F1（held-out） | 97.16% |
| 境界 F1（held-out） | 98.79% |
| ファイルサイズ | 約 1.2 MB |

`TW` 文字 trigram により、held-out の単語 F1 は 96.70% から 97.20% に上がりました
（issue #336）。そのモデルの特徴量は 80,000 個でした。`--prune` が 2 回目の学習を
するようになってからは、半分で足ります（issue #504。
[剪定](training-guide/training-models.md#剪定)を参照）。

### korean.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 韓国語 |
| 学習コーパス | UD Korean-GSD（空白保持 TSV コーパス）。一部の文を 1 行につないだもの（3,628 行） |
| エポック数 | 30 |
| 特徴量テンプレート | タグなし（pointwise、issue #183） |
| 剪定後の特徴量数 | 剪定なし（3,133 特徴量） |
| 単語 F1（held-out） | 99.90% |
| 境界 F1（held-out） | 99.96% |
| ファイルサイズ | 約 86 KB |

韓国語モデルは、元の語節（어절）間の空白を保持したテキストで学習・評価して
います（各空白は独立したトークンとして扱い、空白トークンは F1 の計算から
除外します）。韓国語では空白がほとんどの語境界を示すため、学習時に空白を
参照できるモデルは UD Korean-GSD の基準をほぼ決定的に解決できます -- これが
韓国語の特徴量数・ファイルサイズが小さいままである理由でもあります（モデルが
学習すべき曖昧性がほとんど残っていないため）。日本語と
中国語は空白を使わずに表記されるため、プロトコルは従来のままです。

さらに韓国語モデルは **16 個のタグ依存特徴量テンプレート**
（`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`。直前 1〜3 文字の境界判定結果を参照する）を
**使わずに**学習しています: 空白シグナルがあるため、これらのテンプレートは
計測上何も寄与していませんでした（タグなし 99.91% vs タグあり 99.90%、
特徴量は約 22% 減）。タグ依存特徴を持たないモデルは *pointwise* --
各位置の判定が入力テキストのみに依存する -- ため、`segment()` は逐次
スコアリングパスを丸ごとスキップします（issue #183）。他言語での
トレードオフは後述の[タグなし（pointwise）モデル](#タグなしpointwiseモデル)
を参照してください。

### english.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 英語 |
| 学習コーパス | UD English-EWT（空白保持 TSV コーパス）。敬称とイニシャルのための文を 800 足し、一部の文を 1 行につないだもの（10,640 行） |
| エポック数 | 100 |
| 特徴量テンプレート | タグなし（pointwise、issue #183）、WC 特徴量なし、`TW` 文字 trigram あり（issue #336） |
| 剪定後の特徴量数 | \|重み\| 上位 7,500（2 回目の学習の後は 7,373） |
| 単語 F1（held-out） | 98.55% |
| 境界 F1（held-out） | 99.27% |
| ファイルサイズ | 約 196 KB |

`korean.model` と同様に `english.model` も、元の空白を保持したテキストで
学習・評価しています（各空白は独立したトークンとして扱い、F1 の計算からは
除外します）。空白保持の学習プロトコル、複数語トークン（短縮形）の扱い、
タグなし／WC 特徴量なしの構成（issue #183）と、`TW` ありでの 100 エポック・
10,000 特徴量（issue #336。`--prune` が 2 回目の学習をするようになってからは
7,500、issue #504）を選んだスイープについては
[English](language-support/english.md) を参照してください。`TW` により
held-out の単語 F1 は 98.31% から 98.59% に上がりました。その後、学習用の文の
一部を 1 行につなぐと（issue #501）98.55% になり、1 行に複数の文がある行では
94.54% から 98.51% に上がりました（[コーパスの準備](training-guide/preparing-corpus.md#1-行に複数の文)
を参照）。英語には短縮形
（contraction）、ハイフンでつながる複合語、"U.S." のような略語といった
境界の曖昧性が残っているため、同じ空白保持レシピを共有していても、
held-out の単語 F1 は韓国語のほぼ決定的な 99.90% を下回ります。

### chinese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 中国語（簡体字・繁体字） |
| 学習コーパス | UD Chinese-GSD + UD Chinese-GSDSimp |
| エポック数 | 150 |
| 剪定後の特徴量数 | \|重み\| 上位 60,000（2 回目の学習の後は 58,880） |
| 単語 F1（held-out） | 90.73%（GSD、繁体字）/ 90.62%（GSDSimp、簡体字） |
| 境界 F1（held-out） | 95.64% / 95.60% |
| ファイルサイズ | 約 1.7 MB |

UD Chinese-GSDSimp は UD Chinese-GSD の文を簡体字に変換したものです。中国語の
モデルは両方の train 分割で学習し、両方の test 分割で評価しています（issue #331。
コーパスは[学習手順](#学習手順)を参照）。GSD だけで学習していた以前の
`chinese.model` は、GSD で単語 F1 90.69% でしたが、GSDSimp では 80.68% でした。
合わせたモデルは異なる特徴量が多く、80,000 個に剪定したモデルは 90.46% と 90.33% でした。
`--prune` が 2 回目の学習をするようになってからは、60,000 個で dev の最良値から
1 標準誤差（約 0.27 ポイント）以内に収まります（issue #504。
[剪定](training-guide/training-models.md#剪定)を参照）。

### thai.model

| プロパティ | 値 |
|----------|-------|
| 言語 | タイ語 |
| 学習コーパス | UD Thai-TUD（空白保持 TSV コーパス） |
| エポック数 | 10 |
| 特徴量テンプレート | タグ特徴量、`TW` 文字 trigram（issue #336）と `QW` 文字 4-gram（issue #343）あり、WC 特徴量なし |
| 剪定後の特徴量数 | \|重み\| 上位 17,500（2 回目の学習の後は 17,271） |
| 単語 F1（held-out） | 89.00% |
| 境界 F1（held-out） | 95.81% |
| ファイルサイズ | 約 581 KB |

タイ語はほとんどの語の間に空白を入れずに表記しますが、句と句、文と文の間には
空白があります（TUD の train 分割では語境界の 11.3%）。そのためこのモデルは、
韓国語・英語と同様に空白保持コーパスで学習・評価しています（issue #332）。
タグ依存テンプレートは残しています: タグなしにすると dev 分割で 0.86 ポイント
下がりました（`TW` 導入前の計測、issue #332）。`TW` 文字 trigram により
held-out の単語 F1 は 83.54% から 88.40% に（issue #336）、`QW` 文字 4-gram に
より 89.05% に上がりました（issue #343、35,000 特徴量）。`--prune` が 2 回目の学習を
するようになってからは、その半分で足ります（issue #504）。held-out の test 分割を持つ言語のうち、これより低いのはラオ語だけです（85.36%、別のデータセットでの値）。train 分割のない広東語は、学習から除いた文書でこれより低い値です。文字タイプ、dev 分割での選択、UD Thai-PUD での数値、
`Intl.Segmenter` との比較は[タイ語](language-support/thai.md)を参照してください。

### classical_chinese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 古典中国語（文言） |
| 学習コーパス | UD Classical_Chinese-Kyoto（文の後に段落をつないだもの） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、ベーステンプレートのみ（WC、`TW`、`QW` なし。38 個のうち 22 個） |
| 剪定後の特徴量数 | \|重み\| 上位 20,000（2 回目の学習の後は 19,418） |
| 単語 F1（held-out） | 文ごとに 98.25%、段落ごとに 98.12%（test）。学習から除いた作品では 95.16% |
| 境界 F1（held-out） | 99.26% / 99.36%（test） |
| ファイルサイズ | 約 564 KB |

Kyoto の dev 分割と test 分割は train 分割と同じ作品から切り出されているため、
設定は dev 分割ではなく、train 分割の 8 作品に対する leave-one-document-out で
選びました（issue #334）: 各作品を 1 つずつ学習から除き、段落ごとに採点します。
8 作品の平均は単語 F1 95.16% で、作品ごとには 81.59%（金剛般若波羅蜜經）から
99.07%（禮記）まで開きがあります。test 分割のスコアは、モデルが学習で見た
作品に対するスコアとして読んでください。文字タイプ、テンプレートの比較、
作品ごとのスコアは[古典中国語](language-support/classical-chinese.md)を参照してください。

### vietnamese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ベトナム語 |
| 学習コーパス | UD Vietnamese-VTB の train と dev（空白保持 TSV コーパス）。文の 25% は句読点を語に付け、敬称のための文を 140 足し、一部の文を 1 行につないだもの（2,000 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、ベーステンプレートと `SY` 音節テンプレート（issue #333）: WC、`TW`、`QW` なし（41 個のうち 25 個） |
| 剪定後の特徴量数 | 剪定なし（22,995 特徴量） |
| 単語 F1（held-out） | 90.93%（test）。UD Vietnamese-TueCL では 87.41% |
| 境界 F1（held-out） | 96.50%（test） |
| ファイルサイズ | 約 731 KB |

ベトナム語は音節と音節の間に空白を入れて書き、語が空白を含むことがあるため
（`sinh viên`）、このモデルは空白保持コーパスで学習・評価しており、
セグメンターは 1 つの空白の前後の 2 つのすき間をまとめて判定します
（issue #333）。ほかの同梱モデルと違い、train 分割と dev 分割で学習して
います: VTB の train 分割は dev 分割より小さく、dev のスコアは使う train の
割合とともにまだ上がり続けていたためです。設定はすべて、train だけで学習した
モデルを使って事前に dev で決め、test 分割は同梱のモデルの採点だけに使いました。同じ
学習データで各空白の前後の音節の組を引くと、test 分割で 90.75%、句読点が語に
付いている TueCL で 80.03% です。まとめての判定、音節の特徴量、句読点の処理、
dev 分割での選択は[ベトナム語](language-support/vietnamese.md)を参照してください。

### cantonese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 広東語（粵語） |
| 学習コーパス | UD Cantonese-HK を 5 回、続けて UD Chinese-GSD の train 分割 |
| エポック数 | 30 |
| 特徴量テンプレート | タグなし（pointwise）、中国語と同じくベーステンプレートと `WC`: `TW`、`QW` なし |
| 剪定後の特徴量数 | 剪定なし（125,367 特徴量） |
| 単語 F1（held-out） | 3 つの文書を 1 つずつ学習から除いて合わせた値で 86.76%。どの選択にも使わなかった 4 つ目の文書で 85.22% |
| ファイルサイズ | 約 3.7 MB |

UD Cantonese-HK には test 分割しかないため、同梱のモデルはツリーバンク全体で
学習しており、held-out の値は、同じ方法でその一部から学習したモデルで測った
ものです: 設定は 4 つの文書のうち 3 つでの leave-one-document-out で選び、その
3 つで学習したモデルで 4 つ目を 1 回だけ採点しました（issue #382）。UD
Chinese-GSD（繁体字で書いた書き言葉の標準中国語）の train 分割を加えると、
held-out の単語 F1 は 5.11 ポイント上がりました。機能語のクラス `F` には、中国語の
一覧の代わりに広東語の語（嘅、咗、喺、…）を並べます。`resources/eval/` の
ゴールドファイルはツリーバンク全体で、モデルはこれで学習しています。文字タイプ、
テンプレートの比較、学習データ、文書ごとのスコアは[広東語](language-support/cantonese.md)を
参照してください。

### lao.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ラオ語（ພາສາລາວ） |
| 学習コーパス | HVULao_NLP の train（空白保持 TSV コーパス、9,973 行） |
| エポック数 | 10 |
| 特徴量テンプレート | タグなし（pointwise）、タイ語と同じくベーステンプレート、`TW` 文字 trigram、`QW` 文字 4-gram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（94,122 特徴量） |
| 単語 F1（held-out） | 85.36% |
| 境界 F1（held-out） | 94.47% |
| ファイルサイズ | 約 3.1 MB |

ラオ語はタイ語と同じく、ほとんどの語の間に空白を入れず、句と句の間に空白を
入れて書きます（学習コーパスの語境界の 15.38%）。そのためこのモデルは空白保持
コーパスで学習・評価しています（issue #388）。HVULao_NLP はツリーバンクでは
ありません: 分割したテキストと生のテキストが別々のファイルにあり、
`scripts/corpus/corpus_hvulao.py` が生のテキストの空白を分割したテキストに写します。
文字タイプはタイ語のコードで、ラオ文字を対応するタイ文字のクラスに入れます。
ベトナム語と同じく、セグメンターは空白の前後の 2 つのすき間をまとめて判定し、
それにはタグなしのモデルが必要です。データセットは出典のウェブサイトがどんな
権利を与えたかを述べていないため、ゴールドファイルは `resources/eval/` に
ありません。それを作り直すコマンド、dev 分割での選択、品詞タグの対応付け、
データセットの分割の一貫性は[ラオ語](language-support/lao.md)を参照してください。

### french.model

| プロパティ | 値 |
|----------|-------|
| 言語 | フランス語（français） |
| 学習コーパス | UD French-GSD、French-ParisStories、French-Rhapsodie の train（空白保持 TSV コーパス、17,125 文）、文の半分を組版のスタイルで書き換え、敬称とイニシャルのための文を 580 足し、一部の文を 1 行につないだもの（13,421 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、英語と同じくベーステンプレートと `TW` 文字 trigram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（9,458 特徴量） |
| 単語 F1（held-out） | 99.78%（GSD）、99.61%（ParisStories）、99.59%（Rhapsodie） |
| 境界 F1（held-out） | 99.89%（GSD） |
| ファイルサイズ | 約 255 KB |

フランス語は語の間に空白を入れて書くため、このモデルは英語と同じく空白保持
コーパスで学習・評価しています（issue #437）。文字タイプは英語のコードで、
アクセント付きのラテン文字を文字に、ギユメを句読点に、U+202F を空白に入れます。
学習用の文の半分は、ツリーバンクにない U+2019 の
アポストロフィと、組版したフランス語のノーブレークスペースで書き換えたものです。
これらのスタイルで書き換えた GSD の test 分割でも、単語 F1 は
99.75%〜99.78% です。`du`（`de` + `le`）のような縮約形は 1 トークンです。GSD の test 分割の
ゴールドファイルは `resources/eval/` にあります。dev 分割での選択とスタイルごとの
スコアは[フランス語](language-support/french.md)を参照してください。

### classical_tibetan.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 古典チベット語（ཆོས་སྐད།） |
| 学習コーパス | Tibetan in Digital Communication の 4 つのテキスト（空白保持 TSV コーパス、32,302 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、ベーステンプレート、`TW` 文字 trigram、`SY1`〜`SY7` 音節テンプレート: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（91,086 特徴量） |
| 単語 F1（held-out） | 3 組のテキストを合わせて 91.47%。組ごとには 96.71%、87.75%、88.75% |
| 境界 F1（held-out） | 組ごとに 98.73%、94.71%、95.64% |
| ファイルサイズ | 約 3.7 MB |

古典チベット語は各音節の後に tsheg という記号を書き、語の区切りは書きません
（issue #416）。`SY` テンプレートは、tsheg の両側の 2 つずつの音節を丸ごと読みます。
`SY4`〜`SY7` はチベット語だけのテンプレートです。コーパスには test 分割がなく、同梱のモデルはその全体で学習しているため、
held-out の値は、3 組のテキストのうち 2 組から同じ方法で学習したモデルを、残りの
1 組の末尾 5 分の 1 のページで採点したものです。このページは `resources/eval/` の
ゴールドファイルと同じもので、同梱のモデルにとっては held-out では**ありません**。
対象は古典チベット語で、現代チベット語ではありません。設定の選び方と出典は
[古典チベット語](language-support/classical-tibetan.md)を参照してください。

### spanish.model

| プロパティ | 値 |
|----------|-------|
| 言語 | スペイン語（español） |
| 学習コーパス | UD Spanish-AnCora と Spanish-GSD の train（空白保持 TSV コーパス、28,473 文）、文の半分を組版のスタイルで書き換え、敬称のための文を 140 足し、一部の文を 1 行につないだもの（21,592 行） |
| エポック数 | 10 |
| 特徴量テンプレート | タグなし（pointwise）、フランス語と同じくベーステンプレートと `TW` 文字 trigram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（7,692 特徴量） |
| 単語 F1（held-out） | 99.80%（GSD）、99.94%（AnCora） |
| 境界 F1（held-out） | 99.93%（GSD）、99.98%（AnCora） |
| ファイルサイズ | 約 208 KB |

スペイン語は語の間に空白を入れて書くため、このモデルはフランス語と同じく空白保持
コーパスで学習・評価しており、文字タイプも同じです（issue #474）。動詞に付く代名詞は
それだけで 1 語です（`hacer` + `se`、`situándo` + `se`）。縮約形の `del` と `al` は
1 トークンです。学習用の文の半分は、AnCora にない
ギユメか曲がった引用符、ダッシュ、ノーブレークスペースで書き換えたものです。GSD の test
分割のゴールドファイルは `resources/eval/` にあります。AnCora のものの作り直し方、
dev 分割での選択、学習に使っていないツリーバンクでのスコアは
[スペイン語](language-support/spanish.md)を参照してください。

### portuguese.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ポルトガル語（português） |
| 学習コーパス | UD Portuguese-Bosque（Folha de S. Paulo 紙の文だけ）、-Porttinari、-PetroGold、-PortJur、-DANTEStocks、-Alienista の train（空白保持 TSV コーパス、21,070 文）に、敬称とイニシャルのための文を 940 足し、一部の文を 1 行につないだもの（17,427 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、フランス語と同じくベーステンプレートと `TW` 文字 trigram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（14,801 特徴量） |
| 単語 F1（held-out） | 99.78%（Alienista）、99.92%（Porttinari） |
| 境界 F1（held-out） | 99.92%（Alienista）、99.97%（Porttinari） |
| ファイルサイズ | 約 399 KB |

ポルトガル語は語の間に空白を入れて書くため、このモデルはフランス語と同じく空白保持
コーパスで学習・評価しており、文字タイプも同じです（issue #465）。ハイフンの後の
代名詞は、ハイフンを含めて 1 語です（`tornou` + `-se`）。`do` や `na` のような縮約形は
1 トークンで、`ao` は `a` + `o` です。Alienista の test 分割のゴールドファイルは
`resources/eval/` にあります。ほかの 9 つの test データでのスコア、dev 分割での選択、
テキストの出所は[ポルトガル語](language-support/portuguese.md)を参照してください。

### russian.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ロシア語（русский） |
| 学習コーパス | UD Russian-GSD と、詩を除いた Russian-Taiga の train（空白保持 TSV コーパス、122,772 文。GSD と Taiga の短い文章は 3 回ずつ）の文の半分を組版のスタイルに書き換え、略語のための文を 780 足し、一部の文を 1 行につないだもの（124,421 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、フランス語と同じくベーステンプレートと `TW` 文字 trigram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（23,964 特徴量） |
| 単語 F1（held-out） | 99.28%（GSD）、99.23%（Taiga） |
| 境界 F1（held-out） | 99.68%（GSD）、99.67%（Taiga） |
| ファイルサイズ | 約 675 KB |

ロシア語は語の間に空白を入れて書くため、このモデルはフランス語と同じく空白保持
コーパスで学習・評価しており、キリル文字をラテン文字と同じ分類に入れています
（issue #467）。`г.` や `ул.` のような略語はピリオドを残し、`кто-то` のような語は 1 語の
ままです。GSD の test 分割のゴールドファイルは `resources/eval/` にあります。テキストの
種類ごとのスコア、取り分けたデータでの選択、テキストの出所は
[ロシア語](language-support/russian.md)を参照してください。

### german.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ドイツ語（Deutsch） |
| 学習コーパス | 新聞を除いた UD German-GSD の train（空白保持 TSV コーパス、13,118 文）のテキストを直して 307 文を捨て、残りの半分で引用符とダッシュを組版のスタイルに書き換え（記号があったのは 489 文）、略語と序数のための文を 4,820 足し、一部の文を 1 行につないだもの（13,352 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、フランス語と同じくベーステンプレートと `TW` 文字 trigram: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（7,280 特徴量） |
| 単語 F1（held-out） | 99.83%（PUD の Wikipedia）、99.91%（GSD） |
| 境界 F1（held-out） | 99.94%（PUD の Wikipedia）、99.96%（GSD） |
| ファイルサイズ | 約 195 KB |

ドイツ語は語の間に空白を入れて書くため、このモデルはフランス語と同じく空白保持
コーパスで学習・評価しており、文字タイプもフランス語と同じです（issue #439）。`3.`、
`z. B.`、`bzw.` のような序数と略語はピリオドを残し、ハイフンのある複合語は、ツリーバンクと
同じくハイフンで切れます。ゴールドファイルは GSD のものではなく、モデルの学習に使って
いない UD German-PUD の Wikipedia の 500 文です。テキストの種類ごとのスコア、取り分けた
データでの選択、テキストの出所は[ドイツ語](language-support/german.md)を参照してください。

### persian.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ペルシア語（فارسی） |
| 学習コーパス | UD Persian-PerDT の train（空白保持 TSV コーパス、26,196 文）の一部の文を 1 行につないだもの（19,667 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、ベーステンプレートと `TW` 文字 trigram、空白や記号で区切られた文字列の全体を読む `WD1`: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（11,867 特徴量） |
| 単語 F1（held-out） | 99.76% |
| 境界 F1（held-out） | 99.91% |
| ファイルサイズ | 約 390 KB |

ペルシア語は語の間に空白を入れて書くため、このモデルは英語と同じく空白保持コーパスで
学習・評価しています（issue #463）。語に続けて書いた代名詞やコピュラの形は、ツリーバンクと
同じく別の 1 語です: `کتابش`（彼の本）は `کتاب` と `ش` に分かれます。アラビア語用の文字 `ي`・`ى` と
`ك` は、ペルシア語の `ی` と `ک` として読みます。ゴールドファイルはリポジトリにありません。
作り直すコマンド、dev split での選択、テキストの出所は
[ペルシア語](language-support/persian.md)を参照してください。

### indonesian.model

| プロパティ | 値 |
|----------|-------|
| 言語 | インドネシア語（Bahasa Indonesia） |
| 学習コーパス | UD Indonesian-GSD と UD Indonesian-CSUI の train、UD Indonesian-PUD のニュース（空白保持 TSV コーパス、5,638 文）。GSD のテキストを直し、79 文の `persen` を `%` に書き換え、略語のための文を 1,160、付く語のための文を 240 足し、一部の文を 1 行につないだもの（5,290 行） |
| エポック数 | 20 |
| 特徴量テンプレート | タグなし（pointwise）、ベーステンプレートと `TW` 文字 trigram と `WD1` で、ペルシア語と同じ: WC 特徴量なし |
| 剪定後の特徴量数 | 剪定なし（9,876 特徴量） |
| 単語 F1（held-out） | 99.63%（PUD の Wikipedia）、99.57%（GSD）、99.42%（CSUI） |
| 境界 F1（held-out） | 99.86%（PUD の Wikipedia）、99.84%（GSD）、99.79%（CSUI） |
| ファイルサイズ | 約 275 KB |

インドネシア語は語の間に空白を入れて書くため、このモデルはフランス語と同じ文字タイプで、同じく
空白保持コーパスで学習・評価しています（issue #444）。語に付く代名詞と助詞は、ツリーバンクと同じく
別の 1 語です: `rumahnya`（彼の家）は `rumah` と `nya` に分かれます。ゴールドファイルは、学習に使って
いない UD Indonesian-PUD の Wikipedia の 500 文です。取り分けたデータでの選択とテキストの出所は
[インドネシア語](language-support/indonesian.md)を参照してください。

## 学習手順

同梱モデルは、どれも 1 つのコマンドでコーパスから作ります:

```sh
# <language>.model
litsea train -l <language> --epochs <N> [--tag-free] [--prune <N>] <corpus> <language>.model

# <language>_pos.model
litsea train -l <language> --pos --epochs <N> --stage2-features <set> <corpus> <language>_pos.model
```

| 言語 | 分割モデル | 品詞モデル |
|----------|--------------------|-----------|
| 日本語 | `--epochs 100 --prune 40000` | `--epochs 50 --stage2-features fast` |
| 韓国語 | `--epochs 30 --tag-free` | `--epochs 20 --stage2-features full` |
| 英語 | `--epochs 100 --tag-free --prune 7500` | `--epochs 50 --stage2-features full` |
| 中国語 | `--epochs 150 --prune 60000` | `--epochs 50 --stage2-features balanced` |
| タイ語 | `--epochs 10 --prune 17500` | `--epochs 20 --stage2-features full` |
| 古典中国語 | `--epochs 20 --tag-free --prune 20000` | `--epochs 7 --stage2-features balanced` |
| ベトナム語 | `--epochs 20 --tag-free` | `--epochs 70 --stage2-features full` |
| 広東語 | `--epochs 30 --tag-free` | `--epochs 100 --stage2-features full` |
| ラオ語 | `--epochs 10 --tag-free` | `--epochs 50 --stage2-features balanced` |
| 古典チベット語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| フランス語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| スペイン語 | `--epochs 10 --tag-free` | `--epochs 10 --stage2-features full` |
| ポルトガル語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| ロシア語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| ドイツ語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| ペルシア語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |
| インドネシア語 | `--epochs 20 --tag-free` | `--epochs 20 --stage2-features full` |

1 つのコーパスから、その言語の両方のモデルができます。`--pos` を付けなければ、
`litsea train` はタグを使いません。ラオ語だけは、含む文の違う 2 つのコーパスがあります。

同梱モデルは、以下のコーパスとこれらのコマンドで作りました。もう一度流すと、バイト単位で
同じファイルができます（issue #504。Linux で確認）。10 の言語のコーパスの無作為な選択は
シードで決まり、指定しなければ 0 です。別のシードではスコアが少し変わります。シード 0〜7
では、`vietnamese.model` の test 分割での単語 F1 は 90.79%〜90.94% でした。

エポック数と剪定は、言語ごとに held-out のデータでのスイープで選びます。エポック数は
`litsea train --dev` で、剪定は `litsea train --prune` の大きさをいくつか変えて比べます
（[剪定](training-guide/training-models.md#剪定)を参照）。
大まかな傾向として、品質は少数のエポックを大きく超えて向上し続け、最終的には
プラトーに達するか（タイ語は約 30 エポックを超えると軽度のオーバーフィットが
見られます）、単一の「正しい」エポック数があるわけではありません。剪定したモデルの
大きさは、試したうちで、スコアが最良値から 1 標準誤差以内に収まる最も小さいものです。

日本語のコーパスは、UD Japanese-GSD の train 分割です:

```sh
train=$(bash scripts/corpus/download_udtreebank.sh -l ja -o /tmp)
litsea corpus convert --format space "$train" japanese_corpus.txt
```

以下のコーパスは、ラオ語と古典チベット語を除いて、`scripts/corpus/download_udtreebank.sh` が
既定で clone する UD リリース r2.19 から作ります。

韓国語・英語・ベトナム語・フランス語・スペイン語・ポルトガル語・ロシア語・ドイツ語・
ペルシア語・インドネシア語のコーパスは、最後に [`litsea corpus join`](litsea-cli/corpus.md#corpus-join)
を通し、一部の文を 1 行につなぎます。韓国語とペルシア語以外は、その前に
[`litsea corpus augment`](litsea-cli/corpus.md#corpus-augment) を通し、一部の文を
書き換え、`Prof.` などの敬称のための文を足します（issue #501。[コーパスの準備](training-guide/preparing-corpus.md#ツリーバンクにないもの)を参照）。
ロシア語、ドイツ語、ペルシア語、インドネシア語以外のエポック数と特徴量セットは、文をつなぎ、敬称のための文を足す前に、
1 行 1 文のコーパスで選んだもので、選び直していません。

韓国語と英語のコーパスは、UD Korean-GSD と English-EWT の train 分割です。英語には
敬称とイニシャルのための文を足します:

```sh
ko=$(bash scripts/corpus/download_udtreebank.sh -l ko -o /tmp)
litsea corpus convert "$ko" /tmp/ko.tsv
litsea corpus join /tmp/ko.tsv korean_corpus.tsv

en=$(bash scripts/corpus/download_udtreebank.sh -l en -o /tmp)
litsea corpus convert "$en" /tmp/en.tsv
litsea corpus augment -l english /tmp/en.tsv /tmp/en_augmented.tsv
litsea corpus join /tmp/en_augmented.tsv english_corpus.tsv
```

中国語のコーパスは、UD Chinese-GSD の train 分割（繁体字）の後に、UD
Chinese-GSDSimp の train 分割（同じ文の簡体字）をつないだものです。どちらも
リリース r2.19 から作ります（issue #331）:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
gsdsimp=$(bash scripts/corpus/download_udtreebank.sh -l zh-hans -o /tmp)
litsea corpus convert --format space "$gsd" "$gsdsimp" chinese_corpus.txt
```

タイ語のコーパスは、リリース r2.19 の UD Thai-TUD の train 分割を、空白を
保持して書き出したものです（issue #332）:

```sh
tud=$(bash scripts/corpus/download_udtreebank.sh -l th -o /tmp)
litsea corpus convert "$tud" thai_corpus.tsv
```

古典中国語のコーパスは、リリース r2.19 の UD Classical_Chinese-Kyoto の train
分割を、文の後に段落をつないで書き出したものです（issue #334）:

```sh
kyoto=$(bash scripts/corpus/download_udtreebank.sh -l lzh -o /tmp)
litsea corpus convert --format space "$kyoto" /tmp/kyoto.txt
litsea corpus convert --format space --paragraphs "$kyoto" /tmp/kyoto_par.txt
cat /tmp/kyoto.txt /tmp/kyoto_par.txt > classical_chinese_corpus.txt
```

ベトナム語のコーパスは、リリース r2.19 の UD Vietnamese-VTB の train 分割と
dev 分割を空白を保持して書き出し、dev の 161 個の `LBKT` と `RBKT` の
トークンを `(` と `)` に戻し、文の 4 分の 1 を句読点を語に付けた形に
書き換え（issue #333）、敬称のための文を足してから、一部の文を 1 行につないだものです:

```sh
vtb=$(bash scripts/corpus/download_udtreebank.sh -l vi -o /tmp)
litsea corpus convert "$vtb" "${vtb%train.conllu}dev.conllu" /tmp/vi.tsv
perl -pi -e 's{(?<![^\t])LBKT/}{(/}g; s{(?<![^\t])RBKT/}{)/}g' /tmp/vi.tsv
litsea corpus augment -l vietnamese /tmp/vi.tsv /tmp/vi_augmented.tsv
litsea corpus join /tmp/vi_augmented.tsv vietnamese_corpus.tsv
```

広東語のコーパスは、test 分割しかないリリース r2.19 の UD Cantonese-HK
ツリーバンク全体を 5 回繰り返し、同じリリースの UD Chinese-GSD の train 分割を
続けたものです（issue #382）:

```sh
hk=$(bash scripts/corpus/download_udtreebank.sh -l yue -o /tmp)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l zh -o /tmp)
litsea corpus convert --format space "$hk" "$hk" "$hk" "$hk" "$hk" "$gsd" cantonese_corpus.txt
```

ラオ語のコーパスは、commit ec8be4f1 の HVULao_NLP の学習用の分割で、分割した文に
生の文の空白を写したもの、品詞用にはそのタグを UPOS に対応付けたものです
（issue #388）:

```sh
hvu=$(bash scripts/corpus/download_hvulao.sh -o /tmp)
scripts/corpus/corpus_hvulao.py "$hvu" lao_corpus.tsv
scripts/corpus/corpus_hvulao.py --pos "$hvu" lao_corpus_pos.tsv
```

フランス語のコーパスは、UD French-GSD、French-ParisStories、French-Rhapsodie の
学習用の分割で、文の半分を組版のスタイルで書き換え（issue #437）、敬称とイニシャルの
ための文を足してから、一部の文を 1 行につないだものです:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l fr -o /tmp)
parisstories=$(bash scripts/corpus/download_udtreebank.sh -l fr-parisstories -o /tmp)
rhapsodie=$(bash scripts/corpus/download_udtreebank.sh -l fr-rhapsodie -o /tmp)
litsea corpus convert "$gsd" "$parisstories" "$rhapsodie" /tmp/fr.tsv
litsea corpus augment -l french /tmp/fr.tsv /tmp/fr_augmented.tsv
litsea corpus join /tmp/fr_augmented.tsv french_corpus.tsv
```

古典チベット語のコーパスは、classical-tibetan-corpus の commit ef1be0ab の 4 つの
テキストに、生のテキストの空白を戻したものです（issue #416）:

```sh
tib=$(bash scripts/corpus/download_tibetan.sh -o /tmp)
scripts/corpus/corpus_tibetan.py --pos "$tib" classical_tibetan_corpus.tsv
```

スペイン語のコーパスは、UD Spanish-AnCora と Spanish-GSD の学習用の分割で、
文の半分を組版のスタイルで書き換え（issue #474）、敬称のための文を足してから、
一部の文を 1 行につないだものです:

```sh
ancora=$(bash scripts/corpus/download_udtreebank.sh -l es -o /tmp)
gsd=$(bash scripts/corpus/download_udtreebank.sh -l es-gsd -o /tmp)
litsea corpus convert "$ancora" "$gsd" /tmp/es.tsv
litsea corpus augment -l spanish /tmp/es.tsv /tmp/es_augmented.tsv
litsea corpus join /tmp/es_augmented.tsv spanish_corpus.tsv
```

ポルトガル語のコーパスは、6 つのツリーバンクの学習用の分割で、UD Portuguese-Bosque
からは Folha de S. Paulo の文だけを使います（issue #465）。敬称とイニシャルのための
文を足してから、一部の文を 1 行につなぎます:

```sh
bosque=$(bash scripts/corpus/download_udtreebank.sh -l pt-bosque -o /tmp)
porttinari=$(bash scripts/corpus/download_udtreebank.sh -l pt -o /tmp)
petrogold=$(bash scripts/corpus/download_udtreebank.sh -l pt-petrogold -o /tmp)
portjur=$(bash scripts/corpus/download_udtreebank.sh -l pt-portjur -o /tmp)
dantestocks=$(bash scripts/corpus/download_udtreebank.sh -l pt-dantestocks -o /tmp)
alienista=$(bash scripts/corpus/download_udtreebank.sh -l pt-alienista -o /tmp)
# Folha de S. Paulo の文だけ（ライセンスの節を参照）
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# sent_id = CF/' "$bosque" > /tmp/bosque_folha.conllu
litsea corpus convert /tmp/bosque_folha.conllu "$porttinari" "$petrogold" "$portjur" \
  "$dantestocks" "$alienista" /tmp/pt.tsv
litsea corpus augment -l portuguese /tmp/pt.tsv /tmp/pt_augmented.tsv
litsea corpus join /tmp/pt_augmented.tsv portuguese_corpus.tsv
```

ロシア語のコーパスは、UD Russian-GSD と、詩を除いた Russian-Taiga の train 分割です
（issue #467）。Taiga の本を児童書、ほかの本の順に 1 回、その後に Taiga の短い文章と GSD を 3 回ずつ入れます。本には
数が少ないためです。文の半分を組版のスタイルに書き換え、略語のための文を足してから、
一部の文を 1 行につなぎます:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l ru -o /tmp)
taiga=$(bash scripts/corpus/download_udtreebank.sh -l ru-taiga -o /tmp)
# Taiga の児童書、ほかの本、詩を除いた短い文章（ライセンスの節を参照）
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# genre = fiction-kids/' \
  "${taiga%a.conllu}"[a-e].conllu > /tmp/ru_kids.conllu
awk 'BEGIN { RS = ""; ORS = "\n\n" } /# genre = nonfiction-academic-encycl/' \
  "${taiga%a.conllu}"[a-e].conllu > /tmp/ru_books.conllu
awk 'BEGIN { RS = ""; ORS = "\n\n" } !/# genre = (fiction-kids|nonfiction-academic-encycl|poetry)/' \
  "${taiga%a.conllu}"[a-e].conllu > /tmp/ru_short.conllu
litsea corpus convert /tmp/ru_kids.conllu /tmp/ru_books.conllu /tmp/ru_short.conllu \
  /tmp/ru_short.conllu /tmp/ru_short.conllu "$gsd" "$gsd" "$gsd" /tmp/ru.tsv
litsea corpus augment -l russian /tmp/ru.tsv /tmp/ru_augmented.tsv
litsea corpus join /tmp/ru_augmented.tsv russian_corpus.tsv
```

このコーパスでの学習には、`russian_pos.model` で 33.6 GB、`russian.model` で 18.8 GB の
メモリを使います。

ドイツ語のコーパスは、新聞を除いた UD German-GSD の train 分割です（issue #439）。
`litsea corpus augment` がテキストを直し、文の半分を組版のスタイルに書き換え、略語と序数の
ための文を足してから、一部の文を 1 行につなぎます:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l de -o /tmp)
# 文 1501〜2200 の新聞を除く（ライセンスの節を参照）
awk 'BEGIN { RS = ""; ORS = "\n\n" } { n = substr($4, 8) + 0 } n <= 1500 || n > 2200' \
  "$gsd" > /tmp/de.conllu
litsea corpus convert /tmp/de.conllu /tmp/de.tsv
litsea corpus augment -l german /tmp/de.tsv /tmp/de_augmented.tsv
litsea corpus join /tmp/de_augmented.tsv german_corpus.tsv
```

ペルシア語のコーパスは、UD Persian-PerDT の train 分割の一部の文を 1 行につないだもの
です（issue #463）:

```sh
fa=$(bash scripts/corpus/download_udtreebank.sh -l fa -o /tmp)
litsea corpus convert "$fa" /tmp/fa.tsv
litsea corpus join /tmp/fa.tsv persian_corpus.tsv
```

インドネシア語のコーパスは、UD Indonesian-GSD と Indonesian-CSUI の train 分割と、UD Indonesian-PUD の
ニュースです（issue #444）。`litsea corpus augment` が GSD のテキストを直し、一部の文の `persen` を `%` に
書き換え、略語と付く語のための文を足してから、一部の文を 1 行につなぎます:

```sh
gsd=$(bash scripts/corpus/download_udtreebank.sh -l id -o /tmp)
csui=$(bash scripts/corpus/download_udtreebank.sh -l id-csui -o /tmp)
pud=$(bash scripts/corpus/download_udtreebank.sh -l id-pud -o /tmp)
# ニュースだけを使う。PUD の残り半分（Wikipedia）はゴールドファイル
awk '/^# sent_id/ { news = / = n/ } news' "$pud" > /tmp/id_pud_news.conllu
litsea corpus convert "$gsd" "$csui" /tmp/id_pud_news.conllu /tmp/id.tsv
litsea corpus augment -l indonesian /tmp/id.tsv /tmp/id_augmented.tsv
litsea corpus join /tmp/id_augmented.tsv indonesian_corpus.tsv
```

## タグなし（pointwise）モデル

境界特徴量テンプレートのうち 16 個（`UP*`/`BP*`/`UQ*`/`BQ*`/`TQ*`）は、
モデル自身が直前 1〜3 文字で下した境界判定の結果を参照します。これは
各判定を直前の判定に連鎖させるため、`segment()` のスコアリングを厳密に
逐次的なパスへ縛り付けます。これらを**使わずに**学習したモデル
（`litsea train --tag-free`）は *pointwise* -- 各位置が入力テキスト
のみに依存する -- になり、`segment()` はモデルのロード時にこれを検出して
逐次パスを丸ごとスキップします（issue #183）。

タグ特徴量の価値は言語によって大きく異なります（韓国語・日本語・中国語は
UD GSD テスト分割上の、収束確認済みエポックスイープによる計測値です。英語は
UD English-EWT の dev split での計測値で、表の下の注記を参照してください。
issue #183）:

| 言語 | 単語 F1（タグあり） | 単語 F1（タグなし） | スループット変化 |
|------|--------------------|--------------------|------------------|
| 韓国語 | 99.90% | **99.91%** | 高速化（逐次パスをスキップ） |
| 英語 | 98.71% | **98.68%\*** | 高速化（逐次パスをスキップ） |
| 日本語 | **96.70%** | 96.33% | 実測 end-to-end 約 +45〜50% |
| 中国語† | **90.69%** | 90.18% | 実測 end-to-end 約 +12% |
| タイ語‡ | **82.76%** | 81.90% | 実測 end-to-end 約 +22% |
| 古典中国語§ | 95.21% | **95.21%** | 高速化（逐次パスをスキップ） |
| 広東語¶ | **86.93%** | 86.76% | 高速化（逐次パスをスキップ） |
| ラオ語‖ | **86.80%** | 86.71% | 高速化（逐次パスをスキップ） |

† UD Chinese-GSD だけで学習していた以前の `chinese.model` での計測値です。GSD と
GSDSimp で学習し直したとき（issue #331）には、この行を測り直していません。

\* 英語の dev split での比較（タグあり 98.71% vs タグなし 98.68%、差は
0.03pt）はどちらを選んでも大差ない水準であり、同梱モデルは韓国語と同じ
スループット上の理由からタグなしで出荷しています。当時の `english.model`
の held-out テスト分割の数値（98.31%）はスイープの最後に一度だけ計測した
ものであり、この dev split の対比とは直接比較できません。

‡ UD Thai-TUD の dev 分割、30 エポック（issue #332）。スループットの変化は、
TUD の train テキストに対して 1 コアに固定した `litsea segment` で測った値です
（毎秒 34.6M 文字に対し 42.2M 文字）。

§ UD Classical_Chinese-Kyoto の train 分割の 8 作品を 1 つずつ学習から除いて
測った値の平均で、それぞれの側の最良の設定での値です（issue #334）。差は
-0.00 ポイントで、標準誤差は 0.02 です。

¶ UD Cantonese-HK の 4 つの文書のうち 3 つを 1 つずつ学習から除いて合わせた値で、
UD Chinese-GSD の train 分割を学習データに含め、それぞれの側の最良の設定での値です
（issue #382）。差は +0.17 ポイントで、標準誤差は 0.26 です。

‖ HVULao_NLP の dev 分割（学習用の 1,000 行ごとの最後の 100 行）で、`TW` と `QW` の
テンプレートを使い、タグなしの側では空白をまとめて判定し、それぞれの側の最良の
エポック数での値です（issue #388）。差は丸める前で +0.10 ポイントで、標準誤差は 0.14 です。

古典中国語、広東語、ラオ語以外のどの行もその時点のテンプレートで、`TW` 文字 trigram
（issue #336）の導入前に計測したものです。`TW` ありでの比較はやり直して
いません。

語節間の空白シグナルがある韓国語ではタグ特徴量は何も寄与しないため、
`korean.model` はタグなしで同梱しています（サイズも約 22% 減）。英語も
同じ理由（空白シグナルが支配的であるため）でほぼ同様の状況にあります。
語のほぼすべてが 1 文字である古典中国語でもタグ特徴量は差を生まなかったため、
`classical_chinese.model` もタグなしで同梱しています。
広東語ではタグ特徴量の差が 1 標準誤差以内だったため、`cantonese.model` も
タグなしで同梱しています。
ラオ語でも同じだったため、`lao.model` もタグなしで同梱しており、そのセグメンターは
ベトナム語と同じく空白の前後の 2 つのすき間をまとめて判定します
（[ラオ語](language-support/lao.md#特徴量テンプレート)を参照）。
フランス語は表にありません: `french.model` は英語と同じくタグなしで同梱しており、
設定はタグなしのモデルの中だけで選びました
（[フランス語](language-support/french.md#設定の選び方)を参照）。
古典チベット語、スペイン語、ポルトガル語、ロシア語、ドイツ語、ペルシア語、インドネシア語も
同じで、`classical_tibetan.model`、`spanish.model`、`portuguese.model`、`russian.model`、
`german.model`、`persian.model`、`indonesian.model` はタグなしで同梱しており、設定はタグなしの
モデルの中だけで選びました。
ベトナム語は表にありません: セグメンターが空白の前後の 2 つのすき間を
まとめて判定し、それには pointwise のモデルが必要なため、`vietnamese.model`
はタグなしで同梱しています
（[ベトナム語](language-support/vietnamese.md#空白を-1-回で判定する)を参照）。
日本語・中国語・タイ語ではまだ単語 F1 で 0.37〜0.86pt の価値があるため、
同梱モデルはタグ特徴量を保持しています -- 品質がデフォルトです。
速度を優先するワークロードでは、上記の手順に extract ステップの
`--tag-free` を加えて再学習してください。スループットの数値は本
プロジェクトの開発マシンで[ベンチマーク](advanced/benchmarking.md)の
ペア計測方法論により測定したものなので、持ち越せるのは絶対値ではなく
比率と考えてください。

日本語と中国語のスループットの変化は issue #183 のときに測ったものです。
その後 issue #318 で逐次パスを 4 つの表に畳み込み、同梱の `japanese.model`
と `chinese.model` での `segment()` は 1.18 倍と 1.30 倍の速さになりました
（1 コア、`external_corpus` のコーパス）。そのため、タグなしで再学習して
得られる速さは今はこれより小さいと考えられますが、測り直してはいません。

## 二段構成の品詞推定モデル

[二段構成アーキテクチャ](algorithm/two-stage-tagging.md)（issue #147）は、
文字位置ごとに全 UPOS クラスを採点する代わりに、二値の境界分類器で分割し、
確定した各単語を候補タグ語彙表と単語単位のタガーでタグ付けします。

held-out 行は UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB テスト分割に対して `litsea evaluate` で測定した
単語 / タグ付き単語 F1 です（[モデルの評価](training-guide/evaluating-models.md)を
参照）。広東語の行は、`cantonese.model` と同じく、UD Cantonese-HK の文書を学習から
除いて測ったもので、ラオ語の行は HVULao_NLP の test 分割で、フランス語の行は UD French-GSD の test 分割で、スペイン語の行は UD Spanish-GSD と Spanish-AnCora の test 分割で、ポルトガル語の行は UD Portuguese-Alienista と -Porttinari の test 分割で、ロシア語の行は UD Russian-GSD と -Taiga の test 分割で、ドイツ語の行は UD German-PUD と、UD German-GSD の test 分割で、ペルシア語の行は UD Persian-PerDT の test 分割で、インドネシア語の行は UD Indonesian-PUD と、UD Indonesian-GSD と -CSUI の test 分割で、古典チベット語の行は `classical_tibetan.model` と同じく学習から除いたテキストで測ったものです。日本語や中国語のような言語は空白を使わずに表記される
ため、コーパスと実際の入力は同一のものです。ほかの言語のテキストには、語と語の間（韓国語、英語）、
音節と音節の間（ベトナム語）、句と句の間（タイ語）などに空白があります。これらの言語（[言語間の違い](language-support/overview.md#言語間の違い)を参照）は
**空白保持**コーパス（issue #198）で学習・評価して
いるため、以下の数値も同様に実運用の数値です。
「stage-2 特徴量セット」は単語単位テンプレートの選択
（`fast`、`balanced`、`full`。[モデルの学習](training-guide/training-models.md#単語分割と品詞推定)を参照）
で、[二段構成タグ付け](algorithm/two-stage-tagging.md#stage-2-特徴量セットの選び方)の
実測トレードオフから言語ごとに同梱モデル用に選定しています。スループットは
[ベンチマーク](advanced/benchmarking.md)ページと同じコーパスに対する
`cargo bench -- external_corpus` によるもので、本プロジェクトの開発機で
計測しています（専用のアイドルハードウェアではありません --
そのページの方法論の注記を参照）。

**エポック数についての注記**: 二段構成の同梱にあたって行ったエポックスイープ
（10〜150 エポック）では、stage 1 の**分割**品質は特に 10 エポックを大きく
超えて向上し続け、50 エポック付近でプラトーに達することが判明しました
-- 以下の同梱二段構成モデルは、このスイープから得た 50 エポックを使用して
います。ただし `korean_pos.model` は例外で、空白保持コーパスで再学習した
際（issue #198）に新しいコーパスの dev split でスイープし直し、20 エポックを
選びました（下記の韓国語のプロトコルについての注記を参照）。`thai_pos.model`
も例外で、10〜100 エポックの dev split でのスイープから 20 エポックを選びました
（issue #332）。`classical_chinese_pos.model` も例外で、学習から除いた作品での
3〜50 エポックのスイープから 7 エポックを選びました（issue #334）。
`vietnamese_pos.model` も例外で、10〜100 エポックの dev split でのスイープで
最良だった 70 エポックを使います（issue #333）。`cantonese_pos.model` も例外で、
学習から除いた文書での 10〜150 エポックのスイープから 100 エポックを選びました
（issue #382）。`lao_pos.model` は、10〜100 エポックの dev 分割でのスイープで
最良だった 50 エポックを使います（issue #388）。`french_pos.model` は、10、20、50
エポックの dev 分割でのスイープから 20 エポックを使います（issue #437）。
`classical_tibetan_pos.model` も、学習から除いたテキストでの 5〜50 エポックの
スイープで最良だった 20 エポックを使います（issue #416）。`spanish_pos.model` は
10 エポックを使います。dev 分割では、20 エポックと 50 エポックも互角でした
（issue #474）。`portuguese_pos.model` は、5〜50 エポックの dev 分割でのスイープから
20 エポックを使います（issue #465）。`russian_pos.model` も 20 エポックで、比べたのは
10 エポックだけです（issue #467）。`german_pos.model` は 20 エポックで、10 エポックと
40 エポックも互角でした（issue #439）。`persian_pos.model` は 20 エポックで、dev split では
10 エポックを上回り、40 エポックと互角でした（issue #463）。`indonesian_pos.model` は 20 エポックで、
10 エポックと 50 エポックも互角でした（issue #444）。再学習の際、
一発の低エポック実行ではこのアーキテクチャの到達可能な品質を過小評価する
ことになります
（[方法論についての注記](algorithm/two-stage-tagging.md#方法論についての注記-十分な学習エポック数を使う)を参照）。

### japanese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 日本語 |
| 学習コーパス | UD Japanese-GSD（7,050 文） |
| エポック数 | 50 |
| stage-2 特徴量セット | `fast` |
| 単語 F1（held-out） | 97.11% |
| タグ付き単語 F1（held-out） | 93.20% |
| スループット | 8.44M chars/s（同じ実行で以前のモデルは 9.84M。issue #336） |
| ファイルサイズ | 約 8.2 MB |

### chinese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 中国語（簡体字・繁体字） |
| 学習コーパス | UD Chinese-GSD + UD Chinese-GSDSimp（各 3,997 文） |
| エポック数 | 50 |
| stage-2 特徴量セット | `balanced` |
| 単語 F1（held-out） | 90.70%（GSD、繁体字）/ 90.79%（GSDSimp、簡体字） |
| タグ付き単語 F1（held-out） | 81.99% / 82.04% |
| スループット | 8.72M chars/s（同じ実行で以前のモデルは 8.99M。issue #331） |
| ファイルサイズ | 約 12 MB |

### korean_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 韓国語 |
| 学習コーパス | UD Korean-GSD（4,400 文、3,628 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.88% |
| タグ付き単語 F1（held-out） | 94.06% |
| スループット | 11.27M chars/s |
| ファイルサイズ | 約 4.1 MB |

韓国語のスループットのプロファイルは語彙表に起因します: held-out
テキストの 34.5% が未知語（学習時に未出現の表層）で、未知語は常に
stage 2 の全クラスフォールバックを払うことになり、安価な dominance
スキップや候補マスクの経路を使えません。そのため日本語・中国語より
多くの割合の韓国語の単語が stage 2 のフルコストを負担します。

**韓国語のプロトコルについての注記**: `korean_pos.model` は空白保持 TSV
コーパス（issue #198）で学習しており、これは `korean.model` が使うのと
同じプロトコルです。そのため単語 F1（99.88%）は `korean.model` の 99.90%
と直接比較でき、二段構成の stage 1 分類器はいまや専用の分割モデルと
ほぼ同等に達しています。issue #198 までは空白非保持の `word/POS`
コーパスで学習しており、実際のスペース付き入力に対するスコアは 94.01%
でした。学習プロトコルの切り替えにより **単語 F1 +5.9 ポイント、
タグ付き単語 F1 +10.8 ポイント**向上しています。再学習に伴い、stage-2
特徴量セットは `balanced` から `full` へ、エポック数は 50 から 20 へ
変更しました。いずれも新しいコーパス上の dev split スイープから
選び直したものです。

### english_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 英語 |
| 学習コーパス | UD English-EWT（12,544 文に 800 文を足した 10,640 行、空白保持 TSV プロトコル） |
| エポック数 | 50 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 98.59% |
| タグ付き単語 F1（held-out） | 90.79% |
| スループット | 13.89M chars/s（同じ実行で以前のモデルは 16.07M。issue #336） |
| ファイルサイズ | 約 3.4 MB |

**英語のプロトコルについての注記**: `english_pos.model` は空白保持 TSV
コーパス（issue #198）で学習しているため、単語 F1（98.59%）は
`english.model` の 98.55% と直接比較でき、二段構成の stage 1 分類器は
専用の分割モデルと同等です。

これはモデルカタログの中で最大の品質変化です。issue #198 までは、
二段構成パイプラインはコーパスを空白なしで連結したテキストで学習して
おり、英語のテキストが実際に含んでいる空白を捨てていました。その結果、
モデルのスコアは空白非保持プロトコルで **70.33%**、実際のスペース付き
入力で **77.55%** でした。入力が本来持っている空白どおりに学習すること
で、**単語 F1 +20.8 ポイント、タグ付き単語 F1 +20.7 ポイント**向上し、
推論も約 3.6 倍高速になりました（当時の測定で 2.05M -> 7.32M chars/s）: 空白が候補
1 個の語彙表エントリを持つようになったため、トークンの約 43% が stage 2
の分類器ではなく packed モデルの固定タグ経路でタグ付けされます。

この変更は 2 つの異なる学習と推論のミスマッチを同時に解消しました。
stage 1 は、英語のほぼすべての語境界を示す空白文字を一度も見て
いませんでした。stage 2 の文脈特徴量（`L*`/`R*`/`cl*`/`cr*`）も影響を
受けており、推論時に単語の隣は通常空白であるのに対し、空白非保持の
学習では次の単語の文字になっていました。どちらも現在は
`segment` が実際に計算するものと一致しています。

### thai_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | タイ語 |
| 学習コーパス | UD Thai-TUD（2,902 文、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 89.09% |
| タグ付き単語 F1（held-out） | 77.79% |
| スループット | 12.12M chars/s（同じ実行で `QW` なしのモデルは 13.46M。issue #343） |
| ファイルサイズ | 約 4.3 MB |

`thai_pos.model` は `thai.model` と同じ空白保持コーパスで学習しており
（issue #332）、単語 F1（89.09%）は `thai.model` の 89.00% と標準誤差の範囲内で
一致します。正しく分割された単語の約 87% は正しいタグも得ているため、タグ付きの
スコアを押し下げているのはタグ付けではなく分割です（[タイ語](language-support/thai.md#文字-trigram)を参照）。

### classical_chinese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 古典中国語（文言） |
| 学習コーパス | UD Classical_Chinese-Kyoto（74,609 文の後に、同じテキストを 4,020 段落にしたもの） |
| エポック数 | 7 |
| stage-2 特徴量セット | `balanced` |
| 単語 F1（held-out） | 文ごとに 98.04%、段落ごとに 98.02%（test）。学習から除いた作品では 95.10% |
| タグ付き単語 F1（held-out） | 87.83% / 86.58%（test）。学習から除いた作品では 80.71% |
| スループット | 未計測。同じテキストで、タグ付けの命令数は `chinese_pos.model` の 1.11 倍、読み込みの命令数は 0.48 倍（[二段構成タグ付け](algorithm/two-stage-tagging.md#実測の品質とスループット)を参照） |
| ファイルサイズ | 約 5.8 MB |

エポック数と特徴量セットは、`classical_chinese.model` と同じく学習から除いた
作品で選びました: 学習で見ていない作品でのタグ付けは、どの特徴量セットでも
エポック数を増やすほど悪くなりましたが、大半が train 分割にもある作品である
dev 分割では、20〜30 エポックまで向上し続けました。Kyoto のテキストには
句読点がないため、このモデルはほとんどの句読点を語のようにタグ付けし、
`VERB` になることが多くあります
（[古典中国語](language-support/classical-chinese.md#句読点)を参照）。

### vietnamese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ベトナム語 |
| 学習コーパス | UD Vietnamese-VTB の train と dev（2,523 文に 140 文を足した 2,000 行、空白保持 TSV プロトコル）。文の 25% は句読点を語に付けたもの |
| エポック数 | 70 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 91.14%（test）。UD Vietnamese-TueCL では 87.51% |
| タグ付き単語 F1（held-out） | 80.43%（test）。TueCL では 70.57% |
| スループット | 未計測。同じテキストで、タグ付けの命令数は `english_pos.model` の 1.07 倍、読み込みの命令数は 0.70 倍（[二段構成タグ付け](algorithm/two-stage-tagging.md#実測の品質とスループット)を参照） |
| ファイルサイズ | 約 2.5 MB |

このモデルの stage 1 はタグ依存テンプレートを持つため、空白の 2 つのすき間を
まとめてではなく 1 つずつ判定します。それでも VTB の test 分割を
`vietnamese.model` と同じ程度に分割します（単語 F1 91.14% と 90.93%）。
文頭・文末の空白と連続する空白は、こちらでもそれだけで 1 トークンになります
（[ベトナム語](language-support/vietnamese.md#空白を-1-回で判定する)を参照）。

### cantonese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 広東語（粵語） |
| 学習コーパス | UD Cantonese-HK（1,004 文）を 5 回、続けて UD Chinese-GSD の train 分割（3,997 文） |
| エポック数 | 100 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 3 つの文書を 1 つずつ学習から除いて合わせた値で 87.12%。4 つ目の文書で 85.11% |
| タグ付き単語 F1（held-out） | 合わせた値で 74.40%。4 つ目の文書で 73.25% |
| スループット | 未計測。同じテキストで、タグ付けの命令数は `chinese_pos.model` の 1.31 倍、読み込みの命令数は 1.15 倍（[二段構成タグ付け](algorithm/two-stage-tagging.md#実測の品質とスループット)を参照） |
| ファイルサイズ | 約 15.6 MB |

特徴量セットとエポック数は、`cantonese.model` と同じく、学習から除いた文書で
選びました。70 エポックで `full` は `balanced` と `fast` をタグ付き単語 F1 で
1.7〜1.8 ポイント上回り、100 エポックは 70 エポックより 0.21 ポイント上でした。
150 エポックは 100 エポックと同じ値でした。
広東語のデータだけで学習すると、約 1.3 MB のモデルでタグ付き単語 F1 は 70.81%
（`full`、20 エポック）です。

### lao_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ラオ語（ພາສາລາວ） |
| 学習コーパス | HVULao_NLP の train（9,904 行、空白保持 TSV プロトコル）、28 個のタグを UPOS に対応付け |
| エポック数 | 50 |
| stage-2 特徴量セット | `balanced` |
| 単語 F1（held-out） | 85.12% |
| タグ付き単語 F1（held-out） | 77.52% |
| スループット | 未計測 |
| ファイルサイズ | 約 5.7 MB |

特徴量セットとエポック数は、`lao.model` の dev 分割で選びました（issue #388）:
50 エポックの `balanced` は、50 エポックの `fast`（標準誤差 0.05）と `full`
（標準誤差 0.11）をタグ付き単語 F1 で 0.12 ポイント上回りました。HVULao_NLP は
独自の 28 個の品詞でタグ付けしています。`scripts/corpus/corpus_hvulao.py --pos` は、
ラオ語の機能語と同源のタイ語の語に UD Thai-TUD が付ける UPOS に従って、これらを
UPOS に対応付けます（表は[ラオ語](language-support/lao.md#品詞タグ)を参照）。
held-out の値は、データセットがタグを付けている test の 980 文での値です。
stage 1 はタグ依存のテンプレートを持つため、空白の 2 つのすき間を 1 つずつ判定
します。文頭・文末の空白と連続する空白は、こちらでもそれだけで 1 トークンに
なります。

### french_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | フランス語（français） |
| 学習コーパス | UD French-GSD、French-ParisStories、French-Rhapsodie の train（17,125 文に 580 文を足した 13,421 行、空白保持 TSV プロトコル）、文の半分を組版のスタイルで書き換え |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.81%（GSD） |
| タグ付き単語 F1（held-out） | 94.77%（GSD）、94.98%（ParisStories）、94.88%（Rhapsodie） |
| スループット | 未計測 |
| ファイルサイズ | 約 4.8 MB |

特徴量セットとエポック数は、3 つのツリーバンクの dev 分割で選びました
（issue #437）: GSD の dev 分割で、`full` は `balanced` をタグ付き単語 F1 で
1.12 ポイント上回り（標準誤差 0.09）、20 エポックは 10 エポックを 0.06 ポイント
上回りました（標準誤差 0.03）。50 エポックは GSD では互角で、ParisStories では
20 エポックを 0.12 ポイント上回りましたが（標準誤差 0.06）、モデルが 6% 大きく
なります。stage 1 は `TW` を使います。`du`（`de` + `le`）のような縮約形は、
学習コーパスと同じく、最初の語のタグ（`ADP`）を持つ 1 トークンです。同じ特徴量
セットとエポック数で、GSD だけを書かれたとおりに `TW` なしで学習したモデルは、
ParisStories の test 分割で 89.08%、Rhapsodie の test 分割で 92.02% でした。
[フランス語](language-support/french.md#学習済みモデル)を参照してください。

### classical_tibetan_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | 古典チベット語（ཆོས་སྐད།） |
| 学習コーパス | Tibetan in Digital Communication の 4 つのテキスト（32,302 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 3 組のテキストを合わせて 91.67%。組ごとには 97.00%、87.89%、88.89% |
| タグ付き単語 F1（held-out） | 合わせて 87.01%。組ごとには 92.93%、83.05%、83.72% |
| スループット | 未計測 |
| ファイルサイズ | 約 6.7 MB |

特徴量セットとエポック数は、学習から除いたテキストの 3 組で選びました
（issue #416）: 20 エポックの `full` のタグ付き単語 F1 は平均 88.36% で、
`balanced` を 1.43 ポイント、`fast` を 1.63 ポイント上回り、どの組でも最良でした。
コーパスには UPOS タグが付いており、タグのない 294 語にはタグ `X` を付けています。
苦手なのは固有名詞で、`bu_ston` の末尾 5 分の 1 では、ほかの
テキストで学習したモデルが固有名詞とタグ付けできたのは 16% です。
[古典チベット語](language-support/classical-tibetan.md#学習済みモデル)を参照して
ください。

### spanish_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | スペイン語（español） |
| 学習コーパス | UD Spanish-AnCora と Spanish-GSD の train（28,473 文に 140 文を足した 21,592 行、空白保持 TSV プロトコル）、文の半分を組版のスタイルで書き換え |
| エポック数 | 10 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.80%（GSD）、99.93%（AnCora） |
| タグ付き単語 F1（held-out） | 93.23%（GSD）、96.12%（AnCora） |
| スループット | 未計測 |
| ファイルサイズ | 約 6.1 MB |

特徴量セットとエポック数は、2 つのツリーバンクの dev 分割で選びました
（issue #474）: `full` は `balanced` を、タグ付き単語 F1 で AnCora では 1.46 ポイント
（標準誤差 0.08）、GSD では 0.86 ポイント（標準誤差 0.08）上回り、20 エポックと
50 エポックは 10 エポックと互角でした。stage 1 は `TW` を使います。2 つのツリーバンクは
過去分詞と年に違うタグを付けるため、dev 分割では、片方だけで学習したモデルは、もう片方で 2 ポイント
以上低くなります。両方で学習すると、そのツリーバンクだけで学習したモデルに比べて、
AnCora で 0.24 ポイント、GSD で 0.46 ポイント下がります。
[スペイン語](language-support/spanish.md#2-つのツリーバンク)を参照してください。

### portuguese_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ポルトガル語（português） |
| 学習コーパス | `portuguese.model` と同じ 6 つの train（21,070 文に 940 文を足した 17,427 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.80%（Alienista）、99.93%（Porttinari） |
| タグ付き単語 F1（held-out） | 92.49%（Alienista）、94.89%（Porttinari） |
| スループット | 未計測 |
| ファイルサイズ | 約 5.2 MB |

特徴量セットとエポック数は、dev のデータで選びました（issue #465）: `full` は `balanced` を、
タグ付き単語 F1 でツリーバンクごとに 0.6〜1.4 ポイント上回り、20 エポックは 10 エポックを
DANTEStocks で 0.49 ポイント（標準誤差 0.11）上回り、ほかでは互角でした。stage 1 は `TW` を
使います。UD Portuguese-GSD は、`que` のようなよく出る語のタグの付け方がほかの
ツリーバンクと違うため、学習に使っていません。その test 分割でのスコアは 91.69% です。
[ポルトガル語](language-support/portuguese.md#どのツリーバンクを使うか)を参照してください。

### russian_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ロシア語（русский） |
| 学習コーパス | `russian.model` のコーパス（UD Russian-GSD と Russian-Taiga の 122,772 文、124,421 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.47%（GSD）、99.33%（Taiga） |
| タグ付き単語 F1（held-out） | 94.31%（GSD）、94.23%（Taiga） |
| スループット | 未計測 |
| ファイルサイズ | 約 18.6 MB |

同梱モデルで最も大きいモデルです: 学習データの本のために、語彙表が 174,718 語あります。
本を使わずに学習したモデルは 3 分の 1 の大きさで、取り分けた小説でのタグ付き単語 F1 が
2.5 ポイント下がります。特徴量セットとエポック数は、取り分けたデータで選びました
（issue #467）: `full` は `balanced` を GSD で 0.63 ポイント（標準誤差 0.13）上回り、
20 エポックは 10 エポックをソーシャルメディアで 1.14 ポイント（0.40）上回りました。GSD と Taiga は `который` のようなよく出る語のいくつかに違うタグを付けて
いて、モデルはおもに Taiga に従います。
[ロシア語](language-support/russian.md#ツリーバンクの違い)を参照してください。

### german_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ドイツ語（Deutsch） |
| 学習コーパス | `german.model` のコーパス（新聞を除いた UD German-GSD、13,352 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.83%（PUD の Wikipedia）、99.90%（GSD） |
| タグ付き単語 F1（held-out） | 91.27%（PUD の Wikipedia）、93.24%（GSD） |
| スループット | 未計測 |
| ファイルサイズ | 約 4.7 MB |

`im` や `zum` のような縮約は 1 語で、前置詞のタグ `ADP` が付きます。特徴量セットと
エポック数は、取り分けたデータで選びました（issue #439）: `full` は `balanced` を
0.9〜1.8 ポイント上回りました。[ドイツ語](language-support/german.md#品詞推定)を参照してください。

### persian_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | ペルシア語（فارسی） |
| 学習コーパス | `persian.model` のコーパス（UD Persian-PerDT、19,667 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.73% |
| タグ付き単語 F1（held-out） | 94.66% |
| スループット | 未計測 |
| ファイルサイズ | 約 4.5 MB |

stage 1 は、`persian.model` と同じく `TW` と `WD1` を使います。特徴量セットとエポック数は
dev split で選びました（issue #463）: タグ付き単語 F1 で `full` は `balanced` を 1.0 ポイント
（標準誤差 0.10）、20 エポックは 10 エポックを 0.17 ポイント（0.05）上回りました。年のタグは、
ツリーバンクと同じくほとんどが `NOUN` です。
[ペルシア語](language-support/persian.md#品詞推定)を参照してください。

### indonesian_pos.model

| プロパティ | 値 |
|----------|-------|
| 言語 | インドネシア語（Bahasa Indonesia） |
| 学習コーパス | `indonesian.model` のコーパス（UD Indonesian-GSD、Indonesian-CSUI、Indonesian-PUD のニュース、5,290 行、空白保持 TSV プロトコル） |
| エポック数 | 20 |
| stage-2 特徴量セット | `full` |
| 単語 F1（held-out） | 99.58%（PUD の Wikipedia）、99.54%（GSD）、99.37%（CSUI） |
| タグ付き単語 F1（held-out） | 92.50%（PUD の Wikipedia）、92.76%（GSD）、92.60%（CSUI） |
| スループット | 未計測 |
| ファイルサイズ | 約 2.7 MB |

stage 1 は、`indonesian.model` と同じく `TW` と `WD1` を使います。特徴量セットとエポック数は、取り分けた
データで選びました（issue #444）: タグ付き単語 F1 で `full` は `balanced` を 0.4〜1.3 ポイント
上回りました。[インドネシア語](language-support/indonesian.md#品詞推定)を参照してください。

#### 使用方法

```sh
echo "これはテストです。" | litsea segment models/japanese_pos.model
```

出力:

```text
これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT
```

## モデルの選択

- **単語分割**には、テキストの言語のモデル `<language>.model` を使用（[サポート言語](language-support/overview.md#サポート言語)を参照）
- **品詞推定**には `<language>_pos.model` を使用してください
  （アーキテクチャと実測値は
  [二段構成タグ付け](algorithm/two-stage-tagging.md)を参照。英語については
  特に、`english_pos.model` の分割品質に頼る前に上記のプロトコルについての
  注記を必ず読んでください）。
- **ドメイン固有**の用途には、[独自モデルの学習](training-guide/preparing-corpus.md)または既存モデルの[再学習](training-guide/retraining-models.md)を検討

## サンプルデータ

`resources/` ディレクトリには以下も含まれています:

- **bocchan.txt** -- 坊っちゃん（夏目漱石）、約 314 KB。`segment_long_japanese` ベンチマークと差分テストに使用。
- **wagahaiwa_nekodearu.txt** -- 吾輩は猫である（夏目漱石）、約 1.1 MB、青空文庫。
- **mujeong.txt** -- 무정（李光洙、1917）、約 786 KB、ko.wikisource。
- **rulin_waishi.txt** -- 儒林外史（呉敬梓）、約 985 KB、zh.wikisource。
- **pride_and_prejudice.txt** -- Pride and Prejudice（Jane Austen）、約 688 KB、Project Gutenberg eBook #1342（ヘッダー・フッター・挿絵キャプションを除去し、1 行 1 段落に整形）。
- **phraratchaphongsawadan.txt** -- พระราชพงศาวดาร ฉบับพระราชหัตถเลขา（Royal Autograph Chronicle）第 1 部、History Club of Siam（โบราณคดีสโมสร）が 1912 年に刊行した版、約 979 KB、th.wikisource（年代記の本文のみ。編者の脚注・章見出し・ページヘッダーを除去し、1 行 1 段落に整形）。
- **shiji.txt** -- 史記（司馬遷）、約 991 KB、zh.wikisource（維基文庫點校本）。卷002 から卷108 までの 85 巻で、表と書（卷013〜卷030）、注釈を本文に挟む巻と本文を色分けする巻（卷001、卷006、卷038、卷040、卷092）を除外。Kyoto のテキストに句読点がないため句読点を除去し、1 行 1 段落に整形。
- **viet_nam_phong_tuc.txt** -- Việt Nam phong tục（Phan Kế Bính、1915）、約 707 KB、vi.wikisource。序文と 98 篇の記事で、翻刻した版の綴りのまま（多くの複合語の音節は `giáo-dục` のようにハイフンでつながる）。ページ番号、節の区切り、表（詩の韻律の図と語の一覧）を除去し、1 行 1 段落に整形。
- **zukwaa_kingtaam.txt** -- 俗話傾談（邵紀棠、清代）、約 253 KB、zh.wikisource（番邑黃從善堂本）。全 6 巻で、評語の注を除去し、1 行 1 段落に整形。文語寄りの地の文に広東語の会話を含み、古い綴りで書かれている（嘅・咗・喺 は出てこない）ため、速さの計測だけに使う。より大きいパブリックドメインの広東語のテキストは見つからなかった。
- **kotmai_aya.txt** -- ກົດໝາຍອາຍາ（ラオス人民民主共和国の刑法、2005 年 11 月 9 日）、約 251 KB、wikisource.org（版 697222）。見出しのアウトライン用の写しを除去し、1 行 1 段落に整形。母音 am を一貫して U+0ECD U+0EB2 で書き、句の間にスペースがほとんどないため、速さの計測だけに使う。Unicode で書かれたパブリックドメインのラオ語の文学テキストは見つからなかった。
- **madame_bovary.txt** -- Madame Bovary（Gustave Flaubert、1857）、約 713 KB、Project Gutenberg の eBook #14155。小説の最初の文から最後の文までで、部と章の見出しと斜体の印の `_` を除き、1 行 1 段落に整形。アポストロフィを U+2019 で書き、`;` `:` `!` `?` の前にスペースを置かない。
- **jatakanidana.txt** -- 『ジャータカ・ニダーナ』のチベット語訳（D32、デルゲ版カンギュル第 34 巻）、約 659 KB、[Esukhia の derge-kangyur](https://github.com/Esukhia/derge-kangyur) の commit a582cf47。1 行に葉の片面を収め、ページ番号と行番号を除き、版が 2 つの読みを示す箇所では提案された読みを採った。
- **los_pazos_de_ulloa.txt** -- Los pazos de Ulloa（Emilia Pardo Bazán、1886）、約 505 KB、Project Gutenberg の eBook #18005。小説の最初の文から最後の文までで、巻と章の見出しと斜体の印の `_` を除き、転写の `--` をエムダッシュに変え、1 行 1 段落に整形。
- **dom_casmurro.txt** -- Dom Casmurro（Machado de Assis、1899）、約 379 KB、Project Gutenberg の eBook #55752。148 の章で、章の番号と題、`_` と `**` の印を除き、転写の `--` をエムダッシュに変え、1 行 1 段落に整形。当時の綴り（`elle`、`commigo`）のままなので、速さの計測だけに使う。
- **step_istoriya_odnoy_poezdki.txt** -- Степь. История одной поездки（『曠野』、アントン・チェーホフ、1888）、約 321 KB、ru.wikisource（revision 5618373）。全文から章番号と注を除き、1 行 1 段落に整形。現代の正書法で、ダッシュの前はノーブレークスペース。
- **der_prozess.txt** -- Der Prozess（『審判』、フランツ・カフカ、1925）、約 463 KB、Project Gutenberg の eBook #69327。10 の章から見出しと、EU でまだ著作権の残る編者マックス・ブロートのあとがきを除き、1 行 1 段落に整形。当時の綴り（`daß`、`mußte`）のまま。
- **masalek_al_mohsenin.txt** -- مسالک المحسنین（Masālek al-moḥsenin、Abd al-Rahim Talibov、ヒジュラ暦 1323 年 = 1905〜1906 年）、約 552 KB、fa.wikisource。1977 年の版の編者が加えたもの（序文、脚注、角括弧の中の語）と、献辞、見出しを除き、1 行 1 段落に整形。

`wagahaiwa_nekodearu.txt`／`mujeong.txt`／`rulin_waishi.txt`／
`pride_and_prejudice.txt`／`phraratchaphongsawadan.txt`／`shiji.txt`／
`viet_nam_phong_tuc.txt`／`zukwaa_kingtaam.txt`／`kotmai_aya.txt`／`madame_bovary.txt`／`jatakanidana.txt`／`los_pazos_de_ulloa.txt`／`dom_casmurro.txt`／`step_istoriya_odnoy_poezdki.txt`／`der_prozess.txt`／`masalek_al_mohsenin.txt` の 16 個は
`external_corpus` ベンチマークグループが使用します（[ベンチマーク](advanced/benchmarking.md)を参照）。外部の
[tokenizer-speed-bench](https://github.com/mosuka/tokenizer-speed-bench)
はこのうち最初の 4 ファイルをこのリポジトリから取得するため、コーパスはバイト同一です。
外部ハーネスにほかの言語のコーパスはありません。
いずれもパブリックドメインです（タイ語のテキストの元になったスキャンは、
Wikimedia Commons でタイにおけるパブリックドメインと表示されており、1912 年に
刊行されたものです。
zh.wikisource の史記の作品ページには `{{PD-old}}` が、vi.wikisource の
Việt Nam phong tục の作品ページには `{{PD-old-80}}` が付いています。Phan Kế
Bính は 1921 年に没しています。zh.wikisource の俗話傾談の作品ページには、清代の
作品であることを示す `{{清朝作品}}` が付いています。ラオ語の刑法のページには
ライセンスのテンプレートが付いていませんが、Wikimedia Commons のラオスの著作権の
規則は、立法の性質を持つ公式のテキストを、知的財産に関する 2023 年の法律
第 50/NA 号が保護しない著作物に挙げています。derge-kangyur の README は、その
テキストをパブリックドメインとしています。fa.wikisource の Masālek al-moḥsenin の
作品ページは、この本をヒジュラ暦 1323 年（1905〜1906 年）のものとし、イランでの
パブリックドメインを示す `{{مالکیت عمومی در ایران}}` が付いています。Talibov は
1911 年に没しています）。
