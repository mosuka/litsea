//! Models: what [training](crate::train) gives, and what a
//! [`Segmenter`](crate::Segmenter) segments with.
//!
//! A [`Model`] knows its language and its [kind](ModelKind), so nothing but
//! the model says how to use it.
//!
//! # File format
//!
//! A model file is UTF-8 text. A header is followed by sections, each after
//! a line with its name:
//!
//! ```text
//! litsea-model v1
//! language\tjapanese
//! kind\tpos
//! dominance\t0.99
//! tags\tADJ ADP ADV ...
//! [boundary]
//! <feature>\t<weight>
//! <bias>
//! [lexicon]
//! <word>\t<TAG>:<count>,<TAG>:<count>...
//! [tagger]
//! <feature>\t<TAG>\t<weight>
//! [end]
//! ```
//!
//! - The first line says that the file is a model, and the version of the
//!   format.
//! - `language` is the name of a [`Language`], and `kind` is `segmentation`
//!   or `pos`. Only a POS model has the lines `dominance` and `tags` and the
//!   sections `[lexicon]` and `[tagger]`.
//! - `[boundary]` has a weight for each feature, and then the bias. A
//!   position starts a word if the weights of its features and the bias add
//!   up to zero or more.
//! - A segmentation model of a language whose features ask whether a string is
//!   a known word (Hebrew, Turkish) has one more section after `[boundary]`: `[words]`,
//!   with the words of the training corpus, one per line. Only words of letters,
//!   digits and combining marks are there, with the marks `"` and `'` inside
//!   some. A POS model has no such section: its features ask for the words in
//!   `[lexicon]`.
//! - `[lexicon]` has the words of the training corpus, each with how often it
//!   had which tag. A word whose most frequent tag has at least `dominance`
//!   of its occurrences gets that tag. For the others the weights in
//!   `[tagger]` decide: among the tags of the word, or for a word that is not
//!   in the lexicon among all `tags`.
//! - The lines of a section are sorted by their feature or word, by the
//!   bytes, and nothing is there twice. Weights of zero are left out.
//! - `[end]` is the last line of every model, so that a file that was cut off
//!   anywhere is not read.
//!
//! The features a model can have depend on its language. A model with any
//! other feature is not read: it is from a version of litsea that has more of
//! them, and would segment badly without. So the version of the format does
//! not change with a new feature.

use std::fmt;
use std::io::Write;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::str;

use crate::error::{LitseaError, Result};
use crate::language::Language;
use crate::packed_model::is_template_feature;
use crate::upos::Upos;

pub(crate) mod boundary;
pub(crate) mod tagger;

use boundary::{BoundaryModel, read_words};
use tagger::{TaggerModel, check_dominance};

/// What the first line of a model file starts with. The version follows.
const MAGIC: &str = "litsea-model v";
/// The version of the format that is read and written.
const VERSION: u32 = 1;
const SECTION_BOUNDARY: &str = "[boundary]";
const SECTION_WORDS: &str = "[words]";
const SECTION_LEXICON: &str = "[lexicon]";
const SECTION_TAGGER: &str = "[tagger]";
/// The last line of a model.
const END: &str = "[end]";

/// What a [`Model`] can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelKind {
    /// It finds the words.
    Segmentation,
    /// It finds the words and their UPOS tags.
    Pos,
}

impl ModelKind {
    /// The name of the kind in a model file.
    fn name(self) -> &'static str {
        match self {
            ModelKind::Segmentation => "segmentation",
            ModelKind::Pos => "pos",
        }
    }
}

impl fmt::Display for ModelKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A trained model of one language.
///
/// # Example
/// ```
/// use std::path::Path;
///
/// use litsea::{Language, Model, ModelKind, Segmenter};
///
/// let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/japanese_pos.model");
/// let model = Model::open(&path)?;
/// assert_eq!(model.language(), Language::Japanese);
/// assert_eq!(model.kind(), ModelKind::Pos);
/// let segmenter = Segmenter::new(model);
/// assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
/// # Ok::<(), litsea::LitseaError>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    language: Language,
    boundary: BoundaryModel,
    /// Only a POS model has one.
    tagger: Option<TaggerModel>,
}

impl Model {
    /// Makes a model of its parts, without a tagger a segmentation model.
    pub(crate) fn new(
        language: Language,
        boundary: BoundaryModel,
        tagger: Option<TaggerModel>,
    ) -> Self {
        Model {
            language,
            boundary,
            tagger,
        }
    }

