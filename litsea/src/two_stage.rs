//! Two-stage model container and file format (`litsea-two-stage v<N>`).
//!
//! A two-stage model performs word segmentation with a binary boundary
//! classifier (stage 1, an [`AdaBoost`]-format scalar-weight model) and then
//! assigns a POS tag to each word (stage 2) using a lexicon of candidate
//! tags plus a global multiclass [`AveragedPerceptron`] over word-level
//! features. This module defines the on-disk container that bundles the
//! three parts into a single file, and the [`TwoStageLearner`] type that
//! holds them in memory. The runtime that consumes the learner lives in the
//! segmenter (see issue #147 for the architecture).
//!
//! # File format
//!
//! A plain-text file with a magic first line and marker-delimited sections
//! in a fixed order:
//!
//! ```text
//! litsea-two-stage v<N>
//! [params]                    <- optional
//! dominance\t0.99
//! [stage1]
//! <AdaBoost model format: optional "litsea-segmentation v<N>" line,
//!  "feature\tweight" lines + one bias line>
//! [lexicon]
//! <surface>\t<TAG>:<count>[,<TAG>:<count>...]
//! [stage2]
//! <averaged-perceptron model format: class count, class names, weights>
//! ```
//!
//! - The magic line's `<N>` is the model format version the `[stage1]`
//!   section needs (issue #336): 3 when stage 1 has `QW*` (character
//!   4-gram, issue #343) features, else 2 when it has `TW*` (character
//!   trigram) features, else 1. It equals the version line the section
//!   carries, which [`AdaBoost`] writes only for versions above 1. Readers
//!   accept versions up to the newest this litsea knows and reject a
//!   `[stage1]` section that needs a newer version than the magic line
//!   declares. litsea 0.16.0 and earlier read only `v1`, so they refuse a
//!   `v2` or `v3` file as an unsupported version instead of dropping its
//!   n-grams; engines that read up to `v2` refuse a `v3` file the same way.
//! - The `[stage1]` and `[stage2]` sections embed the existing model
//!   formats verbatim and are parsed by the existing loaders.
//! - Lexicon lines map a word surface to the UPOS tags observed for it in
//!   the training corpus with their occurrence counts, most frequent first
//!   (ties broken by tag name). Surfaces may contain any character except
//!   tab and newline and are not trimmed, so whitespace tokens (e.g. the
//!   Korean space token) stay representable.
//! - `dominance` is the classifier-skip threshold: at inference time a
//!   known surface whose most frequent tag covers at least this fraction of
//!   its training occurrences is tagged without invoking the stage-2
//!   classifier. It defaults to [`DEFAULT_DOMINANCE`] when the `[params]`
//!   section is absent.
//!
//! Section markers cannot collide with content lines: every weight and
//! lexicon line contains a tab, and the only content lines without one are
//! the AdaBoost version line (`litsea-segmentation v<N>`), the AdaBoost
//! bias (numeric), the perceptron class count (numeric), and the perceptron
//! class names (validated to be UPOS tags).
//!
//! The first line of the existing AdaBoost and averaged-perceptron formats
//! can never equal the magic line (it is an AdaBoost version line, a
//! weight/bias line, or a class count), so the format is purely additive:
//! old files keep loading with their loaders, and those loaders reject
//! two-stage files with `InvalidData`.

use std::fmt;
use std::fs::File;
use std::io::{BufRead, Write};
use std::path::Path;
// Only `two_stage_paths` needs it, and that is compiled out on wasm32.
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use std::str::FromStr;

use rustc_hash::FxHashMap;

use crate::adaboost::{AdaBoost, VERSION_LINE_NAME};
use crate::error::{LitseaError, Result};
use crate::packed_model::MAX_FORMAT_VERSION;
use crate::perceptron::AveragedPerceptron;
use crate::upos::Upos;

/// Magic first line of a version-1 two-stage model, the version every
/// engine up to 0.16.0 reads.
#[cfg(test)]
const MAGIC: &str = "litsea-two-stage v1";
/// Prefix shared by all (current and future) two-stage magic lines, which
/// are `litsea-two-stage v<N>`. The version is the one the `[stage1]`
/// section needs ([`AdaBoost`]'s format version, issue #336): a model whose
/// stage 1 has `TW*` features is version 2, and one with `QW*` features
/// version 3 (issue #343), which older engines refuse as an unsupported
/// version.
const MAGIC_PREFIX: &str = "litsea-two-stage ";

/// Parses a magic line's version, `litsea-two-stage v<N>` with `N >= 1`.
/// Returns `None` for any other line.
fn parse_magic(line: &str) -> Option<u32> {
    let version = line.strip_prefix(MAGIC_PREFIX)?.strip_prefix('v')?;
    // Digits only: `u32::from_str` would also take a leading `+`.
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    version.parse::<u32>().ok().filter(|&v| v >= 1)
}
/// Marker line opening the optional parameter section.
const SECTION_PARAMS: &str = "[params]";
/// Marker line opening the embedded stage-1 (AdaBoost) section.
const SECTION_STAGE1: &str = "[stage1]";
/// Marker line opening the lexicon section.
const SECTION_LEXICON: &str = "[lexicon]";
/// Marker line opening the embedded stage-2 (averaged perceptron) section.
const SECTION_STAGE2: &str = "[stage2]";

/// Default classifier-skip dominance threshold, used when a model file has
/// no `[params]` section. The value comes from the #147 prototype sweep,
/// where 0.99 reduced classifier invocations by ~20% at a -0.02pt tagged-F1
/// cost.
///
/// Caveat: this finding is from the original prototype sweep (10 training
/// epochs) and has not been re-validated against the bundled models (50
/// epochs); it is kept as the default because no re-sweep has suggested a
/// better value, not because the specific percentages above still hold.
pub const DEFAULT_DOMINANCE: f64 = 0.99;

/// The kind of model stored in a litsea model file, detected from its
/// content. Used to give a wrong-kind file a precise error message (e.g.
/// [`TwoStageLearner::load_model_from_reader`] rejecting a standalone
/// perceptron file).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    /// AdaBoost-format word-segmentation model (`feature\tweight` lines +
    /// bias). Names the on-disk *format*, not necessarily the training
    /// algorithm: the bundled segmentation models (issue #165) and a
    /// two-stage model's embedded stage-1 boundary classifier are both
    /// trained as a 2-class Averaged Perceptron and losslessly collapsed
    /// into this same format.
    AdaBoost,
    /// Standalone Averaged Perceptron model (class-count header): the
    /// output of `PerceptronTrainer` and the payload format of a
    /// two-stage model's `[stage2]` section. Not loadable as a POS model —
    /// this was the removed joint POS model format.
    AveragedPerceptron,
    /// Two-stage model (`litsea-two-stage` magic line).
    TwoStage,
}

