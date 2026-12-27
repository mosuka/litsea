package litsea

import (
	"context"
	"crypto/sha256"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

const (
	corpus    = "litsea-c/tests/corpora/corpus.txt"
	corpusPOS = "litsea-c/tests/corpora/corpus_pos.txt"
)

// wantModel fails the test unless the file is a model that segments and, when
// withPOS is set, tags.
func wantModel(t testing.TB, path string, withPOS bool) {
	t.Helper()
	segmenter, err := Open(Japanese, path)
	if err != nil {
		t.Error(err)
		return
	}
	defer segmenter.Close()
	words, err := segmenter.Segment(japaneseText)
	if err != nil || strings.Join(words, "") != japaneseText || segmenter.HasPOS() != withPOS {
		t.Errorf("the model gives %q, %v, and HasPOS is %v", words, err, segmenter.HasPOS())
	}
}

// readFile is the content of a file.
func readFile(t testing.TB, path string) string {
	t.Helper()
	content, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return string(content)
}

// wantModelOfTheCLI fails the test unless the file is, byte for byte, the
// model the CLI trains under a name of litsea-c/tests/corpora/models.tsv.
func wantModelOfTheCLI(t *testing.T, path, name string) {
	t.Helper()
	for _, line := range strings.Split(readFile(t, "litsea-c/tests/corpora/models.tsv"), "\n") {
		columns := strings.Split(strings.TrimRight(line, "\r"), "\t")
		if columns[0] != name {
			continue
		}
		if got := fmt.Sprintf("%x", sha256.Sum256([]byte(readFile(t, path)))); got != columns[3] {
			t.Errorf("the model is not that of `litsea train %s`", columns[2])
		}
		return
	}
	t.Errorf("models.tsv has no %q", name)
}

func TestTrainingASegmentationModel(t *testing.T) {
	ctx := context.Background()
	model := filepath.Join(t.TempDir(), "japanese.model")
	metrics, err := TrainSegmentation(ctx, Japanese, []string{corpus}, model)
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "segmentation")
	wantModel(t, model, false)
	wantStage(t, *metrics, []string{"B", "O"})

	// The defaults, written out.
	_, err = TrainSegmentation(ctx, Japanese, []string{corpus}, model, nil,
		WithEpochs(10), WithPrune(0), WithCorpusFormat(CorpusAuto))
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "segmentation")

	_, err = TrainSegmentation(ctx, Japanese, []string{corpus}, model,
		WithEpochs(3), WithPrune(40), WithTagFree(), WithCorpusFormat(CorpusSpace))
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "segmentation_options")
	wantModel(t, model, false)
}

// The corpora are trained on together, in their order, and each can have a
// format of its own.
func TestTrainingOnSeveralCorpora(t *testing.T) {
	ctx := context.Background()
	dir := t.TempDir()
	model := filepath.Join(dir, "japanese.model")
	lines := strings.SplitAfter(readFile(t, corpus), "\n")
	parts := []string{filepath.Join(dir, "1.txt"), filepath.Join(dir, "2.tsv")}
	for i, text := range []string{
		strings.Join(lines[:7], ""),
		strings.ReplaceAll(strings.Join(lines[7:], ""), " ", "\t"),
	} {
		if err := os.WriteFile(parts[i], []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := TrainSegmentation(ctx, Japanese, parts, model); err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "segmentation")

	// With tabs, a line that has none is one word.
	if _, err := TrainSegmentation(ctx, Japanese, parts, model, WithCorpusFormat(CorpusTSV)); err != nil {
		t.Fatal(err)
	}
	tabs := readFile(t, model)
	if _, err := TrainSegmentation(ctx, Japanese, parts, model); err != nil {
		t.Fatal(err)
	}
	if readFile(t, model) == tabs {
		t.Error("WithCorpusFormat does not change how the corpora are read")
	}
}

func TestTrainingAPOSModel(t *testing.T) {
	ctx := context.Background()
	model := filepath.Join(t.TempDir(), "japanese_pos.model")
	metrics, err := TrainPOS(ctx, Japanese, []string{corpusPOS}, model)
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "pos")
	wantModel(t, model, true)
	wantStage(t, metrics.Segmentation, []string{"B", "O"})
	var tags []string
	for _, class := range metrics.Tagging.Classes {
		tags = append(tags, class.Label)
	}
	if len(tags) < 3 {
		t.Errorf("the classes of the tagging are %q", tags)
	}
	wantStage(t, metrics.Tagging, tags)

	// The defaults, written out.
	_, err = TrainPOS(ctx, Japanese, []string{corpusPOS}, model, nil,
		WithEpochs(10), WithFeatureSet(FeatureSetFast), WithDominance(0.99), WithCorpusFormat(CorpusAuto))
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "pos")

	_, err = TrainPOS(ctx, Japanese, []string{corpusPOS}, model,
		WithEpochs(3), WithFeatureSet(FeatureSetFull), WithDominance(0.8), WithCorpusFormat(CorpusSpace))
	if err != nil {
		t.Fatal(err)
	}
	wantModelOfTheCLI(t, model, "pos_options")
	wantModel(t, model, true)
}

