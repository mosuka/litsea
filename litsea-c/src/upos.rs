//! Part-of-speech tags, as numbers and as names.

use std::ffi::{CStr, c_char};

use litsea::Upos;
use litsea_binding_core::{CoreError, CoreResult};

use crate::error::{LitseaError, LitseaStatus};
use crate::handle::Out;
use crate::string::text_arg;

/// A part-of-speech tag of Universal Dependencies: one of the `LITSEA_UPOS_*`
/// constants. `LITSEA_UPOS_NONE` is no tag.
pub type LitseaUpos = u32;

/// No tag: that of a token that was segmented and not tagged.
pub const LITSEA_UPOS_NONE: LitseaUpos = 0;
/// Adjective.
pub const LITSEA_UPOS_ADJ: LitseaUpos = 1;
/// Adposition.
pub const LITSEA_UPOS_ADP: LitseaUpos = 2;
/// Adverb.
pub const LITSEA_UPOS_ADV: LitseaUpos = 3;
/// Auxiliary.
pub const LITSEA_UPOS_AUX: LitseaUpos = 4;
/// Coordinating conjunction.
pub const LITSEA_UPOS_CCONJ: LitseaUpos = 5;
/// Determiner.
pub const LITSEA_UPOS_DET: LitseaUpos = 6;
/// Interjection.
pub const LITSEA_UPOS_INTJ: LitseaUpos = 7;
/// Noun.
pub const LITSEA_UPOS_NOUN: LitseaUpos = 8;
/// Numeral.
pub const LITSEA_UPOS_NUM: LitseaUpos = 9;
/// Particle.
pub const LITSEA_UPOS_PART: LitseaUpos = 10;
/// Pronoun.
pub const LITSEA_UPOS_PRON: LitseaUpos = 11;
/// Proper noun.
pub const LITSEA_UPOS_PROPN: LitseaUpos = 12;
/// Punctuation.
pub const LITSEA_UPOS_PUNCT: LitseaUpos = 13;
/// Subordinating conjunction.
pub const LITSEA_UPOS_SCONJ: LitseaUpos = 14;
/// Symbol.
pub const LITSEA_UPOS_SYM: LitseaUpos = 15;
/// Verb.
pub const LITSEA_UPOS_VERB: LitseaUpos = 16;
/// Other.
pub const LITSEA_UPOS_X: LitseaUpos = 17;

/// The number of a tag.
///
/// # Arguments
///
/// * `tag` - The tag.
///
/// # Returns
///
/// One of `LITSEA_UPOS_ADJ` to `LITSEA_UPOS_X`.
pub(crate) fn number_of(tag: Upos) -> LitseaUpos {
    match tag {
        Upos::ADJ => LITSEA_UPOS_ADJ,
        Upos::ADP => LITSEA_UPOS_ADP,
        Upos::ADV => LITSEA_UPOS_ADV,
        Upos::AUX => LITSEA_UPOS_AUX,
        Upos::CCONJ => LITSEA_UPOS_CCONJ,
        Upos::DET => LITSEA_UPOS_DET,
        Upos::INTJ => LITSEA_UPOS_INTJ,
        Upos::NOUN => LITSEA_UPOS_NOUN,
        Upos::NUM => LITSEA_UPOS_NUM,
        Upos::PART => LITSEA_UPOS_PART,
        Upos::PRON => LITSEA_UPOS_PRON,
        Upos::PROPN => LITSEA_UPOS_PROPN,
        Upos::PUNCT => LITSEA_UPOS_PUNCT,
        Upos::SCONJ => LITSEA_UPOS_SCONJ,
        Upos::SYM => LITSEA_UPOS_SYM,
        Upos::VERB => LITSEA_UPOS_VERB,
        Upos::X => LITSEA_UPOS_X,
    }
}