impl ModelKind {
    /// Detects the model kind from file content by inspecting the first
    /// line: a `litsea-two-stage` magic line means [`ModelKind::TwoStage`],
    /// a bare integer (the class-count header) means
    /// [`ModelKind::AveragedPerceptron`], and anything else (including the
    /// `litsea-segmentation` version line) is assumed to be
    /// [`ModelKind::AdaBoost`].
    ///
    /// Detection is a dispatch heuristic, not a validation: the matching
    /// loader still fully validates the content and reports malformed files
    /// as `InvalidData`.
    ///
    /// # Arguments
    /// * `content` - The model file content (or at least its first line).
    ///
    /// # Returns
    /// The detected [`ModelKind`].
    #[must_use]
    pub fn detect(content: &str) -> Self {
        let first = content.lines().next().unwrap_or("");
        if first.starts_with(MAGIC_PREFIX) {
            ModelKind::TwoStage
        } else if first.starts_with(VERSION_LINE_NAME) {
            ModelKind::AdaBoost
        } else if first.trim().parse::<usize>().is_ok() {
            ModelKind::AveragedPerceptron
        } else {
            ModelKind::AdaBoost
        }
    }
}

/// Lexicon entry type: the UPOS tags observed for one surface, with their
/// training-corpus occurrence counts, sorted most-frequent-first (ties
/// broken by tag name).
pub(crate) type LexiconEntry = Vec<(Upos, u32)>;

/// Derives the three two-stage training-file paths from a common prefix:
/// `{prefix}.stage1`, `{prefix}.stage2`, `{prefix}.lexicon`. Shared by
/// [`crate::extractor::Extractor::extract_two_stage`] (which writes them)
/// and [`crate::trainer::TwoStageTrainer::new`] (which reads them).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn two_stage_paths(prefix: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let base = prefix.display();
    (
        PathBuf::from(format!("{}.stage1", base)),
        PathBuf::from(format!("{}.stage2", base)),
        PathBuf::from(format!("{}.lexicon", base)),
    )
}

/// Writes lexicon lines in the model's `[lexicon]` section format
/// (`surface\tTAG:count[,TAG:count...]`), surfaces sorted for
/// deterministic output. Shared by the model writer and the two-stage
/// feature extractor (whose `.lexicon` file uses the same format).
pub(crate) fn write_lexicon<W: Write>(
    lexicon: &FxHashMap<String, LexiconEntry>,
    writer: &mut W,
) -> Result<()> {
    let mut surfaces: Vec<&String> = lexicon.keys().collect();
    surfaces.sort_unstable();
    for surface in surfaces {
        let tags = lexicon[surface]
            .iter()
            .map(|(tag, count)| format!("{}:{}", tag, count))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(writer, "{}\t{}", surface, tags)?;
    }
    Ok(())
}

/// A two-stage segmentation + POS-tagging model: a stage-1 boundary
/// classifier, a candidate-tag lexicon, and a stage-2 word-level tagger.
///
/// This type owns the model data and its (de)serialization. It follows the
/// same API conventions as [`AdaBoost`] and [`AveragedPerceptron`]:
/// construct with [`new`](Self::new) (or [`from_parts`](Self::from_parts))
/// and fill it with [`load_model`](Self::load_model) /
/// [`load_model_from_path`](Self::load_model_from_path) /
/// [`load_model_from_reader`](Self::load_model_from_reader).
#[derive(Debug)]
pub struct TwoStageLearner {
    /// Stage-1 binary boundary classifier (scalar weights, AdaBoost format).
    stage1: AdaBoost,
    /// Stage-2 global multiclass tagger over word-level features.
    stage2: AveragedPerceptron,
    /// Word surface -> candidate tags with counts, most frequent first.
    lexicon: FxHashMap<String, LexiconEntry>,
    /// Classifier-skip dominance threshold, in `(0.5, 1.0]`.
    dominance: f64,
}

impl Default for TwoStageLearner {
    fn default() -> Self {
        Self::new()
    }
}

impl TwoStageLearner {
    /// Creates an empty learner with the default dominance threshold.
    ///
    /// An empty learner cannot be saved (both embedded sections reject
    /// empty models); fill it with a `load_model*` call or build a
    /// populated one with [`from_parts`](Self::from_parts).
    ///
    /// # Returns
    /// A new empty [`TwoStageLearner`].
    #[must_use]
    pub fn new() -> Self {
        TwoStageLearner {
            stage1: AdaBoost::default(),
            stage2: AveragedPerceptron::new(),
            lexicon: FxHashMap::default(),
            dominance: DEFAULT_DOMINANCE,
        }
    }

    /// Builds a learner from its three parts and a dominance threshold,
    /// validating the combination.
    ///
    /// Lexicon entries are normalized to the canonical order (count
    /// descending, ties by tag name ascending); they do not need to arrive
    /// sorted.
    ///
    /// # Arguments
    /// * `stage1` - The stage-1 boundary classifier.
    /// * `stage2` - The stage-2 tagger; every registered class name must be
    ///   a valid UPOS tag.
    /// * `lexicon` - `(surface, tags)` pairs; surfaces must be non-empty
    ///   and free of tab/newline, tag lists must be non-empty with positive
    ///   counts and no duplicate tag.
    /// * `dominance` - The classifier-skip threshold, in `(0.5, 1.0]`.
    ///
    /// # Returns
    /// The validated learner.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if the dominance threshold is
    /// out of range, the lexicon is empty or violates the rules above, a
    /// duplicate surface is supplied, or a stage-2 class name is not a
    /// UPOS tag.
    pub fn from_parts(
        stage1: AdaBoost,
        stage2: AveragedPerceptron,
        lexicon: impl IntoIterator<Item = (String, LexiconEntry)>,
        dominance: f64,
    ) -> Result<Self> {
        check_dominance(dominance)?;
        for class in stage2.classes() {
            if Upos::from_str(class).is_err() {
                return Err(LitseaError::InvalidInput(format!(
                    "stage-2 class '{}' is not a UPOS tag",
                    class
                )));
            }
        }

        let mut map: FxHashMap<String, LexiconEntry> = FxHashMap::default();
        for (surface, mut entry) in lexicon {
            if surface.is_empty() || surface.contains('\t') || surface.contains('\n') {
                return Err(LitseaError::InvalidInput(format!(
                    "invalid lexicon surface: '{}'",
                    surface.escape_debug()
                )));
            }
            if entry.is_empty() {
                return Err(LitseaError::InvalidInput(format!(
                    "lexicon surface '{}' has no tags",
                    surface
                )));
            }
            for i in 0..entry.len() {
                let (tag, count) = entry[i];
                if count == 0 {
                    return Err(LitseaError::InvalidInput(format!(
                        "lexicon surface '{}' has a zero count for tag {}",
                        surface, tag
                    )));
                }
                if entry[..i].iter().any(|(t, _)| *t == tag) {
                    return Err(LitseaError::InvalidInput(format!(
                        "lexicon surface '{}' lists tag {} twice",
                        surface, tag
                    )));
                }
            }
            sort_lexicon_entry(&mut entry);
            if map.insert(surface.clone(), entry).is_some() {
                return Err(LitseaError::InvalidInput(format!(
                    "duplicate lexicon surface: '{}'",
                    surface
                )));
            }
        }
        if map.is_empty() {
            return Err(LitseaError::InvalidInput("lexicon must not be empty".to_string()));
        }

        Ok(TwoStageLearner {
            stage1,
            stage2,
            lexicon: map,
            dominance,
        })
    }

