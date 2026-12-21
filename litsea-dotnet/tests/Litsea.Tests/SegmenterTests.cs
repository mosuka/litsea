using System.Text;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

public class SegmenterTests
{
    /// <summary>The options of the fourth column of the fixtures: words, or words with a tag, or <c>-</c> for none.</summary>
    private static SegmenterOptions? UserWords(string column)
    {
        if (column == "-")
        {
            return null;
        }
        var options = new SegmenterOptions();
        foreach (string word in column.Split(','))
        {
            int equals = word.IndexOf('=', StringComparison.Ordinal);
            if (equals < 0)
            {
                options.UserWords.Add(word);
            }
            else
            {
                options.UserWordTags[word[..equals]] = UposTags.Parse(word[(equals + 1)..]);
            }
        }
        return options;
    }

    /// <summary>The fixtures are the output of the CLI: in every language, the package gives the same.</summary>
    [Fact]
    public void The_tokens_are_those_of_the_CLI()
    {
        string[] lines = File.ReadAllText(RepositoryFile("litsea-wasm", "tests", "fixtures.tsv"))
            .ReplaceLineEndings("\n").TrimEnd('\n').Split('\n');
        var languages = new HashSet<Language>();
        int cases = 0;
        foreach (string line in lines.Where(l => !l.StartsWith('#')))
        {
            string[] columns = line.Split('\t');
            Assert.True(columns.Length == 6, $"a fixture has {columns.Length} columns: {line}");
            Language language = Languages.Parse(columns[0]);
            string text = columns[4];
            using Segmenter segmenter = Segmenter.Open(language, Model(columns[1]), UserWords(columns[3]));
            IEnumerable<string> got = columns[2] switch
            {
                "seg" => segmenter.Segment(text),
                "pos" => segmenter.SegmentWithPos(text).Select(t => $"{t.Surface}/{UposTags.GetName(t.Pos)}"),
                _ => throw new InvalidOperationException($"a fixture has the mode {columns[2]}"),
            };
            Assert.True(string.Join(' ', got) == columns[5], $"{columns[1]}, {columns[3]}: {text} is {string.Join(' ', got)}, want {columns[5]}");
            languages.Add(language);
            cases++;
        }
        Assert.True(languages.Count == Languages.All.Count && cases >= 19, $"{cases} fixtures of {languages.Count} languages were read: the file is not what the test expects");
    }

    [Fact]
    public void The_ways_to_load_a_model()
    {
        byte[] model = File.ReadAllBytes(JapanesePosModel);
        var loads = new Dictionary<string, Func<Segmenter>>
        {
            ["path"] = () => Segmenter.Open(Language.Japanese, JapanesePosModel),
            ["bytes"] = () => Segmenter.OpenBytes(Language.Japanese, model),
            // `file://` and the path, as litsea reads it (not an RFC 8089
            // URI, whose file:///C:/... is no path on Windows).
            ["URI"] = () => Segmenter.OpenUri(Language.Japanese, "file://" + JapanesePosModel.Replace('\\', '/')),
        };
        foreach ((string name, Func<Segmenter> load) in loads)
        {
            using Segmenter segmenter = load();
            Assert.True(segmenter.Language == Language.Japanese && segmenter.HasPos, name);
            Assert.Equal(["これ", "は", "テスト", "です", "。"], segmenter.Segment(JapaneseText));
        }
        using Segmenter untagged = Segmenter.Open(Language.Japanese, JapaneseModel);
        Assert.False(untagged.HasPos);
    }

