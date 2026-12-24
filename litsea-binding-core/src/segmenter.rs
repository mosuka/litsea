//! The segmenter facade the bindings wrap.

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::sync::{Arc, Mutex, TryLockError};

use litsea::{Language, SegmentBuffer, Segmenter, Upos, UserDictionary};

use crate::error::CoreResult;
use crate::model::{BuiltSegmenter, build_segmenter_with, read_model_uri};
use crate::token::TokenView;

/// A ready-to-use segmenter with a reusable scratch buffer.
///
/// Holds `Arc<Segmenter>` rather than a `Mutex<Segmenter>`: `Segmenter` is
/// `Send + Sync` (pinned by a compile-time assertion in `litsea`) and a
/// segmenter built from a loaded model has its packed tables already
/// compiled, so concurrent `segment` calls only take an internal read lock.
/// The one piece that genuinely needs exclusive access is the
/// [`SegmentBuffer`], so that alone sits behind a `Mutex` - which also keeps
/// this type `Send + Sync`, as PyO3's `#[pyclass]` and napi both require.
/// The buffer only saves allocations, so a call never waits for it: a call
/// that finds it in use runs on a fresh buffer instead (see
/// `with_buffer`).
///
/// Reusing one instance across calls is the intended usage: the buffer
/// reaches a steady state where segmentation and POS tagging allocate only
/// the output strings.
#[derive(Debug)]
pub struct CoreSegmenter {
    /// The underlying segmenter, shareable across threads.
    segmenter: Arc<Segmenter>,
    /// Scratch storage reused by [`Segmenter::segment_into`] and
    /// [`Segmenter::segment_with_pos_into`] while no other call holds it.
    buffer: Mutex<SegmentBuffer>,
    /// Whether the loaded model supports POS tagging.
    has_pos: bool,
}

// `#[pyclass]` (PyO3) and napi class wrappers require `Send + Sync`; keep
// that a compile error rather than a surprise at the binding boundary.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CoreSegmenter>();
};