    /// Decomposes the learner into its parts. Crate-private: used by the
    /// segmenter runtime, which installs stage-1 as its boundary learner
    /// and compiles the rest into packed tagging tables.
    ///
    /// # Returns
    /// `(stage1, stage2, lexicon, dominance)`.
    pub(crate) fn into_parts(
        self,
    ) -> (AdaBoost, AveragedPerceptron, FxHashMap<String, LexiconEntry>, f64) {
        (self.stage1, self.stage2, self.lexicon, self.dominance)
    }

    /// Returns the stage-1 boundary classifier.
    #[must_use]
    pub fn stage1(&self) -> &AdaBoost {
        &self.stage1
    }

    /// Returns the stage-2 word-level tagger.
    #[must_use]
    pub fn stage2(&self) -> &AveragedPerceptron {
        &self.stage2
    }

    /// Returns the classifier-skip dominance threshold, in `(0.5, 1.0]`.
    #[must_use]
    pub fn dominance(&self) -> f64 {
        self.dominance
    }

    /// Returns the number of surfaces in the lexicon.
    #[must_use]
    pub fn lexicon_len(&self) -> usize {
        self.lexicon.len()
    }

    /// Looks up the candidate tags observed for a surface.
    ///
    /// # Arguments
    /// * `surface` - The word surface to look up (exact match, not
    ///   trimmed).
    ///
    /// # Returns
    /// The `(tag, count)` candidates sorted most-frequent-first (ties by
    /// tag name), or `None` if the surface was not seen in training.
    #[must_use]
    pub fn lexicon_entry(&self, surface: &str) -> Option<&[(Upos, u32)]> {
        self.lexicon.get(surface).map(Vec::as_slice)
    }

    /// Saves the model to a file in the `litsea-two-stage v1` format.
    ///
    /// # Arguments
    /// * `path` - The path of the file to write the model to.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if any part is empty (see
    /// [`save_model_to_writer`](Self::save_model_to_writer)), or an I/O
    /// error if the file cannot be created or written.
    pub fn save_model(&self, path: &Path) -> Result<()> {
        let mut file = std::io::BufWriter::new(File::create(path)?);
        self.save_model_to_writer(&mut file)?;
        file.flush()?;
        Ok(())
    }

    /// Writes the model to an arbitrary writer in the `litsea-two-stage v1`
    /// format.
    ///
    /// The output is deterministic: the `[params]` section is always
    /// written, lexicon surfaces are sorted, and the embedded sections use
    /// the deterministic output of the underlying learners. The writer is
    /// not flushed.
    ///
    /// # Arguments
    /// * `writer` - The writer receiving the model text.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if the lexicon is empty or
    /// either embedded learner is empty (their writers reject empty
    /// models), or an I/O error if writing fails.
    pub fn save_model_to_writer<W: Write>(&self, writer: &mut W) -> Result<()> {
        if self.lexicon.is_empty() {
            return Err(LitseaError::InvalidInput("Cannot save an empty model".to_string()));
        }

        writeln!(writer, "{}v{}", MAGIC_PREFIX, self.stage1.required_format_version())?;
        writeln!(writer, "{}", SECTION_PARAMS)?;
        writeln!(writer, "dominance\t{}", self.dominance)?;
        writeln!(writer, "{}", SECTION_STAGE1)?;
        self.stage1.save_model_to_writer(writer)?;
        writeln!(writer, "{}", SECTION_LEXICON)?;
        write_lexicon(&self.lexicon, writer)?;
        writeln!(writer, "{}", SECTION_STAGE2)?;
        self.stage2.save_model_to_writer(writer)?;
        Ok(())
    }

    /// Loads a model from a URI.
    ///
    /// The URI can be a file path, a `file://` path, or an `http(s)://` URL
    /// (the latter requires the `remote_model` feature).
    /// For local files, prefer the synchronous
    /// [`load_model_from_path`](Self::load_model_from_path).
    ///
    /// # Arguments
    /// * `uri` - The URI of the model to load.
    ///
    /// # Errors
    /// Returns an error if the model bytes cannot be fetched from the URI
    /// or the content is malformed (see
    /// [`load_model_from_reader`](Self::load_model_from_reader)).
    pub async fn load_model(&mut self, uri: &str) -> Result<()> {
        let bytes = crate::model_io::read_model_bytes(uri).await?;
        self.load_model_from_reader(bytes.as_slice())
    }

