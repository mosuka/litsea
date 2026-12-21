using System.Text;
using Litsea.Interop;

namespace Litsea;

/// <summary>
/// Splits texts into words with a model and, when the model is one for
/// tagging, gives each token a part-of-speech tag. <see cref="Open"/>,
/// <see cref="OpenBytes"/> and <see cref="OpenUri"/> make one, and
/// <see cref="Dispose"/> frees it.
/// </summary>
/// <remarks>
/// <para>
/// Threads may use one segmenter at the same time: their calls run in
/// parallel, and none waits for another.
/// </para>
/// <para>
/// A call that is running when the segmenter is disposed goes on to its end;
/// a call after <see cref="Dispose"/> throws
/// <see cref="ObjectDisposedException"/>. A segmenter that is not disposed is
/// freed by the garbage collector.
/// </para>
/// <para>
/// In a language that writes spaces between words, the spaces are tokens
/// too, so the tokens always join to the text.
/// </para>
/// </remarks>
public sealed class Segmenter : IDisposable
{
    private readonly SegmenterHandle handle;

    /// <summary>
    /// Whether <see cref="Dispose"/> was called, which each call checks before
    /// it takes the handle. The handle alone does not turn a call away: a
    /// disposed handle is closed only when no call holds it, and until then
    /// the marshalling of a new call takes it too, so threads whose calls
    /// overlap could go on segmenting after the Dispose.
    /// </summary>
    private volatile bool disposed;

    private Segmenter(SegmenterHandle handle)
    {
        this.handle = handle;
        Language = (Language)Native.litsea_segmenter_language(handle);
        HasPos = Native.litsea_segmenter_has_pos(handle) != 0;
    }

    /// <summary>The language the segmenter was made for.</summary>
    public Language Language { get; }

    /// <summary>Whether the model tags, which <see cref="SegmentWithPos"/> needs.</summary>
    public bool HasPos { get; }

    /// <summary>The handle, which a test holds as a call that is running does.</summary>
    internal SegmenterHandle Handle => handle;

