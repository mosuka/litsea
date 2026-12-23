package io.github.mosuka.litsea;

/** The library as a whole. */
public final class Litsea {
  private Litsea() {}

  /**
   * The version of Litsea, which is that of the native library and of this Java library: they are
   * of one version, or the native library does not load.
   *
   * @return the version, such as {@code 0.20.0}
   */
  public static String version() {
    return Native.version();
  }
}
