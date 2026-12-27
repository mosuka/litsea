using Litsea.Interop;

namespace Litsea;

/// <summary>How well a model of <see cref="Trainer.TrainAdaBoost"/> fits its corpora: each instance is a place, and a positive is a boundary.</summary>
/// <param name="Accuracy">The share of right predictions, in percent.</param>
/// <param name="Precision">The share of right ones among the predicted boundaries, in percent.</param>
/// <param name="Recall">The share of the boundaries that were predicted, in percent.</param>
/// <param name="NumInstances">The number of instances: the sum of the four counts after it.</param>
/// <param name="TruePositives">The number of boundaries that were predicted.</param>
/// <param name="FalsePositives">The number of predicted boundaries that are none.</param>
/// <param name="FalseNegatives">The number of boundaries that were not predicted.</param>
/// <param name="TrueNegatives">The number of places without a boundary that were predicted so.</param>
public sealed record BinaryMetrics(
    double Accuracy,
    double Precision,
    double Recall,
    long NumInstances,
    long TruePositives,
    long FalsePositives,
    long FalseNegatives,
    long TrueNegatives)
{
    internal static BinaryMetrics Of(in LitseaBinaryMetrics m) => new(
        m.Accuracy,
        m.Precision,
        m.Recall,
        (long)m.NumInstances,
        (long)m.TruePositives,
        (long)m.FalsePositives,
        (long)m.FalseNegatives,
        (long)m.TrueNegatives);
}

/// <summary>The numbers of one class of <see cref="MulticlassMetrics"/>.</summary>
/// <param name="Label">The label of the class.</param>
/// <param name="Correct">The number of instances of the class that were predicted as it.</param>
/// <param name="Predicted">The number of instances that were predicted as the class.</param>
/// <param name="Gold">The number of instances of the class.</param>
public sealed record ClassCount(string Label, long Correct, long Predicted, long Gold);

/// <summary>How well a model with several classes fits its corpora.</summary>
/// <param name="Accuracy">The share of right predictions, in percent.</param>
/// <param name="MacroPrecision">The mean of the precisions of the classes, in percent.</param>
/// <param name="MacroRecall">The mean of the recalls of the classes, in percent.</param>
/// <param name="NumInstances">The number of instances.</param>
/// <param name="Classes">The numbers of each class, in the order of their labels.</param>
public sealed record MulticlassMetrics(
    double Accuracy,
    double MacroPrecision,
    double MacroRecall,
    long NumInstances,
    IReadOnlyList<ClassCount> Classes)
{
    /// <summary>Makes metrics of the library into a .NET value, and frees them.</summary>
    internal static unsafe MulticlassMetrics Take(nint metrics)
    {
        try
        {
            LitseaMulticlassScores scores = Native.litsea_multiclass_metrics_scores(metrics);
            LitseaClassCounts counts = Native.litsea_multiclass_metrics_classes(metrics);
            var classes = new ClassCount[checked((int)counts.Len)];
            for (int i = 0; i < classes.Length; i++)
            {
                LitseaClassCount count = counts.Ptr[i];
                classes[i] = new ClassCount(Utf8Arg.ToManaged(count.Label), (long)count.Correct, (long)count.Predicted, (long)count.Gold);
            }
            return new MulticlassMetrics(scores.Accuracy, scores.MacroPrecision, scores.MacroRecall, (long)scores.NumInstances, classes);
        }
        finally
        {
            Native.litsea_multiclass_metrics_free(metrics);
        }
    }
}

/// <summary>How well each stage of a model of <see cref="Trainer.TrainPos"/> fits its corpora.</summary>
/// <param name="Segmentation">The metrics of the first stage, whose classes are <c>B</c>, a place where a word begins, and <c>O</c>, any other place.</param>
/// <param name="Tagging">The metrics of the second stage, whose classes are the tags.</param>
public sealed record TwoStageMetrics(MulticlassMetrics Segmentation, MulticlassMetrics Tagging);
