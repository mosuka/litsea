# ライセンス

Litsea はデュアルライセンスで配布されています。

## MIT License

Litsea のメインコードベースは MIT License の下でライセンスされています:

```text
MIT License

Copyright (c) 2025 Minoru OSUKA
Copyright (c) 2022 ICHINOSE Shogo
```

## BSD 3-Clause License

Taku Kudo 氏が開発したオリジナルのコード（TinySegmenter）は BSD 3-Clause License の下でライセンスされています:

```text
Copyright (c) 2008, Taku Kudo
All rights reserved.
```

## 評価データ（CC BY-SA 4.0）

`resources/eval/` の held-out ゴールドファイルは、UD Japanese-GSD、Chinese-GSD、Chinese-GSDSimp、Korean-GSD、English-EWT、Thai-TUD、Classical_Chinese-Kyoto、Vietnamese-VTB、French-GSD、Spanish-GSD、Portuguese-Alienista、Russian-GSD、German-PUD、Indonesian-PUD、Hebrew-IAHLTwiki、Turkish-PUD、Romanian-RRT、Dutch-LassySmall、Czech-PUD、Italian-PUD、Hindi-PUD、Arabic-PUD、Afrikaans-AfriBooms、Marathi-UFAL、Polish-PUD の各ツリーバンクのテスト分割と、テスト分割しかない UD Cantonese-HK ツリーバンクの全体から作成したものです（同梱の広東語のモデルはこの全体で学習しているので、そのゴールドファイルは held-out ではありません）。古典チベット語、ドイツ語、インドネシア語、トルコ語、イタリア語、ヒンディー語、アラビア語のファイル（下を参照）を除き、これらは上記のライセンスではなく、元のツリーバンクのライセンスである [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) の下でライセンスされています。Classical_Chinese-Kyoto では、ツリーバンクの `LICENSE.txt` は CC BY-SA 4.0 ですが、README のメタデータには "License: PD" とあります。そのゴールドファイルは `LICENSE.txt` に従います。詳細は [`resources/eval/README.md`](https://github.com/mosuka/litsea/blob/main/resources/eval/README.md) を参照してください。

## フランス語の学習データ（CC BY-SA 4.0）

同梱のフランス語のモデル（`french.model`、`french_pos.model`）は、UD French-GSD、French-ParisStories、French-Rhapsodie の各ツリーバンクの学習分割で学習しています。いずれも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) でライセンスされています。French-GSD の README は、Japanese-GSD や Korean-GSD の README と同じく、Google がライセンスするのは注釈だけで、元の文については所有権も著作権も主張せず、著作権の例外や黙示の許諾によって集めたと述べています。[フランス語](language-support/french.md)を参照してください。

## スペイン語の学習データ（CC BY 4.0 と CC BY-SA 4.0）

同梱のスペイン語のモデル（`spanish.model`、`spanish_pos.model`）は、UD Spanish-AnCora と Spanish-GSD の各ツリーバンクの学習分割で学習しています。

UD Spanish-GSD は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) でライセンスされており、元の文について、README は French-GSD のものと同じことを述べています。

