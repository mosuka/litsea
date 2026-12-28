//! The part of a POS model that gives a word its tag: the tags each word of
//! the training corpus had, and a classifier for the other words and for
//! those with several tags.

use std::cmp::Reverse;
use std::io::Write;

use crate::error::{LitseaError, Result};
use crate::language::Language;
use crate::upos::Upos;
use crate::word_features::parse_word_feature;

use super::{END, Lines, SECTION_LEXICON, SECTION_TAGGER, parse_number};

/// The tags of one word with how often it had them in the training corpus,
/// most frequent first; equally frequent ones by name.
pub(crate) type LexiconEntry = Vec<(Upos, u32)>;

/// The tagger of a POS model.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TaggerModel {
    /// The tags the classifier knows, sorted by name; at least one. Of the
    /// tags with the highest score, the first wins.
    tags: Vec<Upos>,
    /// The features with a weight other than zero for some tag, sorted.
    features: Vec<String>,
    /// For each feature its weights, one per tag.
    weights: Vec<f64>,
    /// The words and their tags, sorted by word.
    lexicon: Vec<(String, LexiconEntry)>,
    /// A word whose most frequent tag has at least this share of its
    /// occurrences gets that tag without the classifier. In `(0.5, 1.0]`.
    dominance: f64,
}

impl TaggerModel {
    /// Makes a tagger of its parts, which can be in any order.
    ///
    /// # Arguments
    /// * `tags` - The tags the classifier knows, sorted by name.
    /// * `rows` - Each feature once, with one weight per tag.
    /// * `lexicon` - Each word once, with its tags.
    /// * `dominance` - The share, in `(0.5, 1.0]`.
    pub(crate) fn new<'a>(
        tags: Vec<Upos>,
        rows: impl Iterator<Item = (&'a str, &'a [f64])>,
        lexicon: impl IntoIterator<Item = (String, LexiconEntry)>,
        dominance: f64,
    ) -> Self {
        debug_assert!(!tags.is_empty());
        let mut rows: Vec<(&str, &[f64])> = rows
            .filter(|(_, weights)| weights.iter().any(|&weight| weight != 0.0))
            .collect();
        rows.sort_unstable_by_key(|&(feature, _)| feature);
        let mut lexicon: Vec<(String, LexiconEntry)> = lexicon.into_iter().collect();
        lexicon.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        for (_, entry) in &mut lexicon {
            sort_lexicon_entry(entry);
        }
        TaggerModel {
            features: rows.iter().map(|(feature, _)| (*feature).to_string()).collect(),
            weights: rows.iter().flat_map(|(_, weights)| weights.iter().copied()).collect(),
            tags,
            lexicon,
            dominance,
        }
    }

    /// Returns the tags the classifier knows, sorted by name.
    pub(crate) fn tags(&self) -> &[Upos] {
        &self.tags
    }

    /// Returns the features, sorted, with their weights, one per tag.
    pub(crate) fn weights(&self) -> impl Iterator<Item = (&str, &[f64])> + '_ {
        self.features
            .iter()
            .map(String::as_str)
            .zip(self.weights.chunks_exact(self.tags.len()))
    }

    /// Returns the number of features.
    pub(crate) fn num_features(&self) -> usize {
        self.features.len()
    }

    /// Returns the words, sorted, with their tags.
    pub(crate) fn lexicon(&self) -> &[(String, LexiconEntry)] {
        &self.lexicon
    }

    /// Returns the words of the lexicon, sorted.
    pub(crate) fn words(&self) -> impl Iterator<Item = &str> + '_ {
        self.lexicon.iter().map(|(word, _)| word.as_str())
    }

    /// Returns the share of its occurrences that the most frequent tag of a
    /// word needs for the word to get it without the classifier.
    pub(crate) fn dominance(&self) -> f64 {
        self.dominance
    }

    /// Reads the sections of the tagger, with their markers and the one that
    /// ends the model.
    ///
    /// # Arguments
    /// * `lines` - The lines after the boundary section.
    /// * `language` - The language of the model, whose features it can have.
    /// * `tags` - The tags the header names.
    /// * `dominance` - The share the header names.
    ///
    /// # Errors
    /// Returns an error that names the line if a line is malformed or out of
    /// order, or its feature is none of the language, and one if a section or
    /// the end of the model is missing.
    pub(super) fn read(
        lines: &mut Lines<'_>,
        language: Language,
        tags: Vec<Upos>,
        dominance: f64,
    ) -> Result<Self> {
        lines.expect(SECTION_LEXICON)?;
        let lexicon = read_lexicon(lines)?;

        let mut features: Vec<String> = Vec::new();
        let mut weights: Vec<f64> = Vec::new();
        // Where the last weight is.
        let mut last_column = 0;
        while let Some(line) = lines.next() {
            if line == END {
                return Ok(TaggerModel {
                    tags,
                    features,
                    weights,
                    lexicon,
                    dominance,
                });
            }
            let mut fields = line.split('\t');
            let (Some(feature), Some(tag), Some(weight), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(lines.error(format!("'{line}' is not a feature, a tag and a weight")));
            };
            let column = tag
                .parse()
                .ok()
                .and_then(|tag| tags.iter().position(|&known| known == tag))
                .ok_or_else(|| lines.error(format!("the header does not name the tag '{tag}'")))?;
            let weight = parse_number(weight)
                .ok_or_else(|| lines.error(format!("'{weight}' is not a weight")))?;
            let last = features.last().map(String::as_str);
            let is_new = last != Some(feature);
            if Some(feature) < last || (!is_new && column <= last_column) {
                return Err(lines.error(format!(
                    "the feature '{feature}' is there twice for {tag}, or out of order"
                )));
            }
            if is_new {
                if parse_word_feature(language, feature).is_none() {
                    return Err(lines.unknown_feature(feature, language));
                }
                features.push(feature.to_string());
                weights.resize(features.len() * tags.len(), 0.0);
            }
            let row = weights.len() - tags.len();
            weights[row + column] = weight;
            last_column = column;
        }
        Err(lines.truncated(SECTION_TAGGER, END))
    }

    /// Writes the sections that [`read`](Self::read) reads, but not the end.
    pub(super) fn write<W: Write>(&self, writer: &mut W) -> Result<()> {
        writeln!(writer, "{SECTION_LEXICON}")?;
        for (word, entry) in &self.lexicon {
            write!(writer, "{word}")?;
            for (index, (tag, count)) in entry.iter().enumerate() {
                write!(writer, "{}{tag}:{count}", if index == 0 { '\t' } else { ',' })?;
            }
            writeln!(writer)?;
        }
        writeln!(writer, "{SECTION_TAGGER}")?;
        for (feature, weights) in self.weights() {
            for (tag, &weight) in self.tags.iter().zip(weights) {
                if weight != 0.0 {
                    writeln!(writer, "{feature}\t{tag}\t{weight}")?;
                }
            }
        }
        Ok(())
    }
}

