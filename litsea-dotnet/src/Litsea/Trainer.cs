using System.Runtime.InteropServices;
using Litsea.Interop;

namespace Litsea;

/// <summary>What separates the words of a corpus, which has one sentence per line.</summary>
public enum CorpusFormat
{
    /// <summary>It is read from each file: a corpus with a tab is <see cref="Tsv"/>. The default.</summary>
    Auto = 0,

    /// <summary>A space.</summary>
    Space = 1,

    /// <summary>A tab. A word can be or hold a space.</summary>
    Tsv = 2,
}

/// <summary>The features of the tagger of a POS model.</summary>
public enum FeatureSet
{
    /// <summary>Every feature: the best quality.</summary>
    Full = 1,

    /// <summary>The features of <see cref="Fast"/> and some more.</summary>
    Balanced = 2,

    /// <summary>The fewest features: the best throughput, and the default.</summary>
    Fast = 3,
}

/// <summary>The names of the feature sets.</summary>
public static class FeatureSets
{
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

/// <summary>
/// Trains models from corpora, and writes them to files. Each call reads the
/// corpora, trains and writes a finished model, and returns when it is done.
/// Trainings can run at the same time, each with a model file of its own.
/// </summary>
/// <remarks>
/// <para>
/// The corpora are files, trained on in the order of the list. A file that is
/// already in the place of the model stays until the new model is complete, and
/// one that is no model is not replaced.
/// </para>
/// <para>
/// When the <see cref="CancellationToken"/> is cancelled, the training stops
/// soon, and the model is written as far as it was trained: the call returns
/// its metrics, and the token tells that the training was cut short. A token
/// that is cancelled before the training starts, or before it has learned
/// anything, throws <see cref="OperationCanceledException"/>, and no model is
/// written.
/// </para>
/// </remarks>
public static class Trainer
{
    /// <summary>
    /// Trains a segmentation model with an averaged perceptron. The bundled
    /// segmentation models are trained this way.
    /// </summary>
    /// <param name="language">The language of the corpora.</param>
    /// <param name="corpora">The paths of the corpora.</param>
    /// <param name="modelPath">Where to write the model.</param>
    /// <param name="epochs">How many times to go through the corpora.</param>
    /// <param name="prune">
    /// How many features to keep, those with the largest weights. The model is
    /// then trained a second time, with these alone. 0 keeps all of them.
    /// </param>
    /// <param name="tagFree">
    /// Whether to leave out the features that read the boundaries decided
    /// before. The model is then faster, and for a language written with spaces
    /// about as good.
    /// </param>
    /// <param name="format">How the corpora are written.</param>
    /// <param name="cancellationToken">Stops the training: see the remarks of the class.</param>
    /// <returns>
    /// How well the model fits the corpora. The classes are <c>B</c>, a place
    /// where a word begins, and <c>O</c>, any other place.
    /// </returns>
    /// <exception cref="ArgumentNullException"><paramref name="corpora"/>, one of its paths or <paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="epochs"/> or <paramref name="prune"/> is negative.</exception>
    /// <exception cref="ArgumentException">A path has a lone surrogate.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">
    /// Of the kind <see cref="LitseaErrorKind.IO"/> when a corpus cannot be read
    /// or the model cannot be written, <see cref="LitseaErrorKind.Parse"/> for
    /// a corpus that is malformed, and
    /// <see cref="LitseaErrorKind.InvalidArgument"/> for a language, a corpus or
    /// an option that a training cannot use.
    /// </exception>
    public static MulticlassMetrics TrainSegmentation(
        Language language,
        IReadOnlyList<string> corpora,
        string modelPath,
        int epochs = 10,
        int prune = 0,
        bool tagFree = false,
        CorpusFormat format = CorpusFormat.Auto,
        CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(epochs);
        ArgumentOutOfRangeException.ThrowIfNegative(prune);
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        using var paths = new Utf8Texts(corpora, nameof(corpora));
        var options = new LitseaSegmentationOptions
        {
            Epochs = (nuint)epochs,
            Prune = (nuint)prune,
            Format = (uint)format,
            TagFree = tagFree ? (byte)1 : (byte)0,
        };
        nint metrics = Training.Run((CancelTokenHandle cancel, out nint result, out nint error) =>
        {
            uint status;
            unsafe
            {
                (status, result, error) = paths.Call((strings, count) =>
                {
                    fixed (byte* p = model)
                    {
                        uint s = Native.litsea_train_segmentation((uint)language, strings, count, p, (nuint)model.Length, in options, cancel, out nint m, out nint e);
                        return (s, m, e);
                    }
                });
            }
            return status;
        }, cancellationToken);
        return MulticlassMetrics.Take(metrics);
    }

