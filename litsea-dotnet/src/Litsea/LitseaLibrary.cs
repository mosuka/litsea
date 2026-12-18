using Litsea.Interop;

namespace Litsea;

/// <summary>The native library this package calls, and its version.</summary>
public static class LitseaLibrary
{
    /// <summary>
    /// The result of the check of the library, made on the first call that
    /// needs it: null when the library fits, the message of the failure
    /// otherwise.
    /// </summary>
    private static readonly Lazy<string?> Incompatibility = new(FindIncompatibility);

    /// <summary>The version of the library, such as <c>1.2.3</c>.</summary>
    public static string Version
    {
        get
        {
            unsafe
            {
                return Utf8Arg.FromStatic(Native.litsea_version()) ?? string.Empty;
            }
        }
    }

    /// <summary>The version of this package, which is the version of Litsea it goes with.</summary>
    public static Version PackageVersion { get; } =
        typeof(LitseaLibrary).Assembly.GetName().Version is { } v ? new Version(v.Major, v.Minor, v.Build) : new Version(0, 0, 0);

    /// <summary>
    /// Throws <see cref="LitseaException"/> of the kind
    /// <see cref="LitseaErrorKind.IncompatibleLibrary"/> when the library that
    /// was loaded has another interface than the one this package is written
    /// for. The calls that load a model, make a trainer or extract features
    /// call it first.
    /// </summary>
    internal static void EnsureCompatible()
    {
        if (Incompatibility.Value is { } message)
        {
            throw new LitseaException(LitseaErrorKind.IncompatibleLibrary, message);
        }
    }

    private static string? FindIncompatibility()
    {
        uint abi = Native.litsea_abi_version();
        return abi == Native.AbiVersion
            ? null
            : $"The library {Version} has the interface {abi}, and this package (Litsea {PackageVersion}) is written for {Native.AbiVersion}.";
    }
}
