//go:build litsea_test_library

package litsea

/*
#include "litsea.h"

// The function of the feature `test-hooks` of litsea-c, which is in no
// header: it panics inside the guard every exported function runs in.
LitseaStatus litsea_test_panic(LitseaError **error);
*/
import "C"

import "context"

// libraryPanic makes the library panic, and returns the error of the call.
// It is for the tests of the package, and is here because a test file cannot
// use cgo. The build tag litsea_test_library is for a library built with the
// feature `test-hooks`, as the tests of the repository build it: without the
// tag the file is no part of the package.
func libraryPanic() error {
	var cerr *C.LitseaError
	status := C.litsea_test_panic(&cerr)
	return takeError(status, cerr)
}

// cancelledTraining is the error of a training that fails after cancel ended
// its context.
func cancelledTraining(ctx context.Context, cancel context.CancelFunc) error {
	return withCancel(ctx, func(_ *C.LitseaCancelToken, cerr **C.LitseaError) C.LitseaStatus {
		cancel()
		return C.litsea_test_panic(cerr)
	})
}
