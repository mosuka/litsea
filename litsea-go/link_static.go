//go:build (linux || darwin) && !litsea_dynamic && !litsea_flags

package litsea

// The default on Linux and macOS: the static library, which pkg-config finds
// through litsea-static.pc. The program that is built runs without the shared
// library.

// #cgo pkg-config: litsea-static
import "C"
