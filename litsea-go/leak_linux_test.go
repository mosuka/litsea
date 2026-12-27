//go:build linux && litsea_test_library

package litsea

import (
	"context"
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"testing"
	"time"
)

const mebibyte = 1 << 20

// The memory of the library is not seen by the garbage collector of Go: an
// object the package forgets to free stays for good. This test calls what
// makes such objects many times, and fails when the memory in use from malloc
// has grown by more than a mebibyte, which is less than what the objects would
// take if none were freed. It asks glibc for that memory, so it is for Linux.
func TestTheObjectsOfTheLibraryAreFreed(t *testing.T) {
	segmenter := mustOpen(t, Japanese, japanesePOSModel)
	text := strings.Repeat("東京都に住んでいます。すもももももももものうち。", 10)
	texts := []string{text, text, text, text}
	refused := []string{strings.Repeat("a", mebibyte), "\xff"}
	words := make([]string, 200)
	for i := range words {
		// Each its own from the first character: words that share a beginning
		// share memory.
		words[i] = strconv.Itoa(i) + strings.Repeat("語", 300)
	}
	model, err := os.ReadFile(japaneseModel)
	if err != nil {
		t.Fatal(err)
	}
	trained := filepath.Join(t.TempDir(), "trained.model")
	// So small that a training is over at once.
	small := filepath.Join(t.TempDir(), "corpus.txt")
	line := "ab/ADJ b/ADP c/ADV d/AUX e/CCONJ f/DET g/INTJ h/NOUN i/NUM j/PART k/PRON l/PROPN m/PUNCT n/SCONJ o/SYM p/VERB q/X\n"
	if err := os.WriteFile(small, []byte(line), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx := context.Background()
	for _, c := range []struct {
		name  string
		calls int
		call  func() error
	}{
		{"the results", 1000, func() error { _, err := segmenter.SegmentWithPOS(text); return err }},
		{"the results of batches", 300, func() error { _, err := segmenter.SegmentBatch(texts); return err }},
		// A batch that fails before it segments.
		{"the copies of the texts", 50, func() error { _, _ = segmenter.SegmentBatch(refused); return nil }},
		{"the errors", 50000, func() error { _, _ = ParseLanguage("klingon"); return nil }},
		// The paths of the corpora are copied, and the second is refused.
		{"the copies of the paths", 50, func() error {
			_, _ = TrainSegmentation(ctx, Japanese, refused, trained)
			return nil
		}},
		// The gate is refused after the words are added.
		{"the user dictionaries", 50, func() error {
			_, _ = OpenBytes(Japanese, nil, WithUserWords(words...))
			_, _ = OpenBytes(Japanese, nil, WithUserWords(words...), WithUserWordsGate(2))
			return nil
		}},
		{"the segmenters", 10, func() error {
			segmenter, err := OpenBytes(Japanese, model)
			if err != nil {
				return err
			}
			return segmenter.Close()
		}},
		// The training is refused, and leaves its cancel token.
		{"the cancel tokens", 50000, func() error { _, _ = TrainSegmentation(ctx, Japanese, nil, trained); return nil }},
		{"the metrics", 2000, func() error {
			_, err := TrainPOS(ctx, English, []string{small}, trained, WithEpochs(1))
			return err
		}},
	} {
		run := func(calls int) int64 {
			for range calls {
				if err := c.call(); err != nil {
					t.Fatal(err)
				}
			}
			runtime.GC()
			return mallocInUse()
		}
		start := time.Now()
		// What is made once (the buffers of the library) is made first.
		before := run(c.calls / 10)
		grown := run(c.calls) - before
		t.Logf("%s: the memory grew by %.1f MiB over %d calls (%v)", c.name, float64(grown)/mebibyte, c.calls, time.Since(start).Round(time.Millisecond))
		if grown > mebibyte {
			t.Errorf("the memory grew by %.1f MiB over %d calls: %s are not freed", float64(grown)/mebibyte, c.calls, c.name)
		}
	}
}