/// Reads the lexicon, and the marker of the section after it.
fn read_lexicon(lines: &mut Lines<'_>) -> Result<Vec<(String, LexiconEntry)>> {
    let mut lexicon: Vec<(String, LexiconEntry)> = Vec::new();
    while let Some(line) = lines.next() {
        if line == SECTION_TAGGER {
            return Ok(lexicon);
        }
        let (word, tags) = line
            .split_once('\t')
            .filter(|(word, _)| !word.is_empty())
            .ok_or_else(|| lines.error(format!("'{line}' is not a word and its tags")))?;
        if lexicon.last().is_some_and(|(last, _)| last.as_str() >= word) {
            return Err(lines.error(format!("the word '{word}' is there twice, or out of order")));
        }
        let mut entry = LexiconEntry::new();
        for item in tags.split(',') {
            let (tag, count) = item
                .split_once(':')
                .and_then(|(tag, count)| Some((tag.parse().ok()?, count.parse().ok()?)))
                .filter(|&(tag, count)| count > 0 && entry.iter().all(|&(known, _)| known != tag))
                .ok_or_else(|| {
                    lines.error(format!("'{item}' is not a new UPOS tag and how often it occurs"))
                })?;
            entry.push((tag, count));
        }
        sort_lexicon_entry(&mut entry);
        lexicon.push((word.to_string(), entry));
    }
    Err(lines.truncated(SECTION_LEXICON, SECTION_TAGGER))
}

/// Checks a dominance threshold.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] if it is not in `(0.5, 1.0]`.
pub(crate) fn check_dominance(dominance: f64) -> Result<()> {
    if !(dominance > 0.5 && dominance <= 1.0) {
        return Err(LitseaError::InvalidInput(format!(
            "dominance must be in (0.5, 1.0], got {dominance}"
        )));
    }
    Ok(())
}

/// Sorts the tags of a word: most frequent first, equally frequent ones by
/// name.
fn sort_lexicon_entry(entry: &mut LexiconEntry) {
    entry.sort_unstable_by_key(|&(tag, count)| (Reverse(count), tag));
}
