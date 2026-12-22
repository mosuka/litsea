//! The JNI layer of the Java binding of Litsea (`io.github.mosuka:litsea`).
//!
//! The Java library (`src/main/java/io/github/mosuka/litsea/`) loads this
//! library with `System.load`, or on Android (`litsea-android/`) with
//! `System.loadLibrary`, and `JNI_OnLoad` registers the native methods
//! of the class `io.github.mosuka.litsea.Native` from the table of this
//! crate: a method of the table that Java does not declare, with its
//! signature, fails the load, with its name, rather than its first call. A
//! method Java declares that the table lacks fails a test of the Java
//! library (`LibraryTest`), which compares their numbers.
//!
//! Before it registers anything, `JNI_OnLoad` compares the version of this
//! library with the version of the Java library
//! (`io.github.mosuka.litsea.Version`), so that a library of another version
//! fails as such, not as a missing method.
//!
//! The native methods take texts as UTF-8 (`byte[]`), which Java encodes,
//! and give their failures and panics to Java as `LitseaException`. The
//! rules and the defaults are those of `litsea-binding-core`, which every
//! binding shares.

mod error;
mod handle;
mod library;
mod segmenter;
mod test_hooks;
mod text;
mod trainer;
mod values;

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use jni::objects::JClass;
use jni::sys::{JNI_OK, JNI_VERSION_1_6, JavaVM, jint};
use jni::{Env, EnvUnowned, NativeMethod, jni_sig, jni_str, native_method};

use crate::error::ThrowLitseaException;
use crate::library::{registered_count, version};
use crate::segmenter::{
    segmenter_free, segmenter_has_pos, segmenter_language, segmenter_open, segmenter_open_bytes,
    segmenter_open_uri, segmenter_segment, segmenter_segment_batch,
};
use crate::test_hooks::{
    test_fail, test_freed_count, test_object_free, test_object_hold, test_object_new, test_panic,
};
use crate::trainer::{
    cancel_cancel, cancel_free, cancel_is_cancelled, cancel_new, cancel_reset, extract,
    extract_two_stage, perceptron_free, perceptron_load_model, perceptron_new, perceptron_train,
    trainer_free, trainer_load_model, trainer_new, trainer_train, two_stage_available,
    two_stage_free, two_stage_new, two_stage_train,
};
use crate::values::{
    language_count, language_name, language_parse, tag_count, tag_name, tag_parse,
};

/// The version of JNI this library asks for: it uses nothing newer, and 1.6
/// is the newest that Android takes.
const JNI_VERSION: jint = JNI_VERSION_1_6;

/// The class whose native methods the table registers.
const NATIVE_CLASS: &str = "io/github/mosuka/litsea/Native";

