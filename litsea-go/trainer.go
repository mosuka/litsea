package litsea

// #include "litsea.h"
import "C"

import (
	"context"
	"fmt"
	"runtime"
	"sync"
)

// Trainer trains a segmentation model (AdaBoost) from the features [Extract]
// wrote. [NewTrainer] makes one, and Close frees it. Its calls take turns.
type Trainer struct {
	// turn is held by the call that uses the trainer: the library trains
	// with one at a time.
	turn    sync.Mutex
	object  *object[*C.LitseaTrainer]
	cleanup runtime.Cleanup
}

// NewTrainer reads the features at featuresPath. A training stops after
// numIterations rounds, or when the best feature that is left is not better
// than threshold.
//
// It fails with [ErrIO] when the features cannot be read, with [ErrParse]
// when they are malformed, and with [ErrInvalidArgument] for a negative
// number of rounds.
func NewTrainer(threshold float64, numIterations int, featuresPath string) (*Trainer, error) {
	iterations, err := sizeArg("the number of iterations", numIterations)
	if err != nil {
		return nil, err
	}
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LitseaTrainer
	var cerr *C.LitseaError
	p, n := textArg(featuresPath)
	status := C.litsea_trainer_new(C.double(threshold), iterations, p, n, &out, &cerr)
	runtime.KeepAlive(featuresPath)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	t := &Trainer{object: &object[*C.LitseaTrainer]{
		ptr:  out,
		free: func(p *C.LitseaTrainer) { C.litsea_trainer_free(p) },
	}}
	t.cleanup = runtime.AddCleanup(t, (*object[*C.LitseaTrainer]).close, t.object)
	return t, nil
}

// LoadModel loads a model, from what [OpenURI] takes, for the training to go
// on from. It fails as [OpenURI] does.
func (t *Trainer) LoadModel(uri string) error {
	t.turn.Lock()
	defer t.turn.Unlock()
	return t.object.use(func(trainer *C.LitseaTrainer) error {
		var cerr *C.LitseaError
		p, n := textArg(uri)
		status := C.litsea_trainer_load_model(trainer, p, n, &cerr)
		runtime.KeepAlive(uri)
		return takeError(status, cerr)
	})
}

// Train trains the model, writes it to the file modelPath, and returns how
// well it fits the features. The call returns when the training is over.
//
// When ctx is done, the training stops at its next round, and the model is
// written as far as it was trained. This is no failure: the error is nil, and
// ctx.Err() tells that the training was cut short. A training that ctx ends
// before it has learned anything has no model to write, and fails with an
// error that is ctx.Err() (errors.Is).
//
// It fails with [ErrIO] when the model cannot be written, and with
// [ErrClosed] after Close.
func (t *Trainer) Train(ctx context.Context, modelPath string) (*BinaryMetrics, error) {
	t.turn.Lock()
	defer t.turn.Unlock()
	var metrics C.LitseaBinaryMetrics
	err := t.object.use(func(trainer *C.LitseaTrainer) error {
		return withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
			p, n := textArg(modelPath)
			defer runtime.KeepAlive(modelPath)
			return C.litsea_trainer_train(trainer, cancel, p, n, &metrics, cerr)
		})
	})
	if err != nil {
		return nil, err
	}
	return binaryMetricsOf(metrics), nil
}

// Close frees the trainer. A training that is running goes on to its end, and
// a call that starts later fails with [ErrClosed]. A second Close does
// nothing. It always returns nil.
func (t *Trainer) Close() error {
	t.cleanup.Stop()
	t.object.close()
	return nil
}

// PerceptronTrainer trains a model with any labels (averaged perceptron) from
// a file of features. [NewPerceptronTrainer] makes one, and Close frees it.
// Its calls take turns.
type PerceptronTrainer struct {
	turn    sync.Mutex
	object  *object[*C.LitseaPerceptronTrainer]
	cleanup runtime.Cleanup
}

// NewPerceptronTrainer reads the features at featuresPath. A training goes
// over them numEpochs times. It fails as [NewTrainer] does.
func NewPerceptronTrainer(numEpochs int, featuresPath string) (*PerceptronTrainer, error) {
	epochs, err := sizeArg("the number of epochs", numEpochs)
	if err != nil {
		return nil, err
	}
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LitseaPerceptronTrainer
	var cerr *C.LitseaError
	p, n := textArg(featuresPath)
	status := C.litsea_perceptron_trainer_new(epochs, p, n, &out, &cerr)
	runtime.KeepAlive(featuresPath)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	t := &PerceptronTrainer{object: &object[*C.LitseaPerceptronTrainer]{
		ptr:  out,
		free: func(p *C.LitseaPerceptronTrainer) { C.litsea_perceptron_trainer_free(p) },
	}}
	t.cleanup = runtime.AddCleanup(t, (*object[*C.LitseaPerceptronTrainer]).close, t.object)
	return t, nil
}

// LoadModel loads a model, from what [OpenURI] takes, for the training to go
// on from. It fails as [OpenURI] does.
func (t *PerceptronTrainer) LoadModel(uri string) error {
	t.turn.Lock()
	defer t.turn.Unlock()
	return t.object.use(func(trainer *C.LitseaPerceptronTrainer) error {
		var cerr *C.LitseaError
		p, n := textArg(uri)
		status := C.litsea_perceptron_trainer_load_model(trainer, p, n, &cerr)
		runtime.KeepAlive(uri)
		return takeError(status, cerr)
	})
}

