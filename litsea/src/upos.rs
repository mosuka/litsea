//! Universal POS tags: [`Upos`], the 17 part-of-speech categories of
//! Universal Dependencies.

use std::fmt;
use std::str::FromStr;

/// Universal POS (UPOS) tag.
/// The 17 part-of-speech categories defined by Universal Dependencies, in the
/// order of their names.
/// <https://universaldependencies.org/u/pos/>
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Upos {
    /// Adjective
    ADJ,
    /// Adposition
    ADP,
    /// Adverb
    ADV,
    /// Auxiliary
    AUX,
    /// Coordinating conjunction
    CCONJ,
    /// Determiner
    DET,
    /// Interjection
    INTJ,
    /// Noun
    NOUN,
    /// Numeral
    NUM,
    /// Particle
    PART,
    /// Pronoun
    PRON,
    /// Proper noun
    PROPN,
    /// Punctuation
    PUNCT,
    /// Subordinating conjunction
    SCONJ,
    /// Symbol
    SYM,
    /// Verb
    VERB,
    /// Other
    X,
}

impl Upos {
    /// All UPOS tags.
    pub const ALL: [Upos; 17] = [
        Upos::ADJ,
        Upos::ADP,
        Upos::ADV,
        Upos::AUX,
        Upos::CCONJ,
        Upos::DET,
        Upos::INTJ,
        Upos::NOUN,
        Upos::NUM,
        Upos::PART,
        Upos::PRON,
        Upos::PROPN,
        Upos::PUNCT,
        Upos::SCONJ,
        Upos::SYM,
        Upos::VERB,
        Upos::X,
    ];
}

impl fmt::Display for Upos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Upos::ADJ => "ADJ",
            Upos::ADP => "ADP",
            Upos::ADV => "ADV",
            Upos::AUX => "AUX",
            Upos::CCONJ => "CCONJ",
            Upos::DET => "DET",
            Upos::INTJ => "INTJ",
            Upos::NOUN => "NOUN",
            Upos::NUM => "NUM",
            Upos::PART => "PART",
            Upos::PRON => "PRON",
            Upos::PROPN => "PROPN",
            Upos::PUNCT => "PUNCT",
            Upos::SCONJ => "SCONJ",
            Upos::SYM => "SYM",
            Upos::VERB => "VERB",
            Upos::X => "X",
        };
        f.write_str(s)
    }
}

/// Error returned when parsing a [`Upos`] tag from a string fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Unknown UPOS tag: '{input}'")]
pub struct ParseUposError {
    input: String,
}

impl ParseUposError {
    /// Returns the string that failed to parse.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }
}

impl FromStr for Upos {
    type Err = ParseUposError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ADJ" => Ok(Upos::ADJ),
            "ADP" => Ok(Upos::ADP),
            "ADV" => Ok(Upos::ADV),
            "AUX" => Ok(Upos::AUX),
            "CCONJ" => Ok(Upos::CCONJ),
            "DET" => Ok(Upos::DET),
            "INTJ" => Ok(Upos::INTJ),
            "NOUN" => Ok(Upos::NOUN),
            "NUM" => Ok(Upos::NUM),
            "PART" => Ok(Upos::PART),
            "PRON" => Ok(Upos::PRON),
            "PROPN" => Ok(Upos::PROPN),
            "PUNCT" => Ok(Upos::PUNCT),
            "SCONJ" => Ok(Upos::SCONJ),
            "SYM" => Ok(Upos::SYM),
            "VERB" => Ok(Upos::VERB),
            "X" => Ok(Upos::X),
            _ => Err(ParseUposError {
                input: s.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upos_display_and_parse() {
        for &pos in &Upos::ALL {
            let s = pos.to_string();
            let parsed: Upos = s.parse().unwrap();
            assert_eq!(parsed, pos);
        }
    }

    #[test]
    fn test_parse_upos_error_message() {
        // #128: message identical to the former String error.
        let err = "FOO".parse::<Upos>().unwrap_err();
        assert_eq!(err.to_string(), "Unknown UPOS tag: 'FOO'");
        assert_eq!(err.input(), "FOO");
    }

    #[test]
    fn test_upos_parse_error() {
        assert!("UNKNOWN".parse::<Upos>().is_err());
        assert!("noun".parse::<Upos>().is_err()); // upper case only
        assert!("".parse::<Upos>().is_err());
    }

    #[test]
    fn test_upos_all() {
        assert_eq!(Upos::ALL.len(), 17);
        // In the order of the names, which a model file has too.
        assert!(Upos::ALL.is_sorted_by(|a, b| a < b && a.to_string() < b.to_string()));
    }
}