    /// Reads a model file.
    ///
    /// # Arguments
    /// * `path` - The file.
    ///
    /// # Returns
    /// The model.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be read, and the errors of
    /// [`from_bytes`](Self::from_bytes).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(path: &Path) -> Result<Self> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    /// Reads a model from a path or a URL.
    ///
    /// # Arguments
    /// * `uri` - A path, a `file://` path, or an `http(s)://` URL, which
    ///   needs the `remote_model` feature.
    ///
    /// # Returns
    /// The model.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] for another scheme,
    /// [`LitseaError::Unsupported`] for one that this build does not have
    /// (URLs without the `remote_model` feature, files on wasm32), an I/O
    /// error or `LitseaError::Download` if the model cannot be read, and the
    /// errors of [`from_bytes`](Self::from_bytes).
    pub async fn load(uri: &str) -> Result<Self> {
        Self::from_bytes(&crate::model_io::read_model_bytes(uri).await?)
    }

    /// Reads a model from the content of a model file.
    ///
    /// # Arguments
    /// * `bytes` - The content; see the [module docs](self) for the format.
    ///
    /// # Returns
    /// The model.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidData`] if the content is no model, or
    /// one of a version of litsea that this one cannot read: litsea 0.20 and
    /// earlier did not write the language into the file, and a later version
    /// can have features that this one does not know.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        check_first_line(bytes)?;
        let text = str::from_utf8(bytes)
            .map_err(|e| LitseaError::InvalidData(format!("the model is not UTF-8: {e}")))?;
        let mut lines = Lines::new(text);
        lines.next();
        let (language, tagging) = read_header(&mut lines)?;
        let mut boundary = BoundaryModel::read(&mut lines, language)?;
        let has_words = language.templates().kw;
        let tagger = match tagging {
            Some((tags, dominance)) => {
                let tagger = TaggerModel::read(&mut lines, language, tags, dominance)?;
                if has_words {
                    boundary = boundary.with_words(tagger.words());
                }
                Some(tagger)
            }
            None if has_words => {
                lines.expect(SECTION_WORDS)?;
                boundary = boundary.with_words(read_words(&mut lines)?);
                None
            }
            None => {
                lines.expect(END)?;
                None
            }
        };
        if let Some(line) = lines.next() {
            return Err(lines.error(format!("'{line}' is after the end of the model")));
        }
        Ok(Model::new(language, boundary, tagger))
    }

    /// Checks that a model can be [saved](Self::save) to a file, before the
    /// work that makes it. There is no file afterwards that was not there
    /// before, and one that was there is as it was.
    ///
    /// # Arguments
    /// * `path` - Where the model will go.
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be written, and
    /// [`LitseaError::InvalidInput`] if there is a file that is not a model:
    /// it is then most likely a corpus, given in the wrong place.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn check_destination(path: &Path) -> Result<()> {
        crate::model_file::check(path)
    }

    /// Writes the model to a file. A model that is there already stays as it
    /// is until the new one is complete, so an error such as a full disk does
    /// not lose it.
    ///
    /// # Arguments
    /// * `path` - Where the model goes.
    ///
    /// # Errors
    /// Returns an I/O error that names the file if it cannot be written.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut content = Vec::new();
        self.write_to(&mut content)?;
        crate::model_file::write(path, &content)
    }

    /// Writes the content of a model file. The same model gives the same
    /// bytes.
    ///
    /// # Arguments
    /// * `writer` - Where to write. It is not flushed.
    ///
    /// # Errors
    /// Returns the error of the writer.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<()> {
        writeln!(writer, "{MAGIC}{VERSION}")?;
        writeln!(writer, "language\t{}", self.language)?;
        writeln!(writer, "kind\t{}", self.kind())?;
        if let Some(tagger) = &self.tagger {
            writeln!(writer, "dominance\t{}", tagger.dominance())?;
            let tags: Vec<String> = tagger.tags().iter().map(Upos::to_string).collect();
            writeln!(writer, "tags\t{}", tags.join(" "))?;
        }
        writeln!(writer, "{SECTION_BOUNDARY}")?;
        self.boundary.write(writer)?;
        if let Some(tagger) = &self.tagger {
            tagger.write(writer)?;
        } else if self.language.templates().kw {
            writeln!(writer, "{SECTION_WORDS}")?;
            for word in self.boundary.words() {
                writeln!(writer, "{word}")?;
            }
        }
        writeln!(writer, "{END}")?;
        Ok(())
    }

    /// Returns the language the model is for.
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// Returns what the model can do.
    #[must_use]
    pub fn kind(&self) -> ModelKind {
        match self.tagger {
            None => ModelKind::Segmentation,
            Some(_) => ModelKind::Pos,
        }
    }

    /// Returns the number of features that decide where words start.
    #[must_use]
    pub fn num_features(&self) -> usize {
        self.boundary.num_features()
    }

    /// Returns the number of words of the training corpus that these features
    /// look up. Only a language whose features ask whether a string is a known
    /// word (Hebrew, Turkish) has any.
    #[must_use]
    pub fn num_known_words(&self) -> usize {
        self.boundary.words().len()
    }

    /// Returns the bias: the score of a position without any feature of the
    /// model. A position of a score of zero or more starts a word.
    #[must_use]
    pub fn bias(&self) -> f64 {
        self.boundary.bias()
    }

    /// Returns whether no feature reads the boundaries decided before it. The
    /// model then decides every boundary on its own, which is faster (issue
    /// #183).
    #[must_use]
    pub fn is_tag_free(&self) -> bool {
        self.boundary.is_tag_free()
    }

    /// Returns the UPOS tags that a POS model gives to words it has not seen,
    /// sorted by name. A segmentation model has none.
    #[must_use]
    pub fn tags(&self) -> &[Upos] {
        self.tagger.as_ref().map_or(&[], TaggerModel::tags)
    }

    /// Returns the number of features that decide which tag a word gets. A
    /// segmentation model has none.
    #[must_use]
    pub fn num_tagger_features(&self) -> usize {
        self.tagger.as_ref().map_or(0, TaggerModel::num_features)
    }

    /// Returns the number of words whose tags a POS model knows. A
    /// segmentation model knows none.
    #[must_use]
    pub fn num_words(&self) -> usize {
        self.tagger.as_ref().map_or(0, |tagger| tagger.lexicon().len())
    }

    /// Returns the share of its occurrences, in `(0.5, 1.0]`, that the most
    /// frequent tag of a word needs for the word to get that tag without the
    /// classifier. `None` for a segmentation model.
    #[must_use]
    pub fn dominance(&self) -> Option<f64> {
        self.tagger.as_ref().map(TaggerModel::dominance)
    }

    /// Returns the segmentation model with its `count` features of the
    /// largest absolute weight. The bias stays as it is.
    ///
    /// # Arguments
    /// * `count` - How many features to keep. A model with fewer keeps all.
    ///
    /// # Returns
    /// The smaller model.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if `count` is zero, or for a POS
    /// model.
    pub fn pruned(&self, count: usize) -> Result<Model> {
        check_pruning(count)?;
        if self.tagger.is_some() {
            return Err(LitseaError::InvalidInput(
                "only a segmentation model can be pruned, and this is a POS model".to_string(),
            ));
        }
        Ok(Model::new(self.language, self.boundary.pruned(count), None))
    }

    /// Returns the part that decides where words start.
    pub(crate) fn boundary(&self) -> &BoundaryModel {
        &self.boundary
    }

    /// Returns the part that gives words their tags.
    pub(crate) fn tagger(&self) -> Option<&TaggerModel> {
        self.tagger.as_ref()
    }
}

