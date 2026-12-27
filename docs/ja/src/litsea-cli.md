# CLIリファレンス概要

`litsea` CLIは、単語分割、モデル学習、テキスト処理のためのコマンドを提供します。

CLI バイナリはライブラリの `remote_model` フィーチャーを有効にしてビルドされているため、`http(s)://` のモデル URI を追加設定なしでそのまま利用できます。一方、`litsea` ライブラリ自体はデフォルトフィーチャーにリモート読み込みを含みません。

## 使い方

```sh
litsea <COMMAND> [OPTIONS] [ARGS]
```

## コマンド一覧

| Command | Description |
|---------|------------|
| [`train`](litsea-cli/train.md) | コーパスからモデルを学習 |
| [`segment`](litsea-cli/segment.md) | 学習済みモデルを使用してテキストを単語に分割 |
| [`evaluate`](litsea-cli/evaluate.md) | held-out のゴールドコーパスに対してモデルを評価 |
| [`model`](litsea-cli/model.md) | モデルファイルの中身の表示、モデルの剪定 |

## グローバルオプション

| Option | Description |
|--------|------------|
| `-h`, `--help` | ヘルプ情報を表示 |
| `-V`, `--version` | バージョン番号を表示 |

## 終了ステータス

| Status | Meaning |
|--------|---------|
| `0` | 成功。`--help`、`--version`、`segment` の出力中に後段がパイプを早期に閉じた場合も含みます |
| `1` | 実行中にコマンドが失敗しました。メッセージは `Error: <message>` の形で stderr に出力されます（例: モデルファイルがない、Litsea 0.20 以前のモデル、`--user-words` のファイルが不正、`--user-words-gate` が `0.0..=1.0` の範囲外、壊れた行のあるコーパス、`segment --format tsv` で途中にタブを含む入力行） |
| `2` | 引数を解析できませんでした（例: 未知のオプション、未対応の `--language`、`--language` のない `train`、`--threads 0`、`--user-words` なしの `--user-words-gate`）。パーサーがエラーを stderr に出力します |

## 一般的なワークフロー

```mermaid
flowchart LR
    A["1. scripts/download_udtreebank.sh"] --> B["2. scripts/corpus_udtreebank.sh"]
    B --> C["3. litsea train"]
    C --> D["4. litsea evaluate"]
    D --> E["5. litsea segment"]
```

1. UD ツリーバンクをダウンロードする: `conllu_file=$(bash scripts/download_udtreebank.sh -l ja -o /tmp)`
2. コーパスに変換する: `bash scripts/corpus_udtreebank.sh -p "$conllu_file" corpus.txt`
3. モデルを学習する: `litsea train -l japanese --epochs 50 corpus.txt my.model`
4. 学習に使っていないテキストで採点する: `litsea evaluate my.model gold.txt`
5. テキストを分割する: `echo "text" | litsea segment my.model`

品詞も付けるモデルでは、手順 3 に `--pos` を付けます。手順 4 は、`corpus_udtreebank.sh -p` が
付けるようなタグが正解のコーパスにあればタグも採点し、手順 5 はタグも出力します。アーキテクチャは
[二段構成タグ付け](algorithm/two-stage-tagging.md)を、各手順の詳細は
[トレーニングガイド](training-guide.md)を参照してください。
