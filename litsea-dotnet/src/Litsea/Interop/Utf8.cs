using System.Buffers;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Litsea.Interop;

/// <summary>
/// A .NET string encoded as UTF-8 into a pooled buffer, for the duration of a
/// call: the C API takes text as a pointer and a length. <c>fixed</c> pins
/// it, and <see cref="Dispose"/> returns the buffer.
/// </summary>
/// <example>
/// <code>
/// using var path = new Utf8Arg(value, nameof(value));
/// fixed (byte* p = path) { Native.f(p, path.Length, ...); }
/// </code>
/// </example>
internal ref struct Utf8Arg
{
    /// <summary>
    /// UTF-8 that refuses a string with a lone surrogate, which has no UTF-8,
    /// instead of replacing it: the library would segment a text that is not
    /// the one it was given.
    /// </summary>
    internal static readonly UTF8Encoding Strict = new(encoderShouldEmitUTF8Identifier: false, throwOnInvalidBytes: true);

    private byte[]? rented;

    /// <summary>Encodes a string.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="value"/> is null.</exception>
    /// <exception cref="ArgumentException">The string has a lone surrogate.</exception>
    public Utf8Arg(string value, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(value, parameterName);
        rented = ArrayPool<byte>.Shared.Rent(Math.Max(1, Strict.GetMaxByteCount(value.Length)));
        try
        {
            Length = (nuint)Strict.GetBytes(value, rented);
        }
        catch (EncoderFallbackException e)
        {
            ArrayPool<byte>.Shared.Return(rented);
            rented = null;
            throw new ArgumentException("The string has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
    }

    /// <summary>The number of bytes.</summary>
    public nuint Length { get; private set; }

    /// <summary>The bytes, while the struct is alive.</summary>
    public readonly ReadOnlySpan<byte> Bytes => rented is null ? default : rented.AsSpan(0, (int)Length);

    /// <summary>The first byte, which <c>fixed</c> pins.</summary>
    public readonly ref readonly byte GetPinnableReference() =>
        ref rented is null ? ref Unsafe.NullRef<byte>() : ref rented[0];

    /// <summary>Returns the buffer to the pool.</summary>
    public void Dispose()
    {
        if (rented is not null)
        {
            ArrayPool<byte>.Shared.Return(rented);
            rented = null;
            Length = 0;
        }
    }

    /// <summary>
    /// Encodes a string into an array of its own, for a call that a lambda
    /// makes, which cannot hold a <see cref="Utf8Arg"/>.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="value"/> is null.</exception>
    /// <exception cref="ArgumentException">The string has a lone surrogate.</exception>
    internal static byte[] Encode(string value, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(value, parameterName);
        try
        {
            return Strict.GetBytes(value);
        }
        catch (EncoderFallbackException e)
        {
            throw new ArgumentException("The string has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
    }

    /// <summary>A string of the library, copied into a .NET string.</summary>
    internal static unsafe string ToManaged(LitseaStr s) =>
        s.Ptr is null || s.Len == 0 ? string.Empty : Encoding.UTF8.GetString(s.Ptr, checked((int)s.Len));

    /// <summary>A static string of the library (a NUL-terminated <c>const char *</c>), or null.</summary>
    internal static unsafe string? FromStatic(byte* s) =>
        s is null ? null : Encoding.UTF8.GetString(MemoryMarshal.CreateReadOnlySpanFromNullTerminated(s));
}

/// <summary>
/// The texts of a batch, encoded as UTF-8 one after the other into one pooled
/// buffer, with where each one is: the C API takes them as an array of
/// pointers and lengths into that buffer. <see cref="Dispose"/> returns the
/// buffer.
/// </summary>
internal sealed class Utf8Texts : IDisposable
{
    private byte[]? buffer;
    private readonly int[] starts;
    private readonly int[] lengths;

    /// <summary>Encodes the texts.</summary>
    /// <exception cref="ArgumentNullException">The list or one of its texts is null.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate, or the texts are too long for one call.</exception>
    public Utf8Texts(IReadOnlyList<string> texts, string parameterName)
    {
        ArgumentNullException.ThrowIfNull(texts, parameterName);
        Count = texts.Count;
        starts = new int[Count];
        lengths = new int[Count];
        long size = 0;
        for (int i = 0; i < Count; i++)
        {
            string text = texts[i] ?? throw new ArgumentNullException(parameterName, $"The text {i} is null.");
            size += Utf8Arg.Strict.GetMaxByteCount(text.Length);
        }
        buffer = ArrayPool<byte>.Shared.Rent((int)Math.Max(1, Math.Min(size, Array.MaxLength)));
        int at = 0;
        try
        {
            for (int i = 0; i < Count; i++)
            {
                starts[i] = at;
                lengths[i] = Utf8Arg.Strict.GetBytes(texts[i], buffer.AsSpan(at));
                at += lengths[i];
            }
        }
        catch (EncoderFallbackException e)
        {
            Dispose();
            throw new ArgumentException("A text has a lone surrogate, which has no UTF-8.", parameterName, e);
        }
        catch (ArgumentException e)
        {
            // The buffer is too small: the texts are longer than an array can hold.
            Dispose();
            throw new ArgumentException("The texts are too long for one call.", parameterName, e);
        }
    }

    /// <summary>The number of texts.</summary>
    public int Count { get; }

    /// <summary>The UTF-8 of the text <paramref name="i"/>.</summary>
    public ReadOnlySpan<byte> Text(int i) =>
        (buffer ?? throw new ObjectDisposedException(nameof(Utf8Texts))).AsSpan(starts[i], lengths[i]);

    /// <summary>Returns the buffer to the pool.</summary>
    public void Dispose()
    {
        if (buffer is not null)
        {
            ArrayPool<byte>.Shared.Return(buffer);
            buffer = null;
        }
    }

    /// <summary>
    /// Runs a call that reads the texts as an array of strings, pinned while
    /// it runs.
    /// </summary>
    public unsafe T Call<T>(StringsCall<T> call)
    {
        byte[] bytes = buffer ?? throw new ObjectDisposedException(nameof(Utf8Texts));
        var strings = new LitseaStr[Count];
        fixed (byte* first = bytes)
        fixed (LitseaStr* array = strings)
        {
            for (int i = 0; i < Count; i++)
            {
                strings[i].Ptr = first + starts[i];
                strings[i].Len = (nuint)lengths[i];
            }
            return call(array, (nuint)Count);
        }
    }
}

/// <summary>A call of the C API that reads an array of strings.</summary>
internal unsafe delegate T StringsCall<T>(LitseaStr* strings, nuint count);
