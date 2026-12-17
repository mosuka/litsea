//! Handles at the boundary: the objects a caller passes back as pointers, and
//! the places it gives for new ones.

use std::ptr::NonNull;

use litsea_binding_core::{CoreError, CoreResult};

/// Borrows the object behind a handle for reading.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the message of an error.
/// * `handle` - The handle.
///
/// # Returns
///
/// The object, or an invalid-argument error when `handle` is null.
///
/// # Safety
///
/// `handle` is null or an object of this library that is not freed, and that
/// no other thread writes, for as long as the result is used.
pub(crate) unsafe fn handle_ref<'a, T>(name: &str, handle: *const T) -> CoreResult<&'a T> {
    // SAFETY: by the contract of this function.
    unsafe { handle.as_ref() }.ok_or_else(|| null(name))
}

/// Borrows the object behind a handle for writing.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the message of an error.
/// * `handle` - The handle.
///
/// # Returns
///
/// The object, or an invalid-argument error when `handle` is null.
///
/// # Safety
///
/// `handle` is null or an object of this library that is not freed, and that
/// nothing else uses for as long as the result is used.
pub(crate) unsafe fn handle_mut<'a, T>(name: &str, handle: *mut T) -> CoreResult<&'a mut T> {
    // SAFETY: by the contract of this function.
    unsafe { handle.as_mut() }.ok_or_else(|| null(name))
}

/// The place a caller gave for a result. It is taken before the work of a
/// function starts, so that a null pointer does not waste a training, and is
/// only written: the caller need not have set it.
pub(crate) struct Out<T>(NonNull<T>);

impl<T> Out<T> {
    /// Takes the place for a result.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the argument, for the message of an error.
    /// * `out` - The place.
    ///
    /// # Returns
    ///
    /// The place, or an invalid-argument error when `out` is null.
    ///
    /// # Safety
    ///
    /// `out` is null or a pointer that may be written through until
    /// [`Out::store`] or [`Out::store_object`] returns.
    pub(crate) unsafe fn new(name: &str, out: *mut T) -> CoreResult<Self> {
        NonNull::new(out).map(Self).ok_or_else(|| null(name))
    }

    /// Takes the place for a result the caller may not want.
    ///
    /// # Arguments
    ///
    /// * `out` - The place, or null.
    ///
    /// # Returns
    ///
    /// The place, or `None` when `out` is null.
    ///
    /// # Safety
    ///
    /// As for [`Out::new`].
    pub(crate) unsafe fn optional(out: *mut T) -> Option<Self> {
        NonNull::new(out).map(Self)
    }

    /// Stores `value`.
    ///
    /// # Arguments
    ///
    /// * `value` - The result.
    pub(crate) fn store(self, value: T) {
        // SAFETY: by the contract of `Out::new`.
        unsafe { self.0.as_ptr().write(value) };
    }
}

impl<T> Out<*mut T> {
    /// Moves `object` to the heap and stores its handle.
    ///
    /// # Arguments
    ///
    /// * `object` - The new object, which the caller of the C function frees.
    pub(crate) fn store_object(self, object: T) {
        self.store(Box::into_raw(Box::new(object)));
    }
}

/// Frees the object behind a handle. Null does nothing.
///
/// # Arguments
///
/// * `handle` - The handle.
///
/// # Safety
///
/// `handle` is null, or came from [`Out::store_object`] and was not freed.
pub(crate) unsafe fn free<T>(handle: *mut T) {
    if !handle.is_null() {
        // SAFETY: by the contract of this function, `handle` came from
        // `Box::into_raw` and was not freed.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// The error of an argument that is null and may not be.
///
/// # Arguments
///
/// * `name` - The name of the argument.
///
/// # Returns
///
/// An invalid-argument error.
fn null(name: &str) -> CoreError {
    CoreError::invalid_argument(format!("{name} is null"))
}

#[cfg(test)]
mod tests {
    use litsea_binding_core::ErrorKind;

    use super::*;

    #[test]
    fn an_object_is_stored_borrowed_and_freed() {
        let mut handle: *mut String = std::ptr::null_mut();
        // SAFETY: the pointers are those of this test, used by it alone.
        unsafe {
            Out::new("out", &mut handle).unwrap().store_object("すもも".to_string());
            handle_mut("text", handle).unwrap().push('も');
            assert_eq!(handle_ref("text", handle).unwrap(), "すももも");
            free(handle);
        }
    }

    #[test]
    fn null_is_an_invalid_argument_that_names_itself() {
        // SAFETY: null is allowed by each function.
        unsafe {
            let errors = [
                handle_ref::<String>("segmenter", std::ptr::null()).err().unwrap(),
                handle_mut::<String>("segmenter", std::ptr::null_mut()).err().unwrap(),
                Out::<*mut String>::new("segmenter", std::ptr::null_mut()).err().unwrap(),
            ];
            for error in errors {
                assert_eq!(error.kind(), ErrorKind::InvalidArgument);
                assert_eq!(error.message(), "segmenter is null");
            }
            assert!(Out::<u32>::optional(std::ptr::null_mut()).is_none());
            free::<String>(std::ptr::null_mut());
        }
    }
}
