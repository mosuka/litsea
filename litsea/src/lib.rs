//! Litsea is an extremely compact word segmentation and POS tagging library implemented in Rust.
//!
//! A [`Segmenter`] finds the words of a text with a [`Model`], and with a POS
//! model also their Universal POS (UPOS) tags. The model says which language
//! it is for. Litsea comes with models for every language it supports, and
//! [`train`] makes new ones from a [`Corpus`].
//!
//! ```
//! use std::path::Path;
//!
//! use litsea::{Model, Segmenter};
//!
//! let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
//! let segmenter = Segmenter::new(Model::open(&models.join("japanese_pos.model"))?);
//! assert_eq!(segmenter.segment("これはテストです。"), ["これ", "は", "テスト", "です", "。"]);
//! for (word, tag) in segmenter.segment_with_pos("これはテストです。")? {
//!     println!("{word}\t{tag}");
//! }
//! # Ok::<(), litsea::LitseaError>(())
//! ```
//!
//! # Supported Languages
//! Japanese, Chinese, Korean, English and others: [`Language`] has a variant
//! for each, and [`Language::ALL`] lists them.

mod adaboost;
pub mod corpus;
mod emoji;
pub mod error;
pub mod evaluation;
mod features;
mod known_words;
pub mod language;
pub mod metrics;
pub mod model;
#[cfg(not(target_arch = "wasm32"))]
mod model_file;
mod model_io;
mod normalize;
mod packed_model;
mod packed_two_stage;
mod perceptron;
pub mod segmenter;
mod syllable;
pub mod train;
mod trie;
pub mod upos;
pub mod user_dictionary;
mod whole_word;
mod word_features;

#[cfg(test)]
#[path = "../tests/common/bundled.rs"]
mod bundled;

pub use corpus::{Corpus, CorpusFormat, CorpusWord, ParseCorpusFormatError};
pub use error::{LitseaError, Result};
pub use evaluation::{PosMetrics, SegmentationMetrics};
pub use language::{Language, ParseLanguageError};
pub use metrics::{BinaryMetrics, MulticlassMetrics, TwoStageMetrics};
pub use model::{Model, ModelKind};
pub use segmenter::{SegmentBuffer, Segmenter};
pub use train::{ParseTwoStageFeatureSetError, TwoStageFeatureSet};
pub use upos::{ParseUposError, Upos};
pub use user_dictionary::UserDictionary;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the version of the litsea crate: the `CARGO_PKG_VERSION` it was
/// built with.
#[must_use]
pub fn version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        let v = version();
        assert!(!v.is_empty());
        assert_eq!(v, env!("CARGO_PKG_VERSION"));
    }
}
