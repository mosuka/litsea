package litsea

// #include "litsea.h"
import "C"

import (
	"fmt"
	"runtime"
)

// UPOS is a part-of-speech tag of Universal Dependencies.
type UPOS uint32

// The tags.
const (
	// UPOSNone is no tag: that of a token that was segmented and not
	// tagged.
	UPOSNone UPOS = C.LITSEA_UPOS_NONE
	// UPOSAdj is an adjective.
	UPOSAdj UPOS = C.LITSEA_UPOS_ADJ
	// UPOSAdp is an adposition.
	UPOSAdp UPOS = C.LITSEA_UPOS_ADP
	// UPOSAdv is an adverb.
	UPOSAdv UPOS = C.LITSEA_UPOS_ADV
	// UPOSAux is an auxiliary.
	UPOSAux UPOS = C.LITSEA_UPOS_AUX
	// UPOSCconj is a coordinating conjunction.
	UPOSCconj UPOS = C.LITSEA_UPOS_CCONJ
	// UPOSDet is a determiner.
	UPOSDet UPOS = C.LITSEA_UPOS_DET
	// UPOSIntj is an interjection.
	UPOSIntj UPOS = C.LITSEA_UPOS_INTJ
	// UPOSNoun is a noun.
	UPOSNoun UPOS = C.LITSEA_UPOS_NOUN
	// UPOSNum is a numeral.
	UPOSNum UPOS = C.LITSEA_UPOS_NUM
	// UPOSPart is a particle.
	UPOSPart UPOS = C.LITSEA_UPOS_PART
	// UPOSPron is a pronoun.
	UPOSPron UPOS = C.LITSEA_UPOS_PRON
	// UPOSPropn is a proper noun.
	UPOSPropn UPOS = C.LITSEA_UPOS_PROPN
	// UPOSPunct is punctuation.
	UPOSPunct UPOS = C.LITSEA_UPOS_PUNCT
	// UPOSSconj is a subordinating conjunction.
	UPOSSconj UPOS = C.LITSEA_UPOS_SCONJ
	// UPOSSym is a symbol.
	UPOSSym UPOS = C.LITSEA_UPOS_SYM
	// UPOSVerb is a verb.
	UPOSVerb UPOS = C.LITSEA_UPOS_VERB
	// UPOSX is any other token.
	UPOSX UPOS = C.LITSEA_UPOS_X
)

// ParseUPOS reads a tag from its name, such as "NOUN". It fails with
// [ErrInvalidArgument] for another name.
func ParseUPOS(name string) (UPOS, error) {
	var tag C.LitseaUpos
	var cerr *C.LitseaError
	p, n := textArg(name)
	status := C.litsea_upos_parse(p, n, &tag, &cerr)
	runtime.KeepAlive(name)
	return UPOS(tag), takeError(status, cerr)
}

// String returns the name of the tag, such as "NOUN", which [ParseUPOS]
// reads. It is empty for [UPOSNone].
func (u UPOS) String() string {
	if name := C.litsea_upos_name(C.LitseaUpos(u)); name != nil {
		return C.GoString(name)
	}
	if u == UPOSNone {
		return ""
	}
	return fmt.Sprintf("UPOS(%d)", uint32(u))
}
