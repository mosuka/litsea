//! The `Language` enum and string coercion.

use litsea::Language;
use litsea_binding_core::parse_language;
use pyo3::prelude::*;

use crate::error::map_err;

/// A language supported by Litsea's models.
///
/// Exposed to Python as `litsea.Language`, with one member for each language
/// (`JAPANESE`, `CHINESE`, ...). Anywhere a `Language` is accepted, the
/// equivalent string works too (`"japanese"` or `"ja"`, case-insensitive).
// `eq_int` is deliberately not enabled: it would make `Language.JAPANESE == 0`
// true, which surprises callers who never see the discriminants.
#[pyclass(name = "Language", eq, frozen, hash, from_py_object, module = "litsea")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PyLanguage {
    /// Japanese.
    #[pyo3(name = "JAPANESE")]
    Japanese,
    /// Chinese (Simplified and Traditional).
    #[pyo3(name = "CHINESE")]
    Chinese,
    /// Korean.
    #[pyo3(name = "KOREAN")]
    Korean,
    /// English.
    #[pyo3(name = "ENGLISH")]
    English,
    /// Thai.
    #[pyo3(name = "THAI")]
    Thai,
    /// Classical Chinese (`"classical_chinese"` or `"lzh"`).
    #[pyo3(name = "CLASSICAL_CHINESE")]
    ClassicalChinese,
    /// Vietnamese (`"vietnamese"` or `"vi"`).
    #[pyo3(name = "VIETNAMESE")]
    Vietnamese,
    /// Cantonese (`"cantonese"` or `"yue"`).
    #[pyo3(name = "CANTONESE")]
    Cantonese,
    /// Lao (`"lao"` or `"lo"`).
    #[pyo3(name = "LAO")]
    Lao,
    /// French (`"french"` or `"fr"`).
    #[pyo3(name = "FRENCH")]
    French,
    /// Classical Tibetan (`"classical_tibetan"` or `"xct"`).
    #[pyo3(name = "CLASSICAL_TIBETAN")]
    ClassicalTibetan,
    /// Spanish (`"spanish"` or `"es"`).
    #[pyo3(name = "SPANISH")]
    Spanish,
    /// Portuguese (`"portuguese"` or `"pt"`).
    #[pyo3(name = "PORTUGUESE")]
    Portuguese,
    /// Russian (`"russian"` or `"ru"`).
    #[pyo3(name = "RUSSIAN")]
    Russian,
    /// German (`"german"` or `"de"`).
    #[pyo3(name = "GERMAN")]
    German,
    /// Persian (`"persian"` or `"fa"`).
    #[pyo3(name = "PERSIAN")]
    Persian,
    /// Indonesian (`"indonesian"` or `"id"`).
    #[pyo3(name = "INDONESIAN")]
    Indonesian,
    /// Hebrew (`"hebrew"` or `"he"`).
    #[pyo3(name = "HEBREW")]
    Hebrew,
    /// Turkish (`"turkish"` or `"tr"`).
    #[pyo3(name = "TURKISH")]
    Turkish,
    /// Romanian (`"romanian"` or `"ro"`).
    #[pyo3(name = "ROMANIAN")]
    Romanian,
    /// Dutch (`"dutch"` or `"nl"`).
    #[pyo3(name = "DUTCH")]
    Dutch,
    /// Czech (`"czech"` or `"cs"`).
    #[pyo3(name = "CZECH")]
    Czech,
    /// Italian (`"italian"` or `"it"`).
    #[pyo3(name = "ITALIAN")]
    Italian,
    /// Hindi (`"hindi"` or `"hi"`).
    #[pyo3(name = "HINDI")]
    Hindi,
    /// Arabic (`"arabic"` or `"ar"`).
    #[pyo3(name = "ARABIC")]
    Arabic,
    /// Afrikaans (`"afrikaans"` or `"af"`).
    #[pyo3(name = "AFRIKAANS")]
    Afrikaans,
    /// Marathi (`"marathi"` or `"mr"`).
    #[pyo3(name = "MARATHI")]
    Marathi,
    /// Polish (`"polish"` or `"pl"`).
    #[pyo3(name = "POLISH")]
    Polish,
}

#[pymethods]
impl PyLanguage {
    /// Returns the canonical lowercase name, for example `"japanese"`.
    ///
    /// # Returns
    /// The canonical name of this language.
    #[getter]
    fn name(&self) -> String {
        Language::from(*self).to_string()
    }

    /// Parses a language name or code.
    ///
    /// # Arguments
    /// * `name` - `"japanese"` or `"ja"` (case-insensitive), and likewise
    ///   for the other languages.
    ///
    /// # Returns
    /// The matching [`PyLanguage`].
    ///
    /// # Errors
    /// Raises `InvalidArgumentError` if the name is not recognized.
    #[staticmethod]
    fn parse(name: &str) -> PyResult<Self> {
        Ok(Self::from(map_err(parse_language(name))?))
    }

    /// Returns every supported language.
    ///
    /// # Returns
    /// The supported languages, in documentation order.
    #[staticmethod]
    fn all() -> Vec<Self> {
        Language::ALL.iter().copied().map(Self::from).collect()
    }

    /// Returns the canonical lowercase name.
    ///
    /// # Returns
    /// The same value as the `name` property.
    fn __str__(&self) -> String {
        self.name()
    }
}

