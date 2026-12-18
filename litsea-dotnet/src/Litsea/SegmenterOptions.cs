using Litsea.Interop;

namespace Litsea;

/// <summary>
/// The options of a <see cref="Segmenter"/>: a user dictionary, whose words
/// the segmenter keeps together.
/// </summary>
/// <example>
/// <code>
/// var options = new SegmenterOptions
/// {
///     UserWords = { "雪だるま" },
///     UserWordTags = { ["新幹線"] = Upos.Noun },
/// };
/// </code>
/// </example>
public sealed class SegmenterOptions
{
    /// <summary>
    /// Words that become a single token where they occur. A word of one
    /// character or less is left out: it has no inside to keep together.
    /// </summary>
    public IList<string> UserWords { get; } = [];

    /// <summary>
    /// Words that become a single token, as <see cref="UserWords"/> do, with
    /// the tag that <see cref="Segmenter.SegmentWithPos"/> then gives their
    /// tokens. A word of one character changes no boundary: it only gives its
    /// tag to a token that is this character.
    /// </summary>
    public IDictionary<string, Upos> UserWordTags { get; } = new Dictionary<string, Upos>(StringComparer.Ordinal);

    /// <summary>
    /// The gate of the user dictionary, from 0.0 to 1.0: a word is applied
    /// only where the model is not too sure of the boundaries it changes. At
    /// 0.0 a word is applied only where the model agrees, and at 1.0, or
    /// without a gate (null), wherever it occurs.
    /// </summary>
    public double? UserWordsGate { get; set; }

    /// <summary>
    /// Makes the user dictionary of the options, which the caller disposes,
    /// or null when they have none.
    /// </summary>
    /// <exception cref="ArgumentException">A word is null or has a lone surrogate.</exception>
    /// <exception cref="LitseaException">The library refused a word, a tag or the gate.</exception>
    internal static UserDictionaryHandle? MakeUserDictionary(SegmenterOptions? options)
    {
        if (options is null || (options.UserWords.Count == 0 && options.UserWordTags.Count == 0 && options.UserWordsGate is null))
        {
            return null;
        }
        if (options.UserWords.Any(word => word is null))
        {
            throw new ArgumentException("A word of the user dictionary is null.", nameof(options));
        }
        uint status = Native.litsea_user_dictionary_new(out UserDictionaryHandle dictionary, out nint error);
        if (status != 0)
        {
            dictionary.Dispose();
            LitseaException.ThrowIfFailed(status, error);
        }
        try
        {
            options.Fill(dictionary);
        }
        catch
        {
            dictionary.Dispose();
            throw;
        }
        return dictionary;
    }

    /// <summary>Adds the words to a user dictionary and sets its gate.</summary>
    private void Fill(UserDictionaryHandle dictionary)
    {
        foreach (string word in UserWords)
        {
            Add(dictionary, word, null);
        }
        // In the order of the words, so that the same words always fail the
        // same way.
        foreach ((string word, Upos tag) in UserWordTags.OrderBy(pair => pair.Key, StringComparer.Ordinal))
        {
            Add(dictionary, word, tag);
        }
        if (UserWordsGate is double gate)
        {
            uint status = Native.litsea_user_dictionary_set_gate(dictionary, gate, out nint error);
            LitseaException.ThrowIfFailed(status, error);
        }
    }

    private static void Add(UserDictionaryHandle dictionary, string word, Upos? tag)
    {
        using var arg = new Utf8Arg(word, "options");
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = tag is Upos pos
                    ? Native.litsea_user_dictionary_add_with_pos(dictionary, p, arg.Length, (uint)pos, out error)
                    : Native.litsea_user_dictionary_add(dictionary, p, arg.Length, out error);
            }
        }
        LitseaException.ThrowIfFailed(status, error);
    }
}
