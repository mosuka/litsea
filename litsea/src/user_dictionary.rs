//! User dictionary: words the segmenter must emit as single tokens (issue
//! #263), optionally with a UPOS tag for POS tagging (issue #264).
//!
//! A [`UserDictionary`] stores registered words in a trie keyed by Unicode
//! scalar values, the same `u32` codes that `Segmenter::segment_into` packs
//! into its context buffer, so matching walks the packed codes directly
//! without decoding the sentence again. The matching semantics (in English,
//! Vietnamese, Korean, French, Spanish, Portuguese, Russian, German, Persian and
//! Indonesian only occurrences at unit boundaries, both edges of an occurrence
//! forced to be boundaries, no boundary inside it, leftmost-longest resolution of
//! overlapping occurrences, and the optional gate) and the tag semantics are
//! documented on [`UserDictionary`] and implemented in `crate::segmenter`.

use rustc_hash::FxHashMap;
use unicode_normalization::UnicodeNormalization;

use crate::error::{LitseaError, Result};
use crate::normalize::{Rewrite, is_nfc};
use crate::upos::Upos;

/// Node id of the trie root.
const ROOT: u32 = 0;

/// Returns the character of a one-character word.
///
/// # Arguments
/// * `word` - The word to look at.
///
/// # Returns
/// `Some(ch)` if `word` is exactly one character, otherwise `None`.
fn single_char(word: &str) -> Option<char> {
    let mut chars = word.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => Some(ch),
        _ => None,
    }
}

