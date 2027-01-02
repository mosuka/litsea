package litsea

// #include "litsea.h"
import "C"

import (
	"fmt"
	"runtime"
)

// Language is a language the models of Litsea are for. The zero value is no
// language.
type Language uint32

// The languages.
const (
	Japanese Language = C.LITSEA_LANGUAGE_JAPANESE
	// Chinese is Chinese, Simplified and Traditional.
	Chinese          Language = C.LITSEA_LANGUAGE_CHINESE
	Korean           Language = C.LITSEA_LANGUAGE_KOREAN
	English          Language = C.LITSEA_LANGUAGE_ENGLISH
	Thai             Language = C.LITSEA_LANGUAGE_THAI
	ClassicalChinese Language = C.LITSEA_LANGUAGE_CLASSICAL_CHINESE
	Vietnamese       Language = C.LITSEA_LANGUAGE_VIETNAMESE
	Cantonese        Language = C.LITSEA_LANGUAGE_CANTONESE
	Lao              Language = C.LITSEA_LANGUAGE_LAO
	French           Language = C.LITSEA_LANGUAGE_FRENCH
	ClassicalTibetan Language = C.LITSEA_LANGUAGE_CLASSICAL_TIBETAN
	Spanish          Language = C.LITSEA_LANGUAGE_SPANISH
	Portuguese       Language = C.LITSEA_LANGUAGE_PORTUGUESE
	Russian          Language = C.LITSEA_LANGUAGE_RUSSIAN
	German           Language = C.LITSEA_LANGUAGE_GERMAN
	Persian          Language = C.LITSEA_LANGUAGE_PERSIAN
	Indonesian       Language = C.LITSEA_LANGUAGE_INDONESIAN
	Hebrew           Language = C.LITSEA_LANGUAGE_HEBREW
	Turkish          Language = C.LITSEA_LANGUAGE_TURKISH
	Romanian         Language = C.LITSEA_LANGUAGE_ROMANIAN
	Dutch            Language = C.LITSEA_LANGUAGE_DUTCH
	Czech            Language = C.LITSEA_LANGUAGE_CZECH
	Italian          Language = C.LITSEA_LANGUAGE_ITALIAN
	Hindi            Language = C.LITSEA_LANGUAGE_HINDI
	Arabic           Language = C.LITSEA_LANGUAGE_ARABIC
	Afrikaans        Language = C.LITSEA_LANGUAGE_AFRIKAANS
	Marathi          Language = C.LITSEA_LANGUAGE_MARATHI
	Polish           Language = C.LITSEA_LANGUAGE_POLISH
)

// Languages returns every language of the library.
func Languages() []Language {
	languages := make([]Language, int(C.litsea_language_count()))
	for i := range languages {
		languages[i] = Language(i + 1)
	}
	return languages
}

// ParseLanguage reads a language from its name ("japanese") or its code
// ("ja"), in any case. It fails with [ErrInvalidArgument] for another name.
func ParseLanguage(name string) (Language, error) {
	var language C.LitseaLanguage
	var cerr *C.LitseaError
	p, n := textArg(name)
	status := C.litsea_language_parse(p, n, &language, &cerr)
	runtime.KeepAlive(name)
	return Language(language), takeError(status, cerr)
}

// String returns the name of the language, such as "japanese", which
// [ParseLanguage] reads.
func (l Language) String() string {
	if name := C.litsea_language_name(C.LitseaLanguage(l)); name != nil {
		return C.GoString(name)
	}
	return fmt.Sprintf("Language(%d)", uint32(l))
}
