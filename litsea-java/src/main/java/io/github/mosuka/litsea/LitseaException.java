package io.github.mosuka.litsea;

/**
 * A failure of Litsea: its {@link Kind} and a message. Litsea throws it for what fails in the
 * library (a model that cannot be loaded, an argument the library refuses, a panic), and the
 * exceptions of Java for what Java tells before it calls the library (a null argument, a lone
 * surrogate, a closed object).
 */
public final class LitseaException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  /**
   * The kind of a failure. The codes are the statuses of the C API of Litsea ({@code
   * LITSEA_STATUS_*}), which every binding shares.
   */
  public enum Kind {
    /** An argument the library refuses: an unknown language or tag, a gate out of range. */
    INVALID_ARGUMENT(1),
    /** A model that cannot be obtained, or is not of the kind the call needs. */
    MODEL(2),
    /** A file that cannot be read or written. */
    IO(3),
    /** A model or training data that cannot be parsed. */
    PARSE(4),
    /** What this build of the library or this system does not support. */
    UNSUPPORTED(5),
    /** Tagging asked of a segmenter whose model only segments. */
    POS_UNAVAILABLE(6),
    /** Another failure while the library runs. */
    RUNTIME(7),
    /** A panic inside the library, which the library caught. */
    PANIC(8);

    private final int code;

    Kind(int code) {
      this.code = code;
    }

    /**
     * The code of the kind, as the C API has it.
     *
     * @return the code
     */
    public int code() {
      return code;
    }

    /** The kind of a code, as the native library gives it. An unknown code is {@link #RUNTIME}. */
    static Kind ofCode(int code) {
      for (Kind kind : values()) {
        if (kind.code == code) {
          return kind;
        }
      }
      return RUNTIME;
    }
  }

  /** The kind of the failure. */
  private final Kind kind;

  /**
   * A failure of a kind, with a message.
   *
   * @param kind the kind
   * @param message the message
   */
  public LitseaException(Kind kind, String message) {
    super(message);
    this.kind = kind;
  }

  /** Called by the native library, with the code of the kind. */
  LitseaException(int code, String message) {
    this(Kind.ofCode(code), message);
  }

  /**
   * The kind of the failure.
   *
   * @return the kind
   */
  public Kind kind() {
    return kind;
  }
}