/// The name of a tag.
///
/// # Arguments
///
/// * `tag` - The number.
///
/// # Returns
///
/// The name, or `None` for a number that is no tag.
fn name_of(tag: LitseaUpos) -> Option<&'static CStr> {
    Some(match tag {
        LITSEA_UPOS_ADJ => c"ADJ",
        LITSEA_UPOS_ADP => c"ADP",
        LITSEA_UPOS_ADV => c"ADV",
        LITSEA_UPOS_AUX => c"AUX",
        LITSEA_UPOS_CCONJ => c"CCONJ",
        LITSEA_UPOS_DET => c"DET",
        LITSEA_UPOS_INTJ => c"INTJ",
        LITSEA_UPOS_NOUN => c"NOUN",
        LITSEA_UPOS_NUM => c"NUM",
        LITSEA_UPOS_PART => c"PART",
        LITSEA_UPOS_PRON => c"PRON",
        LITSEA_UPOS_PROPN => c"PROPN",
        LITSEA_UPOS_PUNCT => c"PUNCT",
        LITSEA_UPOS_SCONJ => c"SCONJ",
        LITSEA_UPOS_SYM => c"SYM",
        LITSEA_UPOS_VERB => c"VERB",
        LITSEA_UPOS_X => c"X",
        _ => return None,
    })
}

/// Reads the tag a caller passed.
///
/// # Arguments
///
/// * `tag` - The number.
///
/// # Returns
///
/// The tag, or an invalid-argument error when the number is that of none.
pub(crate) fn upos_arg(tag: LitseaUpos) -> CoreResult<Upos> {
    Upos::ALL
        .into_iter()
        .find(|known| number_of(*known) == tag)
        .ok_or_else(|| CoreError::invalid_argument(format!("{tag} is not a part-of-speech tag")))
}

/// The name of a tag (`"NOUN"`), as text that ends with a NUL and is static.
/// `NULL` for `LITSEA_UPOS_NONE` and for a number that is no tag.
#[unsafe(no_mangle)]
pub extern "C" fn litsea_upos_name(tag: LitseaUpos) -> *const c_char {
    guard_or!(std::ptr::null(), {
        name_of(tag).map_or(std::ptr::null(), |name| name.as_ptr())
    })
}

/// Reads a tag from its name (`"NOUN"`) and stores it in `out`.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes. `out` and `error` are each null or a pointer the function may write
/// through.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn litsea_upos_parse(
    name: *const u8,
    name_len: usize,
    out: *mut LitseaUpos,
    error: *mut *mut LitseaError,
) -> LitseaStatus {
    guard_status!(error, {
        // SAFETY: by the contract of this function.
        let name = unsafe { text_arg("name", name, name_len) }?;
        let tag: Upos = name
            .parse()
            .map_err(|err: litsea::ParseUposError| CoreError::invalid_argument(err.to_string()))?;
        // SAFETY: by the contract of this function.
        unsafe { Out::new("out", out) }?.store(number_of(tag));
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{LITSEA_STATUS_INVALID_ARGUMENT, LITSEA_STATUS_OK};
    use crate::test_support::fails;

    #[test]
    fn every_tag_has_a_number_and_its_name() {
        for (index, tag) in Upos::ALL.into_iter().enumerate() {
            let number = number_of(tag);
            assert_eq!(number as usize, index + 1, "{tag}");
            assert_eq!(upos_arg(number).unwrap(), tag);
            // SAFETY: the function returns static text that ends with a NUL.
            let name = unsafe { CStr::from_ptr(litsea_upos_name(number)) }.to_str().unwrap();
            assert_eq!(name, tag.to_string());
            let mut parsed = LITSEA_UPOS_NONE;
            // SAFETY: the pointers are those of this test.
            let status = unsafe {
                litsea_upos_parse(name.as_ptr(), name.len(), &mut parsed, std::ptr::null_mut())
            };
            assert_eq!((status, parsed), (LITSEA_STATUS_OK, number));
        }
    }

    #[test]
    fn a_number_or_a_name_of_no_tag_is_refused() {
        for number in [LITSEA_UPOS_NONE, LITSEA_UPOS_X + 1, u32::MAX] {
            assert!(upos_arg(number).is_err());
            assert!(litsea_upos_name(number).is_null());
        }
        let name = "NOPE";
        let mut tag = 42;
        let message = fails(LITSEA_STATUS_INVALID_ARGUMENT, |error| {
            // SAFETY: the pointers are those of this test.
            unsafe { litsea_upos_parse(name.as_ptr(), name.len(), &mut tag, error) }
        });
        assert!(message.contains("NOPE"), "{message}");
        assert_eq!(tag, 42);
    }
}
