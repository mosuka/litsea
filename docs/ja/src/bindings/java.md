# Java

`litsea-java` は、`litsea-binding-core` を JNI で呼び出す Java のライブラリです（`litsea-java/src/*.rs`）。**Java 21 以降**が必要です。[C API](c.md) は経由しません。JNI を使わずに C API を呼び出すには Java 22 以降が必要になるためです。Android アプリ向けには、同じソースから作る [`litsea-android`](android.md) があります。

実験的なもので、Litsea のマイナーバージョンで変わることがあります。

## インストール

ライブラリは jar の `io.github.mosuka:litsea` で、Maven Central にあります。対応する各システムのネイティブライブラリを `io/github/mosuka/litsea/native/<os>-<arch>/` に含みます。システムは `linux-x86_64`、`linux-aarch64`、`macos-x86_64`、`macos-aarch64`、`windows-x86_64`、`windows-aarch64` です。プロジェクトには次のように追加します。

```xml
<dependency>
  <groupId>io.github.mosuka</groupId>
  <artifactId>litsea</artifactId>
  <version>0.20.0</version>
</dependency>
```

jar はそのままクラスパスに指定できます。実行時に必要な依存はありません。

ライブラリのクラスを初めて使うとき、プラットフォームのネイティブライブラリを jar から `java.io.tmpdir` の下（システムプロパティ `io.github.mosuka.litsea.library.dir` で変えられます）の SHA-256 の名前のディレクトリにコピーし、そこから読み込みます。システムプロパティ `io.github.mosuka.litsea.library.file` か環境変数 `LITSEA_JAVA_LIBRARY_FILE` にファイルを指定すると、代わりにそのライブラリ（musl 向けにビルドしたものなど）を読み込みます。

Java 24 以降の JVM は、native access を有効にせずにライブラリを読み込むと警告を出します。プログラムは `--enable-native-access=ALL-UNNAMED` を付けて実行してください。jar をモジュールパスに置く場合は `--enable-native-access=io.github.mosuka.litsea` です。

### ソースから

リポジトリのチェックアウトで jar を作ることもできます。Rust ツールチェーン（1.87 以降）と Java 21 以降が必要です（Maven は `litsea-java` の Maven Wrapper が取得します）。Linux x86_64 では次のとおりです。

```sh
cargo build --release -p litsea-java
mkdir -p native/linux-x86_64
cp target/release/liblitsea_java.so native/linux-x86_64/
cd litsea-java
./mvnw install -DskipTests -Dlitsea.native.dir="$PWD/../native"
```

ライブラリは、macOS（arm64）では `target/release/liblitsea_java.dylib` を `native/macos-aarch64/` に、Windows（x64）では `target/release/litsea_java.dll` を `native/windows-x86_64/` に置きます。`install` は jar をローカルの Maven リポジトリに入れるので、プロジェクトには上と同じように追加します。jar は `litsea-java/target/litsea-0.20.0.jar` にもあります。

## モデルの入手

