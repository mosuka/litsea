// Segments a text with a model and, when the model is one for tagging, tags
// its tokens.
//
//	segment <language> <model> <text>
//
// Prints a token per line: where it is in the text, in bytes, the token and
// its tag.
package main

import (
	"fmt"
	"os"

	litsea "github.com/mosuka/litsea/litsea-go"
)

func main() {
	if len(os.Args) != 4 {
		fmt.Fprintln(os.Stderr, "usage: segment <language> <model> <text>")
		os.Exit(2)
	}
	if err := run(os.Args[1], os.Args[2], os.Args[3]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(languageName, model, text string) error {
	language, err := litsea.ParseLanguage(languageName)
	if err != nil {
		return err
	}
	segmenter, err := litsea.Open(language, model)
	if err != nil {
		return err
	}
	defer segmenter.Close()

	segment := segmenter.SegmentTokens
	if segmenter.HasPOS() {
		segment = segmenter.SegmentWithPOS
	}
	tokens, err := segment(text)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		tag := "-"
		if token.POS != litsea.UPOSNone {
			tag = token.POS.String()
		}
		fmt.Printf("%d-%d\t%s\t%s\n", token.Start, token.End, token.Surface, tag)
	}
	return nil
}
