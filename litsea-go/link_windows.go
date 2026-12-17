//go:build windows && !litsea_flags

package litsea

// On Windows: the DLL. CGO_CFLAGS has the directory of litsea.h (-I) and
// CGO_LDFLAGS that of litsea.dll (-L), which the program needs on PATH when it
// runs. The static library is for the MSVC toolchain, and the gcc that cgo
// uses cannot link it.

// #cgo LDFLAGS: -llitsea
import "C"