/// Checks a number of features to keep.
///
/// # Errors
/// Returns [`LitseaError::InvalidInput`] if it is zero.
pub(crate) fn check_pruning(count: usize) -> Result<()> {
    if count == 0 {
        return Err(LitseaError::InvalidInput(
            "a model needs at least one feature, got 0 to keep".to_string(),
        ));
    }
    Ok(())
}

/// Returns the first line of a file, as far as it is UTF-8.
fn first_line(bytes: &[u8]) -> String {
    // No first line of a model is longer.
    let head = &bytes[..bytes.len().min(200)];
    let line = head.split(|&b| b == b'\n').next().unwrap_or_default();
    String::from_utf8_lossy(line).trim_end().to_string()
}

/// Returns whether the first line of a file is that of a model of litsea 0.20
/// or earlier: the names of its two formats, or a feature and its weight.
fn is_old_model(first_line: &str) -> bool {
    first_line.starts_with("litsea-segmentation v")
        || first_line.starts_with("litsea-two-stage v")
        || first_line.split_once('\t').is_some_and(|(feature, weight)| {
            is_template_feature(feature) && parse_number(weight).is_some()
        })
}

/// Returns whether a file is a model, of this or any other version, by its
/// first line.
///
/// # Arguments
/// * `bytes` - The content of the file, or the start of it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn is_model(bytes: &[u8]) -> bool {
    let line = first_line(bytes);
    line.starts_with(MAGIC) || is_old_model(&line)
}

/// Checks that a file is a model of the version that is read.
///
/// # Errors
/// Returns [`LitseaError::InvalidData`] that says what to do if it is not.
fn check_first_line(bytes: &[u8]) -> Result<()> {
    let line = first_line(bytes);
    if line == format!("{MAGIC}{VERSION}") {
        return Ok(());
    }
    Err(LitseaError::InvalidData(if line.starts_with(MAGIC) {
        format!(
            "the model has the format '{line}', and this version of litsea reads \
             '{MAGIC}{VERSION}'; use a newer litsea"
        )
    } else if is_old_model(&line) {
        "the model is one of litsea 0.20 or earlier, which does not name its language; use the \
         model that was released with this version of litsea, or train it again with `litsea train`"
            .to_string()
    } else if bytes.is_empty() {
        "the model is empty".to_string()
    } else {
        format!("the file is not a model: its first line is '{line}', not '{MAGIC}{VERSION}'")
    }))
}