/// The native methods of `io.github.mosuka.litsea.Native`, in every build.
///
/// `native_method!` of jni 0.22 checks once at run time that a static method
/// is registered as static, with `AtomicBool::fetch_update`, which Rust
/// deprecated after that release: the warning is of the expansion of the
/// macro, not of this crate.
#[allow(deprecated)]
pub(crate) const NATIVES: &[NativeMethod] = &[
    native_method! {
        static fn version() -> JString,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn registered_count() -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn language_parse(name: jbyte[]) -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn language_name(number: jint) -> JString,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn language_count() -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn tag_parse(name: jbyte[]) -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn tag_name(number: jint) -> JString,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn tag_count() -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_open(language: jint, model: jbyte[], words: jbyte[], ends: jint[], tags: jint[], has_gate: jboolean, gate: jdouble) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_open_bytes(language: jint, model: jbyte[], words: jbyte[], ends: jint[], tags: jint[], has_gate: jboolean, gate: jdouble) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_open_uri(language: jint, uri: jbyte[], words: jbyte[], ends: jint[], tags: jint[], has_gate: jboolean, gate: jdouble) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_language(handle: jlong) -> jint,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_has_pos(handle: jlong) -> jboolean,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_segment(handle: jlong, text: jbyte[], with_pos: jboolean) -> jint[],
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn segmenter_segment_batch(handle: jlong, texts: jbyte[], ends: jint[], with_pos: jboolean) -> jint[][],
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn extract(language: jint, corpus: jbyte[], features: jbyte[], tsv: jboolean, tag_free: jboolean),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn extract_two_stage(language: jint, corpus: jbyte[], prefix: jbyte[], feature_set: jint, tsv: jboolean),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn cancel_new() -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn cancel_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn cancel_cancel(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn cancel_reset(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn cancel_is_cancelled(handle: jlong) -> jboolean,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn trainer_new(threshold: jdouble, iterations: jint, features: jbyte[]) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn trainer_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn trainer_load_model(handle: jlong, uri: jbyte[]),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn trainer_train(handle: jlong, cancel: jlong, model: jbyte[]) -> jbyte[],
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn perceptron_new(epochs: jint, features: jbyte[]) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn perceptron_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn perceptron_load_model(handle: jlong, uri: jbyte[]),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn perceptron_train(handle: jlong, cancel: jlong, model: jbyte[]) -> jbyte[],
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn two_stage_new(epochs: jint, dominance: jdouble, prefix: jbyte[]) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn two_stage_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn two_stage_available(handle: jlong) -> jboolean,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn two_stage_train(handle: jlong, cancel: jlong, model: jbyte[]) -> jbyte[],
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_panic(message: jbyte[]),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_fail(code: jint, message: jbyte[]),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_object_new() -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_object_free(handle: jlong),
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_object_hold(handle: jlong, millis: jint) -> jlong,
        error_policy = ThrowLitseaException,
    },
    native_method! {
        static fn test_freed_count() -> jlong,
        error_policy = ThrowLitseaException,
    },
];

/// Called by the JVM when `System.load` loads the library: checks the
/// version of the Java library, keeps the class of the exception and
/// registers the native methods.
///
/// A failure leaves an `UnsatisfiedLinkError` pending, which `System.load`
/// throws, and returns the version of JNI all the same: a version the JVM
/// does not take would hide the message behind its own. Nothing unwinds out
/// of this function: a panic here would abort the JVM.
///
/// # Safety
///
/// Called by the JVM alone, with its `JavaVM`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn JNI_OnLoad(vm: *mut JavaVM, _reserved: *mut c_void) -> jint {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        // SAFETY: the JVM passes its JavaVM, whose function table has GetEnv
        // (JNI 1.2 and later); the thread that runs JNI_OnLoad is attached.
        let status = unsafe { ((*(*vm)).v1_2.GetEnv)(vm, &mut env_ptr, JNI_VERSION) };
        if status != JNI_OK || env_ptr.is_null() {
            return;
        }
        // SAFETY: GetEnv gave the JNIEnv of this thread, valid for the call.
        let mut unowned = unsafe { EnvUnowned::from_raw(env_ptr.cast()) };
        let _ = unowned.with_env(|env| -> jni::errors::Result<()> {
            if let Err(message) = load(env) {
                if !env.exception_check() {
                    env.throw_new(
                        jni_str!("java/lang/UnsatisfiedLinkError"),
                        jni::strings::JNIString::from(message),
                    )?;
                }
            }
            Ok(())
        });
    }));
    JNI_VERSION
}

/// The work of `JNI_OnLoad`, with its failure as a message.
///
/// # Arguments
///
/// * `env` - The JNI environment of the load.
///
/// # Returns
///
/// `()` once the native methods are registered.
///
/// # Errors
///
/// A message when the Java library is of another version, a class of it
/// cannot be found, or a native method cannot be registered.
fn load(env: &mut Env<'_>) -> Result<(), String> {
    let expected = java_version(env).map_err(|e| {
        format!(
            "the Java library of Litsea has no io.github.mosuka.litsea.Version, or it cannot be \
             read: {e}"
        )
    })?;
    let actual = env!("CARGO_PKG_VERSION");
    if expected != actual {
        return Err(format!(
            "the native library of Litsea is version {actual}, and the Java library {expected}: \
             they must be the same version"
        ));
    }
    let exception = env
        .find_class(jni_str!("io/github/mosuka/litsea/LitseaException"))
        .and_then(|class| env.new_global_ref(class))
        .map_err(|e| format!("io.github.mosuka.litsea.LitseaException cannot be found: {e}"))?;
    error::set_exception_class(exception);
    let class = env
        .find_class(jni_str!("io/github/mosuka/litsea/Native"))
        .map_err(|e| format!("{NATIVE_CLASS} cannot be found: {e}"))?;
    register(env, &class)
}

/// Reads `io.github.mosuka.litsea.Version.VERSION`.
fn java_version(env: &mut Env<'_>) -> jni::errors::Result<String> {
    let class = env.find_class(jni_str!("io/github/mosuka/litsea/Version"))?;
    let value = env.get_static_field(&class, jni_str!("VERSION"), jni_sig!(java.lang.String))?;
    let string = env.cast_local::<jni::objects::JString>(value.l()?)?;
    string.try_to_string(env)
}

/// Registers the native methods. The error of JNI for a method Java does not
/// declare has the message of the JVM, which names the method.
fn register(env: &mut Env<'_>, class: &JClass<'_>) -> Result<(), String> {
    // SAFETY: each method of the table was made by native_method!, which
    // checked the function against its signature.
    let result = unsafe { env.register_native_methods(class, NATIVES) };
    result.map_err(|e| {
        // The pending NoSuchMethodError gives way to the message below.
        env.exception_clear();
        format!(
            "{NATIVE_CLASS} lacks a native method this library registers ({e}): the Java \
             library and the native library are not of the same build"
        )
    })
}
