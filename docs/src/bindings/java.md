# Java

`litsea-java` is a Java library over `litsea-binding-core`, which it calls through JNI (`litsea-java/src/*.rs`). It requires **Java 21 or later**. It does not go through the [C API](c.md): calling one without JNI needs Java 22 or later. For Android apps there is [`litsea-android`](android.md), built from the same sources.

The binding is experimental: it can change in a minor version of Litsea.

## Installation

The library is the jar `io.github.mosuka:litsea`, on Maven Central. It holds the native library of each system it supports, in `io/github/mosuka/litsea/native/<os>-<arch>/`: `linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64`, `windows-x86_64` and `windows-aarch64`. A project adds it:

```xml
<dependency>
  <groupId>io.github.mosuka</groupId>
  <artifactId>litsea</artifactId>
  <version>0.20.0</version>
</dependency>
```

A class path takes the jar as it is: it has no dependency to run.

When a class of the library is first used, the native library of the platform is copied out of the jar to a directory named after its SHA-256, under `java.io.tmpdir` (the system property `io.github.mosuka.litsea.library.dir` names another), and loaded from there. The system property `io.github.mosuka.litsea.library.file` and the environment variable `LITSEA_JAVA_LIBRARY_FILE` name a file of the library to load instead, such as one built for musl.

From Java 24, the JVM warns when a library is loaded without the native access enabled: run the program with `--enable-native-access=ALL-UNNAMED`, or `--enable-native-access=io.github.mosuka.litsea` when the jar is on the module path.

### From the sources

To make the jar in a checkout of the repository, with a Rust toolchain (1.87 or later) and Java 21 or later (the Maven Wrapper of `litsea-java` fetches Maven); on Linux x86_64:

```sh
cargo build --release -p litsea-java
mkdir -p native/linux-x86_64
cp target/release/liblitsea_java.so native/linux-x86_64/
cd litsea-java
./mvnw install -DskipTests -Dlitsea.native.dir="$PWD/../native"
```

The library is `target/release/liblitsea_java.dylib` in `native/macos-aarch64/` on macOS (arm64), and `target/release/litsea_java.dll` in `native/windows-x86_64/` on Windows (x64). `install` puts the jar in the local Maven repository, from which a project adds it as above. The jar is also `litsea-java/target/litsea-0.20.0.jar`.

## Getting a model

