package litsea

// #include "litsea.h"
import "C"

import (
	"fmt"
	"runtime"
	"unsafe"
)

// Token is a token of a text.
type Token struct {
	// Surface is the text of the token: text[Start:End] of the text that
	// was passed, which it shares the memory of.
	Surface string
	// Start and End are where the token is in the text, in bytes. The
	// tokens cover the text without gaps: the first one starts at 0, and
	// each starts where the one before it ends.
	Start, End int
	// POS is the tag, or UPOSNone when tags were not asked for.
	POS UPOS
}

// Segmenter splits texts into words with a model and, when the model is one
// for tagging, gives each token a part-of-speech tag. [Open], [OpenBytes] and
// [OpenURI] make one, and Close frees it.
//
// Goroutines may use one Segmenter at the same time: their calls run in
// parallel, and none waits for another.
//
// In a language that writes spaces between words, the spaces are tokens too,
// so the tokens always join to the text.
type Segmenter struct {
	_ noCopy

	object   *object[*C.LitseaSegmenter]
	language Language
	hasPOS   bool
	// cleanup frees the object when the Segmenter is unreachable and was
	// not closed.
	cleanup runtime.Cleanup
}

// Open loads a model from a file. The language is the one the model was
// trained for. The options give it a user dictionary: [WithUserWords],
// [WithUserWordTags] and [WithUserWordsGate].
//
// It fails with [ErrIO] when the file cannot be read, with [ErrParse] when it
// is no model, and with [ErrInvalidArgument] for a language or an option that
// is not valid.
func Open(language Language, path string, opts ...Option) (*Segmenter, error) {
	return open(opts, func(dictionary *C.LitseaUserDictionary, out **C.LitseaSegmenter, cerr **C.LitseaError) C.LitseaStatus {
		p, n := textArg(path)
		defer runtime.KeepAlive(path)
		return C.litsea_segmenter_from_path(C.LitseaLanguage(language), p, n, dictionary, out, cerr)
	})
}

// OpenBytes loads a model from its bytes, the contents of a model file, which
// it does not keep. The other arguments and the failures are those of [Open].
func OpenBytes(language Language, model []byte, opts ...Option) (*Segmenter, error) {
	return open(opts, func(dictionary *C.LitseaUserDictionary, out **C.LitseaSegmenter, cerr **C.LitseaError) C.LitseaStatus {
		p, n := (*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(model))), C.size_t(len(model))
		defer runtime.KeepAlive(model)
		return C.litsea_segmenter_from_bytes(C.LitseaLanguage(language), p, n, dictionary, out, cerr)
	})
}

// OpenURI loads a model from a path, a file://<path>, or an http:// or
// https:// URL, and returns when the model is there. The other arguments and
// the failures are those of [Open]; a download that fails is [ErrModel], and
// a URL for a library built without downloads [ErrUnsupported].
func OpenURI(language Language, uri string, opts ...Option) (*Segmenter, error) {
	return open(opts, func(dictionary *C.LitseaUserDictionary, out **C.LitseaSegmenter, cerr **C.LitseaError) C.LitseaStatus {
		p, n := textArg(uri)
		defer runtime.KeepAlive(uri)
		return C.litsea_segmenter_from_uri(C.LitseaLanguage(language), p, n, dictionary, out, cerr)
	})
}

// open makes a Segmenter with a function of the library that loads a model,
// which it passes the user dictionary of the options.
func open(opts []Option, load func(dictionary *C.LitseaUserDictionary, out **C.LitseaSegmenter, cerr **C.LitseaError) C.LitseaStatus) (*Segmenter, error) {
	if err := checkLibrary(); err != nil {
		return nil, err
	}
	dictionary, err := newUserDictionary(opts)
	if err != nil {
		return nil, err
	}
	// The segmenter has a copy of the words. Freeing nil does nothing.
	defer C.litsea_user_dictionary_free(dictionary)
	var out *C.LitseaSegmenter
	var cerr *C.LitseaError
	if err := takeError(load(dictionary, &out, &cerr), cerr); err != nil {
		return nil, err
	}
	s := &Segmenter{
		object: &object[*C.LitseaSegmenter]{
			ptr:  out,
			free: func(p *C.LitseaSegmenter) { C.litsea_segmenter_free(p) },
		},
		language: Language(C.litsea_segmenter_language(out)),
		hasPOS:   bool(C.litsea_segmenter_has_pos(out)),
	}
	s.cleanup = runtime.AddCleanup(s, (*object[*C.LitseaSegmenter]).close, s.object)
	return s, nil
}

// Close frees the segmenter. Calls that are running go on to their end, and
// one that starts later fails with [ErrClosed]. A second Close does nothing.
// It always returns nil.
func (s *Segmenter) Close() error {
	s.cleanup.Stop()
	s.object.close()
	return nil
}

// Language returns the language the segmenter was made for.
func (s *Segmenter) Language() Language {
	return s.language
}