// wantStage fails the test unless the metrics are of these classes and add up.
func wantStage(t *testing.T, stage MulticlassMetrics, labels []string) {
	t.Helper()
	gold := 0
	for i, class := range stage.Classes {
		gold += class.Gold
		if class.Correct > class.Predicted || class.Correct > class.Gold {
			t.Errorf("the numbers of a class do not fit: %+v", class)
		}
		if i >= len(labels) || class.Label != labels[i] {
			t.Errorf("class %d is %q, want %q", i, class.Label, labels)
		}
	}
	if len(stage.Classes) != len(labels) || gold == 0 || gold != stage.NumInstances ||
		stage.Accuracy <= 90 || stage.MacroPrecision <= 0 || stage.MacroRecall <= 0 {
		t.Errorf("the metrics do not fit: %+v", stage)
	}
}

func TestTrainingABoostedModel(t *testing.T) {
	ctx := context.Background()
	dir := t.TempDir()
	model := filepath.Join(dir, "boosted.model")
	train := func(opts ...AdaBoostOption) (string, *BinaryMetrics) {
		t.Helper()
		metrics, err := TrainAdaBoost(ctx, Japanese, []string{corpus}, model, opts...)
		if err != nil {
			t.Fatal(err)
		}
		return readFile(t, model), metrics
	}
	boosted, metrics := train()
	wantModel(t, model, false)
	sum := metrics.TruePositives + metrics.FalsePositives + metrics.FalseNegatives + metrics.TrueNegatives
	if metrics.NumInstances == 0 || sum != metrics.NumInstances {
		t.Errorf("the metrics do not add up: %+v", metrics)
	}
	for _, percent := range []float64{metrics.Accuracy, metrics.Precision, metrics.Recall} {
		if percent <= 50 || percent > 100 {
			t.Errorf("a share is not a percentage of a model that learned: %+v", metrics)
		}
	}
	if again, _ := train(nil, WithIterations(100), WithThreshold(0.01), WithCorpusFormat(CorpusAuto)); again != boosted {
		t.Error("the defaults are not those the options say")
	}

	// Each option changes the model.
	three, _ := train(WithIterations(3))
	if strings.Count(three, "\n") >= strings.Count(boosted, "\n") {
		t.Error("WithIterations(3) does not make a smaller model")
	}
	if high, _ := train(WithThreshold(0.1)); strings.Count(high, "\n") >= strings.Count(boosted, "\n") {
		t.Error("WithThreshold(0.1) does not make a smaller model")
	}
	if tagFree, _ := train(WithTagFree()); tagFree == boosted {
		t.Error("WithTagFree does not change the model")
	}
	base := filepath.Join(dir, "base.model")
	if err := os.WriteFile(base, []byte(three), 0o600); err != nil {
		t.Fatal(err)
	}
	if further, _ := train(WithIterations(3), WithBaseModel(base)); strings.Count(further, "\n") <= strings.Count(three, "\n") {
		t.Error("WithBaseModel does not go on from the model")
	}
	// An empty name, as of a variable that is not set, is not no model.
	for _, uri := range []string{"no/such.model", ""} {
		_, err := TrainAdaBoost(ctx, Japanese, []string{corpus}, model, WithBaseModel(uri))
		wantKind(t, err, ErrIO)
	}
}

