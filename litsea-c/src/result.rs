//! The tokens of the texts of a call.

use litsea_binding_core::{CoreResult, CoreSegmenter};

use crate::LitseaStr;
use crate::handle::free;
use crate::upos::{LITSEA_UPOS_NONE, LitseaUpos, number_of};

/// A token.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaToken {
    /// The text of the token. It is valid until the result is freed, as the
    /// result has a copy of the texts.
    pub surface: LitseaStr,
    /// Where the token starts in the text that was passed, in bytes. The
    /// tokens cover the text without gaps: the first one starts at 0, and
    /// each starts where the one before it ends.
    pub byte_start: usize,
    /// Where the token ends in the text that was passed, in bytes.
    pub byte_end: usize,
    /// The tag, or `LITSEA_UPOS_NONE` when tags were not asked for.
    pub pos: LitseaUpos,
}

/// The tokens of one text: `len` tokens at `ptr`. They are valid until the
/// result is freed. `ptr` is null, with a `len` of 0, when there is none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LitseaTokens {
    /// The first token, or null when there is none.
    pub ptr: *const LitseaToken,
    /// The number of tokens.
    pub len: usize,
}

impl LitseaTokens {
    /// The value that stands for no tokens.
    const NONE: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
    };
}

// The layout is part of the binary interface: a change here goes with a new
// LITSEA_ABI_VERSION. The C tests assert the same sizes and offsets.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    size_of::<LitseaStr>() == 16
        && size_of::<LitseaToken>() == 40
        && size_of::<LitseaTokens>() == 16
);

/// What a segmentation gives: the tokens of each text of the call. Freed with
/// `litsea_result_free`.
#[derive(Debug)]
pub struct LitseaResult {
    /// A copy of the texts, one after the other, which the surfaces of
    /// `tokens` point into. Nothing changes it once the tokens are made.
    _texts: String,
    /// The tokens of all the texts, in their order.
    tokens: Vec<LitseaToken>,
    /// For each text, where its tokens end in `tokens`.
    ends: Vec<usize>,
}

// SAFETY: the pointers in `tokens` point into `_texts`, which the result owns
// and nothing writes, so a result can move between threads and be read by
// several.
unsafe impl Send for LitseaResult {}
// SAFETY: as above.
unsafe impl Sync for LitseaResult {}

impl LitseaResult {
    /// Segments texts.
    ///
    /// # Arguments
    ///
    /// * `segmenter` - The segmenter.
    /// * `texts` - The texts.
    /// * `with_pos` - Whether to tag the tokens.
    ///
    /// # Returns
    ///
    /// The tokens of each text, or a pos-unavailable error when tags are
    /// asked of a model without them.
    pub(crate) fn new(
        segmenter: &CoreSegmenter,
        texts: &[&str],
        with_pos: bool,
    ) -> CoreResult<Self> {
        // The copy is whole before a pointer into it is made, so that it does
        // not move afterwards.
        let copy = texts.concat();
        let mut starts = Vec::with_capacity(texts.len());
        let mut start = 0;
        for text in texts {
            starts.push(start);
            start += text.len();
        }

        let mut tokens = Vec::new();
        let mut ends = Vec::with_capacity(texts.len());
        segmenter.visit_tokens(texts, with_pos, |ranges, tags| {
            let text = &copy[starts[ends.len()]..];
            tokens.reserve(ranges.len());
            for (index, &(byte_start, byte_end)) in ranges.iter().enumerate() {
                tokens.push(LitseaToken {
                    surface: LitseaStr::borrow(&text[byte_start..byte_end]),
                    byte_start,
                    byte_end,
                    pos: tags.map_or(LITSEA_UPOS_NONE, |tags| number_of(tags[index])),
                });
            }
            ends.push(tokens.len());
        })?;
        Ok(Self {
            _texts: copy,
            tokens,
            ends,
        })
    }

    /// The tokens of a text.
    ///
    /// # Arguments
    ///
    /// * `index` - The number of the text, from 0.
    ///
    /// # Returns
    ///
    /// The tokens, or `None` when there is no such text.
    fn tokens_of(&self, index: usize) -> Option<&[LitseaToken]> {
        let end = *self.ends.get(index)?;
        let start = if index == 0 { 0 } else { self.ends[index - 1] };
        Some(&self.tokens[start..end])
    }
}

/// Frees a result, and with it its tokens and their surfaces. Null does
/// nothing.
///
/// # Safety
///
/// `result` is null or a result that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_result_free(result: *mut LitseaResult) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(result) };
    })
}

/// The number of texts a result has the tokens of: 1 after the segmentation
/// of one text, and that of the texts after a batch. 0 for null.
///
/// # Safety
///
/// `result` is null or a result that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_result_len(result: *const LitseaResult) -> usize {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { result.as_ref() }.map_or(0, |result| result.ends.len())
    })
}

/// The tokens of the text number `index`, from 0, of a result. They are valid
/// until the result is freed. No tokens for null, for an index past the last
/// text, and for an empty text.
///
/// # Safety
///
/// `result` is null or a result that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_result_tokens(
    result: *const LitseaResult,
    index: usize,
) -> LitseaTokens {
    guard_or!(LitseaTokens::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { result.as_ref() }.and_then(|result| result.tokens_of(index)) {
            Some(tokens) if !tokens.is_empty() => LitseaTokens {
                ptr: tokens.as_ptr(),
                len: tokens.len(),
            },
            _ => LitseaTokens::NONE,
        }
    })
}
