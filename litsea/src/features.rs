//! The features of the boundary model, written as strings for training.
//!
//! [`FeatureWriter`] renders the templates of a language
//! ([`Language::templates`]) at the positions of a sentence. The packed
//! tables that a [`Segmenter`](crate::Segmenter) scores with
//! (`crate::packed_model`) are compiled from the same templates, so the two
//! agree by construction.

use std::ops::Range;

use crate::known_words::{KnownWords, write_known_word_features};
use crate::language::Language;
use crate::packed_model::{Slot, TemplateSet};
use crate::syllable::{
    UnitClass, is_syllable_char, is_unit_mark, push_unit_text, units_around_gap,
    write_syllable_features,
};
use crate::whole_word::{unit_around_gap, write_word_feature};

/// Writes the features of a position, each of them once, by calling its
/// argument with them.
pub(crate) type WriteFeatures<'a> = &'a dyn Fn(&mut dyn FnMut(&str));

/// Writes the features of a language.
#[derive(Debug)]
pub(crate) struct FeatureWriter {
    language: Language,
    templates: TemplateSet,
    /// Whether to leave out the templates that read boundary tags.
    tag_free: bool,
}

impl FeatureWriter {
    /// Makes a writer for the templates of a language.
    pub(crate) fn new(language: Language) -> Self {
        Self::with_templates(language, language.templates())
    }

    /// [`new`](Self::new) with other templates than those of the language,
    /// for the tests.
    pub(crate) fn with_templates(language: Language, templates: TemplateSet) -> Self {
        FeatureWriter {
            language,
            templates,
            tag_free: false,
        }
    }

    /// Sets whether to leave out the features that read the boundary tags of
    /// the positions before, for a tag-free model (issue #183).
    pub(crate) fn tag_free(mut self, tag_free: bool) -> Self {
        self.tag_free = tag_free;
        self
    }

    /// Calls `sink` for the positions of a sentence, with the features of
    /// each and whether a word starts there.
    ///
    /// The first position always starts a word. The models of
    /// [`train::segmentation`](crate::train::segmentation) are trained
    /// without it, and the first stage of a POS model with it: retraining the
    /// two-stage models of the time without it (issue #306) made Japanese and
    /// Chinese slightly worse on the UD dev splits at their bundled epoch
    /// counts and left Korean and English unchanged.
    ///
    /// A word is known to the templates `KW1` and `KW2` if the corpus has it
    /// more often than the unit that the position is in: a word that the
    /// corpus has once is not known where it stands.
    ///
    /// # Arguments
    /// * `words` - The words of the sentence. Empty ones are skipped.
    /// * `include_first` - Whether to include the first position.
    /// * `known` - The words of the corpus, those of the sentence among them.
    ///   Not read for a language without `KW1` and `KW2`.
    /// * `sink` - Receives the positions, in order. The features are written
    ///   when it calls its first argument, in the order of
    ///   [`write_attributes`](Self::write_attributes).
    pub(crate) fn rows<'a>(
        &self,
        words: impl Iterator<Item = &'a str>,
        include_first: bool,
        known: &KnownWords,
        mut sink: impl FnMut(WriteFeatures<'_>, bool),
    ) {
        // The boundary tags of the positions, which the features of the next
        // three read. The real ones follow the padding.
        let mut tags: Vec<&'static str> = vec!["U"; 3];
        let mut text = String::new();
        // Each word, with the context indices of its characters.
        let mut ranges: Vec<(&str, Range<usize>)> = Vec::new();
        for word in words.filter(|word| !word.is_empty()) {
            ranges.push((word, tags.len()..tags.len() + word.chars().count()));
            tags.push("B");
            tags.extend(word.chars().skip(1).map(|_| "O"));
            text.push_str(word);
        }
        if text.is_empty() {
            return;
        }
        // Nothing is decided at the first position, so the features of the
        // next ones find no boundary there.
        tags[3] = "U";

        let known = |part: &str, unit: &Range<usize>| {
            let count = known.count(part);
            // No word is in the unit more often than there are words.
            count > ranges.len()
                || count > 0 && {
                    let in_unit =
                        |range: &Range<usize>| unit.start <= range.start && range.end <= unit.end;
                    let of_unit = |(word, range): &&(&str, _)| *word == part && in_unit(range);
                    count > ranges.iter().filter(of_unit).count()
                }
        };
        let (chars, types) = self.sentence_context(&text);
        for i in if include_first { 3 } else { 4 }..(chars.len() - 3) {
            let write = |push: &mut dyn FnMut(&str)| {
                self.write_attributes(i, &tags, &chars, &types, &known, push);
            };
            sink(&write, i == 3 || tags[i] == "B");
        }
    }