    [Fact]
    public void Models_that_cannot_be_loaded()
    {
        AssertKind(LitseaErrorKind.IO, () => Segmenter.Open(Language.Japanese, "no/such.model"));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Segmenter.Open((Language)0, JapaneseModel));
        AssertKind(LitseaErrorKind.Parse, () => Segmenter.OpenBytes(Language.Japanese, "no model"u8));
        Assert.Throws<LitseaException>(() => Segmenter.OpenBytes(Language.Japanese, []));
        // Nothing listens on the port: the download fails.
        AssertKind(LitseaErrorKind.Model, () => Segmenter.OpenUri(Language.Japanese, "http://127.0.0.1:1/japanese.model"));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Segmenter.OpenUri(Language.Japanese, "ftp://127.0.0.1/japanese.model"));
        Assert.Throws<ArgumentNullException>(() => Segmenter.Open(Language.Japanese, null!));
        Assert.Throws<ArgumentNullException>(() => Segmenter.OpenUri(Language.Japanese, null!));
        Assert.Throws<ArgumentException>(() => Segmenter.Open(Language.Japanese, "models/\uD800.model"));
    }

    /// <summary>
    /// The offsets are of the string that was passed, which the library
    /// normalizes for itself: here "が" and "é" are written with a combining
    /// mark, and "𠮷" takes two UTF-16 code units and four bytes.
    /// </summary>
    [Theory]
    [InlineData(Language.Japanese, "japanese_pos.model", "がくせいがテストです。")]
    [InlineData(Language.Japanese, "japanese_pos.model", "𠮷野家でご飯を食べた。")]
    [InlineData(Language.Vietnamese, "vietnamese_pos.model", "Hôm nay trời đẹp quá.")]
    [InlineData(Language.English, "english_pos.model", "  I live in New York.\n")]
    public void The_tokens_cover_the_text_that_was_passed(Language language, string model, string text)
    {
        using Segmenter segmenter = Segmenter.Open(language, Model(model));
        IReadOnlyList<Token> tokens = segmenter.SegmentWithPos(text);
        IReadOnlyList<Token> untagged = segmenter.SegmentTokens(text);
        byte[] utf8 = Encoding.UTF8.GetBytes(text);
        Assert.True(tokens.Count >= 3 && tokens.Count == untagged.Count, $"{text} has {tokens.Count} tokens, and {untagged.Count} without tags");
        int end = 0;
        int byteEnd = 0;
        for (int i = 0; i < tokens.Count; i++)
        {
            Token token = tokens[i];
            Assert.True(token.Start == end && token.ByteStart == byteEnd, $"{text}: the token {i} is {token}, and the one before it ends at {end} ({byteEnd} bytes)");
            Assert.Equal(text[token.Start..token.End], token.Surface);
            Assert.Equal(Encoding.UTF8.GetString(utf8[token.ByteStart..token.ByteEnd]), token.Surface);
            Assert.NotEmpty(token.Surface);
            Assert.NotEqual(Upos.None, token.Pos);
            Assert.Equal(token with { Pos = Upos.None }, untagged[i]);
            end = token.End;
            byteEnd = token.ByteEnd;
        }
        Assert.Equal(text.Length, end);
        Assert.Equal(utf8.Length, byteEnd);
    }

    [Fact]
    public void A_batch_gives_what_a_call_for_each_text_does()
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        string[] texts = [JapaneseText, "", "東京都に住んでいます。", "a", "𠮷野家", ""];
        IReadOnlyList<IReadOnlyList<string>> words = segmenter.SegmentBatch(texts);
        IReadOnlyList<IReadOnlyList<Token>> tokens = segmenter.SegmentWithPosBatch(texts);
        Assert.Equal(texts.Length, words.Count);
        Assert.Equal(texts.Length, tokens.Count);
        for (int i = 0; i < texts.Length; i++)
        {
            IReadOnlyList<string> wantWords = segmenter.Segment(texts[i]);
            Assert.Equal(wantWords, words[i]);
            Assert.Equal(segmenter.SegmentWithPos(texts[i]), tokens[i]);
            Assert.True(wantWords.Count == 0 == (texts[i].Length == 0), $"{texts[i]} has {wantWords.Count} words");
        }
        Assert.Empty(segmenter.SegmentBatch([]));
    }

    [Fact]
    public void Texts_that_cannot_be_segmented()
    {
        using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapaneseModel);
        Assert.Throws<ArgumentException>(() => segmenter.Segment("\uD800"));
        Assert.Throws<ArgumentException>(() => segmenter.SegmentBatch([JapaneseText, "\uDC00a"]));
        Assert.Throws<ArgumentNullException>(() => segmenter.Segment(null!));
        Assert.Throws<ArgumentNullException>(() => segmenter.SegmentBatch(null!));
        Assert.Throws<ArgumentNullException>(() => segmenter.SegmentBatch([JapaneseText, null!]));
        AssertKind(LitseaErrorKind.PosUnavailable, () => segmenter.SegmentWithPos(JapaneseText));
        AssertKind(LitseaErrorKind.PosUnavailable, () => segmenter.SegmentWithPosBatch([JapaneseText]));
    }

    [Fact]
    public void The_options_of_a_user_dictionary()
    {
        const string text = "雪だるまを作る";
        static Token First(SegmenterOptions? options)
        {
            using Segmenter segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel, options);
            return segmenter.SegmentWithPos(text)[0];
        }

        Token plain = First(null);
        Assert.True(plain.Surface != "雪だるま", $"without the word the first token is {plain}: the text shows nothing");
        Assert.Equal("雪だるま", First(new SegmenterOptions { UserWords = { "雪だるま", "新幹線" } }).Surface);
        Token tagged = First(new SegmenterOptions { UserWordTags = { ["雪だるま"] = Upos.Propn, ["新幹線"] = Upos.Noun } });
        Assert.Equal(("雪だるま", Upos.Propn), (tagged.Surface, tagged.Pos));
        // At 0.0 the word is applied only where the model agrees.
        Assert.NotEqual("雪だるま", First(new SegmenterOptions { UserWords = { "雪だるま" }, UserWordsGate = 0 }).Surface);
        // Options without a word, a tag or a gate are no user dictionary.
        Assert.Equal(plain, First(new SegmenterOptions()));

        AssertKind(LitseaErrorKind.InvalidArgument, () => Segmenter.Open(Language.Japanese, JapaneseModel, new SegmenterOptions { UserWordsGate = 1.5 }));
        AssertKind(LitseaErrorKind.InvalidArgument, () => Segmenter.Open(Language.Japanese, JapaneseModel, new SegmenterOptions { UserWordTags = { ["雪だるま"] = (Upos)99 } }));
        Assert.Throws<ArgumentException>(() => Segmenter.Open(Language.Japanese, JapaneseModel, new SegmenterOptions { UserWords = { "\uD800\uD800" } }));
        Assert.Throws<ArgumentException>(() => Segmenter.Open(Language.Japanese, JapaneseModel, new SegmenterOptions { UserWords = { null! } }));
    }

    [Fact]
    public void A_segmenter_that_is_disposed()
    {
        var segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        segmenter.Dispose();
        segmenter.Dispose();
        Assert.Throws<ObjectDisposedException>(() => segmenter.Segment(JapaneseText));
        Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentTokens(JapaneseText));
        Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentWithPos(JapaneseText));
        Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentBatch([JapaneseText]));
        Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentWithPosBatch([]));
        Assert.Equal(Language.Japanese, segmenter.Language);
    }

    /// <summary>
    /// A call that starts after <see cref="Segmenter.Dispose"/> throws while a
    /// call that started before it still holds the segmenter, and that call
    /// frees the segmenter when it returns (#384).
    /// </summary>
    [Fact]
    public void A_call_after_Dispose_throws_while_another_call_runs()
    {
        var segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        // What a call that is running holds.
        bool held = false;
        segmenter.Handle.DangerousAddRef(ref held);
        try
        {
            segmenter.Dispose();
            Assert.Throws<ObjectDisposedException>(() => segmenter.Segment(JapaneseText));
            Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentTokens(JapaneseText));
            Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentWithPos(JapaneseText));
            Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentBatch([JapaneseText]));
            Assert.Throws<ObjectDisposedException>(() => segmenter.SegmentWithPosBatch([JapaneseText]));
            Assert.False(segmenter.Handle.IsClosed, "the segmenter was freed under a call that holds it");
        }
        finally
        {
            if (held)
            {
                segmenter.Handle.DangerousRelease();
            }
        }
        Assert.True(segmenter.Handle.IsClosed, "the last call did not free the segmenter");
    }

    /// <summary>
    /// Threads that segment with one segmenter give what one does, and a
    /// <see cref="Segmenter.Dispose"/> among them fails only the calls that
    /// start after it.
    /// </summary>
    [Fact]
    public void Threads_share_a_segmenter()
    {
        var segmenter = Segmenter.Open(Language.Japanese, JapanesePosModel);
        string[] texts = [JapaneseText, "東京都に住んでいます。", string.Concat(Enumerable.Repeat("すもももももももものうち。", 20))];
        IReadOnlyList<IReadOnlyList<Token>> want = segmenter.SegmentWithPosBatch(texts);
        using var started = new CountdownEvent(8);
        var failures = new System.Collections.Concurrent.ConcurrentQueue<string>();
        // Threads of the background, which do not keep the process when a
        // test fails.
        Thread[] threads = [.. Enumerable.Range(0, 8).Select(g => new Thread(() =>
        {
            for (int i = 0; ; i++)
            {
                int n = (g + i) % texts.Length;
                try
                {
                    IReadOnlyList<Token> tokens = segmenter.SegmentWithPos(texts[n]);
                    if (!tokens.SequenceEqual(want[n]))
                    {
                        failures.Enqueue($"thread {g}: {texts[n]} is {string.Join(' ', tokens)}");
                        return;
                    }
                }
                catch (ObjectDisposedException)
                {
                    if (i < 50)
                    {
                        failures.Enqueue($"the segmenter was disposed after {i} calls");
                    }
                    return;
                }
                if (i == 50)
                {
                    started.Signal();
                }
            }
        })
        { IsBackground = true })];
        foreach (Thread thread in threads)
        {
            thread.Start();
        }
        Assert.True(started.Wait(TimeSpan.FromMinutes(1), TestContext.Current.CancellationToken), "a thread did not segment 50 times in a minute");
        segmenter.Dispose();
        foreach (Thread thread in threads)
        {
            Assert.True(thread.Join(TimeSpan.FromMinutes(1)), "a thread did not end in a minute");
        }
        Assert.Empty(failures);
    }
}
