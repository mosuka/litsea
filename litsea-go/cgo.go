package litsea

/*
#include <stdint.h>
#include <stdlib.h>

#include "litsea.h"

#if LITSEA_ABI_VERSION != 1
#error "litsea-go: litsea.h is of another interface (LITSEA_ABI_VERSION) than this version of the module was written for. Install the C library of the version of Litsea the module has."
#endif
*/
import "C"

import (
	"fmt"
	"sync"
	"unsafe"
)

// textArg is the pointer and the length of a Go string, as a C function takes
// text: the bytes are not copied. The pointer is for the call it is passed
// to, and the caller keeps the string alive until the call returns
// (runtime.KeepAlive).
func textArg(s string) (*C.uint8_t, C.size_t) {
	if len(s) == 0 {
		return nil, 0
	}
	return (*C.uint8_t)(unsafe.Pointer(unsafe.StringData(s))), C.size_t(len(s))
}

// textsArg is several texts as the array of strings the library takes: one
// block of C memory that holds the array and, after it, a copy of the bytes
// of every text. The caller frees it with free, after the call.
//
// An array that points into the Go strings would need each string pinned: the
// rules of cgo ask it of a pointer that is stored in memory C reads.
//
// The array is cleared before it is written. Go puts a write barrier
// on each store of a pointer field, as it cannot tell C memory from its own,
// and while the garbage collector marks, the barrier also takes the value
// being overwritten for a Go pointer. Old contents of the block that happen to
// point to a free object of the Go heap would get that object marked, which
// the collector then stops the program for ("found pointer to free object";
// golang/go#19928).
func textsArg(texts []string) (array *C.LitseaStr, free func()) {
	if len(texts) == 0 {
		return nil, func() {}
	}
	total := 0
	for _, text := range texts {
		total += len(text)
	}
	header := len(texts) * int(unsafe.Sizeof(C.LitseaStr{}))
	// One byte more, so that an empty text at the end has an address.
	// C.malloc never returns nil: it ends the program when there is no
	// memory.
	memory := C.malloc(C.size_t(header + total + 1))
	// Cleared with stores of bytes, which have no write barrier.
	clear(unsafe.Slice((*byte)(memory), header))
	array = (*C.LitseaStr)(memory)
	strs := unsafe.Slice(array, len(texts))
	bytes := unsafe.Slice((*byte)(unsafe.Add(memory, header)), total+1)
	offset := 0
	for i, text := range texts {
		copy(bytes[offset:], text)
		strs[i] = C.LitseaStr{
			ptr: (*C.uint8_t)(unsafe.Pointer(&bytes[offset])),
			len: C.size_t(len(text)),
		}
		offset += len(text)
	}
	return array, func() { C.free(memory) }
}

// goString copies a string the library lends. It is called while the object
// the string was read from is alive.
func goString(s C.LitseaStr) string {
	if s.ptr == nil || s.len == 0 {
		return ""
	}
	return string(unsafe.Slice((*byte)(unsafe.Pointer(s.ptr)), int(s.len)))
}

// sizeArg is a number the library takes as a size_t. A negative one is an
// invalid argument, named by what it is.
func sizeArg(what string, n int) (C.size_t, error) {
	if n < 0 {
		return 0, &Error{Kind: KindInvalidArgument, Message: fmt.Sprintf("%s is negative: %d", what, n)}
	}
	return C.size_t(n), nil
}

// checkLibrary reports, once, whether the library the program runs with has
// the interface the package was compiled for. With the static library they
// are the same build; a shared library is found when the program starts, and
// can be another one.
var checkLibrary = sync.OnceValue(func() error {
	if got := uint32(C.litsea_abi_version()); got != C.LITSEA_ABI_VERSION {
		return fmt.Errorf("%w: its interface is %d (Litsea %s), and the package was built for %d (Litsea %s)",
			ErrIncompatibleLibrary, got, Version(), uint32(C.LITSEA_ABI_VERSION), C.LITSEA_VERSION)
	}
	return nil
})
