// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//     java --enable-native-access=ALL-UNNAMED Segment <model> [<text>]
//
// Prints a token per line: where it is in the string, the token and its tag.

import io.github.mosuka.litsea.LitseaException;
import io.github.mosuka.litsea.Segmenter;
import io.github.mosuka.litsea.Token;
import io.github.mosuka.litsea.Upos;
import java.nio.file.Path;
import java.util.List;

public final class Segment {
  public static void main(String[] args) {
    if (args.length < 1 || args.length > 2) {
      System.err.println("usage: Segment <model> [<text>]");
      System.exit(2);
    }
    String text = args.length > 1 ? args[1] : "これはテストです。";

    // try-with-resources closes the segmenter, which frees the memory of the
    // library.
    try (Segmenter segmenter = Segmenter.open(Path.of(args[0]))) {
      // The tokens are Java values: there is nothing to free after them.
      List<Token> tokens =
          segmenter.hasPos() ? segmenter.segmentWithPos(text) : segmenter.segmentTokens(text);
      for (Token token : tokens) {
        Upos pos = token.pos();
        String tag = pos == null ? "-" : pos.name();
        System.out.println(token.start() + "-" + token.end() + "\t" + token.surface() + "\t" + tag);
      }
    } catch (LitseaException e) {
      System.err.println(e.kind() + ": " + e.getMessage());
      System.exit(1);
    }
  }
}
