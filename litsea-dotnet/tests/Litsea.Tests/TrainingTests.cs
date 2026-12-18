using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

public sealed class TrainingTests : IDisposable
{
    private readonly TempDirectory temp = new();

    /// <summary>The token that cancels the test.</summary>
    private static CancellationToken TestCancelled => TestContext.Current.CancellationToken;

    public void Dispose() => temp.Dispose();

    /// <summary>The file of the features of the corpus, written with the options.</summary>
    private string Extracted(string name = "features.txt", CorpusFormat format = CorpusFormat.PlainText, bool tagFree = false)
    {
        string features = temp.File(name);
        FeatureExtractor.Extract(Language.Japanese, Corpus, features, format, tagFree);
        return features;
    }

    /// <summary>Asserts that the file is a model that segments and, when <paramref name="withPos"/> is set, tags.</summary>
    private static void AssertModel(string path, bool withPos)
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, path);
        Assert.Equal(JapaneseText, string.Concat(segmenter.Segment(JapaneseText)));
        Assert.Equal(withPos, segmenter.HasPos);
    }

    [Fact]
    public void Training_a_segmentation_model()
    {
        using var trainer = new Trainer(0.01, 50, Extracted());
        string model = temp.File("japanese.model");
        BinaryMetrics metrics = trainer.Train(model, TestCancelled);
        Assert.True(metrics.NumInstances > 0 && metrics.TruePositives + metrics.FalsePositives + metrics.FalseNegatives + metrics.TrueNegatives == metrics.NumInstances, $"the metrics do not add up: {metrics}");
        foreach (double percent in new[] { metrics.Accuracy, metrics.Precision, metrics.Recall })
        {
            Assert.True(percent is > 50 and <= 100, $"a share is not a percentage of a model that learned: {metrics}");
        }
        AssertModel(model, withPos: false);

        // On from the model.
        trainer.LoadModel(model);
        string again = temp.File("again.model");
        trainer.Train(again, TestCancelled);
        AssertModel(again, withPos: false);

        AssertKind(LitseaErrorKind.IO, () => trainer.LoadModel("no/such.model"));
        AssertKind(LitseaErrorKind.IO, () => trainer.Train(temp.File("no/such/directory/japanese.model"), TestCancelled));
    }

    [Fact]
    public void Training_a_perceptron_model()
    {
        using var trainer = new PerceptronTrainer(3, Extracted());
        string model = temp.File("perceptron.model");
        MulticlassMetrics metrics = trainer.Train(model, TestCancelled);
        Assert.True(metrics.NumInstances > 0 && metrics.Classes.Sum(c => c.Gold) == metrics.NumInstances, $"the metrics do not add up: {metrics}");
        // A perceptron model is no model a segmenter reads; the trainer reads
        // it back.
        Assert.True(new FileInfo(model).Length > 0, "the model is empty");
        trainer.LoadModel(model);
        string again = temp.File("again.model");
        trainer.Train(again, TestCancelled);
        Assert.True(File.Exists(again), "the training from the model wrote no model");
        AssertKind(LitseaErrorKind.IO, () => trainer.LoadModel("no/such.model"));
    }

    [Fact]
    public void Training_a_two_stage_model()
    {
        string prefix = temp.File("features");
        FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix);
        using var trainer = new TwoStageTrainer(5, prefix);
        Assert.True(trainer.IsAvailable, "a new trainer cannot train");
        string model = temp.File("japanese_pos.model");
        TwoStageMetrics metrics = trainer.Train(model, TestCancelled);
        Assert.Equal(["B", "O"], metrics.Segmentation.Classes.Select(c => c.Label));
        Assert.True(metrics.Tagging.Classes.Count >= 3, $"the classes of the tagging are {string.Join(", ", metrics.Tagging.Classes)}");
        foreach (MulticlassMetrics stage in new[] { metrics.Segmentation, metrics.Tagging })
        {
            foreach (ClassCount c in stage.Classes)
            {
                Assert.True(c.Correct <= c.Predicted && c.Correct <= c.Gold, $"the numbers of a class do not fit: {c}");
            }
            Assert.True(stage.Classes.Sum(c => c.Gold) == stage.NumInstances && stage.Accuracy > 50 && stage.MacroPrecision > 0 && stage.MacroRecall > 0, $"the metrics of a stage do not fit: {stage}");
        }
        AssertModel(model, withPos: true);

        Assert.False(trainer.IsAvailable, "a trainer that has trained can train again");
        AssertKind(LitseaErrorKind.InvalidArgument, () => trainer.Train(model, TestCancelled));
    }

    /// <summary>Each option reaches the library: it changes the features, or fails the call.</summary>
    [Fact]
    public void The_options_of_a_training()
    {
        string plain = File.ReadAllText(Extracted());
        string tagFree = File.ReadAllText(Extracted("tag-free.txt", tagFree: true));
        Assert.True(tagFree != plain && tagFree.Length > 0, "tagFree does not change the features");

        // The corpus with tabs between its words has the same features.
        string tabs = temp.File("corpus.tsv");
        File.WriteAllText(tabs, File.ReadAllText(Corpus).Replace(' ', '\t'));
        string features = temp.File("tsv.txt");
        FeatureExtractor.Extract(Language.Japanese, tabs, features, CorpusFormat.Tsv);
        Assert.True(File.ReadAllText(features) == plain, "the features of a corpus with tabs are not those of the one with spaces");

        int n = 0;
        string Stage2(Func<string, string> extract)
        {
            string prefix = extract(temp.File($"stage{n++}"));
            return File.ReadAllText(prefix + ".stage2");
        }
        string fast = Stage2(prefix =>
        {
            FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix);
            return prefix;
        });
        string fastGiven = Stage2(prefix =>
        {
            FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix, FeatureSet.Fast, CorpusFormat.PlainText);
            return prefix;
        });
        Assert.True(fastGiven == fast, "the default feature set is not FeatureSet.Fast");
        string full = Stage2(prefix =>
        {
            FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix, FeatureSet.Full);
            return prefix;
        });
        Assert.True(full.Length > fast.Length, "FeatureSet.Full does not write more features than FeatureSet.Fast");

        string features2 = temp.File("dominance");
        FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, features2);
        AssertKind(LitseaErrorKind.InvalidArgument, () => new TwoStageTrainer(1, features2, dominance: 0.4).Dispose());
        using var trainer = new TwoStageTrainer(1, features2, dominance: 1);
    }

    [Fact]
    public void Trainings_that_cannot_start()
    {
        string features = temp.File("features.txt");
        AssertKind(LitseaErrorKind.IO, () => FeatureExtractor.Extract(Language.Japanese, "no/such.txt", features));
        AssertKind(LitseaErrorKind.InvalidArgument, () => FeatureExtractor.Extract((Language)99, Corpus, features));
        AssertKind(LitseaErrorKind.InvalidArgument, () => FeatureExtractor.Extract(Language.Japanese, Corpus, features, (CorpusFormat)9));
        AssertKind(LitseaErrorKind.IO, () => FeatureExtractor.ExtractTwoStage(Language.Japanese, "no/such.txt", features));
        AssertKind(LitseaErrorKind.InvalidArgument, () => FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, features, (FeatureSet)9));
        Assert.Throws<ArgumentNullException>(() => FeatureExtractor.Extract(Language.Japanese, null!, features));
        Assert.Throws<ArgumentNullException>(() => FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, null!));

        AssertKind(LitseaErrorKind.IO, () => new Trainer(0.01, 1, "no/such.txt").Dispose());
        AssertKind(LitseaErrorKind.IO, () => new PerceptronTrainer(1, "no/such.txt").Dispose());
        AssertKind(LitseaErrorKind.IO, () => new TwoStageTrainer(1, "no/such").Dispose());
        Assert.Throws<ArgumentException>(() => new Trainer(0.01, 1, "\uD800").Dispose());
        Assert.Throws<ArgumentException>(() => new PerceptronTrainer(1, "\uD800").Dispose());
        Assert.Throws<ArgumentException>(() => new TwoStageTrainer(1, "\uD800").Dispose());
        Assert.Throws<ArgumentOutOfRangeException>(() => new Trainer(0.01, -1, features).Dispose());
        Assert.Throws<ArgumentOutOfRangeException>(() => new PerceptronTrainer(-1, features).Dispose());
        Assert.Throws<ArgumentOutOfRangeException>(() => new TwoStageTrainer(-1, features).Dispose());
    }

    /// <summary>
    /// A token that is cancelled stops a training that would go on for days.
    /// The model is written, and the call is no failure.
    /// </summary>
    [Fact]
    public async Task A_cancellation_token_stops_a_training()
    {
        string model = temp.File("perceptron.model");
        using var trainer = new PerceptronTrainer(1_000_000_000, Extracted());

        // Before the training: it does not start, and there is no model.
        using (var cancelled = new CancellationTokenSource())
        {
            cancelled.Cancel();
            OperationCanceledException e = Assert.ThrowsAny<OperationCanceledException>(() => trainer.Train(model, cancelled.Token));
            Assert.Equal(cancelled.Token, e.CancellationToken);
            Assert.False(File.Exists(model), "a training that did not start wrote a model");
        }

        // While it trains.
        using var soon = new CancellationTokenSource(TimeSpan.FromMilliseconds(500));
        MulticlassMetrics metrics = await Task.Run(() => trainer.Train(model, soon.Token), TestCancelled)
            .WaitAsync(TimeSpan.FromMinutes(1), TestCancelled);
        Assert.True(soon.IsCancellationRequested);
        Assert.True(metrics.NumInstances > 0);
        Assert.True(File.Exists(model), "the model was not written");
    }

    /// <summary>A training that fails after its token was cancelled says both.</summary>
    [Fact]
    public void A_failure_of_a_cancelled_training_says_both()
    {
        using var source = new CancellationTokenSource();
        OperationCanceledException e = Assert.ThrowsAny<OperationCanceledException>(() => Training.Run((Interop.CancelTokenHandle _, out int result, out nint error) =>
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

    /// <summary>
    /// The calls on a trainer take turns, and a <see cref="PerceptronTrainer.Dispose"/>
    /// does not wait for the one that trains, which goes on to its end.
    /// </summary>
    [Fact]
    public async Task The_calls_on_a_trainer_take_turns()
    {
        string model = temp.File("perceptron.model");
        var trainer = new PerceptronTrainer(1_000_000_000, Extracted());
        using var stop = new CancellationTokenSource(TimeSpan.FromMinutes(1));
        Task<MulticlassMetrics> training = Task.Run(() => trainer.Train(model, stop.Token), TestCancelled);
        bool Training()
        {
            if (trainer.Turn.TryEnter())
            {
                trainer.Turn.Exit();
                return false;
            }
            return true;
        }
        while (!Training())
        {
            Assert.False(stop.IsCancellationRequested, "the training did not start in a minute");
            Assert.False(training.IsCompleted, "the training ended at once");
            Thread.Sleep(1);
        }

        Task loading = Task.Run(() => trainer.LoadModel("no/such.model"), TestCancelled);
        await Task.Delay(TimeSpan.FromMilliseconds(200), TestCancelled);
        Assert.False(loading.IsCompleted, "a call did not wait for the one that trains");
        trainer.Dispose();
        Assert.True(Training(), "a Dispose ended the training");
        await stop.CancelAsync();
        MulticlassMetrics metrics = await training.WaitAsync(TimeSpan.FromMinutes(1), TestCancelled);
        Assert.True(metrics.NumInstances > 0);
        // The call that waited runs after the Dispose.
        await Assert.ThrowsAsync<ObjectDisposedException>(() => loading.WaitAsync(TimeSpan.FromMinutes(1), TestCancelled));
        Assert.True(File.Exists(model), "the model was not written");
    }

    /// <summary>The trainers fail after <c>Dispose</c>.</summary>
    [Fact]
    public void Trainers_that_are_disposed()
    {
        string features = Extracted();
        string prefix = temp.File("features");
        FeatureExtractor.ExtractTwoStage(Language.Japanese, CorpusPos, prefix);
        string model = temp.File("model");

        var trainer = new Trainer(0.01, 1, features);
        trainer.Dispose();
        trainer.Dispose();
        Assert.Throws<ObjectDisposedException>(() => trainer.LoadModel(model));
        Assert.Throws<ObjectDisposedException>(() => trainer.Train(model, TestCancelled));

        var perceptron = new PerceptronTrainer(1, features);
        perceptron.Dispose();
        Assert.Throws<ObjectDisposedException>(() => perceptron.LoadModel(model));
        Assert.Throws<ObjectDisposedException>(() => perceptron.Train(model, TestCancelled));

        var twoStage = new TwoStageTrainer(1, prefix);
        twoStage.Dispose();
        Assert.Throws<ObjectDisposedException>(() => twoStage.IsAvailable);
        Assert.Throws<ObjectDisposedException>(() => twoStage.Train(model, TestCancelled));
        Assert.False(File.Exists(model));
    }
}
