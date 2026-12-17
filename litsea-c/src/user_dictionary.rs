//! User dictionaries: words a segmenter keeps whole.

use litsea::UserDictionary;
use litsea_binding_core::{CoreError, CoreResult};

use crate::error::{LitseaError, LitseaStatus};
use crate::handle::{Out, free, handle_mut};
use crate::string::text_arg;
use crate::upos::{LitseaUpos, upos_arg};

/// Words that a segmenter gives as one token where they occur. It is passed
/// when a segmenter is made, which takes a copy of it: it can be changed or
/// freed afterwards without a change of that segmenter.
#[derive(Debug, Default)]
pub struct LitseaUserDictionary {
    /// The words, their tags and the gate.
    dictionary: UserDictionary,
}

/// Copies the dictionary a caller passed for a new segmenter.
///
/// # Arguments
///
/// * `dictionary` - The dictionary, or null for none.
///
/// # Returns
///
/// The copy. `None` for null and for a dictionary without words, which would
/// slow the segmenter down for nothing.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that is not freed and that no other
/// thread writes during the call.
pub(crate) unsafe fn dictionary_arg(
    dictionary: *const LitseaUserDictionary,
) -> Option<UserDictionary> {
    // SAFETY: by the contract of this function.
    unsafe { dictionary.as_ref() }
        .map(|dictionary| &dictionary.dictionary)
        .filter(|dictionary| !dictionary.is_empty())
        .cloned()
}

/// Makes a user dictionary without words, and stores it in `out`.
///
/// # Safety
///
/// `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_user_dictionary_new(
    out: *mut *mut LitseaUserDictionary,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store_object(LitseaUserDictionary::default());
        Ok(())
    })
}

/// Frees a user dictionary. Null does nothing.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_user_dictionary_free(dictionary: *mut LitseaUserDictionary) {
    guard_or!((), {
        // SAFETY: by the contract of this function.
        unsafe { free(dictionary) };
    })
}

/// Adds a word. A word of one character or less is left out: it has no inside
/// to keep together. A word that is there already keeps its tag.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed and that nothing
/// else uses during the call. `word` is null with a `word_len` of 0, or points
/// to `word_len` readable bytes. `error` is null or a pointer the function may
/// write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_user_dictionary_add(
    dictionary: *mut LitseaUserDictionary,
    word: *const u8,
    word_len: usize,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { handle_mut("dictionary", dictionary) }?;
        // SAFETY: by the contract of this function.
        let word = unsafe { text_arg("word", word, word_len) }?;
        dictionary.dictionary.add(word);
        Ok(())
    })
}

/// Adds a word with a tag, which its tokens get when a text is tagged. The tag
/// replaces the one of a word that is there already. A word of one character
/// changes no boundary: it only gives its tag to a token that is this
/// character.
///
/// # Safety
///
/// As for `litsea_user_dictionary_add`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_user_dictionary_add_with_pos(
    dictionary: *mut LitseaUserDictionary,
    word: *const u8,
    word_len: usize,
    pos: LitseaUpos,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { handle_mut("dictionary", dictionary) }?;
        // SAFETY: by the contract of this function.
        let word = unsafe { text_arg("word", word, word_len) }?;
        dictionary.dictionary.add_with_pos(word, upos_arg(pos)?);
        Ok(())
    })
}

/// Sets the gate, from 0.0 to 1.0: a word is applied only where the model is
/// not too sure of the boundaries it changes. At 0.0 a word is applied only
/// where the model agrees, and at 1.0, or without a gate, wherever it occurs.
///
/// # Safety
///
/// `dictionary` is null or a dictionary that was not freed and that nothing
/// else uses during the call. `error` is null or a pointer the function may
/// write through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_user_dictionary_set_gate(
    dictionary: *mut LitseaUserDictionary,
    gate: f64,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let dictionary = unsafe { handle_mut("dictionary", dictionary) }?;
        set_gate(&mut dictionary.dictionary, gate)
    })
}

/// Sets the gate of a dictionary.
///
/// # Arguments
///
/// * `dictionary` - The dictionary.
/// * `gate` - The gate.
///
/// # Returns
///
/// `()`, or an invalid-argument error when the gate is not from 0.0 to 1.0.
fn set_gate(dictionary: &mut UserDictionary, gate: f64) -> CoreResult<()> {
    dictionary.set_gate(Some(gate)).map_err(CoreError::from)
}
