//! Integration tests for the litsea CLI binary.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use litsea::{Language, Model};

#[path = "../../litsea/tests/common/bundled.rs"]
mod bundled;

fn model_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models").join(name)
}

/// Runs the litsea binary with `args`, feeding `stdin` (if any), and returns
/// the collected output.
fn run_litsea(args: &[&str], stdin: Option<&str>) -> Output {
    run_litsea_with_stdin(args, stdin.map(str::as_bytes))
}

/// Runs the CLI with `stdin` as raw bytes, for input that is not UTF-8.
fn run_litsea_bytes(args: &[&str], stdin: &[u8]) -> Output {
    run_litsea_with_stdin(args, Some(stdin))
}

/// Runs the CLI with `args`, writing `stdin` (if any) to its standard input.
fn run_litsea_with_stdin(args: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_litsea"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn litsea");
    let mut handle = child.stdin.take().expect("stdin");
    // Written from a thread of its own: once the output fills its pipe, the
    // child stops reading until this process reads the output.
    std::thread::scope(|scope| {
        scope.spawn(move || {
            // A child that fails fast (e.g. a missing model) may exit before
            // reading stdin, closing the pipe; that BrokenPipe is part of the
            // scenario under test, not a harness error.
            if let Err(e) = handle.write_all(stdin.unwrap_or_default()) {
                assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "write stdin: {e}");
            }
        });
        child.wait_with_output().expect("wait")
    })
}

