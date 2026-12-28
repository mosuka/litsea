//! The part of a model that decides where words start: one weight per
//! feature, and a bias.

use std::io::Write;

use crate::error::Result;
use crate::known_words::can_be_known;
use crate::language::Language;
use crate::packed_model::{FeatureParser, is_tag_dependent_feature};

use super::{END, Lines, SECTION_BOUNDARY, SECTION_WORDS, parse_number};

/// The weights of a boundary classifier. A position starts a word if the
/// weights of its features and the bias add up to zero or more.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BoundaryModel {
    /// The weight of each feature, none of them zero, sorted by feature.
    weights: Vec<(String, f64)>,
    bias: f64,
    /// The words of the training corpus that the features `KW1` and `KW2` look
    /// up (`crate::known_words`), sorted. Empty for a language without these
    /// features.
    words: Vec<String>,
}

impl BoundaryModel {
    /// Makes a model of its weights.
    ///
    /// # Arguments
    /// * `weights` - The weight of each feature, in any order, every feature
    ///   once. A feature of weight zero is dropped.
    /// * `bias` - The bias.
    ///
    /// # Returns
    /// The model.
    pub(crate) fn new(mut weights: Vec<(String, f64)>, bias: f64) -> Self {
        weights.retain(|&(_, weight)| weight != 0.0);
        weights.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        BoundaryModel {
            weights,
            bias,
            words: Vec::new(),
        }
    }

    /// Returns the model with the words that `KW1` and `KW2` look up.
    ///
    /// # Arguments
    /// * `words` - The words, each once, in any order. Those that no feature
    ///   looks up ([`can_be_known`]) are left out.
    pub(crate) fn with_words<'a>(mut self, words: impl IntoIterator<Item = &'a str>) -> Self {
        self.words = words
            .into_iter()
            .filter(|word| can_be_known(word))
            .map(str::to_string)
            .collect();
        self.words.sort_unstable();
        self
    }

    /// Returns the words that `KW1` and `KW2` look up, sorted.
    pub(crate) fn words(&self) -> &[String] {
        &self.words
    }

    /// Returns the features and their weights, sorted by feature.
    pub(crate) fn weights(&self) -> impl Iterator<Item = (&str, f64)> + '_ {
        self.weights.iter().map(|(feature, weight)| (feature.as_str(), *weight))
    }

    /// Returns the number of features.
    pub(crate) fn num_features(&self) -> usize {
        self.weights.len()
    }

    /// Returns the bias.
    pub(crate) fn bias(&self) -> f64 {
        self.bias
    }

    /// Returns whether no feature reads the boundaries decided before it.
    pub(crate) fn is_tag_free(&self) -> bool {
        !self.weights().any(|(feature, _)| is_tag_dependent_feature(feature))
    }

    /// Returns the model with its `count` features of the largest absolute
    /// weight. Equal weights are taken in the order of the features. The bias
    /// and the words stay as they are.
    pub(crate) fn pruned(&self, count: usize) -> Self {
        let mut weights: Vec<&(String, f64)> = self.weights.iter().collect();
        weights
            .sort_unstable_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then_with(|| a.0.cmp(&b.0)));
        weights.truncate(count);
        BoundaryModel {
            words: self.words.clone(),
            ..BoundaryModel::new(weights.into_iter().cloned().collect(), self.bias)
        }
    }

    /// Reads the lines of the section, up to the bias.
    ///
    /// # Arguments
    /// * `lines` - The lines after the marker of the section.
    /// * `language` - The language of the model, whose features it can have.
    ///
    /// # Errors
    /// Returns an error that names the line if a line is malformed or out of
    /// order, or its feature is none of the language, and one if there is no
    /// bias.
    pub(super) fn read(lines: &mut Lines<'_>, language: Language) -> Result<Self> {
        let mut parser = FeatureParser::new(language);
        let mut weights: Vec<(String, f64)> = Vec::new();
        while let Some(line) = lines.next() {
            let Some((feature, weight)) = line.split_once('\t') else {
                let bias = parse_number(line).ok_or_else(|| {
                    lines.error(format!("'{line}' is neither a weight nor a bias"))
                })?;
                return Ok(BoundaryModel {
                    weights,
                    bias,
                    words: Vec::new(),
                });
            };
            let weight = parse_number(weight)
                .ok_or_else(|| lines.error(format!("'{weight}' is not a weight")))?;
            if weights.last().is_some_and(|(last, _)| last.as_str() >= feature) {
                return Err(
                    lines.error(format!("the feature '{feature}' is there twice, or out of order"))
                );
            }
            if !parser.is_feature(feature) {
                return Err(lines.unknown_feature(feature, language));
            }
            if weight != 0.0 {
                weights.push((feature.to_string(), weight));
            }
        }
        Err(lines.truncated(SECTION_BOUNDARY, "bias"))
    }

    /// Writes the lines of the section, those that [`read`](Self::read) reads.
    pub(super) fn write<W: Write>(&self, writer: &mut W) -> Result<()> {
        for (feature, weight) in &self.weights {
            writeln!(writer, "{feature}\t{weight}")?;
        }
        // Adding zero makes a zero of a negative one.
        writeln!(writer, "{}", self.bias + 0.0)?;
        Ok(())
    }
}

/// Reads the section of the words of a segmentation model, and the marker that
/// ends the model.
///
/// # Arguments
/// * `lines` - The lines after the marker of the section.
///
/// # Errors
/// Returns an error that names the line if it is no word that a feature can
/// look up, or out of order, and one if the end of the model is missing.
pub(super) fn read_words<'a>(lines: &mut Lines<'a>) -> Result<Vec<&'a str>> {
    let mut words: Vec<&str> = Vec::new();
    while let Some(word) = lines.next() {
        if word == END {
            return Ok(words);
        }
        if !can_be_known(word) {
            return Err(lines.error(format!("'{word}' is not a word of letters and digits")));
        }
        if words.last().is_some_and(|&last| last >= word) {
            return Err(lines.error(format!("the word '{word}' is there twice, or out of order")));
        }
        words.push(word);
    }
    Err(lines.truncated(SECTION_WORDS, END))
}

#[cfg(test)]
impl BoundaryModel {
    /// Makes a model of the lines of its section, in any order and with any
    /// features, for the tests.
    pub(crate) fn from_text(text: &str) -> Self {
        let mut weights = Vec::new();
        let mut bias = None;
        for line in text.lines() {
            match line.split_once('\t') {
                Some((feature, weight)) => {
                    weights.push((feature.to_string(), weight.parse().expect("a weight")));
                }
                None => assert!(bias.replace(line.parse().expect("a bias")).is_none()),
            }
        }
        BoundaryModel::new(weights, bias.expect("no bias"))
    }

    /// Returns the weight of a feature, zero if the model does not have it.
    pub(crate) fn weight(&self, feature: &str) -> f64 {
        self.weights
            .binary_search_by(|(known, _)| known.as_str().cmp(feature))
            .map_or(0.0, |index| self.weights[index].1)
    }
}
