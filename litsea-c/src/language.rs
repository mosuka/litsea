//! Languages, as numbers and as names.

use std::ffi::{CStr, c_char};

use litsea::Language;
use litsea_binding_core::{CoreError, CoreResult, parse_language};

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

/// Each language with its number and its name. The
/// number of a language is its place here, from 1.
const LANGUAGES: [(LitseaLanguage, Language, &CStr); 10] = [
    (LITSEA_LANGUAGE_JAPANESE, Language::Japanese, c"japanese"),
    (LITSEA_LANGUAGE_CHINESE, Language::Chinese, c"chinese"),
    (LITSEA_LANGUAGE_KOREAN, Language::Korean, c"korean"),
    (LITSEA_LANGUAGE_ENGLISH, Language::English, c"english"),
    (LITSEA_LANGUAGE_THAI, Language::Thai, c"thai"),
    (
        LITSEA_LANGUAGE_CLASSICAL_CHINESE,
        Language::ClassicalChinese,
        c"classical_chinese",
    ),
    (LITSEA_LANGUAGE_VIETNAMESE, Language::Vietnamese, c"vietnamese"),
    (LITSEA_LANGUAGE_CANTONESE, Language::Cantonese, c"cantonese"),
    (LITSEA_LANGUAGE_LAO, Language::Lao, c"lao"),
    (LITSEA_LANGUAGE_FRENCH, Language::French, c"french"),
];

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
    LANGUAGES
        .iter()
        .find(|(number, _, _)| *number == language)
        .map(|(_, language, _)| *language)
        .ok_or_else(|| CoreError::invalid_argument(format!("{language} is not a language")))
}

/// The number of a language.
///
/// # Arguments
///
/// * `language` - The language.
///
/// # Returns
///
/// The number, or a runtime error for a language this crate does not know
/// (`Language` is `#[non_exhaustive]`; a test checks that it knows each).
pub(crate) fn number_of(language: Language) -> CoreResult<LitseaLanguage> {
    LANGUAGES
        .iter()
        .find(|(_, known, _)| *known == language)
        .map(|(number, _, _)| *number)
        .ok_or_else(|| CoreError::runtime(format!("the C API has no number for {language}")))
}

/// The number of languages: their numbers run from 1 to it.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_language_count() -> u32 {
    guard_or!(0, { LANGUAGES.len() as u32 })
}

/// The name of a language (`"japanese"`), as text that ends with a NUL and is
/// static. `NULL` for a number that is no language.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_language_name(language: LitseaLanguage) -> *const c_char {
    guard_or!(std::ptr::null(), {
        LANGUAGES
            .iter()
            .find(|(number, _, _)| *number == language)
            .map_or(std::ptr::null(), |(_, _, name)| name.as_ptr())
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
        let number = number_of(parse_language(name)?)?;
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store(number);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use litsea_binding_core::{SUPPORTED_LANGUAGES, language_name};

    use super::*;
    use crate::error::{LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_OK};
    use crate::test_support::fails;

    #[test]
    fn every_supported_language_has_a_number_and_its_name() {
        assert_eq!(litsea_language_count() as usize, SUPPORTED_LANGUAGES.len());
        for (index, language) in SUPPORTED_LANGUAGES.into_iter().enumerate() {
            let number = number_of(language).unwrap();
            assert_eq!(number as usize, index + 1, "{language}");
            assert_eq!(language_arg(number).unwrap(), language);
            // SAFETY: the function returns static text that ends with a NUL.
            let name = unsafe { CStr::from_ptr(litsea_language_name(number)) };
            assert_eq!(name.to_str().unwrap(), language_name(language));
        }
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
