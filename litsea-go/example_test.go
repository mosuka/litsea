package litsea_test

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"time"

	litsea "github.com/mosuka/litsea/litsea-go"
)

// The examples run in the root of the repository (TestMain), where the models
// are. The documentation quotes their lines (TestTheDocumentationQuotesCodeThatRuns).

func Example() {
	segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model")
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()

	words, err := segmenter.Segment("これはテストです。")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("%q\n", words)
	// Output:
	// ["これ" "は" "テスト" "です" "。"]
}

func ExampleSegmenter_SegmentWithPOS() {
	segmenter, err := litsea.Open(litsea.Japanese, "models/japanese_pos.model")
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()

	tokens, err := segmenter.SegmentWithPOS("これはテストです。")
	if err != nil {
		log.Fatal(err)
	}
	for _, token := range tokens {
		fmt.Println(token.Start, token.End, token.Surface, token.POS)
	}
	// Output:
	// 0 6 これ PRON
	// 6 9 は ADP
	// 9 18 テスト NOUN
	// 18 24 です AUX
	// 24 27 。 PUNCT
}

func ExampleSegmenter_SegmentBatch() {
	segmenter, err := litsea.Open(litsea.English, "models/english.model")
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()

	batch, err := segmenter.SegmentBatch([]string{"It works.", "So do I."})
	if err != nil {
		log.Fatal(err)
	}
	for _, words := range batch {
		fmt.Printf("%q\n", words)
	}
	// Output:
	// ["It" " " "works" "."]
	// ["So" " " "do" " " "I" "."]
}

func ExampleOpenBytes() {
	model, err := os.ReadFile("models/japanese.model")
	if err != nil {
		log.Fatal(err)
	}
	segmenter, err := litsea.OpenBytes(litsea.Japanese, model)
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()
	fmt.Println(segmenter.Language(), segmenter.HasPOS())
	// Output:
	// japanese false
}

func ExampleWithUserWords() {
	segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model",
		litsea.WithUserWords("雪だるま", "新幹線"))
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()

	words, err := segmenter.Segment("雪だるまを作る")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("%q\n", words)
	// Output:
	// ["雪だるま" "を" "作る"]
}

func ExampleWithUserWordTags() {
	segmenter, err := litsea.Open(litsea.Japanese, "models/japanese_pos.model",
		litsea.WithUserWordTags(map[string]litsea.UPOS{"チャットGPT": litsea.UPOSPropn}))
	if err != nil {
		log.Fatal(err)
	}
	defer segmenter.Close()

	tokens, err := segmenter.SegmentWithPOS("チャットGPTに聞く")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(tokens[0].Surface, tokens[0].POS)
	// Output:
	// チャットGPT PROPN
}

func ExampleError() {
	_, err := litsea.Open(litsea.Japanese, "no/such.model")
	fmt.Println(errors.Is(err, litsea.ErrIO))

	var failure *litsea.Error
	if errors.As(err, &failure) {
		fmt.Println(failure.Kind)
	}
	// Output:
	// true
	// io
}

// trainSegmentation trains a segmentation model in a directory.
func trainSegmentation(dir string) error {
	corpus := "litsea-c/tests/corpora/corpus.txt"
	features := filepath.Join(dir, "features.txt")
	model := filepath.Join(dir, "japanese.model")

	if err := litsea.Extract(litsea.Japanese, corpus, features); err != nil {
		return err
	}
	// At most 100 rounds.
	trainer, err := litsea.NewTrainer(0.01, 100, features)
	if err != nil {
		return err
	}
	defer trainer.Close()
	metrics, err := trainer.Train(context.Background(), model)
	if err != nil {
		return err
	}
	fmt.Println(metrics.Accuracy > 50)
	return nil
}

func ExampleTrainer() {
	dir, err := os.MkdirTemp("", "litsea")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(dir)
	if err := trainSegmentation(dir); err != nil {
		log.Fatal(err)
	}
	// Output:
	// true
}

// trainTagging trains a model that segments and tags in a directory, for as
// long as a minute.
func trainTagging(dir string) error {
	corpus := "litsea-c/tests/corpora/corpus_pos.txt"
	prefix := filepath.Join(dir, "features")
	model := filepath.Join(dir, "japanese_pos.model")

	if err := litsea.ExtractTwoStage(litsea.Japanese, corpus, prefix); err != nil {
		return err
	}
	trainer, err := litsea.NewTwoStageTrainer(10, prefix)
	if err != nil {
		return err
	}
	defer trainer.Close()

	// After a minute the training stops, and the model is written as far as
	// it was trained.
	ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
	defer cancel()
	metrics, err := trainer.Train(ctx, model)
	if err != nil {
		return err
	}
	if ctx.Err() != nil {
		fmt.Println("the training was cut short")
	}
	fmt.Println(metrics.Segmentation.Accuracy > 50, metrics.Tagging.Accuracy > 50)
	return nil
}

func ExampleTwoStageTrainer() {
	dir, err := os.MkdirTemp("", "litsea")
	if err != nil {
		log.Fatal(err)
	}
	defer os.RemoveAll(dir)
	if err := trainTagging(dir); err != nil {
		log.Fatal(err)
	}
	// Output:
	// true true
}