/// What only the header of a POS model has: its tags and its dominance
/// threshold.
type Tagging = (Vec<Upos>, f64);

/// Reads the header after the first line, and the marker of the boundary
/// section.
fn read_header(lines: &mut Lines<'_>) -> Result<(Language, Option<Tagging>)> {
    let language = lines.field("language")?;
    let language: Language = language.parse().map_err(|e| lines.error(format!("{e}")))?;
    let kind = lines.field("kind")?;
    let tagging = if kind == ModelKind::Segmentation.name() {
        None
    } else if kind == ModelKind::Pos.name() {
        let dominance = lines.field("dominance")?;
        let dominance = parse_number(dominance)
            .filter(|&dominance| check_dominance(dominance).is_ok())
            .ok_or_else(|| {
                lines.error(format!("the dominance is '{dominance}', not in (0.5, 1.0]"))
            })?;
        let names = lines.field("tags")?;
        let tags: Option<Vec<Upos>> = names.split(' ').map(|tag| tag.parse().ok()).collect();
        let tags = tags.filter(|tags| tags.is_sorted_by(|a, b| a < b)).ok_or_else(|| {
            lines.error(format!("'{names}' are not UPOS tags, sorted and each there once"))
        })?;
        Some((tags, dominance))
    } else {
        return Err(lines.error(format!("the kind is '{kind}', neither 'segmentation' nor 'pos'")));
    };
    lines.expect(SECTION_BOUNDARY)?;
    Ok((language, tagging))
}

/// Parses a number, which has to be finite.
fn parse_number(text: &str) -> Option<f64> {
    text.parse().ok().filter(|number: &f64| number.is_finite())
}

