# C

`litsea-c` は Litsea の C API です。ヘッダー（`litsea.h`）とライブラリからなり、C・C++ のプログラムと、C を呼び出せる言語から使えます。ヘッダーは C99 で、C++ からもそのまま読めます。

この API は実験的なもので、Litsea のマイナーバージョンで変わることがあります。変わるときはヘッダーの `LITSEA_ABI_VERSION` も変わるので、プログラムは起動時に `litsea_abi_version()` と比べてください。

## インストール

Litsea の各リリースの [GitHub Release](https://github.com/mosuka/litsea/releases) に、6 つのシステム向けのライブラリのアーカイブがあります。

| システム | アーカイブ |
|---------|-----------|
| Linux x86_64（glibc 2.17 以降） | `litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip` |
| Linux aarch64（glibc 2.17 以降） | `litsea-c-aarch64-unknown-linux-gnu-v0.20.0.zip` |
| macOS x86_64（13.0 以降） | `litsea-c-x86_64-apple-darwin-v0.20.0.zip` |
| macOS arm64（13.0 以降） | `litsea-c-aarch64-apple-darwin-v0.20.0.zip` |
| Windows x64 | `litsea-c-x86_64-pc-windows-msvc-v0.20.0.zip` |
| Windows arm64 | `litsea-c-aarch64-pc-windows-msvc-v0.20.0.zip` |

アーカイブには、アーカイブと同じ名前のディレクトリが入っています。Linux x86_64 では、このページの例が使う `dist/` に展開します。

```sh
curl -LO https://github.com/mosuka/litsea/releases/download/v0.20.0/litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
unzip litsea-c-x86_64-unknown-linux-gnu-v0.20.0.zip
mv litsea-c-x86_64-unknown-linux-gnu-v0.20.0 dist
```

`dist/` には次のファイルがあります。

| ファイル | 内容 |
|---------|------|
| `include/litsea.h` | ヘッダー。先頭に API の規則があります |
| `lib/liblitsea.so`、`lib/liblitsea.dylib`、`bin/litsea.dll` と `lib/litsea.dll.lib` | Linux・macOS・Windows の共有ライブラリ |
| `lib/liblitsea.a`、`lib/litsea.lib` | 静的ライブラリ |
| `lib/pkgconfig/litsea.pc` | pkg-config ファイル |
| `lib/pkgconfig/litsea-static.pc` | 静的ライブラリの pkg-config ファイル。Linux と macOS のアーカイブにあります（[静的ライブラリのリンク](#静的ライブラリのリンク)） |

pkg-config ファイルは自分のディレクトリからライブラリを探すので、`dist/` は移動できます。

### ソースから

ほかのシステムでは、ライブラリをソースからビルドします。Rust ツールチェーン（1.87 以降）と [cargo-c](https://github.com/lu-zero/cargo-c) 0.10.28 以降が必要です。リポジトリのチェックアウトで次を実行します。

```sh
cargo install --locked cargo-c
cargo cinstall --release -p litsea-c --target-dir target/capi --prefix "$PWD/dist" --libdir lib
```

`dist/` には同じファイルができます。ただし `litsea-static.pc` はなく、pkg-config ファイルはビルドしたディレクトリを指します。

## モデルの入手

ライブラリにモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリからダウンロードし、そのパスを渡してください（[事前学習済みモデル](../pre-trained-models.md)を参照）。モデルの種別はファイルから判定するので、フラグは不要です。読み込んだモデルの種別は `litsea_segmenter_has_pos` で分かります。

## 分割と品詞タグ付け

`litsea-c/examples/segment.c` はテキストを分割し、モデルがタグ付けに対応していればトークンに品詞を付けます。

```c
/* Segments a text with a model and, when the model is one for tagging, tags
 * its tokens.
 *
 *     segment <language> <model> <text>
 *
 * Prints a token per line: where it is in the text, in bytes, the token and
 * its tag. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    LitseaLanguage language = 0;
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaTokens tokens = {NULL, 0};
    const uint8_t *text = NULL;
    size_t i = 0;

    if (argc != 4) {
        fprintf(stderr, "usage: segment <language> <model> <text>\n");
        return 2;
    }
    if (litsea_abi_version() != LITSEA_ABI_VERSION) {
        fprintf(stderr, "the library and the header do not belong together\n");
        return 1;
    }

    status = litsea_language_parse((const uint8_t *)argv[1], strlen(argv[1]), &language, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the language", status, error);
    }
    status = litsea_segmenter_from_path(language, (const uint8_t *)argv[2], strlen(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }

    text = (const uint8_t *)argv[3];
    if (litsea_segmenter_has_pos(segmenter)) {
        status = litsea_segmenter_segment_with_pos(segmenter, text, strlen(argv[3]), &result, &error);
    } else {
        status = litsea_segmenter_segment(segmenter, text, strlen(argv[3]), &result, &error);
    }
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }

    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        const LitseaToken *token = &tokens.ptr[i];
        const char *tag = litsea_upos_name(token->pos);
        printf("%lu-%lu\t%.*s\t%s\n", (unsigned long)token->byte_start,
               (unsigned long)token->byte_end, (int)token->surface.len,
               (const char *)token->surface.ptr, tag != NULL ? tag : "-");
    }
    litsea_result_free(result);
    return 0;
}
```

ライブラリが `dist/` にある場合は、次のように使います。

```sh
export PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig"
cc -o segment litsea-c/examples/segment.c $(pkg-config --cflags --libs litsea)
LD_LIBRARY_PATH="$PWD/dist/lib" ./segment japanese models/japanese_pos.model "これはテストです。"
```

```text
0-6	これ	PRON
6-9	は	ADP
9-18	テスト	NOUN
18-24	です	AUX
24-27	。	PUNCT
```

macOS では環境変数が `DYLD_LIBRARY_PATH` になります。

オフセットは、渡したテキストの**バイト**位置です。トークンはテキストを隙間なく覆います。空白で区切る言語では空白も 1 つのトークンになるので、トークンをつなぐと必ず元の入力に戻ります。

`litsea_segmenter_segment_batch` と `litsea_segmenter_segment_with_pos_batch` は、`LitseaStr` の配列を受け取り、全テキスト分の結果を 1 つ返します。テキストの数は `litsea_result_len`、各テキストのトークンは `litsea_result_tokens` で読みます。

## ユーザー辞書

`LitseaUserDictionary` に登録した語は、現れた場所で 1 つのトークンになります。セグメンタは作成時に辞書を受け取り、そのコピーを持ちます。

```c
LitseaUserDictionary *dictionary = NULL;
LitseaSegmenter *segmenter = NULL;

litsea_user_dictionary_new(&dictionary, NULL);
litsea_user_dictionary_add(dictionary, (const uint8_t *)word, strlen(word), NULL);
litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, (const uint8_t *)model, strlen(model),
                           dictionary, &segmenter, NULL);
litsea_user_dictionary_free(dictionary);
/* With the word 雪だるま and japanese.model, 雪だるまを作る is 雪だるま / を / 作る.
 * Without it: 雪 / だる / ま / を / 作る. */
```

`litsea_user_dictionary_add_with_pos` は、`litsea_segmenter_segment_with_pos` がその語に付けるタグも固定します。`litsea_user_dictionary_set_gate` は flip ratio（`0.0`〜`1.0`）を設定し、モデルの margin が十分小さい場所にだけ語を適用します。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## 学習

`litsea-c/examples/train.c` は、コーパスからモデルを学習して、そのモデルで分割します。

```c
/* Trains a Japanese segmentation model from a corpus, which has a sentence
 * per line with a space between the words, and segments a text with it.
 *
 *     train <corpus> <model>
 *
 * Writes the file <model>. Prints the tokens of the text, one per line. */

#include <stdio.h>
#include <string.h>

#include "litsea.h"

/* A C string as the two arguments a function takes for text. */
#define TEXT_ARG(string) (const uint8_t *)(string), strlen(string)

/* Prints the error of a call that failed, and frees it. */
static int fail(const char *what, LitseaStatus status, LitseaError *error) {
    LitseaStr message = litsea_error_message(error);
    fprintf(stderr, "%s: %s: %.*s\n", what, litsea_status_name(status), (int)message.len,
            message.ptr != NULL ? (const char *)message.ptr : "");
    litsea_error_free(error);
    return 1;
}

int main(int argc, char **argv) {
    /* "これはテストです。", in UTF-8. */
    const char *text = "\xe3\x81\x93\xe3\x82\x8c\xe3\x81\xaf\xe3\x83\x86\xe3\x82\xb9\xe3\x83\x88"
                       "\xe3\x81\xa7\xe3\x81\x99\xe3\x80\x82";
    LitseaSegmenter *segmenter = NULL;
    LitseaResult *result = NULL;
    LitseaError *error = NULL;
    LitseaStatus status = LITSEA_STATUS_OK;
    LitseaMulticlassMetrics *metrics = NULL;
    LitseaStr corpus = {NULL, 0};
    LitseaTokens tokens = {NULL, 0};
    size_t i = 0;

    if (argc != 3) {
        fprintf(stderr, "usage: train <corpus> <model>\n");
        return 2;
    }

    /* The model, from one corpus, with the default options. */
    corpus.ptr = (const uint8_t *)argv[1];
    corpus.len = strlen(argv[1]);
    status = litsea_train_segmentation(LITSEA_LANGUAGE_JAPANESE, &corpus, 1, TEXT_ARG(argv[2]),
                                       NULL, NULL, &metrics, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the training", status, error);
    }
    fprintf(stderr, "accuracy: %.2f%%\n", litsea_multiclass_metrics_scores(metrics).accuracy);
    litsea_multiclass_metrics_free(metrics);

    /* A text. */
    status = litsea_segmenter_from_path(LITSEA_LANGUAGE_JAPANESE, TEXT_ARG(argv[2]), NULL,
                                        &segmenter, &error);
    if (status != LITSEA_STATUS_OK) {
        return fail("the model", status, error);
    }
    status = litsea_segmenter_segment(segmenter, TEXT_ARG(text), &result, &error);
    litsea_segmenter_free(segmenter);
    if (status != LITSEA_STATUS_OK) {
        return fail("the text", status, error);
    }
    tokens = litsea_result_tokens(result, 0);
    for (i = 0; i < tokens.len; i++) {
        printf("%.*s\n", (int)tokens.ptr[i].surface.len, (const char *)tokens.ptr[i].surface.ptr);
    }
    litsea_result_free(result);
    return 0;
}
```

学習の関数は 3 つあります。どれも、渡したコーパス（複数可）を読み、完成したモデルを書き出します。

| 関数 | 学習するモデル | オプションと既定値 |
|------|----------------|--------------------|
| `litsea_train_segmentation` | 分割モデル。同梱のモデルと同じ方法 | `LitseaSegmentationOptions`: `epochs`（10）、`prune`（0。すべての特徴量を残す）、`tag_free`（`false`） |
| `litsea_train_pos` | 分割と品詞タグ付けを行うモデル。コーパスの全単語に UPOS タグが必要 | `LitseaPosOptions`: `epochs`（10）、`feature_set`（`LITSEA_FEATURE_SET_FAST`）、`dominance`（0.99） |
| `litsea_train_adaboost` | 数キロバイトの分割モデル。ブースティングで学習する | `LitseaAdaBoostOptions`: `iterations`（100）、`threshold`（0.01）、`tag_free`（`false`）。`base_model` は、続きから学習するモデル |

オプションに `NULL` を渡すと既定値になります。一部だけ変えるときは、`litsea_segmentation_options_default()` などで既定値を取り、必要なところを書き換えてください。`format` の既定値はどれも `LITSEA_CORPUS_FORMAT_AUTO` で、単語の区切りが空白かタブかをファイルごとに読み取ります。

オプションは [`litsea train`](../litsea-cli/train.md) と同じもので、コーパスとオプションが同じなら同じモデルができます。選び方は[モデルの学習](../training-guide/training-models.md)を参照してください。

学習は、呼び出したスレッドで動きます。途中で止めるには `LitseaCancelToken` を渡し、別のスレッドから `litsea_cancel_token_cancel` を呼びます。キャンセルはエラーでは**ありません**。学習は次のチェックポイントで止まり、そこまでのモデルを書き出して指標を返します。例外は、何も学習しないうちにキャンセルした場合です。書き出すモデルがないので、`LITSEA_STATUS_RUNTIME` を返します。ライブラリがシグナルハンドラを登録することはありません。

## API の規則

- **オブジェクト**は、ポインターの先の不透明な構造体です。`out` 引数にポインターを格納する関数がオブジェクトを作り、呼び出し側が `litsea_<型>_free` で解放します。`NULL` の解放は何もしません。
- **エラー**: 失敗しうる関数は `LitseaStatus` を返し、最後の引数に `LitseaError **error` を取ります。失敗したときに `error` が `NULL` でなければ、そこにエラーオブジェクトを格納します。これは呼び出し側が `litsea_error_free` で解放します。`out` 引数は元の値のままです。
- **テキスト**は、UTF-8 のポインターと長さで渡します。末尾の NUL は不要です。パスも同じです。返すテキストは `LitseaStr` で、読み出し元のオブジェクトを解放するまで有効です。末尾に NUL は付きません。
- **スレッド**: どのオブジェクトも、どのスレッドから使っても解放しても構いません。`const` ポインターを取る関数は、同じオブジェクトに対して同時に呼べるので、1 つのセグメンタを全スレッドで共有できます。それ以外の関数と解放は、呼び出し側で排他してください。
- **panic** はライブラリの外に出ません。関数は `LITSEA_STATUS_PANIC` を返します。

| 状態 | 返る場合 |
|------|---------|
| `LITSEA_STATUS_OK` | 成功（0） |
| `LITSEA_STATUS_INVALID_ARGUMENT` | 許されない `NULL`、UTF-8 でないテキスト、未知の言語・タグ・特徴量セット、`0.0`〜`1.0` の範囲外の gate、学習に使えないオプションやコーパス |
| `LITSEA_STATUS_MODEL` | ダウンロードに失敗した、またはファイルが旧形式の joint POS モデル |
| `LITSEA_STATUS_IO` | ファイルを読み書きできない |
| `LITSEA_STATUS_PARSE` | モデルまたはコーパスの形式が不正 |
| `LITSEA_STATUS_UNSUPPORTED` | このビルドでは使えないスキームまたは操作 |
| `LITSEA_STATUS_POS_UNAVAILABLE` | 分割専用モデルで品詞タグ付けを要求した |
| `LITSEA_STATUS_RUNTIME` | 上のどれにも当てはまらない失敗。何も学習しないうちにキャンセルした学習など |
| `LITSEA_STATUS_PANIC` | ライブラリの不具合 |

## API

各関数と型の説明は [`litsea.h`](https://github.com/mosuka/litsea/blob/main/litsea-c/include/litsea.h) のコメントにあります。

| 関数 | 内容 |
|------|------|
| `litsea_version`、`litsea_abi_version` | Litsea のバージョンと、バイナリインターフェースのバージョン |
| `litsea_status_name`、`litsea_error_status`、`litsea_error_message`、`litsea_error_free` | エラー |
| `litsea_language_count`、`_name`、`_parse` | 言語。番号（`LITSEA_LANGUAGE_JAPANESE`）と、名前またはコード |
| `litsea_upos_name`、`_parse` | 17 種の UPOS タグ。番号（`LITSEA_UPOS_NOUN`）と名前 |
| `litsea_user_dictionary_new`、`_add`、`_add_with_pos`、`_set_gate`、`_free` | ユーザー辞書 |
| `litsea_segmenter_from_path`、`_from_bytes`、`_from_uri`、`_language`、`_has_pos`、`_free` | セグメンタ。パス、バイト列、または URI（パス・`file://`・`http(s)://`）から作る |
| `litsea_segmenter_segment`、`_segment_with_pos`、`_segment_batch`、`_segment_with_pos_batch` | 分割と品詞タグ付け |
| `litsea_result_len`、`_tokens`、`_free` | 各テキストのトークン |
| `litsea_train_segmentation`、`_pos`、`_adaboost` | 学習 |
| `litsea_segmentation_options_default`、`litsea_pos_options_default`、`litsea_adaboost_options_default` | 学習のオプションの既定値 |
| `litsea_feature_set_name`、`_parse` | 品詞モデルの特徴量セット |
| `litsea_multiclass_metrics_scores`、`_classes`、`_free` | 学習の指標。`litsea_train_adaboost` の指標は、ただの構造体 |
| `litsea_cancel_token_new`、`_cancel`、`_reset`、`_is_cancelled`、`_free` | キャンセル |

## 静的ライブラリのリンク

共有ライブラリと静的ライブラリが同じディレクトリにあると、`litsea.pc` ではリンカーが共有ライブラリを選びます。Linux と macOS では、`litsea-static.pc` を使います。このファイルは `liblitsea.a` をパスで指定し、必要なシステムライブラリも含みます。

```sh
cc -o segment litsea-c/examples/segment.c $(pkg-config --cflags --libs litsea-static)
./segment japanese models/japanese.model "これはテストです。"
```

リリースのアーカイブには `litsea-static.pc` が入っています。ソースからビルドしたときは、`scripts/write_litsea_static_pc.sh dist` が `litsea.pc` の隣に書き出します。

## 開発

```sh
make setup-litsea-c-tools    # Makefile が固定するバージョンの cbindgen と cargo-c
make header-litsea-c         # 関数を変えた後に include/litsea.h を作り直す
make check-header-litsea-c   # ヘッダーが最新かを確かめる
make test-litsea-c           # cargo test と C テスト（CMake 3.22 以降が必要）
make lint-litsea-c           # clippy
```

C テストは、cargo-c がインストールした状態のライブラリに対して、共有ライブラリと静的ライブラリで 1 回ずつ動きます。Linux では AddressSanitizer と UndefinedBehaviorSanitizer を付けてもう一度動きます。関数を追加したら `abi/symbols.txt` にも書きます。テストはこの一覧を、ソース・ヘッダー・（Linux では）共有ライブラリのシンボルと照合します。
