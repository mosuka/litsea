using System.Runtime.InteropServices;
using Litsea.Interop;

namespace Litsea;

/// <summary>
/// Trains a segmentation model (AdaBoost) from the features
/// <see cref="FeatureExtractor.Extract"/> wrote. <see cref="Dispose"/> frees
/// it.
/// </summary>
/// <remarks>
/// Its calls take turns: a call waits for the one that is running. A call
/// that is running when the trainer is disposed goes on to its end; one that
/// starts later throws <see cref="ObjectDisposedException"/>.
/// </remarks>
public sealed class Trainer : IDisposable
{
    private readonly Lock turn = new();
    private readonly TrainerHandle handle;

    /// <summary>
    /// Reads the features at <paramref name="featuresPath"/>. A training stops
    /// after <paramref name="numIterations"/> rounds, or when the best
    /// feature that is left is not better than <paramref name="threshold"/>.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="featuresPath"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="numIterations"/> is negative.</exception>
    /// <exception cref="ArgumentException"><paramref name="featuresPath"/> has a lone surrogate.</exception>
    /// <exception cref="LitseaException">
    /// Of the kind <see cref="LitseaErrorKind.IO"/> when the features cannot be
    /// read, and <see cref="LitseaErrorKind.Parse"/> when they are malformed.
    /// </exception>
    public Trainer(double threshold, int numIterations, string featuresPath)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(numIterations);
        ArgumentNullException.ThrowIfNull(featuresPath);
        LitseaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(featuresPath, nameof(featuresPath));
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.litsea_trainer_new(threshold, (nuint)numIterations, p, arg.Length, out handle, out error);
            }
        }
        Training.ThrowIfNotMade(status, handle, error);
    }

    /// <summary>
    /// Loads a model, from what <see cref="Segmenter.OpenUri"/> takes, for the
    /// training to go on from.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="uri"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    /// <exception cref="LitseaException">The model cannot be read, or is not one of this trainer.</exception>
    public void LoadModel(string uri)
    {
        byte[] model = Utf8Arg.Encode(uri, nameof(uri));
        lock (turn)
        {
            unsafe
            {
                Training.LoadModel(model, (p, length) =>
                {
                    uint status = Native.litsea_trainer_load_model(handle, p, length, out nint error);
                    return (status, error);
                });
            }
        }
    }

    /// <summary>
    /// Trains the model, writes it to the file <paramref name="modelPath"/>,
    /// and returns how well it fits the features. The call returns when the
    /// training is over.
    /// </summary>
    /// <remarks>
    /// When <paramref name="cancellationToken"/> is cancelled, the training
    /// stops at its next round, and the model is written as far as it was
    /// trained: the call returns its metrics, and the token tells that the
    /// training was cut short. A token that is cancelled before the training
    /// starts, or before it has learned anything, throws
    /// <see cref="OperationCanceledException"/>, and no model is written.
    /// </remarks>
    /// <exception cref="ArgumentNullException"><paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="modelPath"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">Of the kind <see cref="LitseaErrorKind.IO"/> when the model cannot be written.</exception>
    public BinaryMetrics Train(string modelPath, CancellationToken cancellationToken = default)
    {
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        lock (turn)
        {
            LitseaBinaryMetrics metrics = Training.Run((CancelTokenHandle cancel, out LitseaBinaryMetrics result, out nint error) =>
            {
                unsafe
                {
                    fixed (byte* p = model)
                    {
                        LitseaBinaryMetrics m;
                        uint status = Native.litsea_trainer_train(handle, cancel, p, (nuint)model.Length, &m, out error);
                        result = m;
                        return status;
                    }
                }
            }, cancellationToken);
            return BinaryMetrics.Of(metrics);
        }
    }

    /// <summary>
    /// Frees the trainer. A training that is running goes on to its end, and
    /// a call that starts later throws <see cref="ObjectDisposedException"/>.
    /// A second call does nothing.
    /// </summary>
    public void Dispose() => handle.Dispose();
}

