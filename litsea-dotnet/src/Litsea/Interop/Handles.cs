using System.Runtime.InteropServices;

namespace Litsea.Interop;

// The objects of the C API that .NET owns. Each handle frees its object with
// the free function of the C API, once: when it is disposed, or by the
// garbage collector when its owner was not disposed. A handle that a call is
// using is freed when the last such call returns (SafeHandle counts them), so
// disposing an object does not wait for the calls that use it. Until then a
// new call takes the disposed handle too, so an object whose calls overlap
// (Segmenter) turns away the calls that start after its Dispose itself.
//
// The constructors without arguments are those the generated marshalling
// code calls for an `out` handle.

/// <summary>A <c>LitseaUserDictionary</c>, which <see cref="Segmenter"/> makes while it loads a model, and disposes after.</summary>
internal sealed class UserDictionaryHandle : SafeHandle
{
    public UserDictionaryHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_user_dictionary_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaSegmenter</c>.</summary>
internal sealed class SegmenterHandle : SafeHandle
{
    public SegmenterHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_segmenter_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaExtractor</c>, which <see cref="FeatureExtractor"/> makes for a call and disposes after it.</summary>
internal sealed class ExtractorHandle : SafeHandle
{
    public ExtractorHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_extractor_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaCancelToken</c>, which a training makes for its call and disposes after it.</summary>
internal sealed class CancelTokenHandle : SafeHandle
{
    public CancelTokenHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_cancel_token_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaTrainer</c>.</summary>
internal sealed class TrainerHandle : SafeHandle
{
    public TrainerHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_trainer_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaPerceptronTrainer</c>.</summary>
internal sealed class PerceptronTrainerHandle : SafeHandle
{
    public PerceptronTrainerHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_perceptron_trainer_free(handle);
        return true;
    }
}

/// <summary>A <c>LitseaTwoStageTrainer</c>.</summary>
internal sealed class TwoStageTrainerHandle : SafeHandle
{
    public TwoStageTrainerHandle() : base(IntPtr.Zero, ownsHandle: true) { }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        Native.litsea_two_stage_trainer_free(handle);
        return true;
    }
}
