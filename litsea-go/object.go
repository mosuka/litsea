package litsea

import "sync"

// noCopy makes `go vet` report a copy of a struct that holds an object of the
// library, which is meant to have one owner.
type noCopy struct{}

func (*noCopy) Lock()   {}
func (*noCopy) Unlock() {}

// object is an object of the library (P is the pointer to it) behind a value
// of the package. It counts the calls that use the object, and frees it once
// it is closed and none does: neither a Close in another goroutine nor the
// garbage collector frees an object that a call is using.
//
// It is an allocation of its own, which the cleanup of the value can hold
// without holding the value.
type object[P any] struct {
	mu     sync.Mutex
	ptr    P
	free   func(P)
	uses   int
	closed bool
}

// use runs a call with the object. It returns ErrClosed when the object is
// closed, and for a value of the package that none of its functions made.
func (o *object[P]) use(call func(P) error) error {
	if o == nil {
		return ErrClosed
	}
	o.mu.Lock()
	if o.closed {
		o.mu.Unlock()
		return ErrClosed
	}
	o.uses++
	o.mu.Unlock()
	// Deferred, so that a call that panics gives the object back too.
	defer o.done()
	return call(o.ptr)
}

// done ends a use of the object, and frees the object when it was closed
// meanwhile and this was the last one.
func (o *object[P]) done() {
	o.mu.Lock()
	o.uses--
	last := o.closed && o.uses == 0
	o.mu.Unlock()
	if last {
		o.free(o.ptr)
	}
}

// close lets no further call use the object, and frees it unless a call is
// using it, which then frees it when it is done. A second call does nothing.
func (o *object[P]) close() {
	if o == nil {
		return
	}
	o.mu.Lock()
	if o.closed {
		o.mu.Unlock()
		return
	}
	o.closed = true
	unused := o.uses == 0
	o.mu.Unlock()
	if unused {
		o.free(o.ptr)
	}
}
