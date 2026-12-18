//! The library itself: its version, and the number of native methods it
//! registers.

use jni::Env;
use jni::objects::{JClass, JString};
use jni::sys::jint;

use crate::NATIVES;
use crate::error::NativeResult;

/// `Native.version()`: the version of the library, which is that of Litsea.
pub(crate) fn version<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<JString<'local>> {
    Ok(env.new_string(litsea_binding_core::version())?)
}

/// `Native.registeredCount()`: the number of native methods `JNI_OnLoad`
/// registers, which a test compares with the native methods of Java.
pub(crate) fn registered_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jint> {
    Ok(NATIVES.len() as jint)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_version_is_that_of_the_crate_and_of_litsea() {
        assert_eq!(litsea_binding_core::version(), env!("CARGO_PKG_VERSION"));
    }
}
