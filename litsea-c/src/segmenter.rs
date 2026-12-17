//! Segmenters.

use litsea_binding_core::{CoreError, CoreResult, CoreSegmenter};

use crate::LitseaStr;
use crate::error::{LitseaError, LitseaStatus};
use crate::handle::{Out, free, handle_ref};
use crate::language::{LitseaLanguage, language_arg, number_of};
use crate::result::LitseaResult;
use crate::string::{path_arg, strs_arg, text_arg};
use crate::user_dictionary::{LitseaUserDictionary, dictionary_arg};

/// A model that segments texts and, when it is a model for tagging, gives
/// each token a part-of-speech tag. Several threads can use one at the same
/// time, and no call waits for another.
#[derive(Debug)]
pub struct LitseaSegmenter {
    /// The segmenter.
    segmenter: CoreSegmenter,
}

// The header says that any thread may use or free a segmenter.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LitseaSegmenter>();
};

/// Reads the bytes of a model a caller passed.
///
/// # Arguments
///
/// * `ptr` - The first byte. Null is no byte when `len` is 0.
/// * `len` - The number of bytes.
///
/// # Returns
///
/// The bytes, or an invalid-argument error when `ptr` is null with a `len`
/// that is not 0, or when `len` is more than `isize::MAX`.
///
/// # Safety
///
/// When `ptr` is not null, it points to `len` bytes that are readable and not
/// written for as long as the result is used.
unsafe fn bytes_arg<'a>(ptr: *const u8, len: usize) -> CoreResult<&'a [u8]> {
    if ptr.is_null() {
        return if len == 0 {
            Ok(&[])
        } else {
            Err(CoreError::invalid_argument(format!("model is null with a length of {len}")))
        };
    }
    if len > isize::MAX as usize {
        return Err(CoreError::invalid_argument(format!(
            "the length of model is too large: {len}"
        )));
    }
    // SAFETY: `ptr` is not null and, by the contract of this function, points
    // to `len` readable bytes; `len` fits in `isize`.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Loads a model from a file, and stores the segmenter in `out`.
///
/// `language` is the language the model was trained for. `user_dictionary` is
/// copied, and can be `NULL`.
///
/// # Safety
///
/// `path` is null with a `path_len` of 0, or points to `path_len` readable
/// bytes. `user_dictionary` is null or a dictionary that was not freed and
/// that nothing changes during the call. `out` and `error` are each null or a
/// pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_from_path(
    language: LitseaLanguage,
    path: *const u8,
    path_len: usize,
    user_dictionary: *const LitseaUserDictionary,
    out: *mut *mut LitseaSegmenter,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        let language = language_arg(language)?;
        // SAFETY: by the contract of this function.
        let path = unsafe { path_arg("path", path, path_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary_arg(user_dictionary) };
        let segmenter = CoreSegmenter::from_path_with(language, path, dictionary)?;
        out.store_object(LitseaSegmenter { segmenter });
        Ok(())
    })
}

/// Loads a model from its bytes (the contents of a model file), and stores the
/// segmenter in `out`. The bytes are read during the call alone.
///
/// The other arguments are those of `litsea_segmenter_from_path`.
///
/// # Safety
///
/// `model` is null with a `model_len` of 0, or points to `model_len` readable
/// bytes. The rest is as for `litsea_segmenter_from_path`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_from_bytes(
    language: LitseaLanguage,
    model: *const u8,
    model_len: usize,
    user_dictionary: *const LitseaUserDictionary,
    out: *mut *mut LitseaSegmenter,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        let language = language_arg(language)?;
        // SAFETY: by the contract of this function.
        let model = unsafe { bytes_arg(model, model_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary_arg(user_dictionary) };
        let segmenter = CoreSegmenter::from_bytes_with(language, model, dictionary)?;
        out.store_object(LitseaSegmenter { segmenter });
        Ok(())
    })
}

