# ベンチマーク

Litsea には、パフォーマンス測定のための Criterion ベンチマークスイートが含まれています。

## ベンチマークの実行

```sh
cargo bench --bench bench
```

または Makefile を使用:

```sh
make bench
```

## ベンチマークスイート

ベンチマークは `litsea/benches/bench.rs` で定義されています:

| ベンチマーク | 説明 |
|-----------|------------|
| `segment_short/<language>` | 短い文の分割。言語ごとに 1 ケース |
| `segment_long_japanese` | 坊っちゃん全文の処理（約 314 KB） |
| `external_corpus/*` | tokenizer-speed-bench と同一のコーパススループット計測（後述） |
| `segment_into/*` | `external_corpus` と同じコーパスでの `segment()` とバッファ再利用の `segment_into()`、`segment_with_pos()` と `segment_with_pos_into()` の比較（後述） |
| `char_type_hiragana` | 文字種分類 |
| `train_one_sentence` | 1 文のコーパスからの分割モデルの学習 |

モデルは `Model::open` で同期的に読み込まれます。ベンチマークに非同期ランタイムは関与しません。

## コーパススループット（`external_corpus`）

`external_corpus` グループは、外部の
[tokenizer-speed-bench](https://github.com/mosuka/tokenizer-speed-bench)
にある litsea のベンチをリポジトリ内で再現します。これにより、
スループットの回帰を `cargo bench` だけで検出できます。下記のケースのうち
日本語、韓国語、中国語、英語のものには、同じモデルを同じコーパスで計測する
対応ベンチが外部ハーネスにあります（外部ハーネスにはほかの言語のコーパスがありません）:

```sh
cargo bench --bench bench -- external_corpus
```

| ベンチ ID | モデル | コーパス |
|----------|-------|--------|
| `japanese` | japanese.model | wagahaiwa_nekodearu.txt |
| `japanese-two-stage` | japanese_pos.model | wagahaiwa_nekodearu.txt |
| `korean` | korean.model | mujeong.txt |
| `korean-two-stage` | korean_pos.model | mujeong.txt |
| `chinese` | chinese.model | rulin_waishi.txt |
| `chinese-two-stage` | chinese_pos.model | rulin_waishi.txt |
| `english` | english.model | pride_and_prejudice.txt |
| `english-two-stage` | english_pos.model | pride_and_prejudice.txt |
| `thai` | thai.model | phraratchaphongsawadan.txt |
| `thai-two-stage` | thai_pos.model | phraratchaphongsawadan.txt |
| `classical_chinese` | classical_chinese.model | shiji.txt |
| `classical_chinese-two-stage` | classical_chinese_pos.model | shiji.txt |
| `vietnamese` | vietnamese.model | viet_nam_phong_tuc.txt |
| `vietnamese-two-stage` | vietnamese_pos.model | viet_nam_phong_tuc.txt |
| `cantonese` | cantonese.model | zukwaa_kingtaam.txt |
| `cantonese-two-stage` | cantonese_pos.model | zukwaa_kingtaam.txt |
| `lao` | lao.model | kotmai_aya.txt |
| `lao-two-stage` | lao_pos.model | kotmai_aya.txt |
| `french` | french.model | madame_bovary.txt |
| `french-two-stage` | french_pos.model | madame_bovary.txt |
| `classical_tibetan` | classical_tibetan.model | jatakanidana.txt |
| `classical_tibetan-two-stage` | classical_tibetan_pos.model | jatakanidana.txt |
| `spanish` | spanish.model | los_pazos_de_ulloa.txt |
| `spanish-two-stage` | spanish_pos.model | los_pazos_de_ulloa.txt |
| `portuguese` | portuguese.model | dom_casmurro.txt |
| `portuguese-two-stage` | portuguese_pos.model | dom_casmurro.txt |
| `russian` | russian.model | step_istoriya_odnoy_poezdki.txt |
| `russian-two-stage` | russian_pos.model | step_istoriya_odnoy_poezdki.txt |
| `german` | german.model | der_prozess.txt |
| `german-two-stage` | german_pos.model | der_prozess.txt |
| `persian` | persian.model | masalek_al_mohsenin.txt |
| `persian-two-stage` | persian_pos.model | masalek_al_mohsenin.txt |
| `indonesian` | indonesian.model | azab_dan_sengsara.txt |
| `indonesian-two-stage` | indonesian_pos.model | azab_dan_sengsara.txt |
| `hebrew` | hebrew.model | tel_aviv.txt |
| `hebrew-two-stage` | hebrew_pos.model | tel_aviv.txt |
| `turkish` | turkish.model | kutuk.txt |
| `turkish-two-stage` | turkish_pos.model | kutuk.txt |
| `romanian` | romanian.model | moara_cu_noroc.txt |
| `romanian-two-stage` | romanian_pos.model | moara_cu_noroc.txt |
| `dutch` | dutch.model | een_nagelaten_bekentenis.txt |
| `dutch-two-stage` | dutch_pos.model | een_nagelaten_bekentenis.txt |
| `czech` | czech.model | tovarna_na_absolutno.txt |
| `czech-two-stage` | czech_pos.model | tovarna_na_absolutno.txt |
| `italian` | italian.model | le_avventure_di_pinocchio.txt |
| `hindi` | hindi.model | chandrakanta_santati.txt |
| `arabic` | arabic.model | al_ajniha_al_mutakassira.txt |
| `afrikaans` | afrikaans.model | kampstories.txt |
| `marathi` | marathi.model | sphut_goshti.txt |
| `polish` | polish.model | nad_niemnem.txt |
| `italian-two-stage` | italian_pos.model | le_avventure_di_pinocchio.txt |
| `hindi-two-stage` | hindi_pos.model | chandrakanta_santati.txt |
| `arabic-two-stage` | arabic_pos.model | al_ajniha_al_mutakassira.txt |
| `afrikaans-two-stage` | afrikaans_pos.model | kampstories.txt |
| `marathi-two-stage` | marathi_pos.model | sphut_goshti.txt |
| `polish-two-stage` | polish_pos.model | nad_niemnem.txt |

`*-two-stage` ベンチは[二段構成アーキテクチャ](../algorithm/two-stage-tagging.md)
（#147/#169）と合わせて追加したものです。

1 イテレーションでコーパス全行を分割し（外部ベンチと同様、行のフィルタなし）、
グループの `Throughput::Elements` にコーパスの改行を除く文字数を設定しているため、
Criterion の `elem/s` 表示がそのまま **chars/sec** として読めます。

コーパスは `resources/` に同梱しています。最初の 4 つは外部ベンチとバイト同一です:

| コーパス | サイズ | 出典 |
|--------|------|--------|
| wagahaiwa_nekodearu.txt | 約 1.1 MB | 吾輩は猫である（夏目漱石）、青空文庫、パブリックドメイン |
| mujeong.txt | 約 786 KB | 무정（李光洙、1917）、ko.wikisource、パブリックドメイン — 分かち書きされた現代表記の韓国語で、空白対応 korean.model の想定入力 |
| rulin_waishi.txt | 約 985 KB | 儒林外史（呉敬梓）、zh.wikisource、パブリックドメイン — UD Chinese-GSD と同じ繁体字 |
| pride_and_prejudice.txt | 約 688 KB | Pride and Prejudice（Jane Austen）、Project Gutenberg eBook #1342、パブリックドメイン — 自然な分かち書きの英語で、空白対応 english.model の想定入力 |
| phraratchaphongsawadan.txt | 約 979 KB | พระราชพงศาวดาร ฉบับพระราชหัตถเลขา（Royal Autograph Chronicle）第 1 部、History Club of Siam による 1912 年版、th.wikisource、パブリックドメイン — 句の間にスペースを入れたタイ語で、thai.model の学習テキストと同じ形 |
| shiji.txt | 約 991 KB | 史記（司馬遷）、85 巻、zh.wikisource（維基文庫點校本）、パブリックドメイン — 句読点のない古典中国語で、classical_chinese.model の学習テキストである UD Classical_Chinese-Kyoto と同じ形 |
| viet_nam_phong_tuc.txt | 約 707 KB | Việt Nam phong tục（Phan Kế Bính、1915）、序文と 98 の記事、vi.wikisource、パブリックドメイン — 音節の間にスペースを入れたベトナム語の散文で、翻刻した版の綴りのまま（`giáo-dục` のように、多くの複合語の音節をハイフンでつなぐ）。表は除いている |
| zukwaa_kingtaam.txt | 約 253 KB | 俗話傾談（邵紀棠、清代）、全 6 巻、zh.wikisource、パブリックドメイン — 文語寄りの地の文に広東語の会話を含み、古い綴りで書かれている（嘅・咗・喺 は出てこない）。より大きいパブリックドメインの広東語のテキストが見つからなかったため、ほかのコーパスより小さい |
| kotmai_aya.txt | 約 251 KB | ກົດໝາຍອາຍາ（ラオス人民民主共和国の刑法、2005 年 11 月 9 日）、wikisource.org の版 697222（見出しのアウトライン用の写しを除いたもの）— Wikimedia Commons のラオスの著作権の規則によると、ラオスでは立法の性質を持つ公式のテキストは著作権で保護されない（知的財産に関する 2023 年の法律第 50/NA 号）。法律そのものは確認していない。母音 am を一貫して U+0ECD U+0EB2 で書き、句の間にスペースがほとんどないため、速度の計測にだけ使う。Unicode で書かれたパブリックドメインのラオ語の文学テキストは見つからなかった |
| madame_bovary.txt | 約 713 KB | Madame Bovary（Gustave Flaubert、1857）、Project Gutenberg の eBook #14155、パブリックドメイン — 小説の最初の文から最後の文までのテキストで、1 行に 1 段落、部と章の見出しと斜体の印の `_` を除いたもの。アポストロフィを U+2019 で書き、`;` `:` `!` `?` の前にスペースを置かない。[フランス語](../language-support/french.md#組版)の `tight` のスタイル |
| jatakanidana.txt | 約 659 KB | 『ジャータカ・ニダーナ』のチベット語訳（D32）、デルゲ版カンギュル第 34 巻、[Esukhia の derge-kangyur](https://github.com/Esukhia/derge-kangyur) の commit a582cf47。README はテキストをパブリックドメインとしている — 1 行に葉の片面を収めた 135 行で、ページ番号と行番号を除き、版が 2 つの読みを示す箇所では提案された読みを採った。classical_tibetan.model の学習テキストには含まれない |
| los_pazos_de_ulloa.txt | 約 505 KB | Los pazos de Ulloa（Emilia Pardo Bazán、1886）、Project Gutenberg の eBook #18005、パブリックドメイン — 小説の最初の文から最後の文までを 1 行 1 段落に収め、巻と章の見出しと斜体の印の `_` を除き、転写の `--` をエムダッシュに変えた |
| dom_casmurro.txt | 約 379 KB | Dom Casmurro（Machado de Assis、1899）、Project Gutenberg の eBook #55752、パブリックドメイン — 148 の章を 1 行 1 段落に収め、章の番号と題、`_` と `**` の印を除き、転写の `--` をエムダッシュに変えた。当時の綴り（`elle`、`commigo`）のままなので、速度の計測にだけ使う |
| step_istoriya_odnoy_poezdki.txt | 約 321 KB | Степь. История одной поездки（『曠野』、アントン・チェーホフ、1888）、ru.wikisource の revision 5618373、パブリックドメイン — 全文を 1 行 1 段落に収め、章番号と注を除いた。現代の正書法で、`«` `»` を使い、ダッシュの前はノーブレークスペース |
| der_prozess.txt | 約 463 KB | Der Prozess（『審判』、フランツ・カフカ、1925）、Project Gutenberg の eBook #69327、パブリックドメイン — 10 の章を 1 行 1 段落に収め、章の見出しと、EU でまだ著作権の残る編者マックス・ブロートのあとがきを除いた。当時の綴り（`daß`、`mußte`）で、`„` `“` を使う |
| masalek_al_mohsenin.txt | 約 552 KB | مسالک المحسنین（Masālek al-moḥsenin、Abd al-Rahim Talibov、ヒジュラ暦 1323 年 = 1905〜1906 年）、fa.wikisource、パブリックドメイン — 本文を 1 行 1 段落に収め、1977 年の版の編者が加えたもの（序文、脚注、角括弧の中の語）と、献辞、見出しを除いた |
| azab_dan_sengsara.txt | 約 281 KB | Azab dan Sengsara（Merari Siregar、1920 年。著者は 1941 年没）、id.wikisource、パブリックドメイン — 9 つの章を 1 行 1 段落に収め、見出しと脚注を除いた |
| tel_aviv.txt | 約 587 KB | תל־אביב（『テル・アビブ』。テオドール・ヘルツルの『Altneuland』の、ナフーム・ソコロフによる翻訳。ワルシャワ、1902 年。訳者は 1936 年没）、[Project Ben-Yehuda](https://github.com/projectbenyehuda/public_domain_dump)、パブリックドメイン — 1,840 段落を 1 行 1 段落に収めた |
| kutuk.txt | 約 602 KB | オメル・セイフェッティン（1920 年没）の短編 59 編（表題作は「Kütük」）、tr.wikisource、パブリックドメイン — 1 段落 1 行の 3,660 段落。題名と注は除く |
| moara_cu_noroc.txt | 約 226 KB | Moara cu noroc（「幸運の水車小屋」。ヨアン・スラヴィチ、1881 年。1925 年没）、ro.wikisource、パブリックドメイン — 中編小説の全文。1 段落 1 行の 1,004 段落。章の番号は除く |
| een_nagelaten_bekentenis.txt | 約 434 KB | Een nagelaten bekentenis（「遺された告白」。マルセルス・エマンツ、1894 年。1923 年没）、nl.wikisource、パブリックドメイン — 長編小説の全文。1 段落 1 行の 1,511 段落 |
| tovarna_na_absolutno.txt | 約 249 KB | Továrna na absolutno（「絶対子工場」。カレル・チャペック、1922 年。1938 年没）、cs.wikisource、パブリックドメイン — 全 30 章。1 段落 1 行の 903 段落。章の題、脚注、後の版の序文は除く |
| le_avventure_di_pinocchio.txt | 約 241 KB | Le avventure di Pinocchio（「ピノッキオの冒険」。カルロ・コッローディ、1883 年。1890 年没）、R. Bemporad & figlio の 1902 年の版、it.wikisource、パブリックドメイン — 全 36 章。1 段落 1 行の 1,708 段落。章の題は除く |
| chandrakanta_santati.txt | 約 328 KB | Chandrakanta Santati（चंद्रकांता संतति。デーヴァキー・ナンダン・カトリー、1896 年。1913 年没）、hi.wikisource、パブリックドメイン — 第 17 部の全 17 章。1 段落 1 行の 537 段落。章の題と脚注は除く |
| al_ajniha_al_mutakassira.txt | 約 167 KB | 『折れた翼』（الأجنحة المتكسرة。カリール・ジブラーン、1912 年。1931 年没）、ar.wikisource、パブリックドメイン — 序と全 10 章。1 段落 1 行の 261 段落。章の題は除く |
| kampstories.txt | 約 48 KB | 『Kampstories』（キャンプの話。C. Louis Leipoldt、1924 年。1947 年没）、Project Gutenberg、パブリックドメイン — 全 11 話のうち 3 話。1 段落 1 行の 246 段落。話の題は除く |
| sphut_goshti.txt | 約 578 KB | 『स्फुट गोष्टी भाग ४ था』（短い話の集、第 4 部。ハリ・ナーラーヤン・アープテー、1915 年。1919 年没）、マラーティー語版 Wikisource、パブリックドメイン — 6 つの章。1 段落 1 行の 196 段落 |
| nad_niemnem.txt | 約 339 KB | 『Nad Niemnem』（ニェメン川のほとりで。エリザ・オジェシュコヴァ、1888 年。1910 年没）、今と同じ綴りの 1938 年の版、ポーランド語版 Wikisource、パブリックドメイン — 第 1 巻の 6 つの章。1 段落 1 行の 1,115 段落 |

数値は公表されている tokenizer-speed-bench の値と比較可能ですが、方法論の違いに
より完全には一致しません: Criterion はプロセス内のウォームアップ + サンプリング
（外部ベンチは 101 回のプロセスインターリーブ実行）であり、`cargo bench` は litsea の
チューニング済み release プロファイル（thin LTO、codegen-units=1）を継承します
（外部ベンチのクレートはデフォルトの release プロファイル）。

## API 比較（`segment_into`）

`segment_into` グループは、所有出力の `segment()` API とバッファ再利用の
`segment_into()` API（issue #184）を、`external_corpus` と同じ
分割コーパス（同じ行単位ワークロード、`Throughput::Elements` による
chars/sec 表示）でペア比較します:

| ベンチ ID | API |
|----------|-----|
| `<language>-strings` | `segment()`（トークンごとに `String` 1 つ、呼び出しごとに新規スクラッチ） |
| `<language>-ranges` | 1 つの `SegmentBuffer` を再利用する `segment_into()` |
| `<language>-two-stage-strings` | その言語の `*_pos.model` での `segment_with_pos()` |
| `<language>-two-stage-ranges` | 1 つの `SegmentBuffer` を再利用する `segment_with_pos_into()`（issue #318） |

同一 run 内で同じ言語の 2 つの ID を比較してください: その差が、バッファ
再利用 API が取り除く呼び出しごとのアロケーションコストです。採点処理は
同一です（`segment()` は `segment_into()` の、`segment_with_pos()` は
`segment_with_pos_into()` のラッパー）。

```sh
cargo bench -- segment_into
```

### エンジンの数値と CLI の数値

本章の計測はすべて**シングルスレッドのエンジンスループット**です。
CLI の `segment --threads N`（issue #185）はこれに加えてプロセスレベルで
バッチの実時間をコア数にスケールさせますが、この 2 種類の数値は比較
できません — `--threads 8` の実時間はエンジンの高速化ではなく、エンジンの
chars/sec は CLI のスレッドスケーリングについて何も語りません。CLI レベルの
スケーリングを報告する際は、スレッド数を明記し、後述のペア計測の規律で
測定してください。

### 実行間のばらつき

本ドキュメントに掲載している数値（[二段構成タグ付け](../algorithm/two-stage-tagging.md)や
[事前学習済みモデル](../pre-trained-models.md)ページのスループット数値を含む）は、
専用のアイドルなベンチマーク用ハードウェアではなく、本プロジェクトの開発機で
計測しています。同一ビルドで `external_corpus` を 3 回連続実行したところ、
個々のベンチ ID で 10〜20% の振れ幅が見られました -- 1 回の実行を精密な数値と
読むには大きすぎる幅です。ページ内で範囲や「N 回計測」の注記がある場合は
この振れ幅をそのまま反映したものであり、単一の数値のみが示されている場合も
概ね同程度の誤差があるものとして扱ってください。（別の実行で計測した過去の
公表値と比較するのではなく）**同一実行内で**2 つのモデルを比較すると、
両方が同じマシン状態を経験するため、この振れ幅の大半が相殺されます。

## HTML レポート

Criterion は、統計情報と比較グラフを含む詳細な HTML レポートを以下の場所に生成します:

```text
target/criterion/report/index.html
```

ほかのツールは要りません。Criterion は、gnuplot がインストールされていればそれでグラフを描き、なければワークスペースで有効にしている組み込みの `plotters` バックエンドで描きます。

ベンチマーク実行後にこのファイルをブラウザで開くと、以下を確認できます:

- 信頼区間付きの反復時間
- スループット測定
- 前回実行との比較（自動回帰検出）

## リリースプロファイル

`cargo bench` はリリースプロファイルを継承します。このプロファイルでは thin LTO と単一のコード生成ユニット（single codegen unit）が有効になっています（ワークスペースの `Cargo.toml` を参照）。そのため、ベンチマーク結果はリリースバイナリが実際に使用する最適化済みの構成を反映しています。単なる `cargo build`（開発プロファイル）は大幅に低速であり、代表的な数値にはなりません。

## 結果の解釈

パフォーマンスに影響する主な要因:

- **分割処理**は入力長に対して線形（O(n)）
- **文字種分類**は、U+FFFF 以下の文字では表の参照（言語ごとに 64 KiB の表を、その言語の最初の参照のときに 1 回だけ作る）、それより上の文字では文字範囲に対する `match` で行われる
- 各位置での**予測**は特徴量テンプレートの数に依存し、その数はモデルごとに一定。言語のテンプレートの数（日本語なら 46 個。[サポート言語](../language-support/overview.md#サポート言語)を参照）で、タグなしモデルではタグ依存のパスをスキップするため 16 個少ない（`korean.model` なら 22 個。[言語間の違い](../language-support/overview.md#言語間の違い)を参照）。ベトナム語の 3 個の `SY` テンプレートは空白の隣だけで、古典チベット語の 7 個は tsheg の後だけで数える
- **モデル読み込み**時間はモデルファイルサイズに比例
