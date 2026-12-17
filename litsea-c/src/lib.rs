//! # Litsea C API
//!
//! A C API for [Litsea](https://github.com/mosuka/litsea), a word
//! segmentation and part-of-speech tagging library: a header (`litsea.h`)
//! and a library (`liblitsea.so`, `liblitsea.dylib`, `litsea.dll`, and their
//! static forms) over `litsea-binding-core`, for C and C++ and for the
//! languages that call C (Go through cgo, C# through P/Invoke).
//!
//! The header is made from these sources by cbindgen and kept in the
//! repository (`include/litsea.h`); the files a user installs are built and
//! named by cargo-c (`package.metadata.capi` in `Cargo.toml`).
//!
//! ## The rules of the boundary
//!
//! - **Names.** Types are `LitseaXxx`, functions `litsea_<type>_<verb>`,
//!   constants `LITSEA_*`.
//! - **Handles.** An object is an opaque struct behind a pointer. A function
//!   that stores such a pointer through its `out` argument makes an object,
//!   which the caller frees with `litsea_<type>_free`; freeing null does
//!   nothing. No other function takes the ownership of an argument.
//! - **Errors.** A function that can fail returns a `LitseaStatus`
//!   (`LITSEA_STATUS_OK` is 0) and takes `LitseaError **error` as its last
//!   argument. When it fails and `error` is not null, it stores an error
//!   object there, which the caller frees with `litsea_error_free`. The
//!   `out` arguments of a call that failed are left as they were. No state is
//!   kept per thread.
//! - **Strings in.** Text is `const uint8_t *ptr, size_t len`: UTF-8, with no
//!   NUL needed at the end, and a NUL allowed inside. Text that is not UTF-8
//!   is `LITSEA_STATUS_INVALID_ARGUMENT`.
//! - **Strings out.** A `LitseaStr` borrows from the object it was read from,
//!   and is valid until that object is freed. It does not end with a NUL.
//!   Only static text (a version, a name of a status) is a `const char *`.
//! - **Threads.** Any thread may use or free any handle. Functions that take
//!   a `const` handle may run at the same time on the same handle; the others
//!   need the caller to exclude each other.
//!
//! ## Panics
//!
//! A panic that leaves an `extern "C"` function aborts the process. The body
//! of every exported function is therefore one call of `guard_status!` or
//! `guard_or!`, which catch it: the function returns `LITSEA_STATUS_PANIC`
//! (or, when it returns a value, the value the function documents for it),
//! and the process goes on. A unit test reads the sources and fails when a
//! function lacks its guard. The crate does not build with `panic = "abort"`.

#[cfg(panic = "abort")]
compile_error!(
    "litsea-c catches a panic at every exported function, which needs `panic = \"unwind\"`"
);

#[macro_use]
mod guard;

pub mod cancel;
pub mod error;
mod handle;
pub mod language;
pub mod metrics;
pub mod result;
pub mod segmenter;
mod string;
/// cbindgen:ignore
#[cfg(feature = "test-hooks")]
pub mod test_hooks;
pub mod trainer;
pub mod upos;
pub mod user_dictionary;
pub mod version;

pub use string::LitseaStr;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