/// Loads a model from a URI (a path, `file://<path>`, or an `http://` or
/// `https://` URL), and stores the segmenter in `out`. The call returns when
/// the model is there. A library built without the feature `remote_model`
/// returns `LITSEA_STATUS_UNSUPPORTED` for a URL.
///
/// The other arguments are those of `litsea_segmenter_from_path`.
///
/// # Safety
///
/// `uri` is null with a `uri_len` of 0, or points to `uri_len` readable bytes.
/// The rest is as for `litsea_segmenter_from_path`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_from_uri(
    language: LitseaLanguage,
    uri: *const u8,
    uri_len: usize,
    user_dictionary: *const LitseaUserDictionary,
    out: *mut *mut LitseaSegmenter,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let out = unsafe { Out::new("out", out) }?;
        let language = language_arg(language)?;
        // SAFETY: by the contract of this function.
        let uri = unsafe { text_arg("uri", uri, uri_len) }?;
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { dictionary_arg(user_dictionary) };
        let segmenter = CoreSegmenter::from_uri_blocking_with(language, uri, dictionary)?;
        out.store_object(LitseaSegmenter { segmenter });
        Ok(())
    })
}

/// Frees a segmenter. Null does nothing. The results it gave stay valid.
///
/// # Safety
///
/// `segmenter` is null or a segmenter that was not freed and that no other
/// thread uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_free(segmenter: *mut LitseaSegmenter) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(segmenter) };
    })
}

/// The language a segmenter was made for. 0 for null.
///
/// # Safety
///
/// `segmenter` is null or a segmenter that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_language(
    segmenter: *const LitseaSegmenter,
) -> LitseaLanguage {
    guard_or!(0, {
        // SAFETY: by the contract of this function.
        unsafe { segmenter.as_ref() }
            .and_then(|segmenter| number_of(segmenter.segmenter.language()).ok())
            .unwrap_or(0)
    })
}

/// Tells whether a segmenter gives tags: whether its model is one for tagging.
/// `false` for null.
///
/// # Safety
///
/// `segmenter` is null or a segmenter that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_has_pos(segmenter: *const LitseaSegmenter) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        unsafe { segmenter.as_ref() }.is_some_and(|segmenter| segmenter.segmenter.has_pos())
    })
}

/// Segments a text, and stores the result, which has one text, in `out`.
///
/// # Safety
///
/// `segmenter` is null or a segmenter that was not freed. `text` is null with
/// a `text_len` of 0, or points to `text_len` readable bytes. `out` and
/// `error` are each null or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_segment(
    segmenter: *const LitseaSegmenter,
    text: *const u8,
    text_len: usize,
    out: *mut *mut LitseaResult,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    // SAFETY: by the contract of this function.
    guard_status!(error, { unsafe { segment_one(segmenter, text, text_len, false, out) } })
}

/// Segments a text and tags its tokens, and stores the result, which has one
/// text, in `out`. `LITSEA_STATUS_POS_UNAVAILABLE` when the model has no tags.
///
/// # Safety
///
/// As for `litsea_segmenter_segment`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_segment_with_pos(
    segmenter: *const LitseaSegmenter,
    text: *const u8,
    text_len: usize,
    out: *mut *mut LitseaResult,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    // SAFETY: by the contract of this function.
    guard_status!(error, { unsafe { segment_one(segmenter, text, text_len, true, out) } })
}

/// Segments several texts in one call, and stores the result, which has the
/// tokens of each text, in `out`. `texts` is an array of `texts_len` strings.
///
/// # Safety
///
/// `segmenter` is null or a segmenter that was not freed. `texts` is null with
/// a `texts_len` of 0, or points to `texts_len` strings, each of which is null
/// with a length of 0 or points to that many readable bytes. `out` and
/// `error` are each null or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_segment_batch(
    segmenter: *const LitseaSegmenter,
    texts: *const LitseaStr,
    texts_len: usize,
    out: *mut *mut LitseaResult,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    // SAFETY: by the contract of this function.
    guard_status!(error, { unsafe { segment_batch(segmenter, texts, texts_len, false, out) } })
}