    /// Loads a model from a local file path (synchronous).
    ///
    /// # Arguments
    /// * `path` - The path of the model file to load.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be opened, or a parse error
    /// if the content is malformed (see
    /// [`load_model_from_reader`](Self::load_model_from_reader)).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_model_from_path(&mut self, path: &Path) -> Result<()> {
        let file = File::open(path)?;
        self.load_model_from_reader(std::io::BufReader::new(file))
    }

    /// Loads a model from a buffered reader (synchronous).
    ///
    /// The learner is not modified on error.
    ///
    /// # Arguments
    /// * `reader` - The buffered reader providing the model content (the
    ///   format written by [`save_model`](Self::save_model)).
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if the magic line is missing or
    /// names an unsupported version, sections are missing, duplicated, out
    /// of order, or malformed (including the embedded stage-1/stage-2
    /// content, reported with the section name), the lexicon is empty or
    /// violates the format, or a parameter is unknown or out of range.
    /// I/O errors from the reader are also propagated.
    pub fn load_model_from_reader<R: BufRead>(&mut self, reader: R) -> Result<()> {
        /// The section currently being collected.
        #[derive(PartialEq, Clone, Copy)]
        enum Section {
            Start,
            Params,
            Stage1,
            Lexicon,
            Stage2,
        }

        let mut lines = reader.lines();
        let first = lines
            .next()
            .ok_or_else(|| LitseaError::InvalidData("Empty model file".to_string()))??;
        let Some(version) = parse_magic(&first).filter(|&v| v <= MAX_FORMAT_VERSION) else {
            if first.starts_with(MAGIC_PREFIX) {
                return Err(LitseaError::InvalidData(format!(
                    "unsupported two-stage model version: '{}' (this litsea reads up to v{})",
                    first, MAX_FORMAT_VERSION
                )));
            }
            // A bare-integer first line is the class-count header of a
            // standalone Averaged Perceptron file — the removed joint POS
            // model format (`ModelKind::AveragedPerceptron`).
            if first.trim().parse::<usize>().is_ok() {
                return Err(LitseaError::InvalidData(
                    "this file is a joint POS (Averaged Perceptron) model; joint POS models \
                     are no longer supported — retrain with `litsea train --pos`"
                        .to_string(),
                ));
            }
            return Err(LitseaError::InvalidData(format!(
                "missing '{}v<N>' magic line (found '{}')",
                MAGIC_PREFIX, first
            )));
        };

        let mut section = Section::Start;
        let mut params_lines: Vec<String> = Vec::new();
        let mut stage1_lines: Vec<String> = Vec::new();
        let mut lexicon_lines: Vec<String> = Vec::new();
        let mut stage2_lines: Vec<String> = Vec::new();
        for line in lines {
            let line = line?;
            match line.as_str() {
                SECTION_PARAMS if section == Section::Start => section = Section::Params,
                SECTION_STAGE1 if matches!(section, Section::Start | Section::Params) => {
                    section = Section::Stage1;
                }
                SECTION_LEXICON if section == Section::Stage1 => section = Section::Lexicon,
                SECTION_STAGE2 if section == Section::Lexicon => section = Section::Stage2,
                SECTION_PARAMS | SECTION_STAGE1 | SECTION_LEXICON | SECTION_STAGE2 => {
                    return Err(LitseaError::InvalidData(format!(
                        "section marker '{}' is duplicated or out of order",
                        line
                    )));
                }
                _ => match section {
                    Section::Start => {
                        return Err(LitseaError::InvalidData(format!(
                            "expected '{}' or '{}' after the magic line, found '{}'",
                            SECTION_PARAMS, SECTION_STAGE1, line
                        )));
                    }
                    Section::Params => params_lines.push(line),
                    Section::Stage1 => stage1_lines.push(line),
                    Section::Lexicon => lexicon_lines.push(line),
                    Section::Stage2 => stage2_lines.push(line),
                },
            }
        }
        if section != Section::Stage2 {
            return Err(LitseaError::InvalidData(
                "missing section: the file must contain [stage1], [lexicon] and [stage2]"
                    .to_string(),
            ));
        }

        let dominance = parse_params(&params_lines)?;
        let mut stage1 = AdaBoost::default();
        stage1
            .load_model_from_reader(stage1_lines.join("\n").as_bytes())
            .map_err(|e| in_section(SECTION_STAGE1, e))?;
        // The magic declares what an engine needs to read the whole file;
        // a stage 1 that needs more would be misread by an engine that
        // trusts the magic.
        let stage1_version = stage1.required_format_version();
        if stage1_version > version {
            return Err(LitseaError::InvalidData(format!(
                "{} section needs model format v{}, but the magic line declares v{}",
                SECTION_STAGE1, stage1_version, version
            )));
        }
        let lexicon = parse_lexicon(&lexicon_lines)?;
        let mut stage2 = AveragedPerceptron::new();
        stage2
            .load_model_from_reader(stage2_lines.join("\n").as_bytes())
            .map_err(|e| in_section(SECTION_STAGE2, e))?;
        for class in stage2.classes() {
            if Upos::from_str(class).is_err() {
                return Err(LitseaError::InvalidData(format!(
                    "{} section: class '{}' is not a UPOS tag",
                    SECTION_STAGE2, class
                )));
            }
        }

        self.stage1 = stage1;
        self.stage2 = stage2;
        self.lexicon = lexicon;
        self.dominance = dominance;
        Ok(())
    }
}

/// Checks a dominance threshold.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] if it is not in `(0.5, 1.0]`.
pub(crate) fn check_dominance(dominance: f64) -> Result<()> {
    if !(dominance > 0.5 && dominance <= 1.0) {
        return Err(LitseaError::InvalidInput(format!(
            "dominance must be in (0.5, 1.0], got {}",
            dominance
        )));
    }
    Ok(())
}

/// Sorts a lexicon entry into the canonical order: count descending, ties
/// by tag name ascending. Shared by the model loader/builder and the
/// two-stage feature extractor.
pub(crate) fn sort_lexicon_entry(entry: &mut LexiconEntry) {
    entry.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_string().cmp(&b.0.to_string())));
}

/// Prefixes an `InvalidData` message with the section it occurred in; other
/// error kinds (I/O) pass through unchanged.
fn in_section(section: &str, e: LitseaError) -> LitseaError {
    match e {
        LitseaError::InvalidData(msg) => {
            LitseaError::InvalidData(format!("{} section: {}", section, msg))
        }
        other => other,
    }
}

/// Parses the `[params]` section lines and returns the dominance threshold
/// (the default when the section carries no `dominance` line).
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] on an unknown key, a duplicate
/// `dominance` line, or a value that is unparsable or outside `(0.5, 1.0]`.
fn parse_params(lines: &[String]) -> Result<f64> {
    let mut dominance: Option<f64> = None;
    for line in lines {
        let Some((key, value)) = line.split_once('\t') else {
            return Err(LitseaError::InvalidData(format!(
                "{} section: invalid line '{}' (expected 'key\\tvalue')",
                SECTION_PARAMS, line
            )));
        };
        match key {
            "dominance" => {
                if dominance.is_some() {
                    return Err(LitseaError::InvalidData(format!(
                        "{} section: duplicate 'dominance'",
                        SECTION_PARAMS
                    )));
                }
                let v: f64 = value.parse().map_err(|e| {
                    LitseaError::InvalidData(format!(
                        "{} section: invalid dominance '{}': {}",
                        SECTION_PARAMS, value, e
                    ))
                })?;
                if !(v > 0.5 && v <= 1.0) {
                    return Err(LitseaError::InvalidData(format!(
                        "{} section: dominance must be in (0.5, 1.0], got {}",
                        SECTION_PARAMS, value
                    )));
                }
                dominance = Some(v);
            }
            _ => {
                return Err(LitseaError::InvalidData(format!(
                    "{} section: unknown parameter '{}'",
                    SECTION_PARAMS, key
                )));
            }
        }
    }
    Ok(dominance.unwrap_or(DEFAULT_DOMINANCE))
}

