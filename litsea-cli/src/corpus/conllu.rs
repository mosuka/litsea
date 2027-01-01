//! Reading CoNLL-U, the format of the Universal Dependencies treebanks
//! (<https://universaldependencies.org/format.html>).

use litsea::Upos;

/// A sentence of a treebank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Sentence {
    pub(super) words: Vec<Word>,
    /// Whether a paragraph or a document starts with the sentence
    /// (`# newpar`, `# newdoc`).
    pub(super) starts_paragraph: bool,
}

/// A word of a sentence, as a corpus has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Word {
    pub(super) text: String,
    pub(super) tag: Upos,
    /// Whether the text has a space after the word.
    pub(super) space_after: bool,
    /// The base form of the word, empty if a token became this word that has
    /// several in the treebank.
    pub(super) lemma: String,
    /// The tag that the treebank gives it in a tag set of its own (XPOS), empty
    /// as the lemma.
    pub(super) xpos: String,
    /// The features of its form (`Case=Loc|Number=Sing`), empty as the lemma.
    pub(super) features: String,
    /// Its relation to the word that it depends on (`det`, `nsubj:pass`), empty
    /// as the lemma.
    pub(super) relation: String,
    /// The line of the file, for messages.
    pub(super) line: usize,
}

/// A token of the text that stands for several words, such as `don't` for
/// `do` and `n't`: a line whose ID is a range, followed by those of its words.
#[derive(Debug)]
struct MultiwordToken {
    form: String,
    /// The ID of its last word.
    end: usize,
    space_after: bool,
    line: usize,
    /// Its words, and what the treebank says of each.
    members: Vec<(String, Upos)>,
    details: Vec<(String, String, String, String)>,
}

/// The ID of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Id {
    Word(usize),
    /// A multiword token, up to the word of this ID.
    Range(usize),
    /// An empty node of the enhanced graph (`8.1`), which is not in the text.
    Empty,
}

impl Id {
    fn parse(text: &str) -> Option<Id> {
        if let Some((start, end)) = text.split_once('-') {
            let (start, end) = (start.parse::<usize>().ok()?, end.parse().ok()?);
            return (start <= end).then_some(Id::Range(end));
        }
        if let Some((word, node)) = text.split_once('.') {
            let _: (usize, usize) = (word.parse().ok()?, node.parse().ok()?);
            return Some(Id::Empty);
        }
        text.parse().ok().map(Id::Word)
    }
}

/// The columns of a line that a corpus needs.
struct Row<'a> {
    id: Id,
    form: &'a str,
    lemma: &'a str,
    upos: &'a str,
    xpos: &'a str,
    features: &'a str,
    relation: &'a str,
    space_after: bool,
}

impl<'a> Row<'a> {
    /// Reads a line. Returns `None` if it is not one of CoNLL-U.
    fn parse(line: &'a str) -> Option<Self> {
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, form, lemma, upos, xpos, features, _, relation, _, misc] = columns[..] else {
            return None;
        };
        if form.trim().is_empty() {
            return None;
        }
        Some(Row {
            id: Id::parse(id)?,
            form,
            lemma,
            upos,
            xpos,
            features,
            relation,
            space_after: !misc.split('|').any(|item| item == "SpaceAfter=No"),
        })
    }
}

/// The lines of a file, without the byte order mark that it may start with.
fn lines(text: &str) -> std::str::Lines<'_> {
    text.strip_prefix('\u{FEFF}').unwrap_or(text).lines()
}

/// Returns whether a text is CoNLL-U, by its first line that is no comment.
///
/// This decides whether the file may be written over, so that a treebank with
/// tags of its own, which [`sentences`] does not take, is one, too.
pub(super) fn is_conllu(text: &str) -> bool {
    lines(text)
        .find(|line| !line.starts_with('#') && !line.trim().is_empty())
        .is_some_and(|line| Row::parse(line).is_some())
}

