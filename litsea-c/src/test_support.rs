//! What the unit tests of the crate share.

use std::path::{Path, PathBuf};

use crate::LitseaStr;
use crate::error::{
    LITSEA_STATUS_OK, LitseaError, LitseaStatus, litsea_error_free, litsea_error_message,
    litsea_error_status,
};
use crate::language::LitseaLanguage;
use crate::segmenter::{LitseaSegmenter, litsea_segmenter_from_path};

/// The path of a bundled model, as text.
///
/// # Arguments
///
/// * `name` - The name of the file in `models/`.
///
/// # Returns
///
/// The path.
pub(crate) fn model_path(name: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models").join(name);
    path.to_str().unwrap().to_string()
}

/// Copies a string the library lent.
///
/// # Arguments
///
/// * `text` - The string, whose object is not freed.
///
/// # Returns
///
/// The text.
pub(crate) fn text_of(text: LitseaStr) -> String {
    assert!(!text.ptr.is_null());
    // SAFETY: the library lent `len` bytes at `ptr`, and the object they are
    // of is not freed.
    let bytes = unsafe { std::slice::from_raw_parts(text.ptr, text.len) };
    std::str::from_utf8(bytes).unwrap().to_string()
}

/// Runs a call that must fail, and checks that the error object has the
/// status the call returned.
///
/// # Arguments
///
/// * `expected` - The status of the call.
/// * `call` - The call, which is given the place for the error object.
///
/// # Returns
///
/// The message of the error.
pub(crate) fn fails(
    expected: LitseaStatus,
    call: impl FnOnce(*mut *mut LitseaError) -> LitseaStatus,
) -> String {
    let mut error: *mut LitseaError = std::ptr::null_mut();
    let status = call(&mut error);
    assert_eq!(status, expected);
    // SAFETY: a call that fails stores a live error, freed once here.
    unsafe {
        assert_eq!(litsea_error_status(error), expected);
        let message = text_of(litsea_error_message(error));
        litsea_error_free(error);
        message
    }
}

/// Runs a call that must succeed.
///
/// # Arguments
///
/// * `call` - The call, which is given the place for the error object.
pub(crate) fn succeeds(call: impl FnOnce(*mut *mut LitseaError) -> LitseaStatus) {
    let mut error: *mut LitseaError = std::ptr::null_mut();
    let status = call(&mut error);
    if status != LITSEA_STATUS_OK {
        // SAFETY: a call that fails stores a live error.
        panic!("status {status}: {}", text_of(unsafe { litsea_error_message(error) }));
    }
    assert!(error.is_null());
}

/// Loads a bundled model.
///
/// # Arguments
///
/// * `language` - The language of the model.
/// * `model` - The name of its file.
///
/// # Returns
///
/// The segmenter, which the caller frees.
pub(crate) fn open(language: LitseaLanguage, model: &str) -> *mut LitseaSegmenter {
    let path = model_path(model);
    let mut segmenter = std::ptr::null_mut();
    succeeds(|error| {
        // SAFETY: the pointers are those of this function.
        unsafe {
            litsea_segmenter_from_path(
                language,
                path.as_ptr(),
                path.len(),
                std::ptr::null(),
                &mut segmenter,
                error,
            )
        }
    });
    segmenter
}