// Train trains the model, writes it to the file modelPath, and returns how
// well it fits the features. The context and the failures are those of
// [Trainer.Train]; the training looks at the context for each instance.
func (t *PerceptronTrainer) Train(ctx context.Context, modelPath string) (*MulticlassMetrics, error) {
	t.turn.Lock()
	defer t.turn.Unlock()
	var metrics *C.LitseaMulticlassMetrics
	err := t.object.use(func(trainer *C.LitseaPerceptronTrainer) error {
		return withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
			p, n := textArg(modelPath)
			defer runtime.KeepAlive(modelPath)
			return C.litsea_perceptron_trainer_train(trainer, cancel, p, n, &metrics, cerr)
		})
	})
	if err != nil {
		return nil, err
	}
	out := takeMulticlassMetrics(metrics)
	return &out, nil
}

// Close frees the trainer, as [Trainer.Close] does.
func (t *PerceptronTrainer) Close() error {
	t.cleanup.Stop()
	t.object.close()
	return nil
}

// TwoStageTrainer trains a model that segments and tags, from the features
// [ExtractTwoStage] wrote. It trains once. [NewTwoStageTrainer] makes one,
// and Close frees it. Its calls take turns.
type TwoStageTrainer struct {
	turn    sync.Mutex
	object  *object[*C.LitseaTwoStageTrainer]
	cleanup runtime.Cleanup
}

// TwoStageOption is an option of [NewTwoStageTrainer]: [WithDominance].
type TwoStageOption func(*twoStageOptions)

// twoStageOptions are what the options set.
type twoStageOptions struct {
	dominance float64
}

// WithDominance sets the share, more than 0.5 and at most 1.0, of its places
// in the corpus in which a word must have one tag to always get that tag. The
// default is 0.99.
func WithDominance(dominance float64) TwoStageOption {
	return func(o *twoStageOptions) { o.dominance = dominance }
}

// NewTwoStageTrainer reads the features [ExtractTwoStage] wrote with the
// prefix featuresPrefix. A training goes over them numEpochs times. It fails
// as [NewTrainer] does, and with [ErrInvalidArgument] for a dominance out of
// its range.
func NewTwoStageTrainer(numEpochs int, featuresPrefix string, opts ...TwoStageOption) (*TwoStageTrainer, error) {
	o := twoStageOptions{dominance: C.LITSEA_DEFAULT_DOMINANCE}
	for _, opt := range opts {
		if opt != nil {
			opt(&o)
		}
	}
	epochs, err := sizeArg("the number of epochs", numEpochs)
	if err != nil {
		return nil, err
	}
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	var out *C.LitseaTwoStageTrainer
	var cerr *C.LitseaError
	p, n := textArg(featuresPrefix)
	status := C.litsea_two_stage_trainer_new(epochs, C.double(o.dominance), p, n, &out, &cerr)
	runtime.KeepAlive(featuresPrefix)
	if err := takeError(status, cerr); err != nil {
		return nil, err
	}
	t := &TwoStageTrainer{object: &object[*C.LitseaTwoStageTrainer]{
		ptr:  out,
		free: func(p *C.LitseaTwoStageTrainer) { C.litsea_two_stage_trainer_free(p) },
	}}
	t.cleanup = runtime.AddCleanup(t, (*object[*C.LitseaTwoStageTrainer]).close, t.object)
	return t, nil
}

// Available reports whether the trainer can still train: false once it has,
// and after Close. It waits for a training that is running.
func (t *TwoStageTrainer) Available() bool {
	t.turn.Lock()
	defer t.turn.Unlock()
	available := false
	// The only failure is ErrClosed, which leaves it false.
	_ = t.object.use(func(trainer *C.LitseaTwoStageTrainer) error {
		available = bool(C.litsea_two_stage_trainer_is_available(trainer))
		return nil
	})
	return available
}

// Train trains the two stages, writes the model to the file modelPath, and
// returns how well each stage fits the features. The context and the failures
// are those of [PerceptronTrainer.Train]. A second call fails with
// [ErrInvalidArgument]: make a new trainer to train again.
func (t *TwoStageTrainer) Train(ctx context.Context, modelPath string) (*TwoStageMetrics, error) {
	t.turn.Lock()
	defer t.turn.Unlock()
	var stage1, stage2 *C.LitseaMulticlassMetrics
	err := t.object.use(func(trainer *C.LitseaTwoStageTrainer) error {
		return withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
			p, n := textArg(modelPath)
			defer runtime.KeepAlive(modelPath)
			return C.litsea_two_stage_trainer_train(trainer, cancel, p, n, &stage1, &stage2, cerr)
		})
	})
	if err != nil {
		return nil, err
	}
	return &TwoStageMetrics{
		Segmentation: takeMulticlassMetrics(stage1),
		Tagging:      takeMulticlassMetrics(stage2),
	}, nil
}

// Close frees the trainer, as [Trainer.Close] does.
func (t *TwoStageTrainer) Close() error {
	t.cleanup.Stop()
	t.object.close()
	return nil
}

// withCancel runs a training with a cancel token of the library, which is
// cancelled when ctx is done. It does not start one when ctx is done already.
func withCancel(ctx context.Context, train func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	var token *C.LitseaCancelToken
	var cerr *C.LitseaError
	if err := takeError(C.litsea_cancel_token_new(&token, &cerr), cerr); err != nil {
		return err
	}
	defer C.litsea_cancel_token_free(token)
	cancelled := make(chan struct{})
	stop := context.AfterFunc(ctx, func() {
		defer close(cancelled)
		C.litsea_cancel_token_cancel(token)
	})
	defer func() {
		// A function that has started uses the token, which is freed after
		// it.
		if !stop() {
			<-cancelled
		}
	}()
	err := takeError(train(token, &cerr), cerr)
	if done := ctx.Err(); err != nil && done != nil {
		// The library does not write a model that learned nothing, and
		// its error does not say that the training was cancelled.
		return fmt.Errorf("%w (%w)", err, done)
	}
	return err
}