/// Reads the sentences of a treebank.
///
/// A multiword token becomes the words that [`cut`] makes of it, with no
/// space between them; the space after the token is the one after its last
/// word.
///
/// # Arguments
/// * `text` - The content of a CoNLL-U file.
///
/// # Returns
/// The sentences in order.
///
/// # Errors
/// Returns a message that names the line, for a line that is not CoNLL-U, a
/// word without a UPOS tag, and a multiword token without one of its words.
pub(super) fn sentences(text: &str) -> Result<Vec<Sentence>, String> {
    let mut sentences = Vec::new();
    let mut words: Vec<Word> = Vec::new();
    let mut multiword: Option<MultiwordToken> = None;
    let mut starts_paragraph = false;
    let missing_word = |token: &MultiwordToken| {
        format!("line {}: a word of the multiword token {:?} is missing", token.line, token.form)
    };
    // The blank line at the end stands for one that the file may lack.
    for (index, line) in lines(text).chain([""]).enumerate() {
        let number = index + 1;
        if line.trim().is_empty() {
            if let Some(token) = &multiword {
                return Err(missing_word(token));
            }
            if !words.is_empty() {
                sentences.push(Sentence {
                    words: std::mem::take(&mut words),
                    starts_paragraph: std::mem::take(&mut starts_paragraph),
                });
            }
            continue;
        }
        if line.starts_with('#') {
            starts_paragraph |= line.starts_with("# newpar") || line.starts_with("# newdoc");
            continue;
        }
        let row = Row::parse(line).ok_or_else(|| {
            format!("line {number}: expected the ten columns of CoNLL-U, separated by tabs")
        })?;
        match row.id {
            Id::Empty => {}
            Id::Range(end) => {
                if let Some(token) = &multiword {
                    return Err(missing_word(token));
                }
                multiword = Some(MultiwordToken {
                    form: row.form.to_string(),
                    end,
                    space_after: row.space_after,
                    line: number,
                    members: Vec::new(),
                    details: Vec::new(),
                });
            }
            Id::Word(id) => {
                let tag: Upos = row.upos.parse().map_err(|_| {
                    format!("line {number}: {:?} has no UPOS tag, but {:?}", row.form, row.upos)
                })?;
                let Some(token) = &mut multiword else {
                    words.push(Word {
                        text: row.form.to_string(),
                        tag,
                        space_after: row.space_after,
                        lemma: row.lemma.to_string(),
                        xpos: row.xpos.to_string(),
                        features: row.features.to_string(),
                        relation: row.relation.to_string(),
                        line: number,
                    });
                    continue;
                };
                token.members.push((row.form.to_string(), tag));
                token.details.push((
                    row.lemma.to_string(),
                    row.xpos.to_string(),
                    row.features.to_string(),
                    row.relation.to_string(),
                ));
                if id < token.end {
                    continue;
                }
                let parts = cut(&token.form, &token.members);
                let last = parts.len() - 1;
                let mut details = std::mem::take(&mut token.details);
                if details.len() != parts.len() {
                    details = vec![Default::default(); parts.len()];
                }
                words.extend(parts.into_iter().zip(details).enumerate().map(
                    |(index, ((text, tag), (lemma, xpos, features, relation)))| Word {
                        text,
                        tag,
                        space_after: index == last && token.space_after,
                        lemma,
                        xpos,
                        features,
                        relation,
                        line: token.line,
                    },
                ));
                multiword = None;
            }
        }
    }
    Ok(sentences)
}

/// Cuts a multiword token into the words of a corpus, which together spell
/// it: a segmenter cuts between characters, and changes none.
///
/// - The words of the treebank, if they spell the token, as every one in UD
///   English-EWT does (`don't`: `do`, `n't`).
/// - If only the acute accents of the first word differ, the token is cut at
///   the same places: Spanish `situándose` (`situando` + `se`) gives `situándo`
///   and `se`, as `hacerse` gives `hacer` and `se` (issue #474).
/// - If the first word is the whole token, which is a mistake, and the others
///   end it, the token is cut before them: UD Turkish-BOUN has `küçüktü` as
///   `küçüktü` + `tü` in some places (issue #476). A conjunction is no such
///   mistake: Czech `aby` is `aby` + `by`, as `kdyby` is `když` + `by`, and both
///   stay whole (issue #430).
/// - If the first word is a verb and the token ends with the others, each
///   after a hyphen, it is cut before the hyphens: Portuguese `tornou-se`
///   (`tornou` + `se`) gives `tornou` and `-se`, and `achá-la` (`achar` + `la`)
///   gives `achá` and `-la`. The compound `norte-sul` stays whole, as
///   `sexta-feira` does, which UD does not split (issue #465).
/// - Any other token is one word with the tag of its first: French `du` (`de`
///   + `le`), which no cut between its characters gives (issue #437).
///
/// # Arguments
/// * `form` - The token.
/// * `members` - Its words in the treebank, at least one, with their tags.
fn cut(form: &str, members: &[(String, Upos)]) -> Vec<(String, Upos)> {
    let (first, tag) = &members[0];
    let rest = &members[1..];
    let joined = |prefix: &str| -> String {
        rest.iter().flat_map(|(word, _)| [prefix, word.as_str()]).collect()
    };
    // The start of the token, if the other words end it, each after `prefix`.
    let stem = |prefix: &str| form.strip_suffix(&joined(prefix)).filter(|stem| !stem.is_empty());
    let parts = |stem: &str, prefix: &str| {
        let mut parts = vec![(stem.to_string(), *tag)];
        parts.extend(rest.iter().map(|(word, tag)| (format!("{prefix}{word}"), *tag)));
        parts
    };

    let whole = vec![(form.to_string(), *tag)];
    if rest.is_empty() {
        return whole;
    }
    let is_first = |stem: &&str| {
        first == form && *tag != Upos::SCONJ || without_acute(stem) == without_acute(first)
    };
    if let Some(stem) = stem("").filter(is_first) {
        return parts(stem, "");
    }
    if matches!(tag, Upos::VERB | Upos::AUX) {
        let initial = |word: &str| word.chars().next().map(|c| c.to_lowercase().to_string());
        if let Some(stem) = stem("-").filter(|stem| initial(stem) == initial(first)) {
            return parts(stem, "-");
        }
    }
    whole
}