/// The lines of a model file, and which one was read last, for the errors.
struct Lines<'a> {
    lines: str::Lines<'a>,
    number: usize,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        Lines {
            lines: text.lines(),
            number: 0,
        }
    }

    /// Reads the next line, without its end.
    fn next(&mut self) -> Option<&'a str> {
        let line = self.lines.next()?;
        self.number += 1;
        Some(line)
    }

    /// Reads a line that must be there.
    fn expect(&mut self, expected: &str) -> Result<()> {
        match self.next() {
            Some(line) if line == expected => Ok(()),
            Some(line) => Err(self.error(format!("'{line}' is there instead of '{expected}'"))),
            None => Err(LitseaError::InvalidData(format!(
                "the model ends before '{expected}'; the file may be truncated"
            ))),
        }
    }

    /// Reads a line of the header.
    ///
    /// # Returns
    /// The value of the field.
    fn field(&mut self, name: &str) -> Result<&'a str> {
        let line = self.next().ok_or_else(|| {
            LitseaError::InvalidData(format!(
                "the model ends before its {name}; the file may be truncated"
            ))
        })?;
        match line.split_once('\t') {
            Some((found, value)) if found == name => Ok(value),
            _ => Err(self.error(format!("'{line}' is there instead of the {name}"))),
        }
    }

    /// Makes an error for the line that was read last.
    fn error(&self, message: String) -> LitseaError {
        LitseaError::InvalidData(format!("line {} of the model: {message}", self.number))
    }

    /// Makes the error for a feature that the language does not have.
    fn unknown_feature(&self, feature: &str, language: Language) -> LitseaError {
        self.error(format!(
            "this version of litsea has no feature '{feature}' for {language}; the model may be \
             one of a newer version"
        ))
    }

    /// Makes the error for a section that the file ends in.
    fn truncated(&self, section: &str, missing: &str) -> LitseaError {
        LitseaError::InvalidData(format!(
            "the {section} section has no {missing}; the file may be truncated"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEGMENTATION: &str = "\
litsea-model v1
language\tjapanese
kind\tsegmentation
[boundary]
UW3:は\t1.5
UW4:は\t-0.25
WC1:はO\t2
-0.5
[end]
";

    const POS: &str = "\
litsea-model v1
language\tvietnamese
kind\tpos
dominance\t0.9
tags\tNOUN VERB
[boundary]
SY1:an\t-1
UP1:B\t0.5
0
[lexicon]
an\tNOUN:3,VERB:2
an ninh\tNOUN:7
[tagger]
L1:a\tVERB\t0.125
WS:an\tNOUN\t-1
WS:an\tVERB\t2
[end]
";

    /// A model with features that ask whether a string is a known word.
    const WORDS: &str = "\
litsea-model v1
language\thebrew
kind\tsegmentation
[boundary]
KW1:ל 0-\t1.5
WD1:ל שון\t-2
-0.5
[words]
בית
עיר
[end]
";

    fn read(text: &str) -> Result<Model> {
        Model::from_bytes(text.as_bytes())
    }

    fn written(model: &Model) -> String {
        let mut content = Vec::new();
        model.write_to(&mut content).unwrap();
        String::from_utf8(content).unwrap()
    }

    /// The message of the error that a text gives.
    fn message(text: &str) -> String {
        match read(text) {
            Err(LitseaError::InvalidData(message)) => message,
            other => panic!("{text:?}: {other:?}"),
        }
    }

    #[test]
    fn test_read_a_segmentation_model() {
        let model = read(SEGMENTATION).unwrap();
        assert_eq!((model.language(), model.kind()), (Language::Japanese, ModelKind::Segmentation));
        assert_eq!((model.num_features(), model.bias()), (3, -0.5));
        assert!(model.is_tag_free());
        let weights: Vec<(&str, f64)> = model.boundary().weights().collect();
        assert_eq!(weights, [("UW3:は", 1.5), ("UW4:は", -0.25), ("WC1:はO", 2.0)]);
        // It has nothing of a POS model.
        assert!(model.tagger().is_none() && model.tags().is_empty());
        assert_eq!((model.num_tagger_features(), model.num_words()), (0, 0));
        assert_eq!(model.dominance(), None);
        assert_eq!(written(&model), SEGMENTATION);
    }

    #[test]
    fn test_read_a_pos_model() {
        let model = read(POS).unwrap();
        assert_eq!((model.language(), model.kind()), (Language::Vietnamese, ModelKind::Pos));
        assert_eq!((model.num_features(), model.bias()), (2, 0.0));
        // It reads the boundary before: UP1.
        assert!(!model.is_tag_free());
        assert_eq!(model.tags(), [Upos::NOUN, Upos::VERB]);
        assert_eq!((model.num_tagger_features(), model.num_words()), (2, 2));
        assert_eq!(model.dominance(), Some(0.9));
        let tagger = model.tagger().unwrap();
        let weights: Vec<(&str, &[f64])> = tagger.weights().collect();
        // A tag without a weight has the weight zero.
        assert_eq!(weights, [("L1:a", &[0.0, 0.125][..]), ("WS:an", &[-1.0, 2.0][..])]);
        let lexicon = [
            ("an".to_string(), vec![(Upos::NOUN, 3), (Upos::VERB, 2)]),
            ("an ninh".to_string(), vec![(Upos::NOUN, 7)]),
        ];
        assert_eq!(tagger.lexicon(), lexicon);
        assert_eq!(written(&model), POS);
    }

    #[test]
    fn test_read_the_known_words() {
        // #442: a segmentation model of Hebrew has a section for them.
        let model = read(WORDS).unwrap();
        assert_eq!((model.language(), model.kind()), (Language::Hebrew, ModelKind::Segmentation));
        assert_eq!((model.num_features(), model.num_known_words()), (2, 2));
        assert_eq!(model.boundary().words(), ["בית", "עיר"]);
        assert_eq!(written(&model), WORDS);
        assert_eq!(read(&WORDS.replace('\n', "\r\n")).unwrap(), model);
        // Without words the section is there, and empty.
        let none = WORDS.replace("בית\nעיר\n", "");
        assert_eq!(read(&none).unwrap().num_known_words(), 0);
        assert_eq!(written(&read(&none).unwrap()), none);
        // The marks of a unit, in the features and in the words.
        let marks = WORDS
            .replace("KW1:ל 0-\t1.5\nWD1:ל שון", "KW2:ה\"ל 0-\t1.5\nWD1:ב צה\"ל")
            .replace("עיר\n", "עיר\nצה\"ל\n");
        assert_eq!(written(&read(&marks).unwrap()), marks);
        // Pruning keeps the words.
        let pruned = model.pruned(1).unwrap();
        assert_eq!(written(&pruned), WORDS.replace("KW1:ל 0-\t1.5\n", ""));

        // In a POS model they are the words of the lexicon that a feature can
        // look up, and are not written twice.
        let pos = "litsea-model v1\nlanguage\thebrew\nkind\tpos\ndominance\t0.9\ntags\tNOUN PROPN\n\
                   [boundary]\nKW1:ל 0-\t1.5\n-0.5\n[lexicon]\n.\tNOUN:1\nעיר\tNOUN:3\n\
                   צה\"ל\tPROPN:2\n[tagger]\nWS:עיר\tNOUN\t1\n[end]\n";
        let model = read(pos).unwrap();
        assert_eq!(model.num_words(), 3);
        assert_eq!(model.boundary().words(), ["עיר", "צה\"ל"]);
        assert_eq!(written(&model), pos);
        // A language without these features has none.
        assert_eq!(read(POS).unwrap().num_known_words(), 0);
    }

    #[test]
    fn test_the_same_model_is_written_alike() {
        // Whatever the order of its parts, and without zeros.
        let weights = |features: &[(&str, f64)]| {
            features
                .iter()
                .map(|&(feature, weight)| (feature.to_string(), weight))
                .collect()
        };
        let boundary = weights(&[("UP1:B", 0.5), ("UW1:x", 0.0), ("SY1:an", -1.0)]);
        let rows: [(&str, &[f64]); 3] =
            [("WS:an", &[-1.0, 2.0]), ("R1:x", &[0.0, -0.0]), ("L1:a", &[0.0, 0.125])];
        let lexicon = [
            ("an ninh".to_string(), vec![(Upos::NOUN, 7)]),
            ("an".to_string(), vec![(Upos::VERB, 2), (Upos::NOUN, 3)]),
        ];
        let tagger = TaggerModel::new(vec![Upos::NOUN, Upos::VERB], rows.into_iter(), lexicon, 0.9);
        // A bias of minus zero is a zero too.
        let boundary = BoundaryModel::new(boundary, -0.0);
        let model = Model::new(Language::Vietnamese, boundary, Some(tagger));
        assert_eq!(written(&model), POS);
        assert_eq!(model, read(POS).unwrap());
    }

    #[test]
    fn test_equally_frequent_tags_are_sorted() {
        let text = POS.replace("NOUN:3,VERB:2", "X:2,VERB:9,ADJ:2");
        let model = read(&text).unwrap();
        let entry = &model.tagger().unwrap().lexicon()[0].1;
        assert_eq!(entry[..], [(Upos::VERB, 9), (Upos::ADJ, 2), (Upos::X, 2)]);
    }

    #[test]
    fn test_read_crlf() {
        // A checkout on Windows can change the line endings.
        for text in [SEGMENTATION, POS] {
            assert_eq!(read(&text.replace('\n', "\r\n")).unwrap(), read(text).unwrap());
        }
    }

    #[test]
    fn test_a_truncated_model_is_an_error() {
        // Wherever it is cut off, also inside a line or a character. Only the
        // last line feed can be missing.
        for text in [SEGMENTATION, POS, WORDS] {
            let whole = text.len() - 1;
            assert!(read(&text[..whole]).is_ok());
            let read: Vec<usize> = (0..whole)
                .filter(|&at| Model::from_bytes(&text.as_bytes()[..at]).is_ok())
                .collect();
            assert!(read.is_empty(), "{read:?} of {text:?}");
        }
        let bias = SEGMENTATION.replace("[end]\n", "");
        assert_eq!(message(&bias), "the model ends before '[end]'; the file may be truncated");
        assert_eq!(message(""), "the model is empty");
        for (rest, expected) in [
            ("[words]", "the model ends before '[words]'; the file may be truncated"),
            ("עיר\n", "the [words] section has no [end]; the file may be truncated"),
        ] {
            assert_eq!(message(&WORDS[..WORDS.find(rest).unwrap()]), expected);
        }
        let cases = [
            ("kind", "the model ends before its kind; the file may be truncated"),
            ("[boundary]", "the model ends before '[boundary]'; the file may be truncated"),
            ("0\n[lexicon]", "the [boundary] section has no bias; the file may be truncated"),
            ("[tagger]", "the [lexicon] section has no [tagger]; the file may be truncated"),
            ("WS:an\tVERB", "the [tagger] section has no [end]; the file may be truncated"),
        ];
        for (rest, expected) in cases {
            let at = POS.find(&format!("\n{rest}")).unwrap() + 1;
            assert_eq!(message(&POS[..at]), expected);
        }
    }

    #[test]
    fn test_a_malformed_line_is_an_error() {
        // What is replaced in which model, by what, and the error.
        let cases = [
            (
                SEGMENTATION,
                "language\tjapanese",
                "kind\tpos",
                "2",
                "is there instead of the language",
            ),
            (SEGMENTATION, "japanese", "klingon", "2", "klingon"),
            (SEGMENTATION, "kind\tseg", "kind\t", "3", "the kind is 'mentation'"),
            (
                SEGMENTATION,
                "[boundary]\n",
                "",
                "4",
                "'UW3:は\t1.5' is there instead of '[boundary]'",
            ),
            (SEGMENTATION, "1.5", "x", "5", "'x' is not a weight"),
            (SEGMENTATION, "1.5", "inf", "5", "'inf' is not a weight"),
            (SEGMENTATION, "UW3:は\t1.5", "UW3:は 1.5", "5", "neither a weight nor a bias"),
            (SEGMENTATION, "UW3", "UW5", "6", "'UW4:は' is there twice, or out of order"),
            (SEGMENTATION, "UW3", "UW4", "6", "'UW4:は' is there twice, or out of order"),
            (SEGMENTATION, "\n-0.5", "\nNaN", "8", "'NaN' is neither a weight nor a bias"),
            (SEGMENTATION, "[end]", "1", "9", "'1' is there instead of '[end]'"),
            (SEGMENTATION, "[end]\n", "[end]\n1\n", "10", "'1' is after the end of the model"),
            (POS, "[end]\n", "[end]\n[end]\n", "18", "'[end]' is after the end of the model"),
            // A model of Hebrew needs its words, as one of Turkish does, and no
            // other language has any.
            (WORDS, "[words]\n", "", "8", "'בית' is there instead of '[words]'"),
            (SEGMENTATION, "[end]", "[words]", "9", "'[words]' is there instead of '[end]'"),
            (WORDS, "בית", "עיר", "10", "the word 'עיר' is there twice, or out of order"),
            (WORDS, "בית", "שיר", "10", "the word 'עיר' is there twice, or out of order"),
            (WORDS, "בית", "ב.ת", "9", "'ב.ת' is not a word of letters and digits"),
            (WORDS, "בית", "\"בית", "9", "'\"בית' is not a word of letters and digits"),
            (WORDS, "בית", "", "9", "'' is not a word of letters and digits"),
            (WORDS, "[end]\n", "[end]\nתל\n", "12", "'תל' is after the end of the model"),
            (POS, "0.9", "0.5", "4", "the dominance is '0.5', not in (0.5, 1.0]"),
            (POS, "0.9", "1.1", "4", "the dominance is '1.1'"),
            (POS, "0.9", "NaN", "4", "the dominance is 'NaN'"),
            (POS, "NOUN VERB", "VERB NOUN", "5", "'VERB NOUN' are not UPOS tags, sorted"),
            (POS, "NOUN VERB", "NOUN NOUN", "5", "'NOUN NOUN' are not UPOS tags, sorted"),
            (POS, "NOUN VERB", "NOUN ACTION", "5", "'NOUN ACTION' are not UPOS tags, sorted"),
            (POS, "NOUN VERB", "", "5", "'' are not UPOS tags, sorted"),
            (POS, "[lexicon]\n", "", "10", "is there instead of '[lexicon]'"),
            (POS, "an\tNOUN:3", "\tNOUN:3", "11", "is not a word and its tags"),
            (POS, "an\tNOUN:3,VERB:2", "an", "11", "'an' is not a word and its tags"),
            (
                POS,
                "VERB:2",
                "VERB",
                "11",
                "'VERB' is not a new UPOS tag and how often it occurs",
            ),
            (POS, "VERB:2", "VERB:0", "11", "'VERB:0' is not a new UPOS tag"),
            (POS, "VERB:2", "NOUN:2", "11", "'NOUN:2' is not a new UPOS tag"),
            (POS, "VERB:2", "ACTION:2", "11", "'ACTION:2' is not a new UPOS tag"),
            (POS, "an ninh", "an", "12", "the word 'an' is there twice, or out of order"),
            (POS, "an ninh", "a", "12", "the word 'a' is there twice, or out of order"),
            (POS, "VERB\t0.125", "VERB", "14", "is not a feature, a tag and a weight"),
            (
                POS,
                "VERB\t0.125",
                "VERB\t0.125\t1",
                "14",
                "is not a feature, a tag and a weight",
            ),
            (POS, "0.125", "x", "14", "'x' is not a weight"),
            (POS, "VERB\t0.125", "ADJ\t0.125", "14", "the header does not name the tag 'ADJ'"),
            (
                POS,
                "VERB\t0.125",
                "ACTION\t1",
                "14",
                "the header does not name the tag 'ACTION'",
            ),
            (
                POS,
                "L1:a\t",
                "WS:b\t",
                "15",
                "'WS:an' is there twice for NOUN, or out of order",
            ),
            (
                POS,
                "NOUN\t-1",
                "VERB\t-1",
                "16",
                "'WS:an' is there twice for VERB, or out of order",
            ),
        ];
        let mut failures = Vec::new();
        for (model, old, new, line, expected) in cases {
            assert_eq!(model.matches(old).count(), 1, "{old:?}");
            let message = message(&model.replace(old, new));
            if !message.starts_with(&format!("line {line} of the model: "))
                || !message.contains(expected)
            {
                failures.push(format!("{old:?} -> {new:?}: {message}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_a_feature_of_another_language_is_an_error() {
        // The Japanese do not have the syllables of the Vietnamese, and
        // nobody has the others.
        let cases = [
            (SEGMENTATION, "UW3:は", "SY1:は", "japanese"),
            (SEGMENTATION, "UW3:は", "UW0:は", "japanese"),
            (SEGMENTATION, "UW3:は", "UW3は", "japanese"),
            (SEGMENTATION, "WC1:はO", "WC1:はZ", "japanese"),
            (SEGMENTATION, "UW3:は", "KW1:は 0-", "japanese"),
            (WORDS, "KW1:ל 0-", "KW1:ל 9-", "hebrew"),
            (WORDS, "KW1:ל 0-", "KW3:ל 0-", "hebrew"),
            (POS, "SY1:an", "SY8:an", "vietnamese"),
            (POS, "L1:a", "L0:a", "vietnamese"),
        ];
        for (model, old, new, language) in cases {
            assert_eq!(model.matches(old).count(), 1);
            let message = message(&model.replace(old, new));
            let expected = format!(
                "this version of litsea has no feature '{new}' for {language}; the model may be \
                 one of a newer version"
            );
            assert!(message.ends_with(&expected), "{message}");
        }
    }

    #[test]
    fn test_a_model_of_another_version_is_an_error() {
        let old = [
            "litsea-segmentation v3\nUW3:は\t1.5\n0.5\n",
            "litsea-two-stage v1\n[params]\ndominance\t0.99\n",
            // Without a line for the version, with a feature first.
            "BC1:HH\t-0.5\nUW3:は\t1.5\n0.5\n",
        ];
        for text in old {
            let message = message(text);
            assert!(message.starts_with("the model is one of litsea 0.20 or earlier"), "{message}");
            assert!(message.contains("`litsea train`"), "{message}");
            assert!(is_model(text.as_bytes()));
        }
        let message = message(&POS.replace("v1", "v2"));
        assert!(message.contains("the format 'litsea-model v2'"), "{message}");
        assert!(message.ends_with("use a newer litsea"), "{message}");
        assert!(is_model(b"litsea-model v2"));
    }

    #[test]
    fn test_another_file_is_an_error() {
        for (text, line) in [
            ("これ は テスト です 。\n", "これ は テスト です 。"),
            ("これ\tは\n", "これ\tは"),
            ("3\nB-NOUN\n", "3"),
        ] {
            assert_eq!(
                message(text),
                format!(
                    "the file is not a model: its first line is '{line}', not 'litsea-model v1'"
                )
            );
            assert!(!is_model(text.as_bytes()));
        }
        // A long line is not repeated as a whole.
        assert!(message(&"x".repeat(100_000)).len() < 300);
        let mut bytes = SEGMENTATION.as_bytes().to_vec();
        *bytes.last_mut().unwrap() = 0xFF;
        let error = Model::from_bytes(&bytes).unwrap_err().to_string();
        assert!(error.contains("the model is not UTF-8"), "{error}");
    }

    #[test]
    fn test_pruned() {
        let model = read(SEGMENTATION).unwrap();
        let features = |model: &Model| -> Vec<String> {
            model.boundary().weights().map(|(feature, _)| feature.to_string()).collect()
        };
        let two = model.pruned(2).unwrap();
        assert_eq!(features(&two), ["UW3:は", "WC1:はO"]);
        assert_eq!((two.language(), two.bias()), (Language::Japanese, -0.5));
        assert_eq!(features(&model.pruned(1).unwrap()), ["WC1:はO"]);
        assert_eq!(model.pruned(3).unwrap(), model);
        assert_eq!(model.pruned(usize::MAX).unwrap(), model);
        // The size of a weight counts, not its sign.
        let negative = SEGMENTATION.replace("-0.25", "-9");
        assert_eq!(features(&read(&negative).unwrap().pruned(1).unwrap()), ["UW4:は"]);
        // Of equal weights the first features stay.
        let equal = SEGMENTATION.replace("-0.25", "-1.5");
        assert_eq!(features(&read(&equal).unwrap().pruned(2).unwrap()), ["UW3:は", "WC1:はO"]);

        assert!(matches!(model.pruned(0), Err(LitseaError::InvalidInput(_))));
        let error = read(POS).unwrap().pruned(1).unwrap_err();
        assert!(
            matches!(&error, LitseaError::InvalidInput(m) if m.contains("this is a POS model"))
        );
    }

    #[test]
    fn test_save_and_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.model");
        assert!(matches!(Model::open(&path), Err(LitseaError::Io(_))));
        Model::check_destination(&path).unwrap();
        assert!(!path.exists());
        let model = read(POS).unwrap();
        model.save(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), POS);
        assert_eq!(Model::open(&path).unwrap(), model);
        // A model can be replaced, a corpus not.
        Model::check_destination(&path).unwrap();
        std::fs::write(&path, "これ は テスト です 。\n").unwrap();
        assert!(matches!(Model::check_destination(&path), Err(LitseaError::InvalidInput(_))));
    }

    #[tokio::test]
    async fn test_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.model");
        std::fs::write(&path, POS).unwrap();
        let model = read(POS).unwrap();
        let path = path.to_str().unwrap();
        assert_eq!(Model::load(path).await.unwrap(), model);
        assert_eq!(Model::load(&format!("file://{path}")).await.unwrap(), model);
        assert!(Model::load("ftp://example.com/a.model").await.is_err());
    }
}