/// Parses the `[lexicon]` section lines into the in-memory lexicon,
/// normalizing each entry to the canonical order.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] on a line without a tab, an empty
/// surface, a malformed `TAG:count` element, an unknown tag, a zero count,
/// a duplicate tag within a line, a duplicate surface, or an empty section.
pub(crate) fn parse_lexicon(lines: &[String]) -> Result<FxHashMap<String, LexiconEntry>> {
    let mut lexicon: FxHashMap<String, LexiconEntry> = FxHashMap::default();
    for line in lines {
        let Some((surface, tags_str)) = line.split_once('\t') else {
            return Err(LitseaError::InvalidData(format!(
                "{} section: invalid line '{}' (expected 'surface\\ttags')",
                SECTION_LEXICON, line
            )));
        };
        if surface.is_empty() {
            return Err(LitseaError::InvalidData(format!(
                "{} section: empty surface in line '{}'",
                SECTION_LEXICON, line
            )));
        }
        if tags_str.contains('\t') {
            return Err(LitseaError::InvalidData(format!(
                "{} section: unexpected tab in tag list '{}'",
                SECTION_LEXICON, tags_str
            )));
        }
        let mut entry: LexiconEntry = Vec::new();
        for part in tags_str.split(',') {
            let Some((tag_str, count_str)) = part.split_once(':') else {
                return Err(LitseaError::InvalidData(format!(
                    "{} section: invalid tag element '{}' (expected 'TAG:count')",
                    SECTION_LEXICON, part
                )));
            };
            let tag = Upos::from_str(tag_str).map_err(|e| {
                LitseaError::InvalidData(format!("{} section: {}", SECTION_LEXICON, e))
            })?;
            let count: u32 = count_str.parse().map_err(|e| {
                LitseaError::InvalidData(format!(
                    "{} section: invalid count '{}': {}",
                    SECTION_LEXICON, count_str, e
                ))
            })?;
            if count == 0 {
                return Err(LitseaError::InvalidData(format!(
                    "{} section: zero count for tag {} of surface '{}'",
                    SECTION_LEXICON, tag, surface
                )));
            }
            if entry.iter().any(|(t, _)| *t == tag) {
                return Err(LitseaError::InvalidData(format!(
                    "{} section: surface '{}' lists tag {} twice",
                    SECTION_LEXICON, surface, tag
                )));
            }
            entry.push((tag, count));
        }
        sort_lexicon_entry(&mut entry);
        if lexicon.insert(surface.to_string(), entry).is_some() {
            return Err(LitseaError::InvalidData(format!(
                "{} section: duplicate surface '{}'",
                SECTION_LEXICON, surface
            )));
        }
    }
    if lexicon.is_empty() {
        return Err(LitseaError::InvalidData(format!(
            "{} section: the lexicon must not be empty",
            SECTION_LEXICON
        )));
    }
    Ok(lexicon)
}

/// Error returned when a string is not a valid two-stage feature-set name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid two-stage feature set: '{input}' (expected full, balanced, or fast)")]
pub struct ParseTwoStageFeatureSetError {
    /// The rejected input string.
    input: String,
}

/// The stage-2 word-feature template set used when extracting two-stage
/// training features (issue #147, ablation results in the Phase 0/1
/// report).
///
/// The packed runtime adapts automatically: templates absent from a model
/// cost nothing at inference, so the set chosen at extraction time decides
/// the model's speed/quality point:
///
/// | set | ja tagged F1 | relative throughput |
/// |-----|--------------|---------------------|
/// | `Full` | 93.41 | 1.0x |
/// | `Balanced` | 92.92 | ~1.5x |
/// | `Fast` (default) | 92.71 | ~1.7x |
///
/// Caveat: this table reflects the original #167 prototype sweep (10
/// training epochs), not the bundled models (50 epochs) — for example the
/// bundled `japanese_pos.model` uses `Fast` and reaches 93.20%
/// tagged F1, not the 92.71% above. The rows are still useful for the
/// *relative* full/balanced/fast comparison; for current, per-model
/// figures see `docs/src/algorithm/two-stage-tagging.md`.
///
/// Segmentation quality is identical across sets (it is decided by
/// stage 1).
///
/// Marked `#[non_exhaustive]`: new feature sets may be added, so external
/// `match` expressions must carry a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TwoStageFeatureSet {
    /// Every word template (quality-leaning).
    Full,
    /// The `Fast` templates plus first/last char identity and the word
    /// type string.
    Balanced,
    /// The minimal measured set: surface, word length, first/last char
    /// type, adjacent context char + type, 2-char prefix/suffix.
    #[default]
    Fast,
}

impl fmt::Display for TwoStageFeatureSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TwoStageFeatureSet::Full => write!(f, "full"),
            TwoStageFeatureSet::Balanced => write!(f, "balanced"),
            TwoStageFeatureSet::Fast => write!(f, "fast"),
        }
    }
}

impl FromStr for TwoStageFeatureSet {
    type Err = ParseTwoStageFeatureSetError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "full" => Ok(TwoStageFeatureSet::Full),
            "balanced" => Ok(TwoStageFeatureSet::Balanced),
            "fast" => Ok(TwoStageFeatureSet::Fast),
            _ => Err(ParseTwoStageFeatureSetError {
                input: s.to_string(),
            }),
        }
    }
}