/// Returns a word without its acute accents.
fn without_acute(word: &str) -> String {
    word.chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' => 'U',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of a word.
    fn row(id: &str, form: &str, upos: &str, misc: &str) -> String {
        format!("{id}\t{form}\t_\t{upos}\t_\t_\t_\t_\t_\t{misc}\n")
    }

    /// The words of the only sentence of `text`, a `_` for every space.
    fn words(text: &str) -> String {
        let sentences = sentences(text).expect("CoNLL-U");
        assert_eq!(sentences.len(), 1);
        let words = sentences[0].words.iter();
        words
            .map(|word| {
                format!("{}/{}{}", word.text, word.tag, if word.space_after { " _ " } else { " " })
            })
            .collect::<String>()
            .trim_end()
            .to_string()
    }

    /// The words that a multiword token becomes.
    fn cut_words(form: &str, members: &[(&str, Upos)]) -> Vec<String> {
        let members: Vec<(String, Upos)> =
            members.iter().map(|(word, tag)| (word.to_string(), *tag)).collect();
        cut(form, &members).iter().map(|(word, tag)| format!("{word}/{tag}")).collect()
    }

    #[test]
    fn test_spaces_and_empty_nodes() {
        let text = "# text = Hi, you\n".to_string()
            + &row("1", "Hi", "INTJ", "SpaceAfter=No")
            + &row("1.1", "omitted", "VERB", "_")
            + &row("2", ",", "PUNCT", "Gloss=x")
            + &row("3", "you", "PRON", "Gloss=x|SpaceAfter=No|Ref=1")
            + "\n";
        assert_eq!(words(&text), "Hi/INTJ ,/PUNCT _ you/PRON");
        // The space of the text is a mistake, but it is there.
        assert_eq!(words(&row("1", "Hi", "INTJ", "CorrectSpaceAfter=No")), "Hi/INTJ _");
    }

    /// The space after a multiword token is on its own line, not on those of
    /// its words.
    #[test]
    fn test_multiword_token() {
        let text = row("1", "I", "PRON", "_")
            + &row("2-3", "don't", "_", "_")
            + &row("2", "do", "AUX", "_")
            + &row("3", "n't", "PART", "SpaceAfter=No")
            + &row("4-5", "can't", "_", "SpaceAfter=No")
            + &row("4", "ca", "AUX", "_")
            + &row("5", "n't", "PART", "_")
            + &row("6", ".", "PUNCT", "_");
        assert_eq!(words(&text), "I/PRON _ do/AUX n't/PART _ ca/AUX n't/PART ./PUNCT _");
    }

    #[test]
    fn test_cut() {
        use Upos::{ADJ, ADP, ADV, AUX, DET, NOUN, PRON, SCONJ, VERB};
        let mut failures = Vec::new();
        for (form, members, expected) in [
            // The words spell the token.
            ("hacerse", &[("hacer", VERB), ("se", PRON)][..], &["hacer/VERB", "se/PRON"][..]),
            // They do but for the accents of the first one.
            ("situándose", &[("situando", VERB), ("se", PRON)], &["situándo/VERB", "se/PRON"]),
            (
                "Dámelo",
                &[("Da", VERB), ("me", PRON), ("lo", PRON)],
                &["Dá/VERB", "me/PRON", "lo/PRON"],
            ),
            ("Éramosle", &[("Eramos", AUX), ("le", PRON)], &["Éramos/AUX", "le/PRON"]),
            // Not if a letter differs: Spanish "vámonos" is "vamos" + "nos".
            ("vámonos", &[("vamos", VERB), ("nos", PRON)], &["vámonos/VERB"]),
            // A verb before pronouns with hyphens.
            ("tornou-se", &[("tornou", VERB), ("se", PRON)], &["tornou/VERB", "-se/PRON"]),
            ("achá-la", &[("achar", VERB), ("la", PRON)], &["achá/VERB", "-la/PRON"]),
            ("Há-o", &[("há", AUX), ("o", PRON)], &["Há/AUX", "-o/PRON"]),
            (
                "deu-se-lhe",
                &[("deu", VERB), ("se", PRON), ("lhe", PRON)],
                &["deu/VERB", "-se/PRON", "-lhe/PRON"],
            ),
            // Not a verb, or not its start.
            ("norte-sul", &[("norte", NOUN), ("sul", NOUN)], &["norte-sul/NOUN"]),
            ("ei-lo", &[("aqui", VERB), ("lo", PRON)], &["ei-lo/VERB"]),
            // No cut gives the words.
            ("du", &[("de", ADP), ("le", DET)], &["du/ADP"]),
            ("comigo", &[("com", ADP), ("mim", PRON)], &["comigo/ADP"]),
            // The first word is the whole token.
            ("küçüktü", &[("küçüktü", ADJ), ("tü", AUX)], &["küçük/ADJ", "tü/AUX"]),
            ("onları", &[("onları", PRON), ("onları", PRON)], &["onları/PRON"]),
            // A conjunction that has the other word in it.
            ("aby", &[("aby", SCONJ), ("by", AUX)], &["aby/SCONJ"]),
            ("Abychom", &[("Aby", SCONJ), ("bychom", AUX)], &["Abychom/SCONJ"]),
            ("kdyby", &[("když", SCONJ), ("by", AUX)], &["kdyby/SCONJ"]),
            // The rest of the token without a start.
            ("se", &[("a", ADV), ("se", PRON)], &["se/ADV"]),
            ("-se", &[("a", VERB), ("se", PRON)], &["-se/VERB"]),
            // A token of one word.
            ("Sr", &[("Sr.", NOUN)], &["Sr/NOUN"]),
        ] {
            let words = cut_words(form, members);
            if words != expected {
                failures.push(format!("{form}: {words:?}, not {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_paragraphs() {
        let word = row("1", "a", "X", "_");
        let text = format!(
            "# newdoc id = d\n# newpar id = p\n{word}\n# sent_id = 2\n{word}\n\n  \n\
             # newpar\n{word}\n# newdoc\n{word}"
        );
        let sentences = sentences(&text).expect("CoNLL-U");
        let starts: Vec<bool> = sentences.iter().map(|s| s.starts_paragraph).collect();
        assert_eq!(starts, [true, false, true, true]);
    }

    #[test]
    fn test_crlf() {
        let text = (row("1", "a", "X", "SpaceAfter=No") + &row("2", "b", "X", "_") + "\n")
            .replace('\n', "\r\n");
        assert_eq!(words(&text), "a/X b/X _");
    }

    #[test]
    fn test_errors() {
        let good = row("1", "a", "X", "_");
        let mut failures = Vec::new();
        for (text, expected) in [
            (format!("{good}2\tb\t_\tX\n"), "line 2: expected the ten columns"),
            (
                format!("{good}{}", row("two", "b", "X", "_")),
                "line 2: expected the ten columns",
            ),
            (format!("{good}{}", row("2", "", "X", "_")), "line 2: expected the ten columns"),
            (row("1", " ", "X", "_"), "line 1: expected the ten columns"),
            (row("3-2", "ab", "_", "_"), "line 1: expected the ten columns"),
            (row("1", "a", "_", "_"), "line 1: \"a\" has no UPOS tag, but \"_\""),
            (row("1", "a", "Noun", "_"), "line 1: \"a\" has no UPOS tag, but \"Noun\""),
            (
                format!("{good}{}{}\n{good}", row("2-3", "bc", "_", "_"), row("2", "b", "X", "_")),
                "line 2: a word of the multiword token \"bc\" is missing",
            ),
            (
                format!("{}{good}{}", row("1-2", "ab", "_", "_"), row("3-4", "cd", "_", "_")),
                "line 1: a word of the multiword token \"ab\" is missing",
            ),
        ] {
            match sentences(&text) {
                Err(message) if message.starts_with(expected) => {}
                result => failures.push(format!("{expected}: {result:?}")),
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn test_is_conllu() {
        let mut failures = Vec::new();
        for (text, expected) in [
            (format!("# newdoc\n\n{}", row("1", "a", "X", "_")), true),
            (row("1-2", "ab", "_", "_"), true),
            (row("0.1", "a", "_", "_"), true),
            (format!("\u{FEFF}{}", row("1", "a", "X", "_")), true),
            (row("1", "a", "NU", "_"), true),
            (String::new(), false),
            ("# only a comment\n".to_string(), false),
            ("I/PRON\t \tsee/VERB\n".to_string(), false),
            // A corpus of ten words that starts with a number.
            ("1\t \tof\t \tthe\t \tten\t \tis\there\n".to_string(), false),
            ("1 2 3 4 5 6 7 8 9 10\n".to_string(), false),
        ] {
            if is_conllu(&text) != expected {
                failures.push(text);
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}
