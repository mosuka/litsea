//! Languages, as numbers and as names.

use std::ffi::{CString, c_char};
use std::sync::LazyLock;

use litsea::Language;
use litsea_binding_core::{CoreError, CoreResult, parse_language, supported_language_names};

use crate::error::{LitseaError, LitseaStatus};
use crate::handle::Out;
use crate::string::text_arg;

/// A language: one of the `LITSEA_LANGUAGE_*` constants, which run from 1 to
/// `litsea_language_count()`. 0 is no language.
pub type LitseaLanguage = u32;

/// Japanese.
pub const LITSEA_LANGUAGE_JAPANESE: LitseaLanguage = 1;
/// Chinese, Simplified and Traditional.
pub const LITSEA_LANGUAGE_CHINESE: LitseaLanguage = 2;
/// Korean.
pub const LITSEA_LANGUAGE_KOREAN: LitseaLanguage = 3;
/// English.
pub const LITSEA_LANGUAGE_ENGLISH: LitseaLanguage = 4;
/// Thai.
pub const LITSEA_LANGUAGE_THAI: LitseaLanguage = 5;
/// Classical Chinese.
pub const LITSEA_LANGUAGE_CLASSICAL_CHINESE: LitseaLanguage = 6;
/// Vietnamese.
pub const LITSEA_LANGUAGE_VIETNAMESE: LitseaLanguage = 7;
/// Cantonese.
pub const LITSEA_LANGUAGE_CANTONESE: LitseaLanguage = 8;
/// Lao.
pub const LITSEA_LANGUAGE_LAO: LitseaLanguage = 9;
/// French.
pub const LITSEA_LANGUAGE_FRENCH: LitseaLanguage = 10;
/// Classical Tibetan.
pub const LITSEA_LANGUAGE_CLASSICAL_TIBETAN: LitseaLanguage = 11;
/// Spanish.
pub const LITSEA_LANGUAGE_SPANISH: LitseaLanguage = 12;
/// Portuguese.
pub const LITSEA_LANGUAGE_PORTUGUESE: LitseaLanguage = 13;
/// Russian.
pub const LITSEA_LANGUAGE_RUSSIAN: LitseaLanguage = 14;
/// German.
pub const LITSEA_LANGUAGE_GERMAN: LitseaLanguage = 15;
/// Persian.
pub const LITSEA_LANGUAGE_PERSIAN: LitseaLanguage = 16;
/// Indonesian.
pub const LITSEA_LANGUAGE_INDONESIAN: LitseaLanguage = 17;
/// Hebrew.
pub const LITSEA_LANGUAGE_HEBREW: LitseaLanguage = 18;
/// Turkish.
pub const LITSEA_LANGUAGE_TURKISH: LitseaLanguage = 19;
/// Romanian.
pub const LITSEA_LANGUAGE_ROMANIAN: LitseaLanguage = 20;
/// Dutch.
pub const LITSEA_LANGUAGE_DUTCH: LitseaLanguage = 21;
/// Czech.
pub const LITSEA_LANGUAGE_CZECH: LitseaLanguage = 22;
/// Italian.
pub const LITSEA_LANGUAGE_ITALIAN: LitseaLanguage = 23;
/// Hindi.
pub const LITSEA_LANGUAGE_HINDI: LitseaLanguage = 24;
/// Arabic.
pub const LITSEA_LANGUAGE_ARABIC: LitseaLanguage = 25;
/// Afrikaans.
pub const LITSEA_LANGUAGE_AFRIKAANS: LitseaLanguage = 26;
/// Marathi.
pub const LITSEA_LANGUAGE_MARATHI: LitseaLanguage = 27;
/// Polish.
pub const LITSEA_LANGUAGE_POLISH: LitseaLanguage = 28;

/// The names of the languages, as text that ends with a NUL, in the order of
/// their numbers.
static NAMES: LazyLock<Vec<CString>> = LazyLock::new(|| {
    supported_language_names()
        .into_iter()
        .map(|name| CString::new(name).expect("the name of a language has no NUL"))
        .collect()
});

/// The index of a language in a list: its number less 1.
///
/// # Arguments
///
/// * `language` - The number.
///
/// # Returns
///
/// The index, or `None` for 0.
fn index_of(language: LitseaLanguage) -> Option<usize> {
    usize::try_from(language).ok()?.checked_sub(1)
}

/// Reads the language a caller passed.
///
/// # Arguments
///
/// * `language` - The number.
///
/// # Returns
///
/// The language, or an invalid-argument error when the number is that of
/// none.
pub(crate) fn language_arg(language: LitseaLanguage) -> CoreResult<Language> {
    index_of(language)
        .and_then(|index| Language::ALL.get(index).copied())
        .ok_or_else(|| CoreError::invalid_argument(format!("{language} is not a language")))
}

/// The number of a language: its place in [`Language::ALL`], from 1. A test
/// checks that the `LITSEA_LANGUAGE_*` constants are these numbers.
///
/// # Arguments
///
/// * `language` - The language.
///
/// # Returns
///
/// The number.
pub(crate) fn number_of(language: Language) -> LitseaLanguage {
    let index = Language::ALL.iter().position(|known| *known == language);
    index.expect("Language::ALL has every language") as LitseaLanguage + 1
}

/// The number of languages: their numbers run from 1 to it.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_language_count() -> u32 {
    guard_or!(0, { Language::ALL.len() as u32 })
}