/// <summary>
/// Trains a model with any labels (averaged perceptron) from the features
/// <see cref="FeatureExtractor.Extract"/> wrote. <see cref="Dispose"/> frees
/// it. Its calls take turns, as those of <see cref="Trainer"/> do.
/// </summary>
public sealed class PerceptronTrainer : IDisposable
{
    private readonly Lock turn = new();
    private readonly PerceptronTrainerHandle handle;

    /// <summary>The lock the calls take turns with, which a test holds to see that a call waits.</summary>
    internal Lock Turn => turn;

    /// <summary>
    /// Reads the features at <paramref name="featuresPath"/>. A training goes
    /// over them <paramref name="numEpochs"/> times. It fails as the
    /// constructor of <see cref="Trainer"/> does.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="featuresPath"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="numEpochs"/> is negative.</exception>
    /// <exception cref="ArgumentException"><paramref name="featuresPath"/> has a lone surrogate.</exception>
    /// <exception cref="LitseaException">The features cannot be read, or are malformed.</exception>
    public PerceptronTrainer(int numEpochs, string featuresPath)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(numEpochs);
        ArgumentNullException.ThrowIfNull(featuresPath);
        LitseaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(featuresPath, nameof(featuresPath));
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.litsea_perceptron_trainer_new((nuint)numEpochs, p, arg.Length, out handle, out error);
            }
        }
        Training.ThrowIfNotMade(status, handle, error);
    }

    /// <summary>Loads a model for the training to go on from, as <see cref="Trainer.LoadModel"/> does.</summary>
    /// <exception cref="ArgumentNullException"><paramref name="uri"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="uri"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    /// <exception cref="LitseaException">The model cannot be read, or is not one of this trainer.</exception>
    public void LoadModel(string uri)
    {
        byte[] model = Utf8Arg.Encode(uri, nameof(uri));
        lock (turn)
        {
            unsafe
            {
                Training.LoadModel(model, (p, length) =>
                {
                    uint status = Native.litsea_perceptron_trainer_load_model(handle, p, length, out nint error);
                    return (status, error);
                });
            }
        }
    }

    /// <summary>
    /// Trains the model, writes it to the file <paramref name="modelPath"/>,
    /// and returns how well it fits the features. The token and the failures
    /// are those of <see cref="Trainer.Train"/>.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="modelPath"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">The model cannot be written.</exception>
    public MulticlassMetrics Train(string modelPath, CancellationToken cancellationToken = default)
    {
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        lock (turn)
        {
            nint metrics = Training.Run((CancelTokenHandle cancel, out nint result, out nint error) =>
            {
                unsafe
                {
                    fixed (byte* p = model)
                    {
                        return Native.litsea_perceptron_trainer_train(handle, cancel, p, (nuint)model.Length, out result, out error);
                    }
                }
            }, cancellationToken);
            return MulticlassMetrics.Take(metrics);
        }
    }

    /// <summary>Frees the trainer, as <see cref="Trainer.Dispose"/> does.</summary>
    public void Dispose() => handle.Dispose();
}

/// <summary>
/// Trains a model that segments and tags, from the features
/// <see cref="FeatureExtractor.ExtractTwoStage"/> wrote: a perceptron for the
/// boundaries, and one for the tags. It trains once. <see cref="Dispose"/>
/// frees it. Its calls take turns, as those of <see cref="Trainer"/> do.
/// </summary>
public sealed class TwoStageTrainer : IDisposable
{
    /// <summary>The dominance a trainer has when none is given (<c>LITSEA_DEFAULT_DOMINANCE</c>).</summary>
    public const double DefaultDominance = 0.99;

    private readonly Lock turn = new();
    private readonly TwoStageTrainerHandle handle;

