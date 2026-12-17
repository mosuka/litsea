package litsea

import (
	"errors"
	"os"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"
)

// TestMain runs the tests in the root of the repository, where the models,
// the corpora and the documentation are.
func TestMain(m *testing.M) {
	if err := os.Chdir(".."); err != nil {
		panic(err)
	}
	os.Exit(m.Run())
}

const (
	japaneseModel    = "models/japanese.model"
	japanesePOSModel = "models/japanese_pos.model"
	japaneseText     = "これはテストです。"
)

// mustOpen loads a model, which is closed when the test ends.
func mustOpen(t testing.TB, language Language, path string, opts ...Option) *Segmenter {
	t.Helper()
	segmenter, err := Open(language, path, opts...)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { segmenter.Close() })
	return segmenter
}

// wantKind fails the test unless err is an error of the library of the kind
// want compares with, which has a message.
func wantKind(t testing.TB, err, want error) {
	t.Helper()
	var failure *Error
	if !errors.Is(err, want) || !errors.As(err, &failure) || failure.Message == "" {
		t.Errorf("the error is %v, want one that is %v", err, want)
	}
}

// userWords are the options of the third column of the fixtures: words, or
// words with a tag, or "-" for none.
func userWords(t *testing.T, column string) []Option {
	t.Helper()
	if column == "-" {
		return nil
	}
	var opts []Option
	for _, word := range strings.Split(column, ",") {
		word, name, tagged := strings.Cut(word, "=")
		if !tagged {
			opts = append(opts, WithUserWords(word))
			continue
		}
		tag, err := ParseUPOS(name)
		if err != nil {
			t.Fatal(err)
		}
		opts = append(opts, WithUserWordTags(map[string]UPOS{word: tag}))
	}
	return opts
}

