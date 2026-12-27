using System.Runtime.InteropServices;

namespace Litsea.Interop;

// The structs of the C API (litsea.h), with the layout of the header. The
// fields are read only for the time the object they come from is alive.

/// <summary>A <c>LitseaStr</c>: UTF-8 the library lends, without a NUL at its end.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LitseaStr
{
    public byte* Ptr;
    public nuint Len;
}

/// <summary>A <c>LitseaToken</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaToken
{
    public LitseaStr Surface;
    public nuint ByteStart;
    public nuint ByteEnd;
    public uint Pos;
}

/// <summary>A <c>LitseaTokens</c>: the tokens of one text, which the result owns.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LitseaTokens
{
    public LitseaToken* Ptr;
    public nuint Len;
}

/// <summary>A <c>LitseaSegmentationOptions</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaSegmentationOptions
{
    public nuint Epochs;
    public nuint Prune;
    public uint Format;
    public byte TagFree;
}

/// <summary>A <c>LitseaPosOptions</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaPosOptions
{
    public nuint Epochs;
    public double Dominance;
    public uint FeatureSet;
    public uint Format;
}

/// <summary>A <c>LitseaAdaBoostOptions</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaAdaBoostOptions
{
    public nuint Iterations;
    public double Threshold;
    public uint Format;
    public byte TagFree;
}

/// <summary>A <c>LitseaBinaryMetrics</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaBinaryMetrics
{
    public double Accuracy;
    public double Precision;
    public double Recall;
    public nuint NumInstances;
    public nuint TruePositives;
    public nuint FalsePositives;
    public nuint FalseNegatives;
    public nuint TrueNegatives;
}

/// <summary>A <c>LitseaMulticlassScores</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaMulticlassScores
{
    public double Accuracy;
    public double MacroPrecision;
    public double MacroRecall;
    public nuint NumInstances;
}

/// <summary>A <c>LitseaClassCount</c>.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct LitseaClassCount
{
    public LitseaStr Label;
    public nuint Correct;
    public nuint Predicted;
    public nuint Gold;
}

/// <summary>A <c>LitseaClassCounts</c>: the classes of metrics, which the metrics own.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct LitseaClassCounts
{
    public LitseaClassCount* Ptr;
    public nuint Len;
}