impl CoreSegmenter {
    /// Builds a segmenter from raw model bytes, detecting the model kind.
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `bytes` - The raw model file contents.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`].
    ///
    /// # Errors
    /// Returns the error from [`build_segmenter_with`] if the bytes are not
    /// a supported model.
    pub fn from_bytes(language: Language, bytes: &[u8]) -> CoreResult<Self> {
        Self::from_bytes_with(language, bytes, None)
    }

    /// Builds a segmenter from raw model bytes with an optional user
    /// dictionary (issue #263).
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `bytes` - The raw model file contents.
    /// * `dictionary` - Words to emit as single tokens (see
    ///   [`crate::model::build_user_dictionary`]), or `None`.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`] with the dictionary attached.
    ///
    /// # Errors
    /// Returns the error from [`build_segmenter_with`] if the bytes are not
    /// a supported model.
    pub fn from_bytes_with(
        language: Language,
        bytes: &[u8],
        dictionary: Option<UserDictionary>,
    ) -> CoreResult<Self> {
        Ok(Self::from_built(build_segmenter_with(language, bytes, dictionary)?))
    }

    /// Builds a segmenter from a model file on the local filesystem.
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `path` - Path to the model file.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`].
    ///
    /// # Errors
    /// Returns an I/O error if the file cannot be read, or the error from
    /// [`build_segmenter_with`] if its contents are not a supported model.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_path(language: Language, path: &Path) -> CoreResult<Self> {
        Self::from_path_with(language, path, None)
    }

    /// Builds a segmenter from a model file with an optional user
    /// dictionary (issue #263).
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `path` - Path to the model file.
    /// * `dictionary` - Words to emit as single tokens, or `None`.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`] with the dictionary attached.
    ///
    /// # Errors
    /// The same errors as [`CoreSegmenter::from_path`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_path_with(
        language: Language,
        path: &Path,
        dictionary: Option<UserDictionary>,
    ) -> CoreResult<Self> {
        let bytes = crate::model::read_model_file(path)?;
        Self::from_bytes_with(language, &bytes, dictionary)
    }

    /// Builds a segmenter from a model URI.
    ///
    /// Accepts a filesystem path, `file://<path>`, or - with the
    /// `remote_model` feature - an `http(s)://` URL. The bytes are fetched
    /// once and then dispatched on the detected model kind.
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `uri` - The model URI.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`].
    ///
    /// # Errors
    /// Returns an error if the URI cannot be resolved or its contents are
    /// not a supported model.
    pub async fn from_uri(language: Language, uri: &str) -> CoreResult<Self> {
        Self::from_uri_with(language, uri, None).await
    }

    /// Builds a segmenter from a model URI with an optional user dictionary
    /// (issue #263).
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `uri` - The model URI.
    /// * `dictionary` - Words to emit as single tokens, or `None`.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`] with the dictionary attached.
    ///
    /// # Errors
    /// The same errors as [`CoreSegmenter::from_uri`].
    pub async fn from_uri_with(
        language: Language,
        uri: &str,
        dictionary: Option<UserDictionary>,
    ) -> CoreResult<Self> {
        let bytes = read_model_uri(uri).await?;
        Self::from_bytes_with(language, &bytes, dictionary)
    }

    /// Builds a segmenter from a model URI, blocking until it is loaded.
    ///
    /// For host languages without an event loop. Bindings that have one
    /// (Node.js, WASM) should await [`CoreSegmenter::from_uri`] instead.
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `uri` - The model URI.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`].
    ///
    /// # Errors
    /// Returns an error if called from inside an async runtime, if the URI
    /// cannot be resolved, or if its contents are not a supported model.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_uri_blocking(language: Language, uri: &str) -> CoreResult<Self> {
        Self::from_uri_blocking_with(language, uri, None)
    }

    /// Builds a segmenter from a model URI with an optional user dictionary
    /// (issue #263), blocking until it is loaded.
    ///
    /// # Arguments
    /// * `language` - The language the model was trained for.
    /// * `uri` - The model URI.
    /// * `dictionary` - Words to emit as single tokens, or `None`.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`] with the dictionary attached.
    ///
    /// # Errors
    /// The same errors as [`CoreSegmenter::from_uri_blocking`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_uri_blocking_with(
        language: Language,
        uri: &str,
        dictionary: Option<UserDictionary>,
    ) -> CoreResult<Self> {
        crate::runtime::block_on(Self::from_uri_with(language, uri, dictionary))?
    }

    /// Wraps an already-built segmenter.
    ///
    /// # Arguments
    /// * `built` - The segmenter and its POS capability.
    ///
    /// # Returns
    /// The new [`CoreSegmenter`].
    fn from_built(built: BuiltSegmenter) -> Self {
        Self {
            segmenter: Arc::new(built.segmenter),
            buffer: Mutex::new(SegmentBuffer::new()),
            has_pos: built.has_pos,
        }
    }

    /// Returns the language this segmenter was built for.
    ///
    /// # Returns
    /// The [`Language`] passed at construction time.
    #[must_use]
    pub fn language(&self) -> Language {
        self.segmenter.language()
    }

    /// Returns whether POS tagging is available.
    ///
    /// # Returns
    /// `true` when the loaded model is a two-stage POS model.
    #[must_use]
    pub fn has_pos(&self) -> bool {
        self.has_pos
    }

    /// Returns the underlying segmenter.
    ///
    /// Bindings need this for the parts of the `litsea` API this facade does
    /// not wrap, such as `litsea::evaluation`.
    ///
    /// # Returns
    /// A shared reference to the wrapped [`Segmenter`].
    #[must_use]
    pub fn segmenter(&self) -> &Arc<Segmenter> {
        &self.segmenter
    }

    /// Splits a sentence into tokens.
    ///
    /// # Arguments
    /// * `text` - The sentence to segment.
    ///
    /// # Returns
    /// The tokens, in order. An empty input yields an empty vector.
    #[must_use]
    pub fn segment(&self, text: &str) -> Vec<String> {
        self.with_buffer(|segmenter, buffer| {
            segmenter
                .segment_into(text, buffer)
                .iter()
                .map(|&(start, end)| text[start..end].to_string())
                .collect()
        })
    }

    /// Splits several sentences into tokens, reusing one scratch buffer.
    ///
    /// # Arguments
    /// * `texts` - The sentences to segment.
    ///
    /// # Returns
    /// One token vector per input sentence, in input order.
    #[must_use]
    pub fn segment_batch<S: AsRef<str>>(&self, texts: &[S]) -> Vec<Vec<String>> {
        self.with_buffer(|segmenter, buffer| {
            texts
                .iter()
                .map(|text| {
                    let text = text.as_ref();
                    segmenter
                        .segment_into(text, buffer)
                        .iter()
                        .map(|&(start, end)| text[start..end].to_string())
                        .collect()
                })
                .collect()
        })
    }

    /// Splits a sentence into tokens carrying byte offsets.
    ///
    /// # Arguments
    /// * `text` - The sentence to segment.
    ///
    /// # Returns
    /// The tokens with `pos` set to `None`.
    #[must_use]
    pub fn segment_tokens(&self, text: &str) -> Vec<TokenView> {
        self.with_buffer(|segmenter, buffer| {
            segmenter
                .segment_into(text, buffer)
                .iter()
                .map(|&(start, end)| TokenView::new(&text[start..end], start, end, None))
                .collect()
        })
    }

    /// Splits a sentence into tokens and tags each with a UPOS tag.
    ///
    /// # Arguments
    /// * `text` - The sentence to segment and tag.
    ///
    /// # Returns
    /// The tagged tokens, with byte offsets into `text`.
    ///
    /// # Errors
    /// Returns an [`crate::ErrorKind::PosUnavailable`] error when the
    /// segmenter was built from a segmentation-only model.
    pub fn segment_with_pos(&self, text: &str) -> CoreResult<Vec<TokenView>> {
        self.with_buffer(|segmenter, buffer| Self::tagged_views(segmenter, text, buffer))
    }

    /// Splits and tags several sentences, reusing one scratch buffer.
    ///
    /// # Arguments
    /// * `texts` - The sentences to segment and tag.
    ///
    /// # Returns
    /// One tagged-token vector per input sentence, in input order.
    ///
    /// # Errors
    /// Returns an [`crate::ErrorKind::PosUnavailable`] error when the
    /// segmenter was built from a segmentation-only model.
    pub fn segment_with_pos_batch<S: AsRef<str>>(
        &self,
        texts: &[S],
    ) -> CoreResult<Vec<Vec<TokenView>>> {
        self.with_buffer(|segmenter, buffer| {
            texts
                .iter()
                .map(|text| Self::tagged_views(segmenter, text.as_ref(), buffer))
                .collect()
        })
    }

    /// Segments several sentences and lends the byte ranges of their tokens,
    /// and their tags, to a closure.
    ///
    /// For the bindings that copy the tokens into memory of their own (the C
    /// API and the JNI layer): no string is made for a token. One scratch
    /// buffer serves the whole call.
    ///
    /// # Arguments
    /// * `texts` - The sentences to segment.
    /// * `with_pos` - Whether to tag the tokens too.
    /// * `visit` - Called once per sentence, in input order, with its byte
    ///   ranges, which tile the sentence without gaps or overlaps, and with
    ///   one tag per range when `with_pos` is `true`, otherwise `None`.
    ///
    /// # Returns
    /// `()` once every sentence has been visited.
    ///
    /// # Errors
    /// Returns an [`crate::ErrorKind::PosUnavailable`] error when `with_pos`
    /// is `true` and the segmenter was built from a segmentation-only model.
    pub fn visit_tokens<S: AsRef<str>>(
        &self,
        texts: &[S],
        with_pos: bool,
        mut visit: impl FnMut(&[(usize, usize)], Option<&[Upos]>),
    ) -> CoreResult<()> {
        self.with_buffer(|segmenter, buffer| {
            for text in texts {
                let text = text.as_ref();
                if with_pos {
                    let (ranges, tags) = segmenter.segment_with_pos_into(text, buffer)?;
                    visit(ranges, Some(tags));
                } else {
                    visit(segmenter.segment_into(text, buffer), None);
                }
            }
            Ok(())
        })
    }

    /// Segments and tags `text` in `buffer` and builds its token views.
    ///
    /// The offsets are the byte ranges [`Segmenter::segment_with_pos_into`]
    /// returns, which tile `text` without gaps or overlaps;
    /// `test_pos_offsets_slice_the_input` pins that.
    ///
    /// # Arguments
    /// * `segmenter` - The segmenter to run.
    /// * `text` - The sentence to segment and tag.
    /// * `buffer` - The scratch buffer to run in.
    ///
    /// # Returns
    /// The tagged tokens, with byte offsets into `text`.
    ///
    /// # Errors
    /// Returns an [`crate::ErrorKind::PosUnavailable`] error when the
    /// segmenter was built from a segmentation-only model.
    fn tagged_views(
        segmenter: &Segmenter,
        text: &str,
        buffer: &mut SegmentBuffer,
    ) -> CoreResult<Vec<TokenView>> {
        let (ranges, tags) = segmenter.segment_with_pos_into(text, buffer)?;
        Ok(ranges
            .iter()
            .zip(tags)
            .map(|(&(start, end), &pos)| TokenView::new(&text[start..end], start, end, Some(pos)))
            .collect())
    }

    /// Runs `f` with the segmenter and a scratch buffer: the shared one if
    /// no other call holds it, otherwise a fresh one.
    ///
    /// The buffer only saves allocations: every call clears the parts of it
    /// it uses before writing them, so no output depends on which buffer a
    /// call gets, and a call never waits for another to release it. A batch
    /// call holds the shared buffer for the whole batch; calls made
    /// meanwhile allocate their own.
    ///
    /// A panic in a previous call may have poisoned the mutex; for the same
    /// reason, using the buffer anyway is safe.
    ///
    /// # Arguments
    /// * `f` - The closure to run.
    ///
    /// # Returns
    /// Whatever `f` returns.
    fn with_buffer<R>(&self, f: impl FnOnce(&Segmenter, &mut SegmentBuffer) -> R) -> R {
        match self.buffer.try_lock() {
            Ok(mut guard) => f(&self.segmenter, &mut guard),
            Err(TryLockError::Poisoned(poisoned)) => f(&self.segmenter, &mut poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => f(&self.segmenter, &mut SegmentBuffer::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Path to a bundled model in the repository's `models/` directory.
    fn model_path(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join("models")
            .join(name)
    }

    /// The bundled segmentation models and a sentence for each.
    fn segmentation_cases() -> Vec<(Language, &'static str, &'static str)> {
        vec![
            (Language::Japanese, "japanese.model", "すもももももももものうち"),
            (Language::Chinese, "chinese.model", "我喜欢吃中国菜。"),
            (Language::Korean, "korean.model", "안녕하세요 반갑습니다"),
            (
                Language::English,
                "english.model",
                "The quick brown fox jumps over the lazy dog.",
            ),
            (Language::Thai, "thai.model", "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น"),
            (Language::ClassicalChinese, "classical_chinese.model", "子曰君子不器"),
            (Language::Vietnamese, "vietnamese.model", "Hôm nay trời đẹp quá."),
            (Language::Cantonese, "cantonese.model", "我哋今日去飲茶。"),
            (Language::Lao, "lao.model", "ພວກເຮົາໄປໂຮງຮຽນ"),
            (Language::French, "french.model", "Je suis allé au marché."),
        ]
    }

    #[test]
    fn test_segment_matches_litsea_for_every_language() {
        for (language, model, sentence) in segmentation_cases() {
            let core = CoreSegmenter::from_path(language, &model_path(model)).unwrap();
            let expected = core.segmenter().segment(sentence);
            assert_eq!(
                core.segment(sentence),
                expected,
                "{language} output diverged from Segmenter::segment"
            );
            assert!(!core.has_pos(), "{model} is a segmentation-only model");
            assert_eq!(core.language(), language);
        }
    }

    #[test]
    fn test_segment_batch_matches_single_calls() {
        let core =
            CoreSegmenter::from_path(Language::Japanese, &model_path("japanese.model")).unwrap();
        let sentences = [
            "すもももももももものうち",
            "隣の客はよく柿食う客だ",
            "",
            "東京都から神奈川県へ引っ越した",
        ];

        let batched = core.segment_batch(&sentences);
        let one_by_one: Vec<Vec<String>> = sentences.iter().map(|s| core.segment(s)).collect();

        assert_eq!(batched, one_by_one);
        assert!(batched[2].is_empty(), "an empty sentence yields no tokens");
    }

    #[test]
    fn test_segment_tokens_offsets_slice_the_input() {
        for (language, model, sentence) in segmentation_cases() {
            let core = CoreSegmenter::from_path(language, &model_path(model)).unwrap();
            let tokens = core.segment_tokens(sentence);

            let mut expected_start = 0;
            for token in &tokens {
                assert_eq!(
                    token.byte_start, expected_start,
                    "{language}: tokens must tile the input without gaps"
                );
                assert_eq!(
                    &sentence[token.byte_start..token.byte_end],
                    token.surface,
                    "{language}: offsets must slice back to the surface"
                );
                expected_start = token.byte_end;
            }
            assert_eq!(
                expected_start,
                sentence.len(),
                "{language}: tokens must cover the whole sentence"
            );
        }
    }

    #[test]
    fn test_pos_offsets_slice_the_input() {
        // Korean, Thai and Vietnamese are the interesting cases: their
        // corpora preserve spaces, so a drifting offset would show up here
        // first; the Vietnamese sentence also has a run of two spaces. The
        // Classical Chinese and Cantonese sentences hold a 4-byte character.
        for (language, model, sentence) in [
            (Language::Japanese, "japanese_pos.model", "すもももももももものうち"),
            (Language::Korean, "korean_pos.model", "안녕하세요 반갑습니다"),
            (Language::Thai, "thai_pos.model", "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น"),
            (Language::ClassicalChinese, "classical_chinese_pos.model", "其\u{2365C}也子曰"),
            (Language::Vietnamese, "vietnamese_pos.model", "Hôm nay  trời đẹp quá."),
            (Language::Cantonese, "cantonese_pos.model", "佢\u{20FEA}咗一聲"),
            (Language::Lao, "lao_pos.model", "ວຽງຈັນ ເປັນນະຄອນຫຼວງຂອງປະເທດລາວ"),
            (Language::French, "french_pos.model", "Je suis allé au marché."),
        ] {
            let core = CoreSegmenter::from_path(language, &model_path(model)).unwrap();
            assert!(core.has_pos());

            let tokens = core.segment_with_pos(sentence).unwrap();
            assert!(!tokens.is_empty());

            let mut expected_start = 0;
            for token in &tokens {
                assert_eq!(token.byte_start, expected_start, "{language}: gap in offsets");
                assert_eq!(
                    &sentence[token.byte_start..token.byte_end],
                    token.surface,
                    "{language}: offsets must slice back to the surface"
                );
                assert!(token.pos.is_some(), "{language}: every token must be tagged");
                expected_start = token.byte_end;
            }
            assert_eq!(expected_start, sentence.len());
        }
    }

    #[test]
    fn test_pos_output_matches_litsea() {
        let core = CoreSegmenter::from_path(Language::Japanese, &model_path("japanese_pos.model"))
            .unwrap();
        let sentence = "すもももももももものうち";

        let expected = core.segmenter().segment_with_pos(sentence).unwrap();
        let actual = core.segment_with_pos(sentence).unwrap();

        assert_eq!(actual.len(), expected.len());
        for (token, (surface, pos)) in actual.iter().zip(expected.iter()) {
            assert_eq!(&token.surface, surface);
            assert_eq!(token.pos, Some(*pos));
        }
    }

    #[test]
    fn test_pos_on_segmentation_model_is_a_typed_error() {
        let core =
            CoreSegmenter::from_path(Language::Japanese, &model_path("japanese.model")).unwrap();
        let error = core.segment_with_pos("すもも").unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::PosUnavailable);
    }

    #[test]
    fn test_pos_batch_matches_single_calls() {
        let core = CoreSegmenter::from_path(Language::Japanese, &model_path("japanese_pos.model"))
            .unwrap();
        let sentences = ["すもももももももものうち", "隣の客はよく柿食う客だ"];

        let batched = core.segment_with_pos_batch(&sentences).unwrap();
        let one_by_one: Vec<Vec<TokenView>> =
            sentences.iter().map(|s| core.segment_with_pos(s).unwrap()).collect();

        assert_eq!(batched, one_by_one);
    }

    #[test]
    fn test_from_bytes_and_from_uri_agree_with_from_path() {
        let path = model_path("japanese.model");
        let sentence = "すもももももももものうち";

        let from_path = CoreSegmenter::from_path(Language::Japanese, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let from_bytes = CoreSegmenter::from_bytes(Language::Japanese, &bytes).unwrap();
        let from_uri =
            CoreSegmenter::from_uri_blocking(Language::Japanese, &path.display().to_string())
                .unwrap();

        assert_eq!(from_path.segment(sentence), from_bytes.segment(sentence));
        assert_eq!(from_path.segment(sentence), from_uri.segment(sentence));
    }

    #[test]
    fn test_shared_across_threads() {
        let core = Arc::new(
            CoreSegmenter::from_path(Language::Japanese, &model_path("japanese.model")).unwrap(),
        );
        let sentence = "すもももももももものうち";
        let expected = core.segment(sentence);

        let handles: Vec<_> = (0..4)
            .map(|_| {
                let core = Arc::clone(&core);
                std::thread::spawn(move || core.segment(sentence))
            })
            .collect();

        for handle in handles {
            assert_eq!(handle.join().unwrap(), expected);
        }
    }

    /// Collects what [`CoreSegmenter::visit_tokens`] lends as token views.
    ///
    /// # Arguments
    /// * `core` - The segmenter.
    /// * `texts` - The sentences to segment.
    /// * `with_pos` - Whether to tag the tokens too.
    ///
    /// # Returns
    /// The token views of each visited sentence, in the order of the visits.
    ///
    /// # Errors
    /// Returns the error of [`CoreSegmenter::visit_tokens`].
    fn visited(
        core: &CoreSegmenter,
        texts: &[&str],
        with_pos: bool,
    ) -> CoreResult<Vec<Vec<TokenView>>> {
        let mut sentences = Vec::new();
        core.visit_tokens(texts, with_pos, |ranges, tags| {
            assert_eq!(tags.map(<[Upos]>::len), with_pos.then_some(ranges.len()));
            let text = texts[sentences.len()];
            let views = ranges.iter().enumerate().map(|(index, &(start, end))| TokenView {
                surface: text[start..end].to_owned(),
                pos: tags.map(|tags| tags[index]),
                byte_start: start,
                byte_end: end,
            });
            sentences.push(views.collect());
        })?;
        Ok(sentences)
    }

    #[test]
    fn test_visit_tokens_matches_the_owned_tokens() {
        let core = CoreSegmenter::from_path(Language::Japanese, &model_path("japanese_pos.model"))
            .unwrap();
        // An empty sentence is visited too, with no ranges.
        let sentences = ["隣の客はよく柿食う客だ", "", "すもも"];

        let untagged: Vec<Vec<TokenView>> =
            sentences.iter().map(|text| core.segment_tokens(text)).collect();
        assert_eq!(visited(&core, &sentences, false).unwrap(), untagged);
        assert_eq!(
            visited(&core, &sentences, true).unwrap(),
            core.segment_with_pos_batch(&sentences).unwrap()
        );
        assert!(visited(&core, &[], true).unwrap().is_empty());
    }

    #[test]
    fn test_visit_tokens_with_pos_on_segmentation_model_is_a_typed_error() {
        let core =
            CoreSegmenter::from_path(Language::Japanese, &model_path("japanese.model")).unwrap();
        let error = visited(&core, &["すもも"], true).unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::PosUnavailable);
        assert_eq!(visited(&core, &["すもも"], false).unwrap().len(), 1);
    }

    /// The sentences the buffer tests segment: a long one, then a short one,
    /// so that a reused buffer carries a longer sentence's data into a
    /// shorter one.
    const BUFFER_TEST_SENTENCES: [&str; 2] = ["隣の客はよく柿食う客だ", "すもも"];

    /// A call that runs in the scratch buffer, rendering its output.
    type BufferCall = fn(&CoreSegmenter) -> String;

    /// Every call that runs in the scratch buffer, by name, each rendering
    /// its output for comparison. The calls need a POS model.
    ///
    /// # Returns
    /// One `(call name, call)` pair per method.
    fn buffer_calls() -> Vec<(&'static str, BufferCall)> {
        const LONG: &str = BUFFER_TEST_SENTENCES[0];
        vec![
            ("segment", |core| format!("{:?}", core.segment(LONG))),
            ("segment_batch", |core| {
                format!("{:?}", core.segment_batch(&BUFFER_TEST_SENTENCES))
            }),
            ("segment_tokens", |core| format!("{:?}", core.segment_tokens(LONG))),
            ("segment_with_pos", |core| format!("{:?}", core.segment_with_pos(LONG).unwrap())),
            ("segment_with_pos_batch", |core| {
                format!("{:?}", core.segment_with_pos_batch(&BUFFER_TEST_SENTENCES).unwrap())
            }),
            ("visit_tokens", |core| {
                format!("{:?}", visited(core, &BUFFER_TEST_SENTENCES, true).unwrap())
            }),
        ]
    }

    #[test]
    fn test_calls_do_not_wait_for_a_held_buffer() {
        let core = Arc::new(
            CoreSegmenter::from_path(Language::Japanese, &model_path("japanese_pos.model"))
                .unwrap(),
        );
        let calls = buffer_calls();
        let expected: Vec<String> = calls.iter().map(|(_, call)| call(&core)).collect();

        // Hold the shared buffer, as a long batch call would, and run every
        // call on its own thread meanwhile. A call that waits for the buffer
        // cannot answer before the deadline; the threads finish once the
        // guard is dropped.
        let guard = core.buffer.lock().unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        let handles: Vec<_> = calls
            .iter()
            .enumerate()
            .map(|(index, &(_, call))| {
                let (core, sender) = (Arc::clone(&core), sender.clone());
                std::thread::spawn(move || sender.send((index, call(&core))).unwrap())
            })
            .collect();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut answers: Vec<Option<String>> = vec![None; calls.len()];
        while answers.iter().any(Option::is_none) {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match receiver.recv_timeout(left) {
                Ok((index, output)) => answers[index] = Some(output),
                Err(_) => break,
            }
        }
        drop(guard);
        for handle in handles {
            handle.join().unwrap();
        }

        let waited: Vec<&str> = calls
            .iter()
            .zip(&answers)
            .filter(|(_, answer)| answer.is_none())
            .map(|(&(name, _), _)| name)
            .collect();
        assert!(waited.is_empty(), "calls that waited for the held buffer: {waited:?}");
        for ((name, _), (answer, expected)) in calls.iter().zip(answers.iter().zip(&expected)) {
            assert_eq!(answer.as_ref(), Some(expected), "{name}: output on a fresh buffer");
        }
    }

    #[test]
    fn test_poisoned_buffer_still_serves_calls() {
        let core = CoreSegmenter::from_path(Language::Japanese, &model_path("japanese_pos.model"))
            .unwrap();
        let calls = buffer_calls();
        let expected: Vec<String> = calls.iter().map(|(_, call)| call(&core)).collect();

        // A call that panics while it holds the buffer poisons the mutex.
        std::thread::scope(|scope| {
            let panicked = scope
                .spawn(|| {
                    let _guard = core.buffer.lock().unwrap();
                    panic!("a call panics while it holds the buffer");
                })
                .join();
            assert!(panicked.is_err());
        });
        assert!(core.buffer.is_poisoned());

        for ((name, call), expected) in calls.iter().zip(&expected) {
            assert_eq!(&call(&core), expected, "{name}: output after the buffer was poisoned");
        }
    }

    #[test]
    fn test_user_dictionary_matches_litsea_for_every_constructor() {
        // #263: the three loaders attach the dictionary alike, and the
        // output equals `litsea::Segmenter` carrying the same dictionary.
        let path = model_path("japanese.model");
        let words = ["雪だるま", "新幹線"];
        let sentence = "雪だるまと新幹線";
        let dictionary = || crate::model::build_user_dictionary(&words, None).unwrap();

        let plain = CoreSegmenter::from_path(Language::Japanese, &path).unwrap();
        let from_path =
            CoreSegmenter::from_path_with(Language::Japanese, &path, dictionary()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let from_bytes =
            CoreSegmenter::from_bytes_with(Language::Japanese, &bytes, dictionary()).unwrap();
        let from_uri = CoreSegmenter::from_uri_blocking_with(
            Language::Japanese,
            &path.display().to_string(),
            dictionary(),
        )
        .unwrap();

        let expected = from_path.segmenter().segment(sentence);
        assert!(expected.iter().any(|w| w == "雪だるま"), "{expected:?}");
        assert!(expected.iter().any(|w| w == "新幹線"), "{expected:?}");
        assert_ne!(expected, plain.segment(sentence), "the dictionary must change the output");
        assert_eq!(from_path.segment(sentence), expected);
        assert_eq!(from_bytes.segment(sentence), expected);
        assert_eq!(from_uri.segment(sentence), expected);
        assert!(from_path.segmenter().user_dictionary().is_some());
        assert!(plain.segmenter().user_dictionary().is_none());
        assert_eq!(from_path.segment_tokens(sentence)[0].surface, "雪だるま");
    }

    #[test]
    fn test_user_dictionary_applies_to_pos_model() {
        let dictionary = crate::model::build_user_dictionary(&["雪だるま"], None).unwrap();
        let core = CoreSegmenter::from_path_with(
            Language::Japanese,
            &model_path("japanese_pos.model"),
            dictionary,
        )
        .unwrap();
        assert!(core.has_pos());
        let tokens = core.segment_with_pos("雪だるまを作る").unwrap();
        assert_eq!(tokens[0].surface, "雪だるま");
        assert!(tokens[0].pos.is_some());
        assert_eq!(core.segment("雪だるまを作る")[0], "雪だるま");
    }

    #[test]
    fn test_user_dictionary_tags_match_litsea() {
        // #264: the tags reach CoreSegmenter::segment_with_pos exactly as
        // litsea::Segmenter returns them.
        let word_tags = [("チャットGPT", "PROPN"), ("ポケモン", "PROPN")];
        let dictionary =
            || crate::model::build_user_dictionary_with_tags::<&str, _, _>(&[], &word_tags, None);
        let path = model_path("japanese_pos.model");
        let core = CoreSegmenter::from_path_with(Language::Japanese, &path, dictionary().unwrap())
            .unwrap();
        let mut learner = litsea::TwoStageLearner::new();
        learner.load_model_from_path(&path).unwrap();
        let reference = litsea::Segmenter::with_two_stage_learner(Language::Japanese, learner)
            .with_user_dictionary(dictionary().unwrap().unwrap());
        for sentence in ["チャットGPTに聞く", "ポケモンを集める", "これはテストです。"]
        {
            let tokens = core.segment_with_pos(sentence).unwrap();
            let expected = reference.segment_with_pos(sentence).unwrap();
            let got: Vec<(String, litsea::Upos)> =
                tokens.into_iter().map(|t| (t.surface, t.pos.unwrap())).collect();
            assert_eq!(got, expected, "{sentence}");
        }
        let tokens = core.segment_with_pos("チャットGPTに聞く").unwrap();
        assert_eq!(tokens[0].surface, "チャットGPT");
        assert_eq!(tokens[0].pos, Some(litsea::Upos::PROPN));
    }

    #[test]
    fn test_user_dictionary_gate_is_honored() {
        // Gate 0 applies a word only where the model already agrees;
        // japanese.model splits 雪だるま, so the output stays the model's.
        let path = model_path("japanese.model");
        let sentence = "雪だるまを作る";
        let plain = CoreSegmenter::from_path(Language::Japanese, &path).unwrap();
        let gated = CoreSegmenter::from_path_with(
            Language::Japanese,
            &path,
            crate::model::build_user_dictionary(&["雪だるま"], Some(0.0)).unwrap(),
        )
        .unwrap();
        let open = CoreSegmenter::from_path_with(
            Language::Japanese,
            &path,
            crate::model::build_user_dictionary(&["雪だるま"], None).unwrap(),
        )
        .unwrap();
        assert_eq!(gated.segment(sentence), plain.segment(sentence));
        assert_eq!(open.segment(sentence)[0], "雪だるま");
    }
}
