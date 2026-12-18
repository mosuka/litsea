using Litsea.Interop;

namespace Litsea;

/// <summary>How a corpus is written.</summary>
public enum CorpusFormat
{
    /// <summary>One sentence per line, with a space between the words.</summary>
    PlainText = 0,

    /// <summary>One sentence per line, with a tab between the words, which can be or hold spaces.</summary>
    Tsv = 1,
}

/// <summary>The features the second stage of a two-stage model is trained with.</summary>
public enum FeatureSet
{
    /// <summary>Every feature.</summary>
    Full = 1,

    /// <summary>The features of <see cref="Fast"/> and some more.</summary>
    Balanced = 2,

    /// <summary>The fewest features, and the default.</summary>
    Fast = 3,
}

/// <summary>The names of the feature sets.</summary>
public static class FeatureSets
{
    /// <summary>The feature set a training uses when none is given (<c>LITSEA_DEFAULT_FEATURE_SET</c>).</summary>
    public const FeatureSet Default = FeatureSet.Fast;

    /// <summary>Reads a feature set from its name (<c>fast</c>), in any case.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="name"/> is null.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.InvalidArgument"/>: no feature set has the name.</exception>
    public static FeatureSet Parse(string name)
    {
        unsafe
        {
            return (FeatureSet)Names.Parse(name, nameof(name), &Native.litsea_feature_set_parse);
        }
    }

    /// <summary>The name of a feature set, such as <c>fast</c>, which <see cref="Parse"/> reads; null for a value that is no feature set.</summary>
    public static string? GetName(FeatureSet featureSet)
    {
        unsafe
        {
            return Utf8Arg.FromStatic(Native.litsea_feature_set_name((uint)featureSet));
        }
    }
}

/// <summary>Extracts the features a trainer reads from a corpus.</summary>
public static class FeatureExtractor
{
    /// <summary>
    /// Reads a corpus and writes the features of a segmentation model to
    /// <paramref name="featuresPath"/>, which <see cref="Trainer"/> and
    /// <see cref="PerceptronTrainer"/> read. <paramref name="tagFree"/> leaves
    /// out the features that depend on the boundaries found before a place,
    /// which makes a smaller and faster model.
    /// </summary>
    /// <exception cref="ArgumentNullException">A path is null.</exception>
    /// <exception cref="ArgumentException">A path has a lone surrogate.</exception>
    /// <exception cref="LitseaException">
    /// Of the kind <see cref="LitseaErrorKind.IO"/> when a file cannot be read
    /// or written, and <see cref="LitseaErrorKind.InvalidArgument"/> for a
    /// language or a format that is not valid.
    /// </exception>
    public static void Extract(Language language, string corpusPath, string featuresPath, CorpusFormat format = CorpusFormat.PlainText, bool tagFree = false)
    {
        ArgumentNullException.ThrowIfNull(corpusPath);
        ArgumentNullException.ThrowIfNull(featuresPath);
        using var corpus = new Utf8Arg(corpusPath, nameof(corpusPath));
        using var features = new Utf8Arg(featuresPath, nameof(featuresPath));
        using ExtractorHandle extractor = NewExtractor(language);
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* c = corpus)
            fixed (byte* f = features)
            {
                status = Native.litsea_extractor_extract(extractor, c, corpus.Length, f, features.Length, (uint)format, tagFree ? (byte)1 : (byte)0, out error);
            }
        }
        LitseaException.ThrowIfFailed(status, error);
    }

    /// <summary>
    /// Reads a tagged corpus, whose words are written <c>word/TAG</c>, and
    /// writes the features of a model that segments and tags to the files
    /// <c>&lt;outputPrefix&gt;.stage1</c>, <c>&lt;outputPrefix&gt;.stage2</c>
    /// and <c>&lt;outputPrefix&gt;.lexicon</c>, which
    /// <see cref="TwoStageTrainer"/> reads. <paramref name="featureSet"/> sets
    /// the features of the second stage.
    /// </summary>
    /// <exception cref="ArgumentNullException">A path is null.</exception>
    /// <exception cref="ArgumentException">A path has a lone surrogate.</exception>
    /// <exception cref="LitseaException">
    /// Of the kind <see cref="LitseaErrorKind.IO"/> when a file cannot be read
    /// or written, and <see cref="LitseaErrorKind.InvalidArgument"/> for a
    /// language, a feature set or a format that is not valid.
    /// </exception>
    public static void ExtractTwoStage(Language language, string corpusPath, string outputPrefix, FeatureSet featureSet = FeatureSets.Default, CorpusFormat format = CorpusFormat.PlainText)
    {
        ArgumentNullException.ThrowIfNull(corpusPath);
        ArgumentNullException.ThrowIfNull(outputPrefix);
        using var corpus = new Utf8Arg(corpusPath, nameof(corpusPath));
        using var prefix = new Utf8Arg(outputPrefix, nameof(outputPrefix));
        using ExtractorHandle extractor = NewExtractor(language);
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* c = corpus)
            fixed (byte* o = prefix)
            {
                status = Native.litsea_extractor_extract_two_stage(extractor, c, corpus.Length, o, prefix.Length, (uint)featureSet, (uint)format, out error);
            }
        }
        LitseaException.ThrowIfFailed(status, error);
    }

    private static ExtractorHandle NewExtractor(Language language)
    {
        LitseaLibrary.EnsureCompatible();
        uint status = Native.litsea_extractor_new((uint)language, out ExtractorHandle extractor, out nint error);
        if (status != 0)
        {
            extractor.Dispose();
            LitseaException.ThrowIfFailed(status, error);
        }
        return extractor;
    }
}
