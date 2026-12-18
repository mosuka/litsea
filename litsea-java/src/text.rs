//! Texts from Java: the Java library encodes a string to UTF-8 (refusing a
//! lone surrogate, which has no UTF-8) and passes the bytes, which are read
//! here as a `str`. JNI's own strings are modified UTF-8, which a lone
//! surrogate passes through.
//!
//! Several texts (a batch, the words of a user dictionary) come as the bytes
//! of all of them and the end of each, so that one call copies one array.

use std::path::PathBuf;

use jni::Env;
use jni::objects::{JByteArray, JIntArray};

use crate::error::{NativeError, NativeResult};

/// The bytes of a `byte[]` of UTF-8, as a `String`.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `bytes` - The array.
/// * `what` - What the text is, for the messages.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// An invalid-argument error when the array is null or not UTF-8.
pub(crate) fn utf8(env: &Env<'_>, bytes: &JByteArray<'_>, what: &str) -> NativeResult<String> {
    if bytes.is_null() {
        return Err(NativeError::invalid_argument(format!("{what} is null")));
    }
    let bytes = env.convert_byte_array(bytes)?;
    String::from_utf8(bytes)
        .map_err(|e| NativeError::invalid_argument(format!("{what} is not UTF-8: {e}")))
}

/// A path, as UTF-8.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `bytes` - The array.
/// * `what` - What the path is, for the messages.
///
/// # Returns
///
/// The path.
///
/// # Errors
///
/// As [`utf8`].
pub(crate) fn path(env: &Env<'_>, bytes: &JByteArray<'_>, what: &str) -> NativeResult<PathBuf> {
    Ok(PathBuf::from(utf8(env, bytes, what)?))
}

/// Several texts: the UTF-8 of all of them, and the end of each.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `texts` - The bytes of the texts, one after the other.
/// * `ends` - The byte offset where each text ends.
/// * `what` - What the texts are, for the messages.
///
/// # Returns
///
/// All the texts and the end of each, which [`split`] cuts.
///
/// # Errors
///
/// An invalid-argument error when an array is null, the bytes are not
/// UTF-8, or the ends do not cut them at characters in order.
pub(crate) fn texts(
    env: &Env<'_>,
    texts: &JByteArray<'_>,
    ends: &JIntArray<'_>,
    what: &str,
) -> NativeResult<(String, Vec<usize>)> {
    let all = utf8(env, texts, what)?;
    if ends.is_null() {
        return Err(NativeError::invalid_argument(format!("the ends of {what} are null")));
    }
    let mut buffer = vec![0i32; ends.len(env)?];
    ends.get_region(env, 0, &mut buffer)?;
    let bounds = bounds(&all, &buffer, what)?;
    Ok((all, bounds))
}

/// Checks the ends of texts in the UTF-8 of all of them.
///
/// # Arguments
///
/// * `all` - The texts, one after the other.
/// * `ends` - The end of each, as Java gave it.
/// * `what` - What the texts are, for the messages.
///
/// # Returns
///
/// The ends, in order, each at a character, the last at most the end of
/// `all`.
///
/// # Errors
///
/// An invalid-argument error for an end that goes back, is negative, is
/// past `all` or cuts a character.
fn bounds(all: &str, ends: &[i32], what: &str) -> NativeResult<Vec<usize>> {
    let mut previous = 0;
    let mut bounds = Vec::with_capacity(ends.len());
    for &end in ends {
        let end = usize::try_from(end).unwrap_or(usize::MAX);
        if end < previous || end > all.len() || !all.is_char_boundary(end) {
            return Err(NativeError::invalid_argument(format!(
                "the end {end} of one of {what} is not in them"
            )));
        }
        bounds.push(end);
        previous = end;
    }
    Ok(bounds)
}

/// The texts, as slices of all of them.
///
/// # Arguments
///
/// * `all` - The texts, one after the other.
/// * `ends` - The end of each, which [`texts`] checked.
///
/// # Returns
///
/// One slice per end.
pub(crate) fn split<'a>(all: &'a str, ends: &[usize]) -> Vec<&'a str> {
    let mut start = 0;
    ends.iter()
        .map(|&end| {
            let text = &all[start..end];
            start = end;
            text
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_cut_the_texts_in_order() {
        let all = "すもももももabc";
        let ends = bounds(all, &[6, 18, 18, 21], "texts").unwrap();
        assert_eq!(split(all, &ends), ["すも", "もももも", "", "abc"]);
        assert!(split(all, &[]).is_empty());
    }

    #[test]
    fn an_end_that_is_not_at_a_character_in_order_is_refused() {
        let all = "すもも";
        for ends in [&[1][..], &[6, 3], &[10], &[-1]] {
            let error = bounds(all, ends, "texts").unwrap_err();
            assert!(matches!(error, NativeError::Litsea { code: 1, .. }), "{ends:?}: {error:?}");
        }
    }
}
