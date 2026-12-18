# litsea-java

Java bindings for [Litsea](https://github.com/mosuka/litsea), a compact word segmentation and POS (Part-of-Speech) tagging library for Japanese, Chinese, Korean, English, Thai, Classical Chinese, and Vietnamese.

[日本語のREADME](README_ja.md)

The library calls Litsea through JNI. It loads models, segments and tags, takes a user dictionary, and trains. It is experimental.

## Install

Java 21 or later is needed. The jar `io.github.mosuka:litsea` holds the native library for each system it supports. It is not on Maven Central yet: the [documentation](https://mosuka.github.io/litsea/en/bindings/java.html) shows how to make it from a checkout of the repository and install it in the local Maven repository, and then:

```xml
<dependency>
  <groupId>io.github.mosuka</groupId>
  <artifactId>litsea</artifactId>
  <version>0.17.0</version>
</dependency>
```

Run the program with `--enable-native-access=ALL-UNNAMED`, which Java 24 and later ask for to load a native library without a warning.

## Models are not bundled

The jar ships code only. Download a pre-trained model from the [Litsea repository](https://github.com/mosuka/litsea/tree/main/models) and pass its path. The model file identifies itself, and `hasPos()` reports whether it tags.

## Usage

```java
try (Segmenter segmenter =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese.model"))) {
  System.out.println(String.join(" / ", segmenter.segment("これはテストです。")));
}
```

```text
これ / は / テスト / です / 。
```

With a model that tags, `segmentWithPos` gives each token its tag and where it is in the string:

```java
try (Segmenter tagger =
    Segmenter.open(Language.JAPANESE, Path.of("models/japanese_pos.model"))) {
  for (Token token : tagger.segmentWithPos("これはテストです。")) {
    System.out.println(
        token.start() + "-" + token.end() + "\t" + token.surface() + "\t" + token.pos());
  }
}
```

```text
0-2	これ	PRON
2-3	は	ADP
3-6	テスト	NOUN
6-8	です	AUX
8-9	。	PUNCT
```

The [documentation](https://mosuka.github.io/litsea/en/bindings/java.html) has the offsets in UTF-8, the user dictionary, training, errors and the rules of `close()`.

## Development

```sh
make test-litsea-java        # the Rust tests, the Java tests and the package
make lint-litsea-java        # clippy and Spotless (google-java-format)
make check-docs-litsea-java  # the Javadoc, with its warnings as errors
```

## License

MIT. See [LICENSE](https://github.com/mosuka/litsea/blob/main/LICENSE).
