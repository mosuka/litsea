package litsea

// #include "litsea.h"
import "C"

import "errors"

// ErrorKind is the kind of a failure of the library.
type ErrorKind uint32

// The kinds of failures: the statuses of the C API.
const (
	// KindInvalidArgument is an argument the function cannot take, such as
	// text that is not UTF-8.
	KindInvalidArgument ErrorKind = C.LITSEA_STATUS_INVALID_ARGUMENT
	// KindModel is a model that could not be obtained, or that is not of
	// the kind the call needs.
	KindModel ErrorKind = C.LITSEA_STATUS_MODEL
	// KindIO is a file that could not be read or written.
	KindIO ErrorKind = C.LITSEA_STATUS_IO
	// KindParse is a model or training data that is malformed.
	KindParse ErrorKind = C.LITSEA_STATUS_PARSE
	// KindUnsupported is an operation the build of the library does not
	// have, such as the download of a model.
	KindUnsupported ErrorKind = C.LITSEA_STATUS_UNSUPPORTED
	// KindPOSUnavailable is tagging with a model that has no tags.
	KindPOSUnavailable ErrorKind = C.LITSEA_STATUS_POS_UNAVAILABLE
	// KindRuntime is a failure of no other kind.
	KindRuntime ErrorKind = C.LITSEA_STATUS_RUNTIME
	// KindPanic is a panic inside the library, which it caught: a bug of
	// the library.
	KindPanic ErrorKind = C.LITSEA_STATUS_PANIC
)

// String returns the name the library gives the kind, such as "io".
func (k ErrorKind) String() string {
	return C.GoString(C.litsea_status_name(C.LitseaStatus(k)))
}

// Error is a failure of the library, or an argument the package refused
// before it called the library.
type Error struct {
	// Kind is the kind of the failure.
	Kind ErrorKind
	// Message says what failed.
	Message string
}

// Error returns the kind and the message.
func (e *Error) Error() string {
	if e.Message == "" {
		return "litsea: " + e.Kind.String()
	}
	return "litsea: " + e.Kind.String() + ": " + e.Message
}

// Is reports whether target is the error of the kind of e, so that
// errors.Is(err, ErrIO) tells an error of the kind KindIO.
func (e *Error) Is(target error) bool {
	return target == kindError(e.Kind)
}

// The errors to compare with errors.Is: one for each kind of failure.
var (
	ErrInvalidArgument = errors.New("litsea: invalid argument")
	ErrModel           = errors.New("litsea: model error")
	ErrIO              = errors.New("litsea: I/O error")
	ErrParse           = errors.New("litsea: parse error")
	ErrUnsupported     = errors.New("litsea: unsupported operation")
	ErrPOSUnavailable  = errors.New("litsea: the model has no part-of-speech tags")
	ErrRuntime         = errors.New("litsea: runtime error")
	ErrPanic           = errors.New("litsea: panic in the library")
)

// ErrClosed is the error of a call on an object after its Close.
var ErrClosed = errors.New("litsea: the object is closed")

// ErrIncompatibleLibrary is the error of every function that loads a model or
// trains when the library the program runs with is not the one the package
// was built for: a shared library with another interface.
var ErrIncompatibleLibrary = errors.New("litsea: the library is not the one the package was built for")

// kindError returns the error errors.Is compares with for a kind, or nil for
// a kind the package does not know.
func kindError(kind ErrorKind) error {
	switch kind {
	case KindInvalidArgument:
		return ErrInvalidArgument
	case KindModel:
		return ErrModel
	case KindIO:
		return ErrIO
	case KindParse:
		return ErrParse
	case KindUnsupported:
		return ErrUnsupported
	case KindPOSUnavailable:
		return ErrPOSUnavailable
	case KindRuntime:
		return ErrRuntime
	case KindPanic:
		return ErrPanic
	}
	return nil
}

// takeError makes the error of a status, with the message of the error
// object the function stored, which it frees. It returns nil for the status
// of a success.
func takeError(status C.LitseaStatus, cerr *C.LitseaError) error {
	if status == C.LITSEA_STATUS_OK {
		return nil
	}
	e := &Error{Kind: ErrorKind(status)}
	if cerr != nil {
		e.Message = goString(C.litsea_error_message(cerr))
		C.litsea_error_free(cerr)
	}
	return e
}