impl From<PyLanguage> for Language {
    /// Converts the Python-facing enum into `litsea`'s enum.
    ///
    /// # Arguments
    /// * `language` - The Python-facing language.
    ///
    /// # Returns
    /// The corresponding [`Language`].
    fn from(language: PyLanguage) -> Self {
        match language {
            PyLanguage::Japanese => Language::Japanese,
            PyLanguage::Chinese => Language::Chinese,
            PyLanguage::Korean => Language::Korean,
            PyLanguage::English => Language::English,
            PyLanguage::Thai => Language::Thai,
            PyLanguage::ClassicalChinese => Language::ClassicalChinese,
            PyLanguage::Vietnamese => Language::Vietnamese,
            PyLanguage::Cantonese => Language::Cantonese,
            PyLanguage::Lao => Language::Lao,
            PyLanguage::French => Language::French,
            PyLanguage::ClassicalTibetan => Language::ClassicalTibetan,
            PyLanguage::Spanish => Language::Spanish,
            PyLanguage::Portuguese => Language::Portuguese,
            PyLanguage::Russian => Language::Russian,
            PyLanguage::German => Language::German,
            PyLanguage::Persian => Language::Persian,
            PyLanguage::Indonesian => Language::Indonesian,
            PyLanguage::Hebrew => Language::Hebrew,
            PyLanguage::Turkish => Language::Turkish,
            PyLanguage::Romanian => Language::Romanian,
            PyLanguage::Dutch => Language::Dutch,
            PyLanguage::Czech => Language::Czech,
            PyLanguage::Italian => Language::Italian,
            PyLanguage::Hindi => Language::Hindi,
            PyLanguage::Arabic => Language::Arabic,
            PyLanguage::Afrikaans => Language::Afrikaans,
            PyLanguage::Marathi => Language::Marathi,
            PyLanguage::Polish => Language::Polish,
        }
    }
}

impl From<Language> for PyLanguage {
    /// Converts `litsea`'s enum into the Python-facing enum.
    ///
    /// [`Language`] is `#[non_exhaustive]`, so a language added upstream
    /// without a member here falls back to Japanese, `litsea`'s own default.
    /// `test_every_supported_language_has_a_member` fails first if that ever
    /// happens.
    ///
    /// # Arguments
    /// * `language` - The `litsea` language.
    ///
    /// # Returns
    /// The corresponding [`PyLanguage`].
    fn from(language: Language) -> Self {
        match language {
            Language::Japanese => PyLanguage::Japanese,
            Language::Chinese => PyLanguage::Chinese,
            Language::Korean => PyLanguage::Korean,
            Language::English => PyLanguage::English,
            Language::Thai => PyLanguage::Thai,
            Language::ClassicalChinese => PyLanguage::ClassicalChinese,
            Language::Vietnamese => PyLanguage::Vietnamese,
            Language::Cantonese => PyLanguage::Cantonese,
            Language::Lao => PyLanguage::Lao,
            Language::French => PyLanguage::French,
            Language::ClassicalTibetan => PyLanguage::ClassicalTibetan,
            Language::Spanish => PyLanguage::Spanish,
            Language::Portuguese => PyLanguage::Portuguese,
            Language::Russian => PyLanguage::Russian,
            Language::German => PyLanguage::German,
            Language::Persian => PyLanguage::Persian,
            Language::Indonesian => PyLanguage::Indonesian,
            Language::Hebrew => PyLanguage::Hebrew,
            Language::Turkish => PyLanguage::Turkish,
            Language::Romanian => PyLanguage::Romanian,
            Language::Dutch => PyLanguage::Dutch,
            Language::Czech => PyLanguage::Czech,
            Language::Italian => PyLanguage::Italian,
            Language::Hindi => PyLanguage::Hindi,
            Language::Arabic => PyLanguage::Arabic,
            Language::Afrikaans => PyLanguage::Afrikaans,
            Language::Marathi => PyLanguage::Marathi,
            Language::Polish => PyLanguage::Polish,
            _ => PyLanguage::Japanese,
        }
    }
}

/// A language argument: either a `Language` member or its name as a string.
///
/// Lets `Segmenter.open(Language.JAPANESE, ...)` and
/// `Segmenter.open("ja", ...)` both work.
#[derive(FromPyObject)]
pub enum LanguageArg {
    /// A `litsea.Language` member.
    Enum(PyLanguage),
    /// A language name or code.
    Name(String),
}

impl LanguageArg {
    /// Resolves the argument to a `litsea` language.
    ///
    /// # Returns
    /// The resolved [`Language`].
    ///
    /// # Errors
    /// Raises `InvalidArgumentError` if a string does not name a supported
    /// language.
    pub fn resolve(&self) -> PyResult<Language> {
        match self {
            LanguageArg::Enum(language) => Ok(Language::from(*language)),
            LanguageArg::Name(name) => map_err(parse_language(name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_supported_language_has_a_member() {
        for &language in Language::ALL {
            let member = PyLanguage::from(language);
            assert_eq!(
                Language::from(member),
                language,
                "{language} does not round-trip through PyLanguage; add a member for it"
            );
        }
    }

    #[test]
    fn test_names_round_trip() {
        for &language in Language::ALL {
            let member = PyLanguage::from(language);
            assert_eq!(member.name(), language.to_string());
        }
    }
}
