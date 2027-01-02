//! Adding sentences without the full stop at their end (issue #591).
//!
//! Titles, search queries and messages end without one, and nearly every sentence
//! of a treebank has one. A model then has not seen the last characters of a word with
//! nothing after them: trained on UD Japanese-GSD, models of nine orders of the
//! sentences cut the `です` of `私は学生です` into `で` and `す` after 19% of 3,000
//! nouns, and after 0.7% with 100 of these sentences. Before a full stop, none did.

use super::Line;
use super::random::Random;

/// Makes copies of sentences without the full stop at their end. None is copied
/// twice before each has been copied once.
///
/// # Arguments
/// * `lines` - The corpus.
/// * `copies` - How many to make.
/// * `stop` - The full stop of the language.
/// * `random` - Makes the choices.
///
/// # Errors
/// Returns a message if no sentence ends with a full stop.
pub(super) fn additions<'a>(
    lines: &[Line<'a>],
    copies: usize,
    stop: &str,
    random: &mut Random,
) -> Result<Vec<Line<'a>>, String> {
    let open = |line: &Line<'a>| match line.split_last() {
        Some((last, rest)) if last.word == stop && !rest.is_empty() => Some(rest.to_vec()),
        _ => None,
    };
    let open: Vec<Line> = lines.iter().filter_map(open).collect();
    if open.is_empty() {
        return Err(format!("no sentence ends with `{stop}` after a word"));
    }
    Ok(random.shuffled(open).into_iter().cycle().take(copies).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::testing::line;

    #[test]
    fn test_additions() {
        let lines = [
            "犬/NOUN\t。/PUNCT",
            "猫/NOUN\tだ/AUX\t。/PUNCT",
            "鳥/NOUN",
            "。/PUNCT",
            "鳥/NOUN\t!/PUNCT",
        ]
        .map(line);
        let expected = ["犬/NOUN", "猫/NOUN\tだ/AUX"].map(line);
        let new = |copies| {
            additions(&lines, copies, "。", &mut Random::new(0, "test")).expect("sentences")
        };
        assert!(expected.contains(&new(1)[0]) && new(1).len() == 1);
        // Each of the two comes before one comes again.
        for pair in new(6).chunks(2) {
            assert!(expected.iter().all(|line| pair.contains(line)), "{pair:?}");
        }
        assert_eq!(new(6).len(), 6);
    }

    #[test]
    fn test_additions_without_a_full_stop() {
        let lines = ["鳥/NOUN", "。/PUNCT"].map(line);
        let message = additions(&lines, 1, "。", &mut Random::new(0, "test")).unwrap_err();
        assert_eq!(message, "no sentence ends with `。` after a word");
    }
}
