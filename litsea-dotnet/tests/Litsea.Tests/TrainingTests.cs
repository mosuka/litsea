using System.Reflection;
using System.Security.Cryptography;
using Litsea.Interop;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

public sealed class TrainingTests : IDisposable
{
    private readonly TempDirectory temp = new();

    /// <summary>The token that cancels the test.</summary>
    private static CancellationToken TestCancelled => TestContext.Current.CancellationToken;

    public void Dispose() => temp.Dispose();

    /// <summary>Asserts that the file is a model that segments and, when <paramref name="withPos"/> is set, tags.</summary>
    private static void AssertModel(string path, bool withPos)
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, path);
        Assert.Equal(JapaneseText, string.Concat(segmenter.Segment(JapaneseText)));
        Assert.Equal(withPos, segmenter.HasPos);
    }

    /// <summary>
    /// Asserts that the file is, byte for byte, the model the CLI trains under
    /// a name of litsea-c/tests/corpora/models.tsv.
    /// </summary>
    private static void AssertModelOfTheCli(string path, string name)
    {
        string[] columns = File.ReadAllLines(RepositoryFile("litsea-c", "tests", "corpora", "models.tsv"))
            .Select(line => line.Split('\t'))
            .Single(c => c[0] == name);
        string hash = Convert.ToHexStringLower(SHA256.HashData(File.ReadAllBytes(path)));
        Assert.True(hash == columns[3], $"the model is not that of `litsea train {columns[2]}`");
    }

    private static void AssertStage(MulticlassMetrics stage, IEnumerable<string> labels)
    {
        Assert.Equal(labels, stage.Classes.Select(c => c.Label));
        foreach (ClassCount c in stage.Classes)
        {
            Assert.True(c.Correct <= c.Predicted && c.Correct <= c.Gold, $"the numbers of a class do not fit: {c}");
        }
        Assert.True(stage.NumInstances > 0 && stage.Classes.Sum(c => c.Gold) == stage.NumInstances && stage.Accuracy > 90 && stage.MacroPrecision > 0 && stage.MacroRecall > 0, $"the metrics do not fit: {stage}");
    }

    [Fact]
    public void Training_a_segmentation_model()
    {
        string model = temp.File("japanese.model");
        MulticlassMetrics metrics = Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, cancellationToken: TestCancelled);
        AssertModelOfTheCli(model, "segmentation");
        AssertModel(model, withPos: false);
        AssertStage(metrics, ["B", "O"]);

        Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, epochs: 3, prune: 40, tagFree: true, CorpusFormat.Space, TestCancelled);
        AssertModelOfTheCli(model, "segmentation_options");
        AssertModel(model, withPos: false);
    }

    /// <summary>The corpora are trained on together, in their order, and each can have a format of its own.</summary>
    [Fact]
    public void Training_on_several_corpora()
    {
        string[] lines = File.ReadAllLines(Corpus);
        string spaces = temp.File("1.txt");
        string tabs = temp.File("2.tsv");
        File.WriteAllLines(spaces, lines.Take(7));
        File.WriteAllLines(tabs, lines.Skip(7).Select(line => line.Replace(' ', '\t')));
        string model = temp.File("japanese.model");
        Trainer.TrainSegmentation(Language.Japanese, [spaces, tabs], model, cancellationToken: TestCancelled);
        AssertModelOfTheCli(model, "segmentation");
        string read = File.ReadAllText(model);

        // With tabs, a line that has none is one word.
        Trainer.TrainSegmentation(Language.Japanese, [spaces, tabs], model, format: CorpusFormat.Tsv, cancellationToken: TestCancelled);
        Assert.True(File.ReadAllText(model) != read, "the format does not change how the corpora are read");
    }

    [Fact]
    public void Training_a_pos_model()
    {
        string model = temp.File("japanese_pos.model");
        TwoStageMetrics metrics = Trainer.TrainPos(Language.Japanese, [CorpusPos], model, cancellationToken: TestCancelled);
        AssertModelOfTheCli(model, "pos");
        AssertModel(model, withPos: true);
        AssertStage(metrics.Segmentation, ["B", "O"]);
        Assert.Contains("NOUN", metrics.Tagging.Classes.Select(c => c.Label));
        AssertStage(metrics.Tagging, metrics.Tagging.Classes.Select(c => c.Label));

        Trainer.TrainPos(Language.Japanese, [CorpusPos], model, epochs: 3, FeatureSet.Full, dominance: 0.8, CorpusFormat.Space, TestCancelled);
        AssertModelOfTheCli(model, "pos_options");
        AssertModel(model, withPos: true);
    }

    [Fact]
    public void Training_a_boosted_model()
    {
        string model = temp.File("boosted.model");
        BinaryMetrics metrics = Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, cancellationToken: TestCancelled);
        AssertModel(model, withPos: false);
        Assert.True(metrics.NumInstances > 0 && metrics.TruePositives + metrics.FalsePositives + metrics.FalseNegatives + metrics.TrueNegatives == metrics.NumInstances, $"the metrics do not add up: {metrics}");
        foreach (double percent in new[] { metrics.Accuracy, metrics.Precision, metrics.Recall })
        {
            Assert.True(percent is > 50 and <= 100, $"a share is not a percentage of a model that learned: {metrics}");
        }

        // Each option changes the model.
        string[] boosted = File.ReadAllLines(model);
        Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, threshold: 0.1, cancellationToken: TestCancelled);
        Assert.True(File.ReadAllLines(model).Length < boosted.Length, "a high threshold does not make a smaller model");
        Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, tagFree: true, cancellationToken: TestCancelled);
        Assert.NotEqual(boosted, File.ReadAllLines(model));
        string three = temp.File("three.model");
        Trainer.TrainAdaBoost(Language.Japanese, [Corpus], three, iterations: 3, cancellationToken: TestCancelled);
        Assert.True(File.ReadAllLines(three).Length < boosted.Length, "three rounds do not make a smaller model");
        Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, iterations: 3, baseModel: three, cancellationToken: TestCancelled);
        Assert.True(File.ReadAllLines(model).Length > File.ReadAllLines(three).Length, "the training does not go on from the base model");
        // An empty name, as of a variable that is not set, is not no model.
        foreach (string uri in new[] { "no/such.model", "" })
        {
            AssertKind(LitseaErrorKind.IO, () => Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, baseModel: uri, cancellationToken: TestCancelled));
        }
    }

    /// <summary>The options the parameters default to are those of the library.</summary>
    [Fact]
    public void The_defaults_of_the_options()
    {
        static object? Default(string method, string parameter) =>
            typeof(Trainer).GetMethod(method, BindingFlags.Public | BindingFlags.Static)!.GetParameters().Single(p => p.Name == parameter).DefaultValue;

        LitseaSegmentationOptions segmentation = Native.litsea_segmentation_options_default();
        Assert.Equal((int)segmentation.Epochs, Default(nameof(Trainer.TrainSegmentation), "epochs"));
        Assert.Equal((int)segmentation.Prune, Default(nameof(Trainer.TrainSegmentation), "prune"));
        Assert.Equal(segmentation.TagFree != 0, Default(nameof(Trainer.TrainSegmentation), "tagFree"));
        Assert.Equal((CorpusFormat)segmentation.Format, Default(nameof(Trainer.TrainSegmentation), "format"));

        LitseaPosOptions pos = Native.litsea_pos_options_default();
        Assert.Equal((int)pos.Epochs, Default(nameof(Trainer.TrainPos), "epochs"));
        Assert.Equal((FeatureSet)pos.FeatureSet, Default(nameof(Trainer.TrainPos), "featureSet"));
        Assert.Equal(pos.Dominance, Default(nameof(Trainer.TrainPos), "dominance"));
        Assert.Equal((CorpusFormat)pos.Format, Default(nameof(Trainer.TrainPos), "format"));

        LitseaAdaBoostOptions boosting = Native.litsea_adaboost_options_default();
        Assert.Equal((int)boosting.Iterations, Default(nameof(Trainer.TrainAdaBoost), "iterations"));
        Assert.Equal(boosting.Threshold, Default(nameof(Trainer.TrainAdaBoost), "threshold"));
        Assert.Equal(boosting.TagFree != 0, Default(nameof(Trainer.TrainAdaBoost), "tagFree"));
        Assert.Equal((CorpusFormat)boosting.Format, Default(nameof(Trainer.TrainAdaBoost), "format"));
        Assert.Null(Default(nameof(Trainer.TrainAdaBoost), "baseModel"));
    }

    [Fact]
    public void Trainings_that_cannot_start()
    {
        string model = temp.File("japanese.model");
        string mixed = temp.File("mixed.txt");
        File.WriteAllText(mixed, "これ/PRON は/ADP\nテスト です/AUX\n");
        string nowhere = temp.File("no/such/directory/japanese.model");
        foreach (Action<Language, IReadOnlyList<string>, string> train in new Action<Language, IReadOnlyList<string>, string>[]
        {
            (language, corpora, path) => Trainer.TrainSegmentation(language, corpora, path, cancellationToken: TestCancelled),
            (language, corpora, path) => Trainer.TrainPos(language, corpora, path, cancellationToken: TestCancelled),
            (language, corpora, path) => Trainer.TrainAdaBoost(language, corpora, path, cancellationToken: TestCancelled),
        })
        {
            AssertKind(LitseaErrorKind.IO, () => train(Language.Japanese, [CorpusPos, "no/such.txt"], model));
            AssertKind(LitseaErrorKind.IO, () => train(Language.Japanese, [CorpusPos], nowhere));
            AssertKind(LitseaErrorKind.Parse, () => train(Language.Japanese, [mixed], model));
            AssertKind(LitseaErrorKind.InvalidArgument, () => train(Language.Japanese, [], model));
            AssertKind(LitseaErrorKind.InvalidArgument, () => train((Language)99, [CorpusPos], model));
            // A file that is no model is not replaced.
            AssertKind(LitseaErrorKind.InvalidArgument, () => train(Language.Japanese, [CorpusPos], mixed));
            Assert.Throws<ArgumentNullException>(() => train(Language.Japanese, null!, model));
            Assert.Throws<ArgumentNullException>(() => train(Language.Japanese, [CorpusPos, null!], model));
            Assert.Throws<ArgumentNullException>(() => train(Language.Japanese, [CorpusPos], null!));
            Assert.Throws<ArgumentException>(() => train(Language.Japanese, ["\uD800"], model));
            Assert.Throws<ArgumentException>(() => train(Language.Japanese, [CorpusPos], "\uD800"));
        }
        // The corpus has no tags.
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainPos(Language.Japanese, [Corpus], model, cancellationToken: TestCancelled));

        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, epochs: 0, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, format: (CorpusFormat)9, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, epochs: 0, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, featureSet: (FeatureSet)9, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, dominance: 0.4, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, format: (CorpusFormat)9, cancellationToken: TestCancelled));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, format: (CorpusFormat)9, cancellationToken: TestCancelled));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, epochs: -1, cancellationToken: TestCancelled));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, prune: -1, cancellationToken: TestCancelled));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, epochs: -1, cancellationToken: TestCancelled));
        Assert.Throws<ArgumentOutOfRangeException>(() => Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, iterations: -1, cancellationToken: TestCancelled));
        Assert.False(File.Exists(model), "a training that did not start wrote a model");
    }

    /// <summary>
    /// A token that is cancelled stops a training that would go on for days.
    /// The model is written, and the call is no failure.
    /// </summary>
    [Fact]
    public async Task A_cancellation_token_stops_a_training()
    {
        string model = temp.File("japanese.model");

        // Before the training: it does not start, and there is no model.
        using (var cancelled = new CancellationTokenSource())
        {
            cancelled.Cancel();
            foreach (Action train in new Action[]
            {
                () => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, cancellationToken: cancelled.Token),
                () => Trainer.TrainPos(Language.Japanese, [CorpusPos], model, cancellationToken: cancelled.Token),
                () => Trainer.TrainAdaBoost(Language.Japanese, [Corpus], model, cancellationToken: cancelled.Token),
            })
            {
                OperationCanceledException e = Assert.ThrowsAny<OperationCanceledException>(train);
                Assert.Equal(cancelled.Token, e.CancellationToken);
                Assert.Null(e.InnerException); // a training that started would fail
            }
            Assert.False(File.Exists(model), "a training that did not start wrote a model");
        }

        // While it trains.
        using var soon = new CancellationTokenSource(TimeSpan.FromMilliseconds(500));
        string posModel = temp.File("japanese_pos.model");
        Task<MulticlassMetrics> segmentation = Task.Run(() => Trainer.TrainSegmentation(Language.Japanese, [Corpus], model, epochs: 1_000_000_000, cancellationToken: soon.Token), TestCancelled);
        Task<TwoStageMetrics> pos = Task.Run(() => Trainer.TrainPos(Language.Japanese, [CorpusPos], posModel, epochs: 1_000_000_000, cancellationToken: soon.Token), TestCancelled);
        AssertStage(await segmentation.WaitAsync(TimeSpan.FromMinutes(1), TestCancelled), ["B", "O"]);
        AssertStage((await pos.WaitAsync(TimeSpan.FromMinutes(1), TestCancelled)).Segmentation, ["B", "O"]);
        Assert.True(soon.IsCancellationRequested);
        AssertModel(model, withPos: false);
        AssertModel(posModel, withPos: true);
    }

    /// <summary>A training that fails after its token was cancelled says both.</summary>
    [Fact]
    public void A_failure_of_a_cancelled_training_says_both()
    {
        using var source = new CancellationTokenSource();
        OperationCanceledException e = Assert.ThrowsAny<OperationCanceledException>(() => Training.Run((CancelTokenHandle _, out int result, out nint error) =>
        {
            source.Cancel();
            result = 0;
            return TestHooks.litsea_test_panic(out error);
        }, source.Token));
        Assert.Equal(source.Token, e.CancellationToken);
        LitseaException inner = Assert.IsType<LitseaException>(e.InnerException);
        Assert.Equal(LitseaErrorKind.Panic, inner.Kind);
        Assert.Contains("a panic forced by a test", inner.Message, StringComparison.Ordinal);
    }
}
