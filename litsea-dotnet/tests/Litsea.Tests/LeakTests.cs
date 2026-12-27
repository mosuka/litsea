using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

/// <summary>
/// The memory of the library is not seen by the garbage collector of .NET:
/// an object the package forgets to free stays for good. These tests call
/// what makes such objects many times, and fail when the memory in use from
/// malloc has grown by more than a few MiB, which is less than what the objects
/// would take if none were freed. They ask glibc for that memory, so they run on
/// Linux. (As in litsea-go/leak_linux_test.go.) They run alone, so that the
/// other tests do not grow the memory meanwhile.
/// </summary>
[Collection(nameof(MeasuresTheMemory))]
public sealed partial class LeakTests(ITestOutputHelper output) : IDisposable
{
    private const long Mebibyte = 1 << 20;

    private readonly TempDirectory temp = new();

    public void Dispose() => temp.Dispose();

    /// <summary>The <c>struct mallinfo2</c> of glibc.</summary>
    [StructLayout(LayoutKind.Sequential)]
    private struct MallocInfo
    {
        public nuint Arena, OrdBlks, SmBlks, HBlks, HBlkHd, USmBlks, FSmBlks, UOrdBlks, FOrdBlks, KeepCost;
    }

    [LibraryImport("libc.so.6")]
    private static partial MallocInfo mallinfo2();

    /// <summary>The bytes the process holds from malloc, which the garbage collector does not use for its heap.</summary>
    private static long MallocInUse()
    {
        MallocInfo info = mallinfo2();
        return (long)(info.UOrdBlks + info.HBlkHd);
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

    /// <summary>
    /// Asserts that what the calls make is freed: a round of calls grows the
    /// memory in use by less than 2 MiB. What is made once (the buffers of the
    /// library, the code the runtime compiles) can grow it by more, at any
    /// time, so there are up to three rounds: what is not freed grows it in
    /// each. A tenth as many calls run first, which make most of what is made
    /// once.
    /// </summary>
    private void AssertFreed(string what, int calls, Action call)
    {
        if (!OperatingSystem.IsLinux())
        {
            Assert.Skip("the memory in use is read from glibc");
        }
        for (int i = 0; i < calls / 10; i++)
        {
            call();
        }
        Collect();
        long grown = 0;
        for (int round = 0; round < 3; round++)
        {
            var watch = Stopwatch.StartNew();
            long before = MallocInUse();
            for (int i = 0; i < calls; i++)
            {
                call();
            }
            Collect();
            grown = MallocInUse() - before;
            output.WriteLine($"{what}: the memory grew by {grown / (double)Mebibyte:F1} MiB over {calls} calls ({watch.ElapsedMilliseconds} ms)");
            if (grown < 2 * Mebibyte)
            {
                return;
            }
        }
        Assert.Fail($"the memory grew by {grown / (double)Mebibyte:F1} MiB over {calls} calls: {what} are not freed");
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
        AssertFreed("the results", 1000, () => segmenter.SegmentWithPos(Text));
    }

    [Fact]
    public void The_results_of_batches_are_freed()
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        string[] texts = [Text, Text, Text, Text];
        AssertFreed("the results of batches", 300, () => segmenter.SegmentBatch(texts));
    }

    [Fact]
    public void The_errors_are_freed()
    {
        // An error that is not freed takes some tens of bytes.
        AssertFreed("the errors", 100000, () => Failing(() => Languages.Parse("klingon")));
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
        AssertFreed("the user dictionaries", 50, () =>
        {
            Failing(() => Segmenter.OpenBytes(Language.Japanese, [], options));
            Failing(() => Segmenter.OpenBytes(Language.Japanese, [], refused));
        });
    }

    [Fact]
    public void The_segmenters_are_freed()
    {
        byte[] model = File.ReadAllBytes(JapaneseModel);
        AssertFreed("the segmenters", 10, () =>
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
        // time, as Dispose does.
        byte[] model = File.ReadAllBytes(JapaneseModel);
        AssertFreed("the segmenters left to the garbage collector", 10, () =>
        {
            Segmenter.OpenBytes(Language.Japanese, model).Segment(JapaneseText);
            Collect();
        });
    }

    [Fact]
    public void The_cancel_tokens_are_freed()
    {
        // The training is refused, and leaves its token, of some tens of bytes.
        string model = temp.File("japanese.model");
        AssertFreed("the cancel tokens", 100000, () => Failing(() => Trainer.TrainSegmentation(Language.Japanese, [], model)));
    }

    [Fact]
    public void The_metrics_are_freed()
    {
        // So small that a training is over at once. Its metrics, with every
        // tag, take about 2 KiB.
        string corpus = temp.File("corpus.txt");
        File.WriteAllText(corpus, "ab/ADJ b/ADP c/ADV d/AUX e/CCONJ f/DET g/INTJ h/NOUN i/NUM j/PART k/PRON l/PROPN m/PUNCT n/SCONJ o/SYM p/VERB q/X\n");
        string model = temp.File("english.model");
        AssertFreed("the metrics", 4000, () => Trainer.TrainPos(Language.English, [corpus], model, epochs: 1));
    }
}