impl TwoStageFeatureSet {
    /// Returns whether the word template with this id is part of the set.
    pub(crate) fn includes(self, template_id: usize) -> bool {
        use crate::word_features::{
            T_CL1, T_CR1, T_FC, T_FT, T_L1, T_LC, T_LT, T_P2, T_R1, T_S2, T_TS, T_WL, T_WS,
        };
        match self {
            TwoStageFeatureSet::Full => true,
            TwoStageFeatureSet::Balanced => {
                TwoStageFeatureSet::Fast.includes(template_id)
                    || matches!(template_id, id if id == T_FC || id == T_LC || id == T_TS)
            }
            TwoStageFeatureSet::Fast => matches!(
                template_id,
                id if id == T_WS
                    || id == T_WL
                    || id == T_FT
                    || id == T_LT
                    || id == T_L1
                    || id == T_R1
                    || id == T_CL1
                    || id == T_CR1
                    || id == T_P2
                    || id == T_S2
            ),
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// A minimal valid stage-1 (AdaBoost format) section body.
    const STAGE1: &str = "UW1:a\t0.5\nUW2:b\t-0.25\n-0.125";
    /// A minimal valid stage-2 (averaged perceptron format) section body.
    const STAGE2: &str = "2\nNOUN\nVERB\nL1:x\tNOUN\t0.5\nWS:run\tVERB\t1";

    /// Builds a valid two-stage model file from the given section bodies.
    fn model_text(params: Option<&str>, stage1: &str, lexicon: &str, stage2: &str) -> String {
        let mut s = String::new();
        s.push_str(MAGIC);
        s.push('\n');
        if let Some(p) = params {
            s.push_str("[params]\n");
            if !p.is_empty() {
                s.push_str(p);
                s.push('\n');
            }
        }
        s.push_str("[stage1]\n");
        s.push_str(stage1);
        s.push('\n');
        s.push_str("[lexicon]\n");
        s.push_str(lexicon);
        s.push('\n');
        s.push_str("[stage2]\n");
        s.push_str(stage2);
        s.push('\n');
        s
    }

    /// A valid model file exercising params, a multi-tag lexicon entry, and
    /// both embedded sections.
    fn valid_model() -> String {
        model_text(Some("dominance\t0.9"), STAGE1, "run\tVERB:7,NOUN:2\nは\tADP:10", STAGE2)
    }

    fn load(text: &str) -> Result<TwoStageLearner> {
        let mut learner = TwoStageLearner::new();
        learner.load_model_from_reader(text.as_bytes())?;
        Ok(learner)
    }

    #[test]
    fn test_round_trip_and_determinism() {
        let learner = load(&valid_model()).unwrap();
        assert_eq!(learner.dominance(), 0.9);
        assert_eq!(learner.lexicon_len(), 2);
        assert_eq!(learner.lexicon_entry("run"), Some(&[(Upos::VERB, 7), (Upos::NOUN, 2)][..]));
        assert_eq!(learner.lexicon_entry("は"), Some(&[(Upos::ADP, 10)][..]));
        assert_eq!(learner.lexicon_entry("missing"), None);
        assert_eq!(learner.stage2().classes(), ["NOUN", "VERB"]);

        let mut first = Vec::new();
        learner.save_model_to_writer(&mut first).unwrap();
        let reloaded = load(std::str::from_utf8(&first).unwrap()).unwrap();
        let mut second = Vec::new();
        reloaded.save_model_to_writer(&mut second).unwrap();
        assert_eq!(first, second, "save -> load -> save must be byte-identical");
    }

    #[test]
    fn test_lexicon_entry_order_is_normalized() {
        // Counts arriving unsorted (and tied) are normalized: count
        // descending, ties by tag name ascending.
        let text = model_text(None, STAGE1, "run\tNOUN:2,VERB:7,ADP:7", STAGE2);
        let learner = load(&text).unwrap();
        assert_eq!(
            learner.lexicon_entry("run"),
            Some(&[(Upos::ADP, 7), (Upos::VERB, 7), (Upos::NOUN, 2)][..])
        );
        // The params section is optional; the default applies.
        assert_eq!(learner.dominance(), DEFAULT_DOMINANCE);
    }

    #[test]
    fn test_model_kind_detect() {
        assert_eq!(ModelKind::detect(&valid_model()), ModelKind::TwoStage);
        assert_eq!(ModelKind::detect("litsea-two-stage v2\n"), ModelKind::TwoStage);
        assert_eq!(ModelKind::detect(STAGE2), ModelKind::AveragedPerceptron);
        assert_eq!(ModelKind::detect(STAGE1), ModelKind::AdaBoost);
        assert_eq!(ModelKind::detect(""), ModelKind::AdaBoost);
        // A segmentation model with a version line (#336) is AdaBoost.
        assert_eq!(
            ModelKind::detect("litsea-segmentation v2\nTW1:abc\t0.5\n0\n"),
            ModelKind::AdaBoost
        );
    }

    #[test]
    fn test_existing_loaders_reject_two_stage_files() {
        let text = valid_model();
        let mut adaboost = AdaBoost::default();
        assert!(matches!(
            adaboost.load_model_from_reader(text.as_bytes()),
            Err(LitseaError::InvalidData(_))
        ));
        let mut perceptron = AveragedPerceptron::new();
        assert!(matches!(
            perceptron.load_model_from_reader(text.as_bytes()),
            Err(LitseaError::InvalidData(_))
        ));
    }

    #[test]
    fn test_load_rejects_bad_magic() {
        let missing = valid_model().replacen(MAGIC, "not-a-litsea-model", 1);
        assert!(
            matches!(load(&missing), Err(LitseaError::InvalidData(msg)) if msg.contains("magic"))
        );

        let future = format!("litsea-two-stage v{}", MAX_FORMAT_VERSION + 1);
        let malformed = ["litsea-two-stage v0", "litsea-two-stage v", "litsea-two-stage v+1"];
        for magic in std::iter::once(future.as_str()).chain(malformed) {
            let text = valid_model().replacen(MAGIC, magic, 1);
            assert!(
                matches!(
                    load(&text),
                    Err(LitseaError::InvalidData(msg)) if msg.contains("unsupported")
                ),
                "{magic}"
            );
        }

        assert!(matches!(load(""), Err(LitseaError::InvalidData(_))));
    }

    /// A stage-1 section with a TW* (character trigram) feature, which
    /// needs model format v2 (#336).
    const STAGE1_TW: &str = "litsea-segmentation v2\nUW1:a\t0.5\nTW1:abc\t0.25\n-0.125";

    /// A stage-1 section with a QW* (character 4-gram) feature, which
    /// needs model format v3 (#343).
    const STAGE1_QW: &str =
        "litsea-segmentation v3\nUW1:a\t0.5\nTW1:abc\t0.25\nQW1:abcd\t0.125\n-0.0625";

    /// A stage 1 with an SY (syllable, #333) feature, which needs v4.
    const STAGE1_SY: &str = "litsea-segmentation v4\nUW1:a\t0.5\nSY3:hôm nay\t0.25\n-0.0625";

    #[test]
    fn test_magic_version_follows_stage1() {
        // A stage 1 without TW features is written under the v1 magic, as
        // before #336, so litsea 0.16.0 and earlier still read the file.
        let mut out = Vec::new();
        load(&valid_model()).unwrap().save_model_to_writer(&mut out).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert_eq!(out.lines().next(), Some(MAGIC));
        assert!(!out.contains("litsea-segmentation"), "{out}");

        // A stage 1 with TW features is written under the v2 magic, which
        // older engines refuse as an unsupported version; its section keeps
        // the segmentation version line. save -> load -> save is
        // byte-identical.
        let text = model_text(None, STAGE1_TW, "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v2",
            1,
        );
        let mut first = Vec::new();
        load(&text).unwrap().save_model_to_writer(&mut first).unwrap();
        let first = String::from_utf8(first).unwrap();
        let mut lines = first.lines();
        assert_eq!(lines.next(), Some("litsea-two-stage v2"));
        assert!(first.contains("[stage1]\nlitsea-segmentation v2\n"), "{first}");
        let mut second = Vec::new();
        load(&first).unwrap().save_model_to_writer(&mut second).unwrap();
        assert_eq!(String::from_utf8(second).unwrap(), first);

        // #343: a stage 1 with QW features is written under the v3 magic,
        // which engines reading up to v2 refuse; the same round trip holds.
        let text = model_text(None, STAGE1_QW, "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v3",
            1,
        );
        let mut first = Vec::new();
        load(&text).unwrap().save_model_to_writer(&mut first).unwrap();
        let first = String::from_utf8(first).unwrap();
        assert_eq!(first.lines().next(), Some("litsea-two-stage v3"));
        assert!(first.contains("[stage1]\nlitsea-segmentation v3\n"), "{first}");
        let mut second = Vec::new();
        load(&first).unwrap().save_model_to_writer(&mut second).unwrap();
        assert_eq!(String::from_utf8(second).unwrap(), first);

        // #333: a stage 1 with SY features is written under the v4 magic;
        // the same round trip holds.
        let text = model_text(None, STAGE1_SY, "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v4",
            1,
        );
        let mut first = Vec::new();
        load(&text).unwrap().save_model_to_writer(&mut first).unwrap();
        let first = String::from_utf8(first).unwrap();
        assert_eq!(first.lines().next(), Some("litsea-two-stage v4"));
        assert!(first.contains("[stage1]\nlitsea-segmentation v4\n"), "{first}");
        let mut second = Vec::new();
        load(&first).unwrap().save_model_to_writer(&mut second).unwrap();
        assert_eq!(String::from_utf8(second).unwrap(), first);
    }

    #[test]
    fn test_load_rejects_stage1_newer_than_magic() {
        // The v1 magic promises a file older engines read; a stage 1 that
        // needs v2 breaks the promise and is refused.
        let text = model_text(None, STAGE1_TW, "run\tVERB:7", STAGE2);
        assert!(text.starts_with(MAGIC));
        assert!(matches!(
            load(&text),
            Err(LitseaError::InvalidData(msg)) if msg.contains("magic line declares v1")
        ));
        // A TW feature in a stage 1 without its version line is refused by
        // the stage-1 loader, reported with the section name.
        let bare = model_text(None, "TW1:abc\t0.25\n0", "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v2",
            1,
        );
        assert!(matches!(
            load(&bare),
            Err(LitseaError::InvalidData(msg)) if msg.contains("[stage1]")
                && msg.contains("needs segmentation model format v2")
        ));
        // #343: a stage 1 that needs v3 under the v2 magic is refused too.
        let qw = model_text(None, STAGE1_QW, "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v2",
            1,
        );
        assert!(matches!(
            load(&qw),
            Err(LitseaError::InvalidData(msg)) if msg.contains("magic line declares v2")
        ));
        // #333: a stage 1 that needs v4 under the v3 magic is refused too.
        let sy = model_text(None, STAGE1_SY, "run\tVERB:7", STAGE2).replacen(
            MAGIC,
            "litsea-two-stage v3",
            1,
        );
        assert!(matches!(
            load(&sy),
            Err(LitseaError::InvalidData(msg)) if msg.contains("magic line declares v3")
        ));
    }

    #[test]
    fn test_load_rejects_section_structure_errors() {
        // Missing [stage2] (file ends in the lexicon section).
        let truncated = valid_model().split("[stage2]").next().unwrap().to_string();
        assert!(matches!(
            load(&truncated),
            Err(LitseaError::InvalidData(msg)) if msg.contains("missing section")
        ));

        // Duplicate section marker.
        let dup = valid_model().replacen("[lexicon]", "[stage1]\n[lexicon]", 1);
        assert!(matches!(
            load(&dup),
            Err(LitseaError::InvalidData(msg)) if msg.contains("duplicated or out of order")
        ));

        // Out-of-order: [lexicon] before [stage1].
        let out_of_order = model_text(None, STAGE1, "run\tVERB:1", STAGE2)
            .replacen("[stage1]", "[TMP]", 1)
            .replacen("[lexicon]", "[stage1]", 1)
            .replacen("[TMP]", "[lexicon]", 1);
        assert!(matches!(out_of_order, ref s if load(s).is_err()));

        // Content between the magic line and the first section marker.
        let stray = valid_model().replacen("[params]", "stray\n[params]", 1);
        assert!(matches!(
            load(&stray),
            Err(LitseaError::InvalidData(msg)) if msg.contains("after the magic line")
        ));

        // [params] after [stage1] is out of order.
        let late_params = model_text(None, &format!("[params]\n{}", STAGE1), "run\tVERB:1", STAGE2);
        assert!(matches!(
            load(&late_params),
            Err(LitseaError::InvalidData(msg)) if msg.contains("duplicated or out of order")
        ));
    }

    #[test]
    fn test_load_rejects_bad_params() {
        for (params, expect) in [
            ("dominance\t0.5", "must be in"),
            ("dominance\t1.5", "must be in"),
            ("dominance\tabc", "invalid dominance"),
            ("dominance\t0.9\ndominance\t0.9", "duplicate"),
            ("verbosity\thigh", "unknown parameter"),
            ("dominance 0.9", "expected 'key"),
        ] {
            let text = model_text(Some(params), STAGE1, "run\tVERB:1", STAGE2);
            let result = load(&text);
            assert!(
                matches!(result, Err(LitseaError::InvalidData(ref msg)) if msg.contains(expect)),
                "params {:?}: expected error containing {:?}, got {:?}",
                params,
                expect,
                result
            );
        }
    }

    #[test]
    fn test_load_rejects_bad_lexicon() {
        for (lexicon, expect) in [
            ("no-tab-here", "expected 'surface"),
            ("\tVERB:1", "empty surface"),
            ("run\tVERB:1\textra", "unexpected tab"),
            ("run\tVERB", "expected 'TAG:count'"),
            ("run\tFOO:1", "FOO"),
            ("run\tVERB:0", "zero count"),
            ("run\tVERB:x", "invalid count"),
            ("run\tVERB:1,VERB:2", "twice"),
            ("run\tVERB:1,", "expected 'TAG:count'"),
            ("run\tVERB:1\nrun\tNOUN:1", "duplicate surface"),
        ] {
            let text = model_text(None, STAGE1, lexicon, STAGE2);
            let result = load(&text);
            assert!(
                matches!(result, Err(LitseaError::InvalidData(ref msg)) if msg.contains(expect)),
                "lexicon {:?}: expected error containing {:?}, got {:?}",
                lexicon,
                expect,
                result
            );
        }

        // An empty lexicon section is rejected.
        let text = valid_model().replace("run\tVERB:7,NOUN:2\nは\tADP:10\n", "");
        assert!(matches!(
            load(&text),
            Err(LitseaError::InvalidData(msg)) if msg.contains("must not be empty")
        ));
    }

    #[test]
    fn test_load_rejects_embedded_section_errors_with_context() {
        // Broken stage-1 content (no bias line) is reported with its section.
        let text = model_text(None, "UW1:a\t0.5", "run\tVERB:1", STAGE2);
        assert!(matches!(
            load(&text),
            Err(LitseaError::InvalidData(msg)) if msg.contains("[stage1] section:")
        ));

        // Broken stage-2 content is reported with its section.
        let text = model_text(None, STAGE1, "run\tVERB:1", "2\nNOUN\nVERB\nbroken-line");
        assert!(matches!(
            load(&text),
            Err(LitseaError::InvalidData(msg)) if msg.contains("[stage2] section:")
        ));

        // A stage-2 class that is not a UPOS tag is rejected.
        let text = model_text(None, STAGE1, "run\tVERB:1", "2\nFOO\nNOUN\nWS:x\tFOO\t1");
        assert!(matches!(
            load(&text),
            Err(LitseaError::InvalidData(msg)) if msg.contains("not a UPOS tag")
        ));
    }

    #[test]
    fn test_learner_not_modified_on_error() {
        let mut learner = load(&valid_model()).unwrap();
        let bad = model_text(None, STAGE1, "run\tFOO:1", STAGE2);
        assert!(learner.load_model_from_reader(bad.as_bytes()).is_err());
        // The previously loaded state is intact.
        assert_eq!(learner.dominance(), 0.9);
        assert_eq!(learner.lexicon_len(), 2);
        assert_eq!(learner.lexicon_entry("は"), Some(&[(Upos::ADP, 10)][..]));
    }

    #[test]
    fn test_from_parts_validation() {
        fn parts() -> (AdaBoost, AveragedPerceptron) {
            let mut stage1 = AdaBoost::default();
            stage1.load_model_from_reader(STAGE1.as_bytes()).unwrap();
            let mut stage2 = AveragedPerceptron::new();
            stage2.load_model_from_reader(STAGE2.as_bytes()).unwrap();
            (stage1, stage2)
        }
        let lex = |surface: &str, entry: LexiconEntry| vec![(surface.to_string(), entry)];

        // A valid combination normalizes the entry order.
        let (s1, s2) = parts();
        let learner = TwoStageLearner::from_parts(
            s1,
            s2,
            lex("run", vec![(Upos::NOUN, 2), (Upos::VERB, 7)]),
            0.99,
        )
        .unwrap();
        assert_eq!(learner.lexicon_entry("run"), Some(&[(Upos::VERB, 7), (Upos::NOUN, 2)][..]));

        // Dominance out of range.
        let (s1, s2) = parts();
        assert!(matches!(
            TwoStageLearner::from_parts(s1, s2, lex("run", vec![(Upos::VERB, 1)]), 0.5),
            Err(LitseaError::InvalidInput(msg)) if msg.contains("dominance")
        ));

        // Empty lexicon.
        let (s1, s2) = parts();
        assert!(matches!(
            TwoStageLearner::from_parts(s1, s2, Vec::new(), 0.99),
            Err(LitseaError::InvalidInput(msg)) if msg.contains("empty")
        ));

        // Tab in surface, empty surface, empty tags, zero count, duplicate tag.
        for (surface, entry, expect) in [
            ("a\tb", vec![(Upos::VERB, 1)], "invalid lexicon surface"),
            ("", vec![(Upos::VERB, 1)], "invalid lexicon surface"),
            ("run", vec![], "no tags"),
            ("run", vec![(Upos::VERB, 0)], "zero count"),
            ("run", vec![(Upos::VERB, 1), (Upos::VERB, 2)], "twice"),
        ] {
            let (s1, s2) = parts();
            let result = TwoStageLearner::from_parts(s1, s2, lex(surface, entry), 0.99);
            assert!(
                matches!(result, Err(LitseaError::InvalidInput(ref msg)) if msg.contains(expect)),
                "surface {:?}: expected error containing {:?}, got {:?}",
                surface,
                expect,
                result
            );
        }

        // Duplicate surface across items.
        let (s1, s2) = parts();
        let dup = vec![
            ("run".to_string(), vec![(Upos::VERB, 1)]),
            ("run".to_string(), vec![(Upos::NOUN, 1)]),
        ];
        assert!(matches!(
            TwoStageLearner::from_parts(s1, s2, dup, 0.99),
            Err(LitseaError::InvalidInput(msg)) if msg.contains("duplicate lexicon surface")
        ));

        // A stage-2 class that is not a UPOS tag.
        let (s1, _) = parts();
        let mut bad_stage2 = AveragedPerceptron::new();
        bad_stage2
            .load_model_from_reader("2\nFOO\nNOUN\nWS:x\tFOO\t1".as_bytes())
            .unwrap();
        assert!(matches!(
            TwoStageLearner::from_parts(s1, bad_stage2, lex("run", vec![(Upos::VERB, 1)]), 0.99),
            Err(LitseaError::InvalidInput(msg)) if msg.contains("not a UPOS tag")
        ));
    }

    #[test]
    fn test_save_rejects_empty_model() {
        let learner = TwoStageLearner::new();
        let mut buf = Vec::new();
        assert!(matches!(
            learner.save_model_to_writer(&mut buf),
            Err(LitseaError::InvalidInput(_))
        ));
    }

    #[test]
    fn test_save_model_writer_matches_save_model() {
        // The path-based and writer-based savers of all three model types
        // must produce identical bytes.
        let learner = load(&valid_model()).unwrap();
        let dir = tempfile::tempdir().unwrap();

        let path = dir.path().join("two_stage.model");
        learner.save_model(&path).unwrap();
        let mut buf = Vec::new();
        learner.save_model_to_writer(&mut buf).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), buf);

        let path = dir.path().join("stage1.model");
        learner.stage1().save_model(&path).unwrap();
        let mut buf = Vec::new();
        learner.stage1().save_model_to_writer(&mut buf).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), buf);

        let path = dir.path().join("stage2.model");
        learner.stage2().save_model(&path).unwrap();
        let mut buf = Vec::new();
        learner.stage2().save_model_to_writer(&mut buf).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), buf);
    }

    #[tokio::test]
    async fn test_load_from_path_and_uri() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("model.two-stage");
        std::fs::write(&path, valid_model()).unwrap();

        let mut learner = TwoStageLearner::new();
        learner.load_model_from_path(&path).unwrap();
        assert_eq!(learner.lexicon_len(), 2);

        let mut learner = TwoStageLearner::new();
        learner.load_model(&format!("file://{}", path.display())).await.unwrap();
        assert_eq!(learner.lexicon_len(), 2);
    }

    #[test]
    fn test_feature_set_from_str_and_display() {
        for (s, set) in [
            ("full", TwoStageFeatureSet::Full),
            ("Full", TwoStageFeatureSet::Full),
            ("BALANCED", TwoStageFeatureSet::Balanced),
            ("fast", TwoStageFeatureSet::Fast),
        ] {
            assert_eq!(s.parse::<TwoStageFeatureSet>().unwrap(), set);
        }
        assert_eq!(TwoStageFeatureSet::Full.to_string(), "full");
        assert_eq!(TwoStageFeatureSet::Balanced.to_string(), "balanced");
        assert_eq!(TwoStageFeatureSet::Fast.to_string(), "fast");
        assert_eq!(TwoStageFeatureSet::default(), TwoStageFeatureSet::Fast);
        assert!(matches!(
            "bogus".parse::<TwoStageFeatureSet>(),
            Err(ParseTwoStageFeatureSetError { .. })
        ));
    }

    #[test]
    fn test_feature_set_includes_is_nested_and_spot_checked() {
        use crate::word_features::{N_WORD_TEMPLATES, T_FC, T_L1, T_LB, T_LC, T_TS, T_WS};

        // Fast subset of Balanced subset of Full, for every template id.
        for tid in 0..N_WORD_TEMPLATES {
            if TwoStageFeatureSet::Fast.includes(tid) {
                assert!(TwoStageFeatureSet::Balanced.includes(tid), "tid {}", tid);
            }
            if TwoStageFeatureSet::Balanced.includes(tid) {
                assert!(TwoStageFeatureSet::Full.includes(tid), "tid {}", tid);
            }
        }
        assert!(TwoStageFeatureSet::Fast.includes(T_WS));
        assert!(!TwoStageFeatureSet::Fast.includes(T_FC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_FC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_LC));
        assert!(TwoStageFeatureSet::Balanced.includes(T_TS));
        assert!(!TwoStageFeatureSet::Balanced.includes(T_L1 + 1)); // L2
        assert!(TwoStageFeatureSet::Full.includes(T_L1 + 1));
        assert!(TwoStageFeatureSet::Full.includes(T_LB));
    }

    #[test]
    fn test_load_rejects_joint_perceptron_model() {
        // A standalone Averaged Perceptron file (bare class-count first
        // line) is the removed joint POS model format; the loader points at
        // the two-stage retraining path instead of the generic magic-line
        // error.
        assert!(matches!(
            load(STAGE2),
            Err(LitseaError::InvalidData(ref msg))
                if msg.contains("no longer supported") && msg.contains("train --pos")
        ));
    }
}
