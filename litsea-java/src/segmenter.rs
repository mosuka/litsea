//! Segmenters: made from a model (a path, its bytes or a URI) with a user
//! dictionary, and the tokens of texts.
//!
//! The tokens of a text come back as one `int[]`, five numbers per token:
//! its range in UTF-16 code units (start, end), its range in bytes of UTF-8
//! (start, end) and the number of its tag ([`crate::values`], 0 for none).
//! The tokens tile the text, so Java cuts each surface out of its own
//! string: no string comes back, and no Java object is made per token.

use jni::Env;
use jni::objects::{JByteArray, JClass, JIntArray, JObjectArray};
use jni::sys::{jboolean, jdouble, jint, jlong};
use litsea::{Upos, UserDictionary};
use litsea_binding_core::{CoreSegmenter, build_user_dictionary_with_tags};

use crate::error::{NativeError, NativeResult, code};
use crate::handle::{borrow, free, into_handle};
use crate::text::{path, split, texts, utf8};
use crate::values::{NO_TAG, language_arg, language_number, tag_arg, tag_number};

/// The numbers of a token in the `int[]` of a text.
pub(crate) const INTS_PER_TOKEN: usize = 5;

/// The user dictionary of a segmenter, from what Java passed: the words, one
/// tag number for each (0 for a word without a tag), and the gate.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `words` - The UTF-8 of the words, one after the other.
/// * `ends` - The end of each word.
/// * `tags` - The tag of each word, 0 for none.
/// * `has_gate` - Whether `gate` is set.
/// * `gate` - The flip-ratio gate.
///
/// # Returns
///
/// The dictionary, or `None` when there is no word.
///
/// # Errors
///
/// An invalid-argument error for arrays that do not match, a tag number of
/// no tag, or a gate `litsea-binding-core` refuses (also with no word).
fn dictionary(
    env: &Env<'_>,
    words: &JByteArray<'_>,
    ends: &JIntArray<'_>,
    tags: &JIntArray<'_>,
    has_gate: jboolean,
    gate: jdouble,
) -> NativeResult<Option<UserDictionary>> {
    let (all, ends) = texts(env, words, ends, "the user words")?;
    let words = split(&all, &ends);
    if tags.is_null() {
        return Err(NativeError::invalid_argument("the tags of the user words are null"));
    }
    let mut numbers = vec![0i32; tags.len(env)?];
    tags.get_region(env, 0, &mut numbers)?;
    if numbers.len() != words.len() {
        return Err(NativeError::invalid_argument(format!(
            "{} user words have {} tags",
            words.len(),
            numbers.len()
        )));
    }
    let mut untagged = Vec::new();
    let mut tagged = Vec::new();
    for (word, number) in words.into_iter().zip(numbers) {
        if number == NO_TAG {
            untagged.push(word);
        } else {
            tagged.push((word, tag_arg(number)?.to_string()));
        }
    }
    let gate = if has_gate { Some(gate) } else { None };
    Ok(build_user_dictionary_with_tags(&untagged, &tagged, gate)?)
}

/// `Native.segmenterOpen(int, byte[], byte[], int[], int[], boolean,
/// double)`: a segmenter from a model file.
#[allow(clippy::too_many_arguments)]
pub(crate) fn segmenter_open<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    model: JByteArray<'local>,
    words: JByteArray<'local>,
    ends: JIntArray<'local>,
    tags: JIntArray<'local>,
    has_gate: jboolean,
    gate: jdouble,
) -> NativeResult<jlong> {
    let language = language_arg(language)?;
    let model = path(env, &model, "the path of the model")?;
    let dictionary = dictionary(env, &words, &ends, &tags, has_gate, gate)?;
    let segmenter = CoreSegmenter::from_path_with(language, &model, dictionary)?;
    Ok(into_handle(segmenter))
}

