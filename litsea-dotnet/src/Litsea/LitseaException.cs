using Litsea.Interop;

namespace Litsea;

/// <summary>What kind of failure a <see cref="LitseaException"/> is.</summary>
/// <remarks>
/// The values up to <see cref="Panic"/> are the status codes of the C API
/// (<c>LITSEA_STATUS_*</c>). <see cref="IncompatibleLibrary"/> comes from this
/// package, before it calls the library.
/// </remarks>
public enum LitseaErrorKind
{
    /// <summary>An argument the library cannot take, such as an unknown language, a tag out of its range or a gate out of 0.0 to 1.0.</summary>
    InvalidArgument = 1,

    /// <summary>A model that could not be obtained, or that is not of the kind the call needs.</summary>
    Model = 2,

    /// <summary>A file that could not be read or written.</summary>
    IO = 3,

    /// <summary>A model or training data that is malformed.</summary>
    Parse = 4,

    /// <summary>An operation the build of the library does not have, such as the download of a model.</summary>
    Unsupported = 5,

    /// <summary>Tagging with a model that has no tags.</summary>
    PosUnavailable = 6,

    /// <summary>A failure of no other kind.</summary>
    Runtime = 7,

    /// <summary>A panic inside the library, which it caught at its boundary: a bug of the library.</summary>
    Panic = 8,

    /// <summary>The library that was loaded has another interface than the one this package is written for.</summary>
    IncompatibleLibrary = 256,
}

/// <summary>A failure of the library: its kind, and the message the library gave.</summary>
public sealed class LitseaException : Exception
{
    /// <summary>A failure of the kind <see cref="LitseaErrorKind.Runtime"/> without a message.</summary>
    public LitseaException()
        : this(LitseaErrorKind.Runtime, "The library failed.")
    {
    }

    /// <summary>A failure of the kind <see cref="LitseaErrorKind.Runtime"/>.</summary>
    public LitseaException(string message)
        : this(LitseaErrorKind.Runtime, message)
    {
    }

    /// <summary>A failure of the kind <see cref="LitseaErrorKind.Runtime"/>, caused by another.</summary>
    public LitseaException(string message, Exception innerException)
        : base(message, innerException) => Kind = LitseaErrorKind.Runtime;

    /// <summary>A failure of a kind.</summary>
    public LitseaException(LitseaErrorKind kind, string message)
        : base(message) => Kind = kind;

    /// <summary>The kind of the failure.</summary>
    public LitseaErrorKind Kind { get; }

    /// <summary>
    /// Throws the failure a call of the C API reported, and frees its error:
    /// does nothing for <c>LITSEA_STATUS_OK</c>, with which the call stored
    /// no error.
    /// </summary>
    internal static void ThrowIfFailed(uint status, nint error)
    {
        if (status != 0)
        {
            throw Take(status, error);
        }
    }

    /// <summary>The failure a call of the C API reported, which frees its error.</summary>
    internal static LitseaException Take(uint status, nint error)
    {
        string message = string.Empty;
        if (error != 0)
        {
            message = Utf8Arg.ToManaged(Native.litsea_error_message(error));
            Native.litsea_error_free(error);
        }
        if (message.Length == 0)
        {
            unsafe
            {
                message = Utf8Arg.FromStatic(Native.litsea_status_name(status)) ?? $"status {status}";
            }
        }
        return new LitseaException((LitseaErrorKind)status, message);
    }
}