    /// <summary>
    /// Trains a model that segments and tags. Every word of the corpora must
    /// have a UPOS tag (<c>word/NOUN</c>).
    /// </summary>
    /// <param name="language">The language of the corpora.</param>
    /// <param name="corpora">The paths of the corpora.</param>
    /// <param name="modelPath">Where to write the model.</param>
    /// <param name="epochs">How many times to go through the corpora.</param>
    /// <param name="featureSet">The features of the tagger.</param>
    /// <param name="dominance">
    /// The share of its occurrences, more than 0.5 and at most 1.0, that the
    /// most frequent tag of a word needs for the word to be tagged without the
    /// classifier.
    /// </param>
    /// <param name="format">How the corpora are written.</param>
    /// <param name="cancellationToken">Stops the training: see the remarks of the class.</param>
    /// <returns>How well the model fits the corpora: its boundaries, and its tags.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="corpora"/>, one of its paths or <paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="epochs"/> is negative.</exception>
    /// <exception cref="ArgumentException">A path has a lone surrogate.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">As for <see cref="TrainSegmentation"/>.</exception>
    public static TwoStageMetrics TrainPos(
        Language language,
        IReadOnlyList<string> corpora,
        string modelPath,
        int epochs = 10,
        FeatureSet featureSet = FeatureSet.Fast,
        double dominance = 0.99,
        CorpusFormat format = CorpusFormat.Auto,
        CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(epochs);
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        using var paths = new Utf8Texts(corpora, nameof(corpora));
        var options = new LitseaPosOptions
        {
            Epochs = (nuint)epochs,
            Dominance = dominance,
            FeatureSet = (uint)featureSet,
            Format = (uint)format,
        };
        (nint segmentation, nint tagging) = Training.Run((CancelTokenHandle cancel, out (nint, nint) result, out nint error) =>
        {
            uint status;
            unsafe
            {
                (status, result, error) = paths.Call((strings, count) =>
                {
                    fixed (byte* p = model)
                    {
                        uint s = Native.litsea_train_pos((uint)language, strings, count, p, (nuint)model.Length, in options, cancel, out nint stage1, out nint stage2, out nint e);
                        return (s, (stage1, stage2), e);
                    }
                });
            }
            return status;
        }, cancellationToken);
        MulticlassMetrics first;
        try
        {
            first = MulticlassMetrics.Take(segmentation);
        }
        catch
        {
            Native.litsea_multiclass_metrics_free(tagging);
            throw;
        }
        return new TwoStageMetrics(first, MulticlassMetrics.Take(tagging));
    }

