//go:build linux && litsea_test_library

package litsea

/*
#include <malloc.h>

// The bytes the program holds from malloc, in every arena and mapping.
static size_t go_test_malloc_in_use(void) {
	struct mallinfo2 info = mallinfo2();
	return info.uordblks + info.hblkhd;
}
*/
import "C"

// mallocInUse is the memory the program holds from C malloc, in bytes, which
// is what the library holds. It is for the tests of the package, as
// libraryPanic is.
func mallocInUse() int64 {
	return int64(C.go_test_malloc_in_use())
}
