//! Cancel tokens.

use litsea_binding_core::CancelToken;

use crate::error::{LitseaError, LitseaStatus};
use crate::handle::{Out, free};

/// Asks a training to stop. One thread passes it to the function that trains,
/// and another calls `litsea_cancel_token_cancel`. It can be used, and freed,
/// while a training that was given it runs.
#[derive(Debug, Default)]
pub struct LitseaCancelToken {
    /// The flag, shared with the trainings it was given to.
    token: CancelToken,
}

/// The token a training runs with.
///
/// # Arguments
///
/// * `token` - The token the caller passed, or null for none.
///
/// # Returns
///
/// A token that shares the flag of `token`, or a new one for null.
///
/// # Safety
///
/// `token` is null or a token that is not freed during the call.
pub(crate) unsafe fn cancel_arg(token: *const LitseaCancelToken) -> CancelToken {
    // SAFETY: by the contract of this function.
    unsafe { token.as_ref() }.map_or_else(CancelToken::new, |token| token.token.clone())
}

/// Makes a cancel token, and stores it in `out`.
///
/// # Safety
///
/// `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_cancel_token_new(
    out: *mut *mut LitseaCancelToken,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store_object(LitseaCancelToken::default());
        Ok(())
    })
}

/// Frees a cancel token. Null does nothing. A training it was given to goes
/// on.
///
/// # Safety
///
/// `token` is null or a token that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_cancel_token_free(token: *mut LitseaCancelToken) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(token) };
    })
}

/// Asks the trainings the token was given to to stop. Null does nothing.
///
/// It is no error for them: each stops at its next check, writes the model as
/// far as it was trained, and returns `LITSEA_STATUS_OK`.
///
/// # Safety
///
/// `token` is null or a token that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_cancel_token_cancel(token: *const LitseaCancelToken) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        if let Some(token) = unsafe { token.as_ref() } {
            token.token.cancel();
        }
    })
}

/// Takes a cancellation back, so that the token can serve another training.
/// Null does nothing.
///
/// # Safety
///
/// `token` is null or a token that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_cancel_token_reset(token: *const LitseaCancelToken) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        if let Some(token) = unsafe { token.as_ref() } {
            token.token.reset();
        }
    })
}

/// Tells whether a token is cancelled. `false` for null.
///
/// # Safety
///
/// `token` is null or a token that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_cancel_token_is_cancelled(token: *const LitseaCancelToken) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        unsafe { token.as_ref() }.is_some_and(|token| token.token.is_cancelled())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::succeeds;

    #[test]
    fn a_token_is_cancelled_and_reset_and_a_training_shares_its_flag() {
        let mut token = std::ptr::null_mut();
        // SAFETY: the pointers are those of this test, and the token is freed
        // once.
        unsafe {
            succeeds(|error| litsea_cancel_token_new(&mut token, error));
            let shared = cancel_arg(token);
            assert!(!litsea_cancel_token_is_cancelled(token));
            litsea_cancel_token_cancel(token);
            assert!(litsea_cancel_token_is_cancelled(token) && shared.is_cancelled());
            litsea_cancel_token_reset(token);
            assert!(!litsea_cancel_token_is_cancelled(token) && !shared.is_cancelled());
            litsea_cancel_token_cancel(token);
            litsea_cancel_token_free(token);
            assert!(shared.is_cancelled());
        }
    }

    #[test]
    fn null_is_no_token() {
        // SAFETY: null is allowed by each function.
        unsafe {
            assert!(!litsea_cancel_token_is_cancelled(std::ptr::null()));
            litsea_cancel_token_cancel(std::ptr::null());
            litsea_cancel_token_reset(std::ptr::null());
            litsea_cancel_token_free(std::ptr::null_mut());
            assert!(!cancel_arg(std::ptr::null()).is_cancelled());
        }
    }
}
