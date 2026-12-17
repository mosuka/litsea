package litsea

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

// trimmedLines are the lines of a text, each without the space around it: how
// a page indents code is not what the test compares.
func trimmedLines(text string) string {
	lines := strings.Split(strings.ReplaceAll(text, "\r\n", "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimSpace(line)
	}
	return "\n" + strings.Join(lines, "\n") + "\n"
}

// The Go code of the documentation is code that is compiled and run: each
// `go` block is the example examples/segment/main.go or lines of the examples
// of the package (example_test.go), whose output `go test` compares.
func TestTheDocumentationQuotesCodeThatRuns(t *testing.T) {
	read := func(path string) string {
		t.Helper()
		text, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		return trimmedLines(string(text))
	}
	program := read("litsea-go/examples/segment/main.go")
	sources := []string{program, read("litsea-go/example_test.go")}
	block := regexp.MustCompile("(?s)\n```go(\n.*?\n)```\n")
	for page, blocks := range map[string]int{
		"docs/src/bindings/go.md":    6,
		"docs/ja/src/bindings/go.md": 6,
		"litsea-go/README.md":        2,
		"litsea-go/README_ja.md":     2,
	} {
		text := read(page)
		found := block.FindAllStringSubmatch(text, -1)
		if len(found) != blocks {
			t.Errorf("%s has %d blocks of Go code, want %d", page, len(found), blocks)
		}
		for _, match := range found {
			if !strings.Contains(sources[0], match[1]) && !strings.Contains(sources[1], match[1]) {
				t.Errorf("%s has Go code that is in no example:%s", page, match[1])
			}
		}
		if strings.HasPrefix(page, "docs/") && !strings.Contains(text, strings.TrimSpace(program)) {
			t.Errorf("%s does not have the whole of examples/segment/main.go", page)
		}
	}
}
