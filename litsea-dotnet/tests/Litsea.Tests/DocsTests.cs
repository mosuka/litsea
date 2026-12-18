using System.Text.RegularExpressions;
using static Litsea.Tests.TestSupport;

namespace Litsea.Tests;

/// <summary>
/// The C# code of the documentation is code that is compiled and run: each
/// <c>csharp</c> block of the pages of the binding, in English and in
/// Japanese, and of the READMEs is the example
/// (examples/Segment/Program.cs) or lines of <see cref="DocsExamplesTests"/>,
/// whose output the tests check. A page that shows code of its own would show
/// code nothing checks. (As litsea-go/docs_test.go.)
/// </summary>
public partial class DocsTests
{
    /// <summary>The lines of a text, each without the space around it: how a page indents code is not what the test compares.</summary>
    private static string[] TrimmedLines(string text) =>
        [.. text.ReplaceLineEndings("\n").Split('\n').Select(l => l.Trim())];

    /// <summary>Whether the lines of a block follow each other somewhere in the lines of a source.</summary>
    private static bool HasLines(string[] source, string[] block)
    {
        for (int start = 0; start + block.Length <= source.Length; start++)
        {
            if (source.AsSpan(start, block.Length).SequenceEqual(block))
            {
                return true;
            }
        }
        return false;
    }

    [GeneratedRegex("```csharp\n(.*?)\n```", RegexOptions.Singleline)]
    private static partial Regex CSharpBlock();

    [Fact]
    public void The_documentation_quotes_code_that_runs()
    {
        string program = File.ReadAllText(RepositoryFile("litsea-dotnet", "examples", "Segment", "Program.cs")).ReplaceLineEndings("\n");
        string examples = File.ReadAllText(RepositoryFile("litsea-dotnet", "tests", "Litsea.Tests", "DocsExamplesTests.cs"));
        string[][] sources = [TrimmedLines(program), TrimmedLines(examples)];

        string[] pages =
        [
            RepositoryFile("docs", "src", "bindings", "dotnet.md"),
            RepositoryFile("docs", "ja", "src", "bindings", "dotnet.md"),
            RepositoryFile("litsea-dotnet", "README.md"),
            RepositoryFile("litsea-dotnet", "README_ja.md"),
        ];
        int blocks = 0;
        int whole = 0;
        foreach (string page in pages)
        {
            string text = File.ReadAllText(page).ReplaceLineEndings("\n");
            foreach (Match match in CSharpBlock().Matches(text))
            {
                blocks++;
                string code = match.Groups[1].Value;
                Assert.True(
                    sources.Any(source => HasLines(source, TrimmedLines(code))),
                    $"{page} has C# code that is neither of examples/Segment/Program.cs nor of DocsExamplesTests.cs:\n{code}");
                if (code.Trim() == program.Trim())
                {
                    whole++;
                }
            }
        }
        // The page of each language shows the whole program.
        Assert.True(whole == 2, $"{whole} pages show the whole of examples/Segment/Program.cs, want 2 (the page in English and in Japanese)");
        Assert.True(blocks >= 14, $"the pages have {blocks} blocks of C#: the test did not find the pages it expects");
    }
}
