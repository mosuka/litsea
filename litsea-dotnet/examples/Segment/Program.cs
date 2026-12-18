// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//     Segment <language> <model> <text>
//
// Prints a token per line: where it is in the string, the token and its tag.

using Litsea;

if (args.Length != 3)
{
    Console.Error.WriteLine("usage: Segment <language> <model> <text>");
    return 2;
}

try
{
    Language language = Languages.Parse(args[0]);
    using Segmenter segmenter = Segmenter.Open(language, args[1]);

    // The tokens are .NET values: there is nothing to free after them.
    IReadOnlyList<Token> tokens = segmenter.HasPos
        ? segmenter.SegmentWithPos(args[2])
        : segmenter.SegmentTokens(args[2]);
    foreach (Token token in tokens)
    {
        string tag = UposTags.GetName(token.Pos) ?? "-";
        Console.WriteLine($"{token.Start}-{token.End}\t{token.Surface}\t{tag}");
    }
    return 0;
}
catch (LitseaException e)
{
    Console.Error.WriteLine($"{e.Kind}: {e.Message}");
    return 1;
}
