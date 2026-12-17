//go:build linux

package litsea

import (
	"os"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"strconv"
	"strings"
	"testing"
	"time"
)

const mebibyte = 1 << 20

// residentMemory is the resident memory of the process, in bytes.
func residentMemory(t *testing.T) int64 {
	t.Helper()
	data, err := os.ReadFile("/proc/self/statm")
	if err != nil {
		t.Fatal(err)
	}
	fields := strings.Fields(string(data))
	if len(fields) < 2 {
		t.Fatalf("/proc/self/statm has %q", data)
	}
	pages, err := strconv.ParseInt(fields[1], 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	return pages * int64(os.Getpagesize())
}

// The memory of the library is not seen by the garbage collector of Go: an
// object the package forgets to free stays for good. This test calls what
// makes such objects many times, and fails when the memory of the process has
// grown by more than limit, which is less than what the objects would take if
// none were freed. It reads the resident memory from /proc, so it is for
// Linux.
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
	prefix := filepath.Join(t.TempDir(), "features")
	if err := ExtractTwoStage(Japanese, corpusPOS, prefix); err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct {
		name  string
		calls int
		limit int64
		call  func() error
	}{
		{"the results", 5000, 16 * mebibyte, func() error { _, err := segmenter.SegmentWithPOS(text); return err }},
		{"the results of batches", 1500, 16 * mebibyte, func() error { _, err := segmenter.SegmentBatch(texts); return err }},
		// A batch that fails before it segments.
		{"the copies of the texts", 400, 32 * mebibyte, func() error { _, _ = segmenter.SegmentBatch(refused); return nil }},
		{"the errors", 200000, 8 * mebibyte, func() error { _, _ = ParseLanguage("klingon"); return nil }},
		{"the extractors", 20000, 4 * mebibyte, func() error { _ = Extract(Japanese, "", ""); return nil }},
		// The gate is refused after the words are added.
		{"the user dictionaries", 500, 64 * mebibyte, func() error {
			_, _ = OpenBytes(Japanese, nil, WithUserWords(words...))
			_, _ = OpenBytes(Japanese, nil, WithUserWords(words...), WithUserWordsGate(2))
			return nil
		}},
		{"the segmenters", 60, 64 * mebibyte, func() error {
			segmenter, err := OpenBytes(Japanese, model)
			if err != nil {
				return err
			}
			return segmenter.Close()
		}},
		{"the trainers", 400, 8 * mebibyte, func() error {
			trainer, err := NewTwoStageTrainer(1, prefix)
			if err != nil {
				return err
			}
			return trainer.Close()
		}},
	} {
		run := func(calls int) int64 {
			for range calls {
				if err := c.call(); err != nil {
					t.Fatal(err)
				}
			}
			runtime.GC()
			debug.FreeOSMemory()
			return residentMemory(t)
		}
		start := time.Now()
		// What is made once (the buffers of the library) is made first.
		before := run(c.calls / 10)
		grown := run(c.calls) - before
		t.Logf("%s: the memory grew by %.1f MiB over %d calls (%v)", c.name, float64(grown)/mebibyte, c.calls, time.Since(start).Round(time.Millisecond))
		if grown > c.limit {
			t.Errorf("the memory grew by %.1f MiB over %d calls: %s are not freed", float64(grown)/mebibyte, c.calls, c.name)
		}
	}
}