    /// <summary>
    /// Loads a model from a file. The language is the one the model was
    /// trained for. The options give it a user dictionary.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="path"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="path"/> or a word of the options has a lone surrogate.</exception>
    /// <exception cref="LitseaException">
    /// Of the kind <see cref="LitseaErrorKind.IO"/> when the file cannot be
    /// read, <see cref="LitseaErrorKind.Parse"/> when it is no model, and
    /// <see cref="LitseaErrorKind.InvalidArgument"/> for a language or an
    /// option that is not valid.
    /// </exception>
    public static Segmenter Open(Language language, string path, SegmenterOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(path);
        LitseaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(path, nameof(path));
        using UserDictionaryHandle? dictionary = SegmenterOptions.MakeUserDictionary(options);
        uint status;
        SegmenterHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.litsea_segmenter_from_path((uint)language, p, arg.Length, Pointer(dictionary), out handle, out error);
            }
        }
        return Made(status, handle, error);
    }

    /// <summary>
    /// Loads a model from its bytes, the contents of a model file, which it
    /// does not keep. The other arguments and the failures are those of
    /// <see cref="Open"/>.
    /// </summary>
    /// <exception cref="ArgumentException">A word of the options has a lone surrogate.</exception>
    /// <exception cref="LitseaException">The bytes are no model, or the language or an option is not valid.</exception>
    public static Segmenter OpenBytes(Language language, ReadOnlySpan<byte> model, SegmenterOptions? options = null)
    {
        LitseaLibrary.EnsureCompatible();
        using UserDictionaryHandle? dictionary = SegmenterOptions.MakeUserDictionary(options);
        uint status;
        SegmenterHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = model)
            {
                status = Native.litsea_segmenter_from_bytes((uint)language, p, (nuint)model.Length, Pointer(dictionary), out handle, out error);
            }
        }
        return Made(status, handle, error);
    }

    /// <summary>
    /// Loads a model from a path, a <c>file://</c> URI, or an <c>http://</c>
    /// or <c>https://</c> URL, and returns when the model is there. The other
    /// arguments and the failures are those of <see cref="Open"/>; a download
    /// that fails is <see cref="LitseaErrorKind.Model"/>.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="uri"/> or a word of the options has a lone surrogate.</exception>
    /// <exception cref="LitseaException">The model cannot be obtained or is no model, or the language or an option is not valid.</exception>
    public static Segmenter OpenUri(Language language, string uri, SegmenterOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(uri);
        LitseaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(uri, nameof(uri));
        using UserDictionaryHandle? dictionary = SegmenterOptions.MakeUserDictionary(options);
        uint status;
        SegmenterHandle handle;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.litsea_segmenter_from_uri((uint)language, p, arg.Length, Pointer(dictionary), out handle, out error);
            }
        }
        return Made(status, handle, error);
    }

    /// <summary>
    /// The pointer of a user dictionary, or null for none. The caller keeps
    /// the handle for the call, and no other thread has it.
    /// </summary>
    private static nint Pointer(UserDictionaryHandle? dictionary) => dictionary?.DangerousGetHandle() ?? 0;

    /// <summary>The segmenter a function that loads a model made, or its failure.</summary>
    private static Segmenter Made(uint status, SegmenterHandle handle, nint error)
    {
        if (status != 0)
        {
            handle.Dispose();
            LitseaException.ThrowIfFailed(status, error);
        }
        return new Segmenter(handle);
    }

    /// <summary>
    /// Frees the segmenter. Calls that are running go on to their end, and one
    /// that starts later throws <see cref="ObjectDisposedException"/>. A
    /// second call does nothing.
    /// </summary>
    public void Dispose()
    {
        disposed = true;
        handle.Dispose();
    }

    /// <summary>Throws <see cref="ObjectDisposedException"/> once <see cref="Dispose"/> was called.</summary>
    private void ThrowIfDisposed() => ObjectDisposedException.ThrowIf(disposed, this);

    /// <summary>Splits a text into words.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate, which has no UTF-8.</exception>
    /// <exception cref="ObjectDisposedException">The segmenter was disposed.</exception>
    /// <exception cref="LitseaException">The library failed.</exception>
    public IReadOnlyList<string> Segment(string text) => SegmentOne(text, withPos: false, WordsOf);

    /// <summary>
    /// Splits a text as <see cref="Segment"/> does, and returns the words with
    /// where they are in the text. The tokens have no tag.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The segmenter was disposed.</exception>
    /// <exception cref="LitseaException">The library failed.</exception>
    public IReadOnlyList<Token> SegmentTokens(string text) => SegmentOne(text, withPos: false, TokensOf);

    /// <summary>Splits a text into tokens and tags them.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="text"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="text"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The segmenter was disposed.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.PosUnavailable"/> when the model does not tag.</exception>
    public IReadOnlyList<Token> SegmentWithPos(string text) => SegmentOne(text, withPos: true, TokensOf);

    /// <summary>
    /// Splits several texts in one call, which costs less than a call for
    /// each, and returns the words of each text in the order of the texts.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="texts"/> or one of its texts is null.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The segmenter was disposed.</exception>
    /// <exception cref="LitseaException">The library failed.</exception>
    public IReadOnlyList<IReadOnlyList<string>> SegmentBatch(IReadOnlyList<string> texts) => SegmentMany(texts, withPos: false, WordsOf);

    /// <summary>
    /// Splits and tags several texts in one call, and returns the tokens of
    /// each text in the order of the texts.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="texts"/> or one of its texts is null.</exception>
    /// <exception cref="ArgumentException">A text has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The segmenter was disposed.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.PosUnavailable"/> when the model does not tag.</exception>
    public IReadOnlyList<IReadOnlyList<Token>> SegmentWithPosBatch(IReadOnlyList<string> texts) => SegmentMany(texts, withPos: true, TokensOf);

    /// <summary>Reads the tokens a result lends for a text, whose UTF-8 is <c>utf8</c>.</summary>
    private delegate T[] TokensReader<T>(string text, ReadOnlySpan<byte> utf8, LitseaTokens tokens);

    private T[] SegmentOne<T>(string text, bool withPos, TokensReader<T> read)
    {
        ArgumentNullException.ThrowIfNull(text);
        using var arg = new Utf8Arg(text, nameof(text));
        ThrowIfDisposed();
        uint status;
        nint result;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = withPos
                    ? Native.litsea_segmenter_segment_with_pos(handle, p, arg.Length, out result, out error)
                    : Native.litsea_segmenter_segment(handle, p, arg.Length, out result, out error);
            }
        }
        LitseaException.ThrowIfFailed(status, error);
        try
        {
            return read(text, arg.Bytes, Native.litsea_result_tokens(result, 0));
        }
        finally
        {
            Native.litsea_result_free(result);
        }
    }

    private T[][] SegmentMany<T>(IReadOnlyList<string> texts, bool withPos, TokensReader<T> read)
    {
        using var utf8 = new Utf8Texts(texts, nameof(texts));
        ThrowIfDisposed();
        uint status;
        nint result;
        nint error;
        unsafe
        {
            (status, result, error) = utf8.Call(Call);
        }
        LitseaException.ThrowIfFailed(status, error);
        try
        {
            nuint count = Native.litsea_result_len(result);
            if (count != (nuint)utf8.Count)
            {
                throw new LitseaException(LitseaErrorKind.Runtime, $"The result has {count} texts, not {utf8.Count}.");
            }
            var all = new T[utf8.Count][];
            for (int i = 0; i < all.Length; i++)
            {
                all[i] = read(texts[i], utf8.Text(i), Native.litsea_result_tokens(result, (nuint)i));
            }
            return all;
        }
        finally
        {
            Native.litsea_result_free(result);
        }

        unsafe (uint, nint, nint) Call(LitseaStr* strings, nuint count)
        {
            uint status = withPos
                ? Native.litsea_segmenter_segment_with_pos_batch(handle, strings, count, out nint result, out nint error)
                : Native.litsea_segmenter_segment_batch(handle, strings, count, out result, out error);
            return (status, result, error);
        }
    }

    /// <summary>
    /// Makes the tokens a result lends into .NET values. The surfaces are
    /// cut from the text: the tokens cover it in order, so their indexes in
    /// the string are counted in one pass over its UTF-8.
    /// </summary>
    private static Token[] TokensOf(string text, ReadOnlySpan<byte> utf8, LitseaTokens tokens)
    {
        var all = new Token[checked((int)tokens.Len)];
        Walk(utf8, tokens, (i, start, end, byteStart, byteEnd, pos) =>
            all[i] = new Token(text[start..end], start, end, byteStart, byteEnd, (Upos)pos));
        return all;
    }

    /// <summary>The surfaces of the tokens a result lends, as <see cref="TokensOf"/> cuts them.</summary>
    private static string[] WordsOf(string text, ReadOnlySpan<byte> utf8, LitseaTokens tokens)
    {
        var all = new string[checked((int)tokens.Len)];
        Walk(utf8, tokens, (i, start, end, _, _, _) => all[i] = text[start..end]);
        return all;
    }

    private delegate void TokenVisitor(int index, int start, int end, int byteStart, int byteEnd, uint pos);

    /// <summary>
    /// Visits the tokens with their indexes in the string. The library gives
    /// tokens that cover the text in order, so the indexes are counted in one
    /// pass over its UTF-8; a token that does not start where the one before
    /// it ended, or ends past the text, is a broken result.
    /// </summary>
    private static unsafe void Walk(ReadOnlySpan<byte> utf8, LitseaTokens tokens, TokenVisitor visit)
    {
        int byteEnd = 0;
        int end = 0;
        for (int i = 0; i < (int)tokens.Len; i++)
        {
            LitseaToken token = tokens.Ptr[i];
            int byteStart = byteEnd;
            if (token.ByteStart != (nuint)byteStart || token.ByteEnd < token.ByteStart || token.ByteEnd > (nuint)utf8.Length)
            {
                throw new LitseaException(LitseaErrorKind.Runtime, $"The token {i} is at {token.ByteStart}..{token.ByteEnd} of a text of {utf8.Length} bytes, after a token that ends at {byteStart}.");
            }
            byteEnd = (int)token.ByteEnd;
            int start = end;
            end += Encoding.UTF8.GetCharCount(utf8[byteStart..byteEnd]);
            visit(i, start, end, byteStart, byteEnd, token.Pos);
        }
    }
}
