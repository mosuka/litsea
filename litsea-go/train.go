package litsea

// #include "litsea.h"
import "C"

import (
	"context"
	"fmt"
	"runtime"
)

// CorpusFormat is what separates the words of a corpus, which has one sentence
// per line.
type CorpusFormat uint32

// The formats of a corpus.
const (
	// CorpusAuto reads the format from each file: a corpus with a tab is
	// CorpusTSV.
	CorpusAuto CorpusFormat = C.LITSEA_CORPUS_FORMAT_AUTO
	// CorpusSpace is a space.
	CorpusSpace CorpusFormat = C.LITSEA_CORPUS_FORMAT_SPACE
	// CorpusTSV is a tab. A word can be or hold a space.
	CorpusTSV CorpusFormat = C.LITSEA_CORPUS_FORMAT_TSV
)

// FeatureSet is the features of the tagger of a POS model.
type FeatureSet uint32

// The feature sets.
const (
	// FeatureSetFull is every feature: the best quality.
	FeatureSetFull FeatureSet = C.LITSEA_FEATURE_SET_FULL
	// FeatureSetBalanced is the features of FeatureSetFast and some more.
	FeatureSetBalanced FeatureSet = C.LITSEA_FEATURE_SET_BALANCED
	// FeatureSetFast is the fewest features: the best throughput.
	FeatureSetFast FeatureSet = C.LITSEA_FEATURE_SET_FAST
)

// ParseFeatureSet reads a feature set from its name ("full", "balanced" or
// "fast"), in any case. It fails with [ErrInvalidArgument] for another name.
func ParseFeatureSet(name string) (FeatureSet, error) {
	var set C.LitseaFeatureSet
	var cerr *C.LitseaError
	p, n := textArg(name)
	status := C.litsea_feature_set_parse(p, n, &set, &cerr)
	runtime.KeepAlive(name)
	return FeatureSet(set), takeError(status, cerr)
}

// String returns the name of the feature set, such as "fast", which
// [ParseFeatureSet] reads.
func (f FeatureSet) String() string {
	if name := C.litsea_feature_set_name(C.LitseaFeatureSet(f)); name != nil {
		return C.GoString(name)
	}
	return fmt.Sprintf("FeatureSet(%d)", uint32(f))
}

// SegmentationOption is an option of [TrainSegmentation]: [WithEpochs],
// [WithPrune], [WithTagFree] and [WithCorpusFormat].
type SegmentationOption interface{ applySegmentation(*trainOptions) }

// POSOption is an option of [TrainPOS]: [WithEpochs], [WithFeatureSet],
// [WithDominance] and [WithCorpusFormat].
type POSOption interface{ applyPOS(*trainOptions) }

// AdaBoostOption is an option of [TrainAdaBoost]: [WithIterations],
// [WithThreshold], [WithTagFree], [WithBaseModel] and [WithCorpusFormat].
type AdaBoostOption interface{ applyAdaBoost(*trainOptions) }

// CorpusOption is an option of every training.
type CorpusOption interface {
	SegmentationOption
	POSOption
	AdaBoostOption
}

// EpochsOption is an option of [TrainSegmentation] and [TrainPOS].
type EpochsOption interface {
	SegmentationOption
	POSOption
}

// TagFreeOption is an option of [TrainSegmentation] and [TrainAdaBoost].
type TagFreeOption interface {
	SegmentationOption
	AdaBoostOption
}

// trainOptions are what the options of the trainings set. Each training reads
// its own.
type trainOptions struct {
	epochs     int
	prune      int
	tagFree    bool
	featureSet FeatureSet
	dominance  float64
	iterations int
	threshold  float64
	baseModel  *string
	format     CorpusFormat
}

type segmentationOption func(*trainOptions)

func (f segmentationOption) applySegmentation(o *trainOptions) { f(o) }

type posOption func(*trainOptions)

func (f posOption) applyPOS(o *trainOptions) { f(o) }

type adaBoostOption func(*trainOptions)

func (f adaBoostOption) applyAdaBoost(o *trainOptions) { f(o) }

type corpusOption func(*trainOptions)

