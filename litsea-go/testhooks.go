//go:build litsea_test_library

package litsea

/*
#include "litsea.h"

// The function of the feature `test-hooks` of litsea-c, which is in no
// header: it panics inside the guard every exported function runs in.
LitseaStatus litsea_test_panic(LitseaError **error);

#include <stdint.h>
#include <stdlib.h>

// Leaves a freed block of size bytes from malloc with value in every word of
// it, and returns its address. The stores are volatile: without that, the
// compiler drops stores into memory that is freed next.
static uintptr_t go_test_leave_freed_block(size_t size, uintptr_t value) {
	volatile uintptr_t *block = malloc(size);
	for (size_t i = 0; i < size / sizeof *block; i++) {
		block[i] = value;
	}
	uintptr_t address = (uintptr_t)block;
	free((void *)block);
	return address;
}

// The word at index of a block of size bytes from malloc, which it then frees.
static uintptr_t go_test_malloc_word(size_t size, size_t index) {
	volatile uintptr_t *block = malloc(size);
	uintptr_t word = block[index];
	free((void *)block);
	return word;
}
*/
import "C"

import "context"

// leaveFreedBlock leaves a freed block of size bytes from C malloc that holds
// value in every word, and returns its address, for a test of what malloc
// hands out next on the same thread.
func leaveFreedBlock(size int, value uintptr) uintptr {
	return uintptr(C.go_test_leave_freed_block(C.size_t(size), C.uintptr_t(value)))
}

// mallocWord reads the word at index of the next block of size bytes from C
// malloc, and frees the block.
func mallocWord(size, index int) uintptr {
	return uintptr(C.go_test_malloc_word(C.size_t(size), C.size_t(index)))
}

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