/// A set of words that [`Segmenter`](crate::segmenter::Segmenter) emits as
/// single tokens where they occur in the input.
///
/// # Semantics
///
/// - In English, Vietnamese, Korean, French, Spanish, Portuguese, Russian,
///   German, Persian and Indonesian an occurrence must start and end at a unit boundary
///   (issue #357): not between two characters of a run of letters, digits,
///   combining marks (U+0300–U+036F) and zero-width joiners and non-joiners
///   (U+200D and U+200C). Their words are made of whole runs, so `York` is not
///   applied inside `Yorkshire`, while it is next to a space or punctuation.
///   An occurrence refused this way takes part neither in the gate nor in
///   leftmost-longest. In the other languages, whose words split runs of
///   letters, a word is applied wherever its characters occur.
/// - An occurrence of a registered word is emitted as exactly one token:
///   the segmenter forces a boundary at each edge of the occurrence and
///   suppresses every boundary inside it. A forced decision enters the
///   model's boundary-tag history like a model decision would, so the
///   positions after the word are scored with consistent features.
/// - Occurrences that overlap are resolved leftmost-longest: scanning the
///   sentence from the left, the longest registered word starting at the
///   current position wins, and the scan resumes after it.
/// - Words are compared in the form the segmenter gives its input (issue
///   #359): the word and the input are both in Unicode NFC, so a word
///   registered in NFD matches NFC text and the reverse. A Vietnamese
///   segmenter also moves the tone mark of an open syllable ending in
///   `oa`, `oe` or `uy` to the first vowel, in its input and in the
///   dictionary it is given, so `hoà` and `hòa` are one word, and a Persian
///   segmenter reads the Arabic letters `ي`, `ى` and `ك` as `ی` and `ک`
///   (two words that become one this way count once in [`len`](Self::len)).
///   There is no case folding and no width normalization.
///   [`contains`](Self::contains) and [`pos`](Self::pos) compare the same
///   way. A word may contain a
///   space; for languages whose models emit spaces as tokens (Korean,
///   English), such a word becomes one token that contains the space.
/// - A word of one character has no inside to keep together, so it never
///   constrains segmentation: [`add`](Self::add) does not store it, and
///   [`add_with_pos`](Self::add_with_pos) stores it as a tag-only entry
///   (see below). The empty string is never stored.
///
/// # Tags
///
/// A word registered with [`add_with_pos`](Self::add_with_pos) carries a
/// UPOS tag (issue #264). In
/// [`Segmenter::segment_with_pos`](crate::segmenter::Segmenter::segment_with_pos),
/// every token whose surface is a tagged word gets that tag instead of
/// the tagger's — whether the lexicon would have fixed the tag or the
/// stage-2 tagger would have decided it — and every other token keeps the
/// tagger's tag. Without a gate, in the languages that match anywhere, the
/// tagged tokens are exactly the occurrences the dictionary forces; an
/// occurrence that the gate or the unit-boundary rule refuses, but that
/// the model segments exactly as registered anyway, is tagged as well. An untagged word is tagged by the two-stage path like any other
/// word, and [`Segmenter::segment`](crate::segmenter::Segmenter::segment)
/// ignores tags altogether.
///
/// A word of one character registered with a tag is a tag-only entry
/// (issue #276). It is never matched, so it forces no boundary and the
/// gate does not apply to it; only a token that is exactly that character
/// gets the tag, while the character inside a longer token keeps the
/// tagger's. Whether it applies therefore depends on the model emitting
/// the character as a token of its own. Like every tag it is context
/// free: an entry for a function word such as `で` retags every
/// occurrence, whatever its role in the sentence.
///
/// # Gate
///
/// With a gate set ([`set_gate`](Self::set_gate)), an occurrence is applied
/// only if its *flip ratio* is at most the gate. The flip ratio is the sum
/// of the model's absolute scores at the positions whose unconstrained
/// decision the word would overturn, divided by the sum of the absolute
/// scores at every position the word constrains, so it lies in `0.0..=1.0`
/// and needs no per-model tuning: `0.0` applies a word only where the
/// model already agrees with it, `1.0` applies it everywhere. The gate
/// guards dictionaries that contain short or ambiguous entries (a
/// two-character fragment registered as a word breaks every other word it
/// occurs in); with no gate (the default) a registered word always wins.
///
/// # Example
///
/// ```
/// use litsea::upos::Upos;
/// use litsea::user_dictionary::UserDictionary;
///
/// let mut dictionary = UserDictionary::from_words(["雪だるま", "新幹線"]);
/// assert_eq!(dictionary.len(), 2);
/// assert!(dictionary.contains("新幹線"));
/// assert!(!dictionary.add("あ")); // one character without a tag: not stored
/// assert!(dictionary.add_with_pos("チャットGPT", Upos::PROPN));
/// assert_eq!(dictionary.pos("チャットGPT"), Some(Upos::PROPN));
/// assert_eq!(dictionary.pos("新幹線"), None); // registered without a tag
/// assert!(dictionary.add_with_pos("楓", Upos::PROPN)); // a tag-only entry
/// assert_eq!(dictionary.pos("楓"), Some(Upos::PROPN));
/// dictionary.set_gate(Some(0.5)).unwrap();
/// assert_eq!(dictionary.gate(), Some(0.5));
/// ```
#[derive(Debug, Clone)]
pub struct UserDictionary {
    /// Trie edges: `(parent node, character code)` → child node.
    edges: FxHashMap<(u32, u32), u32>,
    /// Whether the node with the given id ends a registered word. Index 0
    /// is the root.
    terminal: Vec<bool>,
    /// UPOS tags of the words registered with a tag (#264), keyed by the
    /// word's terminal node. Untagged words have no entry, so a dictionary
    /// without tags keeps this map empty.
    tags: FxHashMap<u32, Upos>,
    /// UPOS tags of the one-character words registered with a tag (#276).
    /// They are tag-only entries, kept out of the trie so that matching
    /// never sees them.
    char_tags: FxHashMap<char, Upos>,
    /// Number of registered words, the one-character entries included.
    len: usize,
    /// Length in characters of the longest word in the trie (0 when the
    /// trie is empty).
    max_len: usize,
    /// Optional flip-ratio gate in `0.0..=1.0`; `None` applies every
    /// occurrence.
    gate: Option<f64>,
    /// The rewriting of a language that words and lookups also get (#359),
    /// set by [`with_rewrite`](Self::with_rewrite).
    rewrite: Option<Rewrite>,
}

/// The characters a word is stored and looked up by (#359).
enum Key<'a> {
    /// The word's own characters: it is NFC and no rewriting applies.
    Word(&'a str),
    /// The word's NFC form, with the rewriting of a language if one applies.
    Codes(Vec<u32>),
}

impl Key<'_> {
    /// Returns the character of a one-character key.
    fn single_char(&self) -> Option<char> {
        match self {
            Key::Word(word) => single_char(word),
            Key::Codes(codes) => match codes.as_slice() {
                [code] => char::from_u32(*code),
                _ => None,
            },
        }
    }

    /// Returns the key as character codes.
    fn into_codes(self) -> Vec<u32> {
        match self {
            Key::Word(word) => word.chars().map(u32::from).collect(),
            Key::Codes(codes) => codes,
        }
    }
}

impl Default for UserDictionary {
    fn default() -> Self {
        Self::new()
    }
}

impl UserDictionary {
    /// Creates an empty dictionary with no gate.
    ///
    /// # Returns
    /// A dictionary that matches nothing until words are added.
    #[must_use]
    pub fn new() -> Self {
        Self {
            edges: FxHashMap::default(),
            terminal: vec![false],
            tags: FxHashMap::default(),
            char_tags: FxHashMap::default(),
            len: 0,
            max_len: 0,
            gate: None,
            rewrite: None,
        }
    }