func (f corpusOption) applySegmentation(o *trainOptions) { f(o) }
func (f corpusOption) applyPOS(o *trainOptions)          { f(o) }
func (f corpusOption) applyAdaBoost(o *trainOptions)     { f(o) }

type epochsOption func(*trainOptions)

func (f epochsOption) applySegmentation(o *trainOptions) { f(o) }
func (f epochsOption) applyPOS(o *trainOptions)          { f(o) }

type tagFreeOption func(*trainOptions)

func (f tagFreeOption) applySegmentation(o *trainOptions) { f(o) }
func (f tagFreeOption) applyAdaBoost(o *trainOptions)     { f(o) }

// WithEpochs sets how many times the training goes through the corpora. The
// default is 10.
func WithEpochs(epochs int) EpochsOption {
	return epochsOption(func(o *trainOptions) { o.epochs = epochs })
}

// WithPrune keeps only so many features, those with the largest weights, and
// trains the model a second time, with these alone. The default, 0, keeps all
// of them.
func WithPrune(features int) SegmentationOption {
	return segmentationOption(func(o *trainOptions) { o.prune = features })
}

// WithTagFree leaves out the features that read the boundaries decided before.
// The model is then faster, and for a language written with spaces about as
// good.
func WithTagFree() TagFreeOption {
	return tagFreeOption(func(o *trainOptions) { o.tagFree = true })
}

// WithFeatureSet sets the features of the tagger. The default is
// [FeatureSetFast].
func WithFeatureSet(set FeatureSet) POSOption {
	return posOption(func(o *trainOptions) { o.featureSet = set })
}

// WithDominance sets the share of its occurrences, more than 0.5 and at most
// 1.0, that the most frequent tag of a word needs for the word to be tagged
// without the classifier. The default is 0.99.
func WithDominance(share float64) POSOption {
	return posOption(func(o *trainOptions) { o.dominance = share })
}

// WithIterations sets the largest number of rounds. The default is 100.
func WithIterations(iterations int) AdaBoostOption {
	return adaBoostOption(func(o *trainOptions) { o.iterations = iterations })
}

// WithThreshold stops the training when no feature is better than chance by
// this much. The default is 0.01.
func WithThreshold(threshold float64) AdaBoostOption {
	return adaBoostOption(func(o *trainOptions) { o.threshold = threshold })
}

// WithBaseModel makes the training go on from a model, from what [OpenURI]
// takes. It must come from [TrainAdaBoost]: any other model, as the bundled
// ones, gets worse.
func WithBaseModel(uri string) AdaBoostOption {
	return adaBoostOption(func(o *trainOptions) { o.baseModel = &uri })
}

// WithCorpusFormat says how the corpora are written, instead of reading it
// from them.
func WithCorpusFormat(format CorpusFormat) CorpusOption {
	return corpusOption(func(o *trainOptions) { o.format = format })
}

// TrainSegmentation trains a segmentation model with an averaged perceptron,
// writes it to the file modelPath, and returns how well it fits the corpora.
// The classes of the metrics are "B", a place where a word begins, and "O", any
// other place. The bundled segmentation models are trained this way.
//
// The corpora are files, trained on in this order. A file that is already at
// modelPath stays until the new model is complete, and one that is no model is
// not replaced.
//
// The call returns when the training is over. When ctx is done, the training
// stops soon, and the model is written as far as it was trained. This is no
// failure: the error is nil, and ctx.Err() tells that the training was cut
// short. A training that ctx ends before it has learned anything has no model
// to write, and fails with an error that is ctx.Err() (errors.Is).
//
// It fails with [ErrIO] when a corpus cannot be read or the model cannot be
// written, with [ErrParse] for a corpus that is malformed, and with
// [ErrInvalidArgument] for a language, a corpus or an option that a training
// cannot use.
func TrainSegmentation(ctx context.Context, language Language, corpora []string, modelPath string, opts ...SegmentationOption) (*MulticlassMetrics, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	options := C.litsea_segmentation_options_default()
	o := trainOptions{epochs: int(options.epochs)}
	for _, opt := range opts {
		if opt != nil {
			opt.applySegmentation(&o)
		}
	}
	var err error
	if options.epochs, err = sizeArg("the number of epochs", o.epochs); err != nil {
		return nil, err
	}
	if options.prune, err = sizeArg("the number of features to keep", o.prune); err != nil {
		return nil, err
	}
	options.tag_free = C.bool(o.tagFree)
	options.format = C.LitseaCorpusFormat(o.format)

	var metrics *C.LitseaMulticlassMetrics
	err = withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
		array, free := textsArg(corpora)
		defer free()
		p, n := textArg(modelPath)
		defer runtime.KeepAlive(modelPath)
		return C.litsea_train_segmentation(C.LitseaLanguage(language), array, C.size_t(len(corpora)),
			p, n, &options, cancel, &metrics, cerr)
	})
	if err != nil {
		return nil, err
	}
	out := takeMulticlassMetrics(metrics)
	return &out, nil
}