    /// <summary>
    /// Reads the features <see cref="FeatureExtractor.ExtractTwoStage"/> wrote
    /// with the prefix <paramref name="featuresPrefix"/>. A training goes over
    /// them <paramref name="numEpochs"/> times. <paramref name="dominance"/> is
    /// the share, more than 0.5 and at most 1.0, of its places in the corpus
    /// in which a word must have one tag to always get that tag.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="featuresPrefix"/> is null.</exception>
    /// <exception cref="ArgumentOutOfRangeException"><paramref name="numEpochs"/> is negative.</exception>
    /// <exception cref="ArgumentException"><paramref name="featuresPrefix"/> has a lone surrogate.</exception>
    /// <exception cref="LitseaException">
    /// The features cannot be read or are malformed, or, of the kind
    /// <see cref="LitseaErrorKind.InvalidArgument"/>, the dominance is out of
    /// its range.
    /// </exception>
    public TwoStageTrainer(int numEpochs, string featuresPrefix, double dominance = DefaultDominance)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(numEpochs);
        ArgumentNullException.ThrowIfNull(featuresPrefix);
        LitseaLibrary.EnsureCompatible();
        using var arg = new Utf8Arg(featuresPrefix, nameof(featuresPrefix));
        uint status;
        nint error;
        unsafe
        {
            fixed (byte* p = arg)
            {
                status = Native.litsea_two_stage_trainer_new((nuint)numEpochs, dominance, p, arg.Length, out handle, out error);
            }
        }
        Training.ThrowIfNotMade(status, handle, error);
    }

    /// <summary>Whether the trainer can still train: false once it has. It waits for a training that is running.</summary>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    public bool IsAvailable
    {
        get
        {
            lock (turn)
            {
                return Native.litsea_two_stage_trainer_is_available(handle) != 0;
            }
        }
    }

    /// <summary>
    /// Trains the two stages, writes the model to the file
    /// <paramref name="modelPath"/>, and returns how well each stage fits the
    /// features. The token and the failures are those of
    /// <see cref="Trainer.Train"/>. A second call fails with
    /// <see cref="LitseaErrorKind.InvalidArgument"/>: make a new trainer to
    /// train again.
    /// </summary>
    /// <exception cref="ArgumentNullException"><paramref name="modelPath"/> is null.</exception>
    /// <exception cref="ArgumentException"><paramref name="modelPath"/> has a lone surrogate.</exception>
    /// <exception cref="ObjectDisposedException">The trainer was disposed.</exception>
    /// <exception cref="OperationCanceledException">The token was cancelled before the training learned anything.</exception>
    /// <exception cref="LitseaException">The model cannot be written, or the trainer has trained already.</exception>
    public TwoStageMetrics Train(string modelPath, CancellationToken cancellationToken = default)
    {
        byte[] model = Utf8Arg.Encode(modelPath, nameof(modelPath));
        lock (turn)
        {
            (nint segmentation, nint tagging) = Training.Run((CancelTokenHandle cancel, out (nint, nint) result, out nint error) =>
            {
                unsafe
                {
                    fixed (byte* p = model)
                    {
                        uint status = Native.litsea_two_stage_trainer_train(handle, cancel, p, (nuint)model.Length, out nint stage1, out nint stage2, out error);
                        result = (stage1, stage2);
                        return status;
                    }
                }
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
    }

    /// <summary>Frees the trainer, as <see cref="Trainer.Dispose"/> does.</summary>
    public void Dispose() => handle.Dispose();
}

/// <summary>A training function of the C API, called with a cancel token.</summary>
internal delegate uint TrainCall<T>(CancelTokenHandle cancel, out T result, out nint error);

/// <summary>A call of the C API that reads a string, as a pointer and a length.</summary>
internal unsafe delegate (uint Status, nint Error) TextCall(byte* text, nuint length);

/// <summary>What the trainers share.</summary>
internal static class Training
{
    /// <summary>Throws the failure of a constructor of the C API, and disposes the handle it did not make.</summary>
    internal static void ThrowIfNotMade(uint status, SafeHandle handle, nint error)
    {
        if (status != 0)
        {
            handle.Dispose();
            LitseaException.ThrowIfFailed(status, error);
        }
    }

    /// <summary>Calls a function that loads a model, with the UTF-8 of its URI.</summary>
    internal static unsafe void LoadModel(byte[] uri, TextCall load)
    {
        uint status;
        nint error;
        fixed (byte* p = uri)
        {
            (status, error) = load(p, (nuint)uri.Length);
        }
        LitseaException.ThrowIfFailed(status, error);
    }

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
        uint status = Native.litsea_cancel_token_new(out CancelTokenHandle token, out nint error);
        ThrowIfNotMade(status, token, error);
        using (token)
        {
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
