//! Golden tests: snapshot the segmentation output of every pre-trained
//! model in `models/` — the segmentation models and the POS models — so that
//! refactoring can be verified to preserve behavior.
//!
//! These snapshots capture the current behavior of the bundled models. If a
//! behavior change is intentional (e.g. retraining a model), update the
//! affected expectations in the same PR and call the change out explicitly
//! in the PR description.

use std::path::PathBuf;

use litsea::{Language, Model, Segmenter, Upos};

fn model_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(name)
}

/// Opens a bundled model, which has to name its language.
fn segmenter(language: Language, name: &str) -> Segmenter {
    let model =
        Model::open(&model_path(name)).unwrap_or_else(|e| panic!("failed to load {name}: {e}"));
    assert_eq!(model.language(), language, "{name}");
    Segmenter::new(model)
}

fn assert_segment(segmenter: &Segmenter, cases: &[(&str, &[&str])]) {
    for (input, expected) in cases {
        let actual = segmenter.segment(input);
        assert_eq!(&actual, expected, "segment({:?}) diverged from golden output", input);
    }
}

fn assert_segment_with_pos(segmenter: &Segmenter, cases: &[(&str, &[(&str, &str)])]) {
    for (input, expected) in cases {
        let actual: Vec<(String, Upos)> = segmenter.segment_with_pos(input).expect("a POS model");
        let actual_str: Vec<(String, String)> =
            actual.into_iter().map(|(w, p)| (w, p.to_string())).collect();
        let expected_owned: Vec<(String, String)> =
            expected.iter().map(|(w, p)| (w.to_string(), p.to_string())).collect();
        assert_eq!(
            actual_str, expected_owned,
            "segment_with_pos({:?}) diverged from golden output",
            input
        );
    }
}

// ---------------------------------------------------------------------------
// Word segmentation (the segmentation models)
// ---------------------------------------------------------------------------

