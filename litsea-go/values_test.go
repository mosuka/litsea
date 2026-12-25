package litsea

import (
	"errors"
	"os"
	"regexp"
	"strings"
	"testing"
)

// languageConstant is a constant of language.go: its name, and the end of the
// name of the constant of the C API it is.
var languageConstant = regexp.MustCompile(`(?m)^\t(\w+) +Language = C\.LITSEA_LANGUAGE_(\w+)$`)

func TestLanguages(t *testing.T) {
	// The constants of the package, by the name of the constant of the C API
	// each is, which TestThePackageUsesTheWholeCAPI compares with the header.
	source, err := os.ReadFile("litsea-go/language.go")
	if err != nil {
		t.Fatal(err)
	}
	constants := map[string]string{}
	for _, match := range languageConstant.FindAllSubmatch(source, -1) {
		constants[string(match[2])] = string(match[1])
	}
	languages := Languages()
	if len(languages) == 0 || len(languages) != len(constants) {
		t.Errorf("the library has %d languages, and the package %d", len(languages), len(constants))
	}
	for _, language := range languages {
		name := language.String()
		// ClassicalChinese is classical_chinese.
		want := strings.ReplaceAll(name, "_", "")
		if constant := constants[strings.ToUpper(name)]; strings.ToLower(constant) != want {
			t.Errorf("the constant of %q is %q", name, constant)
		}
		if parsed, err := ParseLanguage(name); err != nil || parsed != language {
			t.Errorf("%q is read as %v, %v", name, parsed, err)
		}
	}
	if parsed, err := ParseLanguage("JA"); err != nil || parsed != Japanese {
		t.Errorf("JA is read as %v, %v", parsed, err)
	}
	_, err = ParseLanguage("klingon")
	wantKind(t, err, ErrInvalidArgument)
	if name := Language(99).String(); name != "Language(99)" {
		t.Errorf("a number that is no language is %q", name)
	}
}

func TestTags(t *testing.T) {
	names := []string{
		"", "ADJ", "ADP", "ADV", "AUX", "CCONJ", "DET", "INTJ", "NOUN", "NUM", "PART", "PRON", "PROPN", "PUNCT",
		"SCONJ", "SYM", "VERB", "X",
	}
	tags := []UPOS{
		UPOSNone, UPOSAdj, UPOSAdp, UPOSAdv, UPOSAux, UPOSCconj, UPOSDet, UPOSIntj, UPOSNoun, UPOSNum, UPOSPart,
		UPOSPron, UPOSPropn, UPOSPunct, UPOSSconj, UPOSSym, UPOSVerb, UPOSX,
	}
	for i, tag := range tags {
		if tag.String() != names[i] {
			t.Errorf("the tag %d is %q, want %q", uint32(tag), tag, names[i])
		}
		if tag == UPOSNone {
			continue
		}
		if parsed, err := ParseUPOS(names[i]); err != nil || parsed != tag {
			t.Errorf("%q is read as %v, %v", names[i], parsed, err)
		}
	}
	_, err := ParseUPOS("WORD")
	wantKind(t, err, ErrInvalidArgument)
	if name := UPOS(99).String(); name != "UPOS(99)" {
		t.Errorf("a number that is no tag is %q", name)
	}
}

func TestFeatureSets(t *testing.T) {
	for set, name := range map[FeatureSet]string{FeatureSetFull: "full", FeatureSetBalanced: "balanced", FeatureSetFast: "fast"} {
		if set.String() != name {
			t.Errorf("the feature set %d is %q, want %q", uint32(set), set, name)
		}
		if parsed, err := ParseFeatureSet(name); err != nil || parsed != set {
			t.Errorf("%q is read as %v, %v", name, parsed, err)
		}
	}
	_, err := ParseFeatureSet("slow")
	wantKind(t, err, ErrInvalidArgument)
	if name := FeatureSet(99).String(); name != "FeatureSet(99)" {
		t.Errorf("a number that is no feature set is %q", name)
	}
}

// Every kind has an error of its own to compare with, and the name the
// library gives it.
func TestTheKindsOfErrors(t *testing.T) {
	kinds := map[ErrorKind]struct {
		err  error
		name string
	}{
		KindInvalidArgument: {ErrInvalidArgument, "invalid_argument"},
		KindModel:           {ErrModel, "model"},
		KindIO:              {ErrIO, "io"},
		KindParse:           {ErrParse, "parse"},
		KindUnsupported:     {ErrUnsupported, "unsupported"},
		KindPOSUnavailable:  {ErrPOSUnavailable, "pos_unavailable"},
		KindRuntime:         {ErrRuntime, "runtime"},
		KindPanic:           {ErrPanic, "panic"},
	}
	for kind, want := range kinds {
		err := error(&Error{Kind: kind})
		for other, o := range kinds {
			if errors.Is(err, o.err) != (kind == other) {
				t.Errorf("errors.Is(%v, %v) is %v", err, o.err, kind != other)
			}
		}
		if err.Error() != "litsea: "+want.name {
			t.Errorf("the error of %d is %q", uint32(kind), err)
		}
	}
	if err := (&Error{Kind: KindIO, Message: "no file"}); err.Error() != "litsea: io: no file" {
		t.Errorf("an error with a message is %q", err)
	}
	if errors.Is(&Error{Kind: 99}, nil) || errors.Is(&Error{Kind: 99}, ErrRuntime) {
		t.Error("an error of an unknown kind is one of the package")
	}
}

// The module, the library and the header have one version: that of the
// workspace, which scripts/bump_up_version.sh writes.
func TestTheVersions(t *testing.T) {
	manifest, err := os.ReadFile("Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	version := regexp.MustCompile(`(?m)^version = "(.*)"`).FindSubmatch(manifest)
	if version == nil {
		t.Fatal("Cargo.toml has no version")
	}
	if want := string(version[1]); ModuleVersion != want || Version() != want {
		t.Errorf("the module has the version %s and the library %s, want %s", ModuleVersion, Version(), want)
	}
	if err := checkLibrary(); err != nil {
		t.Error(err)
	}
}
