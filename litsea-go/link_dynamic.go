//go:build (linux || darwin) && litsea_dynamic && !litsea_flags

package litsea

// With the build tag litsea_dynamic: the shared library, which pkg-config
// finds through litsea.pc. The program that is built needs the shared library
// where the loader looks for it when it starts.

// #cgo pkg-config: litsea
import "C"
