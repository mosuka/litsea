//! Functions for the tests alone, behind the feature `test-hooks`. They are
//! not in the header.

use crate::error::{LitseaError, LitseaStatus};

/// Panics inside the guard, to show a panic becomes `LITSEA_STATUS_PANIC`.
///
/// # Safety
///
/// `error` is null or a pointer the function may write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_test_panic(error: *mut *mut LitseaError) -> LitseaStatus {
    guard_status!(error, { panic!("a panic forced by a test") })
}