/// Pins the plain word-segmentation output (same expectation as the golden
/// test suite).
#[test]
fn test_segment_golden_output() {
    let output = run_litsea(
        &["segment", model_path("japanese.model").to_str().unwrap()],
        Some("これはテストです。\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "これ は テスト です 。\n");
}

/// Pins English word-segmentation output (same expectation as the golden
/// test suite), including the space token.
#[test]
fn test_segment_english_golden_output() {
    let output = run_litsea(
        &["segment", model_path("english.model").to_str().unwrap()],
        Some("I don't know.\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "I   do n't   know .\n");
}

/// Pins Thai word-segmentation output (same expectation as the golden test
/// suite), including the space token.
#[test]
fn test_segment_thai_golden_output() {
    let output = run_litsea(
        &["segment", model_path("thai.model").to_str().unwrap()],
        Some("วันนี้อากาศดีมาก ฉันจะไปเดินเล่น\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "วัน นี้ อากาศ ดี มาก   ฉัน จะ ไป เดิน เล่น\n");
}

/// Pins Classical Chinese word-segmentation and POS output (same
/// expectations as the golden test suite; issue #334).
#[test]
fn test_segment_classical_chinese_golden_output() {
    let output = run_litsea(
        &["segment", model_path("classical_chinese.model").to_str().unwrap()],
        Some("子曰君子不器\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "子 曰 君子 不 器\n");

    let output = run_litsea(
        &["segment", model_path("classical_chinese_pos.model").to_str().unwrap()],
        Some("子曰君子不器\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "子/NOUN 曰/VERB 君子/NOUN 不/ADV 器/NOUN\n"
    );
}

/// Pins Cantonese word-segmentation and POS output (same expectations as
/// the golden test suite; issue #382).
#[test]
fn test_segment_cantonese_golden_output() {
    let output = run_litsea(
        &["segment", model_path("cantonese.model").to_str().unwrap()],
        Some("佢唔係我嘅朋友。\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "佢 唔 係 我 嘅 朋友 。\n");

    let output = run_litsea(
        &["segment", model_path("cantonese_pos.model").to_str().unwrap()],
        Some("佢唔係我嘅朋友。\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "佢/PRON 唔/ADV 係/AUX 我/PRON 嘅/PART 朋友/NOUN 。/PUNCT\n"
    );
}

/// Pins Vietnamese word-segmentation and POS output (same expectations as
/// the golden test suite; issue #333). A space inside a word comes out as one space; a space
/// token between two words, joined by the separator, as three.
#[test]
fn test_segment_vietnamese_golden_output() {
    let sentence = "Tôi là sinh viên trường Đại học Kinh tế Hà Nội.\n";
    let output =
        run_litsea(&["segment", model_path("vietnamese.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Tôi   là   sinh viên   trường   Đại học   Kinh tế   Hà Nội .\n"
    );

    let output = run_litsea(
        &["segment", model_path("vietnamese_pos.model").to_str().unwrap()],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Tôi/PRON  /X là/AUX  /X sinh viên/NOUN  /X trường/NOUN  /X Đại học/NOUN  /X \
         Kinh tế/PROPN  /X Hà Nội/PROPN ./PUNCT\n"
    );
}

/// Pins Lao word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #388). A
/// space token between two words, joined by the separator, comes out as
/// three spaces.
#[test]
fn test_segment_lao_golden_output() {
    let sentence = "ວຽງຈັນ ເປັນນະຄອນຫຼວງຂອງປະເທດລາວ\n";
    let output =
        run_litsea(&["segment", model_path("lao.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ວຽງຈັນ   ເປັນ ນະຄອນຫຼວງ ຂອງ ປະເທດ ລາວ\n");

    let output =
        run_litsea(&["segment", model_path("lao_pos.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ວຽງຈັນ/NOUN  /X ເປັນ/VERB ນະຄອນຫຼວງ/NOUN ຂອງ/ADP ປະເທດ/NOUN ລາວ/PRON\n"
    );
}

/// Pins French word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #437):
/// the elided article stays apart from its noun.
#[test]
fn test_segment_french_golden_output() {
    let sentence = "L’école est fermée aujourd’hui.\n";
    let output =
        run_litsea(&["segment", model_path("french.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "L’ école   est   fermée   aujourd’hui .\n"
    );

    let output =
        run_litsea(&["segment", model_path("french_pos.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "L’/DET école/NOUN  /X est/AUX  /X fermée/VERB  /X aujourd’hui/ADV ./PUNCT\n"
    );
}

/// Pins Classical Tibetan word-segmentation and POS output (same model
/// outputs as the golden test suite; issue #416).
#[test]
fn test_segment_classical_tibetan_golden_output() {
    let sentence = "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།\n";
    let output = run_litsea(
        &["segment", model_path("classical_tibetan.model").to_str().unwrap()],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "འདི་ སྐད་ བདག་ གིས་ ཐོས་པ འི་ དུས་ གཅིག་ ན །\n"
    );

    let output = run_litsea(
        &["segment", model_path("classical_tibetan_pos.model").to_str().unwrap()],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "འདི་/DET སྐད་/NOUN བདག་/PRON གིས་/ADP ཐོས་པ/VERB འི་/ADP དུས་/NOUN གཅིག་/NUM ན/ADP །/PUNCT\n"
    );
}

/// Pins Spanish word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #474):
/// a pronoun written together with its verb is a word of its own.
#[test]
fn test_segment_spanish_golden_output() {
    let sentence = "Voy a comprarlo mañana.\n";
    let output =
        run_litsea(&["segment", model_path("spanish.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Voy   a   comprar lo   mañana .\n");

    let output =
        run_litsea(&["segment", model_path("spanish_pos.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Voy/VERB  /X a/ADP  /X comprar/VERB lo/PRON  /X mañana/NOUN ./PUNCT\n"
    );
}

/// Pins Portuguese word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #465):
/// a pronoun after a hyphen is a word of its own, with the hyphen.
#[test]
fn test_segment_portuguese_golden_output() {
    let sentence = "Ela tornou-se médica em 2010.\n";
    let output =
        run_litsea(&["segment", model_path("portuguese.model").to_str().unwrap()], Some(sentence));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Ela   tornou -se   médica   em   2010 .\n"
    );

    let output = run_litsea(
        &["segment", model_path("portuguese_pos.model").to_str().unwrap()],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Ela/PRON  /X tornou/VERB -se/PRON  /X médica/ADJ  /X em/ADP  /X 2010/NUM ./PUNCT\n"
    );
}

/// Pins Russian word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #467).
#[test]
fn test_segment_russian_golden_output() {
    let sentence = "Он родился в 1990 году в Москве.\n";
    for (model, expected) in [
        ("russian.model", "Он   родился   в   1990   году   в   Москве ."),
        (
            "russian_pos.model",
            "Он/PRON  /X родился/VERB  /X в/ADP  /X 1990/ADJ  /X году/NOUN  /X в/ADP  /X Москве/PROPN ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins German word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #439).
#[test]
fn test_segment_german_golden_output() {
    let sentence = "Sie kam am 3. Mai 1990 nach Köln.\n";
    for (model, expected) in [
        ("german.model", "Sie   kam   am   3.   Mai   1990   nach   Köln ."),
        (
            "german_pos.model",
            "Sie/PRON  /X kam/VERB  /X am/ADP  /X 3./ADJ  /X Mai/NOUN  /X 1990/NUM  /X nach/ADP  /X Köln/PROPN ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Persian word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #463).
#[test]
fn test_segment_persian_golden_output() {
    let sentence = "کتابش را به من داد.\n";
    for (model, expected) in [
        ("persian.model", "کتاب ش   را   به   من   داد ."),
        (
            "persian_pos.model",
            "کتاب/NOUN ش/PRON  /X را/ADP  /X به/ADP  /X من/PRON  /X داد/VERB ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Indonesian word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #444).
#[test]
fn test_segment_indonesian_golden_output() {
    let sentence = "Dia menjual rumahnya pada tahun 2010.\n";
    for (model, expected) in [
        ("indonesian.model", "Dia   menjual   rumah nya   pada   tahun   2010 ."),
        (
            "indonesian_pos.model",
            "Dia/PRON  /X menjual/VERB  /X rumah/NOUN nya/PRON  /X pada/ADP  /X tahun/NOUN  /X \
             2010/NUM ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Hebrew word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #442).
#[test]
fn test_segment_hebrew_golden_output() {
    let sentence = "הוא מכר את ביתו בשנת 2010.\n";
    for (model, expected) in [
        ("hebrew.model", "הוא   מכר   את   בית ו   ב שנת   2010 ."),
        (
            "hebrew_pos.model",
            "הוא/PRON  /X מכר/VERB  /X את/ADP  /X בית/NOUN ו/PRON  /X ב/ADP שנת/NOUN  /X \
             2010/NUM ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Turkish word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #476).
#[test]
fn test_segment_turkish_golden_output() {
    let sentence = "Dün evdeki kitabı okuyordum, çok güzeldi.\n";
    for (model, expected) in [
        ("turkish.model", "Dün   evde ki   kitabı   okuyordum ,   çok   güzel di ."),
        (
            "turkish_pos.model",
            "Dün/NOUN  /X evde/NOUN ki/PART  /X kitabı/NOUN  /X okuyordum/VERB ,/PUNCT  /X \
             çok/ADV  /X güzel/ADJ di/AUX ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Romanian word-segmentation and POS output (same model outputs as the
/// golden test suite; issue #466).
#[test]
fn test_segment_romanian_golden_output() {
    let sentence = "Ana și-a luat cartea. Mi-a dat-o ieri.\n";
    for (model, expected) in [
        ("romanian.model", "Ana   și- a   luat   cartea .   Mi- a   dat -o   ieri ."),
        (
            "romanian_pos.model",
            "Ana/PROPN  /X și-/PRON a/AUX  /X luat/VERB  /X cartea/NOUN ./PUNCT  /X \
             Mi-/PRON a/AUX  /X dat/VERB -o/PRON  /X ieri/ADV ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Dutch word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #432).
#[test]
fn test_segment_dutch_golden_output() {
    let sentence = "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi.\n";
    for (model, expected) in [
        (
            "dutch.model",
            "'s   Avonds   las   dr.   Bos   zo'n   boek .   Hij   vond   het   mooi .",
        ),
        (
            "dutch_pos.model",
            "'s/DET  /X Avonds/NOUN  /X las/VERB  /X dr./PROPN  /X Bos/PROPN  /X zo'n/DET  /X \
             boek/NOUN ./PUNCT  /X Hij/PRON  /X vond/VERB  /X het/DET  /X mooi/ADJ ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Czech word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #430).
#[test]
fn test_segment_czech_golden_output() {
    let sentence = "Dne 31. října se zeptal, je-li to pravda.\n";
    for (model, expected) in [
        ("czech.model", "Dne   31 .   října   se   zeptal ,   je - li   to   pravda ."),
        (
            "czech_pos.model",
            "Dne/NOUN  /X 31/NUM ./PUNCT  /X října/NOUN  /X se/PRON  /X zeptal/VERB ,/PUNCT  /X \
             je/AUX -/PUNCT li/PART  /X to/DET  /X pravda/NOUN ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Italian word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #446).
#[test]
fn test_segment_italian_golden_output() {
    let sentence = "Dopo l'esame il dott. Rossi vuole andarsene.\n";
    for (model, expected) in [
        ("italian.model", "Dopo   l' esame   il   dott.   Rossi   vuole   andar se ne ."),
        (
            "italian_pos.model",
            "Dopo/ADP  /X l'/DET esame/NOUN  /X il/DET  /X dott./NOUN  /X Rossi/PROPN  /X \
             vuole/AUX  /X andar/VERB se/PRON ne/PRON ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Hindi word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #539).
#[test]
fn test_segment_hindi_golden_output() {
    let sentence = "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।\n";
    for (model, expected) in [
        ("hindi.model", "डॉ.   शर्मा   अपने   माता - पिता   के   साथ   दिल्ली   गए ।"),
        (
            "hindi_pos.model",
            "डॉ./PART  /X शर्मा/PROPN  /X अपने/PRON  /X माता/NOUN -/PUNCT पिता/NOUN  /X के/ADP  /X \
             साथ/ADP  /X दिल्ली/PROPN  /X गए/AUX ।/PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Arabic word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #540).
#[test]
fn test_segment_arabic_golden_output() {
    let sentence = "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.\n";
    for (model, expected) in [
        (
            "arabic.model",
            "و قال   د.   سامي   إن ه   س يكتب   ل هم   رسالة   بعد   عودت ه   إلى   بيت ه .",
        ),
        (
            "arabic_pos.model",
            "و/CCONJ قال/VERB  /X د./NOUN  /X سامي/PROPN  /X إن/PART ه/PRON  /X س/PART \
             يكتب/VERB  /X ل/ADP هم/PRON  /X رسالة/NOUN  /X بعد/ADP  /X عودت/NOUN ه/PRON  /X \
             إلى/ADP  /X بيت/NOUN ه/PRON ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Afrikaans word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #422).
#[test]
fn test_segment_afrikaans_golden_output() {
    let sentence = "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie.\n";
    for (model, expected) in [
        (
            "afrikaans.model",
            "Ds.   Botha   het   nie   'n   foto   van   die   Suid-Afrikaanse   skool   gekry   nie .",
        ),
        (
            "afrikaans_pos.model",
            "Ds./NOUN  /X Botha/PROPN  /X het/AUX  /X nie/ADV  /X 'n/DET  /X foto/NOUN  /X \
             van/ADP  /X die/DET  /X Suid-Afrikaanse/ADJ  /X skool/NOUN  /X gekry/VERB  /X \
             nie/PART ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Marathi word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #455).
#[test]
fn test_segment_marathi_golden_output() {
    let sentence = "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.\n";
    for (model, expected) in [
        (
            "marathi.model",
            "डॉ.   पाटील   यांनी   काल   पुण्यात   आई - वडिलांना   एक   पुस्तक   दिले .",
        ),
        (
            "marathi_pos.model",
            "डॉ./PROPN  /X पाटील/PROPN  /X यांनी/PRON  /X काल/NOUN  /X पुण्यात/PROPN  /X \
             आई/NOUN -/PUNCT वडिलांना/NOUN  /X एक/NUM  /X पुस्तक/NOUN  /X दिले/VERB ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Pins Polish word-segmentation and POS output (same model outputs as the golden
/// test suite; issue #464).
#[test]
fn test_segment_polish_golden_output() {
    let sentence = "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.\n";
    for (model, expected) in [
        (
            "polish.model",
            "Kupił em   książkę   przed   oddziałem   banku   i   chciał by m   ją   przeczytać .",
        ),
        (
            "polish_pos.model",
            "Kupił/VERB em/AUX  /X książkę/NOUN  /X przed/ADP  /X oddziałem/NOUN  /X banku/NOUN  /X \
             i/CCONJ  /X chciał/VERB by/AUX m/AUX  /X ją/PRON  /X przeczytać/VERB ./PUNCT",
        ),
    ] {
        let output = run_litsea(&["segment", model_path(model).to_str().unwrap()], Some(sentence));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{expected}\n"), "{model}");
    }
}

/// Returns the first `n` lines of the benchmark corpus of a language, each
/// with its newline.
fn corpus_head(language: Language, n: usize) -> String {
    let text = bundled::corpus_text(language);
    text.lines().take(n).map(|line| format!("{line}\n")).collect()
}

/// Pins `segment --format tsv` (issue #358) on Vietnamese: the tokens of
/// the default output separated by tabs, so a space inside a word and a
/// space token between two words read apart. With a POS model, every token
/// is `word/POS`, the space tokens included.
#[test]
fn test_segment_tsv_vietnamese_golden_output() {
    let sentence = "Tôi là sinh viên trường Đại học Kinh tế Hà Nội.\n";
    let output = run_litsea(
        &["segment", "--format", "tsv", model_path("vietnamese.model").to_str().unwrap()],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Tôi\t \tlà\t \tsinh viên\t \ttrường\t \tĐại học\t \tKinh tế\t \tHà Nội\t.\n"
    );

    let output = run_litsea(
        &[
            "segment",
            "--format",
            "tsv",
            model_path("vietnamese_pos.model").to_str().unwrap(),
        ],
        Some(sentence),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Tôi/PRON\t /X\tlà/AUX\t /X\tsinh viên/NOUN\t /X\ttrường/NOUN\t /X\tĐại học/NOUN\t /X\t\
         Kinh tế/PROPN\t /X\tHà Nội/PROPN\t./PUNCT\n"
    );
}

/// Pins `segment --format tsv` (issue #358) on every bundled model: the
/// output has the tokens of the default output, separated by tabs instead
/// of spaces (the input has no tab, so no token holds one), and the tokens
/// of each line, put together, give back the trimmed input line (with a
/// POS model, once each token's `/POS` is dropped).
#[test]
fn test_segment_tsv_same_tokens_as_space() {
    let mut failures = Vec::new();
    for bundled in &bundled::models() {
        let (model, pos) = (&bundled.name, bundled.pos);
        let input = corpus_head(bundled.language, 30);
        let model_owned = bundled.path();
        let model_str = model_owned.to_str().unwrap();
        let space = run_litsea(&["segment", model_str], Some(&input));
        let tsv = run_litsea(&["segment", "--format", "tsv", model_str], Some(&input));
        if !space.status.success() || !tsv.status.success() {
            failures.push(format!("{model}: {}", String::from_utf8_lossy(&tsv.stderr)));
            continue;
        }
        let space_out = String::from_utf8(space.stdout).expect("UTF-8 output");
        let tsv_out = String::from_utf8(tsv.stdout).expect("UTF-8 output");
        if !tsv_out.contains('\t') {
            failures.push(format!("{model}: no tab in the tsv output"));
        }
        if tsv_out.replace('\t', " ") != space_out {
            failures.push(format!("{model}: the tsv output with spaces for tabs differs"));
        }
        let expected: Vec<&str> =
            input.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        let rebuilt: Vec<String> = tsv_out
            .lines()
            .map(|line| {
                line.split('\t')
                    .map(|token| match (pos, token.rfind('/')) {
                        (true, Some(slash)) => &token[..slash],
                        _ => token,
                    })
                    .collect()
            })
            .collect();
        if rebuilt != expected {
            failures.push(format!("{model}: the tsv tokens do not give back the input lines"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Pins `--threads` with `--format tsv` (issues #185, #358): the parallel
/// output is byte-identical to the single-threaded one, for a segmentation
/// and a POS model.
#[test]
fn test_segment_tsv_threads_output_identical() {
    // Corpus lines with empty, whitespace-only and padded lines between.
    let mut input = String::new();
    for (i, line) in corpus_head(Language::Vietnamese, 120).lines().enumerate() {
        match i % 4 {
            0 => input.push_str(&format!("{line}\n\n")),
            1 => input.push_str(&format!("  {line}  \n")),
            2 => input.push_str(&format!("{line}\n   \n")),
            _ => input.push_str(&format!("{line}\n")),
        }
    }
    for model in ["vietnamese.model", "vietnamese_pos.model"] {
        let model_owned = model_path(model);
        let model_str = model_owned.to_str().unwrap();
        let sequential = run_litsea(&["segment", "--format", "tsv", model_str], Some(&input));
        assert!(sequential.status.success(), "{model}");
        for threads in ["2", "4"] {
            let parallel = run_litsea(
                &["segment", "--format", "tsv", "--threads", threads, model_str],
                Some(&input),
            );
            assert!(parallel.status.success(), "{model} --threads {threads}");
            assert_eq!(
                parallel.stdout, sequential.stdout,
                "{model}: --threads {threads} diverged from single-threaded output"
            );
        }
    }
}

/// Pins the tab check of `segment --format tsv` (issue #358): a line that
/// still contains a tab once trimmed ends the command with exit code 1 and
/// an error naming it; the lines before it are written, on the sequential
/// and the parallel path alike; a line with tabs only at its ends passes.
/// Without `--format tsv` the same input is segmented as before.
#[test]
fn test_segment_tsv_rejects_tabs() {
    let input = "I am here.\n\n\tYou are there.\t\nWe\tgo.\nLast line.\n";
    let lines_before = "I am here.\n\nYou are there.\n";
    for model in ["english.model", "english_pos.model"] {
        let model_owned = model_path(model);
        let model_str = model_owned.to_str().unwrap();
        let expected = run_litsea(&["segment", "--format", "tsv", model_str], Some(lines_before));
        assert!(expected.status.success(), "{model}");
        assert_eq!(String::from_utf8_lossy(&expected.stdout).lines().count(), 2, "{model}");
        for threads in ["1", "2"] {
            let output = run_litsea(
                &["segment", "--format", "tsv", "--threads", threads, model_str],
                Some(input),
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{model} --threads {threads}: {stderr}");
            assert!(
                stderr.contains("Error: input line 4 contains a tab"),
                "{model} --threads {threads}: {stderr}"
            );
            assert_eq!(output.stdout, expected.stdout, "{model} --threads {threads}");
        }
    }

    let output =
        run_litsea(&["segment", model_path("english.model").to_str().unwrap()], Some(input));
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "I   am   here .\nYou   are   there .\nWe \t go .\nLast   line .\n"
    );
}

/// Pins that `segment --format tsv` writes the format `evaluate --format
/// tsv` reads (issue #358): a model's own output, used as the gold corpus,
/// scores 100%, with a segmentation and with a POS model.
#[test]
fn test_segment_tsv_round_trip_through_evaluate() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut failures = Vec::new();
    for bundled in &bundled::models() {
        if !matches!(bundled.language, Language::Japanese | Language::Vietnamese) {
            continue;
        }
        let (model, pos) = (&bundled.name, bundled.pos);
        let model_owned = bundled.path();
        let model_str = model_owned.to_str().unwrap();
        let output = run_litsea(
            &["segment", "--format", "tsv", model_str],
            Some(&corpus_head(bundled.language, 20)),
        );
        assert!(output.status.success(), "{model}: {}", String::from_utf8_lossy(&output.stderr));
        let gold = dir.path().join(format!("{model}.tsv"));
        std::fs::write(&gold, &output.stdout).expect("write gold");

        let args = ["evaluate", "--format", "tsv", model_str, gold.to_str().unwrap()];
        let output = run_litsea(&args, None);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected: &[&str] = if pos {
            &["Word F1: 100.00%", "Tagged Word F1: 100.00%"]
        } else {
            &["Word F1: 100.00%", "Boundary F1: 100.00%"]
        };
        for metric in expected {
            if !output.status.success() || !stderr.lines().any(|line| line.trim() == *metric) {
                failures.push(format!("{model}: no {metric:?} in {stderr}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Pins the values of `segment --format`: anything but `space` and `tsv`
/// is refused at argument parsing.
#[test]
fn test_segment_format_rejects_unknown_value() {
    let output = run_litsea(
        &["segment", "--format", "json", model_path("japanese.model").to_str().unwrap()],
        Some("テスト\n"),
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid value 'json'"));
}

/// Pins `--threads` (issue #185): parallel output must be byte-identical
/// to the single-threaded default, including trim/empty-line handling and
/// input order, for a segmentation and a POS model.
#[test]
fn test_segment_threads_output_identical() {
    // Enough lines to split across several workers, with varied lengths,
    // empty lines, whitespace-only lines, and surrounding whitespace.
    // Every content line embeds its index, so any reordering (across
    // workers or within a worker) changes the output — a symmetric input
    // would let an order bug cancel out invisibly.
    let mut input = String::new();
    for i in 0..120 {
        match i % 5 {
            0 => input.push_str(&format!("これは{i}番目のテストです。\n")),
            1 => input.push_str(&format!("  価格は{i}円です。  \n")),
            2 => input.push('\n'),
            3 => input.push_str(&format!("東京都{i}に住んでいます。私の猫は可愛い。\n")),
            _ => input.push_str("   \n"),
        }
    }

    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();
    let sequential = run_litsea(&["segment", model], Some(&input));
    assert!(sequential.status.success());
    for threads in ["2", "4"] {
        let parallel = run_litsea(&["segment", "--threads", threads, model], Some(&input));
        assert!(parallel.status.success());
        assert_eq!(
            parallel.stdout, sequential.stdout,
            "--threads {threads} diverged from single-threaded output"
        );
    }

    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();
    let sequential = run_litsea(&["segment", pos_model], Some(&input));
    assert!(sequential.status.success());
    let parallel = run_litsea(&["segment", "--threads", "4", pos_model], Some(&input));
    assert!(parallel.status.success());
    assert_eq!(parallel.stdout, sequential.stdout, "POS model: --threads 4 diverged");
}

/// Pins that `--threads` stops where the single-threaded path stops on a
/// read error (issue #358): a line of invalid UTF-8 ends the command with
/// exit code 1 after the lines before it are written, for any thread count
/// and with a segmentation and a POS model.
#[test]
fn test_segment_threads_read_error_writes_lines_before() {
    let mut input = b"I am here.\nYou are there.\nBad ".to_vec();
    input.push(0xff);
    input.extend_from_slice(b" line.\nLast.\n");
    for model in ["english.model", "english_pos.model"] {
        let model_owned = model_path(model);
        let model_str = model_owned.to_str().unwrap();
        let expected = run_litsea(&["segment", model_str], Some("I am here.\nYou are there.\n"));
        assert!(expected.status.success(), "{model}");
        for threads in ["1", "2", "4"] {
            let output = run_litsea_bytes(&["segment", "--threads", threads, model_str], &input);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{model} --threads {threads}: {stderr}");
            assert!(stderr.contains("valid UTF-8"), "{model} --threads {threads}: {stderr}");
            assert_eq!(output.stdout, expected.stdout, "{model} --threads {threads}");
        }
    }
}

/// Pins `--threads` validation: zero is rejected at argument parsing.
#[test]
fn test_segment_threads_rejects_zero() {
    let output = run_litsea(
        &["segment", "--threads", "0", model_path("japanese.model").to_str().unwrap()],
        Some("これはテストです。\n"),
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--threads"), "unexpected stderr: {stderr}");
}

/// Pins the output of a POS model: word/POS pairs (same expectation as the
/// golden suite).
#[test]
fn test_segment_pos_golden_output() {
    let output = run_litsea(
        &["segment", model_path("japanese_pos.model").to_str().unwrap()],
        Some("これはテストです。\n"),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n"
    );
}

/// `--no-pos` leaves out the tags of a POS model (issue #504), with every
/// format and number of threads, and changes nothing else: the words are
/// those of the output with tags. A segmentation model has none to leave out.
#[test]
fn test_segment_no_pos() {
    let input = corpus_head(Language::Vietnamese, 40);
    let segment = |options: &[&str], model: &str| {
        let model = model_path(model);
        let args = [&["segment"][..], options, &[model.to_str().unwrap()]].concat();
        let output = run_litsea(&args, Some(&input));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).expect("UTF-8 output")
    };
    let words = segment(&["--format", "tsv", "--no-pos"], "vietnamese_pos.model");
    let tagged = segment(&["--format", "tsv"], "vietnamese_pos.model");
    let without_tags: String = tagged
        .lines()
        .map(|line| {
            let words = line.split('\t').map(|token| token.rsplit_once('/').expect("a tag").0);
            words.collect::<Vec<_>>().join("\t") + "\n"
        })
        .collect();
    assert_eq!(words, without_tags);
    for threads in ["2", "4"] {
        let options = ["--format", "tsv", "--no-pos", "--threads", threads];
        assert_eq!(segment(&options, "vietnamese_pos.model"), words, "--threads {threads}");
    }
    assert_eq!(segment(&["--no-pos"], "vietnamese_pos.model"), words.replace('\t', " "));
    assert_eq!(segment(&["--no-pos"], "vietnamese.model"), segment(&[], "vietnamese.model"));
}

/// The model says its language and its kind (issue #504): the commands that
/// read one have no options for them.
#[test]
fn test_the_model_tells_the_language_and_the_kind() {
    let model = model_path("japanese_pos.model");
    let model = model.to_str().unwrap();
    for option in [&["-l", "japanese"][..], &["--language", "japanese"], &["--pos"]] {
        for args in [&["segment", model][..], &["evaluate", model, "gold.txt"]] {
            let message = run_failing(&[args, option].concat());
            let expected = format!("unexpected argument '{}' found", option[0]);
            assert!(message.contains(&expected), "{args:?} {option:?}: {message}");
        }
    }
}

/// A model of litsea 0.20 or earlier is not read, and the error says what to
/// do (issue #504). So is any other file.
#[test]
fn test_an_old_model_is_an_error() {
    let dir = TrainDir::new();
    let gold = dir.write("gold.txt", UNTAGGED);
    let hint = "use the model that was released with this version of litsea, or train it again";
    for (content, expected) in [
        ("litsea-segmentation v2\nUW4:x\t0.5\n0\n", hint),
        ("litsea-two-stage v1\n[params]\n", hint),
        ("UW4:x\t0.5\n0\n", hint),
        ("2\nNOUN\nVERB\nUW4:x\tNOUN\t0.5\n", "the file is not a model"),
        (UNTAGGED, "the file is not a model"),
    ] {
        let model = dir.write("old.model", content);
        let out = dir.path("out.model");
        for args in [
            &["segment", &model][..],
            &["evaluate", &model, &gold],
            &["model", "info", &model],
            &["model", "prune", "-n", "1", &model, &out],
            &["train", "-l", "ja", "--adaboost", "-m", &model, &gold, &out],
        ] {
            let message = run_failing(args);
            assert!(message.contains(expected), "{args:?}: {message}");
        }
    }
    assert_eq!(dir.names(), ["gold.txt", "old.model"]);
}

/// Pins issue #281: a byte order mark at the start of stdin is ignored on
/// every read path (with and without tags, single-threaded and `--threads`),
/// and a BOM-only first line is skipped like an empty line. A U+FEFF
/// anywhere else, including a second one at the start, is read as text.
#[test]
fn test_segment_bom() {
    let model_owned = model_path("japanese.model");
    let pos_model_owned = model_path("japanese_pos.model");
    // Two lines, so that --threads 2 hands one to each worker.
    let input = "雪だるまを作る\n新幹線で帰る\n";
    for (pos, model) in [(false, &model_owned), (true, &pos_model_owned)] {
        for threads in ["1", "2"] {
            let args = ["segment", "--threads", threads, model.to_str().unwrap()];
            let segment = |input: &str| {
                let output = run_litsea(&args, Some(input));
                assert!(
                    output.status.success(),
                    "stderr: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                String::from_utf8(output.stdout).unwrap()
            };
            let case = format!("tags: {pos}, --threads {threads}");

            let expected = segment(input);
            assert_eq!(segment(&format!("\u{FEFF}{input}")), expected, "{case}: BOM");
            assert_eq!(
                segment(&format!("\u{FEFF}\n{input}")),
                expected,
                "{case}: BOM-only first line"
            );

            let second_line = segment("雪だるまを作る\n\u{FEFF}新幹線で帰る\n");
            assert!(
                second_line.lines().nth(1).is_some_and(|line| line.starts_with('\u{FEFF}')),
                "{case}: U+FEFF at the start of the second line: {second_line:?}"
            );
            let second_bom = segment(&format!("\u{FEFF}\u{FEFF}{input}"));
            assert!(second_bom.starts_with('\u{FEFF}'), "{case}: second BOM: {second_bom:?}");
        }
    }
}

/// A tagged corpus of a few sentences, for training.
const TAGGED: &str = "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n\
                      それ/PRON は/ADP 猫/NOUN です/AUX 。/PUNCT\n\
                      この/DET ペン/NOUN は/ADP 長い/ADJ です/AUX 。/PUNCT\n";

/// The words of [`TAGGED`] without their tags.
const UNTAGGED: &str = "これ は テスト です 。\nそれ は 猫 です 。\nこの ペン は 長い です 。\n";

/// A directory for the files of a training test.
struct TrainDir(tempfile::TempDir);

impl TrainDir {
    fn new() -> Self {
        TrainDir(tempfile::tempdir().expect("tempdir"))
    }

    /// The path of a file in the directory.
    fn path(&self, name: &str) -> String {
        self.0.path().join(name).to_str().expect("UTF-8").to_string()
    }

    /// Writes a file and returns its path.
    fn write(&self, name: &str, content: &str) -> String {
        std::fs::write(self.0.path().join(name), content).expect("write");
        self.path(name)
    }

    /// The names of the files in the directory.
    fn names(&self) -> Vec<String> {
        let entries = std::fs::read_dir(self.0.path()).expect("read_dir");
        let mut names: Vec<String> = entries
            .map(|entry| entry.expect("entry").file_name().into_string().expect("UTF-8"))
            .collect();
        names.sort();
        names
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.path().join(name)).expect("read")
    }

    /// Trains a model of the name `model` and returns its text and what
    /// the command said.
    fn train(&self, options: &[&str], corpora: &[&str], model: &str) -> (String, String) {
        let model_path = self.path(model);
        let mut args = vec!["train"];
        args.extend_from_slice(options);
        args.extend_from_slice(corpora);
        args.push(&model_path);
        let output = run_litsea(&args, None);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{args:?}: {stderr}");
        (self.read(model), stderr)
    }
}

/// Runs a command that must fail, and returns what it says.
fn run_failing(args: &[&str]) -> String {
    let output = run_litsea(args, None);
    assert!(!output.status.success(), "expected {args:?} to fail");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Issue #504: one command makes a model of a corpus that `segment` takes.
/// A tagged corpus gives the same segmentation model as its words alone,
/// and with `--pos` a model that tags.
#[test]
fn test_train_from_a_corpus() {
    let dir = TrainDir::new();
    let tagged = dir.write("tagged.txt", TAGGED);
    let untagged = dir.write("untagged.txt", UNTAGGED);

    let (model, stderr) = dir.train(&["-l", "japanese"], &[&untagged], "words.model");
    assert!(stderr.contains("Accuracy: 100.00%"), "{stderr}");
    assert_eq!(dir.train(&["-l", "japanese"], &[&tagged], "tagged.model").0, model);
    let output = run_litsea(&["segment", &dir.path("words.model")], Some("これはペンです。\n"));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "これ は ペン です 。\n");

    let (_, stderr) = dir.train(&["-l", "japanese", "--pos"], &[&tagged], "pos.model");
    assert!(stderr.contains("Stage 2 (tagging) Accuracy: 100.00%"), "{stderr}");
    let output = run_litsea(&["segment", &dir.path("pos.model")], Some("これはペンです。\n"));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "これ/PRON は/ADP ペン/NOUN です/AUX 。/PUNCT\n"
    );
}

/// A corpus with tabs keeps the spaces of its sentences without an option
/// for it, and `--format` states the form where the file does not show it.
#[test]
fn test_train_reads_the_form_of_the_corpus() {
    let dir = TrainDir::new();
    let tsv = dir.write("corpus.tsv", "나는\t \t봄\t.\n봄\t \t나는\t.\n");
    let (model, _) = dir.train(&["-l", "korean"], &[&tsv], "tsv.model");
    let has_space =
        |model: &str| model.lines().any(|line| line.starts_with("UW") && line.contains(": \t"));
    assert!(has_space(&model), "expected a feature with the space character: {model}");
    let (stated, _) = dir.train(&["-l", "korean", "--format", "tsv"], &[&tsv], "stated.model");
    assert_eq!(stated, model);

    let message =
        run_failing(&["train", "-l", "ko", "--format", "space", &tsv, &dir.path("space.model")]);
    assert!(message.contains("corpus.tsv: line 1 has a tab"), "{message}");
}

/// Several corpora are trained on as if they were one file, in their order,
/// whatever the form of each. A byte order mark at the start of a corpus is
/// no part of its first word (issue #281).
#[test]
fn test_train_on_several_corpora() {
    let dir = TrainDir::new();
    let (first, rest) = TAGGED.split_once('\n').expect("two lines");
    let whole = dir.write("whole.txt", TAGGED);
    let first = dir.write("first.tsv", &format!("\u{FEFF}{}\n", first.replace(' ', "\t")));
    let rest = dir.write("rest.txt", rest);
    for options in [&["-l", "ja"][..], &["-l", "ja", "--pos"]] {
        let (expected, _) = dir.train(options, &[&whole], "whole.model");
        let (model, _) = dir.train(options, &[&first, &rest], "parts.model");
        assert_eq!(model, expected, "{options:?}");
    }
}

/// `--tag-free` and `--prune` shape the model, `model info` shows it, and
/// `model prune` keeps the features that `train --prune` keeps, with their
/// first weights.
#[test]
fn test_train_tag_free_and_prune() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.txt", UNTAGGED);
    let info = |name: &str| {
        let output = run_litsea(&["model", "info", &dir.path(name)], None);
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).into_owned()
    };

    dir.train(&["-l", "ja"], &[&corpus], "whole.model");
    assert!(info("whole.model").contains("Tag-free: no\n"), "{}", info("whole.model"));
    dir.train(&["-l", "ja", "--tag-free"], &[&corpus], "tag_free.model");
    assert!(info("tag_free.model").contains("Tag-free: yes\n"), "{}", info("tag_free.model"));

    let (pruned, _) = dir.train(&["-l", "ja", "--prune", "6"], &[&corpus], "pruned.model");
    let shown = info("pruned.model");
    assert!(
        shown.starts_with("Language: japanese\nKind: segmentation\nFeatures: 6\n"),
        "{shown}"
    );
    let output = run_litsea(
        &["model", "prune", "-n", "6", &dir.path("whole.model"), &dir.path("later.model")],
        None,
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let later = dir.read("later.model");
    let features = |model: &str| -> Vec<String> {
        let weights = model.lines().filter_map(|line| line.split_once('\t'));
        weights.map(|(feature, _)| feature.to_string()).collect()
    };
    assert_eq!(features(&later), features(&pruned));
    assert_ne!(later, pruned);
}

/// `--dev` prints a score for every epoch, and changes nothing in the
/// model.
#[test]
fn test_train_dev() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.txt", TAGGED);
    let dev = dir.write("dev.txt", "これ/PRON は/ADP 猫/NOUN です/AUX 。/PUNCT\n");
    for (options, score) in [
        (&["-l", "ja", "--epochs", "3"][..], "Epoch 3/3: Word F1 100.00%\n"),
        (
            &["-l", "ja", "--epochs", "3", "--pos"],
            "Epoch 3/3: Word F1 100.00%, Tagged Word F1 100.00%\n",
        ),
    ] {
        let (expected, stderr) = dir.train(options, &[&corpus], "without.model");
        assert!(!stderr.contains("Epoch"), "{stderr}");
        let mut options = options.to_vec();
        options.extend(["--dev", &dev]);
        let (model, stderr) = dir.train(&options, &[&corpus], "with.model");
        assert_eq!(stderr.matches("Epoch ").count(), 3, "{stderr}");
        assert!(stderr.contains(score), "{stderr}");
        assert_eq!(model, expected, "{options:?}");
    }

    // `--format` is for the dev corpus as well: without a tab in it, only
    // the option tells that "Hà Nội" is one word.
    let corpus = dir.write("corpus.tsv", "Hà Nội\t \tđẹp\nđẹp\t \tHà Nội\n");
    let dev = dir.write("dev.tsv", "Hà Nội\n");
    let options = ["-l", "vi", "--epochs", "5", "--format", "tsv", "--dev", &dev];
    let (_, stderr) = dir.train(&options, &[&corpus], "tsv.model");
    assert!(stderr.contains("Epoch 5/5: Word F1 100.00%\n"), "{stderr}");
}

/// `--adaboost` boosts, and `-m` goes on from a model: five rounds after
/// five give the features of ten. It has to be a segmentation model of the
/// language.
#[test]
fn test_train_adaboost() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.txt", UNTAGGED);
    let boost = |iterations: &str, base: Option<&str>, model: &str| {
        let mut options = vec!["-l", "ja", "--adaboost", "-i", iterations, "-t", "0.0001"];
        if let Some(base) = base {
            options.extend(["-m", base]);
        }
        dir.train(&options, &[&corpus], model).0
    };
    let features = |model: &str| -> Vec<String> {
        model
            .lines()
            .skip_while(|line| *line != "[boundary]")
            .filter_map(|line| line.split_once('\t'))
            .map(|(f, _)| f.into())
            .collect()
    };
    let five = boost("5", None, "five.model");
    let ten = boost("10", None, "ten.model");
    assert!(features(&five).len() <= 5, "{five}");
    assert_ne!(features(&five), features(&ten));
    let resumed = boost("5", Some(&dir.path("five.model")), "resumed.model");
    assert_eq!(features(&resumed), features(&ten));

    let out = dir.path("out.model");
    for (language, base, expected) in [
        ("zh", dir.path("five.model"), "japanese"),
        (
            "ja",
            model_path("japanese_pos.model").to_str().unwrap().to_string(),
            "POS model",
        ),
    ] {
        let args = ["train", "-l", language, "--adaboost", "-m", &base, &corpus, &out];
        let message = run_failing(&args);
        assert!(message.contains(expected), "{message}");
    }
    assert!(!std::path::Path::new(&out).exists());
}

/// Options that make no sense together are refused, and so is a missing
/// language.
#[test]
fn test_train_rejects_options() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.txt", TAGGED);
    let model = dir.path("out.model");
    for options in [
        &["--pos", "--tag-free"][..],
        &["--pos", "--prune", "5"],
        &["--pos", "--adaboost"],
        &["--adaboost", "--epochs", "5"],
        &["--adaboost", "--prune", "5"],
        &["--adaboost", "--dev", "dev.txt"],
        &["--iterations", "5"],
        &["--threshold", "0.1"],
        &["--load-model", "base.model"],
        &["--stage2-features", "full"],
        &["--dominance", "0.9"],
    ] {
        let mut args = vec!["train", "-l", "ja"];
        args.extend_from_slice(options);
        args.extend([corpus.as_str(), model.as_str()]);
        let message = run_failing(&args);
        assert!(
            message.contains("cannot be used with") || message.contains("required arguments"),
            "{options:?}: {message}"
        );
    }
    for options in [&["--epochs", "0"][..], &["--prune", "0"]] {
        let mut args = vec!["train", "-l", "ja"];
        args.extend_from_slice(options);
        args.extend([corpus.as_str(), model.as_str()]);
        let message = run_failing(&args);
        assert!(message.contains("0 is not in 1.."), "{options:?}: {message}");
    }
    let message = run_failing(&["train", &corpus, &model]);
    assert!(message.contains("--language <LANGUAGE>"), "{message}");
    assert!(!std::path::Path::new(&model).exists());
}

/// A mistake in a corpus or in a path is named before the training starts.
#[test]
fn test_train_errors() {
    let dir = TrainDir::new();
    let tagged = dir.write("tagged.txt", TAGGED);
    let untagged = dir.write("untagged.txt", UNTAGGED);
    let broken = dir.write("broken.txt", &TAGGED.replace("猫/NOUN", "猫"));
    let model = dir.path("out.model");

    let message = run_failing(&["train", "-l", "ja", &broken, &model]);
    assert!(message.contains("broken.txt: line 2: '猫' has no UPOS"), "{message}");
    // The corpus without tags is named, not the other one.
    let message = run_failing(&["train", "-l", "ja", "--pos", &tagged, &untagged, &model]);
    assert!(message.contains("untagged.txt has none"), "{message}");
    // That of --dev is checked before the training, whose error comes later.
    let dev = dir.write("dev.txt", UNTAGGED);
    for corpus in [&tagged, &untagged] {
        let args = ["train", "-l", "ja", "--pos", "--dev", &dev, corpus, &model];
        let message = run_failing(&args);
        assert!(message.contains("dev.txt has none"), "{message}");
    }
    let message = run_failing(&["train", "-l", "ja", "/nonexistent.txt", &model]);
    assert!(message.contains("cannot read corpus /nonexistent.txt"), "{message}");
    assert!(!std::path::Path::new(&model).exists());

    std::fs::create_dir(dir.path("directory")).expect("create_dir");
    for place in ["no/out.model", "directory", "new/"] {
        let message = run_failing(&["train", "-l", "ja", &tagged, &dir.path(place)]);
        assert!(message.contains("cannot write"), "{place:?}: {message}");
        assert!(!message.contains("Result Metrics"), "{place:?}: {message}");
    }
    assert_eq!(
        dir.names(),
        ["broken.txt", "dev.txt", "directory", "tagged.txt", "untagged.txt"]
    );
}

/// A model that cannot be written, here for a limit on the size of files,
/// leaves the one that was there before, and nothing else.
#[cfg(unix)]
#[test]
fn test_a_failed_write_keeps_the_model() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.txt", TAGGED);
    let (before, _) = dir.train(&["-l", "ja", "--epochs", "1"], &[&corpus], "out.model");
    let output = Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 1; exec \"$@\"", "sh"])
        .args([env!("CARGO_BIN_EXE_litsea"), "train", "-l", "ja", &corpus])
        .arg(dir.path("out.model"))
        .output()
        .expect("sh");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("Result Metrics"), "{stderr}");
    assert!(stderr.contains("cannot write"), "{stderr}");
    assert_eq!(dir.read("out.model"), before);
    assert_eq!(dir.names(), ["corpus.txt", "out.model"]);
}

/// With the model forgotten, the last corpus is where the model goes: it
/// must stay as it is. A model can be written again.
#[test]
fn test_train_does_not_overwrite_a_corpus() {
    let dir = TrainDir::new();
    let first = dir.write("first.txt", TAGGED);
    let last = dir.write("last.txt", UNTAGGED);
    let message = run_failing(&["train", "-l", "ja", &first, &last]);
    assert!(message.contains("last.txt exists and is not a model"), "{message}");
    assert_eq!(dir.read("last.txt"), UNTAGGED);

    for options in [&["-l", "ja"][..], &["-l", "ja", "--pos"], &["-l", "ja"]] {
        dir.train(options, &[&first], "out.model");
    }
}

/// `model info` on the bundled models of both kinds, and `model prune` on
/// the kind that it cannot prune.
#[test]
fn test_model_info() {
    let info = |name: &str| {
        let output = run_litsea(&["model", "info", model_path(name).to_str().unwrap()], None);
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let segmentation = info("japanese.model");
    assert_eq!(
        segmentation,
        "Language: japanese\nKind: segmentation\nFeatures: 39484\nTag-free: no\nBias: 0\n"
    );
    assert!(info("korean.model").contains("Tag-free: yes\n"));
    let hebrew = info("hebrew.model");
    let known = hebrew.split_once("\nKnown words: ").expect("a line for the words").1;
    let expected = Model::open(&model_path("hebrew.model")).expect("a model").num_known_words();
    assert_eq!(known, format!("{expected}\n"));
    let pos = info("japanese_pos.model");
    assert!(pos.starts_with("Language: japanese\nKind: pos\nStage 1 features: "), "{pos}");
    assert!(pos.contains("\nTags: ADJ ADP ADV AUX CCONJ "), "{pos}");
    assert!(pos.ends_with("\nDominance: 0.99\n"), "{pos}");

    let dir = TrainDir::new();
    let model = model_path("japanese_pos.model");
    let out = dir.path("out.model");
    let message = run_failing(&["model", "prune", "-n", "5", model.to_str().unwrap(), &out]);
    assert!(message.contains("only a segmentation model can be pruned"), "{message}");
}

/// A reader that closes the pipe early, such as `grep -q`, is no error for
/// `model info`.
#[test]
fn test_model_info_into_a_closed_pipe() {
    let (reader, writer) = std::io::pipe().expect("pipe");
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_litsea"))
        .args(["model", "info"])
        .arg(model_path("korean.model"))
        .stdout(writer)
        .output()
        .expect("failed to spawn litsea");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{:?}: {stderr}", output.status);
    assert_eq!(stderr, "");
}

/// The help lists every command with what it does, and `--help` of a command
/// says more than that.
#[test]
fn test_help() {
    let help = |args: &[&str]| {
        let output = run_litsea(args, None);
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).expect("UTF-8 output")
    };
    let mut failures = Vec::new();
    for (args, expected) in [
        (&["--help"][..], "Train a model from a corpus"),
        (&["--help"], "Segment sentences"),
        (&["--help"], "Evaluate a model against a held-out gold corpus"),
        (&["--help"], "Show what a model file holds, or prune it"),
        (&["model", "--help"], "Show what a model file holds"),
        (&["model", "--help"], "Keep only the features with the largest weights"),
        (&["train", "--help"], "Ctrl-C ends the training early"),
        (&["segment", "--help"], "a POS model the words and their UPOS tags"),
        (&["evaluate", "--help"], "A POS model is scored on its tags too"),
        (
            &["model", "prune", "--help"],
            "keeps the same features, but trains again with these alone",
        ),
        (&["--help"], "Make a training corpus from a treebank"),
        (&["corpus", "--help"], "Make a corpus from the CoNLL-U files of a treebank"),
        (
            &["corpus", "--help"],
            "Rewrite and add sentences, for what a treebank does not show",
        ),
        (
            &["corpus", "--help"],
            "Put some of the sentences into one line with the one before",
        ),
        (&["corpus", "convert", "--help"], "trains both kinds of model"),
        (
            &["corpus", "augment", "--help"],
            "Language of the corpus: japanese, chinese, english, thai, classical_chinese, vietnamese, \
             cantonese, lao, french, classical_tibetan, spanish, portuguese, russian, german, indonesian, \
             hebrew, turkish, romanian, dutch, czech, italian, polish",
        ),
        (
            &["corpus", "convert", "--help"],
            "to cut its words in one way: turkish, romanian, czech, italian, hindi, \
             arabic, afrikaans, marathi, polish. The treebanks",
        ),
        (
            &["corpus", "augment", "--help"],
            "[default: 10, 20 for Russian, German, Turkish and Italian, and 40 for Romanian]",
        ),
        (
            &["corpus", "augment", "--help"],
            "0.0..=1.0 (Romanian, Czech, Polish) [default: 1]",
        ),
        (
            &["corpus", "augment", "--help"],
            "[default: 0.25, 0.5 for Turkish, and 0.4 for Italian and Polish]",
        ),
        (
            &["corpus", "augment", "--help"],
            "The corpus must have tags [default: 60, 200 for Romanian, 600 for Dutch, 40 for Czech, \
             20 for Italian, and 4 for Polish]",
        ),
        (
            &["corpus", "augment", "--help"],
            "[default: 0.5, 0.6 for Italian, and 0.1 for Polish]",
        ),
        (
            &["corpus", "augment", "--help"],
            "[default: 600, 300 for English and Italian, and 1200 for German]",
        ),
        (
            &["corpus", "augment", "--help"],
            "a word of another script (Chinese, Cantonese, Thai, Classical Chinese, Classical \
             Tibetan). The corpus must have tags [default: 100, and 200 for Chinese and Cantonese]",
        ),
        (
            &["corpus", "augment", "--help"],
            "(`U.S.`), in the place of one in capital letters (Lao) [default: 50]",
        ),
        (&["corpus", "join", "--help"], "[default: 0.25]"),
    ] {
        if !help(args).contains(expected) {
            failures.push(format!("{args:?} without {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The command of the features files is gone (issue #504).
#[test]
fn test_extract_is_gone() {
    let message = run_failing(&["extract", "corpus.txt", "features.txt"]);
    assert!(message.contains("unrecognized subcommand 'extract'"), "{message}");
}

/// Pins `--user-words` (issue #263): a registered word comes out as one
/// token with a segmentation model, `--threads`, and a POS model; the file format
/// skips empty lines, accepts CRLF, and ignores one-character words; and
/// `--user-words-gate 0` applies a word only where the model already
/// agrees.
#[test]
fn test_segment_user_words() {
    let dir = tempfile::tempdir().expect("tempdir");
    let words = dir.path().join("words.txt");
    std::fs::write(&words, "雪だるま\n\n新幹線\r\nあ\n").expect("write words");
    let words = words.to_str().unwrap();
    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();
    let input = "雪だるまを作る\n新幹線で帰る\n";

    let plain = run_litsea(&["segment", model], Some(input));
    assert!(plain.status.success(), "stderr: {}", String::from_utf8_lossy(&plain.stderr));
    assert_eq!(String::from_utf8_lossy(&plain.stdout), "雪 だる ま を 作る\n新 幹線 で 帰る\n");

    let with_words = run_litsea(&["segment", "--user-words", words, model], Some(input));
    assert!(
        with_words.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&with_words.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&with_words.stdout),
        "雪だるま を 作る\n新幹線 で 帰る\n"
    );

    let parallel =
        run_litsea(&["segment", "--threads", "2", "--user-words", words, model], Some(input));
    assert!(parallel.status.success());
    assert_eq!(parallel.stdout, with_words.stdout, "--threads diverged with a dictionary");

    let gated = run_litsea(
        &["segment", "--user-words", words, "--user-words-gate", "0", model],
        Some(input),
    );
    assert!(gated.status.success(), "stderr: {}", String::from_utf8_lossy(&gated.stderr));
    assert_eq!(gated.stdout, plain.stdout, "gate 0 must leave the model's output alone");

    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();
    let pos = run_litsea(&["segment", "--user-words", words, pos_model], Some("雪だるまを作る\n"));
    assert!(pos.status.success(), "stderr: {}", String::from_utf8_lossy(&pos.stderr));
    let stdout = String::from_utf8_lossy(&pos.stdout);
    assert!(stdout.starts_with("雪だるま/"), "unexpected output: {stdout}");
}

/// Pins the unit-boundary rule of `--user-words` in English, Vietnamese and
/// Korean (issue #357): an occurrence that starts or ends inside a run of
/// letters leaves the line as it is without the dictionary, and the same
/// word at unit boundaries is applied.
#[test]
fn test_segment_user_words_at_unit_boundaries() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cases = [
        (
            "vietnamese.model",
            "an ninh\n",
            "Công an ninh Bình bắt ban ninh.\n",
            "Công an ninh   Bình   bắt   ban ninh .\n",
            "Công   an ninh   Bình   bắt   ban ninh .\n",
        ),
        (
            "english.model",
            "New York\n",
            "I visited New Yorkshire.\nI visited New York, then left.\n",
            "I   visited   New   Yorkshire .\nI   visited   New   York ,   then   left .\n",
            "I   visited   New   Yorkshire .\nI   visited   New York ,   then   left .\n",
        ),
        (
            "korean.model",
            "현대 자동차\n현대\n",
            "현대증권 현대 자동차를 샀다.\n현대 자동차 샀다.\n",
            "현대증권   현대   자동차를   샀다 .\n현대   자동차   샀다 .\n",
            "현대증권   현대   자동차를   샀다 .\n현대 자동차   샀다 .\n",
        ),
    ];
    for (model, words, input, without, with) in cases {
        let words_path = dir.path().join("words.txt");
        std::fs::write(&words_path, words).expect("write words");
        let model_owned = model_path(model);
        let model = model_owned.to_str().unwrap();
        let plain = run_litsea(&["segment", model], Some(input));
        assert!(plain.status.success(), "stderr: {}", String::from_utf8_lossy(&plain.stderr));
        assert_eq!(String::from_utf8_lossy(&plain.stdout), without, "{model} without");

        let with_words = run_litsea(
            &["segment", "--user-words", words_path.to_str().unwrap(), model],
            Some(input),
        );
        assert!(
            with_words.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&with_words.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&with_words.stdout), with, "{model} with");
    }
}

/// Pins input normalization (issue #359): a decomposed `が` (`か` and the
/// combining voiced sound mark) segments like the precomposed one, and
/// Vietnamese `khoẻ` like `khỏe`; the output keeps the input's own
/// characters.
#[test]
fn test_segment_normalizes_input() {
    let cases = [
        (
            "japanese.model",
            "彼か\u{3099}学校へ行きました。\n",
            "彼 か\u{3099} 学校 へ 行き まし た 。\n",
        ),
        (
            "vietnamese.model",
            "Ông ấy vẫn khoẻ mạnh và vui vẻ.\n",
            "Ông   ấy   vẫn   khoẻ mạnh   và   vui vẻ .\n",
        ),
    ];
    for (model, input, expected) in cases {
        let model_owned = model_path(model);
        let output = run_litsea(&["segment", model_owned.to_str().unwrap()], Some(input));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{model}");
    }
}

/// Pins `--user-words` error handling: a gate without a dictionary is an
/// argument error, a gate outside 0..=1 and a missing file are reported
/// with their cause, and a line that cannot be read (invalid UTF-8) is
/// reported with the file and the line (issue #287).
#[test]
fn test_segment_user_words_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    let words = dir.path().join("words.txt");
    std::fs::write(&words, "雪だるま\n").expect("write words");
    let words = words.to_str().unwrap();
    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();

    let output =
        run_litsea(&["segment", "--user-words-gate", "0.5", model], Some("雪だるまを作る\n"));
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--user-words"), "unexpected stderr: {stderr}");

    let output = run_litsea(
        &["segment", "--user-words", words, "--user-words-gate", "1.5", model],
        Some("雪だるまを作る\n"),
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("0.0..=1.0"), "unexpected stderr: {stderr}");

    let output = run_litsea(
        &["segment", "--user-words", "/nonexistent/words.txt", model],
        Some("雪だるまを作る\n"),
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot read user dictionary"), "unexpected stderr: {stderr}");

    // The second line is not UTF-8: the file opens, then reading the line
    // fails.
    let invalid = dir.path().join("invalid.txt");
    std::fs::write(&invalid, b"\xe9\x9b\xaa\n\xff\xfe\n").expect("write invalid");
    let invalid = invalid.to_str().unwrap();
    let output = run_litsea(&["segment", "--user-words", invalid, model], Some("雪だるまを作る\n"));
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("cannot read user dictionary {invalid}, line 2:");
    assert!(stderr.contains(&expected), "missing {expected:?} in {stderr}");
}

/// Pins `evaluate --user-words` (issue #263): the dictionary is applied
/// during evaluation, so a word the model splits scores 100% once
/// registered.
#[test]
fn test_evaluate_user_words() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold.txt");
    std::fs::write(&gold, "雪だるま を 作る\n").expect("write gold");
    let gold = gold.to_str().unwrap();
    let words = dir.path().join("words.txt");
    std::fs::write(&words, "雪だるま\n").expect("write words");
    let words = words.to_str().unwrap();
    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();

    let plain = run_litsea(&["evaluate", model, gold], None);
    assert!(plain.status.success(), "stderr: {}", String::from_utf8_lossy(&plain.stderr));
    let stderr = String::from_utf8_lossy(&plain.stderr);
    assert!(!stderr.contains("Word F1: 100.00%"), "unexpected output: {stderr}");

    let with_words = run_litsea(&["evaluate", "--user-words", words, model, gold], None);
    assert!(
        with_words.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&with_words.stderr)
    );
    let stderr = String::from_utf8_lossy(&with_words.stderr);
    assert!(stderr.contains("Word F1: 100.00%"), "unexpected output: {stderr}");

    let gated = run_litsea(
        &["evaluate", "--user-words", words, "--user-words-gate", "0", model, gold],
        None,
    );
    assert!(gated.status.success(), "stderr: {}", String::from_utf8_lossy(&gated.stderr));
    assert_eq!(gated.stderr, plain.stderr, "gate 0 must reproduce the plain metrics");
}

/// Pins tagged `--user-words` entries (issue #264): with a POS model, a token
/// that is a tagged word gets the registered tag and every other token
/// keeps the tagger's; with a segmentation model the tags change nothing. The file
/// accepts a trailing space or CR after the tag and keeps a tag across an
/// untagged repetition of the word. A tagged one-character word (issue
/// #276) retags the token that is exactly that character and changes no
/// boundary.
#[test]
fn test_segment_user_words_tags() {
    let dir = tempfile::tempdir().expect("tempdir");
    let untagged = dir.path().join("untagged.txt");
    std::fs::write(&untagged, "ポケモン\nチャットGPT\n雪だるま\n").expect("write words");
    let untagged = untagged.to_str().unwrap();
    let tagged = dir.path().join("tagged.txt");
    std::fs::write(
        &tagged,
        "ポケモン\tPROPN\nチャットGPT\tPROPN \r\n雪だるま\n楓\tPROPN\nポケモン\n",
    )
    .expect("write words");
    let tagged = tagged.to_str().unwrap();
    let input = "ポケモンを集める\nチャットGPTに聞く\n雪だるまを作る\n楓が笑った。\n";
    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();

    let run_pos = |words: &str, extra: &[&str]| {
        let mut args = vec!["segment", "--user-words", words];
        args.extend_from_slice(extra);
        args.push(pos_model);
        let output = run_litsea(&args, Some(input));
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    };
    let baseline = run_pos(untagged, &[]);
    // The tagger's own tags, so the override below is visible.
    assert!(baseline.contains("ポケモン/NOUN"), "unexpected output: {baseline}");
    assert!(baseline.contains("チャットGPT/NOUN"), "unexpected output: {baseline}");
    assert!(baseline.contains("\n楓/NOUN が/ADP"), "unexpected output: {baseline}");
    let expected = baseline
        .replace("ポケモン/NOUN", "ポケモン/PROPN")
        .replace("チャットGPT/NOUN", "チャットGPT/PROPN")
        .replace("\n楓/NOUN", "\n楓/PROPN");
    assert_eq!(run_pos(tagged, &[]), expected);
    assert_eq!(run_pos(tagged, &["--threads", "2"]), expected, "--threads diverged with tags");

    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();
    let run_plain =
        |words: &str| run_litsea(&["segment", "--user-words", words, model], Some(input));
    let plain_untagged = run_plain(untagged);
    let plain_tagged = run_plain(tagged);
    assert!(
        plain_tagged.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain_tagged.stderr)
    );
    assert_eq!(plain_tagged.stdout, plain_untagged.stdout, "tags must not change segmentation");
}

/// Pins the error cases of tagged `--user-words` entries (issue #264): each
/// names the file's line and the offending part, and the file is validated
/// whatever the model (a one-character word's tag included).
#[test]
fn test_segment_user_words_tag_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();
    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();
    let cases: [(&str, &[&str]); 7] = [
        (
            "雪だるま\nポケモン\tNoun\n",
            &["line 2", "unknown UPOS tag \"Noun\"", "expected one of ADJ, ADP"],
        ),
        ("猫\tCAT\n", &["line 1", "unknown UPOS tag \"CAT\""]),
        ("\tNOUN\n", &["line 1", "empty word before the TAB"]),
        ("ポケモン\tPROPN\tX\n", &["line 1", "too many columns"]),
        ("ポケモン\t \n", &["line 1", "empty UPOS tag after \"ポケモン\""]),
        (
            "ポケモン\tPROPN\n\nポケモン\tNOUN\n",
            &["line 3", "\"ポケモン\" is tagged NOUN here but PROPN on line 1"],
        ),
        // A one-character word is a tag-only entry (#276), checked the same way.
        (
            "楓\tPROPN\n楓\tNOUN\n",
            &["line 2", "\"楓\" is tagged NOUN here but PROPN on line 1"],
        ),
    ];
    for (index, (content, needles)) in cases.iter().enumerate() {
        let words = dir.path().join(format!("words{index}.txt"));
        std::fs::write(&words, content).expect("write words");
        let words = words.to_str().unwrap();
        for args in [
            vec!["segment", "--user-words", words, model],
            vec!["segment", "--user-words", words, pos_model],
        ] {
            let output = run_litsea(&args, Some("ポケモンを集める\n"));
            assert!(!output.status.success(), "{content:?} with {args:?} succeeded");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains("user dictionary"), "{content:?}: {stderr}");
            for needle in *needles {
                assert!(stderr.contains(needle), "{content:?}: missing {needle:?} in {stderr}");
            }
        }
    }
}

/// Pins the byte order mark rule of `--user-words` (issue #275): a U+FEFF at
/// the start of the file is dropped, so a file saved as "UTF-8 with BOM"
/// loads the same dictionary as without it, whether its first line is
/// untagged or tagged, and a BOM-only first line counts as empty. A U+FEFF
/// anywhere else stays part of its word, which then never matches.
#[test]
fn test_segment_user_words_bom() {
    let dir = tempfile::tempdir().expect("tempdir");
    let words_owned = dir.path().join("words.txt");
    let words = words_owned.to_str().unwrap();
    let model_owned = model_path("japanese.model");
    let model = model_owned.to_str().unwrap();
    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();
    let segment = |content: &str, pos: bool| {
        std::fs::write(words, content).expect("write words");
        let (args, input) = if pos {
            (vec!["segment", "--user-words", words, pos_model], "チャットGPTに聞く\n")
        } else {
            (vec!["segment", "--user-words", words, model], "雪だるまを作る\n新幹線で帰る\n")
        };
        let output = run_litsea(&args, Some(input));
        assert!(
            output.status.success(),
            "{content:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };

    let plain = segment("雪だるま\n新幹線\n", false);
    assert_eq!(plain, "雪だるま を 作る\n新幹線 で 帰る\n");
    assert_eq!(segment("\u{FEFF}雪だるま\n新幹線\n", false), plain);
    assert_eq!(segment("\u{FEFF}\n雪だるま\n新幹線\n", false), plain, "BOM-only first line");

    let tagged = segment("チャットGPT\tPROPN\n", true);
    assert_eq!(tagged, "チャットGPT/PROPN に/ADP 聞く/VERB\n");
    assert_eq!(segment("\u{FEFF}チャットGPT\tPROPN\n", true), tagged);

    assert_eq!(
        segment("雪だるま\n\u{FEFF}新幹線\n", false),
        "雪だるま を 作る\n新 幹線 で 帰る\n"
    );
    assert_eq!(
        segment("\u{FEFF}\u{FEFF}雪だるま\n新幹線\n", false),
        "雪 だる ま を 作る\n新幹線 で 帰る\n",
        "only one BOM is dropped"
    );
}

/// Pins `evaluate --user-words` with tags (issue #264): the tag fixes
/// the tagged metrics while the segmentation metrics stay as they are.
#[test]
fn test_evaluate_user_words_tags() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold.txt");
    std::fs::write(&gold, "ポケモン/PROPN を/ADP 集める/VERB\n").expect("write gold");
    let gold = gold.to_str().unwrap();
    let untagged = dir.path().join("untagged.txt");
    std::fs::write(&untagged, "ポケモン\n").expect("write words");
    let tagged = dir.path().join("tagged.txt");
    std::fs::write(&tagged, "ポケモン\tPROPN\n").expect("write words");
    let pos_model_owned = model_path("japanese_pos.model");
    let pos_model = pos_model_owned.to_str().unwrap();

    let evaluate = |words: &PathBuf| {
        let output = run_litsea(
            &["evaluate", "--user-words", words.to_str().unwrap(), pos_model, gold],
            None,
        );
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stderr).unwrap()
    };
    let without_tag = evaluate(&untagged);
    assert!(without_tag.contains("  Word F1: 100.00%"), "unexpected output: {without_tag}");
    assert!(
        !without_tag.contains("Tagged Word F1: 100.00%"),
        "unexpected output: {without_tag}"
    );
    let with_tag = evaluate(&tagged);
    assert!(with_tag.contains("  Word F1: 100.00%"), "unexpected output: {with_tag}");
    assert!(with_tag.contains("Tagged Word F1: 100.00%"), "unexpected output: {with_tag}");
}

/// Pins the evaluate subcommand: known model + tiny gold corpus must print
/// the metrics block with plausible percentages.
#[test]
fn test_evaluate_segmentation_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold.txt");
    std::fs::write(&gold, "これ は テスト です 。\n").expect("write gold");

    let output = run_litsea(
        &[
            "evaluate",
            model_path("japanese.model").to_str().unwrap(),
            gold.to_str().unwrap(),
        ],
        None,
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Evaluation Metrics:"), "unexpected output: {stderr}");
    assert!(stderr.contains("Sentences: 1"), "unexpected output: {stderr}");
    // japanese.model segments this sentence exactly (golden test), so the
    // tiny corpus scores 100%.
    assert!(stderr.contains("Word F1: 100.00%"), "unexpected output: {stderr}");
}

/// Pins evaluate's `--format tsv` routing: a space token in the gold TSV is
/// excluded from scoring but preserved in the reconstructed text.
#[test]
fn test_evaluate_tsv_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold.tsv");
    std::fs::write(&gold, "이것은\t \t테스트입니다\t.\n").expect("write gold");

    let output = run_litsea(
        &[
            "evaluate",
            "--format",
            "tsv",
            model_path("korean.model").to_str().unwrap(),
            gold.to_str().unwrap(),
        ],
        None,
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stderr = String::from_utf8_lossy(&output.stderr);
    // korean.model reproduces this segmentation exactly (golden test).
    assert!(stderr.contains("Word F1: 100.00%"), "unexpected output: {stderr}");
}

/// `evaluate` reads the form of the gold corpus from the file, as `train`
/// does (issue #504): tabs without `--format`, and tags. It scores the tags
/// if both the model and the gold corpus have some, and the boundaries
/// otherwise.
#[test]
fn test_evaluate_reads_the_form_of_the_gold_corpus() {
    let dir = TrainDir::new();
    let evaluate = |model: &str, gold: &str| {
        let output = run_litsea(&["evaluate", model_path(model).to_str().unwrap(), gold], None);
        assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stderr).unwrap()
    };
    let tagged = dir.write("tagged.txt", "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n");
    let plain = dir.write("plain.txt", "これ は テスト です 。\n");
    let tsv = dir.write("gold.tsv", "이것은\t \t테스트입니다\t.\n");
    let mut failures = Vec::new();
    for (model, gold, tags) in [
        ("japanese.model", &tagged, false),
        ("japanese.model", &plain, false),
        ("japanese_pos.model", &tagged, true),
        ("japanese_pos.model", &plain, false),
        ("korean.model", &tsv, false),
    ] {
        let metrics = evaluate(model, gold);
        let scored =
            |metric: &str| metrics.lines().any(|line| line == format!("  {metric}: 100.00%"));
        if !scored("Word F1") || scored("Tagged Word F1") != tags || scored("Boundary F1") == tags {
            failures.push(format!("{model} on {gold}: {metrics}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Pins what `evaluate` prints for a POS model and a tagged gold corpus: the
/// tagged-word metrics block.
#[test]
fn test_evaluate_pos_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold_pos.txt");
    std::fs::write(&gold, "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT\n").expect("write gold");

    let output = run_litsea(
        &[
            "evaluate",
            model_path("japanese_pos.model").to_str().unwrap(),
            gold.to_str().unwrap(),
        ],
        None,
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Evaluation Metrics (POS):"), "unexpected output: {stderr}");
    // japanese_pos.model reproduces this tagging exactly (golden test).
    assert!(stderr.contains("Tagged Word F1: 100.00%"), "unexpected output: {stderr}");
}

/// Pins evaluate's `--format tsv` with tags (issue #196): a
/// space-preserving POS gold, for measuring real-world (spaced) quality
/// instead of the unspaced protocol of a gold without spaces. The gold line is
/// english_pos.model's own pinned real-spaced-input output for "I don't
/// know." (golden.rs's golden_segment_with_pos_english_two_stage), so this
/// scores 100% by construction; the space tokens carry no /POS suffix and
/// are excluded from scoring regardless.
#[test]
fn test_evaluate_pos_tsv_format() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold = dir.path().join("gold_pos.tsv");
    std::fs::write(&gold, "I/PRON\t \tdo/AUX\tn't/PART\t \tknow/VERB\t./PUNCT\n")
        .expect("write gold");

    let output = run_litsea(
        &[
            "evaluate",
            "--format",
            "tsv",
            model_path("english_pos.model").to_str().unwrap(),
            gold.to_str().unwrap(),
        ],
        None,
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Evaluation Metrics (POS):"), "unexpected output: {stderr}");
    assert!(stderr.contains("Word F1: 100.00%"), "unexpected output: {stderr}");
    assert!(stderr.contains("Tagged Word F1: 100.00%"), "unexpected output: {stderr}");
}

/// Pins issue #281: a byte order mark at the start of the gold corpus is
/// ignored in every gold format, while a U+FEFF at the start of a later
/// line, or a second one at the start, is read as text and changes the
/// metrics.
#[test]
fn test_evaluate_bom() {
    let dir = tempfile::tempdir().expect("tempdir");
    let gold_owned = dir.path().join("gold.txt");
    let gold = gold_owned.to_str().unwrap();
    // The golds of the tests above, which each model reproduces exactly.
    let cases: [(&[&str], &str, &str); 4] = [
        (&[], "japanese.model", "これ は テスト です 。"),
        (&["--format", "tsv"], "korean.model", "이것은\t \t테스트입니다\t."),
        (&[], "japanese_pos.model", "これ/PRON は/ADP テスト/NOUN です/AUX 。/PUNCT"),
        (
            &["--format", "tsv"],
            "english_pos.model",
            "I/PRON\t \tdo/AUX\tn't/PART\t \tknow/VERB\t./PUNCT",
        ),
    ];
    for (options, model, sentence) in cases {
        let model_owned = model_path(model);
        let mut args = vec!["evaluate"];
        args.extend_from_slice(options);
        args.push(model_owned.to_str().unwrap());
        args.push(gold);
        let evaluate = |content: String| {
            std::fs::write(&gold_owned, content).expect("write gold");
            let output = run_litsea(&args, None);
            assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stderr).unwrap()
        };

        let expected = evaluate(format!("{sentence}\n{sentence}\n"));
        assert!(expected.contains("  Word F1: 100.00%"), "{model}: {expected}");
        assert_eq!(evaluate(format!("\u{FEFF}{sentence}\n{sentence}\n")), expected, "{model}");
        assert_ne!(
            evaluate(format!("{sentence}\n\u{FEFF}{sentence}\n")),
            expected,
            "{model}: U+FEFF at the start of the second line"
        );
        assert_ne!(
            evaluate(format!("\u{FEFF}\u{FEFF}{sentence}\n{sentence}\n")),
            expected,
            "{model}: second BOM"
        );
    }
}

/// A missing model path must exit non-zero with an `Error:` line on stderr.
#[test]
fn test_missing_model_error() {
    let output = run_litsea(&["segment", "/nonexistent/path.model"], Some("x\n"));
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Error:"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// An unsupported language must be rejected with the FromStr message, and
/// the help names the supported ones.
#[test]
fn test_unsupported_language_error() {
    let message = run_failing(&["train", "-l", "klingon", "corpus.txt", "out.model"]);
    assert!(message.contains("Unsupported language: 'klingon'"), "{message}");
    let output = run_litsea(&["train", "-h"], None);
    let help = String::from_utf8_lossy(&output.stdout).replace('\n', " ");
    for language in Language::ALL {
        assert!(help.contains(&language.to_string()), "{language}: {help}");
    }
}

/// Regression test for #102: a downstream consumer closing stdout early
/// (e.g. `litsea segment model | head -1`) is normal termination for a
/// line-oriented CLI, not an error. The child's stdout is dropped
/// immediately and enough input is written to overflow the child's output
/// buffer, forcing a write into the closed pipe.
#[test]
fn test_broken_pipe_exits_zero() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_litsea"))
        .arg("segment")
        .arg(model_path("japanese.model"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn litsea");

    // Simulate the downstream consumer exiting immediately.
    drop(child.stdout.take());

    // Feed well over the 8 KiB BufWriter capacity so the child is forced to
    // write into the closed pipe. The child may exit mid-write, so stdin
    // write errors are expected and ignored.
    {
        let mut stdin = child.stdin.take().expect("stdin");
        for _ in 0..2000 {
            if writeln!(stdin, "これはテストです。").is_err() {
                break;
            }
        }
    }

    let output = child.wait_with_output().expect("wait");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected exit 0 on broken pipe, got {:?} (stderr: {})",
        output.status,
        stderr
    );
    assert!(
        !stderr.contains("Broken pipe"),
        "broken pipe must not be reported as an error: {}",
        stderr
    );
}

/// A treebank of three sentences in two paragraphs: a multiword token, and
/// text without a space before a mark.
const TREEBANK: &str = "\
# newpar
# text = She didn't see Mr. Smith.
1\tShe\tshe\tPRON\t_\t_\t0\t_\t_\t_
2-3\tdidn't\t_\t_\t_\t_\t_\t_\t_\t_
2\tdid\tdo\tAUX\t_\t_\t0\t_\t_\t_
3\tn't\tnot\tPART\t_\t_\t0\t_\t_\t_
4\tsee\tsee\tVERB\t_\t_\t0\t_\t_\t_
5\tMr.\tMr.\tPROPN\t_\t_\t0\t_\t_\t_
6\tSmith\tSmith\tPROPN\t_\t_\t0\t_\t_\tSpaceAfter=No
7\t.\t.\tPUNCT\t_\t_\t0\t_\t_\t_

# text = He met Mary.
1\tHe\the\tPRON\t_\t_\t0\t_\t_\t_
2\tmet\tmeet\tVERB\t_\t_\t0\t_\t_\t_
3\tMary\tMary\tPROPN\t_\t_\t0\t_\t_\tSpaceAfter=No
4\t.\t.\tPUNCT\t_\t_\t0\t_\t_\t_

# newpar
# text = Yes
1\tYes\tyes\tINTJ\t_\t_\t0\t_\t_\t_
";

/// The sentences of [`TREEBANK`], as `corpus convert` writes them.
const CONVERTED: [&str; 3] = [
    "She/PRON\t \tdid/AUX\tn't/PART\t \tsee/VERB\t \tMr./PROPN\t \tSmith/PROPN\t./PUNCT",
    "He/PRON\t \tmet/VERB\t \tMary/PROPN\t./PUNCT",
    "Yes/INTJ",
];

impl TrainDir {
    /// Runs `litsea corpus` with an output of the name `output`, and returns
    /// its text and what the command said.
    fn corpus(&self, args: &[&str], output: &str) -> (String, String) {
        let path = self.path(output);
        let args = [&["corpus"], args, &[&path]].concat();
        let result = run_litsea(&args, None);
        let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
        assert!(result.status.success(), "{args:?}: {stderr}");
        assert!(result.stdout.is_empty(), "{args:?}");
        (self.read(output), stderr)
    }
}

/// The lines of a file.
fn lines_of(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// `corpus convert`: the text with its spaces by default, or its words
/// alone; one sentence per line, or one paragraph; several files as one
/// corpus. A byte order mark is not part of the text.
#[test]
fn test_corpus_convert() {
    let dir = TrainDir::new();
    let treebank = dir.write("a.conllu", TREEBANK);
    let (corpus, stderr) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(corpus, lines_of(&CONVERTED));
    assert_eq!(stderr, "Sentences: 3\n");

    let (corpus, stderr) = dir.corpus(&["convert", "--paragraphs", &treebank], "out.tsv");
    let paragraph = CONVERTED[..2].join("\t \t");
    assert_eq!(corpus, lines_of(&[&paragraph, CONVERTED[2]]));
    assert_eq!(stderr, "Sentences: 3\nParagraphs: 2\n");

    let (corpus, _) = dir.corpus(&["convert", "--format", "space", &treebank], "out.txt");
    assert_eq!(
        corpus,
        "She/PRON did/AUX n't/PART see/VERB Mr./PROPN Smith/PROPN ./PUNCT\n\
         He/PRON met/VERB Mary/PROPN ./PUNCT\nYes/INTJ\n"
    );

    let second = dir.write("b.conllu", &format!("\u{FEFF}{}", TREEBANK.replace('\n', "\r\n")));
    let (corpus, stderr) = dir.corpus(&["convert", &treebank, &second], "out.tsv");
    assert_eq!(corpus, lines_of(&[CONVERTED, CONVERTED].concat()));
    assert_eq!(stderr, "Sentences: 6\n");
}

/// With `--language`, the words of a Turkish treebank are cut in one way, and
/// a sentence with a word that has no analysis is left out.
#[test]
fn test_corpus_convert_turkish() {
    let dir = TrainDir::new();
    let row = |id: usize, form: &str, lemma: &str, tag: &str, features: &str, misc: &str| {
        format!("{id}\t{form}\t{lemma}\t{tag}\t_\t{features}\t0\t_\t_\t{misc}\n")
    };
    let no_space = "SpaceAfter=No";
    let treebank = [
        row(1, "geliyor", "gel", "VERB", "_", no_space),
        row(2, "du", "i", "AUX", "_", no_space),
        row(3, ".", ".", "PUNCT", "_", "_"),
        "\n".to_string(),
        row(1, "güzeldi", "güzel", "ADJ", "Aspect=Perf|Person=3", no_space),
        row(2, ".", ".", "PUNCT", "_", "_"),
        "\n".to_string(),
        // The features tell a copula from the ending of an owner, and the lemma
        // the ending of a word (its taste).
        row(1, "doktordu", "doktor", "NOUN", "Aspect=Perf|Person=3", "_"),
        row(1, "lezzeti", "lezzet", "NOUN", "Aspect=Perf|Person=3", no_space),
        row(2, ".", ".", "PUNCT", "_", "_"),
        "\n".to_string(),
        row(1, "gibiydi", "gibi", "X", "_", no_space),
        row(2, ".", ".", "PUNCT", "_", "_"),
    ]
    .concat();
    let treebank = dir.write("tr.conllu", &treebank);
    for language in ["turkish", "tr"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "geliyordu/VERB\t./PUNCT\ngüzel/ADJ\tdi/AUX\t./PUNCT\ndoktor/NOUN\tdu/AUX\t \tlezzeti/NOUN\t./PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 4\nLeft out: 1\n");
    }
    let (corpus, stderr) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(
        corpus,
        "geliyor/VERB\tdu/AUX\t./PUNCT\ngüzeldi/ADJ\t./PUNCT\ndoktordu/NOUN\t \tlezzeti/NOUN\t./PUNCT\n\
         gibiydi/X\t./PUNCT\n"
    );
    assert_eq!(stderr, "Sentences: 4\n");

    // The next sentence starts the paragraph of one that is left out.
    let sentence = |word: &str, tag: &str| {
        row(1, word, "gibi", tag, "_", no_space) + &row(2, ".", ".", "PUNCT", "_", "_") + "\n"
    };
    let paragraphs = [
        sentence("Ev", "NOUN"),
        "# newpar\n".to_string(),
        sentence("gibiydi", "X"),
        sentence("Son", "NOUN"),
        sentence("Bir", "NUM"),
    ];
    let treebank = dir.write("paragraphs.conllu", &paragraphs.concat());
    let (corpus, stderr) =
        dir.corpus(&["convert", "-l", "tr", "--paragraphs", &treebank], "out.tsv");
    assert_eq!(corpus, "Ev/NOUN\t./PUNCT\nSon/NOUN\t./PUNCT\t \tBir/NUM\t./PUNCT\n");
    assert_eq!(stderr, "Sentences: 4\nLeft out: 1\nParagraphs: 2\n");
}

/// The words of the Romanian treebanks are cut in one way with `--language`,
/// and not without it.
#[test]
fn test_corpus_convert_romanian() {
    let dir = TrainDir::new();
    let rows = |words: &[(&str, &str, &str)]| -> String {
        let rows = words.iter().enumerate().map(|(n, (form, tag, misc))| {
            format!("{}\t{form}\t_\t{tag}\t_\t_\t0\t_\t_\t{misc}\n", n + 1)
        });
        rows.chain(["\n".to_string()]).collect()
    };
    let no_space = "SpaceAfter=No";
    let treebank = [
        rows(&[("35", "NUM", no_space), ("%", "SYM", "_"), ("ficat6", "NOUN", "_")]),
        rows(&[("ficat6", "NOUN", no_space), (",", "PUNCT", no_space), ("7", "NUM", "_")]),
    ];
    let treebank = dir.write("ro.conllu", &treebank.concat());
    for language in ["romanian", "ro"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(corpus, "35%/NUM\t \tficat6/NOUN\n");
        assert_eq!(stderr, "Sentences: 2\nLeft out: 1\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(corpus, "35/NUM\t%/SYM\t \tficat6/NOUN\nficat6/NOUN\t,/PUNCT\t7/NUM\n");
    // The rules are those of the language.
    let (corpus, _) = dir.corpus(&["convert", "-l", "tr", &treebank], "out.tsv");
    assert!(corpus.ends_with("\nficat6/NOUN\t,/PUNCT\t7/NUM\n"), "{corpus}");
}

/// The spaces of UD Czech-CAC move to where Czech has them with `--language`,
/// and `aby` is one word without it too.
#[test]
fn test_corpus_convert_czech() {
    let dir = TrainDir::new();
    let treebank = "1-2\taby\t_\t_\t_\t_\t_\t_\t_\t_\n\
                    1\taby\t_\tSCONJ\t_\t_\t0\t_\t_\t_\n\
                    2\tby\t_\tAUX\t_\t_\t0\t_\t_\t_\n\
                    3\tje\t_\tAUX\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    4\t-\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\
                    5\tli\t_\tSCONJ\t_\t_\t0\t_\t_\t_\n\
                    6\t#\t_\tNUM\t_\t_\t0\t_\t_\t_\n\
                    7\t.\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\n";
    let treebank = dir.write("cs.conllu", treebank);
    for language in ["czech", "cs"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(corpus, "aby/SCONJ\t \tje/AUX\t-/PUNCT\tli/SCONJ\t \t#/NUM\t./PUNCT\n");
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(corpus, "aby/SCONJ\t \tje/AUX\t-/PUNCT\t \tli/SCONJ\t \t#/NUM\t \t./PUNCT\n");
}

/// With `--language`, contractions and compounds of Italian are one word, the
/// spaces of UD Italian-MarkIT are closed, and `milioni` is a noun.
#[test]
fn test_corpus_convert_italian() {
    let dir = TrainDir::new();
    let treebank = "1-2\tDai\t_\t_\t_\t_\t_\t_\t_\t_\n\
                    1\tDa\t_\tADP\t_\t_\t0\t_\t_\t_\n\
                    2\ti\t_\tDET\t_\t_\t0\t_\t_\t_\n\
                    3\tmilioni\t_\tNUM\t_\t_\t0\t_\t_\t_\n\
                    4\tdell'\t_\tADP\t_\t_\t0\t_\t_\t_\n\
                    5\tEmilia\t_\tPROPN\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    6\t-\t_\tPUNCT\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    7\tRomagna\t_\tPROPN\t_\t_\t0\t_\t_\t_\n\
                    8\t.\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\n";
    let treebank = dir.write("it.conllu", treebank);
    for language in ["italian", "it"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "Dai/ADP\t \tmilioni/NOUN\t \tdell'/ADP\tEmilia-Romagna/PROPN\t./PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(
        corpus,
        "Da/ADP\ti/DET\t \tmilioni/NUM\t \tdell'/ADP\t \tEmilia/PROPN\t-/PUNCT\tRomagna/PROPN\t \t./PUNCT\n"
    );
}

/// With `--language`, an abbreviation of Hindi keeps its period, and an amount
/// and a range are several words.
#[test]
fn test_corpus_convert_hindi() {
    let dir = TrainDir::new();
    let treebank = "1\tडॉ\t_\tNOUN\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    2\t.\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\
                    3\t$1.5\t_\tNUM\t_\t_\t0\t_\t_\t_\n\
                    4\t2013-2014\t_\tNUM\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    5\t।\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\n";
    let treebank = dir.write("hi.conllu", treebank);
    for language in ["hindi", "hi"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "डॉ./NOUN\t \t$/SYM\t1.5/NUM\t \t2013/NUM\t-/PUNCT\t2014/NUM\t।/PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(corpus, "डॉ/NOUN\t./PUNCT\t \t$1.5/NUM\t \t2013-2014/NUM\t।/PUNCT\n");
}

/// With `--language`, `بما` and a number with the article are two words of
/// Arabic, and an abbreviation keeps its period.
#[test]
fn test_corpus_convert_arabic() {
    let dir = TrainDir::new();
    let treebank = "1\tبما\t_\tADP\t_\t_\t0\t_\t_\t_\n\
                    2\tد\t_\tNOUN\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    3\t.\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\
                    4\tأحمد\t_\tPROPN\t_\t_\t0\t_\t_\t_\n\
                    5\tالـ84\t_\tNUM\t_\t_\t0\t_\t_\tSpaceAfter=No\n\
                    6\t.\t_\tPUNCT\t_\t_\t0\t_\t_\t_\n\n";
    let treebank = dir.write("ar.conllu", treebank);
    for language in ["arabic", "ar"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "ب/ADP\tما/PRON\t \tد./NOUN\t \tأحمد/PROPN\t \tالـ/DET\t84/NUM\t./PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(corpus, "بما/ADP\t \tد/NOUN\t./PUNCT\t \tأحمد/PROPN\t \tالـ84/NUM\t./PUNCT\n");
}

/// With `--language`, the numbers, the acronyms and the abbreviations of
/// Afrikaans get the tags of UD, by the tag set of the treebank, and a number
/// with a space is two words.
#[test]
fn test_corpus_convert_afrikaans() {
    let dir = TrainDir::new();
    let treebank = "1\tEskom\t_\tX\tRK\t_\t0\t_\t_\t_\n\
                    2\tbou\t_\tVERB\tVTHOG\t_\t0\t_\t_\t_\n\
                    3\t3 000\t_\tSYM\tRS\t_\t0\t_\t_\t_\n\
                    4\twinter-\t_\tX\tRWD\t_\t0\t_\t_\t_\n\
                    5\tof\t_\tCCONJ\tKN\t_\t0\t_\t_\t_\n\
                    6\tSave\t_\tX\tRV\t_\t0\t_\t_\t_\n\
                    7\t10%\t_\tSYM\tRS\t_\t0\t_\t_\tSpaceAfter=No\n\
                    8\t.\t_\tPUNCT\tZE\t_\t0\t_\t_\t_\n\n";
    let treebank = dir.write("af.conllu", treebank);
    for language in ["afrikaans", "af"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "Eskom/PROPN\t \tbou/VERB\t \t3/NUM\t \t000/NUM\t \twinter-/NOUN\t \tof/CCONJ\t \t\
             Save/X\t \t10%/SYM\t./PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(
        corpus,
        "Eskom/X\t \tbou/VERB\t \t3 000/SYM\t \twinter-/X\t \tof/CCONJ\t \tSave/X\t \t\
         10%/SYM\t./PUNCT\n"
    );
}

/// With `--language`, the marks of Marathi lose the spaces around them, an
/// abbreviation keeps its period, and small words get the tags of UD, by their
/// relation too. A sentence with a word that is tagged as a mark is left out.
#[test]
fn test_corpus_convert_marathi() {
    let dir = TrainDir::new();
    let treebank = "1\tश्री\t_\tADJ\t_\t_\t4\tnmod\t_\t_\n\
                    2\t.\t_\tPUNCT\t_\t_\t1\tpunct\t_\t_\n\
                    3\tया\t_\tPRON\t_\t_\t4\tdet\t_\t_\n\
                    4\tघरी\t_\tNOUN\t_\t_\t0\troot\t_\t_\n\
                    5\t,\t_\tPUNCT\t_\t_\t4\tpunct\t_\t_\n\
                    6\tआणि\t_\tSCONJ\t_\t_\t7\tcc\t_\t_\n\
                    7\tते\t_\tPRON\t_\t_\t8\tnsubj\t_\t_\n\
                    8\tआहे\t_\tVERB\t_\t_\t4\tconj\t_\t_\n\
                    9\t.\t_\tPUNCT\t_\t_\t4\tpunct\t_\t_\n\n\
                    1\tसाठी\t_\tPUNCT\t_\t_\t0\troot\t_\t_\n\n";
    let treebank = dir.write("mr.conllu", treebank);
    for language in ["marathi", "mr"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        assert_eq!(
            corpus,
            "श्री./PROPN\t \tया/DET\t \tघरी/NOUN\t,/PUNCT\t \tआणि/CCONJ\t \tते/PRON\t \t\
             आहे/AUX\t./PUNCT\n"
        );
        assert_eq!(stderr, "Sentences: 2\nLeft out: 1\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    assert_eq!(
        corpus,
        "श्री/ADJ\t \t./PUNCT\t \tया/PRON\t \tघरी/NOUN\t \t,/PUNCT\t \tआणि/SCONJ\t \t\
         ते/PRON\t \tआहे/VERB\t \t./PUNCT\nसाठी/PUNCT\n"
    );
}

/// `-l polish` gives the numbers of UD Polish-PUD in digits the tag `NUM`, and leaves
/// no sentence out.
#[test]
fn test_corpus_convert_polish() {
    let dir = TrainDir::new();
    let treebank = "1-2\tUrodziłem\t_\t_\t_\t_\t_\t_\t_\t_\n\
                    1\tUrodził\t_\tVERB\t_\t_\t0\troot\t_\t_\n\
                    2\tem\t_\tAUX\t_\t_\t1\taux\t_\t_\n\
                    3\tsię\t_\tPRON\t_\t_\t1\texpl\t_\t_\n\
                    4\t3\t_\tADJ\t_\t_\t1\tobl\t_\t_\n\
                    5\tmaja\t_\tNOUN\t_\t_\t4\tflat\t_\t_\n\
                    6\t1998\t_\tADJ\t_\t_\t7\tamod\t_\t_\n\
                    7\troku\t_\tNOUN\t_\t_\t4\tflat\t_\tSpaceAfter=No\n\
                    8\t.\t_\tPUNCT\t_\t_\t1\tpunct\t_\t_\n\n";
    let treebank = dir.write("pl.conllu", treebank);
    let start = "Urodził/VERB\tem/AUX\t \tsię/PRON\t \t";
    for language in ["polish", "pl"] {
        let (corpus, stderr) = dir.corpus(&["convert", "-l", language, &treebank], "out.tsv");
        let end = "3/NUM\t \tmaja/NOUN\t \t1998/NUM\t \troku/NOUN\t./PUNCT\n";
        assert_eq!(corpus, [start, end].concat());
        assert_eq!(stderr, "Sentences: 1\nLeft out: 0\n");
    }
    let (corpus, _) = dir.corpus(&["convert", &treebank], "out.tsv");
    let end = "3/ADJ\t \tmaja/NOUN\t \t1998/ADJ\t \troku/NOUN\t./PUNCT\n";
    assert_eq!(corpus, [start, end].concat());
}

#[test]
fn test_corpus_convert_errors() {
    let dir = TrainDir::new();
    let treebank = dir.write("a.conllu", TREEBANK);
    let out = dir.path("out.tsv");
    let broken = dir.write("broken.conllu", &TREEBANK.replace("4\tsee\tsee\tVERB", "4\tsee\tsee"));
    let spaces = dir.write("spaces.conllu", &TREEBANK.replace("\tMary\tMary", "\tMary Ann\tMary"));
    let comment = dir.write("comment.conllu", "# text = nothing\n");
    let mut failures = Vec::new();
    for (args, expected) in [
        (&[&*broken][..], "broken.conllu, line 7: expected the ten columns of CoNLL-U"),
        (&[&*treebank, &*broken], "broken.conllu, line 7:"),
        (
            &["--format", "space", &*spaces],
            "spaces.conllu, line 15: \"Mary Ann\" has a space",
        ),
        (&[&*comment], "comment.conllu has no sentences"),
        (&["missing.conllu"], "cannot read missing.conllu: "),
        (
            &["-l", "fr", &*treebank],
            "a treebank of french needs no language, only one of turkish, romanian, czech, \
             italian, hindi, arabic, afrikaans, marathi, polish",
        ),
        (&["-l", "xx", &*treebank], "Unsupported language: 'xx'"),
    ] {
        let message = run_failing(&[&["corpus", "convert"], args, &[&out]].concat());
        if !message.contains(expected) {
            failures.push(format!("{args:?}: {message}"));
        }
    }
    let message = run_failing(&["corpus", "convert", &treebank, &dir.path("no/out.tsv")]);
    if !message.contains("cannot write corpus") {
        failures.push(message);
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(!dir.names().contains(&"out.tsv".to_string()));
    // Tabs may separate words that have spaces.
    let (corpus, _) = dir.corpus(&["convert", &spaces], "spaces.tsv");
    assert!(corpus.contains("\tMary Ann/PROPN\t"), "{corpus}");
}

/// With the corpus forgotten, the last treebank is where it would go: it
/// must stay as it is. A corpus can be written again.
#[test]
fn test_corpus_convert_does_not_overwrite_a_treebank() {
    let dir = TrainDir::new();
    let first = dir.write("a.conllu", TREEBANK);
    let last = dir.write("b.conllu", "");
    // As it is, with a byte order mark, and in another encoding.
    let latin = [b"# text = \xE9t\xE9\n", TREEBANK.as_bytes()].concat();
    for treebank in [TREEBANK.into(), format!("\u{FEFF}{TREEBANK}").into_bytes(), latin] {
        std::fs::write(&last, &treebank).expect("written");
        let message = run_failing(&["corpus", "convert", &first, &last]);
        assert!(message.contains("b.conllu is a CoNLL-U file, and stays as it is"), "{message}");
        assert_eq!(std::fs::read(&last).expect("read"), treebank);
    }

    for _ in 0..2 {
        dir.corpus(&["convert", &first], "out.tsv");
    }
}

/// The corpus can go to a pipe, which the check above must not read.
#[cfg(unix)]
#[test]
fn test_corpus_convert_to_a_pipe() {
    use std::thread;
    use std::time::{Duration, Instant};

    let dir = TrainDir::new();
    let treebank = dir.write("a.conllu", TREEBANK);
    let mut child = Command::new(env!("CARGO_BIN_EXE_litsea"))
        .args(["corpus", "convert", &treebank, "/dev/stdout"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("litsea starts");
    let deadline = Instant::now() + Duration::from_secs(20);
    while child.try_wait().expect("the state of litsea").is_none() {
        if Instant::now() > deadline {
            child.kill().expect("litsea stops");
            panic!("litsea waits for its own output");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("the output of litsea");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), lines_of(&CONVERTED));
}

/// The corpus that `corpus convert` makes trains both kinds of model, and the
/// other corpus commands take it.
#[test]
fn test_corpus_commands_one_after_the_other() {
    let dir = TrainDir::new();
    let treebank = dir.write("a.conllu", &[TREEBANK, "\n"].concat().repeat(20));
    // Initials, "a.m." and a word like the titles.
    let more = dir.write(
        "b.conllu",
        &["He met J. Mary .", "At 5 p.m. Mary left .", "She thinks of tea ."]
            .map(conllu)
            .concat(),
    );
    dir.corpus(&["convert", &treebank, &more], "corpus.tsv");
    let args = ["augment", "-l", "en", "--short-names", "0", &dir.path("corpus.tsv")];
    let (augmented, stderr) = dir.corpus(&args, "augmented.tsv");
    // 17 titles, 25 initials, 2 times of day and a month, each with ten
    // sentences and as many against them, if the corpus has a word like it:
    // "of" for "Prof.", and no word that ends with a capital letter.
    assert_eq!(stderr, "Sentences: 63\nAdded: 460\n");
    assert_eq!(augmented.lines().count(), 523);
    // The added ones are not at the end.
    let own = |line: &str| line.starts_with("She/PRON\t \tdid/AUX\tn't/PART\t \tsee");
    let last_added = augmented.lines().rev().take_while(|line| !own(line)).count();
    assert!(last_added < 250, "{last_added}");
    let (joined, stderr) = dir.corpus(&["join", &dir.path("augmented.tsv")], "joined.tsv");
    let lines = joined.lines().count();
    assert_eq!(stderr, format!("Sentences: 523\nLines: {lines}\n"));
    assert!((300..450).contains(&lines), "{lines}");
    for kind in [&["-l", "en"][..], &["-l", "en", "--pos"]] {
        dir.train(kind, &[&dir.path("joined.tsv")], "out.model");
    }
}

/// A sentence in CoNLL-U, with a space after every word.
fn conllu(sentence: &str) -> String {
    let words = sentence.split(' ').enumerate();
    words
        .map(|(i, word)| format!("{}\t{word}\t_\tX\t_\t_\t_\t_\t_\t_\n", i + 1))
        .collect::<String>()
        + "\n"
}

/// `corpus augment` rewrites the share of the sentences that it is told to,
/// and does what the bundled models are trained with if it is told nothing.
#[test]
fn test_corpus_augment_amounts() {
    let dir = TrainDir::new();
    let corpus = |sentences: &[&str]| -> String {
        sentences.iter().map(|text| text.replace('|', "\t") + "\n").collect::<String>()
    };
    let french = dir.write("fr.tsv", &corpus(&["l'|eau| |!"; 1000]));
    let spanish = dir.write("es.tsv", &corpus(&["40|%| |..."; 1000]));
    let vietnamese = dir.write("vi.tsv", &corpus(&["gia đình| |."; 1000]));
    let russian = dir.write("ru.tsv", &corpus(&["я| |--| |``|он|&#39;&#39;"; 1000]));
    let german = dir.write("de.tsv", &corpus(&["Nord| |-| |Süd| |--| |\"|er|\""; 1000]));
    let indonesian = dir.write("id.tsv", &corpus(&["naik| |5| |persen"; 1000]));
    let count = |args: &[&str], text: &str| {
        let has_names = ["es", "de", "id"].contains(&args[1]);
        let names = if has_names { &["--short-names", "0"][..] } else { &[] };
        let args = [&["augment", "--abbreviations", "0"], names, args].concat();
        let (corpus, _) = dir.corpus(&args, "out.tsv");
        assert_eq!(corpus.lines().count(), 1000);
        corpus.lines().filter(|line| *line == text.replace('|', "\t")).count()
    };
    let mut failures = Vec::new();
    for (args, text, expected) in [
        // As they were. Four standard deviations, of 16 and of 14.
        (&["-l", "fr", &french][..], "l'|eau| |!", 437..=563),
        (&["-l", "es", &spanish], "40|%| |...", 437..=563),
        (&["-l", "vi", &vietnamese], "gia đình| |.", 695..=805),
        (&["-l", "ru", &russian], "я| |--| |``|он|&#39;&#39;", 437..=563),
        // The spaces around a hyphen are closed in every sentence.
        (&["-l", "de", &german], "Nord|-|Süd| |--| |\"|er|\"", 437..=563),
        // Each style has a third of the others.
        (&["-l", "fr", &french], "l’|eau| |!", 110..=225),
        (&["-l", "fr", &french], "l’|eau|\u{A0}|!", 110..=225),
        (&["-l", "fr", &french], "l’|eau|\u{202F}|!", 110..=225),
        (&["-l", "fr", &french], "l'|eau|!", 0..=0),
        (&["-l", "ru", &russian], "я| |—| |«|он|»", 110..=225),
        (&["-l", "ru", &russian], "я|\u{A0}|—| |«|он|»", 110..=225),
        (&["-l", "ru", &russian], "я| |–| |\"|он|\"", 110..=225),
        (&["-l", "ru", &russian], "я| |—| |„|он|“", 0..=0),
        // A quarter: 125, with a standard deviation of 11.
        (&["-l", "de", &german], "Nord|-|Süd| |–| |»|er|«", 81..=169),
        (&["-l", "de", &german], "Nord|-|Süd| |-| |\"|er|\"", 81..=169),
        (&["-l", "id", "--attached-words", "0", &indonesian], "naik| |5|%", 437..=563),
        (&["-l", "de", &german], "Nord|-|Süd| |–| |«|er|»", 0..=0),
        (&["-l", "fr", "--typeset", "0", &french], "l'|eau| |!", 1000..=1000),
        (&["-l", "fr", "--typeset", "0.1", &french], "l'|eau| |!", 850..=950),
        (&["-l", "fr", "--style", "tight", &french], "l'|eau|!", 400..=600),
        (
            &["-l", "fr", "--typeset", "1", "--style", "tight", &french],
            "l'|eau|!",
            1000..=1000,
        ),
        (
            &["-l", "es", "--typeset", "1", "--style", "thin", &spanish],
            "40|\u{202F}|%| |…",
            1000..=1000,
        ),
        (&["-l", "vi", "--punctuation", "1", &vietnamese], "gia đình|.", 1000..=1000),
        (&["-l", "vi", "--punctuation", "0", &vietnamese], "gia đình| |.", 1000..=1000),
    ] {
        let found = count(args, text);
        if !expected.contains(&found) {
            failures.push(format!("{args:?}: {found} of {text:?}, not {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The abbreviations of Russian stand before names, as `г.` does.
#[test]
fn test_corpus_augment_russian_abbreviations() {
    let dir = TrainDir::new();
    let sentences = "Он\t \tжил\t \tв\t \tг.\t \tКиров\t.\nТут\t \tбыл\t \tА.\t \tКиров\t.\n\
                     Он\t \tвидел\t \tОльгу\t.\n";
    let corpus = dir.write("ru.tsv", sentences);
    let args = ["augment", "-l", "ru", "--typeset", "0", "--abbreviations", "1", &corpus];
    let (augmented, stderr) = dir.corpus(&args, "out.tsv");
    assert_eq!(stderr, "Sentences: 3\nTypeset: 0\nAdded: 23\n");
    let before = |start: &str| -> Vec<String> {
        let mut words: Vec<String> = augmented
            .lines()
            .filter_map(|line| line.strip_suffix("\t \tОльгу\t."))
            .filter_map(|line| line.strip_prefix(start).map(str::to_string))
            .collect();
        words.sort_unstable();
        words.dedup();
        words
    };
    // Those of one letter stand where an initial does.
    assert_eq!(before("Тут\t \tбыл\t \t"), ["г.", "о.", "р.", "с."]);
    let others = before("Он\t \tжил\t \tв\t \t");
    assert_eq!(others.len(), 19, "{others:?}");
    for word in ["ул.", "просп.", "проф.", "Проф.", "руб."] {
        assert!(others.iter().any(|other| other == word), "{word}");
    }
}

/// The sentences that UD German-GSD has cut in two are left out, and the
/// abbreviations stand before names, as `Dr.` does.
#[test]
fn test_corpus_augment_german() {
    let dir = TrainDir::new();
    let sentences = "Er\t \tstarb\t \tam\t \t3\t.\nOktober\t \t1990\t.\n\
                     Hier\t \twar\t \tDr.\t \tKohl\t.\nDa\t \twar\t \tA.\t \tKohl\t.\n\
                     Am\t \t3.\t \tMai\t.\nEr\t \tsah\t \tAnna\t.\n\
                     Um\t \t1200\t \tlebte\t \ter\t.\n";
    let corpus = dir.write("de.tsv", sentences);
    let args = ["augment", "-l", "de", "--typeset", "0", "--short-names", "0"];
    let (augmented, stderr) =
        dir.corpus(&[&args[..], &["--abbreviations", "1", &corpus]].concat(), "out.tsv");
    let added = augmented.lines().count() - 5;
    assert_eq!(stderr, format!("Sentences: 7\nLeft out: 2\nTypeset: 0\nAdded: {added}\n"));
    assert!(!augmented.contains("starb") && !augmented.contains("Oktober"), "{augmented}");
    for (start, word) in [
        ("Hier\t \twar", "bzw."),
        ("Hier\t \twar", "ca."),
        ("Hier\t \twar", "Dr."),
        ("Hier\t \twar", "II."),
        ("Hier\t \twar", "z."),
        ("Da\t \twar", "B."),
        ("Am", "3."),
        ("Am", "31."),
    ] {
        let line = format!("{start}\t \t{word}\t \tAnna\t.");
        assert!(augmented.lines().any(|other| other == line), "{line} not in {augmented}");
    }
    for word in ["n.", "v."] {
        let line = format!("Um\t \t1200\t \t{word}\t \tChr.\t \tlebte\t \ter\t.");
        assert!(augmented.lines().any(|other| other == line), "{line} not in {augmented}");
    }
    // The text of another source stays as it is.
    let (augmented, stderr) = dir.corpus(
        &[&args[..], &["--no-mend", "--abbreviations", "0", &corpus]].concat(),
        "out.tsv",
    );
    assert_eq!((&*augmented, &*stderr), (sentences, "Sentences: 7\nTypeset: 0\n"));
}

/// The spaces of UD Indonesian-GSD are closed, and sentences are added with
/// abbreviations and with attached words, each kind as often as it is told.
#[test]
fn test_corpus_augment_indonesian() {
    let dir = TrainDir::new();
    let sentences = "Pada/ADP\t \t2008/NUM\t \t-/PUNCT\t \t2012/NUM\t \tDr/PROPN\t./PUNCT\t \tBudi/PROPN\t \tpergi/VERB\t./PUNCT\n\
                     Lalu/ADV\t \tA/PROPN\t./PUNCT\t \tBudi/PROPN\t \tdilihat/VERB\t./PUNCT\n\
                     Dia/PRON\t \tmelihat/VERB\t \tAni/PROPN\t \tdi/ADP\t \trumah/NOUN\tnya/PRON\t./PUNCT\n";
    let corpus = dir.write("id.tsv", sentences);
    let augment = |options: &[&str]| {
        dir.corpus(
            &[
                &["augment", "-l", "id", "--typeset", "0", "--short-names", "0"],
                options,
                &[&corpus],
            ]
            .concat(),
            "out.tsv",
        )
    };
    let (mended, stderr) = augment(&["--abbreviations", "0", "--attached-words", "0"]);
    assert_eq!(stderr, "Sentences: 3\nLeft out: 0\nTypeset: 0\n");
    assert!(
        mended.starts_with("Pada/ADP\t \t2008/NUM\t-/PUNCT\t2012/NUM\t \tDr./PROPN\t \tBudi"),
        "{mended}"
    );
    assert!(mended.contains("\nLalu/ADV\t \tA./PROPN\t \tBudi"), "{mended}");

    let (augmented, stderr) = augment(&["--abbreviations", "0", "--attached-words", "5"]);
    assert_eq!(stderr, "Sentences: 3\nLeft out: 0\nTypeset: 0\nAdded with attached words: 20\n");
    assert_eq!(augmented.lines().count(), 23);
    for (words, expected) in [
        ("rumah/NOUN\tku/PRON", 5),
        ("rumah/NOUN\tmu/PRON", 5),
        ("\tlihat/VERB", 5),
        ("\tlah/PART", 5),
    ] {
        assert_eq!(augmented.matches(words).count(), expected, "{words}: {augmented}");
    }
    // The ones that are added do not all stand at the end.
    let last = augmented
        .lines()
        .rev()
        .take_while(|line| !mended.lines().any(|own| own == *line))
        .count();
    assert!(last < 20, "{augmented}");

    // Without the option, the number is that of the bundled models.
    let (augmented, stderr) = augment(&[]);
    let added = augmented.lines().count() - 3 - 240;
    assert_eq!(
        stderr,
        format!(
            "Sentences: 3\nLeft out: 0\nTypeset: 0\nAdded: {added}\nAdded with attached words: 240\n"
        )
    );
    // The text of another source stays as it is.
    let (augmented, stderr) =
        augment(&["--no-mend", "--abbreviations", "0", "--attached-words", "0"]);
    assert_eq!((&*augmented, &*stderr), (sentences, "Sentences: 3\nTypeset: 0\n"));
}

/// The ranges of numbers are cut, and nothing is added.
#[test]
fn test_corpus_augment_hebrew() {
    let dir = TrainDir::new();
    let sentences = "ב/ADP\tשנים/NOUN\t \t1948–1954/NUM\t./PUNCT\nהוא/PRON\t \tהלך/VERB\t./PUNCT\n";
    let corpus = dir.write("he.tsv", sentences);
    let augment = |options: &[&str]| {
        dir.corpus(&[&["augment", "-l", "he"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (mended, stderr) = augment(&[]);
    assert_eq!(stderr, "Sentences: 2\nLeft out: 0\nWith other numbers: 0\n");
    assert_eq!(mended, sentences.replace("1948–1954/NUM", "1948/NUM\t–/SYM\t1954/NUM"));
    let (same, stderr) = augment(&["--no-mend"]);
    assert_eq!((&*same, &*stderr), (sentences, "Sentences: 2\nWith other numbers: 0\n"));

    // Integers with a point or a comma. The default is that of the bundled
    // models.
    let sentence = "היו/VERB\t \t20/NUM\t \tאיש/NOUN\t./PUNCT\n";
    let corpus = dir.write("numbers.tsv", &sentence.repeat(200));
    let augment = |options: &[&str]| {
        dir.corpus(&[&["augment", "-l", "he"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&["--numbers", "1"]);
    assert_eq!(stderr, "Sentences: 200\nLeft out: 0\nWith other numbers: 200\n");
    for form in ["\t20.", "\t20,", "\t20/NUM\t-/SYM\t", "\t20/NUM\t–/SYM\t"] {
        assert!(all.contains(form), "{form}");
    }
    assert!(!all.contains(sentence), "{all}");
    assert_eq!(augment(&["--numbers", "0"]).0, sentence.repeat(200));
    assert_eq!(augment(&[]), augment(&["--numbers", "0.25"]));
    assert_ne!(augment(&[]).0, augment(&["--numbers", "0.2"]).0);
    assert_ne!(augment(&[]).0, augment(&["--seed", "1"]).0);
}

/// Turkish has its own forms of numbers, and abbreviations next to them.
#[test]
fn test_corpus_augment_turkish() {
    let dir = TrainDir::new();
    let sentences = "Sonra/ADV\t \tDr./PROPN\t \tAli/PROPN\t \tgeldi/VERB\t./PUNCT\n\
                     O/PRON\t \tA./PROPN\t \tKaya/PROPN\t \tile/CCONJ\t \tgeldi/VERB\t./PUNCT\n\
                     Orada/PRON\t \t20/NUM\t \tkişi/NOUN\t,/PUNCT\t \t5/NUM\t./PUNCT\n\
                     Sonra/ADV\t \tbana/PRON\t \tAyşe/PROPN\t \tgeldi/VERB\t./PUNCT\n";
    let augment = |sentences: &str, options: &[&str]| {
        let corpus = dir.write("tr.tsv", sentences);
        dir.corpus(&[&["augment", "-l", "tr"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(sentences, &["--numbers", "1"]);
    assert!(stderr.starts_with("Sentences: 4\nAdded: "), "{stderr}");
    assert!(stderr.ends_with("\nWith other numbers: 1\n"), "{stderr}");
    assert!(!all.contains("\t20/NUM\t \tkişi"), "{all}");
    for part in [
        "\t19./NUM\t \tAyşe/PROPN",
        "II./NUM\t \tAyşe",
        "(/PUNCT\td./NOUN\t \t",
        "vb./NOUN",
    ] {
        assert!(all.contains(part), "{part}");
    }
    let (same, stderr) = augment(sentences, &["--numbers", "0", "--abbreviations", "0"]);
    assert_eq!((&*same, &*stderr), (sentences, "Sentences: 4\nWith other numbers: 0\n"));

    // `(d. 20` needs an integer, also if every one gets another form.
    let one_integer = sentences.replace("5/NUM", "beş/NUM");
    for seed in ["0", "1", "2", "3"] {
        let (all, _) = augment(&one_integer, &["--numbers", "1", "--seed", seed]);
        assert!(all.contains("(/PUNCT\td./NOUN\t \t20/NUM"), "seed {seed}");
    }

    let sentence = "Orada/PRON\t \t20/NUM\t \tkişi/NOUN\tvar/NOUN\t./PUNCT\n";
    let numbers = |options: &[&str]| {
        augment(&sentence.repeat(200), &[&["--abbreviations", "0"], options].concat()).0
    };
    let all = numbers(&["--numbers", "1"]);
    for form in ["\t%20/NUM", "\t%20,", "\t20,", "\t20:", "\t20/NUM\t-/PUNCT\t"] {
        assert!(all.contains(form), "{form}");
    }
    assert_eq!(numbers(&[]), numbers(&["--numbers", "0.5"]));
    assert_ne!(numbers(&[]), numbers(&["--numbers", "0.4"]));
}

/// Romanian has every sentence again without diacritics, ordinals in digits,
/// the pronoun `Și-` at the start of sentences, and three periods at the end.
#[test]
fn test_corpus_augment_romanian() {
    let dir = TrainDir::new();
    let sentences = "Apoi/ADV\t \tdr./NOUN\t \tIon/PROPN\t \ta/AUX\t \tvenit/VERB\t./PUNCT\n\
                     El/PRON\t \te/AUX\t \tla/ADP\t \t5/NUM\t \tmm/NOUN\t \tde/ADP\t \tI./NOUN\t \tPop/PROPN\t./PUNCT\n\
                     În/ADP\t \ta/DET\t \tIII/ADJ\t-a/DET\t \tzi/NOUN\t \tun/DET\t \tan/NOUN\t./PUNCT\n\
                     În/ADP\t \tal/DET\t \tV/ADJ\t-lea/DET\t \tan/NOUN\t,/PUNCT\t \t1990/NUM\t./PUNCT\n\
                     Aici/ADV\t \tși-/PRON\ta/AUX\t \tvăzut/VERB\t \tpe/ADP\t \tAna/PROPN\t./PUNCT\n";
    let augment = |options: &[&str]| {
        let corpus = dir.write("ro.tsv", sentences);
        dir.corpus(&[&["augment", "-l", "ro"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&[]);
    assert!(stderr.starts_with("Sentences: 5\nAdded: "), "{stderr}");
    // Those with attached words come without diacritics too, of which some have
    // none.
    let count = stderr.rsplit(' ').next().and_then(|count| count.trim().parse::<usize>().ok());
    let count = count.expect("a number of sentences");
    assert!((803..1003).contains(&count), "{stderr}");
    let end = format!("\nAdded with attached words: 1200\nAdded without diacritics: {count}\n");
    assert!(stderr.ends_with(&end), "{stderr}");
    for part in [
        "\tprof./NOUN\t \tAna/PROPN",
        "Ș./NOUN\t \tAna/PROPN",
        "î.Hr./NOUN\t \tAna/PROPN",
        "(/PUNCT\tcca./NOUN\t \t1990/NUM",
        "\nȘi-/PRON\ta/AUX\t \tvăzut/VERB\t \tpe/ADP",
        "\tAna/PROPN\t.../PUNCT\n",
        "\tAna/PROPN\t.../PUNCT\t”/PUNCT\t./PUNCT\n",
        "\tla/ADP\t \t5/NUM\t \tkm/NOUN\t./PUNCT\n",
        "\tun/DET\t \te-mail/NOUN\t./PUNCT\n",
        "\nSi-/PRON\ta/AUX\t \tvazut/VERB\t \tpe/ADP",
        "Aici/ADV\t \tsi-/PRON\ta/AUX\t \tvazut/VERB\t \tpe/ADP",
    ] {
        assert!(all.contains(part), "{part}");
    }
    assert_eq!(augment(&["--attached-words", "200", "--abbreviations", "40"]), (all, stderr));

    let alone = |options: &[&str]| {
        augment(&[&["--abbreviations", "0", "--attached-words", "0"], options].concat())
    };
    let (copies, stderr) = alone(&["--without-diacritics", "1"]);
    assert_eq!(stderr, "Sentences: 5\nAdded without diacritics: 3\n");
    assert_eq!(alone(&[]).0, copies);
    let mut lines: Vec<&str> = copies.lines().collect();
    let mut expected: Vec<String> = sentences.lines().map(str::to_string).collect();
    expected.extend(
        sentences
            .lines()
            .skip(2)
            .map(|line| line.replace('Î', "I").replace('ă', "a").replace('ș', "s")),
    );
    lines.sort_unstable();
    expected.sort_unstable();
    assert_eq!(lines, expected);
    let (same, stderr) = alone(&["--without-diacritics", "0"]);
    assert_eq!((&*same, &*stderr), (sentences, "Sentences: 5\nAdded without diacritics: 0\n"));

    // A share of them, chosen by the seed.
    let corpus = dir.write("many.tsv", &sentences.repeat(200));
    let half = |seed: &str| {
        let none = ["--abbreviations", "0", "--attached-words", "0"];
        let share = ["--without-diacritics", "0.5", "--seed", seed, &corpus];
        dir.corpus(&[&["augment", "-l", "ro"], &none[..], &share].concat(), "out.tsv")
    };
    let (_, stderr) = half("0");
    let count = stderr.rsplit(' ').next().and_then(|n| n.trim().parse::<usize>().ok());
    assert!(count.is_some_and(|count| (240..=360).contains(&count)), "{stderr}");
    // The seed chooses the places of the sentences too.
    let sorted = |corpus: String| {
        let mut lines: Vec<String> = corpus.lines().map(str::to_string).collect();
        lines.sort_unstable();
        lines
    };
    assert_ne!(sorted(half("0").0), sorted(half("1").0));
}

/// Dutch has abbreviations, those before a number nowhere else, sentences that
/// end with a unit and a short name, letters before a mark, and other quotation
/// marks and apostrophes.
#[test]
fn test_corpus_augment_dutch() {
    let dir = TrainDir::new();
    let sentences = "Hij/PRON\t \tzag/VERB\t \tdr./PROPN\t \tBos/PROPN\t./PUNCT\n\
                     De/DET\t \tAa/PROPN\t \tis/AUX\t \t2,5/NUM\t \tm/SYM\t \tbreed/ADJ\t./PUNCT\n\
                     's/DET\t \tAvonds/NOUN\t \tzei/VERB\t \tJan/PROPN\t \tja/INTJ\t./PUNCT\n\
                     Hij/PRON\t \tzei/VERB\t \t\"/PUNCT\tja/INTJ\t\"/PUNCT\t./PUNCT\n\
                     In/ADP\t \tDelft/PROPN\t,/PUNCT\t \tin/ADP\t \t1990/NUM\t./PUNCT\n";
    let augment = |options: &[&str]| {
        let corpus = dir.write("nl.tsv", sentences);
        dir.corpus(&[&["augment", "-l", "nl"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&[]);
    let end = "\nAdded with attached words: 1800\n";
    assert!(
        stderr.starts_with("Sentences: 5\nTypeset: ") && stderr.ends_with(end),
        "{stderr}"
    );
    let options = ["--typeset", "0.5", "--abbreviations", "10", "--attached-words", "600"];
    assert_eq!(augment(&options), (all, stderr));

    let (plain, _) = augment(&["--typeset", "0"]);
    for part in [
        "\tprof./PROPN\t \tJan/PROPN",
        "\to.a./X\t \tJan/PROPN",
        "\tblz./X\t \t1990/NUM",
        "(/PUNCT\tokt./X\t \t1990/NUM",
        "\t2,5/NUM\t \tkm/u/SYM\t./PUNCT\n",
        "De/DET\t \tAa/PROPN\t./PUNCT\n",
        "\tzei/VERB\t \tJan/PROPN\t./PUNCT\n",
        "In/ADP\t \tV/PROPN\t,/PUNCT\t \tin/ADP",
    ] {
        assert!(plain.contains(part), "{part}");
    }
    // `sept.` before a name would keep the period of `concept. De`.
    for word in ["blz.", "sept.", "okt.", "geb."] {
        let before = format!("\t{word}/X\t \t");
        let next: Vec<&str> = plain
            .split(&before)
            .skip(1)
            .filter_map(|rest| rest.split('\t').next())
            .collect();
        assert!(!next.is_empty(), "{word}");
        assert!(next.iter().all(|next| ["2,5/NUM", "1990/NUM"].contains(next)), "{next:?}");
    }

    let styled = |style| {
        let none = ["--abbreviations", "0", "--attached-words", "0"];
        augment(&[&none[..], &["--typeset", "1", "--style", style]].concat())
    };
    for (style, apostrophe, open, close) in
        [("curly", "’", "“", "”"), ("single", "’", "‘", "’"), ("low", "‘", "„", "”")]
    {
        let (text, stderr) = styled(style);
        // One has a no-break space after `dr.` and before `m` too.
        let count = if style == "single" { 4 } else { 2 };
        assert_eq!(stderr, format!("Sentences: 5\nTypeset: {count}\n"), "{style}");
        assert!(text.contains(&format!("{apostrophe}s/DET\t \tAvonds")), "{text}");
        let quoted = format!("\t{open}/PUNCT\tja/INTJ\t{close}/PUNCT\t./PUNCT");
        assert!(text.contains(&quoted), "{text}");
    }
    let (text, stderr) = styled("comma");
    assert_eq!(stderr, "Sentences: 5\nTypeset: 1\n");
    assert!(text.contains("\t,,/PUNCT\tja/INTJ\t''/PUNCT\t./PUNCT"), "{text}");
    assert!(text.contains("'s/DET\t \tAvonds"), "{text}");
}

/// Czech has numbers and units for its wildcards, sentences with abbreviations
/// and names in the places of other words, and after all of them each sentence
/// again without diacritics.
#[test]
fn test_corpus_augment_czech() {
    // Every abbreviation takes the place of one of these.
    const WORDS: &str = "například takzvaný tedy respektive popřípadě případně zejména \
        maximálně asi číslo strana století roku ročník článek odstavec obrázek tabulka kapitola \
        poznámka okres ulice náměstí minut hodin společnost telefon hlavní československý milion \
        miliarda tisíc korun dolarů metr kilometr tun procent";
    let dir = TrainDir::new();
    let mut sentences = "Řekl/VERB\t \tto/DET\t \tJan/PROPN\t \tHus/PROPN\t./PUNCT\n\
                         V/ADP\t \troce/NOUN\t \t#/NUM\t \tzemřel/VERB\t./PUNCT\n\
                         Má/VERB\t \t#/NUM\t \tdomů/NOUN\t \ta/CCONJ\t \t#/NUM\t \t*/SYM\t./PUNCT\n\
                         Je/AUX\t \tto/DET\t \t*/SYM\t \ttady/ADV\t./PUNCT\n\
                         Je/AUX\t \t#/NUM\t \tkvětna/NOUN\t./PUNCT\n\
                         Je/AUX\t \tto/DET\t \t\"/PUNCT\tmalý/ADJ\t\"/PUNCT\t \tpes/NOUN\t./PUNCT\n\
                         A/CCONJ\t \tje/AUX\t \tto/DET\t \tmalý/ADJ\t \tpes/NOUN\t./PUNCT\n"
        .to_string();
    for word in WORDS.split_whitespace() {
        sentences += &format!("Je/AUX\t \tto/DET\t \t{word}/X\t \ttady/ADV\n");
    }
    // A year or a number of one to three digits, in one of them.
    sentences += &"Má/VERB\t \t#/NUM\t \tdomů/NOUN\n".repeat(20);
    let count = sentences.lines().count();
    let augment = |sentences: &str, options: &[&str]| {
        let corpus = dir.write("cs.tsv", sentences);
        dir.corpus(&[&["augment", "-l", "cs"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&sentences, &[]);
    let start = format!("Sentences: {count}\nLeft out: 1\nTypeset: ");
    assert!(stderr.starts_with(&start), "{stderr}");
    let numbers: Vec<usize> = stderr.split([' ', '\n']).filter_map(|n| n.parse().ok()).collect();
    let [_, _, _, added, copies] = numbers[..] else { panic!("{stderr}") };
    let end = format!("\nAdded with attached words: {added}\nAdded without diacritics: {copies}\n");
    assert!(stderr.ends_with(&end), "{stderr}");
    assert!(added > 1000 && added.is_multiple_of(40), "{stderr}");
    let options = ["--typeset", "0.5", "--attached-words", "40", "--without-diacritics", "1"];
    assert_eq!(augment(&sentences, &options), (all.clone(), stderr));

    assert_eq!(all.lines().count(), count - 1 + added + copies);
    assert!(!all.contains('#') && !all.contains('*'));
    for part in [
        "Řekl/VERB\t \tto/DET",
        "Rekl/VERB\t \tto/DET",
        "\tnapř/PART\t./PUNCT\t \ttady/ADV",
        "\tsv/ADJ\t./PUNCT\t \tJan/PROPN\t \tHus/PROPN",
        "\t \tmalý/ADJ\t \tpes/NOUN\t \tatd/ADV\t./PUNCT",
        "\tnapr/PART\t./PUNCT\t \ttady/ADV",
    ] {
        assert!(all.contains(part), "{part}");
    }

    let own = |options: &[&str]| {
        let none = ["--attached-words", "0", "--without-diacritics", "0"];
        augment(&sentences, &[&none[..], options].concat())
    };
    // The wildcards stay, or the seed chooses what stands for them.
    let (same, stderr) = own(&["--typeset", "0", "--no-mend"]);
    assert_eq!(same, sentences);
    assert_eq!(stderr, format!("Sentences: {count}\nTypeset: 0\nAdded without diacritics: 0\n"));
    let mended = |seed: &str| own(&["--typeset", "0", "--seed", seed]).0;
    assert!(!mended("0").contains(['#', '*']));
    assert_eq!(mended("0").lines().count(), count - 1);
    assert_ne!(mended("0"), mended("1"));

    for (style, open, close) in [
        ("low", "„", "“"),
        ("nbsp", "„", "“"),
        ("angle", "»", "«"),
        ("single", "‚", "‘"),
        ("curly", "“", "”"),
    ] {
        let (text, _) = own(&["--typeset", "1", "--style", style]);
        let quoted = format!("\t{open}/PUNCT\tmalý/ADJ\t{close}/PUNCT\t \tpes");
        assert!(text.contains(&quoted), "{style}: {text}");
    }
}

/// Italian has all kinds of additions but copies without diacritics.
#[test]
fn test_corpus_augment_italian() {
    let dir = TrainDir::new();
    let sentences = "Lei/PRON\t \tvede/VERB\t \tAnna/PROPN\t \tora/ADV\t./PUNCT\n\
                     Per/ADP\t \tveder/VERB\tlo/PRON\t \tvuole/VERB\t \tpartire/VERB\t./PUNCT\n\
                     Ha/AUX\t \tfinito/VERB\t \tcantando/VERB\tla/PRON\t \tcon/ADP\t \tloro/PRON\t \tora/ADV\n\
                     Lo/PRON\t \tmangiate/VERB\t \to/CCONJ\t \tmangiamo/VERB\tlo/PRON\t \tora/ADV\n\
                     Il/DET\t \tcane/NOUN\t \tgiallo/ADJ\t \te/CCONJ\t \tla/DET\t \tcasa/NOUN\t./PUNCT\n\
                     Nel/ADP\t \t1998/NUM\t \tera/AUX\t \tpiù/ADV\t \tl'/DET\tunica/ADJ\t./PUNCT\n\
                     Con/ADP\t \t12/NUM\t \tcani/NOUN\t \tdi/ADP\t \tJo/PROPN\t./PUNCT\n\
                     Vuole/VERB\t \tguardare/VERB\t \tla/DET\t \tcasa/NOUN\t./PUNCT\n\
                     Ha/VERB\t \tdetto/VERB\t \t\"/PUNCT\tsì/INTJ\t\"/PUNCT\t \t-/PUNCT\t \tpare/VERB\t./PUNCT\n";
    // Enough numbers for each of their forms.
    let sentences = [sentences, &"Con/ADP\t \t12/NUM\t \tcani/NOUN\n".repeat(60)].concat();
    let count = sentences.lines().count();
    let corpus = dir.write("it.tsv", &sentences);
    let augment = |options: &[&str]| {
        dir.corpus(&[&["augment", "-l", "it"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&[]);
    let numbers: Vec<usize> = stderr.split([' ', '\n']).filter_map(|n| n.parse().ok()).collect();
    let [_, typeset, added, attached, short, varied] = numbers[..] else {
        panic!("{stderr}")
    };
    assert_eq!(
        stderr,
        format!(
            "Sentences: {count}\nTypeset: {typeset}\nAdded: {added}\n\
             Added with attached words: {attached}\nAdded with short names: 300\n\
             With other numbers: {varied}\n"
        )
    );
    assert_eq!(all.lines().count(), count + added + attached + short);
    // Twenty sentences for each of the abbreviations, and twenty of an end.
    assert!(added > 2000 && added.is_multiple_of(20), "{stderr}");
    let options = [
        ["--typeset", "0.6"],
        ["--abbreviations", "20"],
        ["--attached-words", "20"],
        ["--short-names", "300"],
        ["--numbers", "0.4"],
    ];
    assert_eq!(augment(&options.concat()), (all.clone(), stderr));
    for part in [
        "\tdott./NOUN\t \t",
        "\tecc./ADV\t",
        "\ta.C./ADJ\t",
        "\tcarne/NOUN\t",
        "cantando/VERB\tsi/PRON",
        "Per/ADP\t \tpartir/VERB\tsi/PRON",
        "Guarda/VERB\tmi/PRON\t \tla/DET",
        "\tdi/ADP\t \tJo/PROPN\t./PUNCT",
    ] {
        assert!(all.contains(part), "{part}");
    }

    let own = |options: &[&str]| {
        let none = ["--abbreviations", "0", "--attached-words", "0", "--short-names", "0"];
        augment(&[&none[..], options].concat()).0
    };
    assert_eq!(own(&["--typeset", "0", "--numbers", "0"]), sentences);
    let numbers = own(&["--typeset", "0", "--numbers", "1"]);
    assert!(!numbers.contains("\t12/NUM") && !numbers.contains("\t1998/NUM"), "{numbers}");
    for mark in ["12,", "12.", "12-", "12–", "12/", "12:"] {
        assert!(numbers.contains(&format!("\t{mark}")), "{mark} in {numbers}");
    }
    assert!(!numbers.contains('%'), "{numbers}");
    for (style, parts) in [
        ("curly", ["l’/DET\tunica", "\t“/PUNCT\tsì/INTJ\t”/PUNCT\t \t–/PUNCT"]),
        ("angle", ["l’/DET\tunica", "\t«/PUNCT\tsì/INTJ\t»/PUNCT\t \t—/PUNCT"]),
        (
            "accents",
            ["\tpiu'/ADV\t \tl'/DET", "\t\"/PUNCT\tsi'/INTJ\t\"/PUNCT\t \t-/PUNCT"],
        ),
    ] {
        let text = own(&["--numbers", "0", "--typeset", "1", "--style", style]);
        for part in parts {
            assert!(text.contains(part), "{style}: {part} in {text}");
        }
    }
}

/// Polish has words that look like a verb with an ending, other numbers and no-break
/// spaces, and each sentence again without diacritics.
#[test]
fn test_corpus_augment_polish() {
    let dir = TrainDir::new();
    let sentences = "Był/VERB\t \tprzed/ADP\t \tdomem/NOUN\t \toddziału/NOUN\t./PUNCT\n\
                     Widzi/VERB\t \tAnna/PROPN\t \tpsa/NOUN\t \ti/CCONJ\t \tPKP/PROPN\t./PUNCT\n\
                     Zrobił/VERB\tem/AUX\t \tto/PRON\t \tw/ADP\t \tŁodzi/PROPN\t./PUNCT\n\
                     Potem/ADV\t \tusiadł/VERB\t./PUNCT\n";
    // Enough numbers for each of their forms.
    let sentences = [
        sentences,
        &"Ma/VERB\t \t12/NUM\t \tpsów/NOUN\n".repeat(150),
        &"Od/ADP\t \t1998/NUM\t \troku/NOUN\n".repeat(50),
    ]
    .concat();
    let count = sentences.lines().count();
    let corpus = dir.write("pl.tsv", &sentences);
    let augment = |options: &[&str]| {
        dir.corpus(&[&["augment", "-l", "pl"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&[]);
    let numbers: Vec<usize> = stderr.split([' ', '\n']).filter_map(|n| n.parse().ok()).collect();
    let [_, typeset, attached, varied, copies] = numbers[..] else {
        panic!("{stderr}")
    };
    assert_eq!(
        stderr,
        format!(
            "Sentences: {count}\nTypeset: {typeset}\nAdded with attached words: {attached}\n\
             With other numbers: {varied}\nAdded without diacritics: {copies}\n"
        )
    );
    assert_eq!(all.lines().count(), count + attached + copies);
    // `oddziałem` and `Oddziałem`, twice as many as the words of each other kind and the
    // lines in capital letters, and half as many with `usiadł` and each of `em` and `eś`.
    assert_eq!(attached, 4 * (2 * 2 + 362 + 300) + 2 * 2);
    let options = [
        "--typeset",
        "0.1",
        "--attached-words",
        "4",
        "--numbers",
        "0.4",
        "--without-diacritics",
        "1",
    ];
    assert_eq!(augment(&options), (all.clone(), stderr));
    for part in [
        "przed/ADP\t \toddziałem/NOUN\t",
        "\tOddziałem/NOUN\t",
        "usiadł/VERB\tem/AUX",
        "\tPKP/PROPN\t-/PUNCT\tPKP/PROPN",
        "km²/NOUN",
        "\nZROBIŁ/VERB\tEM/AUX\t \tTO/PRON",
        "Zrobił/VERB\tem/AUX\t \tto/PRON",
        "Zrobil/VERB\tem/AUX\t \tto/PRON",
        // A piece has a copy, too.
        "\toddzialem/NOUN\t",
    ] {
        assert!(all.contains(part), "{part}");
    }

    let own = |options: &[&str]| {
        let none = ["--attached-words", "0", "--without-diacritics", "0"];
        augment(&[&none[..], options].concat()).0
    };
    assert_eq!(own(&["--typeset", "0", "--numbers", "0"]), sentences);
    let numbers = own(&["--typeset", "0", "--numbers", "1"]);
    for integer in ["Ma/VERB\t \t12/NUM\t \tpsów", "Od/ADP\t \t1998/NUM\t \troku"] {
        assert!(!numbers.contains(integer), "{integer}");
    }
    for part in [
        "\t12,",
        "\t12/NUM\t \t000/NUM\t",
        "\t12/NUM\t-/PUNCT\t",
        "\t12/NUM\t–/PUNCT\t",
        "\t12/NUM\t:/PUNCT\t",
        "./PUNCT\t1998/NUM\t",
    ] {
        assert!(numbers.contains(part), "{part} in {numbers}");
    }
    let text = own(&["--numbers", "0", "--typeset", "1", "--style", "nbsp"]);
    assert!(text.contains("to/PRON\t \tw/ADP\t\u{00A0}\tŁodzi/PROPN"), "{text}");
    assert!(text.contains("Ma/VERB\t \t12/NUM\t\u{00A0}\tpsów/NOUN"), "{text}");
}

/// Without `--abbreviations`, the number is that of the bundled models of the
/// language.
#[test]
fn test_corpus_augment_abbreviations_default() {
    let dir = TrainDir::new();
    let russian = "Он\t \tжил\t \tв\t \tг.\t \tКиров\t.\nТут\t \tбыл\t \tА.\t \tКиров\t.\n\
                   Он\t \tвидел\t \tОльгу\t.\n";
    let french = "Voici\t \tM.\t \tDupont\t.\nVoici\t \tA.\t \tDurand\t.\n\
                  Il\t \tvoit\t \tAnne\t.\n";
    let german = "Hier\t \twar\t \tDr.\t \tKohl\t.\nDa\t \twar\t \tA.\t \tKohl\t.\n\
                  Am\t \t3.\t \tMai\t.\nEr\t \tsah\t \tAnna\t.\n\
                  Um\t \t1200\t \tlebte\t \ter\t.\n";
    let indonesian = "Lalu\t \tDr.\t \tBudi\t.\nLalu\t \tA.\t \tBudi\t.\n\
                      Dia\t \tmelihat\t \tAni\t.\nAda\t \t12\t \torang\t.\n";
    for (language, text, default) in [
        ("ru", russian, "20"),
        ("de --short-names 0", german, "20"),
        ("fr", french, "10"),
        ("id --attached-words 0 --short-names 0", indonesian, "10"),
    ] {
        let corpus = dir.write("corpus.tsv", text);
        let language: Vec<&str> = language.split(' ').collect();
        let run = |options: &[&str]| {
            dir.corpus(
                &[&["augment", "-l"], &language[..], options, &[&corpus]].concat(),
                "out.tsv",
            )
        };
        assert_eq!(run(&[]), run(&["--abbreviations", default]), "{language:?}");
        assert_ne!(run(&[]).0, run(&["--abbreviations", "15"]).0, "{language:?}");
    }
}

/// Sentences that end with a name of two or three letters are added, as many as
/// the bundled models of the language are trained with, and nothing else
/// changes.
#[test]
fn test_corpus_augment_short_names() {
    const TITLE: &str = "Da/ADV\t \tkam/VERB\t \tDr./PROPN\t \tKohl/PROPN\t./PUNCT\n";
    const TWO: &str = "Da/ADV\t \tkam/VERB\t \tJo/PROPN";
    const THREE: &str = "Da/ADV\t \tkam/VERB\t \tMax/PROPN";
    const NOUN: &str = "Um/ADP\t \tzehn/NUM\t \tUhr/NOUN";
    let dir = TrainDir::new();
    let rest = "\t \tan/ADP\t./PUNCT\n";
    let corpus = dir.write("names.tsv", &[TITLE, TWO, rest, THREE, rest, NOUN, rest].concat());
    for (language, default) in
        [("en", 300), ("es", 600), ("pt", 600), ("de", 1200), ("id", 600), ("it", 300)]
    {
        let augment = |options: &[&str]| {
            let args = ["augment", "-l", language, "--abbreviations", "0"];
            let has_attached = ["id", "it"].contains(&language);
            let attached = if has_attached { &["--attached-words", "0"][..] } else { &[] };
            dir.corpus(&[&args[..], attached, options, &[&corpus]].concat(), "out.tsv")
        };
        let (without, stderr) = augment(&["--short-names", "0"]);
        assert_eq!(without.lines().count(), 4, "{language}");
        assert!(!stderr.contains("short names"), "{stderr}");

        let (all, stderr) = augment(&[]);
        let end = if language == "it" { "With other numbers: 0\n" } else { "" };
        assert!(
            stderr.ends_with(&format!("\nAdded with short names: {default}\n{end}")),
            "{language}: {stderr}"
        );
        assert_eq!(
            (&all, &stderr),
            (&augment(&["--short-names", &default.to_string()]).0, &stderr)
        );
        let count = |start: &str| {
            let line = format!("{start}\t./PUNCT");
            all.lines().filter(|other| *other == line).count()
        };
        assert_eq!(count(TWO), default / 2, "{language}");
        if language == "de" {
            assert!(count(NOUN) > 200 && count(THREE) > 200, "{}", count(NOUN));
            assert_eq!(count(NOUN) + count(THREE), default / 2);
        } else {
            assert_eq!((count(NOUN), count(THREE)), (0, default / 2), "{language}");
        }
        // The sentences of the corpus stay, in the same order.
        let own: Vec<&str> =
            all.lines().filter(|line| without.lines().any(|own| own == *line)).collect();
        assert_eq!(own, without.lines().collect::<Vec<_>>(), "{language}");
    }
}

/// The messages count the sentences that have changed, not those that were
/// chosen.
#[test]
fn test_corpus_augment_counts() {
    let dir = TrainDir::new();
    let all = |language, option| {
        ["augment", "-l", language, option, "1", "--abbreviations", "0"].map(str::to_string)
    };
    for (command, text, expected) in [
        (all("fr", "--typeset"), "l'\teau\t \t!\nIl\t \tdort\t.\n", "Typeset: 1"),
        (all("vi", "--punctuation"), "gia\t \t.\nđình\t.\n", "Punctuation attached: 1"),
        (all("ru", "--typeset"), "он\t \t--\t \tя\t.\nОн\t.\n", "Typeset: 1"),
    ] {
        let corpus = dir.write("corpus.tsv", text);
        let args: Vec<&str> = command.iter().map(String::as_str).chain([&*corpus]).collect();
        let (_, stderr) = dir.corpus(&args, "out.tsv");
        assert_eq!(stderr, format!("Sentences: 2\n{expected}\n"));
    }
}

/// The seed decides all random choices of the corpus commands.
#[test]
fn test_corpus_seed() {
    let dir = TrainDir::new();
    let sentence = "l'/DET\teau/NOUN\t \tde/ADP\t \tM./NOUN\t \tDupont/PROPN\t \tet/CCONJ\t \tAnne/PROPN\t \t\
                    A./PROPN\t \tDurand/PROPN\t \tici/ADV\t \t!/PUNCT\n\
                    Il/PRON\t \tdort/VERB\t./PUNCT\n";
    let corpus = dir.write("fr.tsv", &sentence.repeat(50));
    for args in [&["augment", "-l", "fr"][..], &["join"]] {
        let run = |seed: &[&str]| dir.corpus(&[args, seed, &[&corpus]].concat(), "out.tsv");
        assert_eq!(run(&["--seed", "0"]), run(&[]), "{args:?}");
        assert_eq!(run(&["--seed", "7"]), run(&["--seed", "7"]), "{args:?}");
        assert_ne!(run(&["--seed", "7"]).0, run(&[]).0, "{args:?}");
    }
}

/// Five languages written without spaces have sentences with a word of another
/// script in the place of a noun, and the corpus need not have a space.
#[test]
fn test_corpus_augment_other_scripts() {
    let dir = TrainDir::new();
    let sentence = "子/NOUN\t曰/VERB\t不/ADV\n";
    let augment = |language: &str, sentences: &str, options: &[&str]| {
        let corpus = dir.write("corpus.tsv", sentences);
        dir.corpus(&[&["augment", "-l", language], options, &[&corpus]].concat(), "out.tsv")
    };
    let sentences = sentence.repeat(50);
    let (all, stderr) = augment("lzh", &sentences, &[]);
    assert_eq!(stderr, "Sentences: 50\nAdded with other scripts: 100\n");
    assert_eq!(augment("lzh", &sentences, &["--other-scripts", "100"]).0, all);
    assert_ne!(augment("lzh", &sentences, &["--seed", "1"]).0, all);
    assert_eq!(all.lines().count(), 150);
    let added: Vec<&str> = all.lines().filter(|line| !sentence.starts_with(line)).collect();
    assert_eq!(added.len(), 100);
    for line in &added {
        let word = line.strip_suffix("/PROPN\t曰/VERB\t不/ADV").unwrap_or_else(|| panic!("{line}"));
        assert!(word.chars().count() > 1 && word.chars().all(char::is_alphabetic), "{word}");
    }
    // They stand between the others, not after them.
    let last = all.lines().rev().take_while(|line| added.contains(line)).count();
    assert!(last < 20, "{all}");
    let none = ["--other-scripts", "0"];
    let (same, stderr) = augment("lzh", &sentences, &none);
    assert_eq!((&*same, &*stderr), (&*sentences, "Sentences: 50\n"));

    // Chinese and Cantonese have more of them, with the tag of their treebanks.
    for language in ["zh", "yue"] {
        let (all, stderr) = augment(language, &sentences, &[]);
        assert_eq!(stderr, "Sentences: 50\nAdded with other scripts: 200\n", "{language}");
        let added = all.lines().filter(|line| line.ends_with("/X\t曰/VERB\t不/ADV"));
        assert_eq!(added.count(), 200, "{language}");
    }

    // Half of the words have the mark of Tibetan, and none that of Thai.
    let sentence = "མི་/NOUN\tཡོད་/VERB\t།/PUNCT\t \t།/PUNCT\n";
    let with_mark = |language| {
        let (all, _) = augment(language, sentence, &[]);
        all.lines()
            .filter(|line| !line.starts_with("མི") && line.contains("་/PROPN"))
            .count()
    };
    assert!((25..=75).contains(&with_mark("xct")));
    assert_eq!(with_mark("th"), 0);
}

/// Lao has sentences with an abbreviation that has a period after each letter, and the
/// corpus can have tags or not.
#[test]
fn test_corpus_augment_dotted_abbreviations() {
    let dir = TrainDir::new();
    for (own, start, end) in [
        ("ຢູ່/ADP\t \tUN/NOUN\t \tແລະ/CCONJ\n", "ຢູ່/ADP\t \t", "/NOUN\t \tແລະ/CCONJ"),
        ("ຢູ່\t \tUN\t \tແລະ\n", "ຢູ່\t \t", "\t \tແລະ"),
    ] {
        let sentences = own.repeat(50);
        let corpus = dir.write("corpus.tsv", &sentences);
        let augment = |options: &[&str]| {
            dir.corpus(&[&["augment", "-l", "lo"], options, &[&corpus]].concat(), "out.tsv")
        };
        let (all, stderr) = augment(&[]);
        assert_eq!(stderr, "Sentences: 50\nAdded with dotted abbreviations: 50\n");
        assert_eq!(augment(&["--dotted-abbreviations", "50"]).0, all);
        assert_ne!(augment(&["--seed", "1"]).0, all);
        let added: Vec<&str> = all.lines().filter(|line| !own.starts_with(line)).collect();
        assert_eq!((all.lines().count(), added.len()), (100, 50));
        for line in &added {
            let word = line.strip_prefix(start).and_then(|line| line.strip_suffix(end));
            let word = word.unwrap_or_else(|| panic!("{line}"));
            assert!(word.ends_with('.') && word.len() >= 4, "{word}");
        }
        // They stand between the others, not after them.
        let last = all.lines().rev().take_while(|line| added.contains(line)).count();
        assert!(last < 20, "{all}");
        let (same, stderr) = augment(&["--dotted-abbreviations", "0"]);
        assert_eq!((&*same, &*stderr), (&*sentences, "Sentences: 50\n"));
    }
}

/// `corpus augment` adds sentences without the full stop at their end.
#[test]
fn test_corpus_augment_open_ends() {
    let dir = TrainDir::new();
    // Some lines have spaces, and the words need no tags.
    let sentences = "私\tは\t学生\tです\t。\nNew\t \tYork\tです\t。\nはい\n".repeat(40);
    let corpus = dir.write("corpus.tsv", &sentences);
    let augment = |options: &[&str]| {
        dir.corpus(&[&["augment", "-l", "ja"], options, &[&corpus]].concat(), "out.tsv")
    };
    let (all, stderr) = augment(&[]);
    assert_eq!(stderr, "Sentences: 120\nAdded with open ends: 100\n");
    let count = |line: &str| all.lines().filter(|other| *other == line).count();
    let added = [count("私\tは\t学生\tです"), count("New\t \tYork\tです")];
    assert_eq!(added[0] + added[1], 100);
    // Each of the 80 sentences is copied once, and 20 of them again.
    assert!(added.iter().all(|&n| (40..=60).contains(&n)), "{added:?}");
    assert_eq!(all.lines().count(), 220);
    assert!(all.lines().rev().take_while(|line| line.ends_with("です")).count() < 20);
    let (same, stderr) = augment(&["--open-ends", "0"]);
    assert_eq!((&*same, &*stderr), (&*sentences, "Sentences: 120\n"));
    assert_eq!(augment(&["--open-ends", "3"]).0.lines().count(), 123);

    // The corpus need not have a space.
    let corpus = dir.write("corpus.tsv", "私\tは\t学生\tです\t。\n");
    let args = ["augment", "-l", "ja", "--open-ends", "1", &*corpus];
    let (mut all, _) = dir.corpus(&args, "out.tsv");
    all = all.replace("。", "").replace("\t\n", "\n");
    assert_eq!(all, "私\tは\t学生\tです\n".repeat(2));
}

/// `corpus join` with a share, and with a limit.
#[test]
fn test_corpus_join() {
    let dir = TrainDir::new();
    let corpus = dir.write("corpus.tsv", &"I\t \tgo\t.\n".repeat(1000));
    let sizes = |args: &[&str]| -> Vec<usize> {
        let (joined, _) = dir.corpus(&[&["join"], args, &[&corpus]].concat(), "out.tsv");
        let sizes: Vec<usize> = joined.lines().map(|line| line.matches("go").count()).collect();
        assert_eq!(sizes.iter().sum::<usize>(), 1000);
        sizes
    };
    // Four standard deviations, of 14 each.
    assert!((695..=805).contains(&sizes(&[]).len()));
    assert!((440..=560).contains(&sizes(&["--fraction", "0.5"]).len()));
    assert_eq!(sizes(&["--fraction", "0"]).len(), 1000);
    assert_eq!(sizes(&["--fraction", "1"]), [1000]);
    assert_eq!(sizes(&["--fraction", "1", "--max-sentences", "5"]), [5; 200]);
    let (joined, _) =
        dir.corpus(&["join", "--fraction", "1", "--max-sentences", "2", &corpus], "out.tsv");
    assert!(joined.starts_with("I\t \tgo\t.\t \tI\t \tgo\t.\n"), "{joined}");
}

#[test]
fn test_corpus_augment_and_join_errors() {
    let dir = TrainDir::new();
    let spaced = dir.write("spaced.tsv", "I\t \tgo\t.\nWe\t \tstay\t.\n");
    let tagged = dir.write("tagged.tsv", "Dia/PRON\t \tdatang/VERB\t./PUNCT\n");
    let words = dir.write("words.txt", TAGGED);
    let out = dir.path("out.tsv");
    let mut failures = Vec::new();
    for (args, expected) in [
        (&["join", &*words, &*out][..], "words.txt has no spaces between its words"),
        (
            &["augment", "-l", "en", &*words, &*out],
            "words.txt has no spaces between its words",
        ),
        (&["join", "missing.tsv", &*out], "cannot read corpus missing.tsv"),
        (&["join", &*spaced], "required arguments were not provided"),
        (&["augment", "-l", "en", &*spaced], "required arguments were not provided"),
        (&["augment", &*spaced, &*out], "--language <LANGUAGE>"),
        (
            &["augment", "-l", "ko", &*spaced, &*out],
            "there is nothing to add for korean, only for japanese, chinese, english, thai, classical_chinese, \
             vietnamese, cantonese, lao, french, classical_tibetan, spanish, portuguese, russian, german, \
             indonesian, hebrew, turkish, romanian, dutch, czech, italian, polish",
        ),
        (&["augment", "-l", "xx", &*spaced, &*out], "Unsupported language: 'xx'"),
        (
            &["augment", "-l", "en", &*spaced, &*out],
            "spaced.tsv: no sentence has a name after a word in lower case; `--abbreviations 0` \
             adds none",
        ),
        (
            &["augment", "-l", "en", "--typeset", "1", &*spaced, &*out],
            "--typeset is for french, spanish, russian, german, indonesian, dutch, czech, italian, \
             polish, not for english",
        ),
        (
            &["augment", "-l", "vi", "--style", "curly", &*spaced, &*out],
            "--style is for french, spanish, russian, german, indonesian, dutch, czech, italian, \
             polish, not for vietnamese",
        ),
        (
            &["augment", "-l", "fr", "--no-mend", &*spaced, &*out],
            "--no-mend is for german, indonesian, hebrew, czech, not for french",
        ),
        (
            &["augment", "-l", "he", "--abbreviations", "0", &*spaced, &*out],
            "--abbreviations is for english, vietnamese, french, spanish, portuguese, russian, \
             german, indonesian, turkish, romanian, dutch, italian, not for hebrew",
        ),
        (
            &["augment", "-l", "id", "--numbers", "0", &*spaced, &*out],
            "--numbers is for hebrew, turkish, italian, polish, not for indonesian",
        ),
        (
            &["augment", "-l", "fr", "--attached-words", "0", &*spaced, &*out],
            "--attached-words is for indonesian, romanian, dutch, czech, italian, polish, not for french",
        ),
        (
            &["augment", "-l", "fr", "--short-names", "0", &*spaced, &*out],
            "--short-names is for english, spanish, portuguese, german, indonesian, italian, not for \
             french",
        ),
        (
            &["augment", "-l", "en", "--abbreviations", "0", &*spaced, &*out],
            "spaced.tsv: no sentence has a name of two or three letters; `--short-names 0` adds none",
        ),
        (
            &["augment", "-l", "fr", "--without-diacritics", "0", &*spaced, &*out],
            "--without-diacritics is for romanian, czech, polish, not for french",
        ),
        (
            &["augment", "-l", "id", "--abbreviations", "0", &*spaced, &*out],
            "cannot add attached words to corpus",
        ),
        (
            &["augment", "-l", "id", "--abbreviations", "0", &*spaced, &*out],
            "it has no tags, which tell where they stand; `--attached-words 0` adds none",
        ),
        (
            &["augment", "-l", "id", "--abbreviations", "0", &*tagged, &*out],
            "tagged.tsv: no sentence has `nya` after a noun; `--attached-words 0` adds none",
        ),
        (
            &["augment", "-l", "fr", "--other-scripts", "0", &*spaced, &*out],
            "--other-scripts is for chinese, thai, classical_chinese, cantonese, classical_tibetan, \
             not for french",
        ),
        // It has words of its own language, but not one in each column.
        (
            &["augment", "-l", "th", &*words, &*out],
            "words.txt has no spaces between its words",
        ),
        (&["augment", "-l", "th", &*spaced, &*out], "cannot add other scripts to corpus"),
        (
            &["augment", "-l", "th", &*spaced, &*out],
            "it has no tags, which tell where they stand; `--other-scripts 0` adds none",
        ),
        (
            &["augment", "-l", "lzh", &*tagged, &*out],
            "tagged.tsv: no sentence of up to 100 words has a noun or a name that stands apart from \
             digits and words of other scripts; `--other-scripts 0` adds none",
        ),
        (
            &["augment", "-l", "th", "--open-ends", "0", &*spaced, &*out],
            "--open-ends is for japanese, not for thai",
        ),
        (
            &["augment", "-l", "ja", &*words, &*out],
            "words.txt has no spaces between its words",
        ),
        (&["augment", "-l", "ja", &*spaced, &*out], "cannot add open ends to corpus"),
        (
            &["augment", "-l", "ja", &*spaced, &*out],
            "spaced.tsv: no sentence ends with `。` after a word; `--open-ends 0` adds none",
        ),
        (
            &["augment", "-l", "th", "--dotted-abbreviations", "0", &*spaced, &*out],
            "--dotted-abbreviations is for lao, not for thai",
        ),
        (
            &["augment", "-l", "lo", &*words, &*out],
            "words.txt has no spaces between its words",
        ),
        (
            &["augment", "-l", "lo", &*spaced, &*out],
            "cannot add dotted abbreviations to corpus",
        ),
        (
            &["augment", "-l", "lo", &*spaced, &*out],
            "spaced.tsv: no sentence of up to 100 words has an abbreviation of two to four capital \
             letters between two spaces; `--dotted-abbreviations 0` adds none",
        ),
        (
            &["augment", "-l", "fr", "--punctuation", "1", &*spaced, &*out],
            "--punctuation is for vietnamese, not for french",
        ),
        (
            &["augment", "-l", "fr", "--style", "angle", &*spaced, &*out],
            "unknown style 'angle' (expected one of curly, nbsp, nnbsp, tight)",
        ),
        (
            &["augment", "-l", "fr", "--typeset", "1.5", &*spaced, &*out],
            "expected a number in 0.0..=1.0",
        ),
        (&["join", "--fraction", "-0.1", &*spaced, &*out], "-0"),
        (
            &["join", "--fraction", "NaN", &*spaced, &*out],
            "expected a number in 0.0..=1.0",
        ),
        (&["join", "--max-sentences", "0", &*spaced, &*out], "0 is not in 1.."),
    ] {
        let message = run_failing(&[&["corpus"], args].concat());
        if !message.contains(expected) {
            failures.push(format!("{args:?}: {message}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!(dir.names(), ["spaced.tsv", "tagged.tsv", "words.txt"]);
}
