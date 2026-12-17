package litsea

import (
	"context"
	"errors"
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

// extracted is the file of the features of the corpus.
func extracted(t testing.TB, opts ...ExtractOption) string {
	t.Helper()
	features := filepath.Join(t.TempDir(), "features.txt")
	if err := Extract(Japanese, corpus, features, opts...); err != nil {
		t.Fatal(err)
	}
	return features
}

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

func TestTrainingASegmentationModel(t *testing.T) {
	trainer, err := NewTrainer(0.01, 50, extracted(t))
	if err != nil {
		t.Fatal(err)
	}
	defer trainer.Close()
	model := filepath.Join(t.TempDir(), "japanese.model")
	metrics, err := trainer.Train(context.Background(), model)
	if err != nil {
		t.Fatal(err)
	}
	sum := metrics.TruePositives + metrics.FalsePositives + metrics.FalseNegatives + metrics.TrueNegatives
	if metrics.NumInstances == 0 || sum != metrics.NumInstances {
		t.Errorf("the metrics do not add up: %+v", metrics)
	}
	for _, percent := range []float64{metrics.Accuracy, metrics.Precision, metrics.Recall} {
		if percent <= 50 || percent > 100 {
			t.Errorf("a share is not a percentage of a model that learned: %+v", metrics)
		}
	}
	wantModel(t, model, false)

	// On from the model.
	if err := trainer.LoadModel(model); err != nil {
		t.Fatal(err)
	}
	again := filepath.Join(t.TempDir(), "again.model")
	if _, err := trainer.Train(context.Background(), again); err != nil {
		t.Fatal(err)
	}
	wantModel(t, again, false)

	wantKind(t, trainer.LoadModel("no/such.model"), ErrIO)
	_, err = trainer.Train(context.Background(), "no/such/directory/japanese.model")
	wantKind(t, err, ErrIO)
}

func TestTrainingATwoStageModel(t *testing.T) {
	prefix := filepath.Join(t.TempDir(), "features")
	if err := ExtractTwoStage(Japanese, corpusPOS, prefix); err != nil {
		t.Fatal(err)
	}
	trainer, err := NewTwoStageTrainer(5, prefix)
	if err != nil {
		t.Fatal(err)
	}
	defer trainer.Close()
	if !trainer.Available() {
		t.Error("a new trainer cannot train")
	}
	model := filepath.Join(t.TempDir(), "japanese_pos.model")
	metrics, err := trainer.Train(context.Background(), model)
	if err != nil {
		t.Fatal(err)
	}
	classes := metrics.Segmentation.Classes
	if len(classes) != 2 || classes[0].Label != "B" || classes[1].Label != "O" {
		t.Errorf("the classes of the segmentation are %+v", classes)
	}
	if len(metrics.Tagging.Classes) < 3 {
		t.Errorf("the classes of the tagging are %+v", metrics.Tagging.Classes)
	}
	for _, stage := range []MulticlassMetrics{metrics.Segmentation, metrics.Tagging} {
		gold := 0
		for _, class := range stage.Classes {
			gold += class.Gold
			if class.Correct > class.Predicted || class.Correct > class.Gold {
				t.Errorf("the numbers of a class do not fit: %+v", class)
			}
		}
		if gold != stage.NumInstances || stage.Accuracy <= 50 || stage.MacroPrecision <= 0 || stage.MacroRecall <= 0 {
			t.Errorf("the metrics of a stage do not fit: %+v", stage)
		}
	}
	wantModel(t, model, true)

	if trainer.Available() {
		t.Error("a trainer that has trained can train again")
	}
	_, err = trainer.Train(context.Background(), model)
	wantKind(t, err, ErrInvalidArgument)
}

// Each option reaches the library: it changes the features, or fails the
// call.
func TestTheOptionsOfATraining(t *testing.T) {
	read := func(path string) string {
		t.Helper()
		content, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		return string(content)
	}
	plain := read(extracted(t))
	if tagFree := read(extracted(t, nil, WithTagFree())); tagFree == plain || tagFree == "" {
		t.Error("WithTagFree does not change the features")
	}

	// The corpus with tabs between its words has the same features.
	tabs := filepath.Join(t.TempDir(), "corpus.tsv")
	if err := os.WriteFile(tabs, []byte(strings.ReplaceAll(read(corpus), " ", "\t")), 0o600); err != nil {
		t.Fatal(err)
	}
	features := filepath.Join(t.TempDir(), "features.txt")
	if err := Extract(Japanese, tabs, features, WithCorpusFormat(CorpusTSV)); err != nil {
		t.Fatal(err)
	}
	if read(features) != plain {
		t.Error("the features of a corpus with tabs are not those of the one with spaces")
	}

	stage2 := func(opts ...ExtractTwoStageOption) string {
		t.Helper()
		prefix := filepath.Join(t.TempDir(), "features")
		if err := ExtractTwoStage(Japanese, corpusPOS, prefix, opts...); err != nil {
			t.Fatal(err)
		}
		return read(prefix + ".stage2")
	}
	fast := stage2()
	if stage2(WithFeatureSet(FeatureSetFast), WithCorpusFormat(CorpusPlainText)) != fast {
		t.Error("the default feature set is not FeatureSetFast")
	}
	if len(stage2(WithFeatureSet(FeatureSetFull))) <= len(fast) {
		t.Error("FeatureSetFull does not write more features than FeatureSetFast")
	}

	prefix := filepath.Join(t.TempDir(), "features")
	if err := ExtractTwoStage(Japanese, corpusPOS, prefix); err != nil {
		t.Fatal(err)
	}
	_, err := NewTwoStageTrainer(1, prefix, WithDominance(0.4))
	wantKind(t, err, ErrInvalidArgument)
	trainer, err := NewTwoStageTrainer(1, prefix, nil, WithDominance(1))
	if err != nil {
		t.Fatal(err)
	}
	trainer.Close()
}

func TestTrainingsThatCannotStart(t *testing.T) {
	features := filepath.Join(t.TempDir(), "features.txt")
	wantKind(t, Extract(Japanese, "no/such.txt", features), ErrIO)
	wantKind(t, Extract(Language(99), corpus, features), ErrInvalidArgument)
	wantKind(t, Extract(Japanese, corpus, features, WithCorpusFormat(9)), ErrInvalidArgument)
	wantKind(t, ExtractTwoStage(Japanese, "no/such.txt", features), ErrIO)
	wantKind(t, ExtractTwoStage(Japanese, corpusPOS, features, WithFeatureSet(9)), ErrInvalidArgument)
	for _, path := range []string{"no/such.txt", "\xff"} {
		want := ErrIO
		if path == "\xff" {
			want = ErrInvalidArgument
		}
		_, err := NewTrainer(0.01, 1, path)
		wantKind(t, err, want)
		_, err = NewPerceptronTrainer(1, path)
		wantKind(t, err, want)
		_, err = NewTwoStageTrainer(1, path)
		wantKind(t, err, want)
	}
	_, err := NewTrainer(0.01, -1, features)
	wantKind(t, err, ErrInvalidArgument)
	_, err = NewPerceptronTrainer(-1, features)
	wantKind(t, err, ErrInvalidArgument)
	_, err = NewTwoStageTrainer(-1, features)
	wantKind(t, err, ErrInvalidArgument)
}

// A context that is done stops a training that would go on for days. The
// model is written, and the call is no failure.
func TestAContextStopsATraining(t *testing.T) {
	model := filepath.Join(t.TempDir(), "perceptron.model")
	trainer, err := NewPerceptronTrainer(1_000_000_000, extracted(t))
	if err != nil {
		t.Fatal(err)
	}
	defer trainer.Close()

	// Before the training: it does not start, and there is no model.
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if metrics, err := trainer.Train(ctx, model); metrics != nil || !errors.Is(err, context.Canceled) {
		t.Errorf("with a context that is done the training gives %+v, %v", metrics, err)
	}
	if _, err := os.Stat(model); err == nil {
		t.Error("a training that did not start wrote a model")
	}

	// While it trains.
	ctx, cancel = context.WithTimeout(context.Background(), 500*time.Millisecond)
	defer cancel()
	type outcome struct {
		metrics *MulticlassMetrics
		err     error
	}
	done := make(chan outcome, 1)
	go func() {
		metrics, err := trainer.Train(ctx, model)
		done <- outcome{metrics, err}
	}()
	select {
	case got := <-done:
		if got.err != nil || got.metrics == nil || ctx.Err() == nil {
			t.Errorf("the training gives %+v, %v, and the context is done: %v", got.metrics, got.err, ctx.Err())
		}
		if _, err := os.Stat(model); err != nil {
			t.Errorf("the model was not written: %v", err)
		}
	case <-time.After(time.Minute):
		t.Fatal("the training did not stop in a minute")
	}
}

// The calls on a trainer take turns, and a Close does not wait for the one
// that trains, which goes on to its end.
func TestTheCallsOnATrainerTakeTurns(t *testing.T) {
	model := filepath.Join(t.TempDir(), "perceptron.model")
	trainer, err := NewPerceptronTrainer(1_000_000_000, extracted(t))
	if err != nil {
		t.Fatal(err)
	}
	defer trainer.Close()
	ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
	defer cancel()
	trained := make(chan error, 1)
	go func() {
		_, err := trainer.Train(ctx, model)
		trained <- err
	}()
	training := func() bool {
		trainer.object.mu.Lock()
		defer trainer.object.mu.Unlock()
		return trainer.object.uses == 1
	}
	for !training() {
		if ctx.Err() != nil {
			t.Fatal("the training did not start in a minute")
		}
		time.Sleep(time.Millisecond)
	}

	loaded := make(chan error, 1)
	go func() { loaded <- trainer.LoadModel("no/such.model") }()
	select {
	case err := <-loaded:
		t.Errorf("a call did not wait for the one that trains: %v", err)
	case <-time.After(200 * time.Millisecond):
	}
	trainer.Close()
	if !training() {
		t.Error("a Close ended the training")
	}
	cancel()
	select {
	case err := <-trained:
		if err != nil {
			t.Errorf("the training that a Close came in fails: %v", err)
		}
	case <-time.After(time.Minute):
		t.Fatal("the training did not stop in a minute")
	}
	select {
	case err := <-loaded:
		if !errors.Is(err, ErrClosed) {
			t.Errorf("the call that waited gives %v, want ErrClosed", err)
		}
	default:
	}
	if _, err := os.Stat(model); err != nil {
		t.Errorf("the model was not written: %v", err)
	}
}

// The trainers take a model to go on from, and fail after Close.
func TestTrainersThatAreClosed(t *testing.T) {
	ctx := context.Background()
	features := extracted(t)
	model := filepath.Join(t.TempDir(), "model")

	binary, err := NewTrainer(0.01, 1, features)
	if err != nil {
		t.Fatal(err)
	}
	perceptron, err := NewPerceptronTrainer(1, features)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := perceptron.Train(ctx, model); err != nil {
		t.Fatal(err)
	}
	if err := perceptron.LoadModel(model); err != nil {
		t.Fatal(err)
	}
	wantKind(t, perceptron.LoadModel("no/such.model"), ErrIO)
	prefix := filepath.Join(t.TempDir(), "features")
	if err := ExtractTwoStage(Japanese, corpusPOS, prefix); err != nil {
		t.Fatal(err)
	}
	twoStage, err := NewTwoStageTrainer(1, prefix)
	if err != nil {
		t.Fatal(err)
	}

	for range 2 {
		if err := errors.Join(binary.Close(), perceptron.Close(), twoStage.Close()); err != nil {
			t.Error(err)
		}
	}
	_, err1 := binary.Train(ctx, model)
	_, err2 := perceptron.Train(ctx, model)
	_, err3 := twoStage.Train(ctx, model)
	for i, err := range []error{err1, err2, err3, binary.LoadModel(model), perceptron.LoadModel(model)} {
		if !errors.Is(err, ErrClosed) {
			t.Errorf("call %d: the error is %v", i+1, err)
		}
	}
	if twoStage.Available() {
		t.Error("a trainer that is closed can train")
	}
}