/// The name of a language (`"japanese"`), as text that ends with a NUL and is
/// static. `NULL` for a number that is no language.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_language_name(language: LitseaLanguage) -> *const c_char {
    guard_or!(std::ptr::null(), {
        index_of(language)
            .and_then(|index| NAMES.get(index))
            .map_or(std::ptr::null(), |name| name.as_ptr())
    })
}

/// Reads a language from its name (`"japanese"`) or its code (`"ja"`), in any
/// case, and stores it in `out`.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes. `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_language_parse(
    name: *const u8,
    name_len: usize,
    out: *mut LitseaLanguage,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        let number = number_of(parse_language(name)?);
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store(number);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use litsea_binding_core::language_name;

    use super::*;
    use crate::error::{LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_OK};
    use crate::test_support::fails;

    #[test]
    fn every_supported_language_has_a_number_and_its_name() {
        assert_eq!(litsea_language_count() as usize, Language::ALL.len());
        for (index, &language) in Language::ALL.iter().enumerate() {
            let number = number_of(language);
            assert_eq!(number as usize, index + 1, "{language}");
            assert_eq!(language_arg(number).unwrap(), language);
            // SAFETY: the function returns static text that ends with a NUL.
            let name = unsafe { CStr::from_ptr(litsea_language_name(number)) };
            assert_eq!(name.to_str().unwrap(), language_name(language));
        }
    }

    /// The constants are the C API, so each is written by hand, and a number
    /// that was published does not change: this fails for a language with no
    /// constant, and for a language that is not added at the end.
    #[test]
    fn the_header_has_the_constant_of_every_language() {
        let header = include_str!("../include/litsea.h");
        let constants: Vec<(&str, u32)> = header
            .lines()
            .filter_map(|line| line.strip_prefix("#define LITSEA_LANGUAGE_"))
            .map(|line| {
                let (name, number) = line.split_once(' ').expect("a name and a number");
                (name, number.trim().parse().expect("a number"))
            })
            .collect();
        let names: Vec<String> =
            supported_language_names().iter().map(|name| name.to_uppercase()).collect();
        let expected: Vec<(&str, u32)> = names.iter().map(String::as_str).zip(1..).collect();
        assert_eq!(constants, expected);
    }

    #[test]
    fn a_number_of_no_language_is_refused() {
        for number in [0, litsea_language_count() + 1, u32::MAX] {
            assert!(language_arg(number).is_err());
            assert!(litsea_language_name(number).is_null());
        }
    }

    #[test]
    fn a_language_is_read_from_its_name_or_its_code() {
        for (name, expected) in [
            ("japanese", LITSEA_LANGUAGE_JAPANESE),
            ("lzh", LITSEA_LANGUAGE_CLASSICAL_CHINESE),
            ("VI", LITSEA_LANGUAGE_VIETNAMESE),
            ("yue", LITSEA_LANGUAGE_CANTONESE),
            ("lo", LITSEA_LANGUAGE_LAO),
            ("FR", LITSEA_LANGUAGE_FRENCH),
            ("xct", LITSEA_LANGUAGE_CLASSICAL_TIBETAN),
            ("ES", LITSEA_LANGUAGE_SPANISH),
            ("PT", LITSEA_LANGUAGE_PORTUGUESE),
            ("RU", LITSEA_LANGUAGE_RUSSIAN),
            ("DE", LITSEA_LANGUAGE_GERMAN),
            ("FA", LITSEA_LANGUAGE_PERSIAN),
            ("ID", LITSEA_LANGUAGE_INDONESIAN),
            ("HE", LITSEA_LANGUAGE_HEBREW),
            ("TR", LITSEA_LANGUAGE_TURKISH),
            ("RO", LITSEA_LANGUAGE_ROMANIAN),
            ("NL", LITSEA_LANGUAGE_DUTCH),
            ("CS", LITSEA_LANGUAGE_CZECH),
            ("IT", LITSEA_LANGUAGE_ITALIAN),
            ("HI", LITSEA_LANGUAGE_HINDI),
            ("AR", LITSEA_LANGUAGE_ARABIC),
            ("AF", LITSEA_LANGUAGE_AFRIKAANS),
            ("MR", LITSEA_LANGUAGE_MARATHI),
            ("PL", LITSEA_LANGUAGE_POLISH),
        ] {
            let mut language = 0;
            // SAFETY: the pointers are those of this test.
            let status = unsafe {
                litsea_language_parse(
                    name.as_ptr(),
                    name.len(),
                    &mut language,
                    std::ptr::null_mut(),
                )
            };
            assert_eq!((status, language), (LITSEA_STATUS_OK, expected), "{name}");
        }
    }

    #[test]
    fn a_name_of_no_language_is_refused_and_stores_nothing() {
        let name = "klingon";
        let mut language = 42;
        let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
            // SAFETY: the pointers are those of this test.
            unsafe { litsea_language_parse(name.as_ptr(), name.len(), &mut language, error) }
        });
        assert!(message.contains("klingon"), "{message}");
        assert_eq!(language, 42);
        let name = "ja";
        let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
            // SAFETY: a null `out` is allowed.
            unsafe { litsea_language_parse(name.as_ptr(), 2, std::ptr::null_mut(), error) }
        });
        assert_eq!(message, "out is null");
    }
}
