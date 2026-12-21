package litsea

// #include "litsea.h"
import "C"

// ModuleVersion is the version of this module, which is the version of Litsea
// it belongs to.
const ModuleVersion = "0.19.0"

// Version returns the version of the library the program runs with, as
// "<major>.<minor>.<patch>".
func Version() string {
	return C.GoString(C.litsea_version())
}
