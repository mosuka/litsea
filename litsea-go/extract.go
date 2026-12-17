package litsea

// #include "litsea.h"
import "C"

import (
	"fmt"
	"runtime"
)

// CorpusFormat is how a corpus is written.
type CorpusFormat uint32

// The formats of a corpus.
const (
	// CorpusPlainText is one sentence per line, with a space between the
	// words.
	CorpusPlainText CorpusFormat = C.LITSEA_CORPUS_FORMAT_PLAIN_TEXT
	// CorpusTSV is one sentence per line, with a tab between the words,
	// which can be or hold spaces.
	CorpusTSV CorpusFormat = C.LITSEA_CORPUS_FORMAT_TSV
)

// FeatureSet is the features the second stage of a two-stage model uses.
type FeatureSet uint32

// The feature sets.
const (
	// FeatureSetFull is every feature.
	FeatureSetFull FeatureSet = C.LITSEA_FEATURE_SET_FULL
	// FeatureSetBalanced is the features of FeatureSetFast and some more.
	FeatureSetBalanced FeatureSet = C.LITSEA_FEATURE_SET_BALANCED
	// FeatureSetFast is the fewest features.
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

// ExtractOption is an option of [Extract]: [WithCorpusFormat] and
// [WithTagFree].
type ExtractOption interface{ applyExtract(*extractOptions) }

// ExtractTwoStageOption is an option of [ExtractTwoStage]: [WithCorpusFormat]
// and [WithFeatureSet].
type ExtractTwoStageOption interface{ applyExtractTwoStage(*extractOptions) }

// CorpusOption is an option of both [Extract] and [ExtractTwoStage].
type CorpusOption interface {
	ExtractOption
	ExtractTwoStageOption
}

// extractOptions are what the options set.
type extractOptions struct {
	format     CorpusFormat
	tagFree    bool
	featureSet FeatureSet
}

type extractOption func(*extractOptions)

func (f extractOption) applyExtract(o *extractOptions) { f(o) }

type extractTwoStageOption func(*extractOptions)

func (f extractTwoStageOption) applyExtractTwoStage(o *extractOptions) { f(o) }

type corpusOption func(*extractOptions)

func (f corpusOption) applyExtract(o *extractOptions)         { f(o) }
func (f corpusOption) applyExtractTwoStage(o *extractOptions) { f(o) }

// WithCorpusFormat says how the corpus is written. The default is
// [CorpusPlainText].
func WithCorpusFormat(format CorpusFormat) CorpusOption {
	return corpusOption(func(o *extractOptions) { o.format = format })
}

// WithTagFree leaves out the features that depend on the boundaries found
// before a place, which makes a smaller and faster model.
func WithTagFree() ExtractOption {
	return extractOption(func(o *extractOptions) { o.tagFree = true })
}

// WithFeatureSet sets the features of the second stage. The default is
// [FeatureSetFast].
func WithFeatureSet(set FeatureSet) ExtractTwoStageOption {
	return extractTwoStageOption(func(o *extractOptions) { o.featureSet = set })
}

// Extract reads a corpus and writes the features of a segmentation model to
// the file featuresPath, which [NewTrainer] reads.
//
// It fails with [ErrIO] when the corpus cannot be read or the features cannot
// be written, and with [ErrInvalidArgument] for a language or a format that
// is not valid.
func Extract(language Language, corpusPath, featuresPath string, opts ...ExtractOption) error {
	var o extractOptions
	for _, opt := range opts {
		if opt != nil {
			opt.applyExtract(&o)
		}
	}
	return withExtractor(language, func(extractor *C.LitseaExtractor, cerr **C.LitseaError) C.LitseaStatus {
		cp, cn := textArg(corpusPath)
		fp, fn := textArg(featuresPath)
		defer runtime.KeepAlive(corpusPath)
		defer runtime.KeepAlive(featuresPath)
		return C.litsea_extractor_extract(extractor, cp, cn, fp, fn,
			C.LitseaCorpusFormat(o.format), C.bool(o.tagFree), cerr)
	})
}

// ExtractTwoStage reads a tagged corpus, whose words are written word/TAG,
// and writes the features of a model that segments and tags to the files
// <outputPrefix>.stage1, <outputPrefix>.stage2 and <outputPrefix>.lexicon,
// which [NewTwoStageTrainer] reads. It fails as [Extract] does.
func ExtractTwoStage(language Language, corpusPath, outputPrefix string, opts ...ExtractTwoStageOption) error {
	o := extractOptions{featureSet: C.LITSEA_DEFAULT_FEATURE_SET}
	for _, opt := range opts {
		if opt != nil {
			opt.applyExtractTwoStage(&o)
		}
	}
	return withExtractor(language, func(extractor *C.LitseaExtractor, cerr **C.LitseaError) C.LitseaStatus {
		cp, cn := textArg(corpusPath)
		op, on := textArg(outputPrefix)
		defer runtime.KeepAlive(corpusPath)
		defer runtime.KeepAlive(outputPrefix)
		return C.litsea_extractor_extract_two_stage(extractor, cp, cn, op, on,
			C.LitseaFeatureSet(o.featureSet), C.LitseaCorpusFormat(o.format), cerr)
	})
}

// withExtractor makes an extractor for a language, runs a call with it and
// frees it. An extractor holds nothing but its language, so the package has
// no type for it.
func withExtractor(language Language, call func(extractor *C.LitseaExtractor, cerr **C.LitseaError) C.LitseaStatus) error {
	if err := checkLibrary(); err != nil {
		return err
	}
	var extractor *C.LitseaExtractor
	var cerr *C.LitseaError
	if err := takeError(C.litsea_extractor_new(C.LitseaLanguage(language), &extractor, &cerr), cerr); err != nil {
		return err
	}
	defer C.litsea_extractor_free(extractor)
	return takeError(call(extractor, &cerr), cerr)
}
