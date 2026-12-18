//! The errors of the native methods, and how they reach Java: an
//! `io.github.mosuka.litsea.LitseaException` with the code of its kind and a
//! message.
//!
//! The codes are those of the statuses of the C API (`LITSEA_STATUS_*`), so
//! that a kind has one number in every binding, and `PANIC` for a panic that
//! a native method caught. `LitseaException.Kind` of the Java library maps
//! them back.

use std::any::Any;
use std::fmt;
use std::sync::OnceLock;

use jni::errors::ErrorPolicy;
use jni::objects::{Global, JClass, JValue};
use jni::{Env, jni_sig};
use litsea_binding_core::{CoreError, ErrorKind};

/// The code of a kind of failure, as `LitseaException.Kind` reads it.
pub(crate) mod code {
    pub(crate) const INVALID_ARGUMENT: i32 = 1;
    pub(crate) const MODEL: i32 = 2;
    pub(crate) const IO: i32 = 3;
    pub(crate) const PARSE: i32 = 4;
    pub(crate) const UNSUPPORTED: i32 = 5;
    pub(crate) const POS_UNAVAILABLE: i32 = 6;
    pub(crate) const RUNTIME: i32 = 7;
    pub(crate) const PANIC: i32 = 8;
}

/// The code of a kind of `litsea-binding-core`.
///
/// # Arguments
///
/// * `kind` - The kind.
///
/// # Returns
///
/// The code, which is the status of the kind in the C API.
pub(crate) fn code_of(kind: ErrorKind) -> i32 {
    match kind {
        ErrorKind::InvalidArgument => code::INVALID_ARGUMENT,
        ErrorKind::Model => code::MODEL,
        ErrorKind::Io => code::IO,
        ErrorKind::Parse => code::PARSE,
        ErrorKind::Unsupported => code::UNSUPPORTED,
        ErrorKind::PosUnavailable => code::POS_UNAVAILABLE,
        ErrorKind::Runtime => code::RUNTIME,
    }
}

/// What a native method fails with: a failure of Litsea, with its code and
/// message, or an error of JNI (which may have left a Java exception
/// pending, such as an `OutOfMemoryError`).
#[derive(Debug)]
pub(crate) enum NativeError {
    /// A failure of Litsea, or an argument this crate refuses.
    Litsea { code: i32, message: String },
    /// A call into the JVM that failed.
    Jni(jni::errors::Error),
}

impl NativeError {
    /// A failure of a kind, with its message.
    ///
    /// # Arguments
    ///
    /// * `code` - The code of the kind ([`code`]).
    /// * `message` - The message.
    ///
    /// # Returns
    ///
    /// The error.
    pub(crate) fn new(code: i32, message: impl Into<String>) -> Self {
        NativeError::Litsea {
            code,
            message: message.into(),
        }
    }

    /// An argument this crate refuses.
    ///
    /// # Arguments
    ///
    /// * `message` - The message.
    ///
    /// # Returns
    ///
    /// The error, of the kind `INVALID_ARGUMENT`.
    pub(crate) fn invalid_argument(message: impl Into<String>) -> Self {
        NativeError::new(code::INVALID_ARGUMENT, message)
    }
}

