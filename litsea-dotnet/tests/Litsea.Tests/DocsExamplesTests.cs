// The code is what the pages show, where a training takes no token of a test.
#pragma warning disable xUnit1051

using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

/// <summary>A collection whose tests do not run in parallel with the others: they redirect the console and change the current directory.</summary>
[CollectionDefinition(nameof(RedirectsTheConsole), DisableParallelization = true)]
public sealed class RedirectsTheConsole;

/// <summary>
/// The code the pages of the documentation show, run with its output
/// checked, from the root of the repository, as the pages run it.
/// <see cref="DocsTests"/> checks that each block of C# of the pages is lines
/// of this file or of the example (examples/Segment/Program.cs).
/// </summary>
[Collection(nameof(RedirectsTheConsole))]
public sealed class DocsExamplesTests : IDisposable
{
    private readonly TempDirectory temp = new();

    public void Dispose() => temp.Dispose();

    /// <summary>What the code wrote to the console, run from the root of the repository.</summary>
    private static string Printed(Action code)
    {
        TextWriter original = Console.Out;
        string directory = Environment.CurrentDirectory;
        using var output = new StringWriter { NewLine = "\n" };
        Console.SetOut(output);
        Environment.CurrentDirectory = RepositoryRoot;
        try
        {
            code();
        }
        finally
        {
            Environment.CurrentDirectory = directory;
            Console.SetOut(original);
        }
        return output.ToString();
    }

    [Fact]
    public void The_usage_of_the_README()
    {
        string printed = Printed(() =>
        {
            using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model");
            Console.WriteLine(string.Join(" / ", segmenter.Segment("これはテストです。")));
        });
        Assert.Equal("これ / は / テスト / です / 。\n", printed);

        printed = Printed(() =>
        {
            using Segmenter tagger = Segmenter.Open(Language.Japanese, "models/japanese_pos.model");
            foreach (Token token in tagger.SegmentWithPos("これはテストです。"))
            {
                Console.WriteLine($"{token.Start}-{token.End}\t{token.Surface}\t{UposTags.GetName(token.Pos)}");
            }
        });
        Assert.Equal("0-2\tこれ\tPRON\n2-3\tは\tADP\n3-6\tテスト\tNOUN\n6-8\tです\tAUX\n8-9\t。\tPUNCT\n", printed);
    }

    [Fact]
    public void The_offsets_of_a_token()
    {
        string printed = Printed(() =>
        {
            using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese_pos.model");
            foreach (Token token in segmenter.SegmentTokens("𠮷野家で食べた"))
            {
                Console.WriteLine($"{token.Surface}\t{token.Start}-{token.End}\t{token.ByteStart}-{token.ByteEnd}");
            }
        });
        Assert.Equal(
            """
            𠮷	0-2	0-4
            野家	2-4	4-10
            で	4-5	10-13
            食べ	5-7	13-19
            た	7-8	19-22

            """.ReplaceLineEndings("\n"),
            printed);
    }

    [Fact]
    public void User_words()
    {
        string printed = Printed(() =>
        {
            var options = new SegmenterOptions { UserWords = { "雪だるま", "新幹線" } };
            using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese.model", options);
            Console.WriteLine(string.Join(" / ", segmenter.Segment("雪だるまを作る")));
        });
        Assert.Equal("雪だるま / を / 作る\n", printed);
        // Without the words.
        using Segmenter plain = Segmenter.Open(Language.Japanese, JapaneseModel);
        Assert.Equal("雪 / だる / ま / を / 作る", string.Join(" / ", plain.Segment("雪だるまを作る")));
    }

    [Fact]
    public void User_words_with_tags()
    {
        string printed = Printed(() =>
        {
            var options = new SegmenterOptions { UserWordTags = { ["チャットGPT"] = Upos.Propn } };
            using Segmenter segmenter = Segmenter.Open(Language.Japanese, "models/japanese_pos.model", options);
            foreach (Token token in segmenter.SegmentWithPos("チャットGPTを使う"))
            {
                Console.WriteLine($"{token.Surface}\t{UposTags.GetName(token.Pos)}");
            }
        });
        Assert.StartsWith("チャットGPT\tPROPN\n", printed, StringComparison.Ordinal);
    }

    [Fact]
    public void A_training()
    {
        string corpus = Corpus;
        string features = temp.File("features.txt");
        string model = temp.File("japanese.model");
        string printed = Printed(() =>
        {
            FeatureExtractor.Extract(Language.Japanese, corpus, features);
            // At most 100 rounds.
            using var trainer = new Trainer(0.01, 100, features);
            BinaryMetrics metrics = trainer.Train(model);
            Console.WriteLine($"Accuracy: {metrics.Accuracy:F2}%");
        });
        Assert.Matches(@"^Accuracy: \d+\.\d\d%\n$", printed);
        Assert.True(File.Exists(model));
    }

    [Fact]
    public void Stopping_a_training()
    {
        string features = temp.File("features.txt");
        FeatureExtractor.Extract(Language.Japanese, Corpus, features);
        string model = temp.File("japanese.model");
        using var trainer = new PerceptronTrainer(1_000_000_000, features);
        using var timeout = new CancellationTokenSource(TimeSpan.FromMilliseconds(500));
        CancellationToken cancellationToken = timeout.Token;
        string printed = Printed(() =>
        {
            // When the token is cancelled, the training stops, and the model is
            // written as far as it was trained.
            var metrics = trainer.Train(model, cancellationToken);
            if (cancellationToken.IsCancellationRequested)
            {
                Console.WriteLine("The training was cut short.");
            }
            Assert.True(metrics.NumInstances > 0);
        });
        Assert.Equal("The training was cut short.\n", printed);
        Assert.True(File.Exists(model));
    }

    [Fact]
    public void An_error()
    {
        string printed = Printed(() =>
        {
            try
            {
                using Segmenter segmenter = Segmenter.Open(Language.Japanese, "no/such.model");
            }
            catch (LitseaException e)
            {
                Console.WriteLine(e.Kind);
            }
        });
        Assert.Equal("IO\n", printed);
    }
}