/// Segments several texts in one call and tags their tokens, and stores the
/// result in `out`. `LITSEA_STATUS_POS_UNAVAILABLE` when the model has no
/// tags.
///
/// # Safety
///
/// As for `litsea_segmenter_segment_batch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_segmenter_segment_with_pos_batch(
    segmenter: *const LitseaSegmenter,
    texts: *const LitseaStr,
    texts_len: usize,
    out: *mut *mut LitseaResult,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    // SAFETY: by the contract of this function.
    guard_status!(error, { unsafe { segment_batch(segmenter, texts, texts_len, true, out) } })
}

/// Segments one text for the two functions that take one.
///
/// # Arguments
///
/// * `segmenter`, `text`, `text_len`, `out` - The arguments of the function.
/// * `with_pos` - Whether to tag the tokens.
///
/// # Returns
///
/// `()` once the result is stored, or the error of an argument or of the
/// segmentation.
///
/// # Safety
///
/// As for [`litsea_segmenter_segment`].
unsafe fn segment_one(
    segmenter: *const LitseaSegmenter,
    text: *const u8,
    text_len: usize,
    with_pos: bool,
    out: *mut *mut LitseaResult,
) -> CoreResult<()> {
    // SAFETY: by the contract of this function.
    let out = unsafe { Out::new("out", out) }?;
    // SAFETY: by the contract of this function.
    let segmenter = unsafe { handle_ref("segmenter", segmenter) }?;
    // SAFETY: by the contract of this function.
    let text = unsafe { text_arg("text", text, text_len) }?;
    out.store_object(LitseaResult::new(&segmenter.segmenter, &[text], with_pos)?);
    Ok(())
}

