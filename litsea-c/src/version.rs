//! The versions of the library.
//!
//! cbindgen writes no constant that is a text, so `LITSEA_VERSION` of the
//! header is in `cbindgen.toml` (scripts/bump_up_version.sh writes it there),
//! and a test of `tests.rs` compares it with the version of the package.

use std::ffi::c_char;

/// The version of the binary interface this header describes. A library
/// agrees with the header when `litsea_abi_version` returns this value. It
/// changes when a function is removed or changes its arguments, or when a
/// struct or a constant of the header changes.
pub const LITSEA_ABI_VERSION: u32 = 1;

/// The version of Litsea, as text that ends with a NUL (for example
/// `"1.2.3"`), which is `LITSEA_VERSION` of the header the library was built
/// with. The text is static.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_version() -> *const c_char {
    guard_or!(std::ptr::null(), { concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast() })
}

/// The version of the binary interface of the library. A program compares it
/// with `LITSEA_ABI_VERSION` of the header it was compiled with, and does not
/// use a library that returns another value.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_abi_version() -> u32 {
    guard_or!(0, { LITSEA_ABI_VERSION })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;

    #[test]
    fn the_version_is_that_of_litsea() {
        // SAFETY: the function returns static text that ends with a NUL.
        let version = unsafe { CStr::from_ptr(litsea_version()) };
        assert_eq!(version.to_str().unwrap(), litsea::version());
        assert_eq!(litsea_abi_version(), LITSEA_ABI_VERSION);
    }
}