/// `Native.segmenterOpenBytes(int, byte[], byte[], int[], int[], boolean,
/// double)`: a segmenter from the bytes of a model.
#[allow(clippy::too_many_arguments)]
pub(crate) fn segmenter_open_bytes<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    model: JByteArray<'local>,
    words: JByteArray<'local>,
    ends: JIntArray<'local>,
    tags: JIntArray<'local>,
    has_gate: jboolean,
    gate: jdouble,
) -> NativeResult<jlong> {
    let language = language_arg(language)?;
    if model.is_null() {
        return Err(NativeError::invalid_argument("the model is null"));
    }
    let bytes = env.convert_byte_array(&model)?;
    let dictionary = dictionary(env, &words, &ends, &tags, has_gate, gate)?;
    let segmenter = CoreSegmenter::from_bytes_with(language, &bytes, dictionary)?;
    Ok(into_handle(segmenter))
}

/// `Native.segmenterOpenUri(int, byte[], byte[], int[], int[], boolean,
/// double)`: a segmenter from a model URI (a path, `file://`, or
/// `http(s)://`), which blocks the thread while it is fetched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn segmenter_open_uri<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    language: jint,
    uri: JByteArray<'local>,
    words: JByteArray<'local>,
    ends: JIntArray<'local>,
    tags: JIntArray<'local>,
    has_gate: jboolean,
    gate: jdouble,
) -> NativeResult<jlong> {
    let language = language_arg(language)?;
    let uri = utf8(env, &uri, "the URI of the model")?;
    let dictionary = dictionary(env, &words, &ends, &tags, has_gate, gate)?;
    let segmenter = CoreSegmenter::from_uri_blocking_with(language, &uri, dictionary)?;
    Ok(into_handle(segmenter))
}

/// `Native.segmenterFree(long)`.
pub(crate) fn segmenter_free<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<()> {
    // SAFETY: the Java library passes the address of a segmenter once, after
    // its last call.
    unsafe { free::<CoreSegmenter>(handle) };
    Ok(())
}

/// `Native.segmenterLanguage(long)`: the number of the language.
pub(crate) fn segmenter_language<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jint> {
    // SAFETY: the Java library passes the address of a live segmenter.
    let segmenter = unsafe { borrow::<CoreSegmenter>(handle, "segmenter") }?;
    Ok(language_number(segmenter.language()))
}

/// `Native.segmenterHasPos(long)`: whether the segmenter tags.
pub(crate) fn segmenter_has_pos<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
) -> NativeResult<jboolean> {
    // SAFETY: the Java library passes the address of a live segmenter.
    let segmenter = unsafe { borrow::<CoreSegmenter>(handle, "segmenter") }?;
    Ok(segmenter.has_pos())
}

/// `Native.segmenterSegment(long, byte[], boolean)`: the tokens of a text,
/// tagged when `with_pos` is true.
pub(crate) fn segmenter_segment<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    text: JByteArray<'local>,
    with_pos: jboolean,
) -> NativeResult<JIntArray<'local>> {
    let text = utf8(env, &text, "the text")?;
    // SAFETY: the Java library passes the address of a live segmenter.
    let segmenter = unsafe { borrow::<CoreSegmenter>(handle, "segmenter") }?;
    let mut ints = Vec::new();
    let mut failure = None;
    segmenter.visit_tokens(&[&text], with_pos, |ranges, tags| match pack(&text, ranges, tags) {
        Ok(packed) => ints = packed,
        Err(e) => failure = Some(e),
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    int_array(env, &ints)
}

/// `Native.segmenterSegmentBatch(long, byte[], int[], boolean)`: the tokens
/// of several texts, one `int[]` each.
pub(crate) fn segmenter_segment_batch<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    handle: jlong,
    all: JByteArray<'local>,
    ends: JIntArray<'local>,
    with_pos: jboolean,
) -> NativeResult<JObjectArray<'local, JIntArray<'local>>> {
    let (all, ends) = texts(env, &all, &ends, "the texts")?;
    let texts = split(&all, &ends);
    // SAFETY: the Java library passes the address of a live segmenter.
    let segmenter = unsafe { borrow::<CoreSegmenter>(handle, "segmenter") }?;
    let mut packed = Vec::with_capacity(texts.len());
    let mut failure = None;
    let mut index = 0;
    segmenter.visit_tokens(&texts, with_pos, |ranges, tags| {
        if failure.is_none() {
            match pack(texts[index], ranges, tags) {
                Ok(ints) => packed.push(ints),
                Err(e) => failure = Some(e),
            }
        }
        index += 1;
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    let outer = JObjectArray::<JIntArray>::new(env, packed.len(), JIntArray::default())?;
    for (index, ints) in packed.iter().enumerate() {
        let inner = int_array(env, ints)?;
        outer.set_element(env, index, &inner)?;
        // A batch makes many arrays: each local reference is let go at once.
        env.delete_local_ref(inner);
    }
    Ok(outer)
}

/// A Java `int[]` of numbers.
///
/// # Arguments
///
/// * `env` - The JNI environment of the call.
/// * `ints` - The numbers.
///
/// # Returns
///
/// The array.
///
/// # Errors
///
/// An error of JNI when the array cannot be made.
fn int_array<'local>(env: &mut Env<'local>, ints: &[i32]) -> NativeResult<JIntArray<'local>> {
    let array = env.new_int_array(ints.len())?;
    array.set_region(env, 0, ints)?;
    Ok(array)
}