    /// Returns the key a word is stored and looked up by: its NFC form,
    /// with the rewriting of a language once
    /// [`with_rewrite`](Self::with_rewrite) applied (#359).
    ///
    /// # Arguments
    /// * `word` - The word.
    ///
    /// # Returns
    /// The key; the word itself when it is already NFC and no rewrite
    /// applies.
    fn key<'w>(&self, word: &'w str) -> Key<'w> {
        if self.rewrite.is_none() && is_nfc(word) {
            return Key::Word(word);
        }
        let mut codes: Vec<u32> = word.nfc().map(u32::from).collect();
        if let Some(rewrite) = self.rewrite {
            rewrite(&mut codes);
        }
        Key::Codes(codes)
    }

    /// Returns the dictionary with every word rewritten, and with later words
    /// and lookups rewritten the same way (#359); the segmenter of a language
    /// with a rewriting (Vietnamese and Persian) applies it to the dictionary
    /// it is given.
    ///
    /// Two tagged words that become one keep the tag of one of them.
    ///
    /// # Arguments
    /// * `rewrite` - The rewriting of the language.
    ///
    /// # Returns
    /// The rebuilt dictionary, with the same gate.
    pub(crate) fn with_rewrite(self, rewrite: Rewrite) -> Self {
        if self.rewrite.is_some_and(|applied| std::ptr::fn_addr_eq(applied, rewrite)) {
            return self;
        }
        let mut parents = vec![(ROOT, 0u32); self.terminal.len()];
        for (&(parent, code), &child) in &self.edges {
            parents[child as usize] = (parent, code);
        }
        let mut rebuilt = Self::new();
        rebuilt.rewrite = Some(rewrite);
        rebuilt.gate = self.gate;
        for (&c, &tag) in &self.char_tags {
            let mut code = [u32::from(c)];
            rewrite(&mut code);
            rebuilt.char_tags.insert(char::from_u32(code[0]).unwrap_or(c), tag);
        }
        rebuilt.len = rebuilt.char_tags.len();
        let mut codes = Vec::new();
        for (node, _) in self.terminal.iter().enumerate().filter(|&(_, &t)| t) {
            codes.clear();
            let mut at = node as u32;
            while at != ROOT {
                let (parent, code) = parents[at as usize];
                codes.push(code);
                at = parent;
            }
            codes.reverse();
            rewrite(&mut codes);
            if let Some((terminal, _)) = rebuilt.insert_codes(&codes)
                && let Some(&tag) = self.tags.get(&(node as u32))
            {
                rebuilt.tags.insert(terminal, tag);
            }
        }
        rebuilt
    }

    /// Creates a dictionary from an iterator of words.
    ///
    /// Each word goes through [`add`](Self::add), so words of one character
    /// or less and duplicates are skipped silently (a one-character word
    /// needs a tag, see [`add_with_pos`](Self::add_with_pos)).
    ///
    /// # Arguments
    /// * `words` - The words to register.
    ///
    /// # Returns
    /// The dictionary holding every word of two or more characters from
    /// `words`, with no gate.
    pub fn from_words<I, S>(words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut dictionary = Self::new();
        for word in words {
            dictionary.add(word.as_ref());
        }
        dictionary
    }

    /// Registers a word.
    ///
    /// A word that is already registered keeps its tag, if it has one. A
    /// word of one character is not stored: it has no inside to keep
    /// together, and only [`add_with_pos`](Self::add_with_pos) registers
    /// it, as a tag-only entry.
    ///
    /// # Arguments
    /// * `word` - The word to register, matched later in NFC (see the type documentation).
    ///
    /// # Returns
    /// `true` if the word was newly registered; `false` if it has fewer
    /// than two characters or was already registered.
    pub fn add(&mut self, word: &str) -> bool {
        self.insert(word).is_some_and(|(_, added)| added)
    }

    /// Registers a word with a UPOS tag (issue #264).
    ///
    /// A word of two or more characters constrains segmentation exactly
    /// like one registered with [`add`](Self::add); the tag only affects
    /// [`Segmenter::segment_with_pos`](crate::segmenter::Segmenter::segment_with_pos),
    /// which gives every token whose surface is this word the tag. A word
    /// of one character becomes a tag-only entry (issue #276): it
    /// constrains nothing, and only a token that is exactly that character
    /// gets the tag (see the type documentation).
    ///
    /// # Arguments
    /// * `word` - The word to register, matched later in NFC (see the type documentation).
    /// * `pos` - The tag to give the word's tokens. If the word is already
    ///   registered, its tag is set to `pos`, replacing any earlier one.
    ///
    /// # Returns
    /// `true` if the word was newly registered; `false` if it is empty
    /// (nothing is stored, the tag included) or was already registered
    /// (its tag is still set).
    pub fn add_with_pos(&mut self, word: &str, pos: Upos) -> bool {
        let key = self.key(word);
        if let Some(ch) = key.single_char() {
            let added = self.char_tags.insert(ch, pos).is_none();
            self.len += usize::from(added);
            return added;
        }
        let Some((node, added)) = self.insert_codes(&key.into_codes()) else {
            return false;
        };
        self.tags.insert(node, pos);
        added
    }

    /// Inserts a word into the trie, shared by [`add`](Self::add) and
    /// [`add_with_pos`](Self::add_with_pos).
    ///
    /// # Arguments
    /// * `word` - The word to register; stored by its key
    ///   ([`key`](Self::key)).
    ///
    /// # Returns
    /// `None` if the key has fewer than two characters (nothing is
    /// stored); otherwise the word's terminal node and whether the word
    /// was newly registered.
    fn insert(&mut self, word: &str) -> Option<(u32, bool)> {
        let codes = self.key(word).into_codes();
        self.insert_codes(&codes)
    }

    /// Inserts a key into the trie.
    ///
    /// # Arguments
    /// * `codes` - The key's characters as Unicode scalar values.
    ///
    /// # Returns
    /// `None` if the key has fewer than two characters (nothing is
    /// stored); otherwise its terminal node and whether it was newly
    /// registered.
    fn insert_codes(&mut self, codes: &[u32]) -> Option<(u32, bool)> {
        let char_count = codes.len();
        if char_count < 2 {
            return None;
        }
        let mut node = ROOT;
        for &code in codes {
            let next_id = self.terminal.len() as u32;
            node = *self.edges.entry((node, code)).or_insert_with(|| {
                // Deferred push: the closure runs only when the edge is new,
                // and `next_id` is the id the pushed node will get.
                next_id
            });
            if node == next_id {
                self.terminal.push(false);
            }
        }
        let slot = &mut self.terminal[node as usize];
        if *slot {
            return Some((node, false));
        }
        *slot = true;
        self.len += 1;
        self.max_len = self.max_len.max(char_count);
        Some((node, true))
    }

    /// Returns the trie node a word leads to.
    ///
    /// # Arguments
    /// * `key` - The key of the word to walk ([`key`](Self::key)).
    ///
    /// # Returns
    /// The node reached after the word's last character, or `None` if the
    /// trie has no path for the word. The node ends a registered word only
    /// if it is marked terminal.
    fn node(&self, key: &Key<'_>) -> Option<u32> {
        let walk = |codes: &mut dyn Iterator<Item = u32>| {
            let mut node = ROOT;
            for code in codes {
                node = *self.edges.get(&(node, code))?;
            }
            Some(node)
        };
        match key {
            Key::Word(word) => walk(&mut word.chars().map(u32::from)),
            Key::Codes(codes) => walk(&mut codes.iter().copied()),
        }
    }

    /// Returns whether a word is registered.
    ///
    /// # Arguments
    /// * `word` - The word to look up, compared in NFC (see the type documentation).
    ///
    /// # Returns
    /// `true` if `word` was registered through [`add`](Self::add),
    /// [`add_with_pos`](Self::add_with_pos) (a one-character word
    /// included) or [`from_words`](Self::from_words).
    #[must_use]
    pub fn contains(&self, word: &str) -> bool {
        let key = self.key(word);
        if let Some(ch) = key.single_char() {
            return self.char_tags.contains_key(&ch);
        }
        self.node(&key).is_some_and(|node| self.terminal[node as usize])
    }

    /// Returns the UPOS tag registered for a word (issue #264).
    ///
    /// # Arguments
    /// * `word` - The word to look up, compared in NFC (see the type documentation).
    ///
    /// # Returns
    /// The tag set by [`add_with_pos`](Self::add_with_pos), or `None` if
    /// the word is not registered or was registered without a tag.
    #[must_use]
    pub fn pos(&self, word: &str) -> Option<Upos> {
        let key = self.key(word);
        if let Some(ch) = key.single_char() {
            return self.char_tags.get(&ch).copied();
        }
        if self.tags.is_empty() {
            return None;
        }
        // Only terminal nodes are ever keyed in `tags`.
        self.tags.get(&self.node(&key)?).copied()
    }

    /// Returns whether any registered word carries a tag.
    ///
    /// # Returns
    /// `true` after a successful [`add_with_pos`](Self::add_with_pos), a
    /// one-character word included; lets `segment_with_pos` skip the tag
    /// lookups for an untagged dictionary.
    pub(crate) fn has_tags(&self) -> bool {
        !self.tags.is_empty() || !self.char_tags.is_empty()
    }

    /// Returns the number of registered words.
    ///
    /// # Returns
    /// The count of distinct words added so far: the words of two or more
    /// characters, and the one-character words registered with a tag.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns whether no word is registered.
    ///
    /// # Returns
    /// `true` if [`len`](Self::len) is zero. An empty dictionary leaves
    /// segmentation untouched, and so does one whose only words are of
    /// one character.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns whether any registered word constrains segmentation.
    ///
    /// # Returns
    /// `true` if a word of two or more characters is registered. The
    /// one-character words only carry a tag (#276), so with those alone
    /// `segment_into` skips matching, as it does without a dictionary.
    pub(crate) fn forces_boundaries(&self) -> bool {
        self.max_len > 0
    }

    /// Returns the length in characters of the longest word in the trie.
    ///
    /// # Returns
    /// The maximum character count over the registered words of two or
    /// more characters, or 0 when there are none. Bounds the trie walk per
    /// position.
    pub(crate) fn max_len(&self) -> usize {
        self.max_len
    }

    /// Sets or clears the flip-ratio gate (see the type documentation).
    ///
    /// # Arguments
    /// * `gate` - `Some(ratio)` with `ratio` in `0.0..=1.0` to apply an
    ///   occurrence only when its flip ratio is at most `ratio`, or `None`
    ///   to apply every occurrence.
    ///
    /// # Returns
    /// `Ok(())` when the gate was set.
    ///
    /// # Errors
    /// Returns [`LitseaError::InvalidInput`] if `ratio` is outside
    /// `0.0..=1.0` or is NaN; the previous gate is kept.
    pub fn set_gate(&mut self, gate: Option<f64>) -> Result<()> {
        if let Some(ratio) = gate
            && !(0.0..=1.0).contains(&ratio)
        {
            return Err(LitseaError::InvalidInput(format!(
                "user dictionary gate must be within 0.0..=1.0, got {ratio}"
            )));
        }
        self.gate = gate;
        Ok(())
    }

    /// Returns the flip-ratio gate.
    ///
    /// # Returns
    /// `Some(ratio)` if a gate is set, `None` if every occurrence is
    /// applied.
    #[must_use]
    pub fn gate(&self) -> Option<f64> {
        self.gate
    }

    /// Enumerates the registered words that start at `start` in `codes`.
    ///
    /// Walks the trie over `codes[start..]`, visiting at most
    /// [`max_len`](Self::max_len) codes, and calls `on_match` with the
    /// exclusive end index of every registered word found, in increasing
    /// length order.
    ///
    /// # Arguments
    /// * `codes` - The sentence as Unicode scalar values (no sentinels).
    /// * `start` - The index in `codes` where matching starts.
    /// * `on_match` - Called as `on_match(end)` for every match
    ///   `codes[start..end]`.
    pub(crate) fn matches_from(
        &self,
        codes: &[u32],
        start: usize,
        mut on_match: impl FnMut(usize),
    ) {
        let limit = codes.len().min(start + self.max_len());
        let mut node = ROOT;
        for (end, &code) in codes.iter().enumerate().take(limit).skip(start) {
            match self.edges.get(&(node, code)) {
                Some(&next) => node = next,
                None => return,
            }
            if self.terminal[node as usize] {
                on_match(end + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize::{move_vietnamese_tones, use_persian_letters};

    fn codes(text: &str) -> Vec<u32> {
        text.chars().map(u32::from).collect()
    }

    fn matches(dictionary: &UserDictionary, text: &str, start: usize) -> Vec<usize> {
        let mut ends = Vec::new();
        dictionary.matches_from(&codes(text), start, |end| ends.push(end));
        ends
    }

    #[test]
    fn test_new_is_empty_without_gate() {
        let dictionary = UserDictionary::new();
        assert!(dictionary.is_empty());
        assert_eq!(dictionary.len(), 0);
        assert_eq!(dictionary.max_len(), 0);
        assert_eq!(dictionary.gate(), None);
        assert!(!dictionary.contains(""));
        assert!(!dictionary.contains("あ"));
        assert_eq!(matches(&dictionary, "あいう", 0), Vec::<usize>::new());
    }

    #[test]
    fn test_default_equals_new() {
        let dictionary = UserDictionary::default();
        assert!(dictionary.is_empty());
        assert_eq!(dictionary.gate(), None);
    }

    #[test]
    fn test_add_registers_words_of_two_or_more_characters() {
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.add("雪だるま"));
        assert!(dictionary.add("新幹線"));
        assert_eq!(dictionary.len(), 2);
        assert_eq!(dictionary.max_len(), 4);
        assert!(dictionary.contains("雪だるま"));
        assert!(dictionary.contains("新幹線"));
        assert!(!dictionary.contains("雪だる")); // prefix only
        assert!(!dictionary.contains("雪だるまを")); // longer
    }

    #[test]
    fn test_add_rejects_short_words_and_duplicates() {
        let mut dictionary = UserDictionary::new();
        assert!(!dictionary.add(""));
        assert!(!dictionary.add("あ"));
        assert!(dictionary.is_empty());
        assert!(dictionary.add("あい"));
        assert!(!dictionary.add("あい"));
        assert_eq!(dictionary.len(), 1);
        assert_eq!(dictionary.max_len(), 2);
    }

    #[test]
    fn test_from_words_skips_short_words() {
        let dictionary = UserDictionary::from_words(["あ", "あい", "", "あいう", "あい"]);
        assert_eq!(dictionary.len(), 2);
        assert!(dictionary.contains("あい"));
        assert!(dictionary.contains("あいう"));
        assert_eq!(dictionary.max_len(), 3);
    }

    #[test]
    fn test_from_words_accepts_owned_strings() {
        let words = vec![String::from("New York"), String::from("ab")];
        let dictionary = UserDictionary::from_words(&words);
        assert!(dictionary.contains("New York"));
        assert!(dictionary.contains("ab"));
        assert_eq!(dictionary.max_len(), 8);
    }

    #[test]
    fn test_add_with_pos_registers_word_and_tag() {
        let mut dictionary = UserDictionary::new();
        assert!(!dictionary.has_tags());
        assert!(dictionary.add_with_pos("チャットGPT", Upos::PROPN));
        assert!(dictionary.has_tags());
        assert!(dictionary.contains("チャットGPT"));
        assert_eq!(dictionary.pos("チャットGPT"), Some(Upos::PROPN));
        assert_eq!(dictionary.len(), 1);
        assert_eq!(dictionary.max_len(), 7);
        // A prefix or an extension of a tagged word is not tagged.
        assert_eq!(dictionary.pos("チャット"), None);
        assert_eq!(dictionary.pos("チャットGPTに"), None);
    }

    #[test]
    fn test_add_with_pos_on_a_registered_word_sets_and_replaces_the_tag() {
        let mut dictionary = UserDictionary::from_words(["雪だるま"]);
        assert_eq!(dictionary.pos("雪だるま"), None);
        // Already registered: not new, but the tag is set...
        assert!(!dictionary.add_with_pos("雪だるま", Upos::NOUN));
        assert_eq!(dictionary.pos("雪だるま"), Some(Upos::NOUN));
        // ...and a later tag replaces it (last wins).
        assert!(!dictionary.add_with_pos("雪だるま", Upos::PROPN));
        assert_eq!(dictionary.pos("雪だるま"), Some(Upos::PROPN));
        assert_eq!(dictionary.len(), 1);
    }

    #[test]
    fn test_add_keeps_an_existing_tag() {
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.add_with_pos("新幹線", Upos::NOUN));
        assert!(!dictionary.add("新幹線"));
        assert_eq!(dictionary.pos("新幹線"), Some(Upos::NOUN));
    }

    #[test]
    fn test_add_with_pos_drops_the_empty_word() {
        let mut dictionary = UserDictionary::new();
        assert!(!dictionary.add_with_pos("", Upos::NOUN));
        assert!(dictionary.is_empty());
        assert!(!dictionary.has_tags());
        assert_eq!(dictionary.pos(""), None);
    }

    /// Pins issue #276: a tagged one-character word is a tag-only entry.
    #[test]
    fn test_add_with_pos_registers_a_one_character_word() {
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.add_with_pos("楓", Upos::PROPN));
        assert!(dictionary.contains("楓"));
        assert_eq!(dictionary.pos("楓"), Some(Upos::PROPN));
        assert!(dictionary.has_tags());
        assert_eq!(dictionary.len(), 1);
        assert!(!dictionary.is_empty());
        // It stays out of the trie: nothing to match, nothing to force.
        assert_eq!(dictionary.max_len(), 0);
        assert!(!dictionary.forces_boundaries());
        assert_eq!(matches(&dictionary, "楓が笑った", 0), Vec::<usize>::new());
        // A later tag replaces it (last wins); the word is not new.
        assert!(!dictionary.add_with_pos("楓", Upos::NOUN));
        assert_eq!(dictionary.pos("楓"), Some(Upos::NOUN));
        // `add` neither registers it again nor drops its tag.
        assert!(!dictionary.add("楓"));
        assert_eq!(dictionary.pos("楓"), Some(Upos::NOUN));
        assert_eq!(dictionary.len(), 1);
        // Other one-character words are still unregistered.
        assert!(!dictionary.contains("猫"));
        assert_eq!(dictionary.pos("猫"), None);
    }

    /// Pins issue #276 next to longer words: a one-character entry and a
    /// word that starts with the same character are independent.
    #[test]
    fn test_one_character_entries_next_to_longer_words() {
        let mut dictionary = UserDictionary::from_words(["楓林"]);
        assert!(dictionary.add_with_pos("楓", Upos::PROPN));
        assert!(dictionary.add_with_pos("★", Upos::SYM));
        assert_eq!(dictionary.len(), 3);
        assert_eq!(dictionary.max_len(), 2);
        assert!(dictionary.forces_boundaries());
        // Only the two-character word is matched.
        assert_eq!(matches(&dictionary, "楓林", 0), vec![2]);
        assert_eq!(matches(&dictionary, "楓★", 0), Vec::<usize>::new());
        assert_eq!(dictionary.pos("楓"), Some(Upos::PROPN));
        assert_eq!(dictionary.pos("楓林"), None);
        assert!(dictionary.contains("楓林"));
        // "林" occurs only inside "楓林" and has no entry of its own.
        assert!(!dictionary.contains("林"));
        assert_eq!(dictionary.pos("林"), None);
    }

    #[test]
    fn test_forces_boundaries_needs_a_word_of_two_or_more_characters() {
        let mut dictionary = UserDictionary::new();
        assert!(!dictionary.forces_boundaries());
        dictionary.add("あ");
        assert!(!dictionary.forces_boundaries());
        dictionary.add_with_pos("あ", Upos::NOUN);
        assert!(!dictionary.forces_boundaries());
        dictionary.add("あい");
        assert!(dictionary.forces_boundaries());
    }

    #[test]
    fn test_pos_of_untagged_and_unregistered_words() {
        let mut dictionary = UserDictionary::from_words(["あいう"]);
        dictionary.add_with_pos("あい", Upos::VERB);
        // "あいう" is untagged; "あ" is a trie node on the path but not a
        // word; "かき" is not in the trie at all.
        assert_eq!(dictionary.pos("あいう"), None);
        assert_eq!(dictionary.pos("あい"), Some(Upos::VERB));
        assert_eq!(dictionary.pos("あ"), None);
        assert_eq!(dictionary.pos("かき"), None);
        assert_eq!(dictionary.pos(""), None);
    }

    #[test]
    fn test_set_gate_accepts_the_closed_unit_interval() {
        let mut dictionary = UserDictionary::new();
        for ratio in [0.0, 0.5, 1.0] {
            dictionary.set_gate(Some(ratio)).unwrap();
            assert_eq!(dictionary.gate(), Some(ratio));
        }
        dictionary.set_gate(None).unwrap();
        assert_eq!(dictionary.gate(), None);
    }

    #[test]
    fn test_set_gate_rejects_out_of_range_and_nan() {
        let mut dictionary = UserDictionary::new();
        dictionary.set_gate(Some(0.5)).unwrap();
        for ratio in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            let error = dictionary.set_gate(Some(ratio)).unwrap_err();
            assert!(
                matches!(error, LitseaError::InvalidInput(_)),
                "unexpected error for {ratio}: {error:?}"
            );
            assert!(error.to_string().contains("0.0..=1.0"));
            // The previous gate is kept.
            assert_eq!(dictionary.gate(), Some(0.5));
        }
    }

    #[test]
    fn test_matches_from_reports_every_registered_prefix() {
        let dictionary = UserDictionary::from_words(["雪だ", "雪だるま", "だるま"]);
        assert_eq!(matches(&dictionary, "雪だるまを作る", 0), vec![2, 4]);
        assert_eq!(matches(&dictionary, "雪だるまを作る", 1), vec![4]);
        assert_eq!(matches(&dictionary, "雪だるまを作る", 2), Vec::<usize>::new());
        // A partial occurrence at the end of the input is not a match.
        assert_eq!(matches(&dictionary, "雪だる", 0), vec![2]);
        assert_eq!(matches(&dictionary, "雪だる", 1), Vec::<usize>::new());
    }

    #[test]
    fn test_matches_from_is_bounded_by_max_len() {
        let dictionary = UserDictionary::from_words(["ab"]);
        // "abab": the walk from 0 stops after 2 codes even though "aba..."
        // continues; only the 2-character word is reported.
        assert_eq!(matches(&dictionary, "abab", 0), vec![2]);
        assert_eq!(matches(&dictionary, "abab", 2), vec![4]);
        assert_eq!(matches(&dictionary, "abab", 4), Vec::<usize>::new());
    }

    #[test]
    fn test_matches_from_matches_spaces_literally() {
        let dictionary = UserDictionary::from_words(["New York"]);
        assert_eq!(matches(&dictionary, "in New York", 3), vec![11]);
        assert_eq!(matches(&dictionary, "in NewYork", 3), Vec::<usize>::new());
    }

    #[test]
    fn test_clone_and_debug() {
        let mut dictionary = UserDictionary::from_words(["あい"]);
        dictionary.add_with_pos("うえ", Upos::ADJ);
        dictionary.add_with_pos("お", Upos::INTJ);
        dictionary.set_gate(Some(0.25)).unwrap();
        let cloned = dictionary.clone();
        assert!(cloned.contains("あい"));
        assert_eq!(cloned.pos("うえ"), Some(Upos::ADJ));
        assert_eq!(cloned.pos("お"), Some(Upos::INTJ));
        assert_eq!(cloned.gate(), Some(0.25));
        let debug = format!("{dictionary:?}");
        assert!(debug.starts_with("UserDictionary"));
        assert!(debug.contains("gate: Some(0.25)"));
        assert!(debug.contains("ADJ"));
    }

    #[test]
    fn test_words_and_lookups_are_nfc() {
        // #359: an NFD word is stored in NFC, and either form finds it.
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.add("ga\u{0301}y"));
        assert!(!dictionary.add("gáy")); // the same word in NFC
        assert_eq!(dictionary.len(), 1);
        assert!(dictionary.contains("gáy"));
        assert!(dictionary.contains("ga\u{0301}y"));
        let mut ends = Vec::new();
        dictionary.matches_from(&codes("gáy"), 0, |end| ends.push(end));
        assert_eq!(ends, vec![3]);

        // A word that NFC makes one character is a one-character word.
        assert!(!dictionary.add("e\u{0301}"));
        assert!(dictionary.add_with_pos("e\u{0301}", Upos::NOUN));
        assert_eq!(dictionary.pos("é"), Some(Upos::NOUN));
        assert_eq!(dictionary.pos("e\u{0301}"), Some(Upos::NOUN));

        assert!(dictionary.add_with_pos("ho\u{0300}a", Upos::VERB));
        assert_eq!(dictionary.pos("hòa"), Some(Upos::VERB));
        // Without the Vietnamese placement, `hoà` is another word.
        assert_eq!(dictionary.pos("hoà"), None);
    }

    #[test]
    fn test_with_rewrite_of_one_character() {
        // The one-character entries are rewritten too (#463).
        let mut dictionary = UserDictionary::new();
        assert!(dictionary.add_with_pos("\u{0643}", Upos::X));
        let dictionary = dictionary.with_rewrite(use_persian_letters);
        assert_eq!(dictionary.len(), 1);
        assert_eq!(dictionary.pos("\u{06A9}"), Some(Upos::X));
        assert_eq!(dictionary.pos("\u{0643}"), Some(Upos::X));
    }

    #[test]
    fn test_with_rewrite() {
        let mut dictionary = UserDictionary::from_words(["hoà bình", "hòa bình", "thuỷ sản"]);
        dictionary.add_with_pos("khoẻ", Upos::ADJ);
        dictionary.add_with_pos("ừ", Upos::INTJ);
        dictionary.set_gate(Some(0.5)).unwrap();
        assert_eq!(dictionary.len(), 5);
        let dictionary = dictionary.with_rewrite(move_vietnamese_tones);
        // `hoà bình` and `hòa bình` are now one word.
        assert_eq!(dictionary.len(), 4);
        for word in ["hoà bình", "hòa bình", "thuỷ sản", "thủy sản", "khoẻ", "khỏe"]
        {
            assert!(dictionary.contains(word), "{word}");
        }
        assert_eq!(dictionary.pos("khỏe"), Some(Upos::ADJ));
        assert_eq!(dictionary.pos("khoẻ"), Some(Upos::ADJ));
        assert_eq!(dictionary.pos("ừ"), Some(Upos::INTJ));
        assert_eq!(dictionary.gate(), Some(0.5));
        // The trie holds the VTB placement, the form a Vietnamese segmenter
        // matches against.
        let mut ends = Vec::new();
        dictionary.matches_from(&codes("thủy sản"), 0, |end| ends.push(end));
        assert_eq!(ends, vec![8]);
        // Later words get the placement too, and a second call changes
        // nothing.
        let mut dictionary = dictionary.with_rewrite(move_vietnamese_tones);
        assert!(!dictionary.add("hòa bình"));
        assert!(dictionary.add("uỷ ban"));
        assert!(dictionary.contains("ủy ban"));
    }
}