jar にモデルは含まれません。[`models/`](https://github.com/mosuka/litsea/tree/main/models) ディレクトリからダウンロードし、そのパスを渡してください（[事前学習済みモデル](../pre-trained-models.md)を参照）。モデルの種別はファイルから判定するので、フラグは不要です。読み込んだモデルの種別は `hasPos()` で分かります。

## 分割と品詞タグ付け

`litsea-java/examples/segment/Segment.java` はテキストを分割し、モデルがタグ付けに対応していればトークンに品詞を付けます。

```java
// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//     java --enable-native-access=ALL-UNNAMED Segment <language> <model> [<text>]
//
// Prints a token per line: where it is in the string, the token and its tag.

import io.github.mosuka.litsea.Language;
import io.github.mosuka.litsea.LitseaException;
import io.github.mosuka.litsea.Segmenter;
import io.github.mosuka.litsea.Token;
import io.github.mosuka.litsea.Upos;
import java.nio.file.Path;
import java.util.List;

public final class Segment {
  public static void main(String[] args) {
    if (args.length < 2 || args.length > 3) {
      System.err.println("usage: Segment <language> <model> [<text>]");
      System.exit(2);
    }
    String text = args.length > 2 ? args[2] : "これはテストです。";

    // try-with-resources closes the segmenter, which frees the memory of the
    // library.
    try (Segmenter segmenter = Segmenter.open(Language.parse(args[0]), Path.of(args[1]))) {
      // The tokens are Java values: there is nothing to free after them.
      List<Token> tokens =
          segmenter.hasPos() ? segmenter.segmentWithPos(text) : segmenter.segmentTokens(text);
      for (Token token : tokens) {
        Upos pos = token.pos();
        String tag = pos == null ? "-" : pos.name();
        System.out.println(token.start() + "-" + token.end() + "\t" + token.surface() + "\t" + tag);
      }
    } catch (LitseaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }
}
```

Maven Central の jar を使い、リポジトリのルートで次を実行します（ソースからビルドしたときは `litsea-java/target/litsea-0.20.0.jar` を使います）。

```sh
curl -LO https://repo1.maven.org/maven2/io/github/mosuka/litsea/0.20.0/litsea-0.20.0.jar
javac -cp litsea-0.20.0.jar -d target/example litsea-java/examples/segment/Segment.java
java --enable-native-access=ALL-UNNAMED -cp "litsea-0.20.0.jar:target/example" Segment japanese models/japanese_pos.model "これはテストです。"
```

```text
0-2	これ	PRON
2-3	は	ADP
3-6	テスト	NOUN
6-8	です	AUX
8-9	。	PUNCT
```

`Token` は、表層形（`surface()`）、タグ（`pos()`。タグ付けしないときは `null`）、2 種類の範囲を持ちます。`start()` と `end()` は文字列のインデックス（UTF-16 のコード単位）で、`text.substring(token.start(), token.end())` で切り出せます。`byteStart()` と `byteEnd()` は UTF-8 でのオフセットです。基本多言語面の外の文字は、2 コード単位・4 バイトになります。

```java
try (Segmenter segmenter =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"))) {
  for (Token token : segmenter.segmentTokens("𠮷野家で食べた")) {
    System.out.println(
        token.surface()
            + "\t"
            + token.start()
            + "-"
            + token.end()
            + "\t"
            + token.byteStart()
            + "-"
            + token.byteEnd());
  }
}
```

```text
𠮷	0-2	0-4
野家	2-4	4-10
で	4-5	10-13
食べ	5-7	13-19
た	7-8	19-22
```

トークンはテキストを隙間なく覆います。空白で区切る言語では空白も 1 つのトークンになるので、トークンをつなげると常に入力に戻ります。

| メソッド | 返す値 |
|---------|-------|
| `segment(text)` | 単語（`List<String>`） |
| `segmentTokens(text)` | 単語とオフセット（`List<Token>`。タグなし） |
| `segmentWithPos(text)` | 単語とオフセットとタグ |
| `segmentBatch(texts)`、`segmentWithPosBatch(texts)` | 複数のテキストを 1 回の呼び出しで処理した結果 |

`Segmenter.fromBytes` はモデルのバイト列から、`Segmenter.fromUri` はパス・`file://` パス・`http(s)://` URL からモデルを読み込みます。`Language.parse` は、CLI と同じく言語の名前かコード（`japanese`、`ja`）から言語を読みます。

## ユーザー辞書

1 つのトークンにしたい語は、モデルを読み込むメソッドのオプションで渡します。

```java
SegmenterOptions options =
    SegmenterOptions.builder().userWords(List.of("雪だるま", "新幹線")).build();
try (Segmenter segmenter =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese.model"), options)) {
  System.out.println(String.join(" / ", segmenter.segment("雪だるまを作る")));
}
```

```text
雪だるま / を / 作る
```

語を渡さなければ `雪 / だる / ま / を / 作る` です。`userWordTags` は、`segmentWithPos` がその語に付けるタグも固定します。

```java
SegmenterOptions options =
    SegmenterOptions.builder().userWordTags(Map.of("チャットGPT", Upos.PROPN)).build();
```

`userWordsGate` は flip ratio（`0.0`〜`1.0`）を設定し、モデルの margin が十分小さい場所にだけ語を適用します。意味論の全体は [Segmenter](../litsea/segmenter.md#ユーザー辞書) を参照してください。

## 学習

`Trainer.trainSegmentation` はコーパスを読み、完成したモデルを書き出して、コーパスへの当てはまりの指標を返します。

```java
MulticlassMetrics metrics = Trainer.trainSegmentation(Language.JAPANESE, corpus, model);
System.out.printf(Locale.ROOT, "Accuracy: %.2f%%%n", metrics.accuracy());
```

学習のメソッドは 3 つあり、どれも `Trainer` の静的メソッドです。

| メソッド | 学習するモデル | オプションと既定値 |
|----------|----------------|--------------------|
| `trainSegmentation` | 分割モデル。同梱のモデルと同じ方法 | `SegmentationTrainingOptions`: `epochs`（10）、`tagFree`（`false`）、`prune`（0。すべての特徴量を残す） |
| `trainPos` | 分割と品詞タグ付けを行うモデル。コーパスの全単語に UPOS タグが必要 | `PosTrainingOptions`: `epochs`（10）、`featureSet`（`FeatureSet.FAST`）、`dominance`（0.99） |
| `trainAdaBoost` | 数キロバイトの分割モデル。ブースティングで学習する | `AdaBoostTrainingOptions`: `iterations`（100）、`threshold`（0.01）、`tagFree`（`false`）、続きから学習するモデルのパスか URL を渡す `baseModel` |

オプションは builder で作ります。

```java
PosTrainingOptions options =
    PosTrainingOptions.builder().epochs(20).featureSet(FeatureSet.FULL).build();
TwoStageMetrics metrics = Trainer.trainPos(Language.JAPANESE, corpus, model, options);
```

どのメソッドも、単語の区切りが空白かタブかをコーパスごとに読み取ります。オプションの `format` で指定することもできます。コーパスが複数あるときは `List<Path>` で渡します。この形のメソッドは、オプションと `CancelToken` も受け取ります。

オプションは [`litsea train`](../litsea-cli/train.md) と同じもので、コーパスとオプションが同じなら同じモデルができます。選び方は[モデルの学習](../training-guide/training-models.md)を参照してください。

### 学習を止める

学習は呼び出したスレッドをブロックし、ほかのスレッドから `CancelToken` を取り消すと止まります。

```java
// When another thread calls cancel.cancel(), the training stops,
// and the model is written as far as it was trained.
MulticlassMetrics metrics =
    Trainer.trainSegmentation(
        Language.JAPANESE, List.of(corpus), model, options, cancel);
if (cancel.isCancelled()) {
  System.out.println("The training was cut short.");
}
```

途中で止めることは例外では**ありません**。学習は次のチェックポイントで止まり、そこまでのモデルを書き出して指標を返します。途中で止まったことはトークンで分かります。例外を投げるのは、何も学習しないうちに取り消した場合だけです。書き出すモデルがないので、種別が `RUNTIME` の `LitseaException` になります。`reset()` でトークンを再び使えるようになります。時間の上限には、`cancel()` を呼ぶ `ScheduledExecutorService` を使います。

## エラー

ライブラリの失敗は非検査例外の `LitseaException` で、何が失敗したかは `kind()` で分かります。

```java
try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, Path.of("no/such.model"))) {
  segmenter.segment("これはテストです。");
} catch (LitseaException e) {
  System.out.println(e.kind());
}
```

| `LitseaException.Kind` | 投げる場合 |
|------------------------|-----------|
| `INVALID_ARGUMENT` | 未知の言語・タグ、`0.0`〜`1.0` の範囲外の gate、学習に使えないコーパスやオプション |
| `MODEL` | ダウンロードに失敗した、またはファイルが旧形式の joint POS モデル |
| `IO` | ファイルを読み書きできない |
| `PARSE` | モデルまたはコーパスの形式が不正 |
| `UNSUPPORTED` | このビルドのライブラリでは使えない操作 |
| `POS_UNAVAILABLE` | 分割専用モデルで品詞タグ付けを要求した |
| `RUNTIME` | 上のどれにも当てはまらない失敗 |
| `PANIC` | ライブラリの不具合 |

引数は Java の例外で検査します。null には `NullPointerException`、対にならないサロゲートを含む文字列（UTF-8 にできない）には `IllegalArgumentException` を投げます。close したオブジェクトの呼び出しは `IllegalStateException` を投げます。ネイティブライブラリを読み込めない場合や、jar と版が違う場合は、理由を述べた `UnsatisfiedLinkError` になります。

## 寿命とスレッド

`Segmenter` と `CancelToken` は、ガベージコレクターから見えないメモリを持つので、使い終わったら `close()`（try-with-resources）してください。参照されなくなったものも、`Cleaner` が解放します。ほかのスレッドが使っている間に `close()` しても構いません。実行中の呼び出しは最後まで動き、最後の 1 つが終わると解放されます。

1 つの `Segmenter` を複数のスレッドから同時に使えます。呼び出しは並列に動き、互いに待ちません。学習も、書き出すモデルのファイルが別なら同時に動かせます。

## 開発

```sh
make test-litsea-java        # Rust のテスト、Java のテスト、パッケージの確認
make lint-litsea-java        # clippy と Spotless（google-java-format）
make format-litsea-java      # Spotless
make check-docs-litsea-java  # Javadoc（警告をエラーとして扱う）
```

`src/main/java` は [`litsea-android`](android.md) もコンパイルするので、Java 17 と、Android の API レベル 26 にあるものだけを使います。`src/desktop/java` には、Android が独自のものを持つ 2 つのクラス（`NativeLibrary` と `Cleaners`）があります。

ビルドでは、`javac` の警告をエラーとして扱います。テストは、feature `test-hooks` を付けてビルドしたライブラリに対して `-Xcheck:jni` の下で動かし、その後、独立したプロジェクトに jar を追加して例を実行します。ライブラリが登録するメソッドを `Native` が宣言していなければ読み込みが失敗し、`Native` の `native` メソッドをライブラリが登録していなければテストが失敗します。
