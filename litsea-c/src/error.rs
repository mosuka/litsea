//! Statuses and error objects.

use std::ffi::{CStr, c_char};

use litsea_binding_core::ErrorKind;

use crate::string::LitseaStr;

/// What a function that can fail returns: `LITSEA_STATUS_OK`, or the kind
/// of the failure (one of the `LITSEA_STATUS_*` constants).
pub type LitseaStatus = u32;

/// The call succeeded.
pub const LITSEA_STATUS_OK: LitseaStatus = 0;
/// An argument is not valid.
pub const LITSEA_STATUS_INVALID_ARGUMENT: LitseaStatus = 1;
/// A model could not be obtained, or is not of the kind the call needs.
pub const LITSEA_STATUS_MODEL: LitseaStatus = 2;
/// An input or output operation failed.
pub const LITSEA_STATUS_IO: LitseaStatus = 3;
/// A model or training data could not be parsed.
pub const LITSEA_STATUS_PARSE: LitseaStatus = 4;
/// The operation is not supported in this build or environment.
pub const LITSEA_STATUS_UNSUPPORTED: LitseaStatus = 5;
/// Tags were asked of a segmenter whose model has none.
pub const LITSEA_STATUS_POS_UNAVAILABLE: LitseaStatus = 6;
/// A failure of no other kind.
pub const LITSEA_STATUS_RUNTIME: LitseaStatus = 7;
/// The library panicked, which is a bug of the library. What the call did
/// before the panic is not undone; the objects it was given can still be
/// freed.
pub const LITSEA_STATUS_PANIC: LitseaStatus = 8;

/// An error: the status of the failed call and a message. A function gives
/// one through its `error` argument, and `litsea_error_free` frees it.
pub struct LitseaError {
    /// The status the failed call returned.
    status: LitseaStatus,
    /// The message.
    message: String,
}

impl LitseaError {
    /// Makes an error.
    ///
    /// # Arguments
    ///
    /// * `status` - The status of the failed call.
    /// * `message` - The message.
    pub(crate) fn new(status: LitseaStatus, message: String) -> Self {
        Self { status, message }
    }
}

/// The status that stands for an error kind of litsea-binding-core.
///
/// # Arguments
///
/// * `kind` - The kind.
///
/// # Returns
///
/// One of `LITSEA_STATUS_INVALID_ARGUMENT` to `LITSEA_STATUS_RUNTIME`.
pub(crate) fn status_of(kind: ErrorKind) -> LitseaStatus {
    match kind {
        ErrorKind::InvalidArgument => LITSEA_STATUS_INVALID_ARGUMENT,
        ErrorKind::Model => LITSEA_STATUS_MODEL,
        ErrorKind::Io => LITSEA_STATUS_IO,
        ErrorKind::Parse => LITSEA_STATUS_PARSE,
        ErrorKind::Unsupported => LITSEA_STATUS_UNSUPPORTED,
        ErrorKind::PosUnavailable => LITSEA_STATUS_POS_UNAVAILABLE,
        ErrorKind::Runtime => LITSEA_STATUS_RUNTIME,
    }
}

/// The name of a status.
///
/// # Arguments
///
/// * `status` - The status.
///
/// # Returns
///
/// The name, or `unknown` for a value that is no status.
fn status_name(status: LitseaStatus) -> &'static CStr {
    match status {
        LITSEA_STATUS_OK => c"ok",
        LITSEA_STATUS_INVALID_ARGUMENT => c"invalid_argument",
        LITSEA_STATUS_MODEL => c"model",
        LITSEA_STATUS_IO => c"io",
        LITSEA_STATUS_PARSE => c"parse",
        LITSEA_STATUS_UNSUPPORTED => c"unsupported",
        LITSEA_STATUS_POS_UNAVAILABLE => c"pos_unavailable",
        LITSEA_STATUS_RUNTIME => c"runtime",
        LITSEA_STATUS_PANIC => c"panic",
        _ => c"unknown",
    }
}

/// Frees an error. Null does nothing.
///
/// # Safety
///
/// `error` is null or an error a function of this library gave, which was
/// not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_error_free(error: *mut LitseaError) {
    guard_or!((), {
        if !error.is_null() {
            // SAFETY: by the contract of this function, `error` came from
            // `Box::into_raw` and was not freed.
            drop(unsafe { Box::from_raw(error) });
        }
    })
}

