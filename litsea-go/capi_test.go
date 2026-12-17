package litsea

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

// notUsed is what the package does not use of the C API, for good, with the
// reason.
var notUsed = map[string]string{
	"litsea_error_status":              "the status of a failure is what the function returned",
	"litsea_cancel_token_reset":        "a token is made for each training, from its context",
	"litsea_cancel_token_is_cancelled": "the context of a training says whether it is done",
}

// usedOfC are the names the sources of the package take from C (C.<name>).
// Test files are left out: they cannot use cgo.
func usedOfC(t *testing.T) map[string]bool {
	t.Helper()
	sources, err := filepath.Glob("litsea-go/*.go")
	if err != nil {
		t.Fatal(err)
	}
	used := map[string]bool{}
	files := token.NewFileSet()
	for _, name := range sources {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(files, name, nil, parser.SkipObjectResolution)
		if err != nil {
			t.Fatal(err)
		}
		ast.Inspect(file, func(node ast.Node) bool {
			if selector, ok := node.(*ast.SelectorExpr); ok {
				if x, ok := selector.X.(*ast.Ident); ok && x.Name == "C" {
					used[selector.Sel.Name] = true
				}
			}
			return true
		})
	}
	return used
}

// namesOfTheCAPI are the functions the library exports
// (litsea-c/abi/symbols.txt) and the constants of the header.
func namesOfTheCAPI(t *testing.T) []string {
	t.Helper()
	symbols, err := os.ReadFile("litsea-c/abi/symbols.txt")
	if err != nil {
		t.Fatal(err)
	}
	header, err := os.ReadFile("litsea-c/include/litsea.h")
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, line := range strings.Split(strings.ReplaceAll(string(symbols), "\r\n", "\n"), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			names = append(names, line)
		}
	}
	functions := len(names)
	for _, match := range regexp.MustCompile(`(?m)^#define (LITSEA_[A-Z0-9_]+)\b`).FindAllStringSubmatch(string(header), -1) {
		if match[1] != "LITSEA_H" {
			names = append(names, match[1])
		}
	}
	if functions < 50 || len(names)-functions < 40 {
		t.Fatalf("%d functions and %d constants were read: the files are not what the test expects", functions, len(names)-functions)
	}
	return names
}

// Every function and every constant of the C API is used by the package, or
// listed with the reason it is not (notUsed): one the C API gains fails this
// test until the package uses it or lists it.
func TestThePackageUsesTheWholeCAPI(t *testing.T) {
	names := namesOfTheCAPI(t)
	used := usedOfC(t)
	for _, name := range names {
		_, listed := notUsed[name]
		switch {
		case used[name] && listed:
			t.Errorf("%s is used by the package, and listed in notUsed", name)
		case !used[name] && !listed:
			t.Errorf("%s of the C API is neither used by the package nor listed in notUsed", name)
		}
	}
	for name, reason := range notUsed {
		if !slices.Contains(names, name) || reason == "" {
			t.Errorf("%s is listed in notUsed, and is not in the C API or has no reason", name)
		}
	}
}
