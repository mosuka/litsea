// Package litsea is the Go binding of Litsea, a compact word segmentation and
// part-of-speech tagging library for Japanese, Chinese, Korean, English,
// Thai, Classical Chinese and Vietnamese.
//
// The package calls the C API of Litsea (litsea.h and its library) through
// cgo, so a C compiler is needed to build it, and the library has to be
// installed. See the page of the binding in the documentation for how the
// package finds it: https://mosuka.github.io/litsea/en/bindings/go.html
//
// # Segmenting
//
// [Open] loads a model, and the [Segmenter] splits texts with it:
//
//	segmenter, err := litsea.Open(litsea.Japanese, "models/japanese.model")
//	if err != nil {
//		return err
//	}
//	defer segmenter.Close()
//
//	words, err := segmenter.Segment("これはテストです。")
//
// No model is in the package: the documentation says where to get one. A
// model says itself whether it tags ([Segmenter.HasPOS]); with one that does,
// [Segmenter.SegmentWithPOS] gives each token its tag.
//
// # Training
//
// [Extract] writes the features of a corpus, and a [Trainer] trains a
// segmentation model from them. [ExtractTwoStage] and a [TwoStageTrainer] do
// the same for a model that segments and tags. A training stops early when
// its context is done.
//
// # Lifetimes
//
// A [Segmenter] and the trainers hold memory of the library, which Close
// frees. One that is no longer reachable is freed when the garbage collector
// finds it, but a program that makes many of them should close them. Tokens
// and metrics are Go values, and need no Close.
//
// # Goroutines
//
// Goroutines may use one [Segmenter] at the same time: their calls run in
// parallel, and none waits for another. The calls on one trainer take turns.
//
// # Errors
//
// An error of the library is an [*Error], with the kind of the failure and a
// message. errors.Is tells the kind:
//
//	if errors.Is(err, litsea.ErrIO) {
//		// a file could not be read or written
//	}
//
// Text is UTF-8, and so are paths: a string that is not fails with
// [ErrInvalidArgument].
package litsea