UD Spanish-AnCora は、バルセロナ大学の AnCora コーパスを変換したもので、UD v2.9 から [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) でライセンスされています。コーパスの論文（M. Taulé、M. A. Martí、M. Recasens、"AnCora: Multilevel Annotated Corpora for Catalan and Spanish"、LREC 2008）によると、テキストの出所は、EFE 通信（225,000 語）、El Periódico 紙（200,000 語）、Lexesp コーパス（75,000 語）です。2026 年 12 月の時点で、はっきりしない点が 3 つあります: UD の README がライセンスの根拠として引く DOI（10.5281/zenodo.4762030）は、カタルーニャ語のコーパス AnCora Catalan 2.0.0 のものです。同じ大学の[スペイン語のコーパスのページ](https://huggingface.co/datasets/CLiC-UB/AnCora-ES)は、ライセンスを `cc-by-4.0` としながら、本文には "This data is delivered under GNU Public License and you may use it freely" と書いています。ニュースの文章そのものの権利についての記述は見つかりませんでした。そのため、AnCora から作ったゴールドファイルは `resources/eval/` に入れていません: スクリプトがツリーバンクから作り直します（[スペイン語](language-support/spanish.md#学習済みモデル)を参照）。

## ポルトガル語の学習データ（CC BY-SA 4.0 と CC BY 4.0）

同梱のポルトガル語のモデル（`portuguese.model`、`portuguese_pos.model`）は、6 つの UD ツリーバンクの学習分割で学習しています。UD Portuguese-Bosque、-PetroGold、-PortJur、-Alienista は [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) で、-Porttinari と -DANTEStocks は [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) でライセンスされています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **Bosque**: 文の出所は 2 つの新聞です。PÚBLICO の文は CETEMPúblico コーパスのもので、その[利用条件](https://www.linguateca.pt/CETEMPublico/cetempublico/Readme.html)は「直接の商用利用を禁じる」（"direct commercial exploitation [...] is forbidden"）としています。これと UD でのライセンスとの関係を説明する記述は見つからなかったため、学習データに入れていません。Folha de S. Paulo の文は CETENFolha コーパスのもので、こうした条件は見つかりませんでした。モデルはこの文で学習しています。
- **Porttinari**: これも Folha de S. Paulo の文章で、第三者が CC0 と表示した Kaggle のデータセットから取られています。新聞社の記述は見つかりませんでした。
- **PetroGold**: 石油・ガスの学位論文です。文章の権利についての記述は見つかりませんでした。
- **PortJur**: 法令と判決で、ブラジルの著作権法（Lei 9.610/1998）の第 8 条 IV が保護の対象から除いています。
- **DANTEStocks**: Twitter の投稿です。その権利は調べていません。
- **Alienista**: 1908 年に亡くなった Machado de Assis の *O Alienista* です。

`resources/eval/` にあるのは Alienista のテスト分割だけです。ほかのものは、上のように権利がはっきりしないため、PortJur は判決に私人の名前が出てくるため、入れていません。スクリプトがツリーバンクから作り直します（[ポルトガル語](language-support/portuguese.md#学習済みモデル)を参照）。

## ロシア語の学習データ（CC BY-SA 4.0）

同梱のロシア語のモデル（`russian.model`、`russian_pos.model`）は、UD Russian-GSD と、詩を除いた UD Russian-Taiga の学習分割で学習しています。どちらのツリーバンクも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) でライセンスされています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **GSD**: テキストの出所は Wikipedia です。README は、ライセンスが「元のコンテンツ」（"the underlying content, of which Google claims no ownership or copyright"）には及ばないとしています。
- **Taiga の本**: 事典、言語と文学についての本、児童書で、ほとんどが 20 世紀と 21 世紀の著者のものです。README に、著者や出版社の許諾についての記述はありません。利用を禁じる記述も見つかりませんでした。モデルはこの文で学習しています。
- **Taiga の短い文章**: レビュー、質問と回答、ソーシャルメディアの投稿、ニュース、小説です。これらの権利についての記述も見つかりませんでした。
- **詩**: Taiga の詩のほとんどと UD Russian-Poetry のすべては、ロシア語ナショナルコーパスのものです。その [FAQ](https://ruscorpora.ru/en/page/faq/) は、データは「研究と教育を目的とする非商用の利用に限って」提供される（"are available exclusively for non-commercial use for research and educational purposes"）としています。これと UD でのライセンスとの関係を説明する記述は見つからなかったため、学習データに入れていません。

`resources/eval/` にあるのは GSD のテスト分割だけです。Taiga のものは、スクリプトがツリーバンクから作り直します（[ロシア語](language-support/russian.md#学習済みモデル)を参照）。

## ドイツ語の学習データ（CC BY-SA 4.0）

同梱のドイツ語のモデル（`german.model`、`german_pos.model`）は、UD German-GSD の学習分割の 3 つの部分のうち 2 つで学習しています。このツリーバンクは [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) でライセンスされていて、README が文の番号で部分を分けています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **レビューと Web の文章**: README は、ライセンスはアノテーションのもので、Google は「元のコンテンツ」（"the underlying content"）の所有権も著作権も主張しないとしています。モデルはこの文で学習しています。
- **新聞**: TIGER コーパス、つまり新聞 Frankfurter Rundschau の 695 文です。その[利用条件](https://www.ims.uni-stuttgart.de/documents/ressourcen/korpora/tiger-corpus/license/htmlicense.html)は、コーパスの利用を「非商用で非営利の研究目的に限って」認めています（"to use the corpus only for non-commercial, non-profit research purposes"）。UD German-GSD の README は、「この公開の一部として」元の文を使う許可を得た（"to use the underlying sentences in this data as part of this release"）としていますが、その文から作ったものについては書いていないため、学習データに入れていません。

`resources/eval/` のドイツ語のファイルにあるのは、UD German-PUD の Wikipedia の 500 文です。UD German-PUD は [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) でライセンスされていて、このファイルも同じです。GSD のテスト分割（ほとんどが同じ TIGER コーパスのもの）と PUD のニュースは、このリポジトリにはありません。スクリプトがツリーバンクから作り直します（[ドイツ語](language-support/german.md#学習済みモデル)を参照）。

## ペルシア語の学習データ（CC BY-SA 4.0）

同梱のペルシア語のモデル（`persian.model`、`persian_pos.model`）は、UD Persian-PerDT ツリーバンクの学習分割で学習しています。このツリーバンクは、作成者が [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) で公開しています。README によると、文は「ニュース、学術論文、雑誌記事、小説を含むさまざまなジャンルの現代ペルシア語のテキスト」から取ったものです（"sampled from contemporary Persian text in different genres including: news, academic papers, magazine articles and fictions"）。権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **UD になる前のツリーバンク**: UD Persian-PerDT は、Dadegan Research Group の Persian Dependency Treebank（PerDT）から作られました。2015 年のバージョン 1.1.1（著作権はイランの Supreme Council of Information and Communication Technology、SCICT）の利用条件は、[UD のツリーバンクのリポジトリ](https://github.com/UniversalDependencies/UD_Persian-PerDT)にも、リリースに含まれないファイルとして入っています。そこには「学術的で非商用の目的にだけ使ってよい」（"PerDT may only be used for scientific and non-commercial purposes"）、「SCICT の特別な許可なしに、全部または一部を再配布してはならない」（"may not be redistributed in whole or in part, without specific permission from SCICT"）とあります。
- **許可**: UD のツリーバンクの README は、Morteza Rezaei-Sharifabadi に「このデータの著作権に関する助力」（"for helping with the copyright of this data"）を、[その論文](https://arxiv.org/abs/2009.10205)は「著作権の許可を得て、ツリーバンクを公開できるようにした尽力」（"for his efforts in getting copyright permissions and making our treebank publicly available"）を感謝しています。許可の内容は見つかりませんでした。
- **テキストそのもの**: 著者や出版社による記述は見つかりませんでした。

モデルは、UD のツリーバンクを、公開されたライセンスのもとで使って学習しています。文にはニュースの人名を含むものもあるため、このリポジトリには入れていません。スクリプトがツリーバンクからゴールドファイルを作り直します（[ペルシア語](language-support/persian.md#学習済みモデル)を参照）。

## インドネシア語の学習データ（CC BY-SA 4.0 と CC BY-SA 3.0）

同梱のインドネシア語のモデル（`indonesian.model`、`indonesian_pos.model`）は、UD Indonesian-GSD と Indonesian-CSUI の学習分割（どちらも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）と、UD Indonesian-PUD のニュース（[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)）で学習しています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **GSD**: README は、Google はアノテーションにライセンスを与え、元のコンテンツの所有権も著作権も主張しないとしています。
- **CSUI**: ニュースで、多くは経済のものです。インドネシア大学の[以前のツリーバンク](https://github.com/famrashel/idn-treebank)から、[Kethu](https://github.com/ialfina/kethu) を経て作られました。前者のライセンスは商用の利用を認めない [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) で、後者の利用条件は、許可なしに写しを他人と共有することを認めていません。どちらの作成者も、CC BY-SA 4.0 でライセンスされた UD のリリースの貢献者に名を連ねています。この違いを説明する記述は見つかりませんでした。モデルは UD のリリースで学習しています。
- **PUD**: ニュースと Wikipedia の文を、ツリーバンクのために翻訳したものです。README は、Google は文とその翻訳の所有権も著作権も主張せず、文の中には法域によって著作権のあるものがあるかもしれないとしたうえで、CC BY-SA 3.0 で提供するとしています。

`resources/eval/` のインドネシア語のファイルにあるのは、UD Indonesian-PUD の Wikipedia の 500 文で、CC BY-SA 3.0 でライセンスされています。GSD と CSUI のテスト分割は、このリポジトリにはありません。スクリプトがツリーバンクから作り直します（[インドネシア語](language-support/indonesian.md#学習済みモデル)を参照）。

## ヘブライ語の学習データ（CC BY-SA 4.0）

同梱のヘブライ語のモデル（`hebrew.model`、`hebrew_pos.model`）は、UD Hebrew-IAHLTwiki と Hebrew-IAHLTknesset の学習分割で学習しています。どちらのツリーバンクも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) でライセンスされています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **IAHLTwiki**: ヘブライ語版 Wikipedia の文です。Wikipedia のテキストも CC BY-SA で公開されています。
- **IAHLTknesset**: イスラエルの議会（クネセト）の議事録で、学習に使う文は、本会議の 1,259 文と委員会の 1,103 文です。[2007 年の著作権法の第 6 条](https://www.wipo.int/wipolex/en/text/202010)は、英訳では "Knesset Protocols" を著作権の対象から外しています。[ヘブライ語の条文](https://fs.knesset.gov.il/17/law/17_lsr_300007.pdf)のこの箇所にあるのは、本会議の議事録の名前（דברי הכנסת）なので、委員会の議事録も含むとは言い切れません。両方の議事録を収めた [Knesset Corpus](https://arxiv.org/abs/2405.18115) の作成者は、議事録を "copyright-free" としています。クネセトのウェブサイトの現在の利用条件は確かめていません。

モデルは、2 つのツリーバンクを、公開されたライセンスのもとで使って学習しています。`resources/eval/` のヘブライ語のファイルにあるのは、IAHLTwiki の文だけです。多くの私人の名前が出てくる、刑事事件についての記事の 81 文は除いています。スクリプトがツリーバンクからテスト分割を作り直します（[ヘブライ語](language-support/hebrew.md#学習済みモデル)を参照）。

## トルコ語の学習データ（CC BY-SA 4.0 と CC BY-SA 3.0）

同梱のトルコ語のモデル（`turkish.model`、`turkish_pos.model`）は、UD Turkish-BOUN と Turkish-Tourism の学習分割、UD Turkish-FrameNet（いずれも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）と、UD Turkish-PUD のニュース（[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)）で学習しています。テキストそのものの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **BOUN**: [Turkish National Corpus](https://www.tnc.org.tr/) の、新聞、雑誌、伝記、随筆、説明書の文です。ツリーバンクの README は、このコーパスのチームに、文の提供への協力（"for their tremendous help in providing us with sentences"）を感謝しています。コーパスのウェブサイトは自動の取得を断るため、利用条件は読めておらず、チームが何を許可したかも分かりませんでした。モデルは、ツリーバンクを、公開されたライセンスのもとで使って学習しています。
- **FrameNet**: README は、トルコ語の話者が作った文（"made-up full sentences created by native speakers of Turkish"）としています。
- **Tourism**: README は、予約会社にあるホテルとレストランの口コミ（"hotel/restaurant reviews of a booking company"）としていて、権利については何も書いていません。
- **PUD**: ニュースと Wikipedia の文を、ツリーバンクのために翻訳したものです。README は、Google は文とその翻訳の所有権も著作権も主張せず、文の中には法域によって著作権のあるものがあるかもしれないとしたうえで、CC BY-SA 3.0 で提供するとしています。

次の 4 つのツリーバンクも、UD では CC BY-SA 4.0 ですが、学習データに入れていません。元のテキストをこのように使ってよいという記述が見つからなかったためです:

- **Penn**: Penn Treebank にある Wall Street Journal の文を、トルコ語に翻訳したものです。
- **Kenet**: トルコ言語協会の辞書の例文で、小説の文も含みます。設定の選択には使いました（[トルコ語](language-support/turkish.md#設定の選び方)を参照）。
- **GB**: 2005 年の文法書の例文です。
- **Atis**: 英語の ATIS コーパスを翻訳したものです。

`resources/eval/` のトルコ語のファイルにあるのは、UD Turkish-PUD の Wikipedia の 500 文で、CC BY-SA 3.0 でライセンスされています。BOUN のテスト分割は、このリポジトリにはありません。スクリプトがツリーバンクから作り直します（[トルコ語](language-support/turkish.md#学習済みモデル)を参照）。

## ルーマニア語の学習データ（CC BY-SA 4.0）

同梱のルーマニア語のモデル（`romanian.model`、`romanian_pos.model`）は、UD Romanian-RRT と Romanian-SiMoNERo の学習分割（どちらも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）で学習しています。RRT のテキストには多くの出典があり、次の 3 つは学習データに入れていません:

- **`1984Orwell`**: ジョージ・オーウェルの『1984』のルーマニア語訳です。このテキストに注釈を付けて配布している MULTEXT-East の[ライセンス](https://nl.ijs.si/ME/mte-licence.txt)は、研究だけを認め、製品や試作品の開発と商用の利用を除いています（"excludes the development or commercial exploitation of any product or prototype product"）。
- **`Agenda`**: 新聞です。この新聞のテキストを含む [ROMBAC コーパスの論文](https://www.lrec-conf.org/proceedings/lrec2012/pdf/218_Paper.pdf)は、研究のためのデータの提供（"making the data available for research purposes"）に感謝しています。
- **`FirstUDRelease-ICIA`**: 出典の書かれていない文で、Agenda と同じようなニュースを含みます。

学習に使ったテキストの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **`Acquis`、`JRC`**: EU の法令です。名前は [JRC-Acquis](https://joint-research-centre.ec.europa.eu/language-technology-resources/jrc-acquis_en) コーパスのものです。そのページには、研究の相手に非商用の利用のために渡せる（"can be given to research partners for non-commercial use"）とある一方、利用条件の節には、欧州委員会の文書の再利用に関する 2011 年 12 月 12 日の決定の条件に従うすべての利用（"for all kinds of use which comply with the conditions laid down in the Commission Decision of 12 December 2011 on the re-use of Commission documents"）を認めること、官報の法令の文書を public domain とみなすこと（"to be in the public domain"）が書かれています。この[決定](https://www.legislation.gov.uk/eudn/2011/833)の第 4 条は、文書を商用・非商用のどちらの目的でも（"for commercial or non-commercial purposes"）再利用できるとしています。
- **`EMEA`**: 欧州医薬品庁の文書です。その[法的告知](https://www.ema.europa.eu/en/about-us/about-website/legal-notice)は、出典として同庁を示せば、商用・非商用のどちらの複製も（"for non-commercial and commercial purposes"）認めています。
- **`Wikipedia`**: CC BY-SA です。
- **`FrameNet`**: FrameNet の例文の翻訳です。FrameNet のリリース 1.7 は CC BY 3.0 です。
- **RRT の残り**: 小説、辞典、医学、科学の文と、出典の書かれていない文を集めた `FirstUDRelease-UAIC` です。最後のものには『1984』の文が 2 つあります。これらのテキストの条件は見つかりませんでした。モデルは、ツリーバンクのライセンスのもとで使って学習しています。
- **SiMoNERo**: 医学の論文、書籍、ブログです。2019 年の[論文](https://aclanthology.org/W19-5008/)は、テキストは権利の処理が済んでいて（"IPR cleared"）、コーパスは非商用の利用（"non-commercial use"）のためのものとしています。同じ著者が、UD では CC BY-SA 4.0 で公開しています。

`resources/eval/` のルーマニア語のファイルにあるのは、RRT のテスト分割のうち、`Acquis`、`JRC`、`EMEA`、`Wikipedia` の文だけです。テスト分割の全体は、[ルーマニア語](language-support/romanian.md#学習済みモデル)のコマンドで、ツリーバンクから作り直せます。

## オランダ語の学習データ（CC BY-SA 4.0）

同梱のオランダ語のモデル（`dutch.model`、`dutch_pos.model`）は、UD Dutch-LassySmall と Dutch-Alpino の学習分割（どちらも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）で学習しています。テキストの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **LassySmall**: オランダ語版 Wikipedia の文章です。ツリーバンクの README は、Lassy Small コーパスの全部を自由に公開できるわけではないので（"can be made freely available"）、Wikipedia の部分だけ（"only the material from the Wikipedia (wiki) section"）を入れたとしています。文の metadata も `Wikipedia` で、学習分割の 13,817 文のうち 4 文にだけ metadata がありません。[UD への変換の論文](https://aclanthology.org/W17-0403/)は、理由に知的財産権（"reasons of intellectual property rights"）を挙げています。ツリーバンクの `LICENSE.txt` は、README と同じく CC BY-SA 4.0 と書いていますが、そこにある 2 つのリンクは、非商用のライセンス CC BY-NC-SA 4.0 を指しています。
- **Alpino**: 学習分割の半分以上は、Eindhoven コーパスの文で、1969〜1970 年の新聞の文章です。残りは、質問文、テスト用の例文、文法書の例文です。このツリーバンクは、もとは GPL でした。UD のリリース 1.4〜2.1 の README には、クリエイティブ・コモンズのライセンスを使うことを認める、作者 Gertjan van Noord の 2016 年 9 月 8 日の文面が引用されています。新聞の文章の権利についての説明は見つかりませんでした。モデルは、ツリーバンクのライセンスのもとで使って学習しています。
- **Alpino の 60 文**は、学習データに入れていません。`sent_id` が `WR-` で始まる文で、Lassy Small コーパスの新聞の文章です。このコーパスは非商用の条件で配られています。Alpino の開発分割とテスト分割も、このコーパスの新聞と報告書の文ですが、モデルの採点にだけ使いました。

`resources/eval/` のオランダ語のファイルは、LassySmall のテスト分割で、Wikipedia の文章です。Alpino のテスト分割は、[オランダ語](language-support/dutch.md#学習済みモデル)のコマンドで、ツリーバンクから作り直せます。

## チェコ語の学習データ（CC BY-SA 4.0）

同梱のチェコ語のモデル（`czech.model`、`czech_pos.model`）は、UD Czech-CAC の学習分割と、UD Czech-PUD のニュース（どちらも [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)）で学習しています。テキストの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **CAC**: 1970〜80 年代の新聞や雑誌の記事、行政の文章、学術の文章です。カレル大学の Czech Academic Corpus 2.0 を変換したツリーバンクで、README は、コーパスを UD に変換し、クリエイティブ・コモンズのライセンスで自由に公開した（"has now been converted to Universal Dependencies and made freely available under the CreativeCommons license"）としています。それまで、このコーパスは、[2008 年の使用許諾](https://ufal.mff.cuni.cz/corp-lic/cac20-reg-en.html)のもとで配られていました。使えるのは研究目的だけで、派生物の商用利用も禁じるものです。モデルは、UD で公開されたテキストを、そのライセンスのもとで使って学習しています。新聞社や著者の権利についての説明は見つかりませんでした。
- **PUD**: ニュースと Wikipedia の文を、このツリーバンクのために翻訳したものです。チェコ語への翻訳は、カレル大学が行いました。

`resources/eval/` のチェコ語のファイルは、UD Czech-PUD のうち Wikipedia の 500 文で、ライセンスは CC BY-SA 4.0 です。CAC の文は、このリポジトリに置いていません。新聞の文章に私人の名前が出てくるためです。採点に使った文は、[チェコ語](language-support/czech.md#学習済みモデル)のコマンドで、ツリーバンクから作り直せます。

## イタリア語の学習データ（CC BY-SA 4.0、CC BY 4.0、CC BY-SA 3.0）

同梱のイタリア語のモデル（`italian.model`、`italian_pos.model`）は、Universal Dependencies の 4 つのツリーバンクで学習しています。テキストの権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **UD Italian-TWITTIRO**（学習分割と dev 分割）、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 皮肉のツイートです。3 つの分割の合計で 1,424 件あります。README によると、ID とユーザーの名前は別のものに置き換えてあります。
- **UD Italian-MarkIT**（学習分割と dev 分割）、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): 高校生の作文の文で、Fondazione Bruno Kessler が公開したものです。
- **UD Italian-ParlaMint**（学習分割）、CC BY-SA 4.0: 2013 年から 2020 年までの、イタリア上院での発言です。ParlaMint のコーパスから取られています。
- **UD Italian-PUD**（ニュースの 500 文）、[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): ニュースと Wikipedia の文を、このツリーバンクのために翻訳したものです。

変更した点は次のとおりです。CoNLL-U ファイルをタブ区切りのトークンに変換し、語の切り方と品詞を揃え、空白の位置を直し、文を書き換え、文を足しています（[イタリア語](language-support/italian.md#モデルを作る)を参照）。UD Italian-ISDT、-VIT、-PoSTWITA、-ParTUT は、ライセンス（CC BY-NC-SA）が商用利用を認めていないので、使っていません。

`resources/eval/` のイタリア語のファイルは、UD Italian-PUD のうち Wikipedia の 500 文で、ライセンスは CC BY-SA 3.0 です。ほかの 3 つの文は、ツイート、作文、個人の発言なので、このリポジトリに置いていません。採点に使った文は、[イタリア語](language-support/italian.md#学習済みモデル)のコマンドで、ツリーバンクから作り直せます。

## ヒンディー語の学習データ（CC BY-SA 3.0、CC BY-SA 4.0）

同梱のヒンディー語のモデル（`hindi.model`、`hindi_pos.model`）は、2 つのテキストで学習しています。その権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **UD Hindi-PUD**（ニュースの 500 文）、[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): ニュースと Wikipedia の文を、このツリーバンクのために翻訳したものです。
- **`resources/train/hindi_wikipedia.tsv`**、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): [ヒンディー語版 Wikipedia](https://hi.wikipedia.org/) の記事から取った 11,000 行で、著者は各記事の履歴にあります。各行の記事の題は `resources/train/hindi_wikipedia_articles.txt` にあります。変更した点は、文を選び、語に切り、品詞を付けたことです。品詞は、[MuRIL](https://huggingface.co/google/muril-base-cased)（Apache License 2.0）と UD Hindi-PUD の文から作ったモデルで付けました。[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) を参照してください。

UD Hindi-HDTB は、ライセンス（CC BY-NC-SA 4.0）が商用利用を認めていないので、学習に使っていません。

`resources/eval/` のヒンディー語のファイルは、UD Hindi-PUD のうち Wikipedia の 500 文で、ライセンスは CC BY-SA 3.0 です。

## アラビア語の学習データ（CC BY-SA 3.0、CC BY-SA 4.0、CC BY 2.0 FR）

同梱のアラビア語のモデル（`arabic.model`、`arabic_pos.model`）は、3 つのテキストで学習しています。その権利について、2026 年 12 月の時点で分かったことは次のとおりです:

- **UD Arabic-PUD**（ニュースの 500 文）、[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/): ニュースと Wikipedia の文を、このツリーバンクのために翻訳したものです。
- **`resources/train/arabic_wikipedia.tsv`**、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): [アラビア語版 Wikipedia](https://ar.wikipedia.org/) の記事から取った 11,000 行で、著者は各記事の履歴にあります。各行の記事の題は `resources/train/arabic_wikipedia_articles.txt` にあります。
- **`resources/train/arabic_tatoeba.tsv`**、[CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): [Tatoeba](https://tatoeba.org/) の 5,000 文です。各文の番号と著者の名前は `resources/train/arabic_tatoeba_sources.tsv` にあります。

2 つ目と 3 つ目を変更した点は、文を選び、語に切り、品詞を付け、一部を別のつづりにしたことです。切り方と品詞は、[CAMeLBERT-MSA](https://huggingface.co/CAMeL-Lab/bert-base-arabic-camelbert-msa)（Apache License 2.0）、UD Arabic-PUD の文、辞書の [Camel Morph MSA](https://github.com/CAMeL-Lab/camel_morph)（CC BY 4.0）から作ったモデルで付けました。言語モデルと辞書は、このリポジトリにはありません。[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) を参照してください。

UD Arabic-PADT は、ライセンス（CC BY-NC-SA）が商用利用を認めていないので、BAREC のツリーバンクは、テキストの権利がはっきりしないので、学習に使っていません。

`resources/eval/` のアラビア語のファイルは、UD Arabic-PUD のうち Wikipedia の 500 文で、ライセンスは CC BY-SA 3.0 です。

## アフリカーンス語の学習データ（CC BY-SA 4.0、CC BY 2.0 FR）

同梱のアフリカーンス語のモデル（`afrikaans.model`、`afrikaans_pos.model`）は、3 つのテキストで学習しています。その権利について、2027 年 1 月の時点で分かったことは次のとおりです:

- **UD Afrikaans-AfriBooms**（train split）、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 南アフリカ政府の公開文書です。ツリーバンクの README は、出典を政府の公開文書とだけ書いていて、その権利についてはほかに何も書いていません。
- **`resources/train/afrikaans_wikipedia.tsv`**、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): [アフリカーンス語版 Wikipedia](https://af.wikipedia.org/) の記事から取った 11,000 行で、著者は各記事の履歴にあります。各行の記事の題は `resources/train/afrikaans_wikipedia_articles.txt` にあります。
- **`resources/train/afrikaans_tatoeba.tsv`**、[CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): [Tatoeba](https://tatoeba.org/) の 4,781 文です。各文の番号と著者の名前は `resources/train/afrikaans_tatoeba_sources.tsv` にあります。

2 つ目と 3 つ目を変更した点は、文を選び、語に切り、品詞を付けたことです。品詞は、[AfroXLMR-base](https://huggingface.co/Davlan/afro-xlmr-base)（MIT）、UD Afrikaans-AfriBooms、SADiLaR-IV プロジェクトのアフリカーンス語のコーパスから作ったモデルで付けました。言語モデルとこのコーパスは、このリポジトリにはありません。[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) を参照してください。

[SADiLaR のコーパス](https://hdl.handle.net/20.500.12185/714)（ノースウェスト大学 CTexT、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)）には、学習指導要領、雑誌、ニュース、小説、博士論文の文があります。そのライセンスのファイルは、提供者がほかの人の権利を侵害していないことを保証すると書いていますが、文章の著者が同意したかは書いていません。そのため、品詞を付けるモデルの学習だけに使い、同梱モデルの学習には使っていません。

`resources/eval/` のアフリカーンス語のファイルは、UD Afrikaans-AfriBooms の test split から、公人でない人の私事に触れる 2 文を除いたもので、ライセンスは CC BY-SA 4.0 です。

## マラーティー語の学習データ（CC BY-SA 4.0、CC BY 2.0 FR）

同梱のマラーティー語のモデル（`marathi.model`、`marathi_pos.model`）は、4 つのテキストで学習しています。その権利について、2027 年 1 月の時点で分かったことは次のとおりです:

- **UD Marathi-CMUPAN**（train split）、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): 農業、ニュース、演劇、旅行の文章です。IIIT Hyderabad の [KCIS](https://kcis.iiit.ac.in/LT/) のツリーバンクを直したものです。元のツリーバンクは、ページで登録を求めているため、利用条件を読めませんでした。ニュースは新聞から取ったものと見られます。Universal Dependencies の版には、文章そのものの権利についての記述がありません。モデルは、この版のライセンスに基づいて学習しており、文章はこのリポジトリに入れていません。
- **UD Marathi-UFAL**（train split）、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): マラーティー語版 Wikisource の子供向けの話です。
- **`resources/train/marathi_wikipedia.tsv`**、[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/): [マラーティー語版 Wikipedia](https://mr.wikipedia.org/) の記事から取った 21,000 行で、著者は各記事の履歴にあります。各行の記事の題は `resources/train/marathi_wikipedia_articles.txt` にあります。
- **`resources/train/marathi_tatoeba.tsv`**、[CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/): [Tatoeba](https://tatoeba.org/) の 5,000 文です。各文の番号と著者の名前は `resources/train/marathi_tatoeba_sources.tsv` にあります。

3 つ目と 4 つ目を変更した点は、文を選び、語に切り、品詞を付けたことです。品詞は、[MuRIL](https://huggingface.co/google/muril-base-cased)（Apache License 2.0）と 2 つのツリーバンクから作ったモデルで付けました。言語モデルは、このリポジトリにはありません。[`resources/train/README.md`](https://github.com/mosuka/litsea/blob/main/resources/train/README.md) を参照してください。

`resources/eval/` のマラーティー語のファイルは、UD Marathi-UFAL の test split で、ライセンスは CC BY-SA 4.0 です。

## ポーランド語の学習データ（CC BY 4.0）

同梱のポーランド語のモデル（`polish.model`、`polish_pos.model`）は、ポーランド科学アカデミー計算機科学研究所の [NKJP1M-SGJP](https://zil.ipipan.waw.pl/NKJP1M-SGJP)（2026 年 3 月 1 日版）で学習しています。[ポーランド国立コーパス](http://nkjp.pl/)のうち、人手で品詞を付けた 3,889 の抜粋です。配布ページは、元のコーパスである NKJP1M のライセンスが CC BY 4.0 なので、同じ [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) で使える（"since this is the license of NKJP1M"）としています。NKJP1M の README には CC BY 3.0 とあります。

抜粋の元は、多くの著者と出版社による本、新聞、雑誌、話し言葉、ウェブの文章です。その全員がこのライセンスに同意したかは、2027 年 1 月の時点で公開されている情報からは確認できませんでした。モデルは、作成者が公開したライセンスのもとで、このコーパスを使って学習しています。文章はこのリポジトリに入れておらず、`scripts/corpus/download_nkjp.sh` が作成者のサイトから取得します。

変更した点は、品詞を UD のものに変え、空白の抜けた段落、語の中に記号のある段落、連絡先のある段落を除き、文を変えたり足したりしたことです（[ポーランド語](language-support/polish.md#加える文)を参照）。

`resources/eval/` のポーランド語のファイルは、UD Polish-PUD の Wikipedia の文で、ライセンスは CC BY-SA 4.0 です。モデルの学習には使っていません。

## ラオ語の学習データ（CC BY 4.0）

同梱のラオ語のモデル（`lao.model`、`lao_pos.model`）は、Mendeley Data（doi:10.17632/5zwym7kwn8.2）で [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) で公開されている HVULao_NLP で学習しています。その文はラオスの 7 つの政府、ニュース、各種機関のウェブサイトから集めたもので、データセットもその論文も、ウェブサイトがどんな権利を与えたかを述べていません。そのためラオ語のゴールドファイルは `resources/eval/` にありません: `scripts/corpus/download_hvulao.sh` と `scripts/corpus/corpus_hvulao.py` がデータセットから作り直します（[ラオ語](language-support/lao.md#ゴールドファイルの作り直し)を参照）。

## 古典チベット語のデータ（CC BY 4.0）

同梱の古典チベット語のモデル（`classical_tibetan.model`、`classical_tibetan_pos.model`）と、`resources/eval/` のゴールドファイル `classical_tibetan_tidc_test.tsv` は、Edward Garrett、Nathan Hill、Samyo Rode、Nikolai Solmsdorf、Sonam Wangyal による [classical-tibetan-corpus](https://github.com/tibetan-nlp/classical-tibetan-corpus) から作ったもので、このコーパスは [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) でライセンスされています。加えた変更は、CoNLL-U のファイルをタブ区切りのトークンに変換したこと、生のテキストの空白を戻したこと、タグのない語にタグ `X` を付けたことです。[古典チベット語](language-support/classical-tibetan.md)を参照してください。

## ライセンス全文

完全なライセンス文はリポジトリ内の [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE) ファイルで確認できます。
