//go:build linux && litsea_test_library

package litsea

import (
	"runtime"
	"testing"
	"unsafe"
)

// sink makes the object of freedObject live in the heap, not on the stack.
var sink *[32]*int

// freedObject is the address of an object of the Go heap that is then
// unreachable, and free once the garbage collector has run.
//
//go:noinline
func freedObject() uintptr {
	sink = new([32]*int)
	address := uintptr(unsafe.Pointer(sink))
	sink = nil
	return address
}

// textsArg writes its array into a block of C memory while the garbage
// collector may be marking (#389). Go puts a write barrier on those stores,
// and the barrier takes what the block held before for Go pointers: old
// contents that point to a free object of the Go heap got the object marked,
// and the program stopped with "found pointer to free object".
//
// The test leaves such contents for textsArg: glibc gives the block that a
// thread freed last to its next malloc of the same size, and the test locks
// its goroutine to one thread. The checks that this holds keep the test from
// passing without making the old contents reach textsArg. Without the fix
// the program stops.
func TestTheArrayOfTextsIsWrittenOverNothingOld(t *testing.T) {
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	texts := []string{"abc", "defg"}
	// textsArg takes one block: the array of two strings (a pointer and a
	// size_t each), the bytes of the texts and one byte more.
	size := len(texts)*16 + len("abc") + len("defg") + 1
	// glibc keeps its own data in the first two words of a freed block; the
	// third word is the pointer of the second string of the array.
	const pointerOfTheSecondText = 2
	const value = 0x5a5a5a5a5a5a5a5a
	leaveFreedBlock(size, value)
	if got := mallocWord(size, pointerOfTheSecondText); got != value {
		t.Fatalf("the next block from malloc has %#x, not %#x: what a freed block holds does not reach the next one", got, value)
	}
	calls, reused := 0, 0
	for range 50 {
		object := freedObject()
		// Two collections: the first frees the object, the second sweeps
		// what is left of the first.
		runtime.GC()
		runtime.GC()
		collected := make(chan struct{})
		go func() {
			defer close(collected)
			runtime.GC()
		}()
		for done := false; !done; {
			select {
			case <-collected:
				done = true
			default:
				block := leaveFreedBlock(size, object)
				array, free := textsArg(texts)
				calls++
				if uintptr(unsafe.Pointer(array)) == block {
					reused++
				}
				free()
			}
		}
	}
	if calls == 0 || reused != calls {
		t.Fatalf("textsArg got the block the test left in %d of %d calls", reused, calls)
	}
}