// TrainPOS trains a model that segments and tags, writes it to the file
// modelPath, and returns how well it fits the corpora. Every word of the
// corpora must have a UPOS tag (word/NOUN). The rest is as for
// [TrainSegmentation].
func TrainPOS(ctx context.Context, language Language, corpora []string, modelPath string, opts ...POSOption) (*TwoStageMetrics, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	options := C.litsea_pos_options_default()
	o := trainOptions{
		epochs:     int(options.epochs),
		featureSet: FeatureSet(options.feature_set),
		dominance:  float64(options.dominance),
	}
	for _, opt := range opts {
		if opt != nil {
			opt.applyPOS(&o)
		}
	}
	var err error
	if options.epochs, err = sizeArg("the number of epochs", o.epochs); err != nil {
		return nil, err
	}
	options.feature_set = C.LitseaFeatureSet(o.featureSet)
	options.dominance = C.double(o.dominance)
	options.format = C.LitseaCorpusFormat(o.format)

	var stage1, stage2 *C.LitseaMulticlassMetrics
	err = withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
		array, free := textsArg(corpora)
		defer free()
		p, n := textArg(modelPath)
		defer runtime.KeepAlive(modelPath)
		return C.litsea_train_pos(C.LitseaLanguage(language), array, C.size_t(len(corpora)),
			p, n, &options, cancel, &stage1, &stage2, cerr)
	})
	if err != nil {
		return nil, err
	}
	return &TwoStageMetrics{
		Segmentation: takeMulticlassMetrics(stage1),
		Tagging:      takeMulticlassMetrics(stage2),
	}, nil
}

// TrainAdaBoost trains a segmentation model by boosting (AdaBoost), one feature
// per round, writes it to the file modelPath, and returns how well it fits the
// corpora. It is better than [TrainSegmentation] for a model of a few
// kilobytes. The training looks at ctx once per round. The rest is as for
// [TrainSegmentation], and a model to go on from ([WithBaseModel]) fails as
// [OpenURI] does.
func TrainAdaBoost(ctx context.Context, language Language, corpora []string, modelPath string, opts ...AdaBoostOption) (*BinaryMetrics, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	options := C.litsea_adaboost_options_default()
	o := trainOptions{iterations: int(options.iterations), threshold: float64(options.threshold)}
	for _, opt := range opts {
		if opt != nil {
			opt.applyAdaBoost(&o)
		}
	}
	var err error
	if options.iterations, err = sizeArg("the number of iterations", o.iterations); err != nil {
		return nil, err
	}
	options.threshold = C.double(o.threshold)
	options.tag_free = C.bool(o.tagFree)
	options.format = C.LitseaCorpusFormat(o.format)

	var metrics C.LitseaBinaryMetrics
	err = withCancel(ctx, func(cancel *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
		array, free := textsArg(corpora)
		defer free()
		p, n := textArg(modelPath)
		defer runtime.KeepAlive(modelPath)
		var bp *C.uint8_t
		var bn C.size_t
		if o.baseModel != nil {
			if bp, bn = textArg(*o.baseModel); bp == nil {
				bp = new(C.uint8_t) // null stands for no model
			}
			defer runtime.KeepAlive(o.baseModel)
		}
		return C.litsea_train_adaboost(C.LitseaLanguage(language), array, C.size_t(len(corpora)),
			p, n, &options, bp, bn, cancel, &metrics, cerr)
	})
	if err != nil {
		return nil, err
	}
	return binaryMetricsOf(metrics), nil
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