#[test]
fn golden_segment_japanese() {
    let segmenter = segmenter(Language::Japanese, "japanese.model");
    assert_segment(
        &segmenter,
        &[
            ("これはテストです。", &["これ", "は", "テスト", "です", "。"]),
            ("私の猫は可愛い。", &["私", "の", "猫", "は", "可愛い", "。"]),
            (
                "東京都に住んでいます。",
                &["東京", "都", "に", "住ん", "で", "い", "ます", "。"],
            ),
            // Edge case: single character (whole sentence is one word)
            ("字", &["字"]),
            ("こんにちは", &["こん", "に", "ち", "は"]),
            // Digits and mixed scripts
            ("価格は1000円です。", &["価格", "は", "1000", "円", "です", "。"]),
            ("RustでNLPを実装する。", &["Rust", "で", "NLP", "を", "実装", "する", "。"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_chinese() {
    let segmenter = segmenter(Language::Chinese, "chinese.model");
    assert_segment(
        &segmenter,
        &[
            ("这是一个测试。", &["这", "是", "一", "个", "测试", "。"]),
            ("我喜欢吃中国菜。", &["我", "喜欢", "吃", "中国", "菜", "。"]),
            ("他在北京工作。", &["他", "在", "北京", "工作", "。"]),
            ("好", &["好"]),
            ("2024年的春天。", &["2024", "年", "的", "春天", "。"]),
            // Traditional characters: the same sentence as above.
            ("我喜歡吃中國菜。", &["我", "喜歡", "吃", "中國", "菜", "。"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_latin_words_in_chinese_and_cantonese() {
    // Pins words and names in Latin letters (issue #594): a word stays whole, a
    // name is cut at its spaces, and an initial keeps its period.
    let chinese = segmenter(Language::Chinese, "chinese.model");
    assert_segment(
        &chinese,
        &[
            ("我在Microsoft工作。", &["我", "在", "Microsoft", "工作", "。"]),
            ("我喜欢Michael Jackson。", &["我", "喜欢", "Michael", " ", "Jackson", "。"]),
            (
                "Michael J. Fox是演员。",
                &["Michael", " ", "J.", " ", "Fox", "是", "演员", "。"],
            ),
            ("Michel J Fox是演员。", &["Michel", " ", "J", " ", "Fox", "是", "演员", "。"]),
            (
                "J. K. Rowling写了很多书。",
                &["J.", " ", "K.", " ", "Rowling", "写", "了", "很多", "书", "。"],
            ),
            (
                "J.K. Rowling写了很多书。",
                &["J.K.", " ", "Rowling", "写", "了", "很多", "书", "。"],
            ),
        ],
    );
    let cantonese = segmenter(Language::Cantonese, "cantonese.model");
    assert_segment(
        &cantonese,
        &[
            ("我喺Microsoft返工。", &["我", "喺", "Microsoft", "返工", "。"]),
            ("我喺Starbucks做嘢。", &["我", "喺", "Starbucks", "做", "嘢", "。"]),
            (
                "我鍾意Michael Jackson嘅歌。",
                &["我", "鍾意", "Michael", " ", "Jackson", "嘅", "歌", "。"],
            ),
            (
                "Michael J. Fox係演員。",
                &["Michael", " ", "J.", " ", "Fox", "係", "演員", "。"],
            ),
            ("Michel J Fox係演員。", &["Michel", " ", "J", " ", "Fox", "係", "演員", "。"]),
            (
                "J. K. Rowling寫咗好多書。",
                &["J.", " ", "K.", " ", "Rowling", "寫", "咗", "好多", "書", "。"],
            ),
            (
                "J.K. Rowling寫咗好多書。",
                &["J.K.", " ", "Rowling", "寫", "咗", "好多", "書", "。"],
            ),
        ],
    );
}

#[test]
fn golden_segment_capitals_inside_words() {
    // Pins words with a capital right behind a small letter (issue #599), next to
    // words that are cut inside (`do` `n't`, `güzel` `di`). In Indonesian, Italian
    // and Spanish, an attached pronoun can start with such a capital.
    let cases: [(Language, &str, &str, &[&str]); 8] = [
        (
            Language::Japanese,
            "japanese.model",
            "私はYouTubeとJavaScriptが好きです。",
            &["私", "は", "YouTube", "と", "JavaScript", "が", "好き", "です", "。"],
        ),
        (
            Language::English,
            "english.model",
            "I don't ask ChatGPT about my iPad.",
            &[
                "I", " ", "do", "n't", " ", "ask", " ", "ChatGPT", " ", "about", " ", "my", " ",
                "iPad", ".",
            ],
        ),
        (
            Language::Turkish,
            "turkish.model",
            "JavaScript ile PlayStation güzeldi.",
            &["JavaScript", " ", "ile", " ", "PlayStation", " ", "güzel", "di", "."],
        ),
        (
            Language::Russian,
            "russian.model",
            "Мощность станции — 5 кВт.",
            &["Мощность", " ", "станции", " ", "—", " ", "5", " ", "кВт", "."],
        ),
        (
            Language::Hindi,
            "hindi.model",
            "मैं PostgreSQL का उपयोग करता हूँ।",
            &["मैं", " ", "PostgreSQL", " ", "का", " ", "उपयोग", " ", "करता", " ", "हूँ", "।"],
        ),
        (
            Language::Indonesian,
            "indonesian.model",
            "Kita berdoa kepadaNya lewat YouTube.",
            &["Kita", " ", "berdoa", " ", "kepada", "Nya", " ", "lewat", " ", "YouTube", "."],
        ),
        (
            Language::Italian,
            "italian.model",
            "Vorremmo incontrarLa su YouTube.",
            &["Vorremmo", " ", "incontrar", "La", " ", "su", " ", "YouTube", "."],
        ),
        (
            Language::Spanish,
            "spanish.model",
            "Quiero decirLe que uso YouTube.",
            &["Quiero", " ", "decir", "Le", " ", "que", " ", "uso", " ", "YouTube", "."],
        ),
    ];
    for (language, model, sentence, expected) in cases {
        assert_segment(&segmenter(language, model), &[(sentence, expected)]);
    }
}

#[test]
fn golden_segment_korean() {
    let segmenter = segmenter(Language::Korean, "korean.model");
    assert_segment(
        &segmenter,
        &[
            ("이것은 테스트입니다.", &["이것은", " ", "테스트입니다", "."]),
            ("나는 고양이를 좋아한다.", &["나는", " ", "고양이를", " ", "좋아한다", "."]),
            ("한국어 형태소 분석기.", &["한국어", " ", "형태소", " ", "분석기", "."]),
            ("글", &["글"]),
            ("2024년 봄.", &["2024년", " ", "봄", "."]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "웃기부터 하였네. 나는 집에 갔다.",
                &["웃기부터", " ", "하였네", ".", " ", "나는", " ", "집에", " ", "갔다", "."],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_english() {
    let segmenter = segmenter(Language::English, "english.model");
    assert_segment(
        &segmenter,
        &[
            ("This is a test.", &["This", " ", "is", " ", "a", " ", "test", "."]),
            // Contraction: split at the intra-token apostrophe, no space token.
            ("I don't know.", &["I", " ", "do", "n't", " ", "know", "."]),
            // Possessive: split at the apostrophe, no space token.
            ("Google's search engine.", &["Google", "'s", " ", "search", " ", "engine", "."]),
            // Currency symbol and comma-grouped number stay attached to
            // neighboring punctuation the way UD English-EWT tokenizes them.
            (
                "The price is $1,000.",
                &["The", " ", "price", " ", "is", " ", "$", "1,000", "."],
            ),
            // Edge case: single word (whole sentence is one token).
            ("word", &["word"]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "I went home. She stayed at work. We met later.",
                &[
                    "I", " ", "went", " ", "home", ".", " ", "She", " ", "stayed", " ", "at", " ",
                    "work", ".", " ", "We", " ", "met", " ", "later", ".",
                ],
            ),
            // A title keeps its period, a word that ends like one does not
            // (issue #501).
            (
                "Prof. Lee met Mrs. Hill at 5 p.m. Monday. What was it made of? He had proof. She left.",
                &[
                    "Prof.", " ", "Lee", " ", "met", " ", "Mrs.", " ", "Hill", " ", "at", " ", "5",
                    " ", "p.m.", " ", "Monday", ".", " ", "What", " ", "was", " ", "it", " ",
                    "made", " ", "of", "?", " ", "He", " ", "had", " ", "proof", ".", " ", "She",
                    " ", "left", ".",
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "We met Ed. They left with Dr. Hill.",
                &[
                    "We", " ", "met", " ", "Ed", ".", " ", "They", " ", "left", " ", "with", " ",
                    "Dr.", " ", "Hill", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_thai() {
    // Pins the current output of thai.model (issue #332). Spaces between
    // phrases come back as their own tokens, as for Korean and English.
    let segmenter = segmenter(Language::Thai, "thai.model");
    assert_segment(
        &segmenter,
        &[
            (
                "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น",
                &["วัน", "นี้", "อากาศ", "ดี", "มาก", " ", "ฉัน", "จะ", "ไป", "เดิน", "เล่น"],
            ),
            (
                "กรุงเทพฯ เป็นเมืองหลวงของประเทศไทย",
                &["กรุงเทพ", "ฯ", " ", "เป็น", "เมือง", "หลวง", "ของ", "ประเทศ", "ไทย"],
            ),
            ("เด็กๆ เล่นกันอยู่ในสนาม", &["เด็ก", "ๆ", " ", "เล่น", "กัน", "อยู่", "ใน", "สนาม"]),
            (
                "ราคา 1,000 บาท หรือ ๑๐๐๐ บาท",
                &["ราคา", " ", "1,000", " ", "บาท", " ", "หรือ", " ", "๑๐๐๐", " ", "บาท"],
            ),
            // Edge case: a single character.
            ("ก", &["ก"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_classical_chinese() {
    // Pins the current output of classical_chinese.model (issue #334),
    // trained on UD Classical_Chinese-Kyoto, whose text is unpunctuated.
    let segmenter = segmenter(Language::ClassicalChinese, "classical_chinese.model");
    assert_segment(
        &segmenter,
        &[
            ("學而時習之不亦說乎", &["學", "而", "時", "習", "之", "不", "亦", "說", "乎"]),
            ("子曰君子不器", &["子", "曰", "君子", "不", "器"]),
            (
                "天下皆知美之爲美斯惡已",
                &["天", "下", "皆", "知", "美", "之", "爲", "美", "斯", "惡", "已"],
            ),
            ("夏禹名曰文命", &["夏", "禹", "名", "曰", "文", "命"]),
            // Punctuated input: each punctuation mark is a word.
            (
                "子曰：「學而不思則罔。」",
                &["子", "曰", "：", "「", "學", "而", "不", "思", "則", "罔", "。", "」"],
            ),
            // Edge case: a single character.
            ("仁", &["仁"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_cantonese() {
    // Pins the current output of cantonese.model (issue #382), trained on
    // UD Cantonese-HK and UD Chinese-GSD.
    let segmenter = segmenter(Language::Cantonese, "cantonese.model");
    assert_segment(
        &segmenter,
        &[
            ("我哋今日去飲茶。", &["我哋", "今日", "去", "飲茶", "。"]),
            ("佢唔係我嘅朋友。", &["佢", "唔", "係", "我", "嘅", "朋友", "。"]),
            ("你食咗飯未呀？", &["你", "食", "咗", "飯", "未", "呀", "？"]),
            // A function word in CJK Extension A (㗎).
            ("呢個係咪你㗎？", &["呢個", "係咪", "你", "㗎", "？"]),
            ("立法會今日討論房屋問題。", &["立法會", "今日", "討論", "房屋", "問題", "。"]),
            // Edge case: a single character.
            ("嘅", &["嘅"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_vietnamese() {
    // Pins the current output of vietnamese.model (issue #333), trained on
    // UD Vietnamese-VTB. A space between the syllables of a word stays
    // inside the word; a space between two words is a token of its own,
    // and so is every space at the edge of the sentence or in a run.
    let segmenter = segmenter(Language::Vietnamese, "vietnamese.model");
    assert_segment(
        &segmenter,
        &[
            ("Hôm nay trời đẹp quá.", &["Hôm nay", " ", "trời", " ", "đẹp", " ", "quá", "."]),
            (
                "Tôi là sinh viên trường Đại học Bách khoa Hà Nội.",
                &[
                    "Tôi",
                    " ",
                    "là",
                    " ",
                    "sinh viên",
                    " ",
                    "trường",
                    " ",
                    "Đại học",
                    " ",
                    "Bách khoa",
                    " ",
                    "Hà Nội",
                    ".",
                ],
            ),
            (
                "Ngày 2 tháng 9 năm 1945, Việt Nam tuyên bố độc lập.",
                &[
                    "Ngày",
                    " ",
                    "2",
                    " ",
                    "tháng",
                    " ",
                    "9",
                    " ",
                    "năm",
                    " ",
                    "1945",
                    ",",
                    " ",
                    "Việt Nam",
                    " ",
                    "tuyên bố",
                    " ",
                    "độc lập",
                    ".",
                ],
            ),
            (
                "Thành phố Hồ Chí Minh có khoảng 9 triệu dân.",
                &[
                    "Thành phố",
                    " ",
                    "Hồ Chí Minh",
                    " ",
                    "có",
                    " ",
                    "khoảng",
                    " ",
                    "9",
                    " ",
                    "triệu",
                    " ",
                    "dân",
                    ".",
                ],
            ),
            // Edge case: spaces at both ends and a run of two.
            (" Hà  Nội ", &[" ", "Hà", " ", " ", "Nội", " "]),
            // Edge case: a single syllable.
            ("ừ", &["ừ"]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "Gọi mẹ là Me. Còn các nhà khác thì không.",
                &[
                    "Gọi", " ", "mẹ", " ", "là", " ", "Me", ".", " ", "Còn", " ", "các", " ",
                    "nhà", " ", "khác", " ", "thì", " ", "không", ".",
                ],
            ),
            // A title keeps its period, a word that ends like one does not
            // (issue #501).
            (
                "ThS. Nam gặp GS. Lan ở nhà. Họ xem TV. Cô ấy đi ngủ.",
                &[
                    "ThS.", " ", "Nam", " ", "gặp", " ", "GS.", " ", "Lan", " ", "ở", " ", "nhà",
                    ".", " ", "Họ", " ", "xem", " ", "TV", ".", " ", "Cô", " ", "ấy", " ", "đi",
                    " ", "ngủ", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

// ---------------------------------------------------------------------------
// Two-stage segmentation + POS tagging (issue #147)
//
// Stage 1 segments with a binary boundary classifier, then stage 2 tags
// each word through the candidate-tag lexicon (skipping the classifier
// entirely for single-candidate and dominance-dominant surfaces).
//
// These are snapshots of current behavior, not of correct behavior. The
// snapshots are not a target to converge on; when a model is retrained,
// re-derive them from its actual output.
// ---------------------------------------------------------------------------

#[test]
fn golden_segment_lao() {
    // Pins the current output of lao.model (issue #388), trained on
    // HVULao_NLP. Spaces between phrases come back as their own tokens, as
    // for Thai.
    let segmenter = segmenter(Language::Lao, "lao.model");
    assert_segment(
        &segmenter,
        &[
            ("ພວກເຮົາໄປໂຮງຮຽນ", &["ພວກເຮົາ", "ໄປ", "ໂຮງຮຽນ"]),
            (
                "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ",
                &["ມື້ນີ້", "ອາກາດ", "ດີ", "ຫຼາຍ", " ", "ຂ້ອຍ", "ຈະ", "ໄປ", "ຫຼິ້ນ"],
            ),
            (
                "ວຽງຈັນ ເປັນນະຄອນຫຼວງຂອງປະເທດລາວ",
                &["ວຽງຈັນ", " ", "ເປັນ", "ນະຄອນຫຼວງ", "ຂອງ", "ປະເທດ", "ລາວ"],
            ),
            // Ko la (ໆ) stays on its word.
            ("ເດັກໆ ຫຼິ້ນກັນຢູ່ໃນສະໜາມ", &["ເດັກໆ", " ", "ຫຼິ້ນກັນ", "ຢູ່", "ໃນ", "ສະໜາມ"]),
            // ASCII and Lao digits.
            (
                "ລາຄາ 1,000 ກີບ ຫຼື ໑໐໐໐ ກີບ",
                &["ລາຄາ", " ", "1,000", " ", "ກີບ", " ", "ຫຼື", " ", "໑໐໐໐", " ", "ກີບ"],
            ),
            // The two spellings of the vowel am: U+0EB3, and U+0ECD U+0EB2.
            ("ກຳລັງ ແລະ ກໍາລັງ", &["ກຳລັງ", " ", "ແລະ", " ", "ກໍາລັງ"]),
            // A name in Latin letters is cut at its spaces, and a word in
            // Latin letters stays whole (issue #598).
            ("ຂ້ອຍມັກ Michael Jackson", &["ຂ້ອຍ", "ມັກ", " ", "Michael", " ", "Jackson"]),
            ("ຂ້ອຍມັກ Michael J. Fox", &["ຂ້ອຍ", "ມັກ", " ", "Michael", " ", "J.", " ", "Fox"]),
            ("ຂ້ອຍໃຊ້ JavaScript", &["ຂ້ອຍ", "ໃຊ້", " ", "JavaScript"]),
            (
                "ຂ້ອຍໃຊ້ Windows10 ແລະ MP3",
                &["ຂ້ອຍ", "ໃຊ້", " ", "Windows10", " ", "ແລະ", " ", "MP3"],
            ),
            ("ລັດຖະບານ U.S. ປະກາດ", &["ລັດຖະບານ", " ", "U.S.", " ", "ປະກາດ"]),
            // A word in Lao letters can have a space inside.
            ("ສຳ ລັບ ພວກເຮົາ", &["ສຳ ລັບ", " ", "ພວກເຮົາ"]),
            // Edge case: a single character.
            ("ກ", &["ກ"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_french() {
    // Pins the current output of french.model (issue #437), trained on UD
    // French-GSD, ParisStories and Rhapsodie with half the sentences
    // rewritten in a typeset style. Spaces, including U+00A0 and U+202F,
    // come back as their own tokens, as for English.
    let segmenter = segmenter(Language::French, "french.model");
    assert_segment(
        &segmenter,
        &[
            // `au` (`à` + `le`) stays whole, as in the corpus.
            (
                "Je suis allé au marché.",
                &["Je", " ", "suis", " ", "allé", " ", "au", " ", "marché", "."],
            ),
            // Elision with U+2019 and with U+0027.
            (
                "L’école est fermée aujourd’hui.",
                &["L’", "école", " ", "est", " ", "fermée", " ", "aujourd’hui", "."],
            ),
            (
                "L'école est fermée aujourd'hui.",
                &["L'", "école", " ", "est", " ", "fermée", " ", "aujourd'hui", "."],
            ),
            // Typeset: U+00A0 before the colon and inside the guillemets,
            // U+202F before the exclamation mark.
            (
                "Il a dit\u{00A0}:\u{00A0}«\u{00A0}Bonjour\u{202F}!\u{00A0}»",
                &[
                    "Il", " ", "a", " ", "dit", "\u{00A0}", ":", "\u{00A0}", "«", "\u{00A0}",
                    "Bonjour", "\u{202F}", "!", "\u{00A0}", "»",
                ],
            ),
            // Tight, with no space around the punctuation.
            (
                "Il a dit: «Bonjour!»",
                &["Il", " ", "a", " ", "dit", ":", " ", "«", "Bonjour", "!", "»"],
            ),
            // U+202F between the digit groups and before the percent sign.
            (
                "Il coûte 1\u{202F}000 euros, soit 25\u{202F}% de plus.",
                &[
                    "Il",
                    " ",
                    "coûte",
                    " ",
                    "1\u{202F}000",
                    " ",
                    "euros",
                    ",",
                    " ",
                    "soit",
                    " ",
                    "25",
                    "\u{202F}",
                    "%",
                    " ",
                    "de",
                    " ",
                    "plus",
                    ".",
                ],
            ),
            // Inversion: the hyphen starts the pronoun.
            (
                "Est-ce que tu viens ? demanda-t-il.",
                &[
                    "Est", "-ce", " ", "que", " ", "tu", " ", "viens", " ", "?", " ", "demanda",
                    "-t-il", ".",
                ],
            ),
            // Edge case: single word (whole sentence is one token).
            ("mot", &["mot"]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            // `M.` keeps its period.
            (
                "M. Dupont n'est pas venu. Je ne le vois plus. Il pleut.",
                &[
                    "M.", " ", "Dupont", " ", "n'", "est", " ", "pas", " ", "venu", ".", " ", "Je",
                    " ", "ne", " ", "le", " ", "vois", " ", "plus", ".", " ", "Il", " ", "pleut",
                    ".",
                ],
            ),
            // Titles keep their period (issue #501).
            (
                "Mme. Roux est là. Elle a vu le Dr. Petit hier.",
                &[
                    "Mme.", " ", "Roux", " ", "est", " ", "là", ".", " ", "Elle", " ", "a", " ",
                    "vu", " ", "le", " ", "Dr.", " ", "Petit", " ", "hier", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_classical_tibetan() {
    // Pins the current output of classical_tibetan.model (issue #416),
    // trained on the four texts of Tibetan in Digital Communication. The
    // tsheg stays with the syllable before it.
    let segmenter = segmenter(Language::ClassicalTibetan, "classical_tibetan.model");
    assert_segment(
        &segmenter,
        &[
            // A particle written without a tsheg before it is a word (`འི་`).
            (
                "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།",
                &["འདི་", "སྐད་", "བདག་", "གིས་", "ཐོས་པ", "འི་", "དུས་", "གཅིག་", "ན", "།"],
            ),
            // Two shads with a space between them.
            (
                "སངས་རྒྱས་དང་བྱང་ཆུབ་སེམས་དཔའ་ཐམས་ཅད་ལ་ཕྱག་འཚལ་ལོ། །",
                &[
                    "སངས་རྒྱས་",
                    "དང་",
                    "བྱང་ཆུབ་སེམས་དཔའ་",
                    "ཐམས་ཅད་",
                    "ལ་",
                    "ཕྱག་",
                    "འཚལ་",
                    "ལོ",
                    "།",
                    " ",
                    "།",
                ],
            ),
            // Edge case: one syllable.
            ("ང་", &["ང་"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_spanish() {
    // Pins the current output of spanish.model (issue #474), trained on UD
    // Spanish-AnCora and GSD with half the sentences rewritten in a typeset
    // style. Spaces, including U+00A0 and U+202F, come back as their own
    // tokens, as for French.
    let segmenter = segmenter(Language::Spanish, "spanish.model");
    assert_segment(
        &segmenter,
        &[
            // A pronoun written together with its verb is cut off.
            (
                "Voy a comprarlo mañana.",
                &["Voy", " ", "a", " ", "comprar", "lo", " ", "mañana", "."],
            ),
            // Also where the verb has an accent that it lacks alone; `al` and
            // `del` stay whole, as in the corpus.
            (
                "El niño está situándose al lado del árbol.",
                &[
                    "El",
                    " ",
                    "niño",
                    " ",
                    "está",
                    " ",
                    "situándo",
                    "se",
                    " ",
                    "al",
                    " ",
                    "lado",
                    " ",
                    "del",
                    " ",
                    "árbol",
                    ".",
                ],
            ),
            // Two pronouns.
            (
                "Quiere decírselo a su madre.",
                &["Quiere", " ", "decír", "se", "lo", " ", "a", " ", "su", " ", "madre", "."],
            ),
            // Inverted marks and guillemets.
            (
                "«¿Vienes?», preguntó Ana.",
                &["«", "¿", "Vienes", "?", "»", ",", " ", "preguntó", " ", "Ana", "."],
            ),
            // The raya of a dialogue.
            (
                "—¡Claro que sí! —respondió él.",
                &[
                    "—",
                    "¡",
                    "Claro",
                    " ",
                    "que",
                    " ",
                    "sí",
                    "!",
                    " ",
                    "—",
                    "respondió",
                    " ",
                    "él",
                    ".",
                ],
            ),
            // U+00A0 before the percent sign, U+202F between digit groups.
            (
                "El 40\u{00A0}% de los 10\u{202F}000 vecinos votó en 2010.",
                &[
                    "El",
                    " ",
                    "40",
                    "\u{00A0}",
                    "%",
                    " ",
                    "de",
                    " ",
                    "los",
                    " ",
                    "10\u{202F}000",
                    " ",
                    "vecinos",
                    " ",
                    "votó",
                    " ",
                    "en",
                    " ",
                    "2010",
                    ".",
                ],
            ),
            // Edge case: single word (whole sentence is one token).
            ("palabra", &["palabra"]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            // `Sr.` keeps its period.
            (
                "Vino con Rita. El Sr. López no quiso ninguna. Llueve.",
                &[
                    "Vino", " ", "con", " ", "Rita", ".", " ", "El", " ", "Sr.", " ", "López", " ",
                    "no", " ", "quiso", " ", "ninguna", ".", " ", "Llueve", ".",
                ],
            ),
            // A title keeps its period, a word that ends like one does not
            // (issue #501).
            (
                "Dr. Ruiz vino ayer. La Sra. López y la Dra. Gil salieron.",
                &[
                    "Dr.", " ", "Ruiz", " ", "vino", " ", "ayer", ".", " ", "La", " ", "Sra.", " ",
                    "López", " ", "y", " ", "la", " ", "Dra.", " ", "Gil", " ", "salieron", ".",
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Ayer llegaron a Gex. Después vino el Dr. Ruiz.",
                &[
                    "Ayer", " ", "llegaron", " ", "a", " ", "Gex", ".", " ", "Después", " ",
                    "vino", " ", "el", " ", "Dr.", " ", "Ruiz", ".",
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Vive en la Av. Libertador.",
                &["Vive", " ", "en", " ", "la", " ", "Av.", " ", "Libertador", "."],
            ),
            (
                "El disco Vol. 2 salió ayer.",
                &["El", " ", "disco", " ", "Vol.", " ", "2", " ", "salió", " ", "ayer", "."],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_portuguese() {
    // Pins the current output of portuguese.model (issue #465), trained on
    // UD Portuguese-Bosque (the Folha sentences), Porttinari, PetroGold,
    // PortJur, DANTEStocks and Alienista. Spaces come back as their own
    // tokens, as for French.
    let segmenter = segmenter(Language::Portuguese, "portuguese.model");
    assert_segment(
        &segmenter,
        &[
            // A pronoun after a hyphen is cut off with the hyphen.
            (
                "Ela tornou-se médica em 2010.",
                &["Ela", " ", "tornou", "-se", " ", "médica", " ", "em", " ", "2010", "."],
            ),
            // Also where the verb loses its last letter (`comprar`); `ao` is cut
            // into `a` and `o`, which spell it.
            (
                "Vou ao mercado comprá-lo amanhã.",
                &["Vou", " ", "a", "o", " ", "mercado", " ", "comprá", "-lo", " ", "amanhã", "."],
            ),
            // `na` and `à` stay whole, and so does a word with a hyphen that is
            // not a pronoun's.
            (
                "Disse-lhe a verdade na sexta-feira à noite.",
                &[
                    "Disse",
                    "-lhe",
                    " ",
                    "a",
                    " ",
                    "verdade",
                    " ",
                    "na",
                    " ",
                    "sexta-feira",
                    " ",
                    "à",
                    " ",
                    "noite",
                    ".",
                ],
            ),
            // A verb with the pronoun inside stays whole, as in the corpus.
            ("Far-se-á uma reunião.", &["Far-se-á", " ", "uma", " ", "reunião", "."]),
            // Letters with diacritics inside the words.
            (
                "A situação do médico é difícil.",
                &["A", " ", "situação", " ", "do", " ", "médico", " ", "é", " ", "difícil", "."],
            ),
            // A compound with a hyphen, and a title in lowercase.
            (
                "O dr. Lima abriu o eixo norte-sul.",
                &[
                    "O",
                    " ",
                    "dr.",
                    " ",
                    "Lima",
                    " ",
                    "abriu",
                    " ",
                    "o",
                    " ",
                    "eixo",
                    " ",
                    "norte-sul",
                    ".",
                ],
            ),
            // Guillemets.
            (
                "«Vens?», perguntou a Ana.",
                &["«", "Vens", "?", "»", ",", " ", "perguntou", " ", "a", " ", "Ana", "."],
            ),
            // An ordinal, a percent sign and an amount of money.
            (
                "O 1º artigo prevê 40 % dos R$ 10.000,00.",
                &[
                    "O",
                    " ",
                    "1º",
                    " ",
                    "artigo",
                    " ",
                    "prevê",
                    " ",
                    "40",
                    " ",
                    "%",
                    " ",
                    "dos",
                    " ",
                    "R$",
                    " ",
                    "10.000,00",
                    ".",
                ],
            ),
            // Sentences inside a line: each keeps its final period apart.
            // `Sr.` keeps its period.
            (
                "O Sr. Silva chegou. Ele trouxe os livros.",
                &[
                    "O", " ", "Sr.", " ", "Silva", " ", "chegou", ".", " ", "Ele", " ", "trouxe",
                    " ", "os", " ", "livros", ".",
                ],
            ),
            // The same after a pronoun, and with another title.
            (
                "Os alunos sentaram-se. A aula do Dr. Costa começou.",
                &[
                    "Os", " ", "alunos", " ", "sentaram", "-se", ".", " ", "A", " ", "aula", " ",
                    "do", " ", "Dr.", " ", "Costa", " ", "começou", ".",
                ],
            ),
            // Edge case: single word (whole sentence is one token).
            ("palavra", &["palavra"]),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Ontem vimos Li. Depois chegou o Dr. Costa.",
                &[
                    "Ontem", " ", "vimos", " ", "Li", ".", " ", "Depois", " ", "chegou", " ", "o",
                    " ", "Dr.", " ", "Costa", ".",
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Falou com o Mr. Smith.",
                &["Falou", " ", "com", " ", "o", " ", "Mr.", " ", "Smith", "."],
            ),
            (
                "Trabalha na Smith Co. de Boston.",
                &["Trabalha", " ", "na", " ", "Smith", " ", "Co.", " ", "de", " ", "Boston", "."],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_russian() {
    // Pins the current output of russian.model (issue #467), trained on UD
    // Russian-GSD and -Taiga. Spaces come back as their own tokens, as for
    // French.
    let segmenter = segmenter(Language::Russian, "russian.model");
    assert_segment(
        &segmenter,
        &[
            // A name, a year and a sentence end.
            (
                "Он родился в 1990 году в Москве.",
                &[
                    "Он",
                    " ",
                    "родился",
                    " ",
                    "в",
                    " ",
                    "1990",
                    " ",
                    "году",
                    " ",
                    "в",
                    " ",
                    "Москве",
                    ".",
                ],
            ),
            // Words with a hyphen stay whole.
            (
                "Кто-то пришёл из-за угла.",
                &["Кто-то", " ", "пришёл", " ", "из-за", " ", "угла", "."],
            ),
            // Guillemets, and a dash after a no-break space.
            (
                "«Да»,\u{00A0}— сказал он.",
                &["«", "Да", "»", ",", "\u{00A0}", "—", " ", "сказал", " ", "он", "."],
            ),
            // Abbreviations of an address keep their periods.
            (
                "Он живёт на ул. Ленина, д. 5, кв. 12.",
                &[
                    "Он",
                    " ",
                    "живёт",
                    " ",
                    "на",
                    " ",
                    "ул.",
                    " ",
                    "Ленина",
                    ",",
                    " ",
                    "д.",
                    " ",
                    "5",
                    ",",
                    " ",
                    "кв.",
                    " ",
                    "12",
                    ".",
                ],
            ),
            // A title before a name, and two sentences.
            (
                "Пришёл проф. Иванов. Она ушла.",
                &["Пришёл", " ", "проф.", " ", "Иванов", ".", " ", "Она", " ", "ушла", "."],
            ),
            // Initials, and an abbreviation at the end of the sentence.
            (
                "А. С. Пушкин родился в Москве в 1799 г.",
                &[
                    "А.",
                    " ",
                    "С.",
                    " ",
                    "Пушкин",
                    " ",
                    "родился",
                    " ",
                    "в",
                    " ",
                    "Москве",
                    " ",
                    "в",
                    " ",
                    "1799",
                    " ",
                    "г.",
                ],
            ),
            // A decimal comma, `т. д.` written together, and an amount.
            (
                "Рост 1,5 м, вес и т.д. стоит 100 руб. за штуку.",
                &[
                    "Рост",
                    " ",
                    "1,5",
                    " ",
                    "м",
                    ",",
                    " ",
                    "вес",
                    " ",
                    "и",
                    " ",
                    "т.",
                    "д.",
                    " ",
                    "стоит",
                    " ",
                    "100",
                    " ",
                    "руб.",
                    " ",
                    "за",
                    " ",
                    "штуку",
                    ".",
                ],
            ),
            // The period of `стр.` is cut (see the documentation).
            (
                "На стр. 5 есть карта.",
                &["На", " ", "стр", ".", " ", "5", " ", "есть", " ", "карта", "."],
            ),
            // Latin letters and the numero sign.
            (
                "Компания Google купила № 7.",
                &["Компания", " ", "Google", " ", "купила", " ", "№", " ", "7", "."],
            ),
            // An ellipsis and a question.
            (
                "Он ничего не сказал... Почему?",
                &["Он", " ", "ничего", " ", "не", " ", "сказал", "...", " ", "Почему", "?"],
            ),
            // Abbreviations of one letter, of places, after a word.
            (
                "Они были на о. Валаам и на р. Волга.",
                &[
                    "Они",
                    " ",
                    "были",
                    " ",
                    "на",
                    " ",
                    "о.",
                    " ",
                    "Валаам",
                    " ",
                    "и",
                    " ",
                    "на",
                    " ",
                    "р.",
                    " ",
                    "Волга",
                    ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_german() {
    // Pins the current output of german.model (issue #439), trained on UD
    // German-GSD. Spaces come back as their own tokens, as for
    // French.
    let segmenter = segmenter(Language::German, "german.model");
    assert_segment(
        &segmenter,
        &[
            // An ordinal, a year and a sentence end.
            (
                "Sie kam am 3. Mai 1990 nach Köln.",
                &[
                    "Sie", " ", "kam", " ", "am", " ", "3.", " ", "Mai", " ", "1990", " ", "nach",
                    " ", "Köln", ".",
                ],
            ),
            // The parts of a compound, and one with a part left out.
            (
                "Der US-Präsident lobte die Nord- und Ostseeküste.",
                &[
                    "Der",
                    " ",
                    "US",
                    "-",
                    "Präsident",
                    " ",
                    "lobte",
                    " ",
                    "die",
                    " ",
                    "Nord",
                    "-",
                    " ",
                    "und",
                    " ",
                    "Ostseeküste",
                    ".",
                ],
            ),
            // Quotation marks and a dash.
            (
                "„Ja“, sagte sie – und ging.",
                &[
                    "„", "Ja", "“", ",", " ", "sagte", " ", "sie", " ", "–", " ", "und", " ",
                    "ging", ".",
                ],
            ),
            // Abbreviations, two of them of two words.
            (
                "Sie nahm z. B. Öl bzw. Butter, d. h. ca. 50 g Fett.",
                &[
                    "Sie", " ", "nahm", " ", "z.", " ", "B.", " ", "Öl", " ", "bzw.", " ",
                    "Butter", ",", " ", "d.", " ", "h.", " ", "ca.", " ", "50", " ", "g", " ",
                    "Fett", ".",
                ],
            ),
            // The same with a no-break space.
            (
                "Sie nahm z.\u{00A0}B. Öl.",
                &["Sie", " ", "nahm", " ", "z.", "\u{00A0}", "B.", " ", "Öl", "."],
            ),
            // A century, a title and a ruler.
            (
                "Im 19. Jahrhundert kam Dr. Müller zu Friedrich II. nach Preußen.",
                &[
                    "Im",
                    " ",
                    "19.",
                    " ",
                    "Jahrhundert",
                    " ",
                    "kam",
                    " ",
                    "Dr.",
                    " ",
                    "Müller",
                    " ",
                    "zu",
                    " ",
                    "Friedrich",
                    " ",
                    "II.",
                    " ",
                    "nach",
                    " ",
                    "Preußen",
                    ".",
                ],
            ),
            // Two sentences, the first of which ends with a number.
            (
                "Er kam im Jahr 1990. Dann ging er.",
                &[
                    "Er", " ", "kam", " ", "im", " ", "Jahr", " ", "1990", ".", " ", "Dann", " ",
                    "ging", " ", "er", ".",
                ],
            ),
            // Amounts.
            (
                "Es kostet 1.200,50 € oder 5 % mehr.",
                &[
                    "Es", " ", "kostet", " ", "1.200,50", " ", "€", " ", "oder", " ", "5", " ",
                    "%", " ", "mehr", ".",
                ],
            ),
            // The period of `Art.` is cut (see the documentation).
            (
                "Laut Art. 5 ist das verboten.",
                &["Laut", " ", "Art", ".", " ", "5", " ", "ist", " ", "das", " ", "verboten", "."],
            ),
            // A range of years and a name with hyphens.
            (
                "Von 1990–1995 lebte sie in der Karl-Marx-Straße.",
                &[
                    "Von",
                    " ",
                    "1990–1995",
                    " ",
                    "lebte",
                    " ",
                    "sie",
                    " ",
                    "in",
                    " ",
                    "der",
                    " ",
                    "Karl",
                    "-",
                    "Marx",
                    "-",
                    "Straße",
                    ".",
                ],
            ),
            // An apostrophe, an ellipsis and a question.
            (
                "Wie geht's dir... Gut?",
                &["Wie", " ", "geht", "'s", " ", "dir", "...", " ", "Gut", "?"],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Er sah Jo. Dann kam Dr. Kohl.",
                &[
                    "Er", " ", "sah", " ", "Jo", ".", " ", "Dann", " ", "kam", " ", "Dr.", " ",
                    "Kohl", ".",
                ],
            ),
            // After a year, `n.` was cut by half of the POS models of eight seeds
            // (issue #536).
            (
                "Er starb um 150 n. Chr. in Rom.",
                &[
                    "Er", " ", "starb", " ", "um", " ", "150", " ", "n.", " ", "Chr.", " ", "in",
                    " ", "Rom", ".",
                ],
            ),
            // Models cut these before they were among the abbreviations (issue #536).
            (
                "Hier spielt Köln vs. Bonn.",
                &["Hier", " ", "spielt", " ", "Köln", " ", "vs.", " ", "Bonn", "."],
            ),
            (
                "Heute kam die Fa. Meier.",
                &["Heute", " ", "kam", " ", "die", " ", "Fa.", " ", "Meier", "."],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_persian() {
    // Pins the current output of persian.model (issue #463), trained on UD
    // Persian-PerDT. Spaces come back as their own tokens, as for
    // French.
    let segmenter = segmenter(Language::Persian, "persian.model");
    assert_segment(
        &segmenter,
        &[
            // Attached pronouns: one after a word, and one after a non-joiner.
            (
                "کتابش را در خانه\u{200C}اش گذاشت.",
                &["کتاب", "ش", " ", "را", " ", "در", " ", "خانه\u{200C}", "اش", " ", "گذاشت", "."],
            ),
            // Attached copulas, with the marks of a question.
            (
                "این چیست؟ کتابم کجاست؟",
                &["این", " ", "چی", "ست", "؟", " ", "کتاب", "م", " ", "کجا", "ست", "؟"],
            ),
            // Words that end like an attached pronoun.
            (
                "دانش و ویرایش با گرایش او فرق دارد.",
                &[
                    "دانش",
                    " ",
                    "و",
                    " ",
                    "ویرایش",
                    " ",
                    "با",
                    " ",
                    "گرایش",
                    " ",
                    "او",
                    " ",
                    "فرق",
                    " ",
                    "دارد",
                    ".",
                ],
            ),
            // Verbs and a plural with a non-joiner.
            (
                "بچه\u{200C}ها می\u{200C}خواهند به مدرسه بروند.",
                &[
                    "بچه\u{200C}ها",
                    " ",
                    "می\u{200C}خواهند",
                    " ",
                    "به",
                    " ",
                    "مدرسه",
                    " ",
                    "بروند",
                    ".",
                ],
            ),
            // Quotation marks, a comma and a semicolon.
            (
                "«بله»، او گفت؛ و رفت.",
                &["«", "بله", "»", "،", " ", "او", " ", "گفت", "؛", " ", "و", " ", "رفت", "."],
            ),
            // The digits, a decimal and a thousands separator, and a percent sign.
            (
                "قیمت آن ۱۲٫۵٪ بیشتر از ۱٬۰۰۰ ریال است.",
                &[
                    "قیمت",
                    " ",
                    "آن",
                    " ",
                    "۱۲٫۵",
                    "٪",
                    " ",
                    "بیشتر",
                    " ",
                    "از",
                    " ",
                    "۱٬۰۰۰",
                    " ",
                    "ریال",
                    " ",
                    "است",
                    ".",
                ],
            ),
            // The Arabic letters for yeh and kaf.
            (
                "كتابش را علي به من داد.",
                &["كتاب", "ش", " ", "را", " ", "علي", " ", "به", " ", "من", " ", "داد", "."],
            ),
            ("اين كيست؟", &["اين", " ", "كي", "ست", "؟"]),
            // Two sentences.
            (
                "چه شد؟ نمی\u{200C}دانم. او رفت.",
                &["چه", " ", "شد", "؟", " ", "نمی\u{200C}دانم", ".", " ", "او", " ", "رفت", "."],
            ),
            // Latin words and digits.
            (
                "شرکت Google در 2024 بزرگ\u{200C}تر شد.",
                &[
                    "شرکت",
                    " ",
                    "Google",
                    " ",
                    "در",
                    " ",
                    "2024",
                    " ",
                    "بزرگ\u{200C}تر",
                    " ",
                    "شد",
                    ".",
                ],
            ),
            // An abbreviation, cut at its periods (see the documentation).
            (
                "در سال ۵۵۰ پ. م. زندگی می\u{200C}کرد.",
                &[
                    "در",
                    " ",
                    "سال",
                    " ",
                    "۵۵۰",
                    " ",
                    "پ",
                    ".",
                    " ",
                    "م",
                    ".",
                    " ",
                    "زندگی",
                    " ",
                    "می\u{200C}کرد",
                    ".",
                ],
            ),
            // A verb written with a space.
            ("او کتاب می خواند.", &["او", " ", "کتاب", " ", "می", " ", "خواند", "."]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_indonesian() {
    // Pins the current output of indonesian.model (issue #444), trained on UD
    // Indonesian-GSD, UD Indonesian-CSUI and the news of UD Indonesian-PUD.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Indonesian, "indonesian.model");
    assert_segment(
        &segmenter,
        &[
            // Attached pronouns and particles.
            (
                "Rumahnya besar, tetapi apakah itu rumahmu?",
                &[
                    "Rumah", "nya", " ", "besar", ",", " ", "tetapi", " ", "apa", "kah", " ",
                    "itu", " ", "rumah", "mu", "?",
                ],
            ),
            // Words that end like them.
            (
                "Mereka bertanya kepada sekolah itu.",
                &["Mereka", " ", "bertanya", " ", "kepada", " ", "sekolah", " ", "itu", "."],
            ),
            // Repeated words, one with a pronoun.
            (
                "Anak-anak membaca buku-bukunya.",
                &["Anak-anak", " ", "membaca", " ", "buku-buku", "nya", "."],
            ),
            // A title, initials and a date.
            (
                "Dr. Sutomo dan B.J. Habibie datang pada 3 Mei 1990.",
                &[
                    "Dr.", " ", "Sutomo", " ", "dan", " ", "B.J.", " ", "Habibie", " ", "datang",
                    " ", "pada", " ", "3", " ", "Mei", " ", "1990", ".",
                ],
            ),
            // Two sentences, the first of which ends with a word and a pronoun.
            (
                "Dia menjual rumahnya. Lalu dia pergi.",
                &[
                    "Dia", " ", "menjual", " ", "rumah", "nya", ".", " ", "Lalu", " ", "dia", " ",
                    "pergi", ".",
                ],
            ),
            // A decimal, a percent sign, a thousands separator and a range of years.
            (
                "Harga naik 7,3% menjadi Rp1.500 pada 2008-2012.",
                &[
                    "Harga", " ", "naik", " ", "7,3", "%", " ", "menjadi", " ", "Rp", "1.500", " ",
                    "pada", " ", "2008", "-", "2012", ".",
                ],
            ),
            // Quotation marks.
            (
                "“Baiklah,” kata ibuku.",
                &["“", "Baik", "lah", ",", "”", " ", "kata", " ", "ibuku", "."],
            ),
            // A pronoun before a verb is cut off some verbs only (see the documentation).
            (
                "Kulihat dia, lalu kukatakan itu.",
                &["Kulihat", " ", "dia", ",", " ", "lalu", " ", "ku", "katakan", " ", "itu", "."],
            ),
            // An abbreviation, cut at its period (see the documentation).
            (
                "Beras, gula, dll. dijual di pasar.",
                &[
                    "Beras", ",", " ", "gula", ",", " ", "dll", ".", " ", "dijual", " ", "di", " ",
                    "pasar", ".",
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Dia bertemu Ha. Lalu Dr. Budi datang.",
                &[
                    "Dia", " ", "bertemu", " ", "Ha", ".", " ", "Lalu", " ", "Dr.", " ", "Budi",
                    " ", "datang", ".",
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Menurut Bp. Hasan, itu benar.",
                &["Menurut", " ", "Bp.", " ", "Hasan", ",", " ", "itu", " ", "benar", "."],
            ),
            (
                "Ada Pemda Tk. II di sana.",
                &["Ada", " ", "Pemda", " ", "Tk.", " ", "II", " ", "di", " ", "sana", "."],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_hebrew() {
    // Pins the current output of hebrew.model (issue #442), trained on UD
    // Hebrew-IAHLTwiki and UD Hebrew-IAHLTknesset.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Hebrew, "hebrew.model");
    assert_segment(
        &segmenter,
        &[
            // The article and a preposition, written together with the next word.
            (
                "הילדים הלכו לבית הספר.",
                &["ה", "ילדים", " ", "הלכו", " ", "ל", "בית", " ", "ה", "ספר", "."],
            ),
            // Two of them, a word that ends like one, and a pronoun after a preposition.
            (
                "וכשהגיע הביתה, אמר לה: \"שלום!\"",
                &[
                    "ו",
                    "כש",
                    "הגיע",
                    " ",
                    "הביתה",
                    ",",
                    " ",
                    "אמר",
                    " ",
                    "ל",
                    "ה",
                    ":",
                    " ",
                    "\"",
                    "שלום",
                    "!",
                    "\"",
                ],
            ),
            // A pronoun after a noun.
            (
                "הוא מכר את ביתו בשנת 2010.",
                &["הוא", " ", "מכר", " ", "את", " ", "בית", "ו", " ", "ב", "שנת", " ", "2010", "."],
            ),
            // A word that starts like one with a preposition, and one that the corpus does not have (see the documentation).
            (
                "לשון היא מילה, ומרעידת האדמה נפגעו רבים.",
                &[
                    "לשון",
                    " ",
                    "היא",
                    " ",
                    "מילה",
                    ",",
                    " ",
                    "ו",
                    "מרעידת",
                    " ",
                    "ה",
                    "אדמה",
                    " ",
                    "נפגעו",
                    " ",
                    "רבים",
                    ".",
                ],
            ),
            // An abbreviation with a quotation mark, and with a gershayim.
            (
                "צה\"ל, צה״ל ובצה\"ל.",
                &["צה\"ל", ",", " ", "צה״ל", " ", "ו", "ב", "צה\"ל", "."],
            ),
            // A name with an apostrophe, and a preposition before a number.
            (
                "ג'ון גר בניו יורק מ-1948 עד 1954.",
                &[
                    "ג'ון", " ", "גר", " ", "ב", "ניו", " ", "יורק", " ", "מ", "-", "1948", " ",
                    "עד", " ", "1954", ".",
                ],
            ),
            // A range of years.
            (
                "בשנים 1948–1954 גר בירושלים.",
                &["ב", "שנים", " ", "1948", "–", "1954", " ", "גר", " ", "ב", "ירושלים", "."],
            ),
            // Two sentences.
            (
                "הוא הלך הביתה. היא נשארה בעבודה.",
                &[
                    "הוא",
                    " ",
                    "הלך",
                    " ",
                    "הביתה",
                    ".",
                    " ",
                    "היא",
                    " ",
                    "נשארה",
                    " ",
                    "ב",
                    "עבודה",
                    ".",
                ],
            ),
            // A decimal, a percent sign and a thousands separator.
            (
                "המחיר עלה ב-7.3% ל-1,500 שקלים.",
                &[
                    "ה",
                    "מחיר",
                    " ",
                    "עלה",
                    " ",
                    "ב",
                    "-",
                    "7.3",
                    "%",
                    " ",
                    "ל",
                    "-",
                    "1,500",
                    " ",
                    "שקלים",
                    ".",
                ],
            ),
            // A maqaf.
            (
                "הבית־ספר נמצא בתל־אביב.",
                &["ה", "בית", "־", "ספר", " ", "נמצא", " ", "ב", "תל", "־", "אביב", "."],
            ),
            // Quotation marks around an abbreviation and around a word with an article.
            (
                "\"צה\"ל\" ו\"הארץ\" הם שמות.",
                &[
                    "\"", "צה\"ל", "\"", " ", "ו", "\"", "ה", "ארץ", "\"", " ", "הם", " ", "שמות",
                    ".",
                ],
            ),
            // The same letters as one word and as two (see the documentation).
            (
                "הוא אכל בשר. הבשר היה טעים.",
                &[
                    "הוא", " ", "אכל", " ", "ב", "שר", ".", " ", "ה", "בשר", " ", "היה", " ",
                    "טעים", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_turkish() {
    // Pins the current output of turkish.model (issue #476), trained on UD
    // Turkish-BOUN, Turkish-FrameNet, Turkish-Tourism and the news of
    // Turkish-PUD.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Turkish, "turkish.model");
    assert_segment(
        &segmenter,
        &[
            // A form of the copula after an adjective, and none after a verb.
            (
                "Dün evdeydim, hava güzeldi, kitap okuyordum.",
                &[
                    "Dün",
                    " ",
                    "evde",
                    "ydim",
                    ",",
                    " ",
                    "hava",
                    " ",
                    "güzel",
                    "di",
                    ",",
                    " ",
                    "kitap",
                    " ",
                    "okuyordum",
                    ".",
                ],
            ),
            // `ki` after a place, and the copula after `var` and `yok`.
            (
                "Bahçedeki çiçekler vardı, evdekiler yoktu.",
                &[
                    "Bahçede",
                    "ki",
                    " ",
                    "çiçekler",
                    " ",
                    "var",
                    "dı",
                    ",",
                    " ",
                    "evde",
                    "kiler",
                    " ",
                    "yok",
                    "tu",
                    ".",
                ],
            ),
            // Endings after an apostrophe, straight and curly.
            (
                "Ankara'da ve İzmir’de yaşadı.",
                &["Ankara'da", " ", "ve", " ", "İzmir’de", " ", "yaşadı", "."],
            ),
            // An ordinal, a Roman one and a year with an ending.
            (
                "II. Mehmed 1453'te, 1. Dünya Savaşı 1914'te.",
                &[
                    "II.", " ", "Mehmed", " ", "1453'te", ",", " ", "1.", " ", "Dünya", " ",
                    "Savaşı", " ", "1914'te", ".",
                ],
            ),
            // Titles and an initial.
            (
                "Prof. Dr. A. Kaya geldi.",
                &["Prof.", " ", "Dr.", " ", "A.", " ", "Kaya", " ", "geldi", "."],
            ),
            // Abbreviations, one of them in brackets.
            (
                "Elma, armut vb. meyveler, bkz. Ankara (d. 1923).",
                &[
                    "Elma", ",", " ", "armut", " ", "vb.", " ", "meyveler", ",", " ", "bkz.", " ",
                    "Ankara", " ", "(", "d.", " ", "1923", ")", ".",
                ],
            ),
            // Percent signs before the number, a decimal comma and a separator of thousands.
            (
                "Fiyatı %50, (%1,5) ya da 1.250 lira arttı.",
                &[
                    "Fiyatı", " ", "%50", ",", " ", "(", "%1,5", ")", " ", "ya", " ", "da", " ",
                    "1.250", " ", "lira", " ", "arttı", ".",
                ],
            ),
            // A time and a date.
            (
                "Toplantı 14:30'da, 14.08.1923'te başladı.",
                &["Toplantı", " ", "14:30'da", ",", " ", "14.08.1923'te", " ", "başladı", "."],
            ),
            // Two sentences, and a question word after a space.
            (
                "Eve geldi. Sen de geldin mi?",
                &["Eve", " ", "geldi", ".", " ", "Sen", " ", "de", " ", "geldin", " ", "mi", "?"],
            ),
            // The four letters i, and a circumflex.
            (
                "Işık, ILIK, İyi ve iyi; kâğıt.",
                &[
                    "Işık", ",", " ", "ILIK", ",", " ", "İyi", " ", "ve", " ", "iyi", ";", " ",
                    "kâğıt", ".",
                ],
            ),
            // Quotation marks and three periods.
            (
                "“Gel!” dedi, \"gelme...\" demedi.",
                &[
                    "“", "Gel", "!", "”", " ", "dedi", ",", " ", "\"", "gelme", "...", "\"", " ",
                    "demedi", ".",
                ],
            ),
            // A copula that the models do not cut off (see the documentation).
            ("Burası bir manastırdır.", &["Burası", " ", "bir", " ", "manastırdır", "."]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_romanian() {
    // Pins the current output of romanian.model (issue #466), trained on UD
    // Romanian-RRT, without three of its sources, and UD Romanian-SiMoNERo.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Romanian, "romanian.model");
    assert_segment(
        &segmenter,
        &[
            // A pronoun before an auxiliary, and one after a verb.
            (
                "Ana și-a luat cartea. Mi-a dat-o ieri.",
                &[
                    "Ana", " ", "și-", "a", " ", "luat", " ", "cartea", ".", " ", "Mi-", "a", " ",
                    "dat", "-o", " ", "ieri", ".",
                ],
            ),
            // The same pronoun at the start, and prepositions with a hyphen.
            (
                "Și-a găsit loc într-un tren, dintr-o dată.",
                &[
                    "Și-", "a", " ", "găsit", " ", "loc", " ", "într-", "un", " ", "tren", ",",
                    " ", "dintr-", "o", " ", "dată", ".",
                ],
            ),
            // Pronouns after a verb and after `să`.
            (
                "Am să-l văd mâine; dă-mi cartea, te rog!",
                &[
                    "Am", " ", "să", "-l", " ", "văd", " ", "mâine", ";", " ", "dă", "-mi", " ",
                    "cartea", ",", " ", "te", " ", "rog", "!",
                ],
            ),
            // The article after a foreign word, and compounds, which are one word.
            (
                "Site-ul are un e-mail; prim-ministrul are 1.250 de pagini.",
                &[
                    "Site",
                    "-ul",
                    " ",
                    "are",
                    " ",
                    "un",
                    " ",
                    "e-mail",
                    ";",
                    " ",
                    "prim-ministrul",
                    " ",
                    "are",
                    " ",
                    "1.250",
                    " ",
                    "de",
                    " ",
                    "pagini",
                    ".",
                ],
            ),
            // Ordinals, in Roman numerals and in digits.
            (
                "Carol al II-lea și a 3-a ediție, din secolul al 19-lea.",
                &[
                    "Carol", " ", "al", " ", "II", "-lea", " ", "și", " ", "a", " ", "3", "-a",
                    " ", "ediție", ",", " ", "din", " ", "secolul", " ", "al", " ", "19", "-lea",
                    ".",
                ],
            ),
            // `de-a`, and a verb before its pronoun.
            (
                "De-a lungul râului, bazându-se pe un baston.",
                &[
                    "De-", "a", " ", "lungul", " ", "râului", ",", " ", "bazându", "-se", " ",
                    "pe", " ", "un", " ", "baston", ".",
                ],
            ),
            // Titles, an initial and other abbreviations.
            (
                "Prof. dr. A. Pop locuiește pe str. Lungă, jud. Cluj.",
                &[
                    "Prof.",
                    " ",
                    "dr.",
                    " ",
                    "A.",
                    " ",
                    "Pop",
                    " ",
                    "locuiește",
                    " ",
                    "pe",
                    " ",
                    "str.",
                    " ",
                    "Lungă",
                    ",",
                    " ",
                    "jud.",
                    " ",
                    "Cluj",
                    ".",
                ],
            ),
            // An abbreviation in brackets, and one that has a letter after a period.
            (
                "Orașul (cca. 1850) exista în sec. al II-lea î.Hr. și azi.",
                &[
                    "Orașul", " ", "(", "cca.", " ", "1850", ")", " ", "exista", " ", "în", " ",
                    "sec.", " ", "al", " ", "II", "-lea", " ", "î.Hr.", " ", "și", " ", "azi", ".",
                ],
            ),
            // A percentage, a range and the number of a law.
            (
                "Prețul a crescut cu 3,5%, adică 20-40 de lei (Legea nr. 275/2004).",
                &[
                    "Prețul", " ", "a", " ", "crescut", " ", "cu", " ", "3,5%", ",", " ", "adică",
                    " ", "20-40", " ", "de", " ", "lei", " ", "(", "Legea", " ", "nr.", " ",
                    "275/2004", ")", ".",
                ],
            ),
            // Text without diacritics.
            (
                "S-a mutat in oras si n-a mai venit. Si-a facut casa.",
                &[
                    "S-", "a", " ", "mutat", " ", "in", " ", "oras", " ", "si", " ", "n-", "a",
                    " ", "mai", " ", "venit", ".", " ", "Si-", "a", " ", "facut", " ", "casa", ".",
                ],
            ),
            // The letters with a cedilla of older text, and a non-breaking hyphen.
            (
                "Şi-a făcut casa în oraş, lângă staţie, într\u{2011}o zi.",
                &[
                    "Şi-",
                    "a",
                    " ",
                    "făcut",
                    " ",
                    "casa",
                    " ",
                    "în",
                    " ",
                    "oraş",
                    ",",
                    " ",
                    "lângă",
                    " ",
                    "staţie",
                    ",",
                    " ",
                    "într\u{2011}",
                    "o",
                    " ",
                    "zi",
                    ".",
                ],
            ),
            // Quotation marks and three periods.
            (
                "„Vino!”, a spus ea, „acum...”, «azi», \"mâine\".",
                &[
                    "„", "Vino", "!", "”", ",", " ", "a", " ", "spus", " ", "ea", ",", " ", "„",
                    "acum", "...", "”", ",", " ", "«", "azi", "»", ",", " ", "\"", "mâine", "\"",
                    ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_dutch() {
    // Pins the current output of dutch.model (issue #432), trained on UD
    // Dutch-LassySmall and UD Dutch-Alpino, without 60 of its sentences.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Dutch, "dutch.model");
    assert_segment(
        &segmenter,
        &[
            // Two sentences: a word that starts with an apostrophe, and a title.
            (
                "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi.",
                &[
                    "'s", " ", "Avonds", " ", "las", " ", "dr.", " ", "Bos", " ", "zo'n", " ",
                    "boek", ".", " ", "Hij", " ", "vond", " ", "het", " ", "mooi", ".",
                ],
            ),
            // Curly apostrophes at the start of a word and inside words.
            (
                "’s Morgens kocht zij twee foto’s en A4’tjes.",
                &[
                    "’s",
                    " ",
                    "Morgens",
                    " ",
                    "kocht",
                    " ",
                    "zij",
                    " ",
                    "twee",
                    " ",
                    "foto’s",
                    " ",
                    "en",
                    " ",
                    "A4’tjes",
                    ".",
                ],
            ),
            // An opening quotation mark in place of the apostrophe, and a place name.
            (
                "‘s Avonds reed hij met z'n auto naar 's-Hertogenbosch.",
                &[
                    "‘s",
                    " ",
                    "Avonds",
                    " ",
                    "reed",
                    " ",
                    "hij",
                    " ",
                    "met",
                    " ",
                    "z'n",
                    " ",
                    "auto",
                    " ",
                    "naar",
                    " ",
                    "'s-Hertogenbosch",
                    ".",
                ],
            ),
            // Titles, an initial and an abbreviation with two periods.
            (
                "Prof. dr. H. de Vries schreef o.a. over Den Haag.",
                &[
                    "Prof.", " ", "dr.", " ", "H.", " ", "de", " ", "Vries", " ", "schreef", " ",
                    "o.a.", " ", "over", " ", "Den", " ", "Haag", ".",
                ],
            ),
            // Abbreviations before numbers.
            (
                "Zie blz. 12 en art. 3, d.w.z. de wet van 12 okt. 1990.",
                &[
                    "Zie", " ", "blz.", " ", "12", " ", "en", " ", "art.", " ", "3", ",", " ",
                    "d.w.z.", " ", "de", " ", "wet", " ", "van", " ", "12", " ", "okt.", " ",
                    "1990", ".",
                ],
            ),
            // An abbreviation in brackets, and one before a word in lower case.
            (
                "Hij woonde (ca. 1850) in Leiden enz. en stierf daar.",
                &[
                    "Hij", " ", "woonde", " ", "(", "ca.", " ", "1850", ")", " ", "in", " ",
                    "Leiden", " ", "enz.", " ", "en", " ", "stierf", " ", "daar", ".",
                ],
            ),
            // A percentage, a range and a number in brackets.
            (
                "De prijs steeg met 3,5%, d.i. 20-40 euro (nr. 275).",
                &[
                    "De", " ", "prijs", " ", "steeg", " ", "met", " ", "3,5%", ",", " ", "d.i.",
                    " ", "20-40", " ", "euro", " ", "(", "nr.", " ", "275", ")", ".",
                ],
            ),
            // Sentences that end with a unit and with short names.
            (
                "Het pad is 300 m. Daarna komt de Aa. Zij won de Cup.",
                &[
                    "Het", " ", "pad", " ", "is", " ", "300", " ", "m", ".", " ", "Daarna", " ",
                    "komt", " ", "de", " ", "Aa", ".", " ", "Zij", " ", "won", " ", "de", " ",
                    "Cup", ".",
                ],
            ),
            // Single letters before marks.
            (
                "Karel V, keizer (geb. 1500), was de zoon van Filips I.",
                &[
                    "Karel", " ", "V", ",", " ", "keizer", " ", "(", "geb.", " ", "1500", ")", ",",
                    " ", "was", " ", "de", " ", "zoon", " ", "van", " ", "Filips", " ", "I", ".",
                ],
            ),
            // Quotation marks of four kinds, and three periods.
            (
                "“Kom!” zei ze, „wacht…”, ‘straks’, \"morgen\" of 'nooit'.",
                &[
                    "“", "Kom", "!", "”", " ", "zei", " ", "ze", ",", " ", "„", "wacht", "…", "”",
                    ",", " ", "‘", "straks", "’", ",", " ", "\"", "morgen", "\"", " ", "of", " ",
                    "'", "nooit", "'", ".",
                ],
            ),
            // The quotation marks of newspapers.
            (
                "Hij zei: ,,Dat is waar'', en ging weg.",
                &[
                    "Hij", " ", "zei", ":", " ", ",,", "Dat", " ", "is", " ", "waar", "''", ",",
                    " ", "en", " ", "ging", " ", "weg", ".",
                ],
            ),
            // Compounds with a hyphen, letters with diacritics and a grouped number.
            (
                "Het Zuid-Hollandse dorp telt 1.250 inwoners in één café-restaurant.",
                &[
                    "Het",
                    " ",
                    "Zuid-Hollandse",
                    " ",
                    "dorp",
                    " ",
                    "telt",
                    " ",
                    "1.250",
                    " ",
                    "inwoners",
                    " ",
                    "in",
                    " ",
                    "één",
                    " ",
                    "café-restaurant",
                    ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_czech() {
    // Pins the current output of czech.model (issue #430), trained on UD
    // Czech-CAC with its numbers put back, and on the news of UD Czech-PUD.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Czech, "czech.model");
    assert_segment(
        &segmenter,
        &[
            // The number of a day, and a hyphen.
            (
                "Dne 31. října se zeptal, je-li to pravda.",
                &[
                    "Dne", " ", "31", ".", " ", "října", " ", "se", " ", "zeptal", ",", " ", "je",
                    "-", "li", " ", "to", " ", "pravda", ".",
                ],
            ),
            // Abbreviations, a title and an initial.
            (
                "Např. prof. J. Novák, CSc. napsal tzv. učebnici, str. 12 apod.",
                &[
                    "Např",
                    ".",
                    " ",
                    "prof",
                    ".",
                    " ",
                    "J",
                    ".",
                    " ",
                    "Novák",
                    ",",
                    " ",
                    "CSc",
                    ".",
                    " ",
                    "napsal",
                    " ",
                    "tzv",
                    ".",
                    " ",
                    "učebnici",
                    ",",
                    " ",
                    "str",
                    ".",
                    " ",
                    "12",
                    " ",
                    "apod",
                    ".",
                ],
            ),
            // A conjunction that is one word, and a verb after it.
            (
                "Chtěl, aby přišla a kdyby mohla, řekla by ne-li všechno, pak hodně.",
                &[
                    "Chtěl", ",", " ", "aby", " ", "přišla", " ", "a", " ", "kdyby", " ", "mohla",
                    ",", " ", "řekla", " ", "by", " ", "ne", "-", "li", " ", "všechno", ",", " ",
                    "pak", " ", "hodně", ".",
                ],
            ),
            // Numbers with decimals and with spaces, a percentage and units.
            (
                "Stálo to 1 250 000 Kč, tj. o 3,5 % víc než 25\u{00A0}000 korun za m².",
                &[
                    "Stálo",
                    " ",
                    "to",
                    " ",
                    "1 250 000",
                    " ",
                    "Kč",
                    ",",
                    " ",
                    "tj",
                    ".",
                    " ",
                    "o",
                    " ",
                    "3,5",
                    " ",
                    "%",
                    " ",
                    "víc",
                    " ",
                    "než",
                    " ",
                    "25\u{00A0}000",
                    " ",
                    "korun",
                    " ",
                    "za",
                    " ",
                    "m²",
                    ".",
                ],
            ),
            // Ranges, a score, a size and a fraction.
            (
                "V letech 1998–2005 vyhráli 6:2 na hřišti 8x8 a 3/4 diváků odešly.",
                &[
                    "V", " ", "letech", " ", "1998", "–", "2005", " ", "vyhráli", " ", "6", ":",
                    "2", " ", "na", " ", "hřišti", " ", "8", "x", "8", " ", "a", " ", "3", "/",
                    "4", " ", "diváků", " ", "odešly", ".",
                ],
            ),
            // Digits next to letters.
            (
                "Je to 53letý řidič F1 a měří CO2 na T-34.",
                &[
                    "Je", " ", "to", " ", "53", "letý", " ", "řidič", " ", "F", "1", " ", "a", " ",
                    "měří", " ", "CO", "2", " ", "na", " ", "T", "-", "34", ".",
                ],
            ),
            // The era, a Roman numeral and brackets.
            (
                "Karel IV. (lat. Carolus) žil dříve než roku 510 př. n. l.?",
                &[
                    "Karel", " ", "IV", ".", " ", "(", "lat", ".", " ", "Carolus", ")", " ", "žil",
                    " ", "dříve", " ", "než", " ", "roku", " ", "510", " ", "př", ".", " ", "n",
                    ".", " ", "l", ".", "?",
                ],
            ),
            // Quotation marks of three kinds, and three periods.
            (
                "„Kdo?“ řekl ‚nikdo‘ a »nic«, \"ano\"… Ticho.",
                &[
                    "„", "Kdo", "?", "“", " ", "řekl", " ", "‚", "nikdo", "‘", " ", "a", " ", "»",
                    "nic", "«", ",", " ", "\"", "ano", "\"", "…", " ", "Ticho", ".",
                ],
            ),
            // Text without diacritics.
            (
                "Vcera jsem videl, ze prisel domu a kdyby mohl, zustal by.",
                &[
                    "Vcera", " ", "jsem", " ", "videl", ",", " ", "ze", " ", "prisel", " ", "domu",
                    " ", "a", " ", "kdyby", " ", "mohl", ",", " ", "zustal", " ", "by", ".",
                ],
            ),
            // Names with an apostrophe, and a legal form.
            (
                "Firma Sotheby's, s. r. o., napsala panu O’Connorovi e-mail.",
                &[
                    "Firma",
                    " ",
                    "Sotheby",
                    "'",
                    "s",
                    ",",
                    " ",
                    "s",
                    ".",
                    " ",
                    "r",
                    ".",
                    " ",
                    "o",
                    ".",
                    ",",
                    " ",
                    "napsala",
                    " ",
                    "panu",
                    " ",
                    "O",
                    "’",
                    "Connorovi",
                    " ",
                    "e-mail",
                    ".",
                ],
            ),
            // Two sentences in one line, and a unit at the end of the first.
            (
                "Cesta měří 300 m. Potom přijde dr. Bílá.",
                &[
                    "Cesta", " ", "měří", " ", "300", " ", "m", ".", " ", "Potom", " ", "přijde",
                    " ", "dr", ".", " ", "Bílá", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_italian() {
    // Pins the current output of italian.model (issue #446), trained on UD
    // Italian-TWITTIRO, MarkIT and ParlaMint and on the news of UD Italian-PUD.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Italian, "italian.model");
    assert_segment(
        &segmenter,
        &[
            // Elisions, and two pronouns on a verb.
            (
                "Dopo l'esame il dott. Rossi vuole andarsene.",
                &[
                    "Dopo", " ", "l'", "esame", " ", "il", " ", "dott.", " ", "Rossi", " ",
                    "vuole", " ", "andar", "se", "ne", ".",
                ],
            ),
            // Pronouns on three verbs, and one written apart.
            (
                "C'è chi vuole dirglielo, prendendolo da parte: fallo, se ne vale la pena!",
                &[
                    "C'",
                    "è",
                    " ",
                    "chi",
                    " ",
                    "vuole",
                    " ",
                    "dir",
                    "glie",
                    "lo",
                    ",",
                    " ",
                    "prendendo",
                    "lo",
                    " ",
                    "da",
                    " ",
                    "parte",
                    ":",
                    " ",
                    "fallo",
                    ",",
                    " ",
                    "se",
                    " ",
                    "ne",
                    " ",
                    "vale",
                    " ",
                    "la",
                    " ",
                    "pena",
                    "!",
                ],
            ),
            // Titles, an initial, a compound with a hyphen and a range.
            (
                "La prof.ssa G. Verdi, dell'Emilia-Romagna, scrive nel 2004-2006 ai giornali.",
                &[
                    "La",
                    " ",
                    "prof.ssa",
                    " ",
                    "G.",
                    " ",
                    "Verdi",
                    ",",
                    " ",
                    "dell'",
                    "Emilia-Romagna",
                    ",",
                    " ",
                    "scrive",
                    " ",
                    "nel",
                    " ",
                    "2004-2006",
                    " ",
                    "ai",
                    " ",
                    "giornali",
                    ".",
                ],
            ),
            // Abbreviations before a number and at the end of a list.
            (
                "Nell'art. 5 si parla di \"diritti\", ecc. e d'altri 1.500 casi.",
                &[
                    "Nell'", "art.", " ", "5", " ", "si", " ", "parla", " ", "di", " ", "\"",
                    "diritti", "\"", ",", " ", "ecc.", " ", "e", " ", "d'", "altri", " ", "1.500",
                    " ", "casi", ".",
                ],
            ),
            // Amounts: a currency, a decimal, a percentage, units and an ordinal.
            (
                "Costa € 3,50 al kg, l'11,5% in più, a 120 km/h, dal 1º maggio.",
                &[
                    "Costa", " ", "€", " ", "3,50", " ", "al", " ", "kg", ",", " ", "l'", "11,5",
                    "%", " ", "in", " ", "più", ",", " ", "a", " ", "120", " ", "km/h", ",", " ",
                    "dal", " ", "1º", " ", "maggio", ".",
                ],
            ),
            // The curly apostrophe, and quotation marks of two kinds.
            (
                "L’amico dell’avvocato è un po’ stanco: «Basta!», disse. “No”, rispose l’altro…",
                &[
                    "L’", "amico", " ", "dell’", "avvocato", " ", "è", " ", "un", " ", "po’", " ",
                    "stanco", ":", " ", "«", "Basta", "!", "»", ",", " ", "disse", ".", " ", "“",
                    "No", "”", ",", " ", "rispose", " ", "l’", "altro", "…",
                ],
            ),
            // Apostrophes for accents.
            (
                "Perche' non c'e' piu' nessuno? E' tardi.",
                &[
                    "Perche'", " ", "non", " ", "c'", "e'", " ", "piu'", " ", "nessuno", "?", " ",
                    "E'", " ", "tardi", ".",
                ],
            ),
            // A company, a Roman numeral and the era.
            (
                "La S.p.A. nacque nel III sec. a.C. a Reggio Calabria.",
                &[
                    "La", " ", "S.p.A.", " ", "nacque", " ", "nel", " ", "III", " ", "sec.", " ",
                    "a.C.", " ", "a", " ", "Reggio", " ", "Calabria", ".",
                ],
            ),
            // A name with an apostrophe, a score, a time and a decade.
            (
                "Marco D'Annunzio perse 3-1 alle 12:30 negli anni '80.",
                &[
                    "Marco", " ", "D'", "Annunzio", " ", "perse", " ", "3-1", " ", "alle", " ",
                    "12:30", " ", "negli", " ", "anni", " ", "'80", ".",
                ],
            ),
            // Two sentences in one line, and a unit at the end of the first.
            (
                "Corre per 300 m. Poi arriva la sig.ra Bianchi.",
                &[
                    "Corre", " ", "per", " ", "300", " ", "m", ".", " ", "Poi", " ", "arriva", " ",
                    "la", " ", "sig.ra", " ", "Bianchi", ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_hindi() {
    // Pins the current output of hindi.model (issue #539), trained on the news of
    // UD Hindi-PUD and on tagged sentences of the Hindi Wikipedia.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Hindi, "hindi.model");
    assert_segment(
        &segmenter,
        &[
            // A title, a compound with a hyphen and a danda.
            (
                "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।",
                &[
                    "डॉ.",
                    " ",
                    "शर्मा",
                    " ",
                    "अपने",
                    " ",
                    "माता",
                    "-",
                    "पिता",
                    " ",
                    "के",
                    " ",
                    "साथ",
                    " ",
                    "दिल्ली",
                    " ",
                    "गए",
                    "।",
                ],
            ),
            // Quotation marks of two kinds, and a question.
            (
                "“क्या आप कल आएँगे?” उसने 'हाँ' कहा।",
                &[
                    "“",
                    "क्या",
                    " ",
                    "आप",
                    " ",
                    "कल",
                    " ",
                    "आएँगे",
                    "?",
                    "”",
                    " ",
                    "उसने",
                    " ",
                    "'",
                    "हाँ",
                    "'",
                    " ",
                    "कहा",
                    "।",
                ],
            ),
            // A range, a percentage, an amount and thousands.
            (
                "सन् 2009-10 में 35% लोगों ने ₹1,500 दिए।",
                &[
                    "सन्",
                    " ",
                    "2009",
                    "-",
                    "10",
                    " ",
                    "में",
                    " ",
                    "35",
                    "%",
                    " ",
                    "लोगों",
                    " ",
                    "ने",
                    " ",
                    "₹",
                    "1,500",
                    " ",
                    "दिए",
                    "।",
                ],
            ),
            // A unit, and two sentences in one line.
            (
                "गाँव यहाँ से 5 कि.मी. दूर है। वह वहाँ पैदल गया।",
                &[
                    "गाँव",
                    " ",
                    "यहाँ",
                    " ",
                    "से",
                    " ",
                    "5",
                    " ",
                    "कि.मी.",
                    " ",
                    "दूर",
                    " ",
                    "है",
                    "।",
                    " ",
                    "वह",
                    " ",
                    "वहाँ",
                    " ",
                    "पैदल",
                    " ",
                    "गया",
                    "।",
                ],
            ),
            // The sign for abbreviations, and the names of letters.
            (
                "प्रो॰ वर्मा ए.पी.जे. अब्दुल कलाम से मिले।",
                &[
                    "प्रो॰",
                    " ",
                    "वर्मा",
                    " ",
                    "ए.पी.जे.",
                    " ",
                    "अब्दुल",
                    " ",
                    "कलाम",
                    " ",
                    "से",
                    " ",
                    "मिले",
                    "।",
                ],
            ),
            // Digits of the script, an ordinal, a decimal and a time.
            (
                "२१वीं सदी में १.५ करोड़ लोग सुबह 10:30 बजे आए।",
                &[
                    "२१वीं",
                    " ",
                    "सदी",
                    " ",
                    "में",
                    " ",
                    "१.५",
                    " ",
                    "करोड़",
                    " ",
                    "लोग",
                    " ",
                    "सुबह",
                    " ",
                    "10:30",
                    " ",
                    "बजे",
                    " ",
                    "आए",
                    "।",
                ],
            ),
            // A visarga, and a colon typed for one.
            (
                "अतः वह पुन: चुप रहा और उसे दु:ख हुआ।",
                &[
                    "अतः",
                    " ",
                    "वह",
                    " ",
                    "पुन:",
                    " ",
                    "चुप",
                    " ",
                    "रहा",
                    " ",
                    "और",
                    " ",
                    "उसे",
                    " ",
                    "दु:ख",
                    " ",
                    "हुआ",
                    "।",
                ],
            ),
            // An era, and periods in place of dandas.
            (
                "मौर्य साम्राज्य 322 ई.पू. में बना. यह बहुत बड़ा था.",
                &[
                    "मौर्य",
                    " ",
                    "साम्राज्य",
                    " ",
                    "322",
                    " ",
                    "ई.पू.",
                    " ",
                    "में",
                    " ",
                    "बना",
                    ".",
                    " ",
                    "यह",
                    " ",
                    "बहुत",
                    " ",
                    "बड़ा",
                    " ",
                    "था",
                    ".",
                ],
            ),
            // Brackets, a colon, a comma and Latin letters.
            (
                "भारत (India) की तीन नदियाँ: गंगा, यमुना और सिंधु।",
                &[
                    "भारत",
                    " ",
                    "(",
                    "India",
                    ")",
                    " ",
                    "की",
                    " ",
                    "तीन",
                    " ",
                    "नदियाँ",
                    ":",
                    " ",
                    "गंगा",
                    ",",
                    " ",
                    "यमुना",
                    " ",
                    "और",
                    " ",
                    "सिंधु",
                    "।",
                ],
            ),
            // A heading.
            ("भारत का इतिहास", &["भारत", " ", "का", " ", "इतिहास"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_arabic() {
    // Pins the current output of arabic.model (issue #540), trained on the news of
    // UD Arabic-PUD and on tagged sentences of the Arabic Wikipedia and of
    // Tatoeba.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Arabic, "arabic.model");
    assert_segment(
        &segmenter,
        &[
            // A conjunction, a title, a future verb and pronouns.
            (
                "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.",
                &[
                    "و",
                    "قال",
                    " ",
                    "د.",
                    " ",
                    "سامي",
                    " ",
                    "إن",
                    "ه",
                    " ",
                    "س",
                    "يكتب",
                    " ",
                    "ل",
                    "هم",
                    " ",
                    "رسالة",
                    " ",
                    "بعد",
                    " ",
                    "عودت",
                    "ه",
                    " ",
                    "إلى",
                    " ",
                    "بيت",
                    "ه",
                    ".",
                ],
            ),
            // Four words that are written together, and quotation marks.
            (
                "وبكتابه «الأيام» بدأ طه حسين، فقرأته الأجيال.",
                &[
                    "و",
                    "ب",
                    "كتاب",
                    "ه",
                    " ",
                    "«",
                    "الأيام",
                    "»",
                    " ",
                    "بدأ",
                    " ",
                    "طه",
                    " ",
                    "حسين",
                    "،",
                    " ",
                    "ف",
                    "قرأت",
                    "ه",
                    " ",
                    "الأجيال",
                    ".",
                ],
            ),
            // The article after a preposition, and a number with it.
            (
                "وصل الفريق إلى المركز الـ84 للمرة الأولى في تاريخه.",
                &[
                    "وصل",
                    " ",
                    "الفريق",
                    " ",
                    "إلى",
                    " ",
                    "المركز",
                    " ",
                    "الـ",
                    "84",
                    " ",
                    "ل",
                    "لمرة",
                    " ",
                    "الأولى",
                    " ",
                    "في",
                    " ",
                    "تاريخ",
                    "ه",
                    ".",
                ],
            ),
            // A percentage, a decimal, thousands and a time.
            (
                "زاد العدد بنسبة 35% إلى 1.5 مليون في 50,000 بيت عند الساعة 11:38.",
                &[
                    "زاد",
                    " ",
                    "العدد",
                    " ",
                    "ب",
                    "نسبة",
                    " ",
                    "35",
                    "%",
                    " ",
                    "إلى",
                    " ",
                    "1.5",
                    " ",
                    "مليون",
                    " ",
                    "في",
                    " ",
                    "50,000",
                    " ",
                    "بيت",
                    " ",
                    "عند",
                    " ",
                    "الساعة",
                    " ",
                    "11:38",
                    ".",
                ],
            ),
            // Eras, a range and a date.
            (
                "حكم بين 1973م و1430هـ، ثم 2018-2019، وتوفي في 22/3/2005.",
                &[
                    "حكم", " ", "بين", " ", "1973", "م", " ", "و", "1430", "هـ", "،", " ", "ثم",
                    " ", "2018", "-", "2019", "،", " ", "و", "توفي", " ", "في", " ", "22", "/",
                    "3", "/", "2005", ".",
                ],
            ),
            // An era with periods, and digits of the script.
            (
                "بنيت المدينة سنة ٣٢٢ ق.م. على يد الإسكندر.",
                &[
                    "بنيت",
                    " ",
                    "المدينة",
                    " ",
                    "سنة",
                    " ",
                    "٣٢٢",
                    " ",
                    "ق.م.",
                    " ",
                    "على",
                    " ",
                    "يد",
                    " ",
                    "الإسكندر",
                    ".",
                ],
            ),
            // Words with ma, and a question.
            (
                "بما أنك هنا، فلماذا لا تساعدنا فيما نفعله؟",
                &[
                    "ب",
                    "ما",
                    " ",
                    "أن",
                    "ك",
                    " ",
                    "هنا",
                    "،",
                    " ",
                    "ف",
                    "لماذا",
                    " ",
                    "لا",
                    " ",
                    "تساعد",
                    "نا",
                    " ",
                    "فيما",
                    " ",
                    "نفعل",
                    "ه",
                    "؟",
                ],
            ),
            // No hamzas, and other letters at the ends of words.
            (
                "انا في المدرسه الان واريد ان اذهب الى بيتى",
                &[
                    "انا",
                    " ",
                    "في",
                    " ",
                    "المدرسه",
                    " ",
                    "الان",
                    " ",
                    "و",
                    "اريد",
                    " ",
                    "ان",
                    " ",
                    "اذهب",
                    " ",
                    "الى",
                    " ",
                    "بيتى",
                ],
            ),
            // Marks for the vowels.
            (
                "ذَهَبَ الوَلَدُ إِلى المَدرَسَةِ.",
                &["ذَهَبَ", " ", "الوَلَدُ", " ", "إِلى", " ", "المَدرَسَةِ", "."],
            ),
            // Two sentences in one line, and Latin letters.
            (
                "تعمل شركة Google في الهاتف. وهي تملك YouTube أيضا.",
                &[
                    "تعمل",
                    " ",
                    "شركة",
                    " ",
                    "Google",
                    " ",
                    "في",
                    " ",
                    "الهاتف",
                    ".",
                    " ",
                    "و",
                    "هي",
                    " ",
                    "تملك",
                    " ",
                    "YouTube",
                    " ",
                    "أيضا",
                    ".",
                ],
            ),
            // A heading.
            ("تاريخ العراق", &["تاريخ", " ", "العراق"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_afrikaans() {
    // Pins the current output of afrikaans.model (issue #422), trained on UD
    // Afrikaans-AfriBooms and on tagged sentences of the Afrikaans Wikipedia and
    // of Tatoeba.
    // Spaces come back as their own tokens, as for French.
    let segmenter = segmenter(Language::Afrikaans, "afrikaans.model");
    assert_segment(
        &segmenter,
        &[
            // A title, the article with its apostrophe and a compound.
            (
                "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie.",
                &[
                    "Ds.",
                    " ",
                    "Botha",
                    " ",
                    "het",
                    " ",
                    "nie",
                    " ",
                    "'n",
                    " ",
                    "foto",
                    " ",
                    "van",
                    " ",
                    "die",
                    " ",
                    "Suid-Afrikaanse",
                    " ",
                    "skool",
                    " ",
                    "gekry",
                    " ",
                    "nie",
                    ".",
                ],
            ),
            // The article with a typographic apostrophe, and the one character that stands for it.
            (
                "’n Man en ŉ vrou staan voor die huis.",
                &[
                    "’n", " ", "Man", " ", "en", " ", "ŉ", " ", "vrou", " ", "staan", " ", "voor",
                    " ", "die", " ", "huis", ".",
                ],
            ),
            // Plurals and a possessive with an apostrophe, and se.
            (
                "Die foto's van Jan se ma is in die 1980's geneem.",
                &[
                    "Die", " ", "foto's", " ", "van", " ", "Jan", " ", "se", " ", "ma", " ", "is",
                    " ", "in", " ", "die", " ", "1980's", " ", "geneem", ".",
                ],
            ),
            // An amount, a percentage, a decimal, a time and thousands with a space.
            (
                "Dit kos R50 000, of 10% van die 1,5 miljoen, om 08:30.",
                &[
                    "Dit", " ", "kos", " ", "R50", " ", "000", ",", " ", "of", " ", "10%", " ",
                    "van", " ", "die", " ", "1,5", " ", "miljoen", ",", " ", "om", " ", "08:30",
                    ".",
                ],
            ),
            // A range, an ordinal number and an era.
            (
                "Hy het van 1990-1995 in die 19de huis gewoon, nie in 300 v.C. nie.",
                &[
                    "Hy",
                    " ",
                    "het",
                    " ",
                    "van",
                    " ",
                    "1990-1995",
                    " ",
                    "in",
                    " ",
                    "die",
                    " ",
                    "19de",
                    " ",
                    "huis",
                    " ",
                    "gewoon",
                    ",",
                    " ",
                    "nie",
                    " ",
                    "in",
                    " ",
                    "300",
                    " ",
                    "v.C.",
                    " ",
                    "nie",
                    ".",
                ],
            ),
            // Abbreviations of several letters, and initials.
            (
                "Dit is, d.w.s. bv. prof. J.H. Smit, mnr. Nel en dr. Louw.",
                &[
                    "Dit", " ", "is", ",", " ", "d.w.s.", " ", "bv.", " ", "prof.", " ", "J.H.",
                    " ", "Smit", ",", " ", "mnr.", " ", "Nel", " ", "en", " ", "dr.", " ", "Louw",
                    ".",
                ],
            ),
            // The first part of a compound, and a slash.
            (
                "In die winter- en somermaande is dit koud en/of nat.",
                &[
                    "In",
                    " ",
                    "die",
                    " ",
                    "winter-",
                    " ",
                    "en",
                    " ",
                    "somermaande",
                    " ",
                    "is",
                    " ",
                    "dit",
                    " ",
                    "koud",
                    " ",
                    "en",
                    "/",
                    "of",
                    " ",
                    "nat",
                    ".",
                ],
            ),
            // Quotation marks and a question.
            (
                "“Kom jy saam?” vra sy. \"Nee,\" sê hy.",
                &[
                    "“", "Kom", " ", "jy", " ", "saam", "?", "”", " ", "vra", " ", "sy", ".", " ",
                    "\"", "Nee", ",", "\"", " ", "sê", " ", "hy", ".",
                ],
            ),
            // Single quotation marks, which the models do not read as the ASCII apostrophe.
            (
                "Die begrip (‘peer-to-peer’) is nuut.",
                &[
                    "Die",
                    " ",
                    "begrip",
                    " ",
                    "(",
                    "‘",
                    "peer-to-peer",
                    "’",
                    ")",
                    " ",
                    "is",
                    " ",
                    "nuut",
                    ".",
                ],
            ),
            // Two sentences in one line, and letters with diacritics.
            (
                "Ek weet nie. Môre gaan ons see toe, sê hulle.",
                &[
                    "Ek", " ", "weet", " ", "nie", ".", " ", "Môre", " ", "gaan", " ", "ons", " ",
                    "see", " ", "toe", ",", " ", "sê", " ", "hulle", ".",
                ],
            ),
            // An acronym and a name that are written with capitals.
            (
                "Die SABC en die ANC het dit by www.gov.za gelees.",
                &[
                    "Die",
                    " ",
                    "SABC",
                    " ",
                    "en",
                    " ",
                    "die",
                    " ",
                    "ANC",
                    " ",
                    "het",
                    " ",
                    "dit",
                    " ",
                    "by",
                    " ",
                    "www.gov.za",
                    " ",
                    "gelees",
                    ".",
                ],
            ),
            // A heading.
            ("Geskiedenis van Suid-Afrika", &["Geskiedenis", " ", "van", " ", "Suid-Afrika"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_marathi() {
    // Pins the current output of marathi.model (issue #455), trained on UD
    // Marathi-CMUPAN and UD Marathi-UFAL and on tagged sentences of the Marathi
    // Wikipedia and of Tatoeba.
    // Spaces come back as their own tokens, as for Hindi.
    let segmenter = segmenter(Language::Marathi, "marathi.model");
    assert_segment(
        &segmenter,
        &[
            // A title, a case ending on a name, and a compound with a hyphen.
            (
                "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.",
                &[
                    "डॉ.",
                    " ",
                    "पाटील",
                    " ",
                    "यांनी",
                    " ",
                    "काल",
                    " ",
                    "पुण्यात",
                    " ",
                    "आई",
                    "-",
                    "वडिलांना",
                    " ",
                    "एक",
                    " ",
                    "पुस्तक",
                    " ",
                    "दिले",
                    ".",
                ],
            ),
            // An era, a date and a number with its ending.
            (
                "त्यांचा जन्म इ.स. १८६९ मध्ये झाला आणि १९४८मध्ये निधन झाले.",
                &[
                    "त्यांचा",
                    " ",
                    "जन्म",
                    " ",
                    "इ.स.",
                    " ",
                    "१८६९",
                    " ",
                    "मध्ये",
                    " ",
                    "झाला",
                    " ",
                    "आणि",
                    " ",
                    "१९४८मध्ये",
                    " ",
                    "निधन",
                    " ",
                    "झाले",
                    ".",
                ],
            ),
            // Abbreviations of several letters, one of them with an ending.
            (
                "हे गाव पुण्यापासून २५.५ कि.मी. अंतरावर आहे, ५० कि.मी.च्या आत.",
                &[
                    "हे",
                    " ",
                    "गाव",
                    " ",
                    "पुण्यापासून",
                    " ",
                    "२५.५",
                    " ",
                    "कि.मी.",
                    " ",
                    "अंतरावर",
                    " ",
                    "आहे",
                    ",",
                    " ",
                    "५०",
                    " ",
                    "कि.मी.च्या",
                    " ",
                    "आत",
                    ".",
                ],
            ),
            // Initials before a name.
            (
                "पु.ल. देशपांडे आणि व्ही. शांताराम मुंबईत राहत होते.",
                &[
                    "पु.ल.",
                    " ",
                    "देशपांडे",
                    " ",
                    "आणि",
                    " ",
                    "व्ही.",
                    " ",
                    "शांताराम",
                    " ",
                    "मुंबईत",
                    " ",
                    "राहत",
                    " ",
                    "होते",
                    ".",
                ],
            ),
            // A range, an ordinal number, a percentage and a time.
            (
                "१९९०-२००० या काळात १२व्या वर्गातील ३५% मुले सकाळी १०:३० वाजता आली.",
                &[
                    "१९९०",
                    "-",
                    "२०००",
                    " ",
                    "या",
                    " ",
                    "काळात",
                    " ",
                    "१२व्या",
                    " ",
                    "वर्गातील",
                    " ",
                    "३५%",
                    " ",
                    "मुले",
                    " ",
                    "सकाळी",
                    " ",
                    "१०:३०",
                    " ",
                    "वाजता",
                    " ",
                    "आली",
                    ".",
                ],
            ),
            // An amount, and a number with separators.
            (
                "या पुस्तकाची किंमत ₹५०० आहे, पण त्याने १२,००० रुपये दिले.",
                &[
                    "या",
                    " ",
                    "पुस्तकाची",
                    " ",
                    "किंमत",
                    " ",
                    "₹",
                    "५००",
                    " ",
                    "आहे",
                    ",",
                    " ",
                    "पण",
                    " ",
                    "त्याने",
                    " ",
                    "१२,०००",
                    " ",
                    "रुपये",
                    " ",
                    "दिले",
                    ".",
                ],
            ),
            // Quotation marks with an ending after them, and a question.
            (
                "“तू येशील का?” असे तिने विचारले. ‘सकाळ’ने ही बातमी दिली.",
                &[
                    "“",
                    "तू",
                    " ",
                    "येशील",
                    " ",
                    "का",
                    "?",
                    "”",
                    " ",
                    "असे",
                    " ",
                    "तिने",
                    " ",
                    "विचारले",
                    ".",
                    " ",
                    "‘",
                    "सकाळ",
                    "’",
                    "ने",
                    " ",
                    "ही",
                    " ",
                    "बातमी",
                    " ",
                    "दिली",
                    ".",
                ],
            ),
            // A colon for the visarga, and one that is a mark.
            (
                "तो स्वत: म्हणाला: मी घरी जातो.",
                &["तो", " ", "स्वत:", " ", "म्हणाला", ":", " ", "मी", " ", "घरी", " ", "जातो", "."],
            ),
            // Latin words, one of them in parentheses.
            (
                "त्याने Facebook आणि जागतिक आरोग्य संघटना (WHO) यांना पत्र लिहिले.",
                &[
                    "त्याने",
                    " ",
                    "Facebook",
                    " ",
                    "आणि",
                    " ",
                    "जागतिक",
                    " ",
                    "आरोग्य",
                    " ",
                    "संघटना",
                    " ",
                    "(",
                    "WHO",
                    ")",
                    " ",
                    "यांना",
                    " ",
                    "पत्र",
                    " ",
                    "लिहिले",
                    ".",
                ],
            ),
            // The letters that are written in two ways.
            (
                "दुसऱ्या दिवशी दुसर्\u{200D}या ॲपवर अॅप उघडले.",
                &[
                    "दुसऱ्या",
                    " ",
                    "दिवशी",
                    " ",
                    "दुसर्\u{200D}या",
                    " ",
                    "ॲपवर",
                    " ",
                    "अॅप",
                    " ",
                    "उघडले",
                    ".",
                ],
            ),
            // Two sentences in one line.
            (
                "मला माहीत नाही. उद्या आपण समुद्रावर जाऊ.",
                &[
                    "मला",
                    " ",
                    "माहीत",
                    " ",
                    "नाही",
                    ".",
                    " ",
                    "उद्या",
                    " ",
                    "आपण",
                    " ",
                    "समुद्रावर",
                    " ",
                    "जाऊ",
                    ".",
                ],
            ),
            // A heading.
            ("महाराष्ट्राचा इतिहास", &["महाराष्ट्राचा", " ", "इतिहास"]),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_polish() {
    // Pins the current output of polish.model (issue #464), trained on
    // NKJP1M-SGJP.
    // Spaces come back as their own tokens, as for English.
    let segmenter = segmenter(Language::Polish, "polish.model");
    assert_segment(
        &segmenter,
        &[
            // Endings of verbs and `by`, and a noun that ends like them.
            (
                "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.",
                &[
                    "Kupił",
                    "em",
                    " ",
                    "książkę",
                    " ",
                    "przed",
                    " ",
                    "oddziałem",
                    " ",
                    "banku",
                    " ",
                    "i",
                    " ",
                    "chciał",
                    "by",
                    "m",
                    " ",
                    "ją",
                    " ",
                    "przeczytać",
                    ".",
                ],
            ),
        ],
    );
    assert!(segmenter.segment("").is_empty());
}

#[test]
fn golden_segment_with_pos_japanese_two_stage() {
    let segmenter = segmenter(Language::Japanese, "japanese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "これはテストです。",
                &[
                    ("これ", "PRON"),
                    ("は", "ADP"),
                    ("テスト", "NOUN"),
                    ("です", "AUX"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "私の猫は可愛い。",
                &[
                    ("私", "PRON"),
                    ("の", "ADP"),
                    ("猫", "NOUN"),
                    ("は", "ADP"),
                    ("可愛い", "ADJ"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "東京都に住んでいます。",
                &[
                    ("東京", "PROPN"),
                    ("都", "NOUN"),
                    ("に", "ADP"),
                    ("住ん", "VERB"),
                    ("で", "SCONJ"),
                    ("い", "VERB"),
                    ("ます", "AUX"),
                    ("。", "PUNCT"),
                ],
            ),
            ("字", &[("字", "NOUN")]),
            (
                "こんにちは",
                &[("こん", "VERB"), ("に", "SCONJ"), ("ち", "NOUN"), ("は", "ADP")],
            ),
            (
                "価格は1000円です。",
                &[
                    ("価格", "NOUN"),
                    ("は", "ADP"),
                    ("1000", "NUM"),
                    ("円", "NOUN"),
                    ("です", "AUX"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "RustでNLPを実装する。",
                &[
                    ("Rust", "NOUN"),
                    ("で", "ADP"),
                    ("NLP", "NOUN"),
                    ("を", "ADP"),
                    ("実装", "VERB"),
                    ("する", "AUX"),
                    ("。", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_chinese_two_stage() {
    let segmenter = segmenter(Language::Chinese, "chinese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "这是一个测试。",
                &[
                    ("这", "PRON"),
                    ("是", "AUX"),
                    ("一", "NUM"),
                    ("个", "NOUN"),
                    ("测试", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "我喜欢吃中国菜。",
                &[
                    ("我", "PRON"),
                    ("喜欢", "VERB"),
                    ("吃", "VERB"),
                    ("中国", "PROPN"),
                    ("菜", "PART"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "他在北京工作。",
                &[
                    ("他", "PRON"),
                    ("在", "VERB"),
                    ("北京", "PROPN"),
                    ("工作", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            ("好", &[("好", "ADJ")]),
            (
                "2024年的春天。",
                &[
                    ("2024", "NUM"),
                    ("年", "NOUN"),
                    ("的", "PART"),
                    ("春天", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            // Traditional characters: the same sentence as above.
            (
                "我喜歡吃中國菜。",
                &[
                    ("我", "PRON"),
                    ("喜歡", "VERB"),
                    ("吃", "VERB"),
                    ("中國", "PROPN"),
                    ("菜", "PART"),
                    ("。", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_capitals_inside_words() {
    // Pins words with a capital right behind a small letter (issue #599).
    type TaggedWords = [(&'static str, &'static str)];
    let cases: [(Language, &str, &str, &TaggedWords); 6] = [
        (
            Language::Japanese,
            "japanese_pos.model",
            "私はYouTubeとJavaScriptが好きです。",
            &[
                ("私", "PRON"),
                ("は", "ADP"),
                ("YouTube", "PROPN"),
                ("と", "ADP"),
                ("JavaScript", "PROPN"),
                ("が", "ADP"),
                ("好き", "ADJ"),
                ("です", "AUX"),
                ("。", "PUNCT"),
            ],
        ),
        (
            Language::English,
            "english_pos.model",
            "I don't ask ChatGPT about my iPad.",
            &[
                ("I", "PRON"),
                (" ", "X"),
                ("do", "AUX"),
                ("n't", "PART"),
                (" ", "X"),
                ("ask", "VERB"),
                (" ", "X"),
                ("ChatGPT", "PROPN"),
                (" ", "X"),
                ("about", "ADP"),
                (" ", "X"),
                ("my", "PRON"),
                (" ", "X"),
                ("iPad", "PROPN"),
                (".", "PUNCT"),
            ],
        ),
        (
            Language::Turkish,
            "turkish_pos.model",
            "JavaScript ile PlayStation güzeldi.",
            &[
                ("JavaScript", "PROPN"),
                (" ", "X"),
                ("ile", "CCONJ"),
                (" ", "X"),
                ("PlayStation", "PROPN"),
                (" ", "X"),
                ("güzel", "ADJ"),
                ("di", "AUX"),
                (".", "PUNCT"),
            ],
        ),
        (
            Language::Indonesian,
            "indonesian_pos.model",
            "Kita berdoa kepadaNya lewat YouTube.",
            &[
                ("Kita", "PRON"),
                (" ", "X"),
                ("berdoa", "VERB"),
                (" ", "X"),
                ("kepada", "ADP"),
                ("Nya", "PRON"),
                (" ", "X"),
                ("lewat", "ADP"),
                (" ", "X"),
                ("YouTube", "PROPN"),
                (".", "PUNCT"),
            ],
        ),
        (
            Language::Italian,
            "italian_pos.model",
            "Siamo lieti di pregarVi.",
            &[
                ("Siamo", "AUX"),
                (" ", "X"),
                ("lieti", "NOUN"),
                (" ", "X"),
                ("di", "ADP"),
                (" ", "X"),
                ("pregar", "VERB"),
                ("Vi", "PRON"),
                (".", "PUNCT"),
            ],
        ),
        (
            Language::Spanish,
            "spanish_pos.model",
            "Quiero decirLe la verdad.",
            &[
                ("Quiero", "VERB"),
                (" ", "X"),
                ("decir", "VERB"),
                ("Le", "PRON"),
                (" ", "X"),
                ("la", "DET"),
                (" ", "X"),
                ("verdad", "NOUN"),
                (".", "PUNCT"),
            ],
        ),
    ];
    for (language, model, sentence, expected) in cases {
        assert_segment_with_pos(&segmenter(language, model), &[(sentence, expected)]);
    }
}

#[test]
fn golden_segment_with_pos_spaces() {
    // Pins the tag of spaces that are not in the lexicon of the model (issue #597).
    type TaggedWords = [(&'static str, &'static str)];
    let cases: [(Language, &str, &str, &TaggedWords); 5] = [
        (
            Language::Japanese,
            "japanese_pos.model",
            "東京\u{3000}大阪へ行く。",
            &[
                ("東京", "PROPN"),
                ("\u{3000}", "X"),
                ("大阪", "PROPN"),
                ("へ", "ADP"),
                ("行く", "VERB"),
                ("。", "PUNCT"),
            ],
        ),
        (
            Language::Chinese,
            "chinese_pos.model",
            "我在北京\u{3000}上海工作。",
            &[
                ("我", "PRON"),
                ("在", "VERB"),
                ("北京", "PROPN"),
                ("\u{3000}", "X"),
                ("上海", "PROPN"),
                ("工作", "NOUN"),
                ("。", "PUNCT"),
            ],
        ),
        (
            Language::ClassicalChinese,
            "classical_chinese_pos.model",
            "見\u{3000}公。",
            &[("見", "VERB"), ("\u{3000}", "X"), ("公", "NOUN"), ("。", "VERB")],
        ),
        (
            Language::English,
            "english_pos.model",
            "I live\u{A0}in\tTokyo.",
            &[
                ("I", "PRON"),
                (" ", "X"),
                ("live", "VERB"),
                ("\u{A0}", "X"),
                ("in", "ADP"),
                ("\t", "X"),
                ("Tokyo", "PROPN"),
                (".", "PUNCT"),
            ],
        ),
        (
            Language::Turkish,
            "turkish_pos.model",
            "Ankara\u{A0}büyük\u{202F}bir şehir.",
            &[
                ("Ankara", "PROPN"),
                ("\u{A0}", "X"),
                ("büyük", "ADJ"),
                ("\u{202F}", "X"),
                ("bir", "DET"),
                (" ", "X"),
                ("şehir", "NOUN"),
                (".", "PUNCT"),
            ],
        ),
    ];
    for (language, model, sentence, expected) in cases {
        assert_segment_with_pos(&segmenter(language, model), &[(sentence, expected)]);
    }
}

#[test]
fn golden_segment_with_pos_korean_two_stage() {
    // korean_pos.model is trained on the space-preserving TSV corpus
    // (issue #198), the same protocol korean.model uses, so stage 1 sees
    // the inter-eojeol spaces its input actually carries. Spaces surface as
    // their own tokens and are tagged `X` without the lexicon and the
    // classifier (#597; before #198 the same spaces came back as `PUNCT` --
    // full-argmax noise, not a decision).
    let segmenter = segmenter(Language::Korean, "korean_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "이것은 테스트입니다.",
                &[("이것은", "PRON"), (" ", "X"), ("테스트입니다", "VERB"), (".", "PUNCT")],
            ),
            (
                "나는 고양이를 좋아한다.",
                &[
                    ("나는", "PRON"),
                    (" ", "X"),
                    ("고양이를", "NOUN"),
                    (" ", "X"),
                    ("좋아한다", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "한국어 형태소 분석기.",
                &[
                    ("한국어", "NOUN"),
                    (" ", "X"),
                    ("형태소", "NOUN"),
                    (" ", "X"),
                    ("분석기", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            ("글", &[("글", "NOUN")]),
            ("2024년 봄.", &[("2024년", "NOUN"), (" ", "X"), ("봄", "NOUN"), (".", "PUNCT")]),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "웃기부터 하였네. 나는 집에 갔다.",
                &[
                    ("웃기부터", "ADV"),
                    (" ", "X"),
                    ("하였네", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("나는", "PRON"),
                    (" ", "X"),
                    ("집에", "ADV"),
                    (" ", "X"),
                    ("갔다", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_english_two_stage() {
    // english_pos.model is trained on the space-preserving TSV corpus
    // (issue #198), so stage 1 sees the spaces English text actually
    // carries. Before that it trained on an unspaced concatenation and
    // scored ~70.3% held-out Word F1, badly mis-segmenting real input --
    // this very test used to pin "a test" merged into one ADV token. It now
    // reaches 98.57%, close to english.model's 98.52% (issues #336, #501, #536).
    //
    // Spaces come back tagged `X`, without the lexicon and the classifier
    // (#597; the model before #198 returned `PUNCT`/`PART`/`AUX` for different
    // spaces in the same sentence -- full-argmax noise).
    let segmenter = segmenter(Language::English, "english_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "This is a test.",
                &[
                    ("This", "PRON"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("a", "DET"),
                    (" ", "X"),
                    ("test", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "I don't know.",
                &[
                    ("I", "PRON"),
                    (" ", "X"),
                    ("do", "AUX"),
                    ("n't", "PART"),
                    (" ", "X"),
                    ("know", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "I went home. She stayed at work. We met later.",
                &[
                    ("I", "PRON"),
                    (" ", "X"),
                    ("went", "VERB"),
                    (" ", "X"),
                    ("home", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("She", "PRON"),
                    (" ", "X"),
                    ("stayed", "VERB"),
                    (" ", "X"),
                    ("at", "ADP"),
                    (" ", "X"),
                    ("work", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("We", "PRON"),
                    (" ", "X"),
                    ("met", "VERB"),
                    (" ", "X"),
                    ("later", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "We met Ed. They left with Dr. Hill.",
                &[
                    ("We", "PRON"),
                    (" ", "X"),
                    ("met", "VERB"),
                    (" ", "X"),
                    ("Ed", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("They", "PRON"),
                    (" ", "X"),
                    ("left", "VERB"),
                    (" ", "X"),
                    ("with", "ADP"),
                    (" ", "X"),
                    ("Dr.", "PROPN"),
                    (" ", "X"),
                    ("Hill", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_thai_two_stage() {
    // Pins the current output of thai_pos.model (issue #332), trained on the
    // space-preserving TSV corpus like the Korean and English models.
    let segmenter = segmenter(Language::Thai, "thai_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น",
                &[
                    ("วัน", "NOUN"),
                    ("นี้", "DET"),
                    ("อากาศ", "NOUN"),
                    ("ดี", "VERB"),
                    ("มาก", "ADV"),
                    (" ", "X"),
                    ("ฉัน", "PRON"),
                    ("จะ", "AUX"),
                    ("ไป", "VERB"),
                    ("เดิน", "VERB"),
                    ("เล่น", "VERB"),
                ],
            ),
            (
                "กรุงเทพฯ เป็นเมืองหลวงของประเทศไทย",
                &[
                    ("กรุงเทพ", "PROPN"),
                    ("ฯ", "PUNCT"),
                    (" ", "X"),
                    ("เป็น", "VERB"),
                    ("เมือง", "NOUN"),
                    ("หลวง", "ADJ"),
                    ("ของ", "ADP"),
                    ("ประเทศ", "NOUN"),
                    ("ไทย", "PROPN"),
                ],
            ),
            (
                "ราคา 1,000 บาท หรือ ๑๐๐๐ บาท",
                &[
                    ("ราคา", "NOUN"),
                    (" ", "X"),
                    ("1,000", "NUM"),
                    (" ", "X"),
                    ("บาท", "NOUN"),
                    (" ", "X"),
                    ("หรือ", "CCONJ"),
                    (" ", "X"),
                    ("๑๐๐๐", "NUM"),
                    (" ", "X"),
                    ("บาท", "NOUN"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_classical_chinese_two_stage() {
    // Pins the current output of classical_chinese_pos.model (issue #334).
    // Its training text has almost no punctuation (5 words tagged PUNCT in
    // the UD Classical_Chinese-Kyoto train split), so the punctuated case
    // pins the tags it gives punctuation now.
    let segmenter = segmenter(Language::ClassicalChinese, "classical_chinese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "學而時習之不亦說乎",
                &[
                    ("學", "VERB"),
                    ("而", "CCONJ"),
                    ("時", "NOUN"),
                    ("習", "VERB"),
                    ("之", "SCONJ"),
                    ("不", "ADV"),
                    ("亦", "ADV"),
                    ("說", "VERB"),
                    ("乎", "PART"),
                ],
            ),
            (
                "子曰君子不器",
                &[("子", "NOUN"), ("曰", "VERB"), ("君子", "NOUN"), ("不", "ADV"), ("器", "NOUN")],
            ),
            (
                "夏禹名曰文命",
                &[
                    ("夏", "PROPN"),
                    ("禹", "PROPN"),
                    ("名", "NOUN"),
                    ("曰", "VERB"),
                    ("文", "PROPN"),
                    ("命", "NOUN"),
                ],
            ),
            (
                "子曰：「學而不思則罔。」",
                &[
                    ("子", "NOUN"),
                    ("曰", "VERB"),
                    ("：", "VERB"),
                    ("「", "VERB"),
                    ("學", "VERB"),
                    ("而", "CCONJ"),
                    ("不", "ADV"),
                    ("思", "VERB"),
                    ("則", "ADV"),
                    ("罔", "VERB"),
                    ("。", "VERB"),
                    ("」", "VERB"),
                ],
            ),
            ("仁", &[("仁", "NOUN")]),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_latin_words_in_chinese_and_cantonese() {
    // Pins words and names in Latin letters (issue #594).
    let chinese = segmenter(Language::Chinese, "chinese_pos.model");
    assert_segment_with_pos(
        &chinese,
        &[
            (
                "我在Microsoft工作。",
                &[
                    ("我", "PRON"),
                    ("在", "ADP"),
                    ("Microsoft", "X"),
                    ("工作", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "Michael J. Fox是演员。",
                &[
                    ("Michael", "X"),
                    (" ", "X"),
                    ("J.", "X"),
                    (" ", "X"),
                    ("Fox", "X"),
                    ("是", "AUX"),
                    ("演员", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
        ],
    );
    let cantonese = segmenter(Language::Cantonese, "cantonese_pos.model");
    assert_segment_with_pos(
        &cantonese,
        &[
            (
                "我喺Microsoft返工。",
                &[
                    ("我", "PRON"),
                    ("喺", "ADP"),
                    ("Microsoft", "X"),
                    ("返工", "VERB"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "我喺Starbucks做嘢。",
                &[
                    ("我", "PRON"),
                    ("喺", "ADP"),
                    ("Starbucks", "X"),
                    ("做", "VERB"),
                    ("嘢", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "Michael J. Fox係演員。",
                &[
                    ("Michael", "X"),
                    (" ", "X"),
                    ("J.", "X"),
                    (" ", "X"),
                    ("Fox", "X"),
                    ("係", "AUX"),
                    ("演員", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
        ],
    );
}

#[test]
fn golden_segment_with_pos_cantonese_two_stage() {
    // Pins the current output of cantonese_pos.model (issue #382).
    let segmenter = segmenter(Language::Cantonese, "cantonese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "我哋今日去飲茶。",
                &[
                    ("我哋", "PRON"),
                    ("今日", "NOUN"),
                    ("去", "VERB"),
                    ("飲茶", "VERB"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "佢唔係我嘅朋友。",
                &[
                    ("佢", "PRON"),
                    ("唔", "ADV"),
                    ("係", "AUX"),
                    ("我", "PRON"),
                    ("嘅", "PART"),
                    ("朋友", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            (
                "你食咗飯未呀？",
                &[
                    ("你", "PRON"),
                    ("食", "VERB"),
                    ("咗", "AUX"),
                    ("飯", "NOUN"),
                    ("未", "ADV"),
                    ("呀", "PART"),
                    ("？", "PUNCT"),
                ],
            ),
            (
                "呢個係咪你㗎？",
                &[
                    ("呢個", "PRON"),
                    ("係咪", "AUX"),
                    ("你", "PRON"),
                    ("㗎", "PART"),
                    ("？", "PUNCT"),
                ],
            ),
            (
                "立法會今日討論房屋問題。",
                &[
                    ("立法會", "NOUN"),
                    ("今日", "NOUN"),
                    ("討論", "NOUN"),
                    ("房屋", "NOUN"),
                    ("問題", "NOUN"),
                    ("。", "PUNCT"),
                ],
            ),
            // Edge case: a single character.
            ("嘅", &[("嘅", "PART")]),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_vietnamese_two_stage() {
    // Pins the current output of vietnamese_pos.model (issue #333). Its
    // stage 1 decides the two gaps of a space one by one; the spaces at the
    // edges and in runs are tokens of their own.
    let segmenter = segmenter(Language::Vietnamese, "vietnamese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "Tôi là sinh viên trường Đại học Bách khoa Hà Nội.",
                &[
                    ("Tôi", "PRON"),
                    (" ", "X"),
                    ("là", "AUX"),
                    (" ", "X"),
                    ("sinh viên", "NOUN"),
                    (" ", "X"),
                    ("trường", "NOUN"),
                    (" ", "X"),
                    ("Đại học", "NOUN"),
                    (" ", "X"),
                    ("Bách khoa", "PROPN"),
                    (" ", "X"),
                    ("Hà Nội", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Ngày 2 tháng 9 năm 1945, Việt Nam tuyên bố độc lập.",
                &[
                    ("Ngày", "NOUN"),
                    (" ", "X"),
                    ("2", "NUM"),
                    (" ", "X"),
                    ("tháng", "NOUN"),
                    (" ", "X"),
                    ("9", "NUM"),
                    (" ", "X"),
                    ("năm", "NOUN"),
                    (" ", "X"),
                    ("1945", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("Việt Nam", "PROPN"),
                    (" ", "X"),
                    ("tuyên bố", "VERB"),
                    (" ", "X"),
                    ("độc lập", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            (
                " Hà  Nội ",
                &[(" ", "X"), ("Hà", "PROPN"), (" ", "X"), (" ", "X"), ("Nội", "NOUN"), (" ", "X")],
            ),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            (
                "Thọ cần giấu Thu cuộc gặp gỡ hôm nay. Sáng hôm sau, Cường gặp riêng Thọ.",
                &[
                    ("Thọ", "NOUN"),
                    (" ", "X"),
                    ("cần", "AUX"),
                    (" ", "X"),
                    ("giấu", "VERB"),
                    (" ", "X"),
                    ("Thu", "PROPN"),
                    (" ", "X"),
                    ("cuộc", "NOUN"),
                    (" ", "X"),
                    ("gặp gỡ", "VERB"),
                    (" ", "X"),
                    ("hôm nay", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Sáng", "NOUN"),
                    (" ", "X"),
                    ("hôm", "NOUN"),
                    (" ", "X"),
                    ("sau", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("Cường", "PROPN"),
                    (" ", "X"),
                    ("gặp", "VERB"),
                    (" ", "X"),
                    ("riêng", "ADJ"),
                    (" ", "X"),
                    ("Thọ", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

// ---------------------------------------------------------------------------
// Model file round-trip: load -> save -> load must preserve predictions.
// Guards the on-disk model format compatibility across refactoring.
// ---------------------------------------------------------------------------

#[test]
fn golden_segment_with_pos_lao_two_stage() {
    // Pins the current output of lao_pos.model (issue #388), trained on
    // the space-preserving TSV corpus of HVULao_NLP with its tags mapped to
    // UPOS.
    let segmenter = segmenter(Language::Lao, "lao_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "ມື້ນີ້ອາກາດດີຫຼາຍ ຂ້ອຍຈະໄປຫຼິ້ນ",
                &[
                    ("ມື້ນີ້", "NOUN"),
                    ("ອາກາດ", "NOUN"),
                    ("ດີ", "ADJ"),
                    ("ຫຼາຍ", "ADJ"),
                    (" ", "X"),
                    ("ຂ້ອຍ", "PRON"),
                    ("ຈະ", "AUX"),
                    ("ໄປ", "VERB"),
                    ("ຫຼິ້ນ", "VERB"),
                ],
            ),
            (
                "ວຽງຈັນ ເປັນນະຄອນຫຼວງຂອງປະເທດລາວ",
                &[
                    ("ວຽງຈັນ", "NOUN"),
                    (" ", "X"),
                    ("ເປັນ", "VERB"),
                    ("ນະຄອນຫຼວງ", "NOUN"),
                    ("ຂອງ", "ADP"),
                    ("ປະເທດ", "NOUN"),
                    ("ລາວ", "PRON"),
                ],
            ),
            // Names and words in Latin letters (issue #598).
            (
                "ຂ້ອຍມັກ Michael J. Fox",
                &[
                    ("ຂ້ອຍ", "PRON"),
                    ("ມັກ", "VERB"),
                    (" ", "X"),
                    ("Michael", "NOUN"),
                    (" ", "X"),
                    ("J.", "NOUN"),
                    (" ", "X"),
                    ("Fox", "NOUN"),
                ],
            ),
            (
                "ຂ້ອຍໃຊ້ JavaScript",
                &[("ຂ້ອຍ", "PRON"), ("ໃຊ້", "VERB"), (" ", "X"), ("JavaScript", "NOUN")],
            ),
            (
                "ງານ SEA Games 31",
                &[
                    ("ງານ", "NOUN"),
                    (" ", "X"),
                    ("SEA", "NOUN"),
                    (" ", "X"),
                    ("Games", "NOUN"),
                    (" ", "X"),
                    ("31", "NUM"),
                ],
            ),
            (
                "ລາຄາ 1,000 ກີບ ຫຼື ໑໐໐໐ ກີບ",
                &[
                    ("ລາຄາ", "NOUN"),
                    (" ", "X"),
                    ("1,000", "NUM"),
                    (" ", "X"),
                    ("ກີບ", "ADJ"),
                    (" ", "X"),
                    ("ຫຼື", "CCONJ"),
                    (" ", "X"),
                    ("໑໐໐໐", "NUM"),
                    (" ", "X"),
                    ("ກີບ", "ADJ"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_french_two_stage() {
    // Pins the current output of french_pos.model (issue #437), trained
    // like french.model on the space-preserving TSV corpora. A contraction
    // such as `du` (`de` + `le`) is one token with the tag of its first
    // word, as in the corpus.
    let segmenter = segmenter(Language::French, "french_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "Le prix du pain a augmenté.",
                &[
                    ("Le", "DET"),
                    (" ", "X"),
                    ("prix", "NOUN"),
                    (" ", "X"),
                    ("du", "ADP"),
                    (" ", "X"),
                    ("pain", "NOUN"),
                    (" ", "X"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("augmenté", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "L’école est fermée aujourd’hui.",
                &[
                    ("L’", "DET"),
                    ("école", "NOUN"),
                    (" ", "X"),
                    ("est", "AUX"),
                    (" ", "X"),
                    ("fermée", "VERB"),
                    (" ", "X"),
                    ("aujourd’hui", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Il a dit\u{00A0}:\u{00A0}«\u{00A0}Bonjour\u{202F}!\u{00A0}»",
                &[
                    ("Il", "PRON"),
                    (" ", "X"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("dit", "VERB"),
                    ("\u{00A0}", "X"),
                    (":", "PUNCT"),
                    ("\u{00A0}", "X"),
                    ("«", "PUNCT"),
                    ("\u{00A0}", "X"),
                    ("Bonjour", "INTJ"),
                    ("\u{202F}", "X"),
                    ("!", "PUNCT"),
                    ("\u{00A0}", "X"),
                    ("»", "PUNCT"),
                ],
            ),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            // `M.` keeps its period.
            (
                "M. Dupont n'est pas venu. Je ne le vois plus. Il pleut.",
                &[
                    ("M.", "NOUN"),
                    (" ", "X"),
                    ("Dupont", "PROPN"),
                    (" ", "X"),
                    ("n'", "ADV"),
                    ("est", "AUX"),
                    (" ", "X"),
                    ("pas", "ADV"),
                    (" ", "X"),
                    ("venu", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Je", "PRON"),
                    (" ", "X"),
                    ("ne", "ADV"),
                    (" ", "X"),
                    ("le", "DET"),
                    (" ", "X"),
                    ("vois", "VERB"),
                    (" ", "X"),
                    ("plus", "ADV"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Il", "PRON"),
                    (" ", "X"),
                    ("pleut", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_classical_tibetan_two_stage() {
    // Pins the current output of classical_tibetan_pos.model (issue #416),
    // trained on the same texts as classical_tibetan.model.
    let segmenter = segmenter(Language::ClassicalTibetan, "classical_tibetan_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།",
                &[
                    ("འདི་", "DET"),
                    ("སྐད་", "NOUN"),
                    ("བདག་", "PRON"),
                    ("གིས་", "ADP"),
                    ("ཐོས་པ", "VERB"),
                    ("འི་", "ADP"),
                    ("དུས་", "NOUN"),
                    ("གཅིག་", "NUM"),
                    ("ན", "ADP"),
                    ("།", "PUNCT"),
                ],
            ),
            (
                "སངས་རྒྱས་ལ་ཕྱག་འཚལ་ལོ། །",
                &[
                    ("སངས་རྒྱས་", "NOUN"),
                    ("ལ་", "ADP"),
                    ("ཕྱག་", "NOUN"),
                    ("འཚལ་", "VERB"),
                    ("ལོ", "PART"),
                    ("།", "PUNCT"),
                    (" ", "X"),
                    ("།", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_spanish_two_stage() {
    // Pins the current output of spanish_pos.model (issue #474), trained
    // like spanish.model on the space-preserving TSV corpora. `al` (`a` +
    // `el`) and `del` (`de` + `el`) are one token each with the tag of
    // their first word, as in the corpus.
    let segmenter = segmenter(Language::Spanish, "spanish_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "Voy a comprarlo mañana.",
                &[
                    ("Voy", "VERB"),
                    (" ", "X"),
                    ("a", "ADP"),
                    (" ", "X"),
                    ("comprar", "VERB"),
                    ("lo", "PRON"),
                    (" ", "X"),
                    ("mañana", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "El niño está situándose al lado del árbol.",
                &[
                    ("El", "DET"),
                    (" ", "X"),
                    ("niño", "NOUN"),
                    (" ", "X"),
                    ("está", "AUX"),
                    (" ", "X"),
                    ("situándo", "VERB"),
                    ("se", "PRON"),
                    (" ", "X"),
                    ("al", "ADP"),
                    (" ", "X"),
                    ("lado", "NOUN"),
                    (" ", "X"),
                    ("del", "ADP"),
                    (" ", "X"),
                    ("árbol", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "El 40\u{00A0}% de los 10\u{202F}000 vecinos votó en 2010.",
                &[
                    ("El", "DET"),
                    (" ", "X"),
                    ("40", "NUM"),
                    ("\u{00A0}", "X"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("de", "ADP"),
                    (" ", "X"),
                    ("los", "DET"),
                    (" ", "X"),
                    ("10\u{202F}000", "NUM"),
                    (" ", "X"),
                    ("vecinos", "NOUN"),
                    (" ", "X"),
                    ("votó", "VERB"),
                    (" ", "X"),
                    ("en", "ADP"),
                    (" ", "X"),
                    ("2010", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Sentences inside a line: each keeps its final period apart
            // (issue #501).
            // `Sr.` keeps its period.
            (
                "Vino con Rita. El Sr. López no quiso ninguna. Llueve.",
                &[
                    ("Vino", "PROPN"),
                    (" ", "X"),
                    ("con", "ADP"),
                    (" ", "X"),
                    ("Rita", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("El", "DET"),
                    (" ", "X"),
                    ("Sr.", "NOUN"),
                    (" ", "X"),
                    ("López", "PROPN"),
                    (" ", "X"),
                    ("no", "ADV"),
                    (" ", "X"),
                    ("quiso", "VERB"),
                    (" ", "X"),
                    ("ninguna", "PRON"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Llueve", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Ayer llegaron a Gex. Después vino el Dr. Ruiz.",
                &[
                    ("Ayer", "ADV"),
                    (" ", "X"),
                    ("llegaron", "VERB"),
                    (" ", "X"),
                    ("a", "ADP"),
                    (" ", "X"),
                    ("Gex", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Después", "ADV"),
                    (" ", "X"),
                    ("vino", "VERB"),
                    (" ", "X"),
                    ("el", "DET"),
                    (" ", "X"),
                    ("Dr.", "NOUN"),
                    (" ", "X"),
                    ("Ruiz", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Vive en la Av. Libertador.",
                &[
                    ("Vive", "VERB"),
                    (" ", "X"),
                    ("en", "ADP"),
                    (" ", "X"),
                    ("la", "DET"),
                    (" ", "X"),
                    ("Av.", "NOUN"),
                    (" ", "X"),
                    ("Libertador", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "El disco Vol. 2 salió ayer.",
                &[
                    ("El", "DET"),
                    (" ", "X"),
                    ("disco", "NOUN"),
                    (" ", "X"),
                    ("Vol.", "NOUN"),
                    (" ", "X"),
                    ("2", "NUM"),
                    (" ", "X"),
                    ("salió", "VERB"),
                    (" ", "X"),
                    ("ayer", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_portuguese_two_stage() {
    // Pins the current output of portuguese_pos.model (issue #465), trained
    // like portuguese.model on the space-preserving TSV corpora. A token
    // such as `na` (`em` + `a`) has the tag of its first word, as in the
    // corpus, and a pronoun after a hyphen has its own.
    let segmenter = segmenter(Language::Portuguese, "portuguese_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            (
                "Ela tornou-se médica em 2010.",
                &[
                    ("Ela", "PRON"),
                    (" ", "X"),
                    ("tornou", "VERB"),
                    ("-se", "PRON"),
                    (" ", "X"),
                    ("médica", "ADJ"),
                    (" ", "X"),
                    ("em", "ADP"),
                    (" ", "X"),
                    ("2010", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "A situação do médico é difícil.",
                &[
                    ("A", "DET"),
                    (" ", "X"),
                    ("situação", "NOUN"),
                    (" ", "X"),
                    ("do", "ADP"),
                    (" ", "X"),
                    ("médico", "NOUN"),
                    (" ", "X"),
                    ("é", "AUX"),
                    (" ", "X"),
                    ("difícil", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Vou ao mercado comprá-lo amanhã.",
                &[
                    ("Vou", "AUX"),
                    (" ", "X"),
                    ("a", "ADP"),
                    ("o", "DET"),
                    (" ", "X"),
                    ("mercado", "NOUN"),
                    (" ", "X"),
                    ("comprá", "VERB"),
                    ("-lo", "PRON"),
                    (" ", "X"),
                    ("amanhã", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Disse-lhe a verdade na sexta-feira à noite.",
                &[
                    ("Disse", "VERB"),
                    ("-lhe", "PRON"),
                    (" ", "X"),
                    ("a", "DET"),
                    (" ", "X"),
                    ("verdade", "NOUN"),
                    (" ", "X"),
                    ("na", "ADP"),
                    (" ", "X"),
                    ("sexta-feira", "NOUN"),
                    (" ", "X"),
                    ("à", "ADP"),
                    (" ", "X"),
                    ("noite", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "O Sr. Silva chegou. Ele trouxe os livros.",
                &[
                    ("O", "DET"),
                    (" ", "X"),
                    ("Sr.", "NOUN"),
                    (" ", "X"),
                    ("Silva", "PROPN"),
                    (" ", "X"),
                    ("chegou", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Ele", "PRON"),
                    (" ", "X"),
                    ("trouxe", "VERB"),
                    (" ", "X"),
                    ("os", "DET"),
                    (" ", "X"),
                    ("livros", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Ontem vimos Li. Depois chegou o Dr. Costa.",
                &[
                    ("Ontem", "ADV"),
                    (" ", "X"),
                    ("vimos", "NOUN"),
                    (" ", "X"),
                    ("Li", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Depois", "ADV"),
                    (" ", "X"),
                    ("chegou", "VERB"),
                    (" ", "X"),
                    ("o", "DET"),
                    (" ", "X"),
                    ("Dr.", "NOUN"),
                    (" ", "X"),
                    ("Costa", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Falou com o Mr. Smith.",
                &[
                    ("Falou", "VERB"),
                    (" ", "X"),
                    ("com", "ADP"),
                    (" ", "X"),
                    ("o", "DET"),
                    (" ", "X"),
                    ("Mr.", "NOUN"),
                    (" ", "X"),
                    ("Smith", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Trabalha na Smith Co. de Boston.",
                &[
                    ("Trabalha", "VERB"),
                    (" ", "X"),
                    ("na", "ADP"),
                    (" ", "X"),
                    ("Smith", "PROPN"),
                    (" ", "X"),
                    ("Co.", "NOUN"),
                    (" ", "X"),
                    ("de", "ADP"),
                    (" ", "X"),
                    ("Boston", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_russian_two_stage() {
    // Pins the current output of russian_pos.model (issue #467), trained on
    // the same corpus as russian.model.
    let segmenter = segmenter(Language::Russian, "russian_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A name, a year and a sentence end.
            (
                "Он родился в 1990 году в Москве.",
                &[
                    ("Он", "PRON"),
                    (" ", "X"),
                    ("родился", "VERB"),
                    (" ", "X"),
                    ("в", "ADP"),
                    (" ", "X"),
                    ("1990", "ADJ"),
                    (" ", "X"),
                    ("году", "NOUN"),
                    (" ", "X"),
                    ("в", "ADP"),
                    (" ", "X"),
                    ("Москве", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Words with a hyphen stay whole.
            (
                "Кто-то пришёл из-за угла.",
                &[
                    ("Кто-то", "PRON"),
                    (" ", "X"),
                    ("пришёл", "VERB"),
                    (" ", "X"),
                    ("из-за", "ADP"),
                    (" ", "X"),
                    ("угла", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Guillemets, and a dash after a no-break space.
            (
                "«Да»,\u{00A0}— сказал он.",
                &[
                    ("«", "PUNCT"),
                    ("Да", "PART"),
                    ("»", "PUNCT"),
                    (",", "PUNCT"),
                    ("\u{00A0}", "X"),
                    ("—", "PUNCT"),
                    (" ", "X"),
                    ("сказал", "VERB"),
                    (" ", "X"),
                    ("он", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations of an address keep their periods.
            (
                "Он живёт на ул. Ленина, д. 5, кв. 12.",
                &[
                    ("Он", "PRON"),
                    (" ", "X"),
                    ("живёт", "VERB"),
                    (" ", "X"),
                    ("на", "ADP"),
                    (" ", "X"),
                    ("ул.", "NOUN"),
                    (" ", "X"),
                    ("Ленина", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("д.", "ADV"),
                    (" ", "X"),
                    ("5", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("кв.", "ADJ"),
                    (" ", "X"),
                    ("12", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // A title before a name, and two sentences.
            (
                "Пришёл проф. Иванов. Она ушла.",
                &[
                    ("Пришёл", "VERB"),
                    (" ", "X"),
                    ("проф.", "NOUN"),
                    (" ", "X"),
                    ("Иванов", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Она", "PRON"),
                    (" ", "X"),
                    ("ушла", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Initials, and an abbreviation at the end of the sentence.
            (
                "А. С. Пушкин родился в Москве в 1799 г.",
                &[
                    ("А.", "PROPN"),
                    (" ", "X"),
                    ("С.", "PROPN"),
                    (" ", "X"),
                    ("Пушкин", "PROPN"),
                    (" ", "X"),
                    ("родился", "VERB"),
                    (" ", "X"),
                    ("в", "ADP"),
                    (" ", "X"),
                    ("Москве", "PROPN"),
                    (" ", "X"),
                    ("в", "ADP"),
                    (" ", "X"),
                    ("1799", "ADJ"),
                    (" ", "X"),
                    ("г.", "NOUN"),
                ],
            ),
            // Latin letters and the numero sign.
            (
                "Компания Google купила № 7.",
                &[
                    ("Компания", "NOUN"),
                    (" ", "X"),
                    ("Google", "X"),
                    (" ", "X"),
                    ("купила", "VERB"),
                    (" ", "X"),
                    ("№", "SYM"),
                    (" ", "X"),
                    ("7", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations of one letter, of places, after a word.
            (
                "Они были на о. Валаам и на р. Волга.",
                &[
                    ("Они", "PRON"),
                    (" ", "X"),
                    ("были", "AUX"),
                    (" ", "X"),
                    ("на", "ADP"),
                    (" ", "X"),
                    ("о.", "NOUN"),
                    (" ", "X"),
                    ("Валаам", "PROPN"),
                    (" ", "X"),
                    ("и", "CCONJ"),
                    (" ", "X"),
                    ("на", "ADP"),
                    (" ", "X"),
                    ("р.", "NOUN"),
                    (" ", "X"),
                    ("Волга", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_german_two_stage() {
    // Pins the current output of german_pos.model (issue #439), trained on
    // the same corpus as german.model.
    let segmenter = segmenter(Language::German, "german_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // An ordinal, a year and a sentence end.
            (
                "Sie kam am 3. Mai 1990 nach Köln.",
                &[
                    ("Sie", "PRON"),
                    (" ", "X"),
                    ("kam", "VERB"),
                    (" ", "X"),
                    ("am", "ADP"),
                    (" ", "X"),
                    ("3.", "ADJ"),
                    (" ", "X"),
                    ("Mai", "NOUN"),
                    (" ", "X"),
                    ("1990", "NUM"),
                    (" ", "X"),
                    ("nach", "ADP"),
                    (" ", "X"),
                    ("Köln", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // The parts of a compound, and one with a part left out.
            (
                "Der US-Präsident lobte die Nord- und Ostseeküste.",
                &[
                    ("Der", "DET"),
                    (" ", "X"),
                    ("US", "PROPN"),
                    ("-", "PUNCT"),
                    ("Präsident", "NOUN"),
                    (" ", "X"),
                    ("lobte", "VERB"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("Nord", "NOUN"),
                    ("-", "PUNCT"),
                    (" ", "X"),
                    ("und", "CCONJ"),
                    (" ", "X"),
                    ("Ostseeküste", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks and a dash.
            (
                "„Ja“, sagte sie – und ging.",
                &[
                    ("„", "PUNCT"),
                    ("Ja", "PROPN"),
                    ("“", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("sagte", "VERB"),
                    (" ", "X"),
                    ("sie", "PRON"),
                    (" ", "X"),
                    ("–", "PUNCT"),
                    (" ", "X"),
                    ("und", "CCONJ"),
                    (" ", "X"),
                    ("ging", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations, two of them of two words.
            (
                "Sie nahm z. B. Öl bzw. Butter, d. h. ca. 50 g Fett.",
                &[
                    ("Sie", "PRON"),
                    (" ", "X"),
                    ("nahm", "VERB"),
                    (" ", "X"),
                    ("z.", "ADP"),
                    (" ", "X"),
                    ("B.", "X"),
                    (" ", "X"),
                    ("Öl", "NOUN"),
                    (" ", "X"),
                    ("bzw.", "CCONJ"),
                    (" ", "X"),
                    ("Butter", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("d.", "ADP"),
                    (" ", "X"),
                    ("h.", "ADP"),
                    (" ", "X"),
                    ("ca.", "ADV"),
                    (" ", "X"),
                    ("50", "NUM"),
                    (" ", "X"),
                    ("g", "NOUN"),
                    (" ", "X"),
                    ("Fett", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // A century, a title and a ruler.
            (
                "Im 19. Jahrhundert kam Dr. Müller zu Friedrich II. nach Preußen.",
                &[
                    ("Im", "ADP"),
                    (" ", "X"),
                    ("19.", "ADJ"),
                    (" ", "X"),
                    ("Jahrhundert", "NOUN"),
                    (" ", "X"),
                    ("kam", "VERB"),
                    (" ", "X"),
                    ("Dr.", "NOUN"),
                    (" ", "X"),
                    ("Müller", "PROPN"),
                    (" ", "X"),
                    ("zu", "ADP"),
                    (" ", "X"),
                    ("Friedrich", "PROPN"),
                    (" ", "X"),
                    ("II.", "PROPN"),
                    (" ", "X"),
                    ("nach", "ADP"),
                    (" ", "X"),
                    ("Preußen", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences, the first of which ends with a number.
            (
                "Er kam im Jahr 1990. Dann ging er.",
                &[
                    ("Er", "PRON"),
                    (" ", "X"),
                    ("kam", "VERB"),
                    (" ", "X"),
                    ("im", "ADP"),
                    (" ", "X"),
                    ("Jahr", "NOUN"),
                    (" ", "X"),
                    ("1990", "NUM"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Dann", "ADV"),
                    (" ", "X"),
                    ("ging", "VERB"),
                    (" ", "X"),
                    ("er", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // Amounts.
            (
                "Es kostet 1.200,50 € oder 5 % mehr.",
                &[
                    ("Es", "PRON"),
                    (" ", "X"),
                    ("kostet", "VERB"),
                    (" ", "X"),
                    ("1.200,50", "NUM"),
                    (" ", "X"),
                    ("€", "NOUN"),
                    (" ", "X"),
                    ("oder", "CCONJ"),
                    (" ", "X"),
                    ("5", "NUM"),
                    (" ", "X"),
                    ("%", "NOUN"),
                    (" ", "X"),
                    ("mehr", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A range of years and a name with hyphens.
            (
                "Von 1990–1995 lebte sie in der Karl-Marx-Straße.",
                &[
                    ("Von", "ADP"),
                    (" ", "X"),
                    ("1990–1995", "NUM"),
                    (" ", "X"),
                    ("lebte", "VERB"),
                    (" ", "X"),
                    ("sie", "PRON"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("der", "DET"),
                    (" ", "X"),
                    ("Karl", "PROPN"),
                    ("-", "PUNCT"),
                    ("Marx", "PROPN"),
                    ("-", "PUNCT"),
                    ("Straße", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Er sah Jo. Dann kam Dr. Kohl.",
                &[
                    ("Er", "PRON"),
                    (" ", "X"),
                    ("sah", "VERB"),
                    (" ", "X"),
                    ("Jo", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Dann", "ADV"),
                    (" ", "X"),
                    ("kam", "VERB"),
                    (" ", "X"),
                    ("Dr.", "NOUN"),
                    (" ", "X"),
                    ("Kohl", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // After a year, `n.` was cut by half of the POS models of eight seeds
            // (issue #536).
            (
                "Er starb um 150 n. Chr. in Rom.",
                &[
                    ("Er", "PRON"),
                    (" ", "X"),
                    ("starb", "VERB"),
                    (" ", "X"),
                    ("um", "ADP"),
                    (" ", "X"),
                    ("150", "NUM"),
                    (" ", "X"),
                    ("n.", "ADP"),
                    (" ", "X"),
                    ("Chr.", "PROPN"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("Rom", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Models cut these before they were among the abbreviations (issue #536).
            (
                "Hier spielt Köln vs. Bonn.",
                &[
                    ("Hier", "ADV"),
                    (" ", "X"),
                    ("spielt", "VERB"),
                    (" ", "X"),
                    ("Köln", "PROPN"),
                    (" ", "X"),
                    ("vs.", "ADP"),
                    (" ", "X"),
                    ("Bonn", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Heute kam die Fa. Meier.",
                &[
                    ("Heute", "ADV"),
                    (" ", "X"),
                    ("kam", "VERB"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("Fa.", "NOUN"),
                    (" ", "X"),
                    ("Meier", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_persian_two_stage() {
    // Pins the current output of persian_pos.model (issue #463), trained on
    // the same corpus as persian.model.
    let segmenter = segmenter(Language::Persian, "persian_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // Attached pronouns: one after a word, and one after a non-joiner.
            (
                "کتابش را در خانه\u{200C}اش گذاشت.",
                &[
                    ("کتاب", "NOUN"),
                    ("ش", "PRON"),
                    (" ", "X"),
                    ("را", "ADP"),
                    (" ", "X"),
                    ("در", "ADP"),
                    (" ", "X"),
                    ("خانه\u{200C}", "NOUN"),
                    ("اش", "PRON"),
                    (" ", "X"),
                    ("گذاشت", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Attached copulas, with the marks of a question.
            (
                "این چیست؟ کتابم کجاست؟",
                &[
                    ("این", "DET"),
                    (" ", "X"),
                    ("چی", "PRON"),
                    ("ست", "AUX"),
                    ("؟", "PUNCT"),
                    (" ", "X"),
                    ("کتابم", "NOUN"),
                    (" ", "X"),
                    ("کجا", "PRON"),
                    ("ست", "AUX"),
                    ("؟", "PUNCT"),
                ],
            ),
            // Words that end like an attached pronoun.
            (
                "دانش و ویرایش با گرایش او فرق دارد.",
                &[
                    ("دانش", "NOUN"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    (" ", "X"),
                    ("ویرایش", "NOUN"),
                    (" ", "X"),
                    ("با", "ADP"),
                    (" ", "X"),
                    ("گرایش", "NOUN"),
                    (" ", "X"),
                    ("او", "PRON"),
                    (" ", "X"),
                    ("فرق", "NOUN"),
                    (" ", "X"),
                    ("دارد", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Verbs and a plural with a non-joiner.
            (
                "بچه\u{200C}ها می\u{200C}خواهند به مدرسه بروند.",
                &[
                    ("بچه\u{200C}ها", "NOUN"),
                    (" ", "X"),
                    ("می\u{200C}خواهند", "VERB"),
                    (" ", "X"),
                    ("به", "ADP"),
                    (" ", "X"),
                    ("مدرسه", "NOUN"),
                    (" ", "X"),
                    ("بروند", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks, a comma and a semicolon.
            (
                "«بله»، او گفت؛ و رفت.",
                &[
                    ("«", "PUNCT"),
                    ("بله", "INTJ"),
                    ("»", "PUNCT"),
                    ("،", "PUNCT"),
                    (" ", "X"),
                    ("او", "PRON"),
                    (" ", "X"),
                    ("گفت", "VERB"),
                    ("؛", "PUNCT"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    (" ", "X"),
                    ("رفت", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // The digits, a decimal and a thousands separator, and a percent sign.
            (
                "قیمت آن ۱۲٫۵٪ بیشتر از ۱٬۰۰۰ ریال است.",
                &[
                    ("قیمت", "NOUN"),
                    (" ", "X"),
                    ("آن", "PRON"),
                    (" ", "X"),
                    ("۱۲٫۵", "NOUN"),
                    ("٪", "PUNCT"),
                    (" ", "X"),
                    ("بیشتر", "ADJ"),
                    (" ", "X"),
                    ("از", "ADP"),
                    (" ", "X"),
                    ("۱٬۰۰۰", "NOUN"),
                    (" ", "X"),
                    ("ریال", "NOUN"),
                    (" ", "X"),
                    ("است", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // The Arabic letters for yeh and kaf.
            (
                "كتابش را علي به من داد.",
                &[
                    ("كتاب", "NOUN"),
                    ("ش", "PRON"),
                    (" ", "X"),
                    ("را", "ADP"),
                    (" ", "X"),
                    ("علي", "PROPN"),
                    (" ", "X"),
                    ("به", "ADP"),
                    (" ", "X"),
                    ("من", "PRON"),
                    (" ", "X"),
                    ("داد", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences.
            (
                "چه شد؟ نمی\u{200C}دانم. او رفت.",
                &[
                    ("چه", "DET"),
                    (" ", "X"),
                    ("شد", "VERB"),
                    ("؟", "PUNCT"),
                    (" ", "X"),
                    ("نمی\u{200C}دانم", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("او", "PRON"),
                    (" ", "X"),
                    ("رفت", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // An abbreviation, cut at its periods (see the documentation).
            (
                "در سال ۵۵۰ پ. م. زندگی می\u{200C}کرد.",
                &[
                    ("در", "ADP"),
                    (" ", "X"),
                    ("سال", "NOUN"),
                    (" ", "X"),
                    ("۵۵۰", "NOUN"),
                    (" ", "X"),
                    ("پ", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("م", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("زندگی", "NOUN"),
                    (" ", "X"),
                    ("می\u{200C}کرد", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_indonesian_two_stage() {
    // Pins the current output of indonesian_pos.model (issue #444), trained on
    // the same corpus as indonesian.model.
    let segmenter = segmenter(Language::Indonesian, "indonesian_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // Attached pronouns and particles.
            (
                "Rumahnya besar, tetapi apakah itu rumahmu?",
                &[
                    ("Rumah", "NOUN"),
                    ("nya", "PRON"),
                    (" ", "X"),
                    ("besar", "ADJ"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("tetapi", "CCONJ"),
                    (" ", "X"),
                    ("apa", "ADV"),
                    ("kah", "PART"),
                    (" ", "X"),
                    ("itu", "DET"),
                    (" ", "X"),
                    ("rumah", "NOUN"),
                    ("mu", "PRON"),
                    ("?", "PUNCT"),
                ],
            ),
            // Words that end like them.
            (
                "Mereka bertanya kepada sekolah itu.",
                &[
                    ("Mereka", "PRON"),
                    (" ", "X"),
                    ("bertanya", "VERB"),
                    (" ", "X"),
                    ("kepada", "ADP"),
                    (" ", "X"),
                    ("sekolah", "NOUN"),
                    (" ", "X"),
                    ("itu", "DET"),
                    (".", "PUNCT"),
                ],
            ),
            // Repeated words, one with a pronoun.
            (
                "Anak-anak membaca buku-bukunya.",
                &[
                    ("Anak-anak", "NOUN"),
                    (" ", "X"),
                    ("membaca", "VERB"),
                    (" ", "X"),
                    ("buku-buku", "NOUN"),
                    ("nya", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // A title, initials and a date.
            (
                "Dr. Sutomo dan B.J. Habibie datang pada 3 Mei 1990.",
                &[
                    ("Dr.", "PROPN"),
                    (" ", "X"),
                    ("Sutomo", "PROPN"),
                    (" ", "X"),
                    ("dan", "CCONJ"),
                    (" ", "X"),
                    ("B.J.", "PROPN"),
                    (" ", "X"),
                    ("Habibie", "PROPN"),
                    (" ", "X"),
                    ("datang", "VERB"),
                    (" ", "X"),
                    ("pada", "ADP"),
                    (" ", "X"),
                    ("3", "NUM"),
                    (" ", "X"),
                    ("Mei", "PROPN"),
                    (" ", "X"),
                    ("1990", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences, the first of which ends with a word and a pronoun.
            (
                "Dia menjual rumahnya. Lalu dia pergi.",
                &[
                    ("Dia", "PRON"),
                    (" ", "X"),
                    ("menjual", "VERB"),
                    (" ", "X"),
                    ("rumah", "NOUN"),
                    ("nya", "PRON"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Lalu", "SCONJ"),
                    (" ", "X"),
                    ("dia", "PRON"),
                    (" ", "X"),
                    ("pergi", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A decimal, a percent sign, a thousands separator and a range of years.
            (
                "Harga naik 7,3% menjadi Rp1.500 pada 2008-2012.",
                &[
                    ("Harga", "NOUN"),
                    (" ", "X"),
                    ("naik", "VERB"),
                    (" ", "X"),
                    ("7,3", "NUM"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("menjadi", "VERB"),
                    (" ", "X"),
                    ("Rp", "NOUN"),
                    ("1.500", "NUM"),
                    (" ", "X"),
                    ("pada", "ADP"),
                    (" ", "X"),
                    ("2008", "NUM"),
                    ("-", "PUNCT"),
                    ("2012", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks.
            (
                "“Baiklah,” kata ibuku.",
                &[
                    ("“", "PUNCT"),
                    ("Baik", "CCONJ"),
                    ("lah", "PART"),
                    (",", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("kata", "VERB"),
                    (" ", "X"),
                    ("ibuku", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // A pronoun before a verb is cut off some verbs only (see the documentation).
            (
                "Kulihat dia, lalu kukatakan itu.",
                &[
                    ("Kulihat", "PROPN"),
                    (" ", "X"),
                    ("dia", "PRON"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("lalu", "VERB"),
                    (" ", "X"),
                    ("ku", "PRON"),
                    ("katakan", "VERB"),
                    (" ", "X"),
                    ("itu", "DET"),
                    (".", "PUNCT"),
                ],
            ),
            // An abbreviation, cut at its period (see the documentation).
            (
                "Beras, gula, dll. dijual di pasar.",
                &[
                    ("Beras", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("gula", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("dll", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("dijual", "VERB"),
                    (" ", "X"),
                    ("di", "ADP"),
                    (" ", "X"),
                    ("pasar", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // A short name at the end of a sentence, and a title (issue #536).
            (
                "Dia bertemu Ha. Lalu Dr. Budi datang.",
                &[
                    ("Dia", "PRON"),
                    (" ", "X"),
                    ("bertemu", "VERB"),
                    (" ", "X"),
                    ("Ha", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Lalu", "SCONJ"),
                    (" ", "X"),
                    ("Dr.", "PROPN"),
                    (" ", "X"),
                    ("Budi", "PROPN"),
                    (" ", "X"),
                    ("datang", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations that short names alone made models cut (issue #536).
            (
                "Menurut Bp. Hasan, itu benar.",
                &[
                    ("Menurut", "ADP"),
                    (" ", "X"),
                    ("Bp.", "PROPN"),
                    (" ", "X"),
                    ("Hasan", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("itu", "PRON"),
                    (" ", "X"),
                    ("benar", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            (
                "Ada Pemda Tk. II di sana.",
                &[
                    ("Ada", "VERB"),
                    (" ", "X"),
                    ("Pemda", "PROPN"),
                    (" ", "X"),
                    ("Tk.", "PROPN"),
                    (" ", "X"),
                    ("II", "NUM"),
                    (" ", "X"),
                    ("di", "ADP"),
                    (" ", "X"),
                    ("sana", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_hebrew_two_stage() {
    // Pins the current output of hebrew_pos.model (issue #442), trained on
    // the same corpus as hebrew.model.
    let segmenter = segmenter(Language::Hebrew, "hebrew_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // The article and a preposition, written together with the next word.
            (
                "הילדים הלכו לבית הספר.",
                &[
                    ("ה", "DET"),
                    ("ילדים", "NOUN"),
                    (" ", "X"),
                    ("הלכו", "VERB"),
                    (" ", "X"),
                    ("ל", "ADP"),
                    ("בית", "NOUN"),
                    (" ", "X"),
                    ("ה", "DET"),
                    ("ספר", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Two of them, a word that ends like one, and a pronoun after a preposition.
            (
                "וכשהגיע הביתה, אמר לה: \"שלום!\"",
                &[
                    ("ו", "CCONJ"),
                    ("כש", "SCONJ"),
                    ("הגיע", "VERB"),
                    (" ", "X"),
                    ("הביתה", "ADV"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("אמר", "VERB"),
                    (" ", "X"),
                    ("ל", "ADP"),
                    ("ה", "PRON"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("שלום", "INTJ"),
                    ("!", "PUNCT"),
                    ("\"", "PUNCT"),
                ],
            ),
            // A pronoun after a noun.
            (
                "הוא מכר את ביתו בשנת 2010.",
                &[
                    ("הוא", "PRON"),
                    (" ", "X"),
                    ("מכר", "VERB"),
                    (" ", "X"),
                    ("את", "ADP"),
                    (" ", "X"),
                    ("בית", "NOUN"),
                    ("ו", "PRON"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("שנת", "NOUN"),
                    (" ", "X"),
                    ("2010", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // A word that starts like one with a preposition, and one that the corpus does not have (see the documentation).
            (
                "לשון היא מילה, ומרעידת האדמה נפגעו רבים.",
                &[
                    ("לשון", "NOUN"),
                    (" ", "X"),
                    ("היא", "PRON"),
                    (" ", "X"),
                    ("מילה", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("ו", "CCONJ"),
                    ("מרעידת", "NOUN"),
                    (" ", "X"),
                    ("ה", "DET"),
                    ("אדמה", "NOUN"),
                    (" ", "X"),
                    ("נפגעו", "VERB"),
                    (" ", "X"),
                    ("רבים", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            // An abbreviation with a quotation mark, and with a gershayim.
            (
                "צה\"ל, צה״ל ובצה\"ל.",
                &[
                    ("צה\"ל", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("צה״ל", "PROPN"),
                    (" ", "X"),
                    ("ו", "CCONJ"),
                    ("ב", "ADP"),
                    ("צה\"ל", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // A name with an apostrophe, and a preposition before a number.
            (
                "ג'ון גר בניו יורק מ-1948 עד 1954.",
                &[
                    ("ג'ון", "PROPN"),
                    (" ", "X"),
                    ("גר", "VERB"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("ניו", "PROPN"),
                    (" ", "X"),
                    ("יורק", "PROPN"),
                    (" ", "X"),
                    ("מ", "ADP"),
                    ("-", "PUNCT"),
                    ("1948", "NUM"),
                    (" ", "X"),
                    ("עד", "ADP"),
                    (" ", "X"),
                    ("1954", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // A range of years.
            (
                "בשנים 1948–1954 גר בירושלים.",
                &[
                    ("ב", "ADP"),
                    ("שנים", "NOUN"),
                    (" ", "X"),
                    ("1948", "NUM"),
                    ("–", "SYM"),
                    ("1954", "NUM"),
                    (" ", "X"),
                    ("גר", "VERB"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("ירושלים", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences.
            (
                "הוא הלך הביתה. היא נשארה בעבודה.",
                &[
                    ("הוא", "PRON"),
                    (" ", "X"),
                    ("הלך", "VERB"),
                    (" ", "X"),
                    ("הביתה", "ADV"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("היא", "PRON"),
                    (" ", "X"),
                    ("נשארה", "VERB"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("עבודה", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // A decimal, a percent sign and a thousands separator.
            (
                "המחיר עלה ב-7.3% ל-1,500 שקלים.",
                &[
                    ("ה", "DET"),
                    ("מחיר", "NOUN"),
                    (" ", "X"),
                    ("עלה", "VERB"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("-", "PUNCT"),
                    ("7.3", "NUM"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("ל", "ADP"),
                    ("-", "PUNCT"),
                    ("1,500", "NUM"),
                    (" ", "X"),
                    ("שקלים", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // A maqaf.
            (
                "הבית־ספר נמצא בתל־אביב.",
                &[
                    ("ה", "DET"),
                    ("בית", "NOUN"),
                    ("־", "PUNCT"),
                    ("ספר", "NOUN"),
                    (" ", "X"),
                    ("נמצא", "VERB"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("תל", "PROPN"),
                    ("־", "PUNCT"),
                    ("אביב", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks around an abbreviation and around a word with an article.
            (
                "\"צה\"ל\" ו\"הארץ\" הם שמות.",
                &[
                    ("\"", "PUNCT"),
                    ("צה\"ל", "PROPN"),
                    ("\"", "PUNCT"),
                    (" ", "X"),
                    ("ו", "CCONJ"),
                    ("\"", "PUNCT"),
                    ("ה", "DET"),
                    ("ארץ", "PROPN"),
                    ("\"", "PUNCT"),
                    (" ", "X"),
                    ("הם", "PRON"),
                    (" ", "X"),
                    ("שמות", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // The same letters as one word and as two (see the documentation).
            (
                "הוא אכל בשר. הבשר היה טעים.",
                &[
                    ("הוא", "PRON"),
                    (" ", "X"),
                    ("אכל", "NOUN"),
                    (" ", "X"),
                    ("ב", "ADP"),
                    ("שר", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("ה", "DET"),
                    ("בשר", "NOUN"),
                    (" ", "X"),
                    ("היה", "AUX"),
                    (" ", "X"),
                    ("טעים", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_turkish_two_stage() {
    // Pins the current output of turkish_pos.model (issue #476), trained on
    // the same corpus as turkish.model.
    let segmenter = segmenter(Language::Turkish, "turkish_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A form of the copula after an adjective, and none after a verb.
            (
                "Dün evdeydim, hava güzeldi, kitap okuyordum.",
                &[
                    ("Dün", "NOUN"),
                    (" ", "X"),
                    ("evde", "NOUN"),
                    ("ydim", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("hava", "NOUN"),
                    (" ", "X"),
                    ("güzel", "ADJ"),
                    ("di", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("kitap", "NOUN"),
                    (" ", "X"),
                    ("okuyordum", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // `ki` after a place, and the copula after `var` and `yok`.
            (
                "Bahçedeki çiçekler vardı, evdekiler yoktu.",
                &[
                    ("Bahçede", "NOUN"),
                    ("ki", "PART"),
                    (" ", "X"),
                    ("çiçekler", "NOUN"),
                    (" ", "X"),
                    ("var", "NOUN"),
                    ("dı", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("evde", "NOUN"),
                    ("kiler", "PART"),
                    (" ", "X"),
                    ("yok", "NOUN"),
                    ("tu", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // Endings after an apostrophe, straight and curly.
            (
                "Ankara'da ve İzmir’de yaşadı.",
                &[
                    ("Ankara'da", "PROPN"),
                    (" ", "X"),
                    ("ve", "CCONJ"),
                    (" ", "X"),
                    ("İzmir’de", "PROPN"),
                    (" ", "X"),
                    ("yaşadı", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // An ordinal, a Roman one and a year with an ending.
            (
                "II. Mehmed 1453'te, 1. Dünya Savaşı 1914'te.",
                &[
                    ("II.", "NUM"),
                    (" ", "X"),
                    ("Mehmed", "PROPN"),
                    (" ", "X"),
                    ("1453'te", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("1.", "NUM"),
                    (" ", "X"),
                    ("Dünya", "PROPN"),
                    (" ", "X"),
                    ("Savaşı", "NOUN"),
                    (" ", "X"),
                    ("1914'te", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Titles and an initial.
            (
                "Prof. Dr. A. Kaya geldi.",
                &[
                    ("Prof.", "NOUN"),
                    (" ", "X"),
                    ("Dr.", "NOUN"),
                    (" ", "X"),
                    ("A.", "PROPN"),
                    (" ", "X"),
                    ("Kaya", "PROPN"),
                    (" ", "X"),
                    ("geldi", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations, one of them in brackets.
            (
                "Elma, armut vb. meyveler, bkz. Ankara (d. 1923).",
                &[
                    ("Elma", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("armut", "NOUN"),
                    (" ", "X"),
                    ("vb.", "NOUN"),
                    (" ", "X"),
                    ("meyveler", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("bkz.", "VERB"),
                    (" ", "X"),
                    ("Ankara", "PROPN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("d.", "NOUN"),
                    (" ", "X"),
                    ("1923", "NUM"),
                    (")", "PUNCT"),
                    (".", "PUNCT"),
                ],
            ),
            // Percent signs before the number, a decimal comma and a separator of thousands.
            (
                "Fiyatı %50, (%1,5) ya da 1.250 lira arttı.",
                &[
                    ("Fiyatı", "NOUN"),
                    (" ", "X"),
                    ("%50", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("%1,5", "NUM"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("ya", "CCONJ"),
                    (" ", "X"),
                    ("da", "PART"),
                    (" ", "X"),
                    ("1.250", "NUM"),
                    (" ", "X"),
                    ("lira", "NOUN"),
                    (" ", "X"),
                    ("arttı", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A time and a date.
            (
                "Toplantı 14:30'da, 14.08.1923'te başladı.",
                &[
                    ("Toplantı", "NOUN"),
                    (" ", "X"),
                    ("14:30'da", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("14.08.1923'te", "NUM"),
                    (" ", "X"),
                    ("başladı", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences, and a question word after a space.
            (
                "Eve geldi. Sen de geldin mi?",
                &[
                    ("Eve", "NOUN"),
                    (" ", "X"),
                    ("geldi", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Sen", "PRON"),
                    (" ", "X"),
                    ("de", "PART"),
                    (" ", "X"),
                    ("geldin", "VERB"),
                    (" ", "X"),
                    ("mi", "AUX"),
                    ("?", "PUNCT"),
                ],
            ),
            // The four letters i, and a circumflex.
            (
                "Işık, ILIK, İyi ve iyi; kâğıt.",
                &[
                    ("Işık", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("ILIK", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("İyi", "ADJ"),
                    (" ", "X"),
                    ("ve", "CCONJ"),
                    (" ", "X"),
                    ("iyi", "ADJ"),
                    (";", "PUNCT"),
                    (" ", "X"),
                    ("kâğıt", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks and three periods.
            (
                "“Gel!” dedi, \"gelme...\" demedi.",
                &[
                    ("“", "PUNCT"),
                    ("Gel", "VERB"),
                    ("!", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("dedi", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("gelme", "NOUN"),
                    ("...", "PUNCT"),
                    ("\"", "PUNCT"),
                    (" ", "X"),
                    ("demedi", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A copula that the models do not cut off (see the documentation).
            (
                "Burası bir manastırdır.",
                &[
                    ("Burası", "PRON"),
                    (" ", "X"),
                    ("bir", "DET"),
                    (" ", "X"),
                    ("manastırdır", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_romanian_two_stage() {
    // Pins the current output of romanian_pos.model (issue #466), trained on
    // the same corpus as romanian.model.
    let segmenter = segmenter(Language::Romanian, "romanian_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A pronoun before an auxiliary, and one after a verb.
            (
                "Ana și-a luat cartea. Mi-a dat-o ieri.",
                &[
                    ("Ana", "PROPN"),
                    (" ", "X"),
                    ("și-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("luat", "VERB"),
                    (" ", "X"),
                    ("cartea", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Mi-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("dat", "VERB"),
                    ("-o", "PRON"),
                    (" ", "X"),
                    ("ieri", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // The same pronoun at the start, and prepositions with a hyphen.
            (
                "Și-a găsit loc într-un tren, dintr-o dată.",
                &[
                    ("Și-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("găsit", "VERB"),
                    (" ", "X"),
                    ("loc", "NOUN"),
                    (" ", "X"),
                    ("într-", "ADP"),
                    ("un", "DET"),
                    (" ", "X"),
                    ("tren", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("dintr-", "ADP"),
                    ("o", "DET"),
                    (" ", "X"),
                    ("dată", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Pronouns after a verb and after `să`.
            (
                "Am să-l văd mâine; dă-mi cartea, te rog!",
                &[
                    ("Am", "AUX"),
                    (" ", "X"),
                    ("să", "PART"),
                    ("-l", "PRON"),
                    (" ", "X"),
                    ("văd", "VERB"),
                    (" ", "X"),
                    ("mâine", "ADV"),
                    (";", "PUNCT"),
                    (" ", "X"),
                    ("dă", "VERB"),
                    ("-mi", "PRON"),
                    (" ", "X"),
                    ("cartea", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("te", "PRON"),
                    (" ", "X"),
                    ("rog", "VERB"),
                    ("!", "PUNCT"),
                ],
            ),
            // The article after a foreign word, and compounds, which are one word.
            (
                "Site-ul are un e-mail; prim-ministrul are 1.250 de pagini.",
                &[
                    ("Site", "VERB"),
                    ("-ul", "DET"),
                    (" ", "X"),
                    ("are", "VERB"),
                    (" ", "X"),
                    ("un", "DET"),
                    (" ", "X"),
                    ("e-mail", "NOUN"),
                    (";", "PUNCT"),
                    (" ", "X"),
                    ("prim-ministrul", "NOUN"),
                    (" ", "X"),
                    ("are", "VERB"),
                    (" ", "X"),
                    ("1.250", "NUM"),
                    (" ", "X"),
                    ("de", "ADP"),
                    (" ", "X"),
                    ("pagini", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Ordinals, in Roman numerals and in digits.
            (
                "Carol al II-lea și a 3-a ediție, din secolul al 19-lea.",
                &[
                    ("Carol", "PROPN"),
                    (" ", "X"),
                    ("al", "DET"),
                    (" ", "X"),
                    ("II", "NUM"),
                    ("-lea", "DET"),
                    (" ", "X"),
                    ("și", "CCONJ"),
                    (" ", "X"),
                    ("a", "DET"),
                    (" ", "X"),
                    ("3", "NUM"),
                    ("-a", "DET"),
                    (" ", "X"),
                    ("ediție", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("din", "ADP"),
                    (" ", "X"),
                    ("secolul", "NOUN"),
                    (" ", "X"),
                    ("al", "DET"),
                    (" ", "X"),
                    ("19", "NUM"),
                    ("-lea", "DET"),
                    (".", "PUNCT"),
                ],
            ),
            // `de-a`, and a verb before its pronoun.
            (
                "De-a lungul râului, bazându-se pe un baston.",
                &[
                    ("De-", "ADP"),
                    ("a", "ADP"),
                    (" ", "X"),
                    ("lungul", "NOUN"),
                    (" ", "X"),
                    ("râului", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("bazându", "VERB"),
                    ("-se", "PRON"),
                    (" ", "X"),
                    ("pe", "ADP"),
                    (" ", "X"),
                    ("un", "DET"),
                    (" ", "X"),
                    ("baston", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Titles, an initial and other abbreviations.
            (
                "Prof. dr. A. Pop locuiește pe str. Lungă, jud. Cluj.",
                &[
                    ("Prof.", "NOUN"),
                    (" ", "X"),
                    ("dr.", "NOUN"),
                    (" ", "X"),
                    ("A.", "NOUN"),
                    (" ", "X"),
                    ("Pop", "PROPN"),
                    (" ", "X"),
                    ("locuiește", "VERB"),
                    (" ", "X"),
                    ("pe", "ADP"),
                    (" ", "X"),
                    ("str.", "NOUN"),
                    (" ", "X"),
                    ("Lungă", "ADJ"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("jud.", "NOUN"),
                    (" ", "X"),
                    ("Cluj", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // An abbreviation in brackets, and one that has a letter after a period.
            (
                "Orașul (cca. 1850) exista în sec. al II-lea î.Hr. și azi.",
                &[
                    ("Orașul", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("cca.", "NOUN"),
                    (" ", "X"),
                    ("1850", "NUM"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("exista", "VERB"),
                    (" ", "X"),
                    ("în", "ADP"),
                    (" ", "X"),
                    ("sec.", "NOUN"),
                    (" ", "X"),
                    ("al", "DET"),
                    (" ", "X"),
                    ("II", "NUM"),
                    ("-lea", "DET"),
                    (" ", "X"),
                    ("î.Hr.", "NOUN"),
                    (" ", "X"),
                    ("și", "CCONJ"),
                    (" ", "X"),
                    ("azi", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A percentage, a range and the number of a law.
            (
                "Prețul a crescut cu 3,5%, adică 20-40 de lei (Legea nr. 275/2004).",
                &[
                    ("Prețul", "NOUN"),
                    (" ", "X"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("crescut", "VERB"),
                    (" ", "X"),
                    ("cu", "ADP"),
                    (" ", "X"),
                    ("3,5%", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("adică", "ADV"),
                    (" ", "X"),
                    ("20-40", "NUM"),
                    (" ", "X"),
                    ("de", "ADP"),
                    (" ", "X"),
                    ("lei", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("Legea", "NOUN"),
                    (" ", "X"),
                    ("nr.", "NOUN"),
                    (" ", "X"),
                    ("275/2004", "NUM"),
                    (")", "PUNCT"),
                    (".", "PUNCT"),
                ],
            ),
            // Text without diacritics.
            (
                "S-a mutat in oras si n-a mai venit. Si-a facut casa.",
                &[
                    ("S-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("mutat", "VERB"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("oras", "NOUN"),
                    (" ", "X"),
                    ("si", "CCONJ"),
                    (" ", "X"),
                    ("n-", "PART"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("mai", "ADV"),
                    (" ", "X"),
                    ("venit", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Si-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("facut", "VERB"),
                    (" ", "X"),
                    ("casa", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // The letters with a cedilla of older text, and a non-breaking hyphen.
            (
                "Şi-a făcut casa în oraş, lângă staţie, într\u{2011}o zi.",
                &[
                    ("Şi-", "PRON"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("făcut", "VERB"),
                    (" ", "X"),
                    ("casa", "NOUN"),
                    (" ", "X"),
                    ("în", "ADP"),
                    (" ", "X"),
                    ("oraş", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("lângă", "ADP"),
                    (" ", "X"),
                    ("staţie", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("într\u{2011}", "ADP"),
                    ("o", "DET"),
                    (" ", "X"),
                    ("zi", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks and three periods.
            (
                "„Vino!”, a spus ea, „acum...”, «azi», \"mâine\".",
                &[
                    ("„", "PUNCT"),
                    ("Vino", "PROPN"),
                    ("!", "PUNCT"),
                    ("”", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("a", "AUX"),
                    (" ", "X"),
                    ("spus", "VERB"),
                    (" ", "X"),
                    ("ea", "PRON"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("„", "PUNCT"),
                    ("acum", "ADV"),
                    ("...", "PUNCT"),
                    ("”", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("«", "PUNCT"),
                    ("azi", "ADV"),
                    ("»", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("mâine", "ADV"),
                    ("\"", "PUNCT"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_dutch_two_stage() {
    // Pins the current output of dutch_pos.model (issue #432), trained on
    // the same corpus as dutch.model.
    let segmenter = segmenter(Language::Dutch, "dutch_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // Two sentences: a word that starts with an apostrophe, and a title.
            (
                "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi.",
                &[
                    ("'s", "DET"),
                    (" ", "X"),
                    ("Avonds", "NOUN"),
                    (" ", "X"),
                    ("las", "VERB"),
                    (" ", "X"),
                    ("dr.", "PROPN"),
                    (" ", "X"),
                    ("Bos", "PROPN"),
                    (" ", "X"),
                    ("zo'n", "DET"),
                    (" ", "X"),
                    ("boek", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Hij", "PRON"),
                    (" ", "X"),
                    ("vond", "VERB"),
                    (" ", "X"),
                    ("het", "DET"),
                    (" ", "X"),
                    ("mooi", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            // Curly apostrophes at the start of a word and inside words.
            (
                "’s Morgens kocht zij twee foto’s en A4’tjes.",
                &[
                    ("’s", "DET"),
                    (" ", "X"),
                    ("Morgens", "NOUN"),
                    (" ", "X"),
                    ("kocht", "VERB"),
                    (" ", "X"),
                    ("zij", "PRON"),
                    (" ", "X"),
                    ("twee", "NUM"),
                    (" ", "X"),
                    ("foto’s", "NOUN"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("A4’tjes", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // An opening quotation mark in place of the apostrophe, and a place name.
            (
                "‘s Avonds reed hij met z'n auto naar 's-Hertogenbosch.",
                &[
                    ("‘s", "DET"),
                    (" ", "X"),
                    ("Avonds", "NOUN"),
                    (" ", "X"),
                    ("reed", "VERB"),
                    (" ", "X"),
                    ("hij", "PRON"),
                    (" ", "X"),
                    ("met", "ADP"),
                    (" ", "X"),
                    ("z'n", "PRON"),
                    (" ", "X"),
                    ("auto", "NOUN"),
                    (" ", "X"),
                    ("naar", "ADP"),
                    (" ", "X"),
                    ("'s-Hertogenbosch", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Titles, an initial and an abbreviation with two periods.
            (
                "Prof. dr. H. de Vries schreef o.a. over Den Haag.",
                &[
                    ("Prof.", "PROPN"),
                    (" ", "X"),
                    ("dr.", "PROPN"),
                    (" ", "X"),
                    ("H.", "PROPN"),
                    (" ", "X"),
                    ("de", "DET"),
                    (" ", "X"),
                    ("Vries", "PROPN"),
                    (" ", "X"),
                    ("schreef", "VERB"),
                    (" ", "X"),
                    ("o.a.", "X"),
                    (" ", "X"),
                    ("over", "ADP"),
                    (" ", "X"),
                    ("Den", "PROPN"),
                    (" ", "X"),
                    ("Haag", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations before numbers.
            (
                "Zie blz. 12 en art. 3, d.w.z. de wet van 12 okt. 1990.",
                &[
                    ("Zie", "VERB"),
                    (" ", "X"),
                    ("blz.", "X"),
                    (" ", "X"),
                    ("12", "NUM"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("art.", "X"),
                    (" ", "X"),
                    ("3", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("d.w.z.", "X"),
                    (" ", "X"),
                    ("de", "DET"),
                    (" ", "X"),
                    ("wet", "NOUN"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("12", "NUM"),
                    (" ", "X"),
                    ("okt.", "X"),
                    (" ", "X"),
                    ("1990", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // An abbreviation in brackets, and one before a word in lower case.
            (
                "Hij woonde (ca. 1850) in Leiden enz. en stierf daar.",
                &[
                    ("Hij", "PRON"),
                    (" ", "X"),
                    ("woonde", "VERB"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("ca.", "X"),
                    (" ", "X"),
                    ("1850", "NUM"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("Leiden", "PROPN"),
                    (" ", "X"),
                    ("enz.", "CCONJ"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("stierf", "VERB"),
                    (" ", "X"),
                    ("daar", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A percentage, a range and a number in brackets.
            (
                "De prijs steeg met 3,5%, d.i. 20-40 euro (nr. 275).",
                &[
                    ("De", "DET"),
                    (" ", "X"),
                    ("prijs", "NOUN"),
                    (" ", "X"),
                    ("steeg", "VERB"),
                    (" ", "X"),
                    ("met", "ADP"),
                    (" ", "X"),
                    ("3,5%", "SYM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("d.i.", "CCONJ"),
                    (" ", "X"),
                    ("20-40", "NUM"),
                    (" ", "X"),
                    ("euro", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("nr.", "X"),
                    (" ", "X"),
                    ("275", "NUM"),
                    (")", "PUNCT"),
                    (".", "PUNCT"),
                ],
            ),
            // Sentences that end with a unit and with short names.
            (
                "Het pad is 300 m. Daarna komt de Aa. Zij won de Cup.",
                &[
                    ("Het", "DET"),
                    (" ", "X"),
                    ("pad", "NOUN"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("300", "NUM"),
                    (" ", "X"),
                    ("m", "SYM"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Daarna", "ADV"),
                    (" ", "X"),
                    ("komt", "VERB"),
                    (" ", "X"),
                    ("de", "DET"),
                    (" ", "X"),
                    ("Aa", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Zij", "PRON"),
                    (" ", "X"),
                    ("won", "VERB"),
                    (" ", "X"),
                    ("de", "DET"),
                    (" ", "X"),
                    ("Cup", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Single letters before marks.
            (
                "Karel V, keizer (geb. 1500), was de zoon van Filips I.",
                &[
                    ("Karel", "PROPN"),
                    (" ", "X"),
                    ("V", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("keizer", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("geb.", "X"),
                    (" ", "X"),
                    ("1500", "NUM"),
                    (")", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("was", "AUX"),
                    (" ", "X"),
                    ("de", "DET"),
                    (" ", "X"),
                    ("zoon", "NOUN"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("Filips", "PROPN"),
                    (" ", "X"),
                    ("I", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks of four kinds, and three periods.
            (
                "“Kom!” zei ze, „wacht…”, ‘straks’, \"morgen\" of 'nooit'.",
                &[
                    ("“", "PUNCT"),
                    ("Kom", "VERB"),
                    ("!", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("zei", "VERB"),
                    (" ", "X"),
                    ("ze", "PRON"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("„", "PUNCT"),
                    ("wacht", "VERB"),
                    ("…", "PUNCT"),
                    ("”", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("‘", "PUNCT"),
                    ("straks", "ADV"),
                    ("’", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("morgen", "NOUN"),
                    ("\"", "PUNCT"),
                    (" ", "X"),
                    ("of", "CCONJ"),
                    (" ", "X"),
                    ("'", "PUNCT"),
                    ("nooit", "ADV"),
                    ("'", "PUNCT"),
                    (".", "PUNCT"),
                ],
            ),
            // The quotation marks of newspapers.
            (
                "Hij zei: ,,Dat is waar'', en ging weg.",
                &[
                    ("Hij", "PRON"),
                    (" ", "X"),
                    ("zei", "VERB"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    (",,", "PUNCT"),
                    ("Dat", "PRON"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("waar", "ADV"),
                    ("''", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("ging", "VERB"),
                    (" ", "X"),
                    ("weg", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Compounds with a hyphen, letters with diacritics and a grouped number.
            (
                "Het Zuid-Hollandse dorp telt 1.250 inwoners in één café-restaurant.",
                &[
                    ("Het", "DET"),
                    (" ", "X"),
                    ("Zuid-Hollandse", "ADJ"),
                    (" ", "X"),
                    ("dorp", "NOUN"),
                    (" ", "X"),
                    ("telt", "VERB"),
                    (" ", "X"),
                    ("1.250", "NUM"),
                    (" ", "X"),
                    ("inwoners", "NOUN"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("één", "NUM"),
                    (" ", "X"),
                    ("café-restaurant", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_czech_two_stage() {
    // Pins the current output of czech_pos.model (issue #430), trained on
    // the same corpus as czech.model.
    let segmenter = segmenter(Language::Czech, "czech_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // The number of a day, and a hyphen.
            (
                "Dne 31. října se zeptal, je-li to pravda.",
                &[
                    ("Dne", "NOUN"),
                    (" ", "X"),
                    ("31", "NUM"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("října", "NOUN"),
                    (" ", "X"),
                    ("se", "PRON"),
                    (" ", "X"),
                    ("zeptal", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("je", "AUX"),
                    ("-", "PUNCT"),
                    ("li", "PART"),
                    (" ", "X"),
                    ("to", "DET"),
                    (" ", "X"),
                    ("pravda", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations, a title and an initial.
            (
                "Např. prof. J. Novák, CSc. napsal tzv. učebnici, str. 12 apod.",
                &[
                    ("Např", "PART"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("prof", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("J", "PROPN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Novák", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("CSc", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("napsal", "VERB"),
                    (" ", "X"),
                    ("tzv", "ADJ"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("učebnici", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("str", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("12", "NUM"),
                    (" ", "X"),
                    ("apod", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A conjunction that is one word, and a verb after it.
            (
                "Chtěl, aby přišla a kdyby mohla, řekla by ne-li všechno, pak hodně.",
                &[
                    ("Chtěl", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("aby", "SCONJ"),
                    (" ", "X"),
                    ("přišla", "VERB"),
                    (" ", "X"),
                    ("a", "CCONJ"),
                    (" ", "X"),
                    ("kdyby", "SCONJ"),
                    (" ", "X"),
                    ("mohla", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("řekla", "VERB"),
                    (" ", "X"),
                    ("by", "AUX"),
                    (" ", "X"),
                    ("ne", "PART"),
                    ("-", "PUNCT"),
                    ("li", "PART"),
                    (" ", "X"),
                    ("všechno", "PRON"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("pak", "ADV"),
                    (" ", "X"),
                    ("hodně", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // Numbers with decimals and with spaces, a percentage and units.
            (
                "Stálo to 1 250 000 Kč, tj. o 3,5 % víc než 25\u{00A0}000 korun za m².",
                &[
                    ("Stálo", "VERB"),
                    (" ", "X"),
                    ("to", "DET"),
                    (" ", "X"),
                    ("1 250 000", "NUM"),
                    (" ", "X"),
                    ("Kč", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("tj", "CCONJ"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("o", "ADP"),
                    (" ", "X"),
                    ("3,5", "NUM"),
                    (" ", "X"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("víc", "ADV"),
                    (" ", "X"),
                    ("než", "SCONJ"),
                    (" ", "X"),
                    ("25\u{00A0}000", "NUM"),
                    (" ", "X"),
                    ("korun", "NOUN"),
                    (" ", "X"),
                    ("za", "ADP"),
                    (" ", "X"),
                    ("m²", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Ranges, a score, a size and a fraction.
            (
                "V letech 1998–2005 vyhráli 6:2 na hřišti 8x8 a 3/4 diváků odešly.",
                &[
                    ("V", "ADP"),
                    (" ", "X"),
                    ("letech", "NOUN"),
                    (" ", "X"),
                    ("1998", "NUM"),
                    ("–", "PUNCT"),
                    ("2005", "NUM"),
                    (" ", "X"),
                    ("vyhráli", "VERB"),
                    (" ", "X"),
                    ("6", "NUM"),
                    (":", "PUNCT"),
                    ("2", "NUM"),
                    (" ", "X"),
                    ("na", "ADP"),
                    (" ", "X"),
                    ("hřišti", "NOUN"),
                    (" ", "X"),
                    ("8", "NUM"),
                    ("x", "SYM"),
                    ("8", "NUM"),
                    (" ", "X"),
                    ("a", "CCONJ"),
                    (" ", "X"),
                    ("3", "NUM"),
                    ("/", "PUNCT"),
                    ("4", "NUM"),
                    (" ", "X"),
                    ("diváků", "NOUN"),
                    (" ", "X"),
                    ("odešly", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Digits next to letters.
            (
                "Je to 53letý řidič F1 a měří CO2 na T-34.",
                &[
                    ("Je", "AUX"),
                    (" ", "X"),
                    ("to", "DET"),
                    (" ", "X"),
                    ("53", "NUM"),
                    ("letý", "ADJ"),
                    (" ", "X"),
                    ("řidič", "NOUN"),
                    (" ", "X"),
                    ("F", "NOUN"),
                    ("1", "NUM"),
                    (" ", "X"),
                    ("a", "CCONJ"),
                    (" ", "X"),
                    ("měří", "VERB"),
                    (" ", "X"),
                    ("CO", "NOUN"),
                    ("2", "NUM"),
                    (" ", "X"),
                    ("na", "ADP"),
                    (" ", "X"),
                    ("T", "NOUN"),
                    ("-", "PUNCT"),
                    ("34", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // The era, a Roman numeral and brackets.
            (
                "Karel IV. (lat. Carolus) žil dříve než roku 510 př. n. l.?",
                &[
                    ("Karel", "PROPN"),
                    (" ", "X"),
                    ("IV", "NUM"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("lat", "ADV"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Carolus", "PROPN"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("žil", "VERB"),
                    (" ", "X"),
                    ("dříve", "ADV"),
                    (" ", "X"),
                    ("než", "SCONJ"),
                    (" ", "X"),
                    ("roku", "NOUN"),
                    (" ", "X"),
                    ("510", "NUM"),
                    (" ", "X"),
                    ("př", "ADP"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("n", "DET"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("l", "NOUN"),
                    (".", "PUNCT"),
                    ("?", "PUNCT"),
                ],
            ),
            // Quotation marks of three kinds, and three periods.
            (
                "„Kdo?“ řekl ‚nikdo‘ a »nic«, \"ano\"… Ticho.",
                &[
                    ("„", "PUNCT"),
                    ("Kdo", "PRON"),
                    ("?", "PUNCT"),
                    ("“", "PUNCT"),
                    (" ", "X"),
                    ("řekl", "VERB"),
                    (" ", "X"),
                    ("‚", "PUNCT"),
                    ("nikdo", "PRON"),
                    ("‘", "PUNCT"),
                    (" ", "X"),
                    ("a", "CCONJ"),
                    (" ", "X"),
                    ("»", "PUNCT"),
                    ("nic", "PRON"),
                    ("«", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("ano", "PART"),
                    ("\"", "PUNCT"),
                    ("…", "PUNCT"),
                    (" ", "X"),
                    ("Ticho", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Text without diacritics.
            (
                "Vcera jsem videl, ze prisel domu a kdyby mohl, zustal by.",
                &[
                    ("Vcera", "ADV"),
                    (" ", "X"),
                    ("jsem", "AUX"),
                    (" ", "X"),
                    ("videl", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("ze", "SCONJ"),
                    (" ", "X"),
                    ("prisel", "VERB"),
                    (" ", "X"),
                    ("domu", "NOUN"),
                    (" ", "X"),
                    ("a", "CCONJ"),
                    (" ", "X"),
                    ("kdyby", "SCONJ"),
                    (" ", "X"),
                    ("mohl", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("zustal", "VERB"),
                    (" ", "X"),
                    ("by", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // Names with an apostrophe, and a legal form.
            (
                "Firma Sotheby's, s. r. o., napsala panu O’Connorovi e-mail.",
                &[
                    ("Firma", "PROPN"),
                    (" ", "X"),
                    ("Sotheby", "PROPN"),
                    ("'", "PUNCT"),
                    ("s", "X"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("s", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("r", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("o", "ADP"),
                    (".", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("napsala", "VERB"),
                    (" ", "X"),
                    ("panu", "NOUN"),
                    (" ", "X"),
                    ("O", "X"),
                    ("’", "PUNCT"),
                    ("Connorovi", "PROPN"),
                    (" ", "X"),
                    ("e-mail", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences in one line, and a unit at the end of the first.
            (
                "Cesta měří 300 m. Potom přijde dr. Bílá.",
                &[
                    ("Cesta", "NOUN"),
                    (" ", "X"),
                    ("měří", "VERB"),
                    (" ", "X"),
                    ("300", "NUM"),
                    (" ", "X"),
                    ("m", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Potom", "ADV"),
                    (" ", "X"),
                    ("přijde", "VERB"),
                    (" ", "X"),
                    ("dr", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Bílá", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_italian_two_stage() {
    // Pins the current output of italian_pos.model (issue #446), trained on
    // the same corpus as italian.model.
    let segmenter = segmenter(Language::Italian, "italian_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // Elisions, and two pronouns on a verb.
            (
                "Dopo l'esame il dott. Rossi vuole andarsene.",
                &[
                    ("Dopo", "ADP"),
                    (" ", "X"),
                    ("l'", "DET"),
                    ("esame", "NOUN"),
                    (" ", "X"),
                    ("il", "DET"),
                    (" ", "X"),
                    ("dott.", "NOUN"),
                    (" ", "X"),
                    ("Rossi", "PROPN"),
                    (" ", "X"),
                    ("vuole", "AUX"),
                    (" ", "X"),
                    ("andar", "VERB"),
                    ("se", "PRON"),
                    ("ne", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // Pronouns on three verbs, and one written apart.
            (
                "C'è chi vuole dirglielo, prendendolo da parte: fallo, se ne vale la pena!",
                &[
                    ("C'", "PRON"),
                    ("è", "VERB"),
                    (" ", "X"),
                    ("chi", "PRON"),
                    (" ", "X"),
                    ("vuole", "VERB"),
                    (" ", "X"),
                    ("dir", "VERB"),
                    ("glie", "PRON"),
                    ("lo", "PRON"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("prendendo", "VERB"),
                    ("lo", "PRON"),
                    (" ", "X"),
                    ("da", "ADP"),
                    (" ", "X"),
                    ("parte", "NOUN"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    ("fallo", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("se", "SCONJ"),
                    (" ", "X"),
                    ("ne", "PRON"),
                    (" ", "X"),
                    ("vale", "VERB"),
                    (" ", "X"),
                    ("la", "DET"),
                    (" ", "X"),
                    ("pena", "NOUN"),
                    ("!", "PUNCT"),
                ],
            ),
            // Titles, an initial, a compound with a hyphen and a range.
            (
                "La prof.ssa G. Verdi, dell'Emilia-Romagna, scrive nel 2004-2006 ai giornali.",
                &[
                    ("La", "DET"),
                    (" ", "X"),
                    ("prof.ssa", "NOUN"),
                    (" ", "X"),
                    ("G.", "PROPN"),
                    (" ", "X"),
                    ("Verdi", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("dell'", "ADP"),
                    ("Emilia-Romagna", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("scrive", "VERB"),
                    (" ", "X"),
                    ("nel", "ADP"),
                    (" ", "X"),
                    ("2004-2006", "NUM"),
                    (" ", "X"),
                    ("ai", "ADP"),
                    (" ", "X"),
                    ("giornali", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations before a number and at the end of a list.
            (
                "Nell'art. 5 si parla di \"diritti\", ecc. e d'altri 1.500 casi.",
                &[
                    ("Nell'", "ADP"),
                    ("art.", "NOUN"),
                    (" ", "X"),
                    ("5", "NUM"),
                    (" ", "X"),
                    ("si", "PRON"),
                    (" ", "X"),
                    ("parla", "VERB"),
                    (" ", "X"),
                    ("di", "ADP"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("diritti", "NOUN"),
                    ("\"", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("ecc.", "ADV"),
                    (" ", "X"),
                    ("e", "CCONJ"),
                    (" ", "X"),
                    ("d'", "ADP"),
                    ("altri", "ADJ"),
                    (" ", "X"),
                    ("1.500", "NUM"),
                    (" ", "X"),
                    ("casi", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Amounts: a currency, a decimal, a percentage, units and an ordinal.
            (
                "Costa € 3,50 al kg, l'11,5% in più, a 120 km/h, dal 1º maggio.",
                &[
                    ("Costa", "PROPN"),
                    (" ", "X"),
                    ("€", "SYM"),
                    (" ", "X"),
                    ("3,50", "NUM"),
                    (" ", "X"),
                    ("al", "ADP"),
                    (" ", "X"),
                    ("kg", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("l'", "DET"),
                    ("11,5", "NUM"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("più", "ADV"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("a", "ADP"),
                    (" ", "X"),
                    ("120", "NUM"),
                    (" ", "X"),
                    ("km/h", "NOUN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("dal", "ADP"),
                    (" ", "X"),
                    ("1º", "ADJ"),
                    (" ", "X"),
                    ("maggio", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // The curly apostrophe, and quotation marks of two kinds.
            (
                "L’amico dell’avvocato è un po’ stanco: «Basta!», disse. “No”, rispose l’altro…",
                &[
                    ("L’", "DET"),
                    ("amico", "NOUN"),
                    (" ", "X"),
                    ("dell’", "ADP"),
                    ("avvocato", "NOUN"),
                    (" ", "X"),
                    ("è", "AUX"),
                    (" ", "X"),
                    ("un", "DET"),
                    (" ", "X"),
                    ("po’", "ADV"),
                    (" ", "X"),
                    ("stanco", "ADJ"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    ("«", "PUNCT"),
                    ("Basta", "VERB"),
                    ("!", "PUNCT"),
                    ("»", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("disse", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("“", "PUNCT"),
                    ("No", "X"),
                    ("”", "PUNCT"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("rispose", "VERB"),
                    (" ", "X"),
                    ("l’", "DET"),
                    ("altro", "PRON"),
                    ("…", "PUNCT"),
                ],
            ),
            // Apostrophes for accents.
            (
                "Perche' non c'e' piu' nessuno? E' tardi.",
                &[
                    ("Perche'", "ADV"),
                    (" ", "X"),
                    ("non", "ADV"),
                    (" ", "X"),
                    ("c'", "PRON"),
                    ("e'", "VERB"),
                    (" ", "X"),
                    ("piu'", "ADV"),
                    (" ", "X"),
                    ("nessuno", "PRON"),
                    ("?", "PUNCT"),
                    (" ", "X"),
                    ("E'", "AUX"),
                    (" ", "X"),
                    ("tardi", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A company, a Roman numeral and the era.
            (
                "La S.p.A. nacque nel III sec. a.C. a Reggio Calabria.",
                &[
                    ("La", "DET"),
                    (" ", "X"),
                    ("S.p.A.", "NOUN"),
                    (" ", "X"),
                    ("nacque", "VERB"),
                    (" ", "X"),
                    ("nel", "ADP"),
                    (" ", "X"),
                    ("III", "ADJ"),
                    (" ", "X"),
                    ("sec.", "NOUN"),
                    (" ", "X"),
                    ("a.C.", "ADJ"),
                    (" ", "X"),
                    ("a", "ADP"),
                    (" ", "X"),
                    ("Reggio", "PROPN"),
                    (" ", "X"),
                    ("Calabria", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // A name with an apostrophe, a score, a time and a decade.
            (
                "Marco D'Annunzio perse 3-1 alle 12:30 negli anni '80.",
                &[
                    ("Marco", "PROPN"),
                    (" ", "X"),
                    ("D'", "PROPN"),
                    ("Annunzio", "PROPN"),
                    (" ", "X"),
                    ("perse", "VERB"),
                    (" ", "X"),
                    ("3-1", "NUM"),
                    (" ", "X"),
                    ("alle", "ADP"),
                    (" ", "X"),
                    ("12:30", "NUM"),
                    (" ", "X"),
                    ("negli", "ADP"),
                    (" ", "X"),
                    ("anni", "NOUN"),
                    (" ", "X"),
                    ("'80", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences in one line, and a unit at the end of the first.
            (
                "Corre per 300 m. Poi arriva la sig.ra Bianchi.",
                &[
                    ("Corre", "VERB"),
                    (" ", "X"),
                    ("per", "ADP"),
                    (" ", "X"),
                    ("300", "NUM"),
                    (" ", "X"),
                    ("m", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Poi", "ADV"),
                    (" ", "X"),
                    ("arriva", "VERB"),
                    (" ", "X"),
                    ("la", "DET"),
                    (" ", "X"),
                    ("sig.ra", "NOUN"),
                    (" ", "X"),
                    ("Bianchi", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_hindi_two_stage() {
    // Pins the current output of hindi_pos.model (issue #539), trained on
    // the same corpus as hindi.model.
    let segmenter = segmenter(Language::Hindi, "hindi_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A title, a compound with a hyphen and a danda.
            (
                "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।",
                &[
                    ("डॉ.", "PART"),
                    (" ", "X"),
                    ("शर्मा", "PROPN"),
                    (" ", "X"),
                    ("अपने", "PRON"),
                    (" ", "X"),
                    ("माता", "NOUN"),
                    ("-", "PUNCT"),
                    ("पिता", "NOUN"),
                    (" ", "X"),
                    ("के", "ADP"),
                    (" ", "X"),
                    ("साथ", "ADP"),
                    (" ", "X"),
                    ("दिल्ली", "PROPN"),
                    (" ", "X"),
                    ("गए", "AUX"),
                    ("।", "PUNCT"),
                ],
            ),
            // Quotation marks of two kinds, and a question.
            (
                "“क्या आप कल आएँगे?” उसने 'हाँ' कहा।",
                &[
                    ("“", "PUNCT"),
                    ("क्या", "PRON"),
                    (" ", "X"),
                    ("आप", "PRON"),
                    (" ", "X"),
                    ("कल", "NOUN"),
                    (" ", "X"),
                    ("आएँगे", "VERB"),
                    ("?", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("उसने", "PRON"),
                    (" ", "X"),
                    ("'", "PUNCT"),
                    ("हाँ", "SCONJ"),
                    ("'", "PUNCT"),
                    (" ", "X"),
                    ("कहा", "VERB"),
                    ("।", "PUNCT"),
                ],
            ),
            // A range, a percentage, an amount and thousands.
            (
                "सन् 2009-10 में 35% लोगों ने ₹1,500 दिए।",
                &[
                    ("सन्", "NOUN"),
                    (" ", "X"),
                    ("2009", "NUM"),
                    ("-", "PUNCT"),
                    ("10", "NUM"),
                    (" ", "X"),
                    ("में", "ADP"),
                    (" ", "X"),
                    ("35", "NUM"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("लोगों", "NOUN"),
                    (" ", "X"),
                    ("ने", "ADP"),
                    (" ", "X"),
                    ("₹", "SYM"),
                    ("1,500", "NUM"),
                    (" ", "X"),
                    ("दिए", "VERB"),
                    ("।", "PUNCT"),
                ],
            ),
            // A unit, and two sentences in one line.
            (
                "गाँव यहाँ से 5 कि.मी. दूर है। वह वहाँ पैदल गया।",
                &[
                    ("गाँव", "NOUN"),
                    (" ", "X"),
                    ("यहाँ", "NOUN"),
                    (" ", "X"),
                    ("से", "ADP"),
                    (" ", "X"),
                    ("5", "NUM"),
                    (" ", "X"),
                    ("कि.मी.", "NOUN"),
                    (" ", "X"),
                    ("दूर", "NOUN"),
                    (" ", "X"),
                    ("है", "AUX"),
                    ("।", "PUNCT"),
                    (" ", "X"),
                    ("वह", "PRON"),
                    (" ", "X"),
                    ("वहाँ", "PRON"),
                    (" ", "X"),
                    ("पैदल", "ADJ"),
                    (" ", "X"),
                    ("गया", "AUX"),
                    ("।", "PUNCT"),
                ],
            ),
            // The sign for abbreviations, and the names of letters.
            (
                "प्रो॰ वर्मा ए.पी.जे. अब्दुल कलाम से मिले।",
                &[
                    ("प्रो॰", "PART"),
                    (" ", "X"),
                    ("वर्मा", "PROPN"),
                    (" ", "X"),
                    ("ए.पी.जे.", "PROPN"),
                    (" ", "X"),
                    ("अब्दुल", "PROPN"),
                    (" ", "X"),
                    ("कलाम", "PROPN"),
                    (" ", "X"),
                    ("से", "ADP"),
                    (" ", "X"),
                    ("मिले", "VERB"),
                    ("।", "PUNCT"),
                ],
            ),
            // Digits of the script, an ordinal, a decimal and a time.
            (
                "२१वीं सदी में १.५ करोड़ लोग सुबह 10:30 बजे आए।",
                &[
                    ("२१वीं", "NUM"),
                    (" ", "X"),
                    ("सदी", "NOUN"),
                    (" ", "X"),
                    ("में", "ADP"),
                    (" ", "X"),
                    ("१.५", "NUM"),
                    (" ", "X"),
                    ("करोड़", "NUM"),
                    (" ", "X"),
                    ("लोग", "NOUN"),
                    (" ", "X"),
                    ("सुबह", "NOUN"),
                    (" ", "X"),
                    ("10:30", "NUM"),
                    (" ", "X"),
                    ("बजे", "NOUN"),
                    (" ", "X"),
                    ("आए", "VERB"),
                    ("।", "PUNCT"),
                ],
            ),
            // A visarga, and a colon typed for one.
            (
                "अतः वह पुन: चुप रहा और उसे दु:ख हुआ।",
                &[
                    ("अतः", "SCONJ"),
                    (" ", "X"),
                    ("वह", "PRON"),
                    (" ", "X"),
                    ("पुन:", "ADV"),
                    (" ", "X"),
                    ("चुप", "ADJ"),
                    (" ", "X"),
                    ("रहा", "VERB"),
                    (" ", "X"),
                    ("और", "CCONJ"),
                    (" ", "X"),
                    ("उसे", "PRON"),
                    (" ", "X"),
                    ("दु:ख", "NOUN"),
                    (" ", "X"),
                    ("हुआ", "VERB"),
                    ("।", "PUNCT"),
                ],
            ),
            // An era, and periods in place of dandas.
            (
                "मौर्य साम्राज्य 322 ई.पू. में बना. यह बहुत बड़ा था.",
                &[
                    ("मौर्य", "PROPN"),
                    (" ", "X"),
                    ("साम्राज्य", "NOUN"),
                    (" ", "X"),
                    ("322", "NUM"),
                    (" ", "X"),
                    ("ई.पू.", "NOUN"),
                    (" ", "X"),
                    ("में", "ADP"),
                    (" ", "X"),
                    ("बना", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("यह", "PRON"),
                    (" ", "X"),
                    ("बहुत", "DET"),
                    (" ", "X"),
                    ("बड़ा", "ADJ"),
                    (" ", "X"),
                    ("था", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // Brackets, a colon, a comma and Latin letters.
            (
                "भारत (India) की तीन नदियाँ: गंगा, यमुना और सिंधु।",
                &[
                    ("भारत", "PROPN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("India", "PROPN"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("की", "ADP"),
                    (" ", "X"),
                    ("तीन", "NUM"),
                    (" ", "X"),
                    ("नदियाँ", "NOUN"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    ("गंगा", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("यमुना", "PROPN"),
                    (" ", "X"),
                    ("और", "CCONJ"),
                    (" ", "X"),
                    ("सिंधु", "PROPN"),
                    ("।", "PUNCT"),
                ],
            ),
            // A heading.
            (
                "भारत का इतिहास",
                &[("भारत", "PROPN"), (" ", "X"), ("का", "ADP"), (" ", "X"), ("इतिहास", "NOUN")],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_arabic_two_stage() {
    // Pins the current output of arabic_pos.model (issue #540), trained on
    // the same corpus as arabic.model.
    let segmenter = segmenter(Language::Arabic, "arabic_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A conjunction, a title, a future verb and pronouns.
            (
                "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.",
                &[
                    ("و", "CCONJ"),
                    ("قال", "VERB"),
                    (" ", "X"),
                    ("د.", "NOUN"),
                    (" ", "X"),
                    ("سامي", "PROPN"),
                    (" ", "X"),
                    ("إن", "PART"),
                    ("ه", "PRON"),
                    (" ", "X"),
                    ("س", "PART"),
                    ("يكتب", "VERB"),
                    (" ", "X"),
                    ("ل", "ADP"),
                    ("هم", "PRON"),
                    (" ", "X"),
                    ("رسالة", "NOUN"),
                    (" ", "X"),
                    ("بعد", "ADP"),
                    (" ", "X"),
                    ("عودت", "NOUN"),
                    ("ه", "PRON"),
                    (" ", "X"),
                    ("إلى", "ADP"),
                    (" ", "X"),
                    ("بيت", "NOUN"),
                    ("ه", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // Four words that are written together, and quotation marks.
            (
                "وبكتابه «الأيام» بدأ طه حسين، فقرأته الأجيال.",
                &[
                    ("و", "CCONJ"),
                    ("ب", "ADP"),
                    ("كتاب", "NOUN"),
                    ("ه", "PRON"),
                    (" ", "X"),
                    ("«", "PUNCT"),
                    ("الأيام", "NOUN"),
                    ("»", "PUNCT"),
                    (" ", "X"),
                    ("بدأ", "VERB"),
                    (" ", "X"),
                    ("طه", "PROPN"),
                    (" ", "X"),
                    ("حسين", "PROPN"),
                    ("،", "PUNCT"),
                    (" ", "X"),
                    ("ف", "PART"),
                    ("قرأت", "VERB"),
                    ("ه", "PRON"),
                    (" ", "X"),
                    ("الأجيال", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // The article after a preposition, and a number with it.
            (
                "وصل الفريق إلى المركز الـ84 للمرة الأولى في تاريخه.",
                &[
                    ("وصل", "VERB"),
                    (" ", "X"),
                    ("الفريق", "NOUN"),
                    (" ", "X"),
                    ("إلى", "ADP"),
                    (" ", "X"),
                    ("المركز", "NOUN"),
                    (" ", "X"),
                    ("الـ", "DET"),
                    ("84", "NUM"),
                    (" ", "X"),
                    ("ل", "ADP"),
                    ("لمرة", "NOUN"),
                    (" ", "X"),
                    ("الأولى", "ADJ"),
                    (" ", "X"),
                    ("في", "ADP"),
                    (" ", "X"),
                    ("تاريخ", "NOUN"),
                    ("ه", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // A percentage, a decimal, thousands and a time.
            (
                "زاد العدد بنسبة 35% إلى 1.5 مليون في 50,000 بيت عند الساعة 11:38.",
                &[
                    ("زاد", "VERB"),
                    (" ", "X"),
                    ("العدد", "NOUN"),
                    (" ", "X"),
                    ("ب", "ADP"),
                    ("نسبة", "NOUN"),
                    (" ", "X"),
                    ("35", "NUM"),
                    ("%", "SYM"),
                    (" ", "X"),
                    ("إلى", "ADP"),
                    (" ", "X"),
                    ("1.5", "NUM"),
                    (" ", "X"),
                    ("مليون", "NUM"),
                    (" ", "X"),
                    ("في", "ADP"),
                    (" ", "X"),
                    ("50,000", "NUM"),
                    (" ", "X"),
                    ("بيت", "NOUN"),
                    (" ", "X"),
                    ("عند", "ADP"),
                    (" ", "X"),
                    ("الساعة", "NOUN"),
                    (" ", "X"),
                    ("11:38", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // Eras, a range and a date.
            (
                "حكم بين 1973م و1430هـ، ثم 2018-2019، وتوفي في 22/3/2005.",
                &[
                    ("حكم", "VERB"),
                    (" ", "X"),
                    ("بين", "ADP"),
                    (" ", "X"),
                    ("1973", "NUM"),
                    ("م", "NOUN"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    ("1430", "NUM"),
                    ("هـ", "NOUN"),
                    ("،", "PUNCT"),
                    (" ", "X"),
                    ("ثم", "CCONJ"),
                    (" ", "X"),
                    ("2018", "NUM"),
                    ("-", "PUNCT"),
                    ("2019", "NUM"),
                    ("،", "PUNCT"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    ("توفي", "VERB"),
                    (" ", "X"),
                    ("في", "ADP"),
                    (" ", "X"),
                    ("22", "NUM"),
                    ("/", "PUNCT"),
                    ("3", "NUM"),
                    ("/", "PUNCT"),
                    ("2005", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // An era with periods, and digits of the script.
            (
                "بنيت المدينة سنة ٣٢٢ ق.م. على يد الإسكندر.",
                &[
                    ("بنيت", "VERB"),
                    (" ", "X"),
                    ("المدينة", "NOUN"),
                    (" ", "X"),
                    ("سنة", "ADV"),
                    (" ", "X"),
                    ("٣٢٢", "NUM"),
                    (" ", "X"),
                    ("ق.م.", "NOUN"),
                    (" ", "X"),
                    ("على", "ADP"),
                    (" ", "X"),
                    ("يد", "NOUN"),
                    (" ", "X"),
                    ("الإسكندر", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // Words with ma, and a question.
            (
                "بما أنك هنا، فلماذا لا تساعدنا فيما نفعله؟",
                &[
                    ("ب", "ADP"),
                    ("ما", "PRON"),
                    (" ", "X"),
                    ("أن", "SCONJ"),
                    ("ك", "PRON"),
                    (" ", "X"),
                    ("هنا", "ADV"),
                    ("،", "PUNCT"),
                    (" ", "X"),
                    ("ف", "PART"),
                    ("لماذا", "PART"),
                    (" ", "X"),
                    ("لا", "PART"),
                    (" ", "X"),
                    ("تساعد", "VERB"),
                    ("نا", "PRON"),
                    (" ", "X"),
                    ("فيما", "ADP"),
                    (" ", "X"),
                    ("نفعل", "VERB"),
                    ("ه", "PRON"),
                    ("؟", "PUNCT"),
                ],
            ),
            // No hamzas, and other letters at the ends of words.
            (
                "انا في المدرسه الان واريد ان اذهب الى بيتى",
                &[
                    ("انا", "PRON"),
                    (" ", "X"),
                    ("في", "ADP"),
                    (" ", "X"),
                    ("المدرسه", "NOUN"),
                    (" ", "X"),
                    ("الان", "ADV"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    ("اريد", "VERB"),
                    (" ", "X"),
                    ("ان", "SCONJ"),
                    (" ", "X"),
                    ("اذهب", "VERB"),
                    (" ", "X"),
                    ("الى", "ADP"),
                    (" ", "X"),
                    ("بيتى", "PROPN"),
                ],
            ),
            // Marks for the vowels.
            (
                "ذَهَبَ الوَلَدُ إِلى المَدرَسَةِ.",
                &[
                    ("ذَهَبَ", "VERB"),
                    (" ", "X"),
                    ("الوَلَدُ", "NOUN"),
                    (" ", "X"),
                    ("إِلى", "ADP"),
                    (" ", "X"),
                    ("المَدرَسَةِ", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences in one line, and Latin letters.
            (
                "تعمل شركة Google في الهاتف. وهي تملك YouTube أيضا.",
                &[
                    ("تعمل", "VERB"),
                    (" ", "X"),
                    ("شركة", "NOUN"),
                    (" ", "X"),
                    ("Google", "PROPN"),
                    (" ", "X"),
                    ("في", "ADP"),
                    (" ", "X"),
                    ("الهاتف", "NOUN"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("و", "CCONJ"),
                    ("هي", "PRON"),
                    (" ", "X"),
                    ("تملك", "VERB"),
                    (" ", "X"),
                    ("YouTube", "PROPN"),
                    (" ", "X"),
                    ("أيضا", "ADV"),
                    (".", "PUNCT"),
                ],
            ),
            // A heading.
            ("تاريخ العراق", &[("تاريخ", "NOUN"), (" ", "X"), ("العراق", "PROPN")]),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_afrikaans_two_stage() {
    // Pins the current output of afrikaans_pos.model (issue #422), trained on
    // the same corpus as afrikaans.model.
    let segmenter = segmenter(Language::Afrikaans, "afrikaans_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A title, the article with its apostrophe and a compound.
            (
                "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie.",
                &[
                    ("Ds.", "NOUN"),
                    (" ", "X"),
                    ("Botha", "PROPN"),
                    (" ", "X"),
                    ("het", "AUX"),
                    (" ", "X"),
                    ("nie", "ADV"),
                    (" ", "X"),
                    ("'n", "DET"),
                    (" ", "X"),
                    ("foto", "NOUN"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("Suid-Afrikaanse", "ADJ"),
                    (" ", "X"),
                    ("skool", "NOUN"),
                    (" ", "X"),
                    ("gekry", "VERB"),
                    (" ", "X"),
                    ("nie", "PART"),
                    (".", "PUNCT"),
                ],
            ),
            // The article with a typographic apostrophe, and the one character that stands for it.
            (
                "’n Man en ŉ vrou staan voor die huis.",
                &[
                    ("’n", "DET"),
                    (" ", "X"),
                    ("Man", "NOUN"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("ŉ", "DET"),
                    (" ", "X"),
                    ("vrou", "NOUN"),
                    (" ", "X"),
                    ("staan", "VERB"),
                    (" ", "X"),
                    ("voor", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("huis", "NOUN"),
                    (".", "PUNCT"),
                ],
            ),
            // Plurals and a possessive with an apostrophe, and se.
            (
                "Die foto's van Jan se ma is in die 1980's geneem.",
                &[
                    ("Die", "DET"),
                    (" ", "X"),
                    ("foto's", "NOUN"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("Jan", "PROPN"),
                    (" ", "X"),
                    ("se", "PART"),
                    (" ", "X"),
                    ("ma", "NOUN"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("1980's", "NOUN"),
                    (" ", "X"),
                    ("geneem", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // An amount, a percentage, a decimal, a time and thousands with a space.
            (
                "Dit kos R50 000, of 10% van die 1,5 miljoen, om 08:30.",
                &[
                    ("Dit", "PRON"),
                    (" ", "X"),
                    ("kos", "NOUN"),
                    (" ", "X"),
                    ("R50", "SYM"),
                    (" ", "X"),
                    ("000", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("of", "CCONJ"),
                    (" ", "X"),
                    ("10%", "SYM"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("1,5", "NUM"),
                    (" ", "X"),
                    ("miljoen", "NUM"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("om", "ADP"),
                    (" ", "X"),
                    ("08:30", "NUM"),
                    (".", "PUNCT"),
                ],
            ),
            // A range, an ordinal number and an era.
            (
                "Hy het van 1990-1995 in die 19de huis gewoon, nie in 300 v.C. nie.",
                &[
                    ("Hy", "PRON"),
                    (" ", "X"),
                    ("het", "AUX"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("1990-1995", "NUM"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("19de", "ADJ"),
                    (" ", "X"),
                    ("huis", "NOUN"),
                    (" ", "X"),
                    ("gewoon", "VERB"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("nie", "ADV"),
                    (" ", "X"),
                    ("in", "ADP"),
                    (" ", "X"),
                    ("300", "NUM"),
                    (" ", "X"),
                    ("v.C.", "NOUN"),
                    (" ", "X"),
                    ("nie", "PART"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations of several letters, and initials.
            (
                "Dit is, d.w.s. bv. prof. J.H. Smit, mnr. Nel en dr. Louw.",
                &[
                    ("Dit", "PRON"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("d.w.s.", "ADV"),
                    (" ", "X"),
                    ("bv.", "ADV"),
                    (" ", "X"),
                    ("prof.", "NOUN"),
                    (" ", "X"),
                    ("J.H.", "PROPN"),
                    (" ", "X"),
                    ("Smit", "PROPN"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("mnr.", "NOUN"),
                    (" ", "X"),
                    ("Nel", "PROPN"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("dr.", "NOUN"),
                    (" ", "X"),
                    ("Louw", "PROPN"),
                    (".", "PUNCT"),
                ],
            ),
            // The first part of a compound, and a slash.
            (
                "In die winter- en somermaande is dit koud en/of nat.",
                &[
                    ("In", "ADP"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("winter-", "NOUN"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("somermaande", "NOUN"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("dit", "PRON"),
                    (" ", "X"),
                    ("koud", "ADJ"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    ("/", "SYM"),
                    ("of", "CCONJ"),
                    (" ", "X"),
                    ("nat", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks and a question.
            (
                "“Kom jy saam?” vra sy. \"Nee,\" sê hy.",
                &[
                    ("“", "PUNCT"),
                    ("Kom", "VERB"),
                    (" ", "X"),
                    ("jy", "PRON"),
                    (" ", "X"),
                    ("saam", "ADV"),
                    ("?", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("vra", "VERB"),
                    (" ", "X"),
                    ("sy", "PRON"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("\"", "PUNCT"),
                    ("Nee", "INTJ"),
                    (",", "PUNCT"),
                    ("\"", "PUNCT"),
                    (" ", "X"),
                    ("sê", "VERB"),
                    (" ", "X"),
                    ("hy", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // Single quotation marks, which the models do not read as the ASCII apostrophe.
            (
                "Die begrip (‘peer-to-peer’) is nuut.",
                &[
                    ("Die", "DET"),
                    (" ", "X"),
                    ("begrip", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("‘", "PUNCT"),
                    ("peer-to-peer", "NOUN"),
                    ("’", "PUNCT"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("is", "AUX"),
                    (" ", "X"),
                    ("nuut", "ADJ"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences in one line, and letters with diacritics.
            (
                "Ek weet nie. Môre gaan ons see toe, sê hulle.",
                &[
                    ("Ek", "PRON"),
                    (" ", "X"),
                    ("weet", "VERB"),
                    (" ", "X"),
                    ("nie", "PART"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("Môre", "ADV"),
                    (" ", "X"),
                    ("gaan", "VERB"),
                    (" ", "X"),
                    ("ons", "PRON"),
                    (" ", "X"),
                    ("see", "NOUN"),
                    (" ", "X"),
                    ("toe", "ADV"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("sê", "VERB"),
                    (" ", "X"),
                    ("hulle", "PRON"),
                    (".", "PUNCT"),
                ],
            ),
            // An acronym and a name that are written with capitals.
            (
                "Die SABC en die ANC het dit by www.gov.za gelees.",
                &[
                    ("Die", "DET"),
                    (" ", "X"),
                    ("SABC", "PROPN"),
                    (" ", "X"),
                    ("en", "CCONJ"),
                    (" ", "X"),
                    ("die", "DET"),
                    (" ", "X"),
                    ("ANC", "PROPN"),
                    (" ", "X"),
                    ("het", "AUX"),
                    (" ", "X"),
                    ("dit", "PRON"),
                    (" ", "X"),
                    ("by", "ADP"),
                    (" ", "X"),
                    ("www.gov.za", "PROPN"),
                    (" ", "X"),
                    ("gelees", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A heading.
            (
                "Geskiedenis van Suid-Afrika",
                &[
                    ("Geskiedenis", "NOUN"),
                    (" ", "X"),
                    ("van", "ADP"),
                    (" ", "X"),
                    ("Suid-Afrika", "PROPN"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_marathi_two_stage() {
    // Pins the current output of marathi_pos.model (issue #455), trained on
    // the same corpus as marathi.model.
    let segmenter = segmenter(Language::Marathi, "marathi_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // A title, a case ending on a name, and a compound with a hyphen.
            (
                "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.",
                &[
                    ("डॉ.", "PROPN"),
                    (" ", "X"),
                    ("पाटील", "PROPN"),
                    (" ", "X"),
                    ("यांनी", "PRON"),
                    (" ", "X"),
                    ("काल", "NOUN"),
                    (" ", "X"),
                    ("पुण्यात", "PROPN"),
                    (" ", "X"),
                    ("आई", "NOUN"),
                    ("-", "PUNCT"),
                    ("वडिलांना", "NOUN"),
                    (" ", "X"),
                    ("एक", "NUM"),
                    (" ", "X"),
                    ("पुस्तक", "NOUN"),
                    (" ", "X"),
                    ("दिले", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // An era, a date and a number with its ending.
            (
                "त्यांचा जन्म इ.स. १८६९ मध्ये झाला आणि १९४८मध्ये निधन झाले.",
                &[
                    ("त्यांचा", "PRON"),
                    (" ", "X"),
                    ("जन्म", "NOUN"),
                    (" ", "X"),
                    ("इ.स.", "NOUN"),
                    (" ", "X"),
                    ("१८६९", "NUM"),
                    (" ", "X"),
                    ("मध्ये", "ADP"),
                    (" ", "X"),
                    ("झाला", "VERB"),
                    (" ", "X"),
                    ("आणि", "CCONJ"),
                    (" ", "X"),
                    ("१९४८मध्ये", "NUM"),
                    (" ", "X"),
                    ("निधन", "NOUN"),
                    (" ", "X"),
                    ("झाले", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Abbreviations of several letters, one of them with an ending.
            (
                "हे गाव पुण्यापासून २५.५ कि.मी. अंतरावर आहे, ५० कि.मी.च्या आत.",
                &[
                    ("हे", "DET"),
                    (" ", "X"),
                    ("गाव", "NOUN"),
                    (" ", "X"),
                    ("पुण्यापासून", "PROPN"),
                    (" ", "X"),
                    ("२५.५", "NUM"),
                    (" ", "X"),
                    ("कि.मी.", "NOUN"),
                    (" ", "X"),
                    ("अंतरावर", "NOUN"),
                    (" ", "X"),
                    ("आहे", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("५०", "NUM"),
                    (" ", "X"),
                    ("कि.मी.च्या", "NOUN"),
                    (" ", "X"),
                    ("आत", "ADP"),
                    (".", "PUNCT"),
                ],
            ),
            // Initials before a name.
            (
                "पु.ल. देशपांडे आणि व्ही. शांताराम मुंबईत राहत होते.",
                &[
                    ("पु.ल.", "PROPN"),
                    (" ", "X"),
                    ("देशपांडे", "PROPN"),
                    (" ", "X"),
                    ("आणि", "CCONJ"),
                    (" ", "X"),
                    ("व्ही.", "PROPN"),
                    (" ", "X"),
                    ("शांताराम", "PROPN"),
                    (" ", "X"),
                    ("मुंबईत", "PROPN"),
                    (" ", "X"),
                    ("राहत", "VERB"),
                    (" ", "X"),
                    ("होते", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // A range, an ordinal number, a percentage and a time.
            (
                "१९९०-२००० या काळात १२व्या वर्गातील ३५% मुले सकाळी १०:३० वाजता आली.",
                &[
                    ("१९९०", "NUM"),
                    ("-", "PUNCT"),
                    ("२०००", "NUM"),
                    (" ", "X"),
                    ("या", "DET"),
                    (" ", "X"),
                    ("काळात", "NOUN"),
                    (" ", "X"),
                    ("१२व्या", "ADJ"),
                    (" ", "X"),
                    ("वर्गातील", "NOUN"),
                    (" ", "X"),
                    ("३५%", "NUM"),
                    (" ", "X"),
                    ("मुले", "NOUN"),
                    (" ", "X"),
                    ("सकाळी", "ADV"),
                    (" ", "X"),
                    ("१०:३०", "NUM"),
                    (" ", "X"),
                    ("वाजता", "VERB"),
                    (" ", "X"),
                    ("आली", "AUX"),
                    (".", "PUNCT"),
                ],
            ),
            // An amount, and a number with separators.
            (
                "या पुस्तकाची किंमत ₹५०० आहे, पण त्याने १२,००० रुपये दिले.",
                &[
                    ("या", "DET"),
                    (" ", "X"),
                    ("पुस्तकाची", "NOUN"),
                    (" ", "X"),
                    ("किंमत", "NOUN"),
                    (" ", "X"),
                    ("₹", "SYM"),
                    ("५००", "NUM"),
                    (" ", "X"),
                    ("आहे", "AUX"),
                    (",", "PUNCT"),
                    (" ", "X"),
                    ("पण", "CCONJ"),
                    (" ", "X"),
                    ("त्याने", "PRON"),
                    (" ", "X"),
                    ("१२,०००", "NUM"),
                    (" ", "X"),
                    ("रुपये", "NOUN"),
                    (" ", "X"),
                    ("दिले", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Quotation marks with an ending after them, and a question.
            (
                "“तू येशील का?” असे तिने विचारले. ‘सकाळ’ने ही बातमी दिली.",
                &[
                    ("“", "PUNCT"),
                    ("तू", "PRON"),
                    (" ", "X"),
                    ("येशील", "AUX"),
                    (" ", "X"),
                    ("का", "ADV"),
                    ("?", "PUNCT"),
                    ("”", "PUNCT"),
                    (" ", "X"),
                    ("असे", "PRON"),
                    (" ", "X"),
                    ("तिने", "PRON"),
                    (" ", "X"),
                    ("विचारले", "VERB"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("‘", "PUNCT"),
                    ("सकाळ", "PROPN"),
                    ("’", "PUNCT"),
                    ("ने", "ADP"),
                    (" ", "X"),
                    ("ही", "PRON"),
                    (" ", "X"),
                    ("बातमी", "NOUN"),
                    (" ", "X"),
                    ("दिली", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A colon for the visarga, and one that is a mark.
            (
                "तो स्वत: म्हणाला: मी घरी जातो.",
                &[
                    ("तो", "PRON"),
                    (" ", "X"),
                    ("स्वत:", "PRON"),
                    (" ", "X"),
                    ("म्हणाला", "VERB"),
                    (":", "PUNCT"),
                    (" ", "X"),
                    ("मी", "PRON"),
                    (" ", "X"),
                    ("घरी", "NOUN"),
                    (" ", "X"),
                    ("जातो", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Latin words, one of them in parentheses.
            (
                "त्याने Facebook आणि जागतिक आरोग्य संघटना (WHO) यांना पत्र लिहिले.",
                &[
                    ("त्याने", "PRON"),
                    (" ", "X"),
                    ("Facebook", "PROPN"),
                    (" ", "X"),
                    ("आणि", "CCONJ"),
                    (" ", "X"),
                    ("जागतिक", "ADJ"),
                    (" ", "X"),
                    ("आरोग्य", "NOUN"),
                    (" ", "X"),
                    ("संघटना", "NOUN"),
                    (" ", "X"),
                    ("(", "PUNCT"),
                    ("WHO", "PROPN"),
                    (")", "PUNCT"),
                    (" ", "X"),
                    ("यांना", "PRON"),
                    (" ", "X"),
                    ("पत्र", "NOUN"),
                    (" ", "X"),
                    ("लिहिले", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // The letters that are written in two ways.
            (
                "दुसऱ्या दिवशी दुसर्\u{200D}या ॲपवर अॅप उघडले.",
                &[
                    ("दुसऱ्या", "ADJ"),
                    (" ", "X"),
                    ("दिवशी", "NOUN"),
                    (" ", "X"),
                    ("दुसर्\u{200D}या", "ADJ"),
                    (" ", "X"),
                    ("ॲपवर", "NOUN"),
                    (" ", "X"),
                    ("अॅप", "NOUN"),
                    (" ", "X"),
                    ("उघडले", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // Two sentences in one line.
            (
                "मला माहीत नाही. उद्या आपण समुद्रावर जाऊ.",
                &[
                    ("मला", "PRON"),
                    (" ", "X"),
                    ("माहीत", "ADJ"),
                    (" ", "X"),
                    ("नाही", "AUX"),
                    (".", "PUNCT"),
                    (" ", "X"),
                    ("उद्या", "NOUN"),
                    (" ", "X"),
                    ("आपण", "PRON"),
                    (" ", "X"),
                    ("समुद्रावर", "NOUN"),
                    (" ", "X"),
                    ("जाऊ", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
            // A heading.
            (
                "महाराष्ट्राचा इतिहास",
                &[("महाराष्ट्राचा", "PROPN"), (" ", "X"), ("इतिहास", "NOUN")],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

#[test]
fn golden_segment_with_pos_polish_two_stage() {
    // Pins the current output of polish_pos.model (issue #464), trained on
    // the same corpus as polish.model.
    let segmenter = segmenter(Language::Polish, "polish_pos.model");
    assert_segment_with_pos(
        &segmenter,
        &[
            // Endings of verbs and `by`, and a noun that ends like them.
            (
                "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.",
                &[
                    ("Kupił", "VERB"),
                    ("em", "AUX"),
                    (" ", "X"),
                    ("książkę", "NOUN"),
                    (" ", "X"),
                    ("przed", "ADP"),
                    (" ", "X"),
                    ("oddziałem", "NOUN"),
                    (" ", "X"),
                    ("banku", "NOUN"),
                    (" ", "X"),
                    ("i", "CCONJ"),
                    (" ", "X"),
                    ("chciał", "VERB"),
                    ("by", "AUX"),
                    ("m", "AUX"),
                    (" ", "X"),
                    ("ją", "PRON"),
                    (" ", "X"),
                    ("przeczytać", "VERB"),
                    (".", "PUNCT"),
                ],
            ),
        ],
    );
    assert!(segmenter.segment_with_pos("").expect("a POS model").is_empty());
}

/// Writing a bundled model gives the bytes of its file, so a model that is
/// read and written has every weight.
#[test]
fn roundtrip_bundled_models() {
    let mut failures = Vec::new();
    let mut count = 0;
    for entry in std::fs::read_dir(model_path("")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "model") {
            continue;
        }
        let mut written = Vec::new();
        Model::open(&path).unwrap().write_to(&mut written).unwrap();
        // A checkout on Windows can have CRLF line endings.
        let content = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        if written != content.as_bytes() {
            failures.push(path);
        }
        count += 1;
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(count, 2 * Language::ALL.len());
}
