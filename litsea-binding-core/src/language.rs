//! Language-name handling shared by the bindings.
//!
//! Every binding names the languages and reports an unknown one the same
//! way, so both live here.

use std::str::FromStr;

use litsea::Language;

use crate::error::{CoreError, CoreResult};

/// Parses a language name into a [`Language`].
///
/// Accepts the long name (`"japanese"`) or the language code (`"ja"`: the
/// ISO 639-1 code, such as `"vi"` for Vietnamese, or the ISO 639-3 codes
/// `"lzh"` for Classical Chinese and `"yue"` for Cantonese),
/// case-insensitively, exactly as [`Language::from_str`] does.
///
/// # Arguments
/// * `name` - The language name or code.
///
/// # Returns
/// The parsed [`Language`].
///
/// # Errors
/// Returns an [`crate::ErrorKind::InvalidArgument`] error listing the
/// supported names if `name` matches none of them.
pub fn parse_language(name: &str) -> CoreResult<Language> {
    Language::from_str(name).map_err(|e| CoreError::invalid_argument(e.to_string()))
}

/// Returns the canonical lowercase name of a language.
///
/// # Arguments
/// * `language` - The language to name.
///
/// # Returns
/// The canonical name, for example `"japanese"`.
#[must_use]
pub fn language_name(language: Language) -> String {
    language.to_string()
}

/// Returns the canonical names of every supported language.
///
/// Bindings expose this so a host-language caller can enumerate the
/// languages without hardcoding them.
///
/// # Returns
/// The names of [`Language::ALL`], in the same order.
#[must_use]
pub fn supported_language_names() -> Vec<String> {
    Language::ALL.iter().map(Language::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_language_accepts_names_and_codes() {
        assert_eq!(parse_language("japanese").unwrap(), Language::Japanese);
        assert_eq!(parse_language("JA").unwrap(), Language::Japanese);
        assert_eq!(parse_language("Chinese").unwrap(), Language::Chinese);
        assert_eq!(parse_language("zh").unwrap(), Language::Chinese);
        assert_eq!(parse_language("ko").unwrap(), Language::Korean);
        assert_eq!(parse_language("english").unwrap(), Language::English);
        assert_eq!(parse_language("th").unwrap(), Language::Thai);
        assert_eq!(parse_language("classical_chinese").unwrap(), Language::ClassicalChinese);
        assert_eq!(parse_language("LZH").unwrap(), Language::ClassicalChinese);
        assert_eq!(parse_language("vietnamese").unwrap(), Language::Vietnamese);
        assert_eq!(parse_language("VI").unwrap(), Language::Vietnamese);
        assert_eq!(parse_language("cantonese").unwrap(), Language::Cantonese);
        assert_eq!(parse_language("YUE").unwrap(), Language::Cantonese);
        assert_eq!(parse_language("lao").unwrap(), Language::Lao);
        assert_eq!(parse_language("LO").unwrap(), Language::Lao);
        assert_eq!(parse_language("french").unwrap(), Language::French);
        assert_eq!(parse_language("FR").unwrap(), Language::French);
        assert_eq!(parse_language("classical_tibetan").unwrap(), Language::ClassicalTibetan);
        assert_eq!(parse_language("XCT").unwrap(), Language::ClassicalTibetan);
        assert_eq!(parse_language("spanish").unwrap(), Language::Spanish);
        assert_eq!(parse_language("ES").unwrap(), Language::Spanish);
        assert_eq!(parse_language("portuguese").unwrap(), Language::Portuguese);
        assert_eq!(parse_language("PT").unwrap(), Language::Portuguese);
        assert_eq!(parse_language("russian").unwrap(), Language::Russian);
        assert_eq!(parse_language("RU").unwrap(), Language::Russian);
        assert_eq!(parse_language("german").unwrap(), Language::German);
        assert_eq!(parse_language("DE").unwrap(), Language::German);
        assert_eq!(parse_language("persian").unwrap(), Language::Persian);
        assert_eq!(parse_language("FA").unwrap(), Language::Persian);
        assert_eq!(parse_language("indonesian").unwrap(), Language::Indonesian);
        assert_eq!(parse_language("ID").unwrap(), Language::Indonesian);
        assert_eq!(parse_language("hebrew").unwrap(), Language::Hebrew);
        assert_eq!(parse_language("HE").unwrap(), Language::Hebrew);
        assert_eq!(parse_language("turkish").unwrap(), Language::Turkish);
        assert_eq!(parse_language("TR").unwrap(), Language::Turkish);
        assert_eq!(parse_language("romanian").unwrap(), Language::Romanian);
        assert_eq!(parse_language("RO").unwrap(), Language::Romanian);
        assert_eq!(parse_language("dutch").unwrap(), Language::Dutch);
        assert_eq!(parse_language("NL").unwrap(), Language::Dutch);
        assert_eq!(parse_language("czech").unwrap(), Language::Czech);
        assert_eq!(parse_language("CS").unwrap(), Language::Czech);
        assert_eq!(parse_language("italian").unwrap(), Language::Italian);
        assert_eq!(parse_language("IT").unwrap(), Language::Italian);
        assert_eq!(parse_language("hindi").unwrap(), Language::Hindi);
        assert_eq!(parse_language("HI").unwrap(), Language::Hindi);
        assert_eq!(parse_language("arabic").unwrap(), Language::Arabic);
        assert_eq!(parse_language("AR").unwrap(), Language::Arabic);
        assert_eq!(parse_language("afrikaans").unwrap(), Language::Afrikaans);
        assert_eq!(parse_language("AF").unwrap(), Language::Afrikaans);
        assert_eq!(parse_language("marathi").unwrap(), Language::Marathi);
        assert_eq!(parse_language("MR").unwrap(), Language::Marathi);
        assert_eq!(parse_language("polish").unwrap(), Language::Polish);
        assert_eq!(parse_language("PL").unwrap(), Language::Polish);
    }

    #[test]
    fn test_parse_language_rejects_unknown() {
        let error = parse_language("klingon").unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::InvalidArgument);
        assert!(
            error.message().contains("klingon"),
            "the message should echo the input, got: {}",
            error.message()
        );
        assert!(
            error.message().contains("japanese"),
            "the message should list the supported languages, got: {}",
            error.message()
        );
    }

    #[test]
    fn test_supported_languages_round_trip() {
        let names = supported_language_names();
        assert_eq!(names.len(), Language::ALL.len());
        for (name, &language) in names.iter().zip(Language::ALL) {
            assert_eq!(*name, language_name(language));
            assert_eq!(parse_language(name).unwrap(), language, "{name} did not round-trip");
        }
    }
}