func TestTrainingsThatCannotStart(t *testing.T) {
	ctx := context.Background()
	dir := t.TempDir()
	model := filepath.Join(dir, "japanese.model")
	mixed := filepath.Join(dir, "mixed.txt")
	if err := os.WriteFile(mixed, []byte("これ/PRON は/ADP\nテスト です/AUX\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	type arguments struct {
		language Language
		corpora  []string
		model    string
	}
	for _, c := range []struct {
		arguments
		want error
	}{
		{arguments{Japanese, []string{corpusPOS, "no/such.txt"}, model}, ErrIO},
		{arguments{Japanese, []string{corpusPOS, "\xff"}, model}, ErrInvalidArgument},
		{arguments{Japanese, nil, model}, ErrInvalidArgument},
		{arguments{Language(99), []string{corpusPOS}, model}, ErrInvalidArgument},
		{arguments{Japanese, []string{mixed}, model}, ErrParse},
		{arguments{Japanese, []string{corpusPOS}, filepath.Join(dir, "no", "such.model")}, ErrIO},
		// A file that is no model is not replaced.
		{arguments{Japanese, []string{corpusPOS}, mixed}, ErrInvalidArgument},
	} {
		_, err := TrainSegmentation(ctx, c.language, c.corpora, c.model)
		wantKind(t, err, c.want)
		_, err = TrainPOS(ctx, c.language, c.corpora, c.model)
		wantKind(t, err, c.want)
		_, err = TrainAdaBoost(ctx, c.language, c.corpora, c.model)
		wantKind(t, err, c.want)
	}

	// The corpus has no tags.
	_, err := TrainPOS(ctx, Japanese, []string{corpus}, model)
	wantKind(t, err, ErrInvalidArgument)

	for _, opt := range []SegmentationOption{WithEpochs(-1), WithEpochs(0), WithPrune(-1), WithCorpusFormat(9)} {
		_, err := TrainSegmentation(ctx, Japanese, []string{corpus}, model, opt)
		wantKind(t, err, ErrInvalidArgument)
	}
	for _, opt := range []POSOption{WithEpochs(-1), WithEpochs(0), WithFeatureSet(9), WithDominance(0.4), WithCorpusFormat(9)} {
		_, err := TrainPOS(ctx, Japanese, []string{corpusPOS}, model, opt)
		wantKind(t, err, ErrInvalidArgument)
	}
	for _, opt := range []AdaBoostOption{WithIterations(-1), WithCorpusFormat(9)} {
		_, err := TrainAdaBoost(ctx, Japanese, []string{corpus}, model, opt)
		wantKind(t, err, ErrInvalidArgument)
	}
	if _, err := os.Stat(model); err == nil {
		t.Error("a training that did not start wrote a model")
	}
}

// A context that is done stops a training that would go on for days. The model
// is written, and the call is no failure.
func TestAContextStopsATraining(t *testing.T) {
	model := filepath.Join(t.TempDir(), "japanese.model")

	// Before the training: it does not start, so the error is that of the
	// context alone, and there is no model.
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if metrics, err := TrainSegmentation(ctx, Japanese, []string{corpus}, model); metrics != nil || err != context.Canceled {
		t.Errorf("with a context that is done the training gives %+v, %v", metrics, err)
	}
	if metrics, err := TrainPOS(ctx, Japanese, []string{corpusPOS}, model); metrics != nil || err != context.Canceled {
		t.Errorf("with a context that is done the training gives %+v, %v", metrics, err)
	}
	if metrics, err := TrainAdaBoost(ctx, Japanese, []string{corpus}, model); metrics != nil || err != context.Canceled {
		t.Errorf("with a context that is done the training gives %+v, %v", metrics, err)
	}
	if _, err := os.Stat(model); err == nil {
		t.Error("a training that did not start wrote a model")
	}

	// While it trains.
	for name, train := range map[string]func(ctx context.Context, model string) error{
		"segmentation": func(ctx context.Context, model string) error {
			_, err := TrainSegmentation(ctx, Japanese, []string{corpus}, model, WithEpochs(1_000_000_000))
			return err
		},
		"pos": func(ctx context.Context, model string) error {
			_, err := TrainPOS(ctx, Japanese, []string{corpusPOS}, model, WithEpochs(1_000_000_000))
			return err
		},
	} {
		ctx, cancel := context.WithTimeout(context.Background(), 500*time.Millisecond)
		defer cancel()
		model := filepath.Join(t.TempDir(), name+".model")
		done := make(chan error, 1)
		go func() { done <- train(ctx, model) }()
		select {
		case err := <-done:
			if err != nil || ctx.Err() == nil {
				t.Errorf("%s: the training gives %v, and the context is done: %v", name, err, ctx.Err())
			}
			wantModel(t, model, name == "pos")
		case <-time.After(time.Minute):
			t.Fatalf("%s: the training did not stop in a minute", name)
		}
	}
}