// HasPOS reports whether the model tags, which [Segmenter.SegmentWithPOS]
// needs.
func (s *Segmenter) HasPOS() bool {
	return s.hasPOS
}

// Segment splits a text into words. The words share the memory of the text.
//
// It fails with [ErrInvalidArgument] for a text that is not UTF-8, and with
// [ErrClosed] after Close.
func (s *Segmenter) Segment(text string) ([]string, error) {
	var words []string
	err := s.segment(text, false, func(tokens C.LitseaTokens) { words = wordsOf(text, tokens) })
	return words, err
}

// SegmentTokens splits a text as [Segmenter.Segment] does, and returns the
// words with where they are in the text. The tokens have no tag.
func (s *Segmenter) SegmentTokens(text string) ([]Token, error) {
	var out []Token
	err := s.segment(text, false, func(tokens C.LitseaTokens) { out = tokensOf(text, tokens) })
	return out, err
}

// SegmentWithPOS splits a text into tokens and tags them. It fails as
// [Segmenter.Segment] does, and with [ErrPOSUnavailable] when the model does
// not tag.
func (s *Segmenter) SegmentWithPOS(text string) ([]Token, error) {
	var out []Token
	err := s.segment(text, true, func(tokens C.LitseaTokens) { out = tokensOf(text, tokens) })
	return out, err
}

// SegmentBatch splits several texts in one call, which costs less than a call
// for each, and returns the words of each text in the order of the texts. It
// fails as [Segmenter.Segment] does when one of the texts does.
func (s *Segmenter) SegmentBatch(texts []string) ([][]string, error) {
	return segmentBatch(s, texts, false, wordsOf)
}

// SegmentWithPOSBatch splits and tags several texts in one call, and returns
// the tokens of each text in the order of the texts. It fails as
// [Segmenter.SegmentWithPOS] does when one of the texts does.
func (s *Segmenter) SegmentWithPOSBatch(texts []string) ([][]Token, error) {
	return segmentBatch(s, texts, true, tokensOf)
}

// segment splits a text, and lends its tokens to read.
func (s *Segmenter) segment(text string, withPOS bool, read func(C.LitseaTokens)) error {
	return s.object.use(func(segmenter *C.LitseaSegmenter) error {
		var result *C.LitseaResult
		var cerr *C.LitseaError
		var status C.LitseaStatus
		p, n := textArg(text)
		if withPOS {
			status = C.litsea_segmenter_segment_with_pos(segmenter, p, n, &result, &cerr)
		} else {
			status = C.litsea_segmenter_segment(segmenter, p, n, &result, &cerr)
		}
		runtime.KeepAlive(text)
		if err := takeError(status, cerr); err != nil {
			return err
		}
		defer C.litsea_result_free(result)
		read(C.litsea_result_tokens(result, 0))
		return nil
	})
}

// segmentBatch splits several texts in one call, and reads the tokens of each
// with read.
func segmentBatch[T any](s *Segmenter, texts []string, withPOS bool, read func(string, C.LitseaTokens) []T) ([][]T, error) {
	var out [][]T
	err := s.object.use(func(segmenter *C.LitseaSegmenter) error {
		array, free := textsArg(texts)
		defer free()
		var result *C.LitseaResult
		var cerr *C.LitseaError
		var status C.LitseaStatus
		if withPOS {
			status = C.litsea_segmenter_segment_with_pos_batch(segmenter, array, C.size_t(len(texts)), &result, &cerr)
		} else {
			status = C.litsea_segmenter_segment_batch(segmenter, array, C.size_t(len(texts)), &result, &cerr)
		}
		if err := takeError(status, cerr); err != nil {
			return err
		}
		defer C.litsea_result_free(result)
		if got := int(C.litsea_result_len(result)); got != len(texts) {
			return &Error{Kind: KindRuntime, Message: fmt.Sprintf("the result has %d texts, not %d", got, len(texts))}
		}
		out = make([][]T, len(texts))
		for i, text := range texts {
			out[i] = read(text, C.litsea_result_tokens(result, C.size_t(i)))
		}
		return nil
	})
	return out, err
}

// tokensOf makes the tokens the library lends into Go values. The text is the
// one they are of.
func tokensOf(text string, tokens C.LitseaTokens) []Token {
	out := make([]Token, int(tokens.len))
	for i, token := range unsafe.Slice(tokens.ptr, len(out)) {
		start, end := int(token.byte_start), int(token.byte_end)
		out[i] = Token{Surface: text[start:end], Start: start, End: end, POS: UPOS(token.pos)}
	}
	return out
}

// wordsOf is tokensOf for the words alone.
func wordsOf(text string, tokens C.LitseaTokens) []string {
	out := make([]string, int(tokens.len))
	for i, token := range unsafe.Slice(tokens.ptr, len(out)) {
		out[i] = text[int(token.byte_start):int(token.byte_end)]
	}
	return out
}