    /// Builds the padded character and character-type arrays for a text.
    ///
    /// Returns `(chars, types)` where the first three entries are the B3/B2/B1
    /// head sentinels and the last three are the E1/E2/E3 tail sentinels, so
    /// real characters occupy indices `3..chars.len() - 3`. Characters borrow
    /// directly from `text` (no per-character allocation); the byte length is
    /// used as a capacity upper bound.
    pub(crate) fn sentence_context<'a>(&self, text: &'a str) -> (Vec<&'a str>, Vec<&'static str>) {
        let mut chars: Vec<&str> = Vec::with_capacity(text.len() + 6);
        let mut types: Vec<&'static str> = Vec::with_capacity(text.len() + 6);
        chars.extend_from_slice(&["B3", "B2", "B1"]);
        types.extend_from_slice(&["O"; 3]);
        for (i, ch) in text.char_indices() {
            types.push(self.language.char_type(ch));
            chars.push(&text[i..i + ch.len_utf8()]);
        }
        chars.extend_from_slice(&["E1", "E2", "E3"]);
        types.extend_from_slice(&["O", "O", "O"]);
        (chars, types)
    }

    /// Writes each attribute for position `i` into a reusable buffer and
    /// passes it to `sink`: each template of the set as
    /// `{prefix}:{slot values}`, in the order of
    /// [`TEMPLATES`](crate::packed_model::TEMPLATES), and then those that are
    /// not in that table. The prefixes differ, so none is there twice.
    ///
    /// # Arguments
    /// * `i` - The position.
    /// * `tags` - The boundary tags of the positions before it.
    /// * `chars`, `types` - The arrays of
    ///   [`sentence_context`](Self::sentence_context).
    /// * `known` - Whether a part of a unit is a known word, for the unit with
    ///   these context indices.
    /// * `sink` - Receives the features.
    ///
    /// # Panics
    /// Panics if `i` is less than 3 or if `i + 2` exceeds the length of
    /// `chars` or `types`. Callers must ensure that `i` is within the valid
    /// range `[3, chars.len() - 3)`.
    pub(crate) fn write_attributes(
        &self,
        i: usize,
        tags: &[&'static str],
        chars: &[&str],
        types: &[&'static str],
        known: &dyn Fn(&str, &Range<usize>) -> bool,
        sink: &mut dyn FnMut(&str),
    ) {
        let mut buf = String::with_capacity(32);
        let templates = self.templates.templates();
        for template in templates.filter(|t| !(self.tag_free && t.has_tag_slot())) {
            buf.clear();
            buf.push_str(template.prefix);
            buf.push(':');
            for slot in template.slots {
                buf.push_str(match *slot {
                    Slot::Tag(d) => tags[i - 3 + d as usize],
                    Slot::Chr(d) => chars[i - 3 + d as usize],
                    Slot::Typ(d) => types[i - 3 + d as usize],
                });
            }
            sink(&buf);
        }
        // SY templates: the syllables around a run of spaces, at the gaps on
        // both of its sides (#333), or around the gap after a mark that
        // separates syllables (#416).
        if self.templates.sy {
            let separator = self.language.syllable_separator();
            let codes = self.language.type_codes();
            let n = chars.len();
            let class = |q: usize| {
                if q < 3 || q >= n - 3 {
                    return UnitClass::Edge;
                }
                // The writer has type codes; only the two ids matter here.
                let is = |id: &u8| codes[usize::from(*id)] == types[q];
                let type_id = [separator.space, separator.mark].into_iter().flatten().find(is);
                separator.class(type_id.unwrap_or(u8::MAX), chars[q].chars().next())
            };
            if let Some(units) = units_around_gap(i, class) {
                write_syllable_features(
                    &units,
                    self.templates.sy_wide,
                    &mut |b, a, e| chars[a..e].iter().for_each(|c| push_unit_text(b, c)),
                    &mut buf,
                    sink,
                );
            }
        }
        // WD1: the unit the gap is in, with the place of the gap (#463). KW1 and
        // KW2: whether its parts are known words (#442).
        if self.templates.wd || self.templates.kw {
            let real = 3..chars.len() - 3;
            let is_char = |q: usize| real.contains(&q) && chars[q].chars().all(is_syllable_char);
            let marks = self.templates.unit_marks;
            let is_mark = |q: usize| marks && chars[q].chars().all(|c| is_unit_mark(c.into()));
            // A mark counts between two characters of the unit.
            let in_unit = |q: usize| is_char(q) || is_mark(q) && is_char(q - 1) && is_char(q + 1);
            if let Some((start, end)) = unit_around_gap(i, in_unit) {
                let (before, after) = (&chars[start..i], &chars[i..end]);
                if self.templates.wd {
                    write_word_feature(before.iter().copied(), after.iter().copied(), &mut buf);
                    sink(&buf);
                }
                if self.templates.kw {
                    let known = |part: &str| known(part, &(start..end));
                    write_known_word_features(before, after, known, &mut buf, sink);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::packed_model::is_tag_dependent_feature;

    /// Returns the features of a position in the order in which they are
    /// written.
    fn written(
        writer: &FeatureWriter,
        i: usize,
        tags: &[&'static str],
        chars: &[&str],
        types: &[&'static str],
    ) -> Vec<String> {
        let mut features = Vec::new();
        writer.write_attributes(i, tags, chars, types, &|_, _| false, &mut |feature| {
            features.push(feature.to_string());
        });
        features
    }

    /// Returns what the writer gives for a sentence.
    fn written_rows(
        writer: &FeatureWriter,
        words: &[&str],
        include_first: bool,
    ) -> Vec<(Vec<String>, bool)> {
        let mut rows = Vec::new();
        let known = words.iter().collect();
        writer.rows(words.iter().copied(), include_first, &known, |write, starts| {
            let mut features = Vec::new();
            write(&mut |feature| features.push(feature.to_string()));
            rows.push((features, starts));
        });
        rows
    }

    /// Returns what [`FeatureWriter::rows`] gives for a sentence, with the
    /// features as sets.
    fn rows(
        language: Language,
        words: &[&str],
        include_first: bool,
    ) -> Vec<(HashSet<String>, bool)> {
        let rows = written_rows(&FeatureWriter::new(language), words, include_first);
        rows.into_iter()
            .map(|(features, starts)| (features.into_iter().collect(), starts))
            .collect()
    }

    /// A sentence with a unit of several parts, a run of spaces, marks and
    /// digits, for the templates of every language.
    const WORDS: &[&str] = &["לעיר", "'", "s", "  ", "ab", "-", "12", "日", "本", "་", "ཀ", "།"];

    #[test]
    fn test_no_feature_is_written_twice() {
        // The learners count on it.
        for &language in Language::ALL {
            for (features, _) in written_rows(&FeatureWriter::new(language), WORDS, true) {
                let distinct: HashSet<&String> = features.iter().collect();
                assert_eq!(distinct.len(), features.len(), "{language}: {features:?}");
            }
        }
    }

    #[test]
    fn test_a_tag_free_writer_leaves_out_the_features_with_tags() {
        for &language in Language::ALL {
            let all = written_rows(&FeatureWriter::new(language), WORDS, true);
            let tag_free = written_rows(&FeatureWriter::new(language).tag_free(true), WORDS, true);
            assert_eq!(tag_free.len(), all.len());
            for ((mut all, _), (tag_free, _)) in all.into_iter().zip(tag_free) {
                let num_all = all.len();
                all.retain(|feature| !is_tag_dependent_feature(feature));
                assert_eq!(tag_free, all, "{language}");
                // UP, BP, UQ, BQ and TQ.
                assert_eq!(num_all - all.len(), 16, "{language}");
            }
        }
    }

    #[test]
    fn test_rows() {
        let words = ["テスト", "です"];
        let all = rows(Language::Japanese, &words, true);
        let starts: Vec<bool> = all.iter().map(|(_, starts)| *starts).collect();
        assert_eq!(starts, [true, false, false, true, false]);
        assert_eq!(rows(Language::Japanese, &words, false), all[1..]);

        // The characters and the decisions around "で". Nothing was decided
        // at the first position.
        let (features, _) = &all[3];
        for feature in ["UW3:ト", "UW4:で", "UP1:U", "UP2:O", "UP3:O", "TW1:テスト"] {
            assert!(features.contains(feature), "{feature}: {features:?}");
        }
        assert!(all[4].0.contains("UP3:B"));

        assert!(rows(Language::Japanese, &[], true).is_empty());
        assert_eq!(rows(Language::Japanese, &["", "テスト", "", "です"], true), all);
    }

    #[test]
    fn test_rows_keep_the_spaces() {
        // A space between words is a word (issue #152).
        let rows = rows(Language::Korean, &["나는", " ", "봄", "."], false);
        let starts: Vec<bool> = rows.iter().map(|(_, starts)| *starts).collect();
        assert_eq!(starts, [false, true, true, true]);
        assert!(rows[1].0.contains("UW4: "));
        assert!(rows[2].0.contains("UW3: "));
    }

    #[test]
    fn test_rows_know_the_words_of_other_units() {
        // #442: a word is known where the corpus has it more often than the
        // unit does, be it in the same sentence.
        let hebrew = |words: &[&str], corpus: &[&str]| -> Vec<Vec<String>> {
            let mut rows = Vec::new();
            FeatureWriter::new(Language::Hebrew).rows(
                words.iter().copied(),
                false,
                &corpus.iter().collect(),
                |write, _| {
                    let mut known = Vec::new();
                    write(&mut |feature| {
                        if feature.starts_with("KW") {
                            known.push(feature.to_string());
                        }
                    });
                    known.sort();
                    rows.push(known);
                },
            );
            rows
        };
        let unit = ["ל", "עיר"];
        let first = |corpus: &[&str]| hebrew(&unit, corpus)[0].clone();
        assert_eq!(first(&["ל", "עיר"]), ["KW1:ל --", "KW2:עיר --"]);
        assert_eq!(first(&["ל", "עיר", "עיר"]), ["KW1:ל 0-", "KW2:עיר -1"]);
        assert_eq!(first(&["ל", "עיר", "ל", "לעיר"]), ["KW1:ל -0", "KW2:עיר 00"]);
        // A mark inside a word is in the unit, one before or after it is not.
        let words = ["ב", "צה\"ל", " ", "צה\"ל", "."];
        let rows = hebrew(&words, &words);
        assert_eq!(rows[0], ["KW1:ב 0-", "KW2:* -1"]);
        assert_eq!(rows[2], ["KW1:בצה --", "KW2:\"ל -1"]);
        let quoted = ["ב", "\"", "עיר", "\"", " ", "עיר"];
        assert_eq!(hebrew(&quoted, &quoted)[0], ["KW1:ב --", "KW2:* -2"]);
        assert_eq!(hebrew(&quoted, &quoted)[1], ["KW1:ב\" 0-", "KW2:עיר -2"]);
        assert_eq!(hebrew(&quoted, &quoted)[4], [""; 0]);
        // Another unit of the sentence has it.
        let words = ["ל", "עיר", " ", "עיר", "."];
        assert_eq!(hebrew(&words, &words)[0], ["KW1:ל 0-", "KW2:עיר -1"]);
        // Each of two units has a word that the other one has.
        let words = ["ל", "עיר", " ", "ל", "עיר"];
        let rows = hebrew(&words, &words);
        assert_eq!(rows[0], ["KW1:ל 0-", "KW2:עיר 01"]);
        assert_eq!(rows[0], rows[5]);
        // A unit has a word twice, which the corpus has twice, or once more.
        let twice = ["עיר", "ו", "עיר"];
        assert_eq!(hebrew(&twice, &twice)[2], ["KW1:עיר --", "KW2:* --"]);
        let more = ["עיר", "ו", "עיר", "עיר"];
        assert_eq!(hebrew(&twice, &more)[2], ["KW1:עיר --", "KW2:* 0-"]);
    }

    #[test]
    fn test_attributes() {
        let writer = FeatureWriter::new(Language::Japanese);

        let tags: Vec<&'static str> = vec!["U"; 7];

        let chars = vec![
            "B3", // index 0
            "B2", // index 1
            "B1", // index 2
            "あ", // index 3
            "い", // index 4
            "う", // index 5
            "E1", // index 6
        ];

        let types: Vec<&'static str> = vec!["O", "O", "O", "O", "I", "I", "O"];

        let attrs = written(&writer, 4, &tags, &chars, &types);
        let attrs: HashSet<&str> = attrs.iter().map(String::as_str).collect();
        assert!(attrs.contains("UW4:い"));
        assert!(attrs.contains("UC4:I"));
        assert!(attrs.contains("UP3:U"));
        // Language-specific WC features (Japanese includes them)
        assert!(attrs.contains("WC1:あI")); // w3 + c4
        assert!(attrs.contains("WC2:Oい")); // c3 + w4
        assert!(attrs.contains("WC3:あO")); // w3 + c3
        assert!(attrs.contains("WC4:いI")); // w4 + c4
        // Character trigrams (Japanese, English and Thai include them)
        assert!(attrs.contains("TW1:B2B1あ")); // w1 + w2 + w3
        assert!(attrs.contains("TW4:いうE1")); // w4 + w5 + w6
        // 38 base features (UP/BP/UW/BW/UC/BC/TC/UQ/BQ/TQ) + 4 WC + 4 TW features
        assert_eq!(attrs.len(), 46);
    }

    #[test]
    fn test_write_attributes_exact_strings_japanese() {
        // Pin test for issue #136: the exact attribute strings AND their
        // emission order are load-bearing. The strings are the model's feature
        // keys, and segment() sums f64 weights in emission order (float
        // addition is not associative), so neither may change. Every slot in
        // the fixture holds a distinct value so that any slot-mapping mistake
        // changes the output.
        let writer = FeatureWriter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];

        let attrs = written(&writer, 4, &tags, &chars, &types);

        let expected = [
            "UP1:B",
            "UP2:O",
            "UP3:U",
            "BP1:BO",
            "BP2:OU",
            "UW1:B2",
            "UW2:B1",
            "UW3:あ",
            "UW4:い",
            "UW5:う",
            "UW6:E1",
            "BW1:B1あ",
            "BW2:あい",
            "BW3:いう",
            "UC1:P",
            "UC2:A",
            "UC3:N",
            "UC4:I",
            "UC5:H",
            "UC6:K",
            "BC1:AN",
            "BC2:NI",
            "BC3:IH",
            "TC1:PAN",
            "TC2:ANI",
            "TC3:NIH",
            "TC4:IHK",
            "UQ1:BP",
            "UQ2:OA",
            "UQ3:UN",
            "BQ1:OAN",
            "BQ2:ONI",
            "BQ3:UAN",
            "BQ4:UNI",
            "TQ1:OPAN",
            "TQ2:OANI",
            "TQ3:UPAN",
            "TQ4:UANI",
            "WC1:あI",
            "WC2:Nい",
            "WC3:あN",
            "WC4:いI",
            "TW1:B2B1あ",
            "TW2:B1あい",
            "TW3:あいう",
            "TW4:いうE1",
        ];
        assert_eq!(attrs, expected);
    }

    #[test]
    fn test_write_attributes_exact_strings_with_tw() {
        // A writer writes the strings of its own template set: with the
        // TW* templates in the set (#336), the strings of the set without
        // them are followed by the four character trigrams, sentinels
        // included: TW(k+1) reads context indices i-3+k..=i-1+k.
        let with_set = |templates| FeatureWriter::with_templates(Language::Japanese, templates);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];

        let with_tw = written(
            &with_set(TemplateSet {
                wc: true,
                tw: true,
                qw: false,
                sy: false,
                sy_wide: false,
                wd: false,
                kw: false,
                unit_marks: false,
            }),
            4,
            &tags,
            &chars,
            &types,
        );
        let without_tw = written(
            &with_set(TemplateSet {
                wc: true,
                tw: false,
                qw: false,
                sy: false,
                sy_wide: false,
                wd: false,
                kw: false,
                unit_marks: false,
            }),
            4,
            &tags,
            &chars,
            &types,
        );

        let tw = ["TW1:B2B1あ", "TW2:B1あい", "TW3:あいう", "TW4:いうE1"];
        assert_eq!(with_tw[..without_tw.len()], without_tw[..]);
        assert_eq!(with_tw[without_tw.len()..], tw);
    }

    #[test]
    fn test_write_attributes_exact_strings_with_qw() {
        // With the QW* templates in the set (#343), the strings of the set
        // without them are followed by the three character 4-grams,
        // sentinels included: QW(k+1) reads context indices i-3+k..=i+k.
        // The same holds for a set with QW* but no TW* (as Korean would
        // have it), where the 4-grams follow the base templates.
        let with_set = |templates| FeatureWriter::with_templates(Language::Japanese, templates);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O", "P", "A", "N", "I", "H", "K"];
        let qw = ["QW1:B2B1あい", "QW2:B1あいう", "QW3:あいうE1"];

        let pairs = [
            (
                TemplateSet::ALL,
                TemplateSet {
                    wc: true,
                    tw: true,
                    qw: false,
                    sy: false,
                    sy_wide: false,
                    wd: false,
                    kw: false,
                    unit_marks: false,
                },
            ),
            (
                TemplateSet {
                    wc: false,
                    tw: false,
                    qw: true,
                    sy: false,
                    sy_wide: false,
                    wd: false,
                    kw: false,
                    unit_marks: false,
                },
                TemplateSet {
                    wc: false,
                    tw: false,
                    qw: false,
                    sy: false,
                    sy_wide: false,
                    wd: false,
                    kw: false,
                    unit_marks: false,
                },
            ),
        ];
        for (with, without) in pairs {
            let with_qw = written(&with_set(with), 4, &tags, &chars, &types);
            let without_qw = written(&with_set(without), 4, &tags, &chars, &types);
            assert_eq!(with_qw[..without_qw.len()], without_qw[..], "{with:?}");
            assert_eq!(with_qw[without_qw.len()..], qw, "{with:?}");
        }
    }

    #[test]
    fn test_write_attributes_exact_strings_korean() {
        // Korean counterpart of the pin test above: 38 features (no WC*), and
        // the two-character type codes SN/SF concatenate without separators.
        let writer = FeatureWriter::new(Language::Korean);
        let tags: Vec<&'static str> = vec!["U", "B", "O", "U", "B", "O", "U"];
        let chars = vec!["B3", "B2", "B1", "한", "국", "어", "E1"];
        let types: Vec<&'static str> = vec!["O", "E", "SN", "SF", "J", "G", "H"];

        let attrs = written(&writer, 4, &tags, &chars, &types);

        let expected = [
            "UP1:B",
            "UP2:O",
            "UP3:U",
            "BP1:BO",
            "BP2:OU",
            "UW1:B2",
            "UW2:B1",
            "UW3:한",
            "UW4:국",
            "UW5:어",
            "UW6:E1",
            "BW1:B1한",
            "BW2:한국",
            "BW3:국어",
            "UC1:E",
            "UC2:SN",
            "UC3:SF",
            "UC4:J",
            "UC5:G",
            "UC6:H",
            "BC1:SNSF",
            "BC2:SFJ",
            "BC3:JG",
            "TC1:ESNSF",
            "TC2:SNSFJ",
            "TC3:SFJG",
            "TC4:JGH",
            "UQ1:BE",
            "UQ2:OSN",
            "UQ3:USF",
            "BQ1:OSNSF",
            "BQ2:OSFJ",
            "BQ3:USNSF",
            "BQ4:USFJ",
            "TQ1:OESNSF",
            "TQ2:OSNSFJ",
            "TQ3:UESNSF",
            "TQ4:USNSFJ",
        ];
        assert_eq!(attrs, expected);
    }

    #[test]
    #[should_panic]
    fn test_attributes_panics_index_too_low() {
        let writer = FeatureWriter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U"; 7];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O"; 7];
        // i=2 is out of valid range [3, chars.len()-3); should panic on chars[i-3]
        let _ = written(&writer, 2, &tags, &chars, &types);
    }

    #[test]
    #[should_panic]
    fn test_attributes_panics_index_too_high() {
        let writer = FeatureWriter::new(Language::Japanese);
        let tags: Vec<&'static str> = vec!["U"; 7];
        let chars = vec!["B3", "B2", "B1", "あ", "い", "う", "E1"];
        let types: Vec<&'static str> = vec!["O"; 7];
        // i=5 means i+2=7 which exceeds chars.len()=7; should panic on chars[i+2]
        let _ = written(&writer, 5, &tags, &chars, &types);
    }

    #[test]
    fn test_attributes_korean() {
        let writer = FeatureWriter::new(Language::Korean);

        let tags: Vec<&'static str> = vec!["U"; 7];

        let chars = vec![
            "B3", // index 0
            "B2", // index 1
            "B1", // index 2
            "한", // index 3
            "국", // index 4
            "어", // index 5
            "E1", // index 6
        ];

        let types: Vec<&'static str> = vec!["O", "O", "O", "SF", "SF", "SN", "O"];

        let attrs = written(&writer, 4, &tags, &chars, &types);
        let attrs: HashSet<&str> = attrs.iter().map(String::as_str).collect();
        assert!(attrs.contains("UW4:국"));
        assert!(attrs.contains("UC4:SF"));
        // Korean does NOT include WC features
        assert!(!attrs.contains("WC1:한SF"));
        assert!(!attrs.contains("WC2:SF국"));
        // 38 base features only (Korean does not include WC word-character features)
        assert_eq!(attrs.len(), 38);
    }

    #[test]
    fn test_write_attributes_syllable_strings_vietnamese() {
        // #333: at the gaps on both sides of a space, the Vietnamese
        // attributes end with SY1..SY3 of the syllables around it,
        // lowercased; elsewhere they have none. English never writes them.
        let writer = FeatureWriter::new(Language::Vietnamese);
        let (chars, types) = writer.sentence_context("Hôm Nay trời");
        let tags = vec!["U"; chars.len()];
        let expected = ["SY1:hôm", "SY2:nay", "SY3:hôm nay"];
        for i in [6, 7] {
            let attrs = written(&writer, i, &tags, &chars, &types);
            assert_eq!(attrs[attrs.len() - 3..], expected, "position {i}");
        }
        for i in [4, 5, 8, 9] {
            let attrs = written(&writer, i, &tags, &chars, &types);
            assert!(!attrs.iter().any(|a| a.starts_with("SY")), "position {i}: {attrs:?}");
        }
        let english = FeatureWriter::new(Language::English);
        let attrs = written(&english, 6, &tags, &chars, &types);
        assert!(!attrs.iter().any(|a| a.starts_with("SY")), "{attrs:?}");
    }

    #[test]
    fn test_write_attributes_word_strings_persian() {
        // #463: inside a unit, the attributes end with WD1, the whole unit with
        // the place of the gap; at its edges and next to a mark they have none.
        // The zero-width non-joiner is inside the unit. English never writes it.
        let sentence = "از کتاب\u{200C}ش؟";
        let writer = FeatureWriter::new(Language::Persian);
        let (chars, types) = writer.sentence_context(sentence);
        let tags = vec!["U"; chars.len()];
        let word = |writer: &FeatureWriter, i: usize| -> Vec<String> {
            let attrs = written(writer, i, &tags, &chars, &types);
            attrs.into_iter().filter(|a| a.starts_with("WD")).collect()
        };
        let expected: [(usize, &[&str]); 9] = [
            (4, &["WD1:ا ز"]),
            (5, &[]),
            (6, &[]),
            (7, &["WD1:ک تاب\u{200C}ش"]),
            (8, &["WD1:کت اب\u{200C}ش"]),
            (9, &["WD1:کتا ب\u{200C}ش"]),
            (10, &["WD1:کتاب \u{200C}ش"]),
            (11, &["WD1:کتاب\u{200C} ش"]),
            (12, &[]),
        ];
        assert_eq!(chars.len(), 13 + 3);
        for (i, features) in expected {
            assert_eq!(word(&writer, i), features, "position {i}");
        }
        assert!(word(&FeatureWriter::new(Language::English), 7).is_empty());
    }

    #[test]
    fn test_write_attributes_known_word_strings_hebrew() {
        // #442: WD1 and then KW1 and KW2, inside a unit only. A quotation mark
        // between two letters is in it, one before or after them is not.
        let sentence = "לעיר \"צה\"ל\"";
        let writer = FeatureWriter::new(Language::Hebrew);
        let (chars, types) = writer.sentence_context(sentence);
        let tags = vec!["U"; chars.len()];
        let units = std::cell::RefCell::new(Vec::new());
        let known = |part: &str, unit: &Range<usize>| {
            units.borrow_mut().push(unit.clone());
            part == "עיר"
        };
        let expected: [(usize, &[&str]); 11] = [
            (3, &[]),
            (4, &["WD1:ל עיר", "KW1:ל 0-", "KW2:עיר -1"]),
            (5, &["WD1:לע יר", "KW1:לע --", "KW2:יר -1"]),
            (7, &[]),
            (8, &[]),
            (9, &[]),
            (10, &["WD1:צ ה\"ל", "KW1:צ --", "KW2:ה\"ל --"]),
            (11, &["WD1:צה \"ל", "KW1:צה --", "KW2:\"ל --"]),
            (12, &["WD1:צה\" ל", "KW1:צה\" --", "KW2:ל --"]),
            (13, &[]),
            (6, &["WD1:לעי ר", "KW1:לעי --", "KW2:ר -1"]),
        ];
        for (i, features) in expected {
            units.borrow_mut().clear();
            let mut attrs = Vec::new();
            writer.write_attributes(i, &tags, &chars, &types, &known, &mut |feature| {
                if feature.starts_with(['W', 'K']) {
                    attrs.push(feature.to_string());
                }
            });
            assert_eq!(attrs, features, "position {i}");
            let unit = if i < 7 { 3..7 } else { 9..13 };
            assert!(units.borrow().iter().all(|got| *got == unit), "position {i}");
        }
    }

    #[test]
    fn test_write_attributes_syllable_strings_classical_tibetan() {
        // #416: at the gap after a tsheg, the attributes end with SY1..SY7
        // of the two syllables on each side; elsewhere they have none.
        let writer = FeatureWriter::new(Language::ClassicalTibetan);
        let (chars, types) = writer.sentence_context("ང་ཁ་ས་ཀ།");
        let tags = vec!["U"; chars.len()];
        let attrs = written(&writer, 7, &tags, &chars, &types);
        let expected = ["SY1:ཁ", "SY2:ས", "SY3:ཁ ས", "SY4:ང", "SY5:ཀ", "SY6:ང ཁ", "SY7:ས ཀ"];
        assert_eq!(attrs[attrs.len() - 7..], expected);
        for i in [4, 6, 8, 10] {
            let attrs = written(&writer, i, &tags, &chars, &types);
            assert!(!attrs.iter().any(|a| a.starts_with("SY")), "position {i}: {attrs:?}");
        }
    }
}
