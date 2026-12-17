package litsea

// #include "litsea.h"
import "C"

import (
	"maps"
	"runtime"
	"slices"
)

// Option is an option of [Open], [OpenBytes] and [OpenURI].
type Option func(*options)

// options are what the options set: the user dictionary.
type options struct {
	words []string
	tags  map[string]UPOS
	gate  *float64
}

// WithUserWords makes each of the words a single token where it occurs. A
// word of one character or less is left out: it has no inside to keep
// together. Given several times, the words add up.
func WithUserWords(words ...string) Option {
	return func(o *options) { o.words = append(o.words, words...) }
}

// WithUserWordTags makes each of the words a single token, as
// [WithUserWords] does, and gives it the tag that
// [Segmenter.SegmentWithPOS] then gives its tokens. A word of one character
// changes no boundary: it only gives its tag to a token that is this
// character. Given several times, the words add up, and the last tag of a
// word is the one it has.
func WithUserWordTags(tags map[string]UPOS) Option {
	return func(o *options) {
		if o.tags == nil {
			o.tags = make(map[string]UPOS, len(tags))
		}
		maps.Copy(o.tags, tags)
	}
}

// WithUserWordsGate sets the gate of the user dictionary, from 0.0 to 1.0: a
// word is applied only where the model is not too sure of the boundaries it
// changes. At 0.0 a word is applied only where the model agrees, and at 1.0,
// or without a gate, wherever it occurs.
func WithUserWordsGate(gate float64) Option {
	return func(o *options) { o.gate = &gate }
}

// newUserDictionary makes the user dictionary of the options, which the
// caller frees, or nil when there are none.
func newUserDictionary(opts []Option) (*C.LitseaUserDictionary, error) {
	var o options
	for _, opt := range opts {
		if opt != nil {
			opt(&o)
		}
	}
	if len(o.words) == 0 && len(o.tags) == 0 && o.gate == nil {
		return nil, nil
	}
	var dictionary *C.LitseaUserDictionary
	var cerr *C.LitseaError
	if err := takeError(C.litsea_user_dictionary_new(&dictionary, &cerr), cerr); err != nil {
		return nil, err
	}
	if err := o.fill(dictionary); err != nil {
		C.litsea_user_dictionary_free(dictionary)
		return nil, err
	}
	return dictionary, nil
}

// fill adds the words to a user dictionary and sets its gate.
func (o *options) fill(dictionary *C.LitseaUserDictionary) error {
	for _, word := range o.words {
		var cerr *C.LitseaError
		p, n := textArg(word)
		status := C.litsea_user_dictionary_add(dictionary, p, n, &cerr)
		runtime.KeepAlive(word)
		if err := takeError(status, cerr); err != nil {
			return err
		}
	}
	// In the order of the words, so that the same words always fail the
	// same way.
	for _, word := range slices.Sorted(maps.Keys(o.tags)) {
		var cerr *C.LitseaError
		p, n := textArg(word)
		status := C.litsea_user_dictionary_add_with_pos(dictionary, p, n, C.LitseaUpos(o.tags[word]), &cerr)
		runtime.KeepAlive(word)
		if err := takeError(status, cerr); err != nil {
			return err
		}
	}
	if o.gate != nil {
		var cerr *C.LitseaError
		return takeError(C.litsea_user_dictionary_set_gate(dictionary, C.double(*o.gate), &cerr), cerr)
	}
	return nil
}