/// Segments several texts for the two functions that take several.
///
/// # Arguments
///
/// * `segmenter`, `texts`, `texts_len`, `out` - The arguments of the function.
/// * `with_pos` - Whether to tag the tokens.
///
/// # Returns
///
/// `()` once the result is stored, or the error of an argument or of the
/// segmentation.
///
/// # Safety
///
/// As for [`litsea_segmenter_segment_batch`].
unsafe fn segment_batch(
    segmenter: *const LitseaSegmenter,
    texts: *const LitseaStr,
    texts_len: usize,
    with_pos: bool,
    out: *mut *mut LitseaResult,
) -> CoreResult<()> {
    // SAFETY: by the contract of this function.
    let out = unsafe { Out::new("out", out) }?;
    // SAFETY: by the contract of this function.
    let segmenter = unsafe { handle_ref("segmenter", segmenter) }?;
    // SAFETY: by the contract of this function.
    let texts = unsafe { strs_arg("texts", texts, texts_len) }?;
    out.store_object(LitseaResult::new(&segmenter.segmenter, &texts, with_pos)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{
        LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_IO, LITSEA_STATUS_PARSE,
        LITSEA_STATUS_POS_UNAVAILABLE,
    };
    use crate::language::{LITSEA_LANGUAGE_JAPANESE, LITSEA_LANGUAGE_KOREAN};
    use crate::result::{litsea_result_free, litsea_result_len, litsea_result_tokens};
    use crate::test_support::{fails, model_path, open, succeeds, text_of};
    use crate::upos::{LITSEA_UPOS_NONE, litsea_upos_name};
    use crate::user_dictionary::{
        litsea_user_dictionary_add, litsea_user_dictionary_add_with_pos,
        litsea_user_dictionary_free, litsea_user_dictionary_new, litsea_user_dictionary_set_gate,
    };

    /// One of the functions that segment one text.
    type SegmentOne = unsafe extern "C" fn(
        *const LitseaSegmenter,
        *const u8,
        usize,
        *mut *mut LitseaResult,
        *mut *mut LitseaError,
    ) -> LitseaStatus;

    /// Renders a token as the CLI does: the surface, with `/TAG` when there
    /// is a tag.
    fn rendered(result: *const LitseaResult, index: usize) -> Vec<String> {
        // SAFETY: `result` is a live result.
        let tokens = unsafe { litsea_result_tokens(result, index) };
        (0..tokens.len)
            .map(|at| {
                // SAFETY: `ptr` points to `len` tokens.
                let token = unsafe { *tokens.ptr.add(at) };
                let surface = text_of(token.surface);
                if token.pos == LITSEA_UPOS_NONE {
                    return surface;
                }
                // SAFETY: the name of a tag is static text with a NUL.
                let tag = unsafe { std::ffi::CStr::from_ptr(litsea_upos_name(token.pos)) };
                format!("{surface}/{}", tag.to_str().unwrap())
            })
            .collect()
    }

    /// Segments a text and renders its tokens.
    fn run(function: SegmentOne, segmenter: *const LitseaSegmenter, text: &str) -> Vec<String> {
        let mut result = std::ptr::null_mut();
        // SAFETY: the pointers are those of this function.
        succeeds(|error| unsafe {
            function(segmenter, text.as_ptr(), text.len(), &mut result, error)
        });
        // SAFETY: `result` is a live result, freed once here.
        unsafe {
            assert_eq!(litsea_result_len(result), 1);
            let tokens = rendered(result, 0);
            litsea_result_free(result);
            tokens
        }
    }

    /// What the CLI gives for each model, with and without a user dictionary.
    #[test]
    fn the_tokens_are_those_of_the_cli() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../litsea-wasm/tests/fixtures.tsv");
        let fixtures = std::fs::read_to_string(path).unwrap();
        let mut cases = 0;
        for line in fixtures.lines() {
            let fields: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
            let [language, model, mode, words, sentence, expected] = fields[..] else {
                panic!("a line without six fields: {line}");
            };
            let mut dictionary = std::ptr::null_mut();
            // SAFETY: the pointers are those of this function, and each object
            // is freed once.
            unsafe {
                succeeds(|error| litsea_user_dictionary_new(&mut dictionary, error));
                for entry in words.split(',').filter(|_| words != "-") {
                    match entry.split_once('=') {
                        Some((word, tag)) => {
                            let tag = crate::upos::number_of(tag.parse().unwrap());
                            succeeds(|error| {
                                litsea_user_dictionary_add_with_pos(
                                    dictionary,
                                    word.as_ptr(),
                                    word.len(),
                                    tag,
                                    error,
                                )
                            });
                        }
                        None => succeeds(|error| {
                            litsea_user_dictionary_add(
                                dictionary,
                                entry.as_ptr(),
                                entry.len(),
                                error,
                            )
                        }),
                    }
                }
                let path = model_path(model);
                let language =
                    number_of(litsea_binding_core::parse_language(language).unwrap()).unwrap();
                let mut segmenter = std::ptr::null_mut();
                succeeds(|error| {
                    litsea_segmenter_from_path(
                        language,
                        path.as_ptr(),
                        path.len(),
                        dictionary,
                        &mut segmenter,
                        error,
                    )
                });
                litsea_user_dictionary_free(dictionary);
                assert_eq!(litsea_segmenter_language(segmenter), language);
                assert_eq!(litsea_segmenter_has_pos(segmenter), mode == "pos");
                let function: SegmentOne = if mode == "pos" {
                    litsea_segmenter_segment_with_pos
                } else {
                    litsea_segmenter_segment
                };
                assert_eq!(run(function, segmenter, sentence).join(" "), expected, "{line}");
                litsea_segmenter_free(segmenter);
            }
            cases += 1;
        }
        assert!(cases >= 19, "{path} has {cases} cases");
    }

    #[test]
    fn a_batch_has_the_tokens_of_each_text() {
        let segmenter = open(LITSEA_LANGUAGE_JAPANESE, "japanese_pos.model");
        let texts = ["これはテストです。", "", "東京都から神奈川県へ引っ越した"];
        let strs: Vec<LitseaStr> = texts.iter().map(|text| LitseaStr::borrow(text)).collect();
        let functions = [
            (
                litsea_segmenter_segment_batch as unsafe extern "C" fn(_, _, _, _, _) -> _,
                litsea_segmenter_segment as SegmentOne,
            ),
            (
                litsea_segmenter_segment_with_pos_batch,
                litsea_segmenter_segment_with_pos as SegmentOne,
            ),
        ];
        for (batch, one) in functions {
            let mut result = std::ptr::null_mut();
            // SAFETY: the pointers are those of this function.
            unsafe {
                succeeds(|error| batch(segmenter, strs.as_ptr(), strs.len(), &mut result, error));
                assert_eq!(litsea_result_len(result), texts.len());
                for (index, text) in texts.iter().enumerate() {
                    assert_eq!(rendered(result, index), run(one, segmenter, text), "{text}");
                }
                assert!(litsea_result_tokens(result, 1).ptr.is_null());
                assert_eq!(litsea_result_tokens(result, texts.len()).len, 0);
                litsea_result_free(result);

                succeeds(|error| batch(segmenter, std::ptr::null(), 0, &mut result, error));
                assert_eq!(litsea_result_len(result), 0);
                litsea_result_free(result);
            }
        }
        // SAFETY: `segmenter` is freed once.
        unsafe { litsea_segmenter_free(segmenter) };
    }

    #[test]
    fn the_offsets_cover_the_text_and_the_result_outlives_the_rest() {
        let segmenter = open(LITSEA_LANGUAGE_KOREAN, "korean.model");
        let text = "안녕하세요 반갑습니다".to_string();
        let mut result = std::ptr::null_mut();
        // SAFETY: the pointers are those of this function, and each object is
        // freed once.
        unsafe {
            succeeds(|error| {
                litsea_segmenter_segment(segmenter, text.as_ptr(), text.len(), &mut result, error)
            });
            litsea_segmenter_free(segmenter);
            let tokens = litsea_result_tokens(result, 0);
            let mut end = 0;
            for at in 0..tokens.len {
                let token = *tokens.ptr.add(at);
                assert_eq!(token.byte_start, end);
                assert_eq!(text_of(token.surface), text[token.byte_start..token.byte_end]);
                // The surface is in the copy of the result, not in the text.
                assert!(!text.as_bytes().as_ptr_range().contains(&token.surface.ptr));
                end = token.byte_end;
            }
            assert_eq!(end, text.len());
            litsea_result_free(result);
        }
    }

    #[test]
    fn a_model_is_loaded_from_bytes_and_from_a_uri() {
        let path = model_path("japanese.model");
        let bytes = std::fs::read(&path).unwrap();
        let expected = {
            let segmenter = open(LITSEA_LANGUAGE_JAPANESE, "japanese.model");
            let tokens = run(litsea_segmenter_segment, segmenter, "これはテストです。");
            // SAFETY: `segmenter` is freed once.
            unsafe { litsea_segmenter_free(segmenter) };
            tokens
        };
        let uri = format!("file://{path}");
        type Load = unsafe extern "C" fn(
            LitseaLanguage,
            *const u8,
            usize,
            *const LitseaUserDictionary,
            *mut *mut LitseaSegmenter,
            *mut *mut LitseaError,
        ) -> LitseaStatus;
        for (load, argument) in [
            (litsea_segmenter_from_bytes as Load, bytes.as_slice()),
            (litsea_segmenter_from_uri as Load, uri.as_bytes()),
            (litsea_segmenter_from_uri as Load, path.as_bytes()),
        ] {
            let mut segmenter = std::ptr::null_mut();
            // SAFETY: the pointers are those of this function, and the
            // segmenter is freed once.
            unsafe {
                succeeds(|error| {
                    load(
                        LITSEA_LANGUAGE_JAPANESE,
                        argument.as_ptr(),
                        argument.len(),
                        std::ptr::null(),
                        &mut segmenter,
                        error,
                    )
                });
                assert_eq!(
                    run(litsea_segmenter_segment, segmenter, "これはテストです。"),
                    expected
                );
                litsea_segmenter_free(segmenter);
            }
        }
    }

    #[test]
    fn a_gate_is_passed_on() {
        let path = model_path("japanese.model");
        let word = "雪だるま";
        let mut first = Vec::new();
        for gate in [0.0, 1.0] {
            // SAFETY: the pointers are those of this function, and each object
            // is freed once.
            unsafe {
                let mut dictionary = std::ptr::null_mut();
                succeeds(|error| litsea_user_dictionary_new(&mut dictionary, error));
                succeeds(|error| {
                    litsea_user_dictionary_add(dictionary, word.as_ptr(), word.len(), error)
                });
                let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                    litsea_user_dictionary_set_gate(dictionary, f64::NAN, error)
                });
                assert!(message.contains("gate"), "{message}");
                succeeds(|error| litsea_user_dictionary_set_gate(dictionary, gate, error));
                let mut segmenter = std::ptr::null_mut();
                succeeds(|error| {
                    litsea_segmenter_from_path(
                        LITSEA_LANGUAGE_JAPANESE,
                        path.as_ptr(),
                        path.len(),
                        dictionary,
                        &mut segmenter,
                        error,
                    )
                });
                litsea_user_dictionary_free(dictionary);
                first.push(run(litsea_segmenter_segment, segmenter, "雪だるまを作る")[0].clone());
                litsea_segmenter_free(segmenter);
            }
        }
        assert_ne!(first[0], word);
        assert_eq!(first[1], word);
    }

    #[test]
    fn a_call_that_fails_says_why_and_stores_nothing() {
        let segmenter = open(LITSEA_LANGUAGE_JAPANESE, "japanese.model");
        let path = model_path("japanese.model");
        let text = "すもも";
        let bad = [0xe6_u8, 0x9d];
        // SAFETY: the pointers are those of this function, or null, which each
        // function refuses.
        unsafe {
            let mut result = std::ptr::null_mut();
            let message = fails(LITSEA_STATUS_POS_UNAVAILABLE, |error| {
                litsea_segmenter_segment_with_pos(segmenter, text.as_ptr(), 9, &mut result, error)
            });
            assert!(message.contains("segmentation-only"), "{message}");
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_segmenter_segment(segmenter, bad.as_ptr(), 2, &mut result, error)
            });
            assert!(message.starts_with("text is not valid UTF-8"), "{message}");
            let strs = [
                LitseaStr::borrow(text),
                LitseaStr {
                    ptr: bad.as_ptr(),
                    len: 2,
                },
            ];
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_segmenter_segment_batch(segmenter, strs.as_ptr(), 2, &mut result, error)
            });
            assert!(message.starts_with("texts[1] is not valid UTF-8"), "{message}");
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_segmenter_segment(std::ptr::null(), text.as_ptr(), 9, &mut result, error)
            });
            assert_eq!(message, "segmenter is null");
            assert!(result.is_null());
            let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_segmenter_segment(segmenter, text.as_ptr(), 9, std::ptr::null_mut(), error)
            });
            assert_eq!(message, "out is null");
            litsea_segmenter_free(segmenter);

            let mut segmenter = std::ptr::null_mut();
            let mut load = |language, path: &str, expected| {
                fails(expected, |error| {
                    litsea_segmenter_from_path(
                        language,
                        path.as_ptr(),
                        path.len(),
                        std::ptr::null(),
                        &mut segmenter,
                        error,
                    )
                })
            };
            let message = load(0, &path, LITSEA_STATUS_INVALID_ARGUMENT);
            assert_eq!(message, "0 is not a language");
            let message = load(LITSEA_LANGUAGE_JAPANESE, "no/such.model", LITSEA_STATUS_IO);
            assert!(message.contains("no/such.model"), "{message}");
            let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
            load(LITSEA_LANGUAGE_JAPANESE, manifest, LITSEA_STATUS_PARSE);
            fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
                litsea_segmenter_from_bytes(
                    LITSEA_LANGUAGE_JAPANESE,
                    std::ptr::null(),
                    3,
                    std::ptr::null(),
                    &mut segmenter,
                    error,
                )
            });
            assert!(segmenter.is_null());
        }
    }

    #[test]
    fn null_is_no_segmenter_and_no_result() {
        // SAFETY: null is allowed by each function.
        unsafe {
            assert_eq!(litsea_segmenter_language(std::ptr::null()), 0);
            assert!(!litsea_segmenter_has_pos(std::ptr::null()));
            litsea_segmenter_free(std::ptr::null_mut());
            assert_eq!(litsea_result_len(std::ptr::null()), 0);
            assert!(litsea_result_tokens(std::ptr::null(), 0).ptr.is_null());
            litsea_result_free(std::ptr::null_mut());
            litsea_user_dictionary_free(std::ptr::null_mut());
        }
    }
}