// The fixtures are the output of the CLI: in every language, the package
// gives the same.
func TestTheTokensAreThoseOfTheCLI(t *testing.T) {
	fixtures, err := os.ReadFile("litsea-wasm/tests/fixtures.tsv")
	if err != nil {
		t.Fatal(err)
	}
	languages := map[Language]bool{}
	cases := 0
	for _, line := range strings.Split(strings.TrimRight(strings.ReplaceAll(string(fixtures), "\r\n", "\n"), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		columns := strings.Split(line, "\t")
		if len(columns) != 6 {
			t.Fatalf("a fixture has %d columns: %q", len(columns), line)
		}
		language, err := ParseLanguage(columns[0])
		if err != nil {
			t.Fatal(err)
		}
		text, want := columns[4], columns[5]
		segmenter := mustOpen(t, language, filepath.Join("models", columns[1]), userWords(t, columns[3])...)
		var got []string
		switch columns[2] {
		case "seg":
			if got, err = segmenter.Segment(text); err != nil {
				t.Fatal(err)
			}
		case "pos":
			tokens, err := segmenter.SegmentWithPOS(text)
			if err != nil {
				t.Fatal(err)
			}
			for _, token := range tokens {
				got = append(got, token.Surface+"/"+token.POS.String())
			}
		default:
			t.Fatalf("a fixture has the mode %q", columns[2])
		}
		if strings.Join(got, " ") != want {
			t.Errorf("%s, %s: %q is %q, want %q", columns[1], columns[3], text, strings.Join(got, " "), want)
		}
		languages[language] = true
		cases++
	}
	if len(languages) != len(Languages()) || cases < 19 {
		t.Errorf("%d fixtures of %d languages were read: the file is not what the test expects", cases, len(languages))
	}
}

func TestTheWaysToLoadAModel(t *testing.T) {
	model, err := os.ReadFile(japanesePOSModel)
	if err != nil {
		t.Fatal(err)
	}
	absolute, err := filepath.Abs(japanesePOSModel)
	if err != nil {
		t.Fatal(err)
	}
	for name, load := range map[string]func() (*Segmenter, error){
		"path":  func() (*Segmenter, error) { return Open(Japanese, japanesePOSModel) },
		"bytes": func() (*Segmenter, error) { return OpenBytes(Japanese, model) },
		"URI":   func() (*Segmenter, error) { return OpenURI(Japanese, "file://"+filepath.ToSlash(absolute)) },
	} {
		segmenter, err := load()
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if segmenter.Language() != Japanese || !segmenter.HasPOS() {
			t.Errorf("%s: the language is %v and HasPOS %v", name, segmenter.Language(), segmenter.HasPOS())
		}
		words, err := segmenter.Segment(japaneseText)
		if err != nil || !slices.Equal(words, []string{"これ", "は", "テスト", "です", "。"}) {
			t.Errorf("%s: the words are %q, %v", name, words, err)
		}
		segmenter.Close()
	}
	if mustOpen(t, Japanese, japaneseModel).HasPOS() {
		t.Error("a model for segmentation says that it tags")
	}
}

func TestModelsThatCannotBeLoaded(t *testing.T) {
	_, err := Open(Japanese, "no/such.model")
	wantKind(t, err, ErrIO)
	_, err = Open(Language(0), japaneseModel)
	wantKind(t, err, ErrInvalidArgument)
	_, err = Open(Japanese, "models/\xff.model")
	wantKind(t, err, ErrInvalidArgument)
	_, err = OpenBytes(Japanese, []byte("no model"))
	wantKind(t, err, ErrParse)
	if _, err = OpenBytes(Japanese, nil); err == nil {
		t.Error("a model was loaded from no bytes")
	}
	// Nothing listens on the port: the download fails.
	_, err = OpenURI(Japanese, "http://127.0.0.1:1/japanese.model")
	wantKind(t, err, ErrModel)
	_, err = OpenURI(Japanese, "ftp://127.0.0.1/japanese.model")
	wantKind(t, err, ErrInvalidArgument)
}

// The offsets are of the text that was passed, which the library normalizes
// for itself: here "が" and "é" are written with a combining mark.
func TestTheTokensCoverTheTextThatWasPassed(t *testing.T) {
	for _, c := range []struct {
		language Language
		model    string
		text     string
	}{
		{Japanese, japanesePOSModel, "がくせいがテストです。"},
		{Vietnamese, "models/vietnamese_pos.model", "Hôm nay trời đẹp quá."},
		{English, "models/english_pos.model", "  I live in New York.\n"},
	} {
		segmenter := mustOpen(t, c.language, c.model)
		tokens, err := segmenter.SegmentWithPOS(c.text)
		if err != nil {
			t.Fatal(err)
		}
		untagged, err := segmenter.SegmentTokens(c.text)
		if err != nil {
			t.Fatal(err)
		}
		if len(tokens) < 3 || len(tokens) != len(untagged) {
			t.Errorf("%q has %d tokens, and %d without tags", c.text, len(tokens), len(untagged))
			continue
		}
		end := 0
		for i, token := range tokens {
			if token.Start != end || token.Surface != c.text[token.Start:token.End] || token.Surface == "" {
				t.Errorf("%q: the token %d is %+v, and the one before it ends at %d", c.text, i, token, end)
			}
			if token.POS == UPOSNone {
				t.Errorf("%q: the token %+v has no tag", c.text, token)
			}
			token.POS = UPOSNone
			if untagged[i] != token {
				t.Errorf("%q: without tags the token %d is %+v, want %+v", c.text, i, untagged[i], token)
			}
			end = token.End
		}
		if end != len(c.text) {
			t.Errorf("%q: the last token ends at %d, want %d", c.text, end, len(c.text))
		}
	}
}

func TestABatchGivesWhatACallForEachTextDoes(t *testing.T) {
	segmenter := mustOpen(t, Japanese, japanesePOSModel)
	texts := []string{japaneseText, "", "東京都に住んでいます。", "a", ""}
	words, err := segmenter.SegmentBatch(texts)
	if err != nil {
		t.Fatal(err)
	}
	tokens, err := segmenter.SegmentWithPOSBatch(texts)
	if err != nil {
		t.Fatal(err)
	}
	if len(words) != len(texts) || len(tokens) != len(texts) {
		t.Fatalf("%d texts give %d and %d results", len(texts), len(words), len(tokens))
	}
	for i, text := range texts {
		wantWords, err := segmenter.Segment(text)
		if err != nil {
			t.Fatal(err)
		}
		wantTokens, err := segmenter.SegmentWithPOS(text)
		if err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(words[i], wantWords) || !slices.Equal(tokens[i], wantTokens) {
			t.Errorf("%q in a batch is %q and %v, want %q and %v", text, words[i], tokens[i], wantWords, wantTokens)
		}
		if (len(wantWords) == 0) != (text == "") {
			t.Errorf("%q has %d words", text, len(wantWords))
		}
	}
	none, err := segmenter.SegmentBatch(nil)
	if err != nil || len(none) != 0 {
		t.Errorf("no texts give %v, %v", none, err)
	}
}

func TestTextsThatCannotBeSegmented(t *testing.T) {
	segmenter := mustOpen(t, Japanese, japaneseModel)
	_, err := segmenter.Segment("\xff")
	wantKind(t, err, ErrInvalidArgument)
	_, err = segmenter.SegmentBatch([]string{japaneseText, "\xff"})
	wantKind(t, err, ErrInvalidArgument)
	_, err = segmenter.SegmentWithPOS(japaneseText)
	wantKind(t, err, ErrPOSUnavailable)
	_, err = segmenter.SegmentWithPOSBatch([]string{japaneseText})
	wantKind(t, err, ErrPOSUnavailable)
}

func TestTheOptionsOfAUserDictionary(t *testing.T) {
	const text = "雪だるまを作る"
	first := func(opts ...Option) Token {
		t.Helper()
		tokens, err := mustOpen(t, Japanese, japanesePOSModel, opts...).SegmentWithPOS(text)
		if err != nil {
			t.Fatal(err)
		}
		return tokens[0]
	}
	if got := first(); got.Surface == "雪だるま" {
		t.Fatalf("without the word the first token is %+v: the text shows nothing", got)
	}
	if got := first(nil, WithUserWords("雪だるま"), WithUserWords("新幹線")); got.Surface != "雪だるま" {
		t.Errorf("with the word the first token is %+v", got)
	}
	tagged := first(
		WithUserWordTags(map[string]UPOS{"雪だるま": UPOSNoun}),
		WithUserWordTags(map[string]UPOS{"雪だるま": UPOSPropn, "新幹線": UPOSNoun}))
	if tagged.Surface != "雪だるま" || tagged.POS != UPOSPropn {
		t.Errorf("with the word and a tag the first token is %+v", tagged)
	}
	// At 0.0 the word is applied only where the model agrees.
	if got := first(WithUserWords("雪だるま"), WithUserWordsGate(0)); got.Surface == "雪だるま" {
		t.Errorf("with a gate of 0.0 the first token is %+v", got)
	}

	_, err := Open(Japanese, japaneseModel, WithUserWordsGate(1.5))
	wantKind(t, err, ErrInvalidArgument)
	_, err = Open(Japanese, japaneseModel, WithUserWords("\xff\xff"))
	wantKind(t, err, ErrInvalidArgument)
	_, err = Open(Japanese, japaneseModel, WithUserWordTags(map[string]UPOS{"雪だるま": UPOS(99)}))
	wantKind(t, err, ErrInvalidArgument)
}

func TestASegmenterThatIsClosed(t *testing.T) {
	segmenter := mustOpen(t, Japanese, japanesePOSModel)
	for range 2 {
		if err := segmenter.Close(); err != nil {
			t.Error(err)
		}
	}
	_, err1 := segmenter.Segment(japaneseText)
	_, err2 := segmenter.SegmentTokens(japaneseText)
	_, err3 := segmenter.SegmentWithPOS(japaneseText)
	_, err4 := segmenter.SegmentBatch([]string{japaneseText})
	_, err5 := segmenter.SegmentWithPOSBatch(nil)
	_, err6 := new(Segmenter).Segment(japaneseText)
	for i, err := range []error{err1, err2, err3, err4, err5, err6} {
		if !errors.Is(err, ErrClosed) {
			t.Errorf("call %d: the error is %v", i+1, err)
		}
	}
	if err := new(Segmenter).Close(); err != nil {
		t.Error(err)
	}
}

// Goroutines that segment with one segmenter give what one does, and a Close
// among them fails only the calls that start after it.
func TestGoroutinesShareASegmenter(t *testing.T) {
	segmenter := mustOpen(t, Japanese, japanesePOSModel)
	texts := []string{japaneseText, "東京都に住んでいます。", strings.Repeat("すもももももももものうち。", 20)}
	want, err := segmenter.SegmentWithPOSBatch(texts)
	if err != nil {
		t.Fatal(err)
	}
	var group sync.WaitGroup
	started := make(chan struct{}, 8)
	for g := range 8 {
		group.Go(func() {
			for i := 0; ; i++ {
				n := (g + i) % len(texts)
				tokens, err := segmenter.SegmentWithPOS(texts[n])
				if errors.Is(err, ErrClosed) {
					if i < 50 {
						t.Errorf("the segmenter was closed after %d calls", i)
					}
					return
				}
				if err != nil || !slices.Equal(tokens, want[n]) {
					t.Errorf("goroutine %d: %q is %v, %v", g, texts[n], tokens, err)
					return
				}
				if i == 50 {
					started <- struct{}{}
				}
			}
		})
	}
	for range 8 {
		select {
		case <-started:
		case <-time.After(time.Minute):
			t.Fatal("a goroutine did not segment 50 times in a minute")
		}
	}
	segmenter.Close()
	group.Wait()
}

// An object is freed once: by close, or by the last call that uses it when
// close came first.
func TestAnObjectIsFreedAfterItsLastUse(t *testing.T) {
	freed := 0
	newObject := func() *object[*int] {
		freed = 0
		return &object[*int]{ptr: new(int), free: func(*int) { freed++ }}
	}

	unused := newObject()
	unused.close()
	unused.close()
	if freed != 1 {
		t.Errorf("an object no call uses was freed %d times by two closes", freed)
	}
	if err := unused.use(func(*int) error { return nil }); !errors.Is(err, ErrClosed) {
		t.Errorf("a closed object was used: %v", err)
	}

	used := newObject()
	err := used.use(func(*int) error {
		return used.use(func(*int) error {
			used.close()
			if freed != 0 {
				t.Error("an object was freed while two calls use it")
			}
			return nil
		})
	})
	if err != nil || freed != 1 {
		t.Errorf("after its last use the object was freed %d times, %v", freed, err)
	}

	panicked := newObject()
	func() {
		defer func() { _ = recover() }()
		_ = panicked.use(func(*int) error { panic("a panic in a call") })
	}()
	panicked.close()
	if freed != 1 {
		t.Errorf("after a call that panicked, close freed the object %d times", freed)
	}
}

// A segmenter nobody closed is freed when the garbage collector finds it.
func TestASegmenterThatIsUnreachableIsClosed(t *testing.T) {
	segmenter, err := Open(Japanese, japaneseModel)
	if err != nil {
		t.Fatal(err)
	}
	object := segmenter.object
	runtime.KeepAlive(segmenter)
	segmenter = nil
	closed := func() bool {
		object.mu.Lock()
		defer object.mu.Unlock()
		return object.closed
	}
	for deadline := time.Now().Add(time.Minute); !closed(); time.Sleep(time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatal("the object of an unreachable segmenter was not freed in a minute")
		}
		runtime.GC()
	}
}
