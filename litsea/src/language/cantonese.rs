//! Cantonese, with the character types of [`chinese`](super::chinese) except the
//! function-word class.

use super::chinese::{TYPE_CODES, chinese_char_type_id};
use super::spec::LanguageSpec;
use crate::packed_model::TemplateSet;

/// The settings of Cantonese.
pub(super) static SPEC: LanguageSpec = LanguageSpec {
    name: "cantonese",
    code: "yue",
    type_codes: TYPE_CODES,
    classify: cantonese_char_type_id,
    rewrite: None,
    space_type_id: None,
    syllable_mark_type_id: None,
    // Words split inside runs of letters, so dictionary words match anywhere.
    user_words_at_unit_boundaries: false,
    // Chinese's groups. On leave-one-document-out over three of the four
    // documents of UD Cantonese-HK (issue #382), training on them alone,
    // dropping `WC*` lowered the pooled Word F1 by 0.79 points (standard error
    // 0.29), and adding `TW*`, `QW*` or both lowered it by 1.0 to 2.0 points.
    // With UD Chinese-GSD's train split in the training data, as for the
    // bundled models, dropping `WC*` was within one standard error (+0.10
    // points, standard error 0.21), and adding `TW*` (-0.32, 0.21) or `QW*`
    // (-0.32, 0.20) still lowered it.
    templates: TemplateSet {
        wc: true,
        tw: false,
        qw: false,
        sy: false,
        sy_wide: false,
        wd: false,
        kw: false,
        unit_marks: false,
    },
    joint_spaces: false,
    // No word of UD Cantonese-HK has a space inside (issue #594).
    separate_spaces: true,
    capitals_inside_words: true,
};

/// Character type classification for Cantonese, returning type ids: the
/// Chinese table ([`chinese_char_type_id`]) with its own function-word
/// class.
///
/// "F" (4) holds the 36 Cantonese characters most often tagged ADP, AUX,
/// CCONJ, PART, PRON or SCONJ among the one-character words tagged so in at
/// least half of their occurrences, in three of the four documents of UD
/// Cantonese-HK (the rule of issue #334). It raised the segmentation Word
/// F1 of models scored on held-out documents by 0.89 points over Chinese's
/// list, and by 0.60 with UD Chinese-GSD in the training data (issue #382).
/// Chinese's function words that are not in the list (的, 了, …) are
/// ideographs like any other here: "C".
///
/// The other codes are Chinese's: "C", "X", "R", "B", "P", "A", "N" and "O".
fn cantonese_char_type_id(c: char) -> u8 {
    match c {
        '嘅' | '我' | '呢' | '你' | '呀' | '佢' | '咗' | '㗎' | '喺' | '啦' | '要' | '會'
        | '想' | '到' | '而' | '囖' | '嘞' | '過' | '先' | '阿' | '唧' | '得' | '喇' | '喎'
        | '咩' | '由' | '吖' | '可' | '所' | '緊' | '唻' | '晒' | '上' | '住' | '嘑' | '嘛' =>
        {
            4 // "F"
        }
        _ => match chinese_char_type_id(c) {
            // Chinese's function words, all in U+4E00..=U+9FFF
            4 => 5, // "C"
            id => id,
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::language::Language;
    use crate::language::tests::check_listed;

    #[test]
    fn test_cantonese_is_listed() {
        check_listed(Language::Cantonese, "cantonese", "yue");
    }

    #[test]
    fn test_cantonese_char_types() {
        // Cantonese classifies with Chinese's table except "F" (#382): the
        // codes are the same, the 36 Cantonese function words are "F", the
        // Chinese function words not among them are "C", and every other
        // character gets Chinese's type.
        let lang = Language::Cantonese;
        assert_eq!(lang.type_codes(), Language::Chinese.type_codes());
        let cantonese_f: Vec<char> =
            "嘅我呢你呀佢咗㗎喺啦要會想到而囖嘞過先阿唧得喇喎咩由吖可所緊唻晒上住嘑嘛"
                .chars()
                .collect();
        assert_eq!(cantonese_f.len(), 36);
        let mut chinese_only_f = 0;
        for c in (0..=0xFFFF).filter_map(char::from_u32).chain(['\u{20FEA}', '\u{2A6DF}']) {
            let chinese = Language::Chinese.char_type(c);
            let expected = if cantonese_f.contains(&c) {
                "F"
            } else if chinese == "F" {
                chinese_only_f += 1;
                "C"
            } else {
                chinese
            };
            assert_eq!(lang.char_type(c), expected, "{c:?}");
        }
        // Chinese's list has 36 characters, 7 of them in Cantonese's too
        assert_eq!(chinese_only_f, 29);
        assert_eq!(lang.char_type('嘅'), "F"); // Possessive particle
        assert_eq!(lang.char_type('咗'), "F"); // Perfective aspect particle
        assert_eq!(lang.char_type('㗎'), "F"); // Sentence particle, CJK Extension A
        assert_eq!(lang.char_type('呢'), "F"); // In both lists
        assert_eq!(lang.char_type('的'), "C"); // Chinese's list only
        assert_eq!(lang.char_type('係'), "C"); // Copula, mostly VERB in the treebank
        assert_eq!(lang.char_type('㐀'), "X"); // CJK Extension A (U+3400)
        assert_eq!(lang.char_type('ㄅ'), "B"); // Bopomofo (U+3105)
        assert_eq!(lang.char_type('。'), "P"); // CJK punctuation
        assert_eq!(lang.char_type('A'), "A"); // ASCII
        assert_eq!(lang.char_type('5'), "N"); // Digit
        // CJK Extension B, above the BMP: "O", as for Chinese (U+20FEA
        // occurs in UD Cantonese-HK)
        assert_eq!(lang.char_type('\u{20FEA}'), "O");
    }
}