/// The status of an error: the one the failed call returned.
/// `LITSEA_STATUS_OK` for null.
///
/// # Safety
///
/// `error` is null or an error that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_error_status(error: *const LitseaError) -> LitseaStatus {
    guard_or!(LITSEA_STATUS_PANIC, {
        // SAFETY: by the contract of this function.
        match unsafe { error.as_ref() } {
            Some(error) => error.status,
            None => LITSEA_STATUS_OK,
        }
    })
}

/// The message of an error. It is valid until the error is freed. No string
/// for null.
///
/// # Safety
///
/// `error` is null or an error that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_error_message(error: *const LitseaError) -> LitseaStr {
    guard_or!(LitseaStr::NONE, {
        // SAFETY: by the contract of this function.
        match unsafe { error.as_ref() } {
            Some(error) => LitseaStr::borrow(&error.message),
            None => LitseaStr::NONE,
        }
    })
}

/// The name of a status, in lower case (`"ok"`, `"invalid_argument"`,
/// `"model"`, `"io"`, `"parse"`, `"unsupported"`, `"pos_unavailable"`,
/// `"runtime"`, `"panic"`), or `"unknown"` for a value that is no status. The
/// text ends with a NUL and is static.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_status_name(status: LitseaStatus) -> *const c_char {
    guard_or!(std::ptr::null(), { status_name(status).as_ptr() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads a static name the library returned.
    fn name(status: LitseaStatus) -> &'static str {
        let ptr = litsea_status_name(status);
        assert!(!ptr.is_null());
        // SAFETY: the function returns static text that ends with a NUL.
        unsafe { CStr::from_ptr(ptr) }.to_str().unwrap()
    }

    #[test]
    fn status_of_maps_each_kind_to_its_status() {
        let cases = [
            (ErrorKind::InvalidArgument, LITSEA_STATUS_INVALID_ARGUMENT),
            (ErrorKind::Model, LITSEA_STATUS_MODEL),
            (ErrorKind::Io, LITSEA_STATUS_IO),
            (ErrorKind::Parse, LITSEA_STATUS_PARSE),
            (ErrorKind::Unsupported, LITSEA_STATUS_UNSUPPORTED),
            (ErrorKind::PosUnavailable, LITSEA_STATUS_POS_UNAVAILABLE),
            (ErrorKind::Runtime, LITSEA_STATUS_RUNTIME),
        ];
        for (kind, status) in cases {
            assert_eq!(status_of(kind), status, "{kind}");
            // The name of a status is the name litsea-binding-core gives its kind.
            assert_eq!(name(status), kind.as_str(), "{kind}");
        }
    }

    #[test]
    fn the_statuses_are_the_numbers_of_the_header() {
        // These numbers are part of the binary interface.
        assert_eq!(
            [
                LITSEA_STATUS_OK,
                LITSEA_STATUS_INVALID_ARGUMENT,
                LITSEA_STATUS_MODEL,
                LITSEA_STATUS_IO,
                LITSEA_STATUS_PARSE,
                LITSEA_STATUS_UNSUPPORTED,
                LITSEA_STATUS_POS_UNAVAILABLE,
                LITSEA_STATUS_RUNTIME,
                LITSEA_STATUS_PANIC,
            ],
            [0, 1, 2, 3, 4, 5, 6, 7, 8]
        );
    }

    #[test]
    fn status_name_names_ok_panic_and_an_unknown_value() {
        assert_eq!(name(LITSEA_STATUS_OK), "ok");
        assert_eq!(name(LITSEA_STATUS_PANIC), "panic");
        assert_eq!(name(9), "unknown");
        assert_eq!(name(u32::MAX), "unknown");
    }

    #[test]
    fn an_error_gives_its_status_and_its_message() {
        let error = Box::into_raw(Box::new(LitseaError::new(
            LITSEA_STATUS_MODEL,
            "モデルがありません".to_string(),
        )));
        // SAFETY: `error` is a live error, freed once at the end.
        unsafe {
            assert_eq!(litsea_error_status(error), LITSEA_STATUS_MODEL);
            let message = litsea_error_message(error);
            let bytes = std::slice::from_raw_parts(message.ptr, message.len);
            assert_eq!(bytes, "モデルがありません".as_bytes());
            litsea_error_free(error);
        }
    }

    #[test]
    fn null_is_no_error() {
        // SAFETY: null is allowed by each of the three functions.
        unsafe {
            assert_eq!(litsea_error_status(std::ptr::null()), LITSEA_STATUS_OK);
            let message = litsea_error_message(std::ptr::null());
            assert!(message.ptr.is_null());
            assert_eq!(message.len, 0);
            litsea_error_free(std::ptr::null_mut());
        }
    }
}
