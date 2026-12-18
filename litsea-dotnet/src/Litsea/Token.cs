namespace Litsea;

/// <summary>A token of a text.</summary>
/// <remarks>
/// The tokens cover the text without gaps, in its order: the first one starts
/// at 0, and each starts where the one before it ends.
/// </remarks>
/// <param name="Surface">The text of the token: <c>text[Start..End]</c> of the text that was passed.</param>
/// <param name="Start">Where the token starts in the text, as an index of the string (in UTF-16 code units).</param>
/// <param name="End">Where the token ends in the text, as an index of the string.</param>
/// <param name="ByteStart">Where the token starts in the UTF-8 of the text, in bytes.</param>
/// <param name="ByteEnd">Where the token ends in the UTF-8 of the text, in bytes.</param>
/// <param name="Pos">The tag, or <see cref="Upos.None"/> when tags were not asked for.</param>
public readonly record struct Token(string Surface, int Start, int End, int ByteStart, int ByteEnd, Upos Pos);
