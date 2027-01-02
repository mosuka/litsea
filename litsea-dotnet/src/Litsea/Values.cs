using Litsea.Interop;

namespace Litsea;

/// <summary>A language the models of Litsea are for.</summary>
public enum Language
{
    /// <summary>Japanese.</summary>
    Japanese = 1,

    /// <summary>Chinese, Simplified and Traditional.</summary>
    Chinese = 2,

    /// <summary>Korean.</summary>
    Korean = 3,

    /// <summary>English.</summary>
    English = 4,

    /// <summary>Thai.</summary>
    Thai = 5,

    /// <summary>Classical Chinese.</summary>
    ClassicalChinese = 6,

    /// <summary>Vietnamese.</summary>
    Vietnamese = 7,

    /// <summary>Cantonese.</summary>
    Cantonese = 8,

    /// <summary>Lao.</summary>
    Lao = 9,

    /// <summary>French.</summary>
    French = 10,

    /// <summary>Classical Tibetan.</summary>
    ClassicalTibetan = 11,

    /// <summary>Spanish.</summary>
    Spanish = 12,

    /// <summary>Portuguese.</summary>
    Portuguese = 13,

    /// <summary>Russian.</summary>
    Russian = 14,

    /// <summary>German.</summary>
    German = 15,

    /// <summary>Persian.</summary>
    Persian = 16,

    /// <summary>Indonesian.</summary>
    Indonesian = 17,

    /// <summary>Hebrew.</summary>
    Hebrew = 18,

    /// <summary>Turkish.</summary>
    Turkish = 19,

    /// <summary>Romanian.</summary>
    Romanian = 20,

    /// <summary>Dutch.</summary>
    Dutch = 21,

    /// <summary>Czech.</summary>
    Czech = 22,

    /// <summary>Italian.</summary>
    Italian = 23,

    /// <summary>Hindi.</summary>
    Hindi = 24,

    /// <summary>Arabic.</summary>
    Arabic = 25,

    /// <summary>Afrikaans.</summary>
    Afrikaans = 26,

    /// <summary>Marathi.</summary>
    Marathi = 27,

    /// <summary>Polish.</summary>
    Polish = 28,
}

/// <summary>The languages of the library, and their names.</summary>
public static class Languages
{
    /// <summary>Every language of the library.</summary>
    public static IReadOnlyList<Language> All
    {
        get
        {
            uint count = Native.litsea_language_count();
            var all = new Language[count];
            for (int i = 0; i < all.Length; i++)
            {
                all[i] = (Language)(i + 1);
            }
            return all;
        }
    }

    /// <summary>
    /// Reads a language from its name (<c>japanese</c>) or its code
    /// (<c>ja</c>), in any case.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.InvalidArgument"/>: no language has the name.</exception>
    public static Language Parse(string name)
    {
        unsafe
        {
            return (Language)Names.Parse(name, nameof(name), &Native.litsea_language_parse);
        }
    }

    /// <summary>The name of a language, such as <c>japanese</c>, which <see cref="Parse"/> reads; null for a value that is no language.</summary>
    public static string? GetName(Language language)
    {
        unsafe
        {
            return Utf8Arg.FromStatic(Native.litsea_language_name((uint)language));
        }
    }
}

/// <summary>A part-of-speech tag of Universal Dependencies.</summary>
public enum Upos
{
    /// <summary>No tag: a token of a segmentation without tags.</summary>
    None = 0,

    /// <summary>Adjective (<c>ADJ</c>).</summary>
    Adj = 1,

    /// <summary>Adposition (<c>ADP</c>).</summary>
    Adp = 2,

    /// <summary>Adverb (<c>ADV</c>).</summary>
    Adv = 3,

    /// <summary>Auxiliary (<c>AUX</c>).</summary>
    Aux = 4,

    /// <summary>Coordinating conjunction (<c>CCONJ</c>).</summary>
    Cconj = 5,

    /// <summary>Determiner (<c>DET</c>).</summary>
    Det = 6,

    /// <summary>Interjection (<c>INTJ</c>).</summary>
    Intj = 7,

    /// <summary>Noun (<c>NOUN</c>).</summary>
    Noun = 8,

    /// <summary>Numeral (<c>NUM</c>).</summary>
    Num = 9,

    /// <summary>Particle (<c>PART</c>).</summary>
    Part = 10,

    /// <summary>Pronoun (<c>PRON</c>).</summary>
    Pron = 11,

    /// <summary>Proper noun (<c>PROPN</c>).</summary>
    Propn = 12,

    /// <summary>Punctuation (<c>PUNCT</c>).</summary>
    Punct = 13,

    /// <summary>Subordinating conjunction (<c>SCONJ</c>).</summary>
    Sconj = 14,

    /// <summary>Symbol (<c>SYM</c>).</summary>
    Sym = 15,

    /// <summary>Verb (<c>VERB</c>).</summary>
    Verb = 16,

    /// <summary>Other (<c>X</c>).</summary>
    X = 17,
}

/// <summary>The names of the tags.</summary>
public static class UposTags
{
    /// <summary>Reads a tag from its name (<c>NOUN</c>), in any case.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.InvalidArgument"/>: no tag has the name.</exception>
    public static Upos Parse(string name)
    {
        unsafe
        {
            return (Upos)Names.Parse(name, nameof(name), &Native.litsea_upos_parse);
        }
    }

    /// <summary>The name of a tag, such as <c>NOUN</c>, which <see cref="Parse"/> reads; null for <see cref="Upos.None"/> and for a value that is no tag.</summary>
    public static string? GetName(Upos tag)
    {
        unsafe
        {
            return Utf8Arg.FromStatic(Native.litsea_upos_name((uint)tag));
        }
    }
}

/// <summary>What the static classes of names share.</summary>
internal static class Names
{
    /// <summary>Reads a value from its name with a parse function of the C API.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="name"/> has a lone surrogate.</exception>
    /// <exception cref="LitseaException">No value has the name.</exception>
    internal static unsafe uint Parse(string name, string parameterName, delegate*<byte*, nuint, uint*, out nint, uint> parse)
    {
        using var arg = new Utf8Arg(name, parameterName);
        uint value;
        uint status;
        nint error;
        fixed (byte* p = arg)
        {
            status = parse(p, arg.Length, &value, out error);
        }
        LitseaException.ThrowIfFailed(status, error);
        return value;
    }
}