The jar contains no models. Download one from the [`models/`](https://github.com/mosuka/litsea/tree/main/models) directory and pass its path — see [Pre-trained Models](../pre-trained-models.md). The model identifies its own kind, so `hasPos()` reports what was loaded and no flag is needed.

## Segmentation and POS tagging

`litsea-java/examples/segment/Segment.java` segments a text, and tags its tokens when the model is one for tagging:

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

With the jar of Maven Central, from the root of the repository (or with `litsea-java/target/litsea-0.20.0.jar`, after a build from the sources):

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

A `Token` has its `surface()`, its tag (`pos()`, `null` without tagging) and two ranges: `start()` and `end()` are indexes of the string (UTF-16 code units), as `text.substring(token.start(), token.end())` takes, and `byteStart()` and `byteEnd()` are offsets in its UTF-8. A character outside the Basic Multilingual Plane takes two code units and four bytes:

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

The tokens cover the text without gaps, and for space-delimited languages the whitespace is a token of its own, so the tokens always reconstruct the input.

| Method | What it returns |
|--------|-----------------|
| `segment(text)` | The words: `List<String>` |
| `segmentTokens(text)` | The words with their offsets: `List<Token>`, without tags |
| `segmentWithPos(text)` | The words with their offsets and tags |
| `segmentBatch(texts)`, `segmentWithPosBatch(texts)` | The same for several texts in one call |

`Segmenter.fromBytes` loads a model from its bytes, and `Segmenter.fromUri` from a path, a `file://` path or an `http(s)://` URL. `Language.parse` reads a language from its name or its code (`japanese`, `ja`), as the CLI does.

## User dictionary

Words that are to be single tokens are options of the methods that load a model:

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

Without the words the text is `雪 / だる / ま / を / 作る`. `userWordTags` also fixes the tag `segmentWithPos` gives a word:

```java
SegmenterOptions options =
    SegmenterOptions.builder().userWordTags(Map.of("チャットGPT", Upos.PROPN)).build();
```

`userWordsGate` sets a flip ratio in `0.0`–`1.0`, which applies a word only where the model's margin against it is small enough. See [Segmenter](../litsea/segmenter.md#user-dictionary) for the full semantics.

## Training

`Trainer.trainSegmentation` reads a corpus, writes a finished model, and returns how well it fits the corpus:

```java
MulticlassMetrics metrics = Trainer.trainSegmentation(Language.JAPANESE, corpus, model);
System.out.printf(Locale.ROOT, "Accuracy: %.2f%%%n", metrics.accuracy());
```

There are three trainings, all static methods of `Trainer`:

| Method | Trains | Options and their defaults |
|--------|--------|----------------------------|
| `trainSegmentation` | A segmentation model, as the bundled ones | `SegmentationTrainingOptions`: `epochs` (10), `tagFree` (`false`), `prune` (0, which keeps every feature) |
| `trainPos` | A model that segments and tags. Every word of the corpora needs a UPOS tag | `PosTrainingOptions`: `epochs` (10), `featureSet` (`FeatureSet.FAST`), `dominance` (0.99) |
| `trainAdaBoost` | A segmentation model of a few kilobytes, by boosting | `AdaBoostTrainingOptions`: `iterations` (100), `threshold` (0.01), `tagFree` (`false`), `baseModel` for the path or URL of a model to go on from |

A builder makes the options:

```java
PosTrainingOptions options =
    PosTrainingOptions.builder().epochs(20).featureSet(FeatureSet.FULL).build();
TwoStageMetrics metrics = Trainer.trainPos(Language.JAPANESE, corpus, model, options);
```

All three read from each corpus whether spaces or tabs separate its words; the option `format` says it instead. Each method also takes a `List<Path>` of corpora, with the options and a `CancelToken`.

The options are those of [`litsea train`](../litsea-cli/train.md), and the same corpora and options give the same model. [Training Models](../training-guide/training-models.md) says how to choose them.

### Stopping a training

A training blocks the thread that calls it, and stops when its `CancelToken` is cancelled from another thread:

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

Stopping is **not** an exception: training stops at its next check point, still writes the partially trained model, and returns its metrics; the token tells that it was cut short. Only a training that is cancelled before it has learned anything has no model to write, and throws a `LitseaException` of the kind `RUNTIME`. `reset()` makes a token usable again. A `ScheduledExecutorService` that calls `cancel()` gives a time limit.

## Errors

A failure of the library is a `LitseaException`, an unchecked exception whose `kind()` tells what failed:

```java
try (Segmenter segmenter = Segmenter.open(Language.JAPANESE, Path.of("no/such.model"))) {
  segmenter.segment("これはテストです。");
} catch (LitseaException e) {
  System.out.println(e.kind());
}
```

| `LitseaException.Kind` | Thrown when |
|------------------------|-------------|
| `INVALID_ARGUMENT` | An unknown language or tag, a gate outside `0.0`–`1.0`, a corpus or an option that a training cannot use |
| `MODEL` | Download failed, or the file is a legacy joint POS model |
| `IO` | A file could not be read or written |
| `PARSE` | The model or the corpus is malformed |
| `UNSUPPORTED` | The operation is unavailable in this build of the library |
| `POS_UNAVAILABLE` | POS tagging requested from a segmentation-only model |
| `RUNTIME` | A failure that fits none of the above |
| `PANIC` | A bug in the library |

The arguments are checked by Java's own exceptions: `NullPointerException` for a null, and `IllegalArgumentException` for a string with a lone surrogate, which has no UTF-8. A call on an object that was closed throws `IllegalStateException`. A native library that cannot be loaded, or that is of another version than the jar, is an `UnsatisfiedLinkError` that says why.

## Lifetimes and threads

A `Segmenter` and a `CancelToken` hold memory the garbage collector does not see, so `close()` them (try-with-resources) when they are no longer needed. One that is no longer reachable is freed too, by a `Cleaner`. `close()` may come while other threads use the object: their calls go on to their end, and the last one frees it.

Threads may use one `Segmenter` at the same time. Their calls run in parallel, and none waits for another. Trainings can run at the same time too, each with a model file of its own.

## Development

```sh
make test-litsea-java        # the Rust tests, the Java tests and the package
make lint-litsea-java        # clippy and Spotless (google-java-format)
make format-litsea-java      # Spotless
make check-docs-litsea-java  # the Javadoc, with its warnings as errors
```

`src/main/java` is compiled by [`litsea-android`](android.md) too, so it keeps to Java 17 and to what Android has from API level 26; `src/desktop/java` has the two classes of which Android has its own, `NativeLibrary` and `Cleaners`.

The build treats the warnings of `javac` as errors. The tests run under `-Xcheck:jni` against the library built with the feature `test-hooks`, and then a project of its own adds the jar and runs the example. A method the library registers that `Native` does not declare fails the load, and a `native` method of `Native` that the library does not register fails a test.
