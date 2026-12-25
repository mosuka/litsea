//! Languages and part-of-speech tags, as the numbers Java passes and gets.
//!
//! The numbers are those of the C API (`LITSEA_LANGUAGE_*`, `LITSEA_UPOS_*`):
//! a language from 1, a tag from 1, and 0 for no tag. The enums `Language`
//! and `Upos` of the Java library hold the same numbers, which a test of
//! Java compares with the names the library gives for them.

use jni::Env;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::jint;
use litsea::{Language, Upos};
use litsea_binding_core::parse_language;

use crate::error::{NativeError, NativeResult};
use crate::text::utf8;

/// The number of no tag: a token of a segmenter that does not tag.
pub(crate) const NO_TAG: i32 = 0;

/// The language of a number Java passed.
///
/// # Arguments
///
/// * `number` - The number.
///
/// # Returns
///
/// The language.
///
/// # Errors
///
/// An invalid-argument error when the number is that of no language.
pub(crate) fn language_arg(number: jint) -> NativeResult<Language> {
    usize::try_from(number)
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| Language::ALL.get(index).copied())
        .ok_or_else(|| NativeError::invalid_argument(format!("{number} is not a language")))
}

/// The number of a language: its place in [`Language::ALL`], from 1, as in
/// the C API.
///
/// # Arguments
///
/// * `language` - The language.
///
/// # Returns
///
/// The number.
pub(crate) fn language_number(language: Language) -> jint {
    let index = Language::ALL.iter().position(|known| *known == language);
    index.expect("Language::ALL has every language") as jint + 1
}

/// The number of a tag: its place in [`Upos::ALL`], from 1, as in the C API.
///
/// # Arguments
///
/// * `tag` - The tag.
///
/// # Returns
///
/// The number, from 1 to 17.
pub(crate) fn tag_number(tag: Upos) -> jint {
    Upos::ALL
        .iter()
        .position(|known| *known == tag)
        .map_or(NO_TAG, |index| index as jint + 1)
}

/// The tag of a number Java passed.
///
/// # Arguments
///
/// * `number` - The number, from 1.
///
/// # Returns
///
/// The tag.
///
/// # Errors
///
/// An invalid-argument error when the number is that of no tag.
pub(crate) fn tag_arg(number: jint) -> NativeResult<Upos> {
    usize::try_from(number)
        .ok()
        .and_then(|number| number.checked_sub(1))
        .and_then(|index| Upos::ALL.get(index).copied())
        .ok_or_else(|| NativeError::invalid_argument(format!("{number} is not a tag")))
}

/// `Native.languageParse(byte[])`: the number of a language by its name or
/// code, as `litsea-binding-core` reads it.
pub(crate) fn language_parse<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    name: JByteArray<'local>,
) -> NativeResult<jint> {
    let name = utf8(env, &name, "name")?;
    Ok(language_number(parse_language(&name)?))
}

/// `Native.languageName(int)`: the name of a language.
pub(crate) fn language_name<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    number: jint,
) -> NativeResult<JString<'local>> {
    let language = language_arg(number)?;
    Ok(env.new_string(litsea_binding_core::language_name(language))?)
}

/// `Native.languageCount()`: the number of languages, whose numbers run from
/// 1 to it.
pub(crate) fn language_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jint> {
    Ok(Language::ALL.len() as jint)
}

/// `Native.tagParse(byte[])`: the number of a tag by its name.
pub(crate) fn tag_parse<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    name: JByteArray<'local>,
) -> NativeResult<jint> {
    let name = utf8(env, &name, "name")?;
    let tag: Upos = name.parse().map_err(|_| {
        let expected: Vec<String> = Upos::ALL.iter().map(Upos::to_string).collect();
        NativeError::invalid_argument(format!(
            "unknown UPOS tag {name:?} (expected one of {})",
            expected.join(", ")
        ))
    })?;
    Ok(tag_number(tag))
}

/// `Native.tagName(int)`: the name of a tag.
pub(crate) fn tag_name<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    number: jint,
) -> NativeResult<JString<'local>> {
    let tag = tag_arg(number)?;
    Ok(env.new_string(tag.to_string())?)
}

/// `Native.tagCount()`: the number of tags, whose numbers run from 1 to it.
pub(crate) fn tag_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jint> {
    Ok(Upos::ALL.len() as jint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_language_has_a_number() {
        for (&language, expected) in Language::ALL.iter().zip(1..) {
            let number = language_number(language);
            assert_eq!(number, expected, "{language}");
            assert_eq!(language_arg(number).unwrap(), language);
        }
    }

    #[test]
    fn a_number_of_no_language_is_refused() {
        for number in [0, Language::ALL.len() as jint + 1, -1] {
            assert!(language_arg(number).is_err(), "{number}");
        }
    }

    #[test]
    fn the_numbers_of_the_tags_are_those_of_the_c_api() {
        assert_eq!(tag_number(Upos::ADJ), 1);
        assert_eq!(tag_number(Upos::NOUN), 8);
        assert_eq!(tag_number(Upos::VERB), 16);
        assert_eq!(tag_number(Upos::X), 17);
        for tag in Upos::ALL {
            assert_eq!(tag_arg(tag_number(tag)).unwrap(), tag);
        }
        for number in [NO_TAG, 18, -1] {
            assert!(tag_arg(number).is_err(), "{number}");
        }
    }
}
