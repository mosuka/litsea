using System.Diagnostics;
using System.Globalization;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

/// <summary>
/// The memory of the library is not seen by the garbage collector of .NET:
/// an object the package forgets to free stays for good. These tests call
/// what makes such objects many times, and fail when the resident memory of
/// the process has grown by what the objects would take if none were freed.
/// They read it from /proc, so they run on Linux. (As in
/// litsea-go/leak_linux_test.go.)
/// </summary>
/// <remarks>
/// What is compared is the growth of the resident memory less that of the
/// memory the garbage collector holds, which is not memory of the library.
/// The tests run alone, so that the other tests do not grow the memory
/// meanwhile.
/// </remarks>
[Collection(nameof(MeasuresTheMemory))]
public sealed class LeakTests(ITestOutputHelper output) : IDisposable
{
    private const long Mebibyte = 1 << 20;

    private readonly TempDirectory temp = new();

    public void Dispose() => temp.Dispose();

    private static long ResidentMemory()
    {
        string[] fields = File.ReadAllText("/proc/self/statm").Split(' ', StringSplitOptions.RemoveEmptyEntries);
        return long.Parse(fields[1], CultureInfo.InvariantCulture) * Environment.SystemPageSize;
    }

    private static void Collect()
    {
        for (int i = 0; i < 3; i++)
        {
            GC.Collect();
            GC.WaitForPendingFinalizers();
        }
        GC.Collect();
    }

    /// <summary>The memory the garbage collector holds for its heap.</summary>
    private static long CollectorMemory() => GC.GetGCMemoryInfo().TotalCommittedBytes;

    /// <summary>
    /// Asserts that the resident memory grows by less than
    /// <paramref name="limit"/> over the calls, less the growth of the memory
    /// of the garbage collector. A tenth as many calls run first, which make
    /// what is made once (the buffers of the library).
    /// </summary>
    private void AssertFreed(string what, int calls, long limit, Action call)
    {
        if (!OperatingSystem.IsLinux())
        {
            Assert.Skip("the resident memory is read from /proc");
        }
        var watch = Stopwatch.StartNew();
        for (int i = 0; i < calls / 10; i++)
        {
            call();
        }
        Collect();
        long before = ResidentMemory();
        long collectorBefore = CollectorMemory();
        for (int i = 0; i < calls; i++)
        {
            call();
        }
        Collect();
        long collectorGrowth = Math.Max(0, CollectorMemory() - collectorBefore);
        long grown = ResidentMemory() - before - collectorGrowth;
        output.WriteLine($"{what}: the memory grew by {grown / (double)Mebibyte:F1} MiB over {calls} calls ({watch.ElapsedMilliseconds} ms)");
        Assert.True(grown < limit, $"the memory grew by {grown / (double)Mebibyte:F1} MiB over {calls} calls: {what} are not freed");
    }

    /// <summary>Runs a call that fails with a failure of the library.</summary>
    private static void Failing(Action call)
    {
        try
        {
            call();
        }
        catch (LitseaException)
        {
        }
    }

    private static readonly string Text = string.Concat(Enumerable.Repeat("東京都に住んでいます。すもももももももものうち。", 10));

    [Fact]
    public void The_results_are_freed()
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        AssertFreed("the results", 5000, 16 * Mebibyte, () => segmenter.SegmentWithPos(Text));
    }

    [Fact]
    public void The_results_of_batches_are_freed()
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        string[] texts = [Text, Text, Text, Text];
        AssertFreed("the results of batches", 1500, 16 * Mebibyte, () => segmenter.SegmentBatch(texts));
    }

    [Fact]
    public void The_errors_are_freed()
    {
        // An error that is not freed takes some tens of bytes: 200000 of them
        // grow the memory by more than the limit.
        AssertFreed("the errors", 200000, 8 * Mebibyte, () => Failing(() => FeatureExtractor.Extract(Language.Japanese, "", "")));
    }

    [Fact]
    public void The_user_dictionaries_are_freed()
    {
        // Each its own from the first character: words that share a
        // beginning share memory.
        var words = Enumerable.Range(0, 200).Select(i => i.ToString(CultureInfo.InvariantCulture) + new string('語', 300)).ToList();
        var options = new SegmenterOptions();
        var refused = new SegmenterOptions { UserWordsGate = 2 };
        foreach (string word in words)
        {
            options.UserWords.Add(word);
            refused.UserWords.Add(word);
        }
        // The model is refused after the dictionary is made, and the gate
        // after the words are added.
        AssertFreed("the user dictionaries", 500, 64 * Mebibyte, () =>
        {
            Failing(() => Segmenter.OpenBytes(Language.Japanese, [], options));
            Failing(() => Segmenter.OpenBytes(Language.Japanese, [], refused));
        });
    }

    [Fact]
    public void The_segmenters_are_freed()
    {
        byte[] model = File.ReadAllBytes(JapaneseModel);
        AssertFreed("the segmenters", 60, 64 * Mebibyte, () =>
        {
            using Segmenter segmenter = Segmenter.OpenBytes(Language.Japanese, model);
        });
    }

    [Fact]
    public void Segmenters_that_are_not_disposed_are_freed_by_the_garbage_collector()
    {
        // The garbage collector does not see the memory of the library, so it
        // would let many segmenters wait for their finalizers, and their peak
        // would be measured: a collection after each call leaves one at a
        // time, as Dispose does. A segmenter that is not freed takes some
        // MiB, so 60 of them grow the memory far past the limit.
        byte[] model = File.ReadAllBytes(JapaneseModel);
        AssertFreed("the segmenters left to the garbage collector", 60, 64 * Mebibyte, () =>
        {
            Segmenter.OpenBytes(Language.Japanese, model).Segment(JapaneseText);
            Collect();
        });
    }

    [Fact]
    public void The_trainers_are_freed()
    {
        string prefix = temp.File("features");
        FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix);
        AssertFreed("the trainers", 400, 8 * Mebibyte, () =>
        {
            using var trainer = new TwoStageTrainer(1, prefix);
        });
    }

    [Fact]
    public void The_metrics_are_freed()
    {
        string features = temp.File("features.txt");
        FeatureExtractor.Extract(Language.Japanese, Corpus, features);
        string model = temp.File("model");
        using var trainer = new PerceptronTrainer(0, features);
        // The metrics of a training take about a KiB: 30000 of them grow the
        // memory by some tens of MiB when they are not freed.
        AssertFreed("the metrics", 30000, 4 * Mebibyte, () => trainer.Train(model, TestContext.Current.CancellationToken));
    }
}
