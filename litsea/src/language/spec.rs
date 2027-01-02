//! The settings of a language.

use crate::normalize::Rewrite;
use crate::packed_model::TemplateSet;

/// Everything the segmenter needs to know about a language. Each language
/// has one in its own file.
///
/// There are no default values, on purpose: a field left out is a compile
/// error, so adding a language or a setting makes each decision explicitly
/// rather than inheriting it silently. The files give the reasons.
pub(crate) struct LanguageSpec {
    /// The full name, as `Display` writes it and `FromStr` reads it.
    pub(super) name: &'static str,
    /// The language code: ISO 639-1, or ISO 639-3 for a language without one.
    pub(super) code: &'static str,
    /// The type codes the language can produce. The index of a code is its
    /// type id. The shared codes come first ("O" = 0, "P" = 1, "A" = 2,
    /// "N" = 3); the language's own follow from index 4.
    pub(super) type_codes: &'static [&'static str],
    /// Classifies a character into a type id with a `match` on character
    /// ranges. The table of `Language::char_type_id` is built from it.
    pub(super) classify: fn(char) -> u8,
    /// Brings text that can be written in two ways to the one of the training
    /// data, after NFC and before the characters are scored (issue #359), or
    /// `None` if the language has no such case. The words of a user dictionary
    /// are rewritten too; the words returned are those of the input.
    pub(super) rewrite: Option<Rewrite>,
    /// The type id of the whitespace class ("W"), or `None` if the language
    /// has none (its spaces fall into another class).
    pub(super) space_type_id: Option<u8>,
    /// The type id of the mark that separates the language's syllables (the
    /// tsheg of Tibetan, issue #416), or `None` if it has no such mark. The
    /// `SY*` templates read the syllables at the gap after the mark; without
    /// one, those around a space.
    pub(super) syllable_mark_type_id: Option<u8>,
    /// Whether a user-dictionary occurrence must start and end at a unit
    /// boundary (issue #357), that is, not between two characters of a run
    /// of letters, digits, combining marks and zero-width joiners and
    /// non-joiners (the units of `crate::syllable`).
    ///
    /// True for the languages whose words are made of whole units. There, an
    /// occurrence that starts or ends inside a unit (`York` in `Yorkshire`)
    /// cannot be a word.
    pub(super) user_words_at_unit_boundaries: bool,
    /// The template groups the language uses, beyond the base templates
    /// every language uses.
    pub(super) templates: TemplateSet,
    /// Whether the two gaps around a space are decided together (issue
    /// #333), for a language in which both always carry the same label. The
    /// segmenter then decides a single space between two other characters by
    /// the sum of the margins of its two gaps, and puts a boundary on every
    /// gap of a space at the edge of the sentence or of a run of spaces. A
    /// model with tag-dependent features decides the two gaps of a single
    /// space one by one (each decision depends on the previous ones) and
    /// gets only the boundaries at the edges and in runs.
    pub(super) joint_spaces: bool,
    /// Whether a space is always a word of its own (issue #594): the segmenter
    /// puts a boundary on both sides of every whitespace character, unless the
    /// user dictionary has a word with the space inside.
    ///
    /// True for the languages that are written without spaces between the
    /// words, and whose corpora have no word with a space inside. Their text
    /// has spaces in few places, such as between the words of a foreign name,
    /// and a model sees too few of them to decide every one right. Lao is
    /// written without spaces as well, but has such words (`ສຳ ລັບ`, "for"). Not
    /// to be set together with `joint_spaces`, which leaves the decision to the
    /// model.
    pub(super) separate_spaces: bool,
    /// Whether a capital right behind a small letter is always inside a word
    /// (issue #599), as in `YouTube` and `кВт`: the segmenter puts no boundary
    /// between the two, unless the user dictionary has one there.
    ///
    /// False for the languages that attach a pronoun to a word and can write it
    /// with a capital out of respect: `kepada|Nya`, `incontrar|La`, `decir|Le`.
    /// True for the others. Training data has few words with such a capital, and
    /// the models decide them by what they learned from others. Where the data of
    /// these languages has a boundary in such a place, a space is missing in
    /// nearly every case (`in|Texas`).
    pub(super) capitals_inside_words: bool,
}