    /// <summary>
    /// Trains a segmentation model by boosting (AdaBoost), one feature per
    /// round. It is better than <see cref="TrainSegmentation"/> for a model of a
    /// few kilobytes.
    /// </summary>
    /// <param name="language">The language of the corpora.</param>
    /// <param name="corpora">The paths of the corpora.</param>
    /// <param name="modelPath">Where to write the model.</param>
    /// <param name="iterations">The largest number of rounds.</param>
    /// <param name="threshold">The training stops when no feature is better than chance by this much.</param>
    /// <param name="tagFree">As for <see cref="TrainSegmentation"/>.</param>
    /// <param name="baseModel">
    /// A model to go on from, from what <see cref="Segmenter.OpenUri"/> takes,
    /// or null for none. It must come from this method: any other model, as the
    /// bundled ones, gets worse.
    /// </param>
    /// <param name="format">How the corpora are written.</param>
    /// <param name="cancellationToken">Stops the training: see the remarks of the class.</param>
    /// <returns>How well the model fits the corpora.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="corpora"/>, one of its paths or <paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="iterations"/> is negative.</exception>
    /// <exception cref="ArgumentException">A path has a lone surrogate.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">As for <see cref="TrainSegmentation"/>, or the base model cannot be read.</exception>
    public static BinaryMetrics TrainAdaBoost(
        Language language,
        IReadOnlyList<string> corpora,
        string modelPath,
        int iterations = 100,
        double threshold = 0.01,
        bool tagFree = false,
        string? baseModel = null,
        CorpusFormat format = CorpusFormat.Auto,
        CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(iterations);
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        byte[] from = baseModel is null ? [] : Utf8Arg.Encode(baseModel, nameof(baseModel));
        using var paths = new Utf8Texts(corpora, nameof(corpora));
        var options = new LitseaAdaBoostOptions
        {
            Iterations = (nuint)iterations,
            Threshold = threshold,
            Format = (uint)format,
            TagFree = tagFree ? (byte)1 : (byte)0,
        };
        LitseaBinaryMetrics metrics = Training.Run((CancelTokenHandle cancel, out LitseaBinaryMetrics result, out nint error) =>
        {
            uint status;
            unsafe
            {
                (status, result, error) = paths.Call((strings, count) =>
                {
                    fixed (byte* p = model)
                    fixed (byte* b = &MemoryMarshal.GetArrayDataReference(from)) // not null for an empty name
                    {
                        LitseaBinaryMetrics m;
                        uint s = Native.litsea_train_adaboost((uint)language, strings, count, p, (nuint)model.Length, in options, baseModel is null ? null : b, (nuint)from.Length, cancel, &m, out nint e);
                        return (s, m, e);
                    }
                });
            }
            return status;
        }, cancellationToken);
        return BinaryMetrics.Of(metrics);
    }
}

/// <summary>A training function of the C API, called with a cancel token.</summary>
internal delegate uint TrainCall<T>(CancelTokenHandle cancel, out T result, out nint error);

/// <summary>What the trainings share.</summary>
internal static class Training
{
    /// <summary>
    /// Runs a training with a cancel token of the library, which
    /// <paramref name="cancellationToken"/> cancels, and returns what it made.
    /// </summary>
    /// <exception cref="OperationCanceledException">
    /// <paramref name="cancellationToken"/> was cancelled before the training
    /// started, or the training failed after it was cancelled: the library
    /// does not write a model that learned nothing, and its error, which is
    /// the inner exception, does not say that the training was cancelled.
    /// </exception>
    /// <exception cref="LitseaException">The training failed.</exception>
    internal static T Run<T>(TrainCall<T> train, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        LitseaLibrary.EnsureCompatible();
        uint status = Native.litsea_cancel_token_new(out CancelTokenHandle token, out nint error);
        using (token)
        {
            LitseaException.ThrowIfFailed(status, error);
            T result;
            uint trained;
            nint trainError;
            // Disposing the registration waits for a cancel that is running,
            // so the token is not disposed under it.
            using (cancellationToken.Register(static t => Native.litsea_cancel_token_cancel((CancelTokenHandle)t!), token))
            {
                trained = train(token, out result, out trainError);
            }
            if (trained != 0 && cancellationToken.IsCancellationRequested)
            {
                throw new OperationCanceledException(
                    "The training was cancelled, and failed: see the inner exception.",
                    LitseaException.Take(trained, trainError),
                    cancellationToken);
            }
            LitseaException.ThrowIfFailed(trained, trainError);
            return result;
        }
    }
}
