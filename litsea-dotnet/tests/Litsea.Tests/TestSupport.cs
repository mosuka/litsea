using System.Reflection;
using System.Runtime.InteropServices;

namespace Litsea.Tests;

/// <summary>A collection of tests that run alone: they read the resident memory of the process.</summary>
[CollectionDefinition(nameof(MeasuresTheMemory), DisableParallelization = true)]
public sealed class MeasuresTheMemory;

/// <summary>What the tests share: the files of the repository, and the models.</summary>
internal static class TestSupport
{
    /// <summary>A text of the tests, and its words.</summary>
    internal const string JapaneseText = "これはテストです。";

    /// <summary>The root of the repository, which the build of the tests wrote into the assembly.</summary>
    internal static string RepositoryRoot { get; } =
        typeof(TestSupport).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>()
            .Single(a => a.Key == "RepositoryRoot").Value!;

    /// <summary>A path under the root of the repository.</summary>
    internal static string RepositoryFile(params string[] parts) => Path.Combine([RepositoryRoot, .. parts]);

    /// <summary>A model of the repository.</summary>
    internal static string Model(string name) => RepositoryFile("models", name);

    /// <summary>The Japanese model that segments.</summary>
    internal static string JapaneseModel => Model("japanese.model");

    /// <summary>The Japanese model that segments and tags.</summary>
    internal static string JapanesePosModel => Model("japanese_pos.model");

    /// <summary>The corpus of the tests of training, and the one with tags.</summary>
    internal static string Corpus => RepositoryFile("litsea-c", "tests", "corpora", "corpus.txt");

    /// <summary>The corpus of the tests of training with tags (<c>word/TAG</c>).</summary>
    internal static string CorpusPos => RepositoryFile("litsea-c", "tests", "corpora", "corpus_pos.txt");

    /// <summary>Asserts that a call fails with a failure of the library of a kind, which has a message.</summary>
    internal static LitseaException AssertKind(LitseaErrorKind kind, Action call)
    {
        LitseaException e = Assert.Throws<LitseaException>(call);
        Assert.Equal(kind, e.Kind);
        Assert.False(string.IsNullOrEmpty(e.Message));
        return e;
    }
}

/// <summary>A directory of its own for the files a test writes, which is removed when the test ends.</summary>
internal sealed class TempDirectory : IDisposable
{
    public TempDirectory() => Path = Directory.CreateTempSubdirectory("litsea-dotnet-").FullName;

    public string Path { get; }

    /// <summary>A path in the directory.</summary>
    public string File(string name) => System.IO.Path.Combine(Path, name);

    public void Dispose() => Directory.Delete(Path, recursive: true);
}

/// <summary>
/// The function of the feature <c>test-hooks</c> of litsea-c, which is in no
/// header: it panics inside the guard every exported function runs in. The
/// library of the tests is built with the feature.
/// </summary>
internal static partial class TestHooks
{
    [LibraryImport("litsea")]
    internal static partial uint litsea_test_panic(out nint error);
}
