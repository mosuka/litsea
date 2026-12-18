package io.github.mosuka.litsea;

import java.nio.file.Files;
import java.nio.file.Path;

/** What the tests share: the models and the files of the repository. */
final class TestSupport {
  private TestSupport() {}

  /**
   * The root of the repository, which is the working directory of the tests (the {@code
   * workingDirectory} of Surefire in the pom).
   */
  static Path repository() {
    Path root = Path.of("").toAbsolutePath();
    if (!Files.isDirectory(root.resolve("models"))
        || !Files.isDirectory(root.resolve("litsea-java"))) {
      throw new IllegalStateException(
          "The tests run in the root of the repository, not in " + root);
    }
    return root;
  }

  /** A file of the repository. */
  static Path repositoryFile(String... parts) {
    Path path = repository();
    for (String part : parts) {
      path = path.resolve(part);
    }
    return path;
  }

  /** A model of the repository, such as {@code japanese.model}. */
  static Path model(String name) {
    String directory = System.getProperty("litsea.models.dir");
    Path models =
        directory == null || directory.isEmpty()
            ? repositoryFile("models")
            : Path.of(directory).toAbsolutePath();
    Path model = models.resolve(name);
    if (!Files.isRegularFile(model)) {
      throw new IllegalStateException("No model " + model);
    }
    return model;
  }
}