/// The numbers of the tokens of a text: for each, its UTF-16 range, its
/// byte range and its tag number.
///
/// The UTF-16 offsets are counted in one pass, as the ranges go forward.
///
/// # Arguments
///
/// * `text` - The text.
/// * `ranges` - The byte ranges of the tokens, in order.
/// * `tags` - The tag of each token, or `None` when they are not tagged.
///
/// # Returns
///
/// [`INTS_PER_TOKEN`] numbers per token.
///
/// # Errors
///
/// A runtime error when a range goes back, is not in the text or not at
/// characters, or an offset does not fit in an `int`; none of these happen
/// with the ranges of `litsea-binding-core`, which tile the text.
pub(crate) fn pack(
    text: &str,
    ranges: &[(usize, usize)],
    tags: Option<&[Upos]>,
) -> NativeResult<Vec<i32>> {
    let mut ints = Vec::with_capacity(ranges.len() * INTS_PER_TOKEN);
    let mut byte = 0;
    let mut unit = 0;
    for (index, &(start, end)) in ranges.iter().enumerate() {
        let (Some(before), Some(surface)) = (text.get(byte..start), text.get(start..end)) else {
            return Err(NativeError::new(
                code::RUNTIME,
                format!("the token {start}..{end} is not in order in the text"),
            ));
        };
        unit += utf16_len(before);
        let unit_start = unit;
        unit += utf16_len(surface);
        byte = end;
        let tag = tags.and_then(|tags| tags.get(index)).map_or(NO_TAG, |tag| tag_number(*tag));
        for value in [unit_start, unit, start, end] {
            ints.push(i32::try_from(value).map_err(|_| {
                NativeError::new(code::RUNTIME, "the text is too long for the offsets of Java")
            })?);
        }
        ints.push(tag);
    }
    Ok(ints)
}

/// The length of a text in UTF-16 code units, as a Java string has it.
fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offsets_are_in_utf16_and_in_bytes() {
        // A character outside the BMP (two code units), a combining mark and
        // a space.
        let text = "a😀e\u{301} b";
        let ranges = [(0, 1), (1, 5), (5, 8), (8, 9), (9, 10)];
        let ints = pack(text, &ranges, None).unwrap();
        assert_eq!(
            ints,
            [
                0, 1, 0, 1, 0, //
                1, 3, 1, 5, 0, //
                3, 5, 5, 8, 0, //
                5, 6, 8, 9, 0, //
                6, 7, 9, 10, 0,
            ]
        );
    }

    #[test]
    fn the_tags_are_their_numbers() {
        let ints = pack("すもも", &[(0, 9)], Some(&[Upos::NOUN])).unwrap();
        assert_eq!(ints, [0, 3, 0, 9, 8]);
    }

    #[test]
    fn a_range_that_goes_back_is_refused() {
        assert!(pack("abc", &[(1, 2), (0, 1)], None).is_err());
        assert!(pack("すもも", &[(0, 1)], None).is_err());
        assert!(pack("abc", &[(0, 4)], None).is_err());
    }
}