impl fmt::Display for NativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NativeError::Litsea { message, .. } => f.write_str(message),
            NativeError::Jni(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for NativeError {}

impl From<jni::errors::Error> for NativeError {
    fn from(e: jni::errors::Error) -> Self {
        NativeError::Jni(e)
    }
}

impl From<CoreError> for NativeError {
    fn from(e: CoreError) -> Self {
        NativeError::new(code_of(e.kind()), e.message().to_string())
    }
}

/// The result of a native method.
pub(crate) type NativeResult<T> = Result<T, NativeError>;

/// `io.github.mosuka.litsea.LitseaException`, found by `JNI_OnLoad` with the
/// class loader that loaded the library: a thread of an application server
/// may have another loader as its context loader.
static EXCEPTION: OnceLock<Global<JClass<'static>>> = OnceLock::new();

/// Keeps the class of the exception for the life of the library.
///
/// # Arguments
///
/// * `class` - The class, as a global reference.
pub(crate) fn set_exception_class(class: Global<JClass<'static>>) {
    // A second load of the library (another class loader) keeps the first.
    let _ = EXCEPTION.set(class);
}

/// Throws a `LitseaException` of a code with a message.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `code` - The code of the kind.
/// * `message` - The message.
///
/// # Returns
///
/// `()` once the exception is pending.
///
/// # Errors
///
/// An error of JNI when the exception cannot be made (the class was never
/// found, or the JVM has no memory left).
fn throw(env: &mut Env<'_>, code: i32, message: &str) -> jni::errors::Result<()> {
    let class = EXCEPTION.get().ok_or(jni::errors::Error::NullPtr("LitseaException"))?;
    let message = env.new_string(message)?;
    let exception = env.new_object(
        class,
        jni_sig!("(ILjava/lang/String;)V"),
        &[JValue::Int(code), JValue::from(&message)],
    )?;
    let throwable = env.cast_local::<jni::objects::JThrowable>(exception)?;
    env.throw(throwable)
}

/// The message of a panic: its payload when it is text, as `panic!` makes it
/// (`&str` for a literal, `String` for a formatted message).
///
/// # Arguments
///
/// * `payload` - The payload of the panic.
///
/// # Returns
///
/// The message, which starts with `Rust panic: `.
pub(crate) fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        format!("Rust panic: {message}")
    } else if let Some(message) = payload.downcast_ref::<String>() {
        format!("Rust panic: {message}")
    } else {
        "Rust panic: (no message)".to_string()
    }
}

/// The error policy of every native method: a failure is thrown as a
/// `LitseaException`, unless a Java exception is pending already (which
/// stays, as it says more: an `OutOfMemoryError`, for one), and a panic is a
/// `LitseaException` of the kind `PANIC`. The native method then returns
/// the default value of its type (null, 0, false), which Java never reads
/// since the exception is pending.
#[derive(Debug, Default)]
pub(crate) struct ThrowLitseaException;

impl<T: Default> ErrorPolicy<T, NativeError> for ThrowLitseaException {
    type Captures<'unowned_env_local: 'native_method, 'native_method> = ();

    fn on_error<'unowned_env_local: 'native_method, 'native_method>(
        env: &mut Env<'unowned_env_local>,
        _captures: &mut (),
        err: NativeError,
    ) -> jni::errors::Result<T> {
        if !env.exception_check() {
            match err {
                NativeError::Litsea { code, message } => throw(env, code, &message)?,
                NativeError::Jni(e) => throw(env, code::RUNTIME, &e.to_string())?,
            }
        }
        Ok(T::default())
    }

    fn on_panic<'unowned_env_local: 'native_method, 'native_method>(
        env: &mut Env<'unowned_env_local>,
        _captures: &mut (),
        payload: Box<dyn Any + Send + 'static>,
    ) -> jni::errors::Result<T> {
        if !env.exception_check() {
            throw(env, code::PANIC, &panic_message(payload.as_ref()))?;
        }
        Ok(T::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_the_code_of_its_status_of_the_c_api() {
        let kinds = [
            (ErrorKind::InvalidArgument, 1),
            (ErrorKind::Model, 2),
            (ErrorKind::Io, 3),
            (ErrorKind::Parse, 4),
            (ErrorKind::Unsupported, 5),
            (ErrorKind::PosUnavailable, 6),
            (ErrorKind::Runtime, 7),
        ];
        for (kind, expected) in kinds {
            assert_eq!(code_of(kind), expected, "{kind:?}");
        }
    }

    #[test]
    fn the_message_of_a_panic_is_its_text() {
        let literal: Box<dyn Any + Send> = Box::new("a literal");
        assert_eq!(panic_message(literal.as_ref()), "Rust panic: a literal");
        let formatted: Box<dyn Any + Send> = Box::new(format!("formatted {}", 1));
        assert_eq!(panic_message(formatted.as_ref()), "Rust panic: formatted 1");
        let other: Box<dyn Any + Send> = Box::new(42_u8);
        assert_eq!(panic_message(other.as_ref()), "Rust panic: (no message)");
    }

    #[test]
    fn a_failure_of_litsea_keeps_its_kind_and_message() {
        let error = CoreError::new(ErrorKind::Io, "no such file");
        match NativeError::from(error) {
            NativeError::Litsea { code, message } => {
                assert_eq!(code, code::IO);
                assert_eq!(message, "no such file");
            }
            other => panic!("{other:?}"),
        }
    }
}
