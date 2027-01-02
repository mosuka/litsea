# 二段構成タグ付け

品詞モデルは**二段構成（two-stage）**で判定します（issue #147）。はじめに語の始まりを
決め、次にそれぞれの語のタグを決めます。`litsea train --pos` で作り、
[`segment_with_pos()`](../litsea/segmenter.md#segment_with_pos) が使います。

## 仕組み

二段構成タグ付けは、文字レベルで POS クラスを採点することは一切ありません:

1. **stage 1** は二値の境界分類器で分割します -- 分割モデルと同じく、特徴量ごとに
   重みを 1 つ持つだけなので、同じ速度で動きます。
2. **stage 2** は stage 1 が確定した**単語ごとに**、学習コーパスから構築した
   候補タグ語彙表と単語単位の分類器でタグ付けします
   （[モデルファイル](../advanced/model-file-format.md#形式の仕様)の `[lexicon]` と `[tagger]` の節）:
   - 学習時に観測されたタグが 1 個しかない、あるいは最頻タグが学習時の
     出現の `dominance` 割合以上を占める表層は、**分類器を一切呼ばずに**
     タグ付けされます。
   - 曖昧な既知表層は、観測された候補タグのみ（マスク付き argmax）に
     絞って採点されます（最大 17 個ある stage 2 の UPOS クラスの全部ではありません）。
   - 未知の表層は全クラス argmax にフォールバックします。

空白だけの語は、語彙表も引きません。どのモデルでも、どの空白文字でも `X` です
（issue #597）。

ユーザー辞書を設定すると（[予測パイプライン](prediction-pipeline.md#ユーザー辞書)を参照）、
登録語は stage 1 の境界も制約します。また、表層がタグ付きの辞書語と一致する
単語（issue #264 と #276）には、語彙表と分類器、空白の `X` より優先して登録された
タグが付きます。ほかの単語のタグは変わりません。

単語は平均して 1 文字より多くの文字を含み、大半の単語は曖昧でないか
分類器そのものをスキップするため、stage 2 の総コストは文字単位の多クラス
採点のごく一部で済みます。これが POS パスを通常の分割とほぼ同じ速さにして
いる理由です: 歴史的な joint アーキテクチャ（二段構成への一本化に伴い削除）
は各文字位置ごとに 18 個の `B-<UPOS>` / `O` ラベル全てを採点しており、同じコーパスで
1.8〜2.8 倍遅く動作していました。

## 方法論についての注記: 十分な学習エポック数を使う

二段構成の展開時に行ったエポックスイープ（10〜150 エポック）により、
モデル品質は旧来のモデルが学習されていた 10 エポック慣習を大きく超えて
向上し続け、UD GSD 学習セットでは 50 エポック前後でプラトーに達することが
分かりました。特に stage 1 の境界のみの特徴量は、よりリッチな文字ごとの
特徴量セットに比べて、同じコーパスで収束するのにより多くのエポックを
必要とします。**同梱の二段構成モデルは 50 エポックを使用しています**。
ただし `korean_pos.model` は例外で、空白保持コーパス（issue #198）の
dev split でのスイープにより 20 エポックを選んでいます
（[事前学習済みモデル](../pre-trained-models.md#korean_posmodel)を参照）。
再学習の際、一発の低エポック実行ではこのアーキテクチャの到達可能な品質を
過小評価することになります。

## 実測の品質とスループット

held-out の数値は UD GSD/GSDSimp/EWT/TUD/Kyoto/VTB/HK test split と HVULao_NLP の test split に対する `litsea evaluate`
（[事前学習済みモデル](../pre-trained-models.md)を参照）です。スループットは
本プロジェクトの開発機（AMD Ryzen AI Max+ 395、1 コアに固定。issue #318 で
測り直し、中国語は issue #331 で、日本語・英語・タイ語は issue #336 で測り直し）での `cargo bench -- external_corpus` で、
専用のアイドルハードウェアではありません。issue #501 で韓国語・英語・ベトナム語・
フランス語・スペイン語のモデルを学習し直したときは測り直していません。ベンチマークの
コーパスに対する `litsea segment` の命令数の変化は最大で 0.6% でした。実行間の振れ幅は無視できない
大きさです -- 方法論とその限界については
[ベンチマーク](../advanced/benchmarking.md)を参照してください。

| 言語 | Word F1 | Tagged F1 | スループット |
|----------|---------|-----------|------------|
| 日本語 | 97.19% | 93.16% | 8.44M chars/s‡ |
| 中国語（GSD / GSDSimp） | 90.97% / 90.95% | 82.29% / 82.18% | 8.72M chars/s\* |
| 韓国語 | 99.89% | 94.07% | 11.27M chars/s |
| 英語 | 98.58% | 90.78% | 13.89M chars/s‡ |
| タイ語 | 89.12% | 78.06% | 12.12M chars/s§ |
| 古典中国語¶ | 98.03% | 87.72% | 未計測 |
| ベトナム語† | 91.01% | 80.33% | 未計測 |
| 広東語‖ | 86.82% | 74.37% | 未計測 |
| ラオ語†† | 85.99% | 78.36% | 未計測 |
| フランス語‡‡ | 99.78% | 94.85% | 未計測 |
| 古典チベット語§§ | 91.69% | 87.00% | 未計測 |
| スペイン語¶¶（GSD / AnCora） | 99.80% / 99.94% | 93.29% / 96.17% | 未計測 |
| ポルトガル語‖‖（Alienista / Porttinari） | 99.80% / 99.93% | 92.46% / 94.92% | 未計測 |
| ロシア語†††（GSD / Taiga） | 99.40% / 99.36% | 94.26% / 94.25% | 未計測 |
| ドイツ語‡‡‡（PUD の Wikipedia / GSD） | 99.84% / 99.88% | 91.16% / 93.25% | 未計測 |
| ペルシア語§§§ | 99.73% | 94.66% | 未計測 |
| インドネシア語¶¶¶（PUD の Wikipedia / GSD / CSUI） | 99.60% / 99.58% / 99.34% | 92.47% / 92.86% / 92.59% | 未計測 |
| ヘブライ語‖‖‖（IAHLTwiki / IAHLTknesset） | 96.56% / 96.98% | 89.74% / 91.44% | 未計測 |
| トルコ語††††（PUD の Wikipedia / BOUN） | 99.57% / 99.33% | 83.88% / 90.26% | 未計測 |
| ルーマニア語‡‡‡‡（RRT / SiMoNERo） | 99.71% / 99.90% | 94.30% / 95.69% | 未計測 |
| オランダ語§§§§（LassySmall / Alpino） | 99.93% / 99.96% | 94.05% / 93.22% | 未計測 |
| チェコ語¶¶¶¶（PUD の Wikipedia / CAC） | 99.83% / 100.00% | 95.11% / 97.14% | 未計測 |
| イタリア語‖‖‖‖（PUD の Wikipedia / ParlaMint / MarkIT / TWITTIRO） | 99.84% / 99.95% / 99.92% / 99.44% | 90.77% / 93.96% / 92.19% / 89.17% | 未計測 |
| ヒンディー語†††††（PUD の Wikipedia） | 100.00% | 93.42% | 未計測 |
| アラビア語‡‡‡‡‡（PUD の Wikipedia） | 99.45% | 93.09% | 未計測 |
| アフリカーンス語‡‡‡‡‡‡（AfriBooms） | 99.94% | 96.46% | 未計測 |
| マラーティー語‡‡‡‡‡‡‡（UFAL） | 100.00% | 87.77% | 未計測 |
| ポーランド語§§§§§（PUD の Wikipedia / NKJP1M-SGJP） | 99.86% / 99.90% | 95.81% / 96.73% | 未計測 |

\* issue #331 で、1 分間の load average が 2.8〜6.6 のときに、以前の
`chinese_pos.model`（UD Chinese-GSD だけで学習）と交互に測った値です。以前のモデルは
同じ実行で 8.99M chars/s でした（issue #318 では 9.94M）。学習し直したモデルの
スループットは、以前のモデルの約 0.97 倍です。

‡ issue #336 で、1 分間の load average が 4.8〜7.5 のときに、`TW` 文字
trigram なしで学習したモデルと bench ごとに交互に流して測った値で、それぞれ
4 回の実行の中央値です。同じ実行で、`TW` なしのモデルは 9.84M（日本語）、
16.07M（英語）、12.29M（タイ語）chars/s で、学習し直したモデルのスループットは
その 0.86 倍、0.86 倍、1.01 倍でした。1 組の実行ごとの比は 0.59〜1.32 倍と
幅があるので、比はおおよその値として読んでください。issue #318 のときより
開発機の負荷が高かったため、これらの行をほかの行と比べるときは注意して
ください。タイ語の行は issue #343 で測り直しました（§）。

§ issue #343 で、1 分間の load average が 1.9〜3.2 のときに、`QW` 文字
4-gram なしで学習したモデルと bench ごとに交互に流して測った値で、それぞれ
4 回の実行の中央値です。同じ実行で、`QW` なしのモデルは 13.46M chars/s で、
学習し直したモデルのスループットはその 0.90 倍でした。1 組の実行ごとの比は
0.81〜0.93 倍でした。

¶ UD Classical_Chinese-Kyoto の test split で文ごとに測った値です。この
test split は train split と作品を共有しています。学習から除いた作品では、
平均で Word F1 95.10%、Tagged F1 80.71% です
（[古典中国語](../language-support/classical-chinese.md#設定の選び方)を参照）。
スループットは計測していません: issue #334 の間は開発機の負荷が高く
（1 分間の load average が 25〜33）、同じ実行で `chinese-two-stage` は
2.84M chars/s と、上の値の 3 分の 1 でした。代わりにユーザー空間の命令数で
数えると（`perf stat -e instructions:u`、Kyoto の dev の段落 333,200 文字に
対する `litsea segment`）、このモデルはテキストのタグ付けに 584.0M 命令、
読み込みに 814.0M 命令を要し、同じテキストで `chinese_pos.model` は 525.8M と
1,679.7M でした。

† UD Vietnamese-VTB の train split と dev split で学習したため、held-out の
データは test split だけです
（[ベトナム語](../language-support/vietnamese.md#train-と-dev-での学習)を参照）。
スループットは `cargo bench` で計測していません: issue #333 の間は開発機が
ほかの作業を流していました（1 分間の load average が 5〜9）。代わりにユーザー
空間の命令数で数えると（`perf stat -e instructions:u`、`viet_nam_phong_tuc.txt`
の 528,883 文字に対する `litsea segment`）、このモデルはテキストの
タグ付けに 801.4M 命令、読み込みに 296.8M 命令を要し、同じテキストで
`english_pos.model` は 746.2M と 424.9M でした。

‖ UD Cantonese-HK には test split しかありません。この値は、4 つの文書のうち
3 つを 1 つずつ学習から除き、同梱のモデルと同じ方法で学習したモデルで測って
合わせたものです。どの選択にも使わなかった 4 つ目の文書では、Word F1 が
84.55%、Tagged F1 が 73.38% です
（[広東語](../language-support/cantonese.md#設定の選び方)を参照）。
スループットは issue #382 では `cargo bench` で計測していません。代わりに
ユーザー空間の命令数で数えると（`perf stat -e instructions:u`、
`zukwaa_kingtaam.txt` の 84,682 文字に対する `litsea segment`、3 回の
中央値）、このモデルはテキストのタグ付けに 171.1M 命令、読み込みに 1,925.3M
命令を要し、同じテキストで `chinese_pos.model` は 130.3M と 1,680.0M でした。

†† HVULao_NLP の test split のうち、データセットがタグを付けている 980 文での
値で、28 個のタグを UPOS に対応付けています
（[ラオ語](../language-support/lao.md#品詞タグ)を参照）。スループットは
issue #388 では `cargo bench` で計測していません。代わりにユーザー空間の
命令数で数えると（`perf stat -e instructions:u`、`kotmai_aya.txt` の
85,103 文字に対する `litsea segment`、3 回の中央値）、このモデルは
テキストのタグ付けに 110.8M 命令、読み込みに 891.6M 命令を要し、同じテキストで
`thai_pos.model` は 139.7M と 640.5M でした。

‡‡ UD French-GSD の test split での値です（ParisStories と Rhapsodie の
test split は[フランス語](../language-support/french.md#学習済みモデル)を参照）。

§§ 3 組のテキストそれぞれの末尾 5 分の 1 のページを合わせた値です。各組は、同梱の
モデルと同じ方法でほかの組から学習したモデルで採点しています
（[古典チベット語](../language-support/classical-tibetan.md#学習済みモデル)を参照）。
スループットは issue #416 では `cargo bench` で計測していません。代わりにユーザー
空間の命令数で数えると（`perf stat -e instructions:u`、`jatakanidana.txt` の
222,234 文字に対する `litsea segment`、3 回の中央値）、このモデルはテキストの
タグ付けに 458.5M 命令、読み込みに 800.0M 命令を要しました。

¶¶ UD Spanish-GSD と Spanish-AnCora の test split での値です（モデルの学習に使って
いないツリーバンクは[スペイン語](../language-support/spanish.md#学習済みモデル)を
参照）。スループットは issue #474 では `cargo bench` で計測していません。代わりに
ユーザー空間の命令数で数えると（`perf stat -e instructions:u`、
`los_pazos_de_ulloa.txt` の 488,918 文字に対する `litsea segment`、3 回の
最小値）、このモデルはテキストのタグ付けに 503.6M 命令、読み込みに 780.5M 命令を
要しました。

‖‖ UD Portuguese-Alienista と -Porttinari の test split での値です（ほかの
ツリーバンクは[ポルトガル語](../language-support/portuguese.md#学習済みモデル)を
参照）。スループットは issue #465 では `cargo bench` で計測していません。代わりに
ユーザー空間の命令数で数えると（`perf stat -e instructions:u`、
`dom_casmurro.txt` の 367,535 文字に対する `litsea segment`、3 回の
最小値）、このモデルはテキストのタグ付けに 420.1M 命令、読み込みに 664.5M 命令を
要しました。

††† UD Russian-GSD と -Taiga の test split での値です（Taiga のテキストの種類ごとの値と、
モデルの学習に使っていないツリーバンクは
[ロシア語](../language-support/russian.md#学習済みモデル)を参照）。スループットは
issue #467 では `cargo bench` で計測していません。代わりにユーザー空間の命令数で
数えると（`perf stat -e instructions:u`、`step_istoriya_odnoy_poezdki.txt` の 176,441 文字に
対する `litsea segment`、3 回の最小値）、このモデルはテキストのタグ付けに 187.5M 命令、
読み込みに 1,446.1M 命令を要しました。同梱モデルで最も大きく、同じ計測で
`cantonese_pos.model` の読み込みは 960.1M 命令でした。

‡‡‡ UD German-PUD の Wikipedia の文と、テキストを直して組版のスタイルにした UD
German-GSD の test split での値です
（[ドイツ語](../language-support/german.md#学習済みモデル)を参照）。スループットは
issue #439 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`der_prozess.txt`（448,576 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 443.8M 命令、読み込みに 389.2M 命令を要しました。

§§§ UD Persian-PerDT の test split での値です
（[ペルシア語](../language-support/persian.md#学習済みモデル)を参照）。スループットは
issue #463 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`masalek_al_mohsenin.txt`（306,719 文字）に対する命令数を数えると、このモデルは
テキストのタグ付けに 507.3M 命令、読み込みに 330.3M 命令を要しました。

¶¶¶ UD Indonesian-PUD の Wikipedia の文と、テキストを直した UD Indonesian-GSD の test split、
UD Indonesian-CSUI の test split での値です
（[インドネシア語](../language-support/indonesian.md#学習済みモデル)を参照）。スループットは
issue #444 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`azab_dan_sengsara.txt`（280,747 文字）に対する命令数を数えると、このモデルは
テキストのタグ付けに 304.8M 命令、読み込みに 207.7M 命令を要しました。

‖‖‖ UD Hebrew-IAHLTwiki と Hebrew-IAHLTknesset の test split での値です
（[ヘブライ語](../language-support/hebrew.md#学習済みモデル)を参照）。スループットは
issue #442 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`tel_aviv.txt`（330,336 文字）に対する命令数を数えると、このモデルは
テキストのタグ付けに 558.8M 命令、読み込みに 426.7M 命令を要しました。

†††† UD Turkish-PUD の Wikipedia の文と、UD Turkish-BOUN の test split での値で、どちらも
切り方を揃えてあります（[トルコ語](../language-support/turkish.md#学習済みモデル)を参照）。
スループットは issue #476 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`kutuk.txt`（543,525 文字）に対する命令数を数えると、このモデルはテキストのタグ付けに
729.0M 命令、読み込みに 435.2M 命令を要しました。

‡‡‡‡ UD Romanian-RRT と Romanian-SiMoNERo の test split での値で、どちらも切り方を揃えて
あります（[ルーマニア語](../language-support/romanian.md#学習済みモデル)を参照）。
スループットは issue #466 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`moara_cu_noroc.txt`（206,228 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 218.1M 命令、読み込みに 429.0M 命令を要しました。

§§§§ UD Dutch-LassySmall（Wikipedia）と Dutch-Alpino（新聞と報告書）の test split での値です
（[オランダ語](../language-support/dutch.md#学習済みモデル)を参照）。
スループットは issue #432 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`een_nagelaten_bekentenis.txt`（432,960 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 454.9M 命令、読み込みに 384.5M 命令を要しました。

¶¶¶¶ UD Czech-PUD のうち Wikipedia の 500 文と、UD Czech-CAC の test split のうち数のそろっている文での
値です（[チェコ語](../language-support/czech.md#学習済みモデル)を参照）。
スループットは issue #430 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`tovarna_na_absolutno.txt`（220,195 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 206.4M 命令、読み込みに 797.6M 命令を要しました。

‖‖‖‖ UD Italian-PUD のうち Wikipedia の 500 文と、UD Italian-ParlaMint（議会の発言）、-MarkIT（学生の作文）、
-TWITTIRO（ツイート）の test split での値です（[イタリア語](../language-support/italian.md#学習済みモデル)を参照）。
スループットは issue #446 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`le_avventure_di_pinocchio.txt`（233,046 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 268.9M 命令、読み込みに 172.7M 命令を要しました。

††††† UD Hindi-PUD のうち Wikipedia の 500 文での値です（[ヒンディー語](../language-support/hindi.md#学習済みモデル)を参照）。
スループットは issue #539 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`chandrakanta_santati.txt`（128,211 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 189.5M 命令、読み込みに 398.3M 命令を要しました。

‡‡‡‡‡ UD Arabic-PUD のうち Wikipedia の 500 文での値です（[アラビア語](../language-support/arabic.md#学習済みモデル)を参照）。
スループットは issue #540 では `cargo bench` で計測していません。ロシア語と同じ方法で、
`al_ajniha_al_mutakassira.txt`（91,747 文字）に対する命令数を数えると、このモデルはテキストの
タグ付けに 146.9M 命令、読み込みに 703.0M 命令を要しました。

‡‡‡‡‡‡ UD Afrikaans-AfriBooms の test split（政府の文書）での値です（[アフリカーンス語](../language-support/afrikaans.md#学習済みモデル)を参照）。
スループットは issue #422 では `cargo bench` で計測していません。ロシア語と同じ方法で、`kampstories.txt`（45,701 文字）に
対する命令数を数えると、このモデルはテキストのタグ付けに 54.7M 命令、読み込みに 378.2M 命令を要しました。

‡‡‡‡‡‡‡ UD Marathi-UFAL の test split（47 文）での値です（[マラーティー語](../language-support/marathi.md#学習済みモデル)を参照）。
スループットは issue #455 では `cargo bench` で計測していません。ロシア語と同じ方法で、`sphut_goshti.txt`（219,192 文字）に
対する命令数を数えると、このモデルはテキストのタグ付けに 228.3M 命令、読み込みに 898.7M 命令を要しました。

§§§§§ UD Polish-PUD の Wikipedia の 500 文と、NKJP1M-SGJP の学習から除いた 194 テキストでの値です
（[ポーランド語](../language-support/polish.md#学習済みモデル)を参照）。スループットは issue #464 では `cargo bench` で計測していません。
ロシア語と同じ方法で、`nad_niemnem.txt`（312,945 文字）に対する命令数を数えると、このモデルはテキストのタグ付けに
318.6M 命令、読み込みに 1,522M 命令を要しました。

留意すべき 2 つの観察:

- **候補タグ制限は実在する品質レバーです。** 既知単語の候補を実際に
  観測されたものに制限することで、分類器がありえないタグを選ぶ機会の
  大半が排除され、単語あたりの特徴量セットが小さいことによる不利を
  補います。
- **スループットは語彙表のカバレッジによって変わります。** 韓国語は
  held-out の未知語率が高いため、安価な dominance スキップや
  候補マスクの経路ではなく、stage 2 の全クラスフォールバックを払う
  単語の割合が大きくなります。英語は issue #198 以降その対極にあります:
  トークンの約 43% が空白であり、そのすべてが分類器を完全にスキップします。

### ここで最も効くのはコーパスのプロトコル（issue #198）

stage 1 の分類器は、学習に使ったテキスト以上に良くはなりません。
issue #198 までは、二段構成の学習は空白区切りの `word/POS`
コーパスを読み込み、各文を単語表層の**区切りなしの連結**として
復元していました -- 実際の文章に空白がない日本語・中国語では正しい
処理ですが、韓国語・英語では入力が持つ最も強い境界シグナルを
捨ててしまっていました。

代わりに空白保持コーパス（issue #198）で学習することで、
両言語とも専用の分割モデルと同水準に到達しました:

| 言語 | Word F1（変更前） | Word F1（変更後） | Tagged F1（変更前） | Tagged F1（変更後） |
|------|------------------|------------------|--------------------|--------------------|
| 韓国語 | 94.01% | **99.88%** | 83.20% | **93.95%** |
| 英語 | 77.55% | **98.30%** | 69.89% | **90.55%** |

（「変更前」の列は issue #196 の実運用/スペース付きの測定値であり、
空白非保持プロトコルの数値ではありません。したがってユーザーが実際に
得ていたものどうしの公平な比較になっています。）韓国語は当時の
`korean.model`（99.91%）との差が 0.03 ポイントでした。英語は当時の
`english.model`（98.31%）との差が 0.01 ポイントでした。両方を `TW` 文字
trigram で学習し直してからは（issue #336）、どちらも 98.59%
で同じでした。学習用の文の一部を 1 行につないだ今のモデルは（issue #501）、韓国語が
99.89% と 99.91%、英語が 98.58% と 98.52% です。

空白非保持コーパスは**2 つ**の異なる学習と推論のミスマッチを
引き起こしていましたが、どちらも解消されました:

1. **stage 1** は、これらの言語でほとんどの語境界を示す空白文字を
   一度も見ていませんでした。
2. **stage 2** も、より分かりにくい形で影響を受けていました: その文脈
   特徴量（`L1`〜`L3` / `R1`〜`R3` と `cl1`〜`cl3` / `cr1`〜`cr3`）は
   周囲の文字を参照しますが、推論時に単語の隣は通常空白であるのに対し、
   空白非保持の学習では次の単語の文字になっていました。空白はトークンの
   約 43% を占めるため、事実上すべての単語が影響を受けていました。

空白トークンには stage 2 の学習行を与えていません（退化した `X` クラス
1 個だけで学習行の約 43% を占めてしまうため）。stage 2 は、語彙表も分類器も
使わずに、空白トークンへ `X` を付けます（issue #597）。それまでは、学習データの
空白に与えられる語彙表エントリでタグが決まり、学習データに無い空白は未知語として
推測していました。`東京　大阪` の全角の空白は日本語で `PUNCT`、`見　公。` の全角の
空白は古典中国語で `PROPN` でした。エントリは今も語彙表にありますが、結果には
影響しません。

日本語や中国語のように空白を使わずに書く言語は、この一連の変更の影響を受けませんでした。
空白区切りコーパスが、実際の入力とほぼ一致していたためです。日本語と古典中国語は、
issue #591 から、中国語と広東語は issue #594 から、空白保持コーパスを使っています。ラテン文字の
語の間に少しある空白を残すためです（[日本語](../language-support/japanese.md#学習コーパス)と
[中国語](../language-support/chinese.md#学習コーパス)を参照）。
後から追加したタイ語（issue #332）は、ほとんどの語の間に空白を入れずに
書きますが、句と句の間には空白があり、最初から空白保持コーパスで学習して
います: UD Thai-TUD の dev split では、空白区切りコーパスで学習した分割
モデルは、実際の空白付きテキストで Word F1 が 6.5 ポイント低くなりました
（[タイ語](../language-support/thai.md#空白保持学習space-preserving-training)を参照）。
ベトナム語（issue #333）は音節の間に空白を入れ、語が空白を含むこともある
（`sinh viên`）ため、語を切らずに保てるのは空白保持コーパスだけです。
ベトナム語の 2 つのモデルはどちらもこのコーパスで学習しています。
`vietnamese_pos.model` の stage 1 はタグ依存のテンプレートを持つため、空白の
前後の 2 つのすき間を 1 つずつ判定し、`vietnamese.model` は 2 つをまとめて
判定します。文の端にある空白と連続する空白は、どちらのモデルでもそれだけで
1 つのトークンになります
（[ベトナム語](../language-support/vietnamese.md#空白を-1-回で判定する)を参照）。
ラオ語（issue #388）はタイ語と同じように書き、2 つのモデルはどちらも空白保持
コーパスで学習しています: HVULao_NLP の dev split では、空白区切りコーパスで
学習した分割モデルは Word F1 が 4.01 ポイント低くなりました（標準誤差 0.25）。
ベトナム語と同じく、`lao.model` は空白の前後の 2 つのすき間をまとめて判定し、
`lao_pos.model` の stage 1 は 1 つずつ判定します
（[ラオ語](../language-support/lao.md#特徴量テンプレート)を参照）。
フランス語（issue #437）は英語と同じく語の間に空白を入れて書き、2 つの
モデルはどちらも同じく空白保持コーパスで学習しています
（[フランス語](../language-support/french.md)を参照）。スペイン語（issue #474）、
ポルトガル語（issue #465）、ロシア語（issue #467）、ドイツ語（issue #439）、
ペルシア語（issue #463）、インドネシア語（issue #444）、ヘブライ語（issue #442）、
トルコ語（issue #476）、ルーマニア語（issue #466）、オランダ語（issue #432）、
チェコ語（issue #430）、イタリア語（issue #446）、ヒンディー語（issue #539）、アラビア語（issue #540）、
アフリカーンス語（issue #422）、マラーティー語（issue #455）、ポーランド語（issue #464）のモデルも同じです
（[スペイン語](../language-support/spanish.md)、
[ポルトガル語](../language-support/portuguese.md)、
[ロシア語](../language-support/russian.md)、
[ドイツ語](../language-support/german.md)、
[ペルシア語](../language-support/persian.md)、
[インドネシア語](../language-support/indonesian.md)、
[ヘブライ語](../language-support/hebrew.md)、
[トルコ語](../language-support/turkish.md)、
[ルーマニア語](../language-support/romanian.md)、
[オランダ語](../language-support/dutch.md)、
[チェコ語](../language-support/czech.md)、
[イタリア語](../language-support/italian.md)、
[ヒンディー語](../language-support/hindi.md)、
[アラビア語](../language-support/arabic.md)、
[アフリカーンス語](../language-support/afrikaans.md)、[マラーティー語](../language-support/marathi.md)、
[ポーランド語](../language-support/polish.md)を参照）。
古典チベット語（issue #416）は、ほとんどの句の後に空白があり、2 つのモデルは
どちらもやはり空白保持コーパスで学習しています
（[古典チベット語](../language-support/classical-tibetan.md#学習コーパス)を参照）。

## stage-2 特徴量セットの選び方

stage 2 の単語単位タガーは 3 種類の特徴量セット（`litsea train
--pos` の `--stage2-features`。[モデルの学習](../training-guide/training-models.md#単語分割と品詞推定)を参照）で
学習でき、タグ付け品質とスループットをトレードオフできます。分割品質は
影響を受けません -- 分割は stage 1 だけで決まります。以下の中国語の列は
`chinese_pos.model` と同じ 50 エポックでの値です。各列の出どころは
表の下の注記を参照してください。

| 特徴量セット | 中国語 Tagged F1（GSD / GSDSimp） | 韓国語 Tagged F1 | 英語 Tagged F1 | タイ語 Tagged F1 |
|-------------|-----|-----|-----|-----|
| `fast`（既定） | 80.31% / 80.35% | 90.62% | 88.68% | 70.76% |
| `balanced` | 81.51% / 81.42% | 92.95% | 88.66% | 70.79% |
| `full` | **82.06% / 81.96%** | **93.33%** | **90.43%** | **71.82%** |

（韓国語と英語は issue #198 に伴って空白保持コーパスで再スイープしており、
この 2 列はそのスイープの dev split の数値です。その結果、韓国語の勝者は `balanced` から `full` に変わり、
同じ再スイープで `korean_pos.model` のエポック数は 20 になりました。
`english_pos.model` は 50 のままです。中国語の列は、両方で学習したモデルを
UD Chinese-GSD と Chinese-GSDSimp の dev split で測った数値です。issue #331 から
`chinese_pos.model` もこの 2 つで学習しています。タイ語の列は、
`thai_pos.model` のエポック数である 20 エポックでの UD Thai-TUD の dev split
の数値です（issue #332）。どの列も `TW` 文字 trigram の導入前に測ったもの
です。issue #336 では、日本語・英語・タイ語のモデルを stage 1 に `TW` を
加えて、issue #343 ではタイ語のモデルをさらに `QW` 文字 4-gram を加えて
学習し直しましたが、各モデルの特徴量セットとエポック数はスイープし直さずに
そのまま使っています。）

日本語では `fast` だけで held-out の Tagged F1 92.95% に到達したため
（stage 1 に `TW` が加わってからは 93.20%、issue #336）、同梱の
`japanese_pos.model` はこれを使用しています。
中国語では `balanced` が、`fast` に対する `full` の伸びの大半（GSD で
81.51% vs 82.06%、GSDSimp で 81.42% vs 81.96%）を、`full` の約 2 倍の
スループット（1 コアに固定した `litsea segment`、issue #331）で得られるため、`chinese_pos.model` は
`full` ではなく `balanced` を使用しています。空白保持コーパスでの
韓国語・英語では `full` が明確な勝者であるため（韓国語は 93.33% vs
`balanced` の 92.95%、英語は 90.43% vs 他の 2 つの約 88.7%）、
`korean_pos.model` と `english_pos.model` はどちらも `full` を
使用しています。タイ語では `full` が `fast` と `balanced` を約 1 ポイント
上回り（dev split の標準誤差の約 2 倍）、スループットは `balanced` の
0.72 倍です（1 コアに固定した `litsea segment`、30 エポックのモデルで
13.3M 対 18.4M chars/s）。そのため `thai_pos.model` も `full` を使用して
います。古典中国語（issue #334）では、dev split ではなく学習から除いた作品で
特徴量セットを比べました: 7 エポックの `balanced` が Tagged F1 80.71%、
7 エポックの `fast` が 80.63%（1 標準誤差を超えて下）、5 エポックの `full` が
80.67%（1 標準誤差以内ですが、モデルは 5.8 MB に対して 19.1 MB）でした。
そのため `classical_chinese_pos.model` は `balanced` を使用しています。
ベトナム語（issue #333）では、70 エポックの `full` が dev の Tagged F1 で最良
（73.93%）で、50 エポックでは `full` が `fast` と `balanced` を約 0.3 ポイント
（標準誤差の約 2 倍）上回ったため、`vietnamese_pos.model` は `full` を使用して
います。広東語（issue #382）では、UD Cantonese-HK の文書を学習から除いて比べました:
70 エポックで `full` は `balanced` と `fast` を Tagged F1 で 1.7〜1.8 ポイント
上回ったため、`cantonese_pos.model` は `full` を 100 エポック（70 エポックより
0.21 ポイント上）で使用しています。
ラオ語（issue #388）では、50 エポックの `balanced` が dev の Tagged F1 で最良
（78.42%）で、50 エポックの `fast`（標準誤差 0.05）と `full`（標準誤差 0.11）を
0.12 ポイント上回ったため、`lao_pos.model` は `balanced` を使用しています。
フランス語（issue #437）では、`french_pos.model` は `full` を 20 エポックで
使用しています（[フランス語](../language-support/french.md#設定の選び方)を参照）。
古典チベット語（issue #416）では、学習から除いたテキストの 3 組の平均で、20 エポックの
`full` の Tagged F1 が最良（88.36%）で、同じエポック数の `balanced` を 1.4 ポイント、
`fast` を 1.6 ポイント上回ったため、`classical_tibetan_pos.model` は `full` を使用して
います。
スペイン語（issue #474）では、dev の Tagged F1 で `full` が `balanced` を、
UD Spanish-AnCora で 1.46 ポイント、Spanish-GSD で 0.86 ポイント上回ったため
（標準誤差はどちらも 0.08）、`spanish_pos.model` は `full` を 10 エポックで使用して
います。
ポルトガル語（issue #465）では、dev の Tagged F1 で `full` が `balanced` を、
ツリーバンクごとに 0.6〜1.4 ポイント上回ったため、`portuguese_pos.model` は `full` を
20 エポックで使用しています。
ロシア語（issue #467）では、学習から取り分けた Wikipedia、小説、レビュー、質問、
ソーシャルメディアの Tagged F1 で `full` が `balanced` を 0.4〜0.9 ポイント上回ったため、
`russian_pos.model` は `full` を 20 エポックで使用しています。
ドイツ語（issue #439）では、学習から取り分けたレビュー、新聞、Web の文章の Tagged F1 で
`full` が `balanced` を 0.9〜1.8 ポイント上回ったため、`german_pos.model` は `full` を
20 エポックで使用しています。
ペルシア語（issue #463）では、dev の Tagged F1 で `full` が `balanced` を 1.0 ポイント
（標準誤差 0.10）上回ったため、`persian_pos.model` は `full` を 20 エポックで使用して
います。
インドネシア語（issue #444）では、3 つのツリーバンクから取り分けた文の Tagged F1 で `full` が
`balanced` を 0.4〜1.3 ポイント上回ったため、`indonesian_pos.model` は `full` を 20 エポックで
使用しています。
ヘブライ語（issue #442）では、dev の Tagged F1 で `full` が `balanced` を UD Hebrew-IAHLTwiki で
0.36 ポイント（標準誤差 0.14）上回り、Hebrew-IAHLTknesset では同じ程度だったため、
`hebrew_pos.model` は `full` を 40 エポックで使用しています。
トルコ語（issue #476）では、UD Turkish-BOUN の dev の Tagged F1 で `full` が `balanced` を
0.74 ポイント（標準誤差 0.17）上回ったため、`turkish_pos.model` は `full` を 10 エポックで
使用しています。
ルーマニア語（issue #466）では、UD Romanian-RRT の dev の Tagged F1 で `full` が `balanced` を
1.72〜1.84 ポイント（標準誤差 0.14）上回ったため、`romanian_pos.model` は `full` を 10 エポックで
使用しています。
オランダ語（issue #432）では、UD Dutch-LassySmall の dev の Tagged F1 で `full` が `balanced` を
0.76〜0.80 ポイント（標準誤差 0.10）上回ったため、`dutch_pos.model` は `full` を 10 エポックで
使用しています。
チェコ語（issue #430）では、学習から取り分けた UD Czech-PUD のニュースの Tagged F1 で `full` が
`balanced` を 0.59 ポイント（標準誤差 0.07）上回ったため、`czech_pos.model` は `full` を
10 エポックで使用しています。
イタリア語（issue #446）では、4 つのツリーバンクから取り分けた文の Tagged F1 で `full` が `balanced` を
1.82〜2.21 ポイント上回ったため、`italian_pos.model` は `full` を 10 エポックで使用しています。
ヒンディー語（issue #539）では、学習から取り分けた UD Hindi-PUD のニュースの Tagged F1 で `full` が `balanced` を
1.41 ポイント上回ったため、`hindi_pos.model` は `full` を 10 エポックで使用しています。
アラビア語（issue #540）では、取り分けた UD Arabic-PUD のニュースでの差が 1.26 ポイントで、
`arabic_pos.model` も `full` を 10 エポックで使用しています。
アフリカーンス語（issue #422）では、取り分けた 6 種類の文章での差が 1.00 ポイントで、
`afrikaans_pos.model` も `full` を 10 エポックで使用しています。
マラーティー語（issue #455）では、UD Marathi-CMUPAN の dev split での差が 0.82 ポイントで、
`marathi_pos.model` も同じ設定です。
ポーランド語（issue #464）では、取り分けた UD Polish-PUD のニュースでの差が 0.60 ポイント、NKJP1M-SGJP の取り分けたテキストでの差が
0.76 ポイントで、`polish_pos.model` も同じ設定です。
別の特徴量セットで再学習するには、
`litsea train --pos --stage2-features <set>` をもう一度実行します。ほかに変えるものは
ありません。
