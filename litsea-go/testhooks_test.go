//go:build litsea_test_library

package litsea

import (
	"context"
	"errors"
	"testing"
)

// A panic inside the library is an error of the call, and the library goes on
// working after it.
func TestAPanicOfTheLibraryIsAnError(t *testing.T) {
	wantKind(t, libraryPanic(), ErrPanic)
	if _, err := mustOpen(t, Japanese, japaneseModel).Segment(japaneseText); err != nil {
		t.Error(err)
	}
}

// A training that fails after its context is done says both: the library does
// not write a model that learned nothing, and reports this alone.
func TestAFailureOfACancelledTrainingSaysBoth(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	err := cancelledTraining(ctx, cancel)
	wantKind(t, err, ErrPanic)
	if !errors.Is(err, context.Canceled) {
		t.Errorf("the error does not say that the context is done: %v", err)
	}
}
