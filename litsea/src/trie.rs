//! A set of words as a trie over their characters, for the
//! [user dictionary](crate::user_dictionary) and the words that a model knows
//! (`crate::known_words`).

use rustc_hash::FxHashMap;

/// Node id of the trie root.
const ROOT: u32 = 0;

/// A set of words, looked up by the characters from a place in a sentence on.
#[derive(Debug, Clone)]
pub(crate) struct Trie {
    /// `(parent node, character code)` → child node.
    edges: FxHashMap<(u32, u32), u32>,
    /// Whether the node with the given id ends a word. Index 0 is the root.
    terminal: Vec<bool>,
    /// Length in characters of the longest word (0 without any).
    max_len: usize,
}

impl Default for Trie {
    fn default() -> Self {
        Trie {
            edges: FxHashMap::default(),
            terminal: vec![false],
            max_len: 0,
        }
    }
}

impl Trie {
    /// Adds a word.
    ///
    /// # Arguments
    /// * `codes` - The characters of the word as Unicode scalar values, at
    ///   least one.
    ///
    /// # Returns
    /// The node that ends the word, and whether the word is new.
    pub(crate) fn insert(&mut self, codes: &[u32]) -> (u32, bool) {
        debug_assert!(!codes.is_empty());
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
        let added = !std::mem::replace(&mut self.terminal[node as usize], true);
        self.max_len = self.max_len.max(codes.len());
        (node, added)
    }

    /// Finds a word.
    ///
    /// # Arguments
    /// * `codes` - The characters of the word as Unicode scalar values.
    ///
    /// # Returns
    /// The node that ends the word, or `None` if it was not added.
    pub(crate) fn find(&self, codes: impl IntoIterator<Item = u32>) -> Option<u32> {
        let mut node = ROOT;
        for code in codes {
            node = *self.edges.get(&(node, code))?;
        }
        self.terminal[node as usize].then_some(node)
    }

    /// Returns the length in characters of the longest word, or 0 without any.
    /// Bounds the walk of [`matches_from`](Self::matches_from).
    pub(crate) fn max_len(&self) -> usize {
        self.max_len
    }

    /// Enumerates the words that start at `start` in `codes`.
    ///
    /// Walks the trie over `codes[start..]`, visiting at most
    /// [`max_len`](Self::max_len) codes, and calls `on_match` with the
    /// exclusive end index of every word found, in increasing length order.
    ///
    /// # Arguments
    /// * `codes` - The sentence as Unicode scalar values (no sentinels).
    /// * `start` - The index in `codes` where matching starts.
    /// * `on_match` - Called as `on_match(end)` for every match
    ///   `codes[start..end]`.
    #[inline]
    pub(crate) fn matches_from(
        &self,
        codes: &[u32],
        start: usize,
        mut on_match: impl FnMut(usize),
    ) {
        let limit = codes.len().min(start + self.max_len);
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

    /// Calls `sink` for every word, in any order.
    ///
    /// # Arguments
    /// * `sink` - Receives the node that ends the word, and its characters as
    ///   Unicode scalar values, which it may change.
    pub(crate) fn for_each_word(&self, mut sink: impl FnMut(u32, &mut [u32])) {
        let mut parents = vec![(ROOT, 0u32); self.terminal.len()];
        for (&(parent, code), &child) in &self.edges {
            parents[child as usize] = (parent, code);
        }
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
            sink(node as u32, &mut codes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(word: &str) -> Vec<u32> {
        word.chars().map(u32::from).collect()
    }

    #[test]
    fn test_words() {
        let mut trie = Trie::default();
        assert_eq!((trie.max_len(), trie.find([])), (0, None));
        let words = ["abc", "ab", "b", "語"];
        let nodes = words.map(|word| trie.insert(&codes(word)));
        assert!(nodes.iter().all(|&(_, added)| added));
        // The same words again: the same nodes, and nothing new.
        for (word, (node, _)) in words.into_iter().zip(nodes) {
            assert_eq!(trie.insert(&codes(word)), (node, false), "{word}");
            assert_eq!(trie.find(codes(word)), Some(node), "{word}");
        }
        // A part of a word is none, nor is a longer one.
        for word in ["", "a", "abcd", "bc", "c"] {
            assert_eq!(trie.find(codes(word)), None, "{word}");
        }
        assert_eq!(trie.max_len(), 3);

        let mut found = Vec::new();
        trie.for_each_word(|node, codes| {
            let word: String = codes.iter().filter_map(|&code| char::from_u32(code)).collect();
            found.push((word, node));
            codes.reverse();
        });
        let mut expected: Vec<(String, u32)> = words
            .iter()
            .zip(nodes)
            .map(|(word, (node, _))| (word.to_string(), node))
            .collect();
        found.sort();
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn test_matches_from() {
        let mut trie = Trie::default();
        for word in ["ab", "abc", "b"] {
            trie.insert(&codes(word));
        }
        let text = codes("abcab");
        let matches = |start| {
            let mut ends = Vec::new();
            trie.matches_from(&text, start, |end| ends.push(end));
            ends
        };
        assert_eq!(matches(0), [2, 3]);
        assert_eq!(matches(1), [2]);
        assert_eq!(matches(2), [0; 0]);
        // `ab` ends with the text.
        assert_eq!(matches(3), [5]);
    }
}
