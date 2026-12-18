package io.github.mosuka.litsea;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;
import org.jspecify.annotations.Nullable;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

/** How the native library is found and loaded, and how a failure to load is told. */
class NativeLibraryTest {
  @Test
  void thePlatformOfTheJar() {
    assertEquals("linux-x86_64", NativeLibrary.platform("Linux", "amd64"));
    assertEquals("linux-aarch64", NativeLibrary.platform("Linux", "aarch64"));
    assertEquals("macos-aarch64", NativeLibrary.platform("Mac OS X", "aarch64"));
    assertEquals("macos-x86_64", NativeLibrary.platform("Mac OS X", "x86_64"));
    assertEquals("windows-x86_64", NativeLibrary.platform("Windows 11", "amd64"));
    assertEquals("windows-aarch64", NativeLibrary.platform("Windows 11", "aarch64"));
    assertNull(NativeLibrary.platform("FreeBSD", "amd64"));
    assertNull(NativeLibrary.platform("Linux", "riscv64"));
    assertEquals("liblitsea_java.so", NativeLibrary.fileName("linux-x86_64"));
    assertEquals("liblitsea_java.dylib", NativeLibrary.fileName("macos-aarch64"));
    assertEquals("litsea_java.dll", NativeLibrary.fileName("windows-x86_64"));
  }

  /**
   * What a JVM of its own prints when it loads the library with these system properties and, unless
   * null, this value of the environment variable {@value NativeLibrary#FILE_VARIABLE}.
   */
  private static String probe(String classPath, @Nullable String variable, String... properties)
      throws IOException, InterruptedException {
    List<String> command = new ArrayList<>();
    command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
    command.add("--enable-native-access=ALL-UNNAMED");
    for (String property : properties) {
      command.add("-D" + property);
    }
    command.add("-cp");
    command.add(classPath);
    command.add(LoadProbe.class.getName());
    ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
    Map<String, String> environment = builder.environment();
    environment.remove(NativeLibrary.FILE_VARIABLE);
    if (variable != null) {
      environment.put(NativeLibrary.FILE_VARIABLE, variable);
    }
    Process process = builder.start();
    String printed = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
    assertTrue(process.waitFor(60, TimeUnit.SECONDS), "the JVM did not end");
    return printed.trim();
  }

  /** The library the tests load, which the system property of this JVM names. */
  private static String library() {
    String library = System.getProperty(NativeLibrary.FILE_PROPERTY, "");
    assertTrue(!library.isEmpty(), "the tests run with " + NativeLibrary.FILE_PROPERTY);
    return library;
  }

  /**
   * Asserts that the JVM of the probe loaded the library and copied none out of the jar: the
   * classes of the tests can hold the library of the jar too, after a build of the jar.
   */
  private static void assertLoadedWithoutCopy(String printed, Path copies) throws IOException {
    assertEquals("version " + Version.VERSION, printed);
    try (var entries = Files.list(copies)) {
      assertEquals(List.of(), entries.toList(), "the library was copied out of the jar");
    }
  }

  @Test
  void theLibraryThePropertyNames(@TempDir Path copies) throws Exception {
    String printed =
        probe(
            System.getProperty("java.class.path"),
            null,
            NativeLibrary.FILE_PROPERTY + "=" + library(),
            NativeLibrary.DIRECTORY_PROPERTY + "=" + copies);
    assertLoadedWithoutCopy(printed, copies);
  }

  @Test
  void theLibraryTheVariableNames(@TempDir Path copies) throws Exception {
    String printed =
        probe(
            System.getProperty("java.class.path"),
            library(),
            NativeLibrary.DIRECTORY_PROPERTY + "=" + copies);
    assertLoadedWithoutCopy(printed, copies);
  }

  @Test
  void thePropertyComesBeforeTheVariable(@TempDir Path directory) throws Exception {
    Path missing = directory.resolve("no-such-library");
    String printed =
        probe(
            System.getProperty("java.class.path"),
            missing.toString(),
            NativeLibrary.FILE_PROPERTY + "=" + library());
    assertEquals("version " + Version.VERSION, printed);
  }

  @Test
  void aLibraryThatIsNotThereIsNamed(@TempDir Path directory) throws Exception {
    Path missing = directory.resolve("no-such-library");
    String printed =
        probe(
            System.getProperty("java.class.path"),
            null,
            NativeLibrary.FILE_PROPERTY + "=" + missing);
    assertTrue(printed.startsWith("error "), printed);
    assertTrue(printed.contains(missing.toString()), printed);
  }

  @Test
  void aJavaLibraryOfAnotherVersionDoesNotLoad(@TempDir Path directory) throws Exception {
    // io.github.mosuka.litsea.Version of another version, before the classes of the library on
    // the class path: the native library refuses to load, and says why.
    Path source = directory.resolve("src/io/github/mosuka/litsea/Version.java");
    Files.createDirectories(source.getParent());
    Files.writeString(
        source,
        "package io.github.mosuka.litsea; final class Version {"
            + " static final String VERSION = \"0.0.1\"; private Version() {} }");
    Path classes = directory.resolve("classes");
    JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
    assertEquals(
        0, compiler.run(null, null, null, "-d", classes.toString(), source.toString()), "javac");
    String classPath = classes + File.pathSeparator + System.getProperty("java.class.path");
    String printed = probe(classPath, null, NativeLibrary.FILE_PROPERTY + "=" + library());
    assertTrue(printed.startsWith("error "), printed);
    assertTrue(printed.contains("the Java library 0.0.1"), printed);
    assertTrue(printed.contains("must be the same version"), printed);
  }
}
