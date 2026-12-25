//! Checks that the lists of languages and of bundled models that are kept by
//! hand, outside this crate, miss none (issue #489).
//!
//! A list that Rust code can derive is derived from [`Language::ALL`] or
//! from the files in `models/` instead, and a list that another crate or
//! another language can check is checked there. Each test here collects what
//! is missing, so one run names every entry to add.

use super::Language;
use crate::bundled;

/// Fails if anything is missing in a file.
///
/// # Arguments
/// * `path` - The file, for the message.
/// * `missing` - What it misses.
fn assert_complete(path: &str, missing: &[String]) {
    assert!(missing.is_empty(), "{path} misses:\n{}", missing.join("\n"));
}

#[test]
fn test_every_language_has_a_bundled_model() {
    let models = bundled::models();
    let missing: Vec<String> = Language::ALL
        .iter()
        .filter(|language| !models.iter().any(|m| m.language == **language && !m.pos))
        .map(|language| format!("{language}.model"))
        .collect();
    assert_complete("models/", &missing);
}

#[test]
fn test_the_fixtures_have_every_model_in_the_order_of_the_languages() {
    // The parity tests of the bindings take their cases and the names of the
    // languages from this file.
    let path = "litsea-wasm/tests/fixtures.tsv";
    let fixtures = bundled::read(path);
    let rows: Vec<Vec<&str>> = fixtures.lines().map(|line| line.split('\t').collect()).collect();
    for (pos, mode) in [(false, "seg"), (true, "pos")] {
        // The rows without user words.
        let found: Vec<&str> = rows
            .iter()
            .filter(|row| row[2] == mode && row[3] == "-")
            .map(|row| row[1])
            .collect();
        let models = bundled::models();
        let expected: Vec<&str> =
            models.iter().filter(|m| m.pos == pos).map(|m| m.name.as_str()).collect();
        assert_eq!(found, expected, "run litsea-wasm/tests/generate_fixtures.sh to write {path}");
    }
}

#[test]
fn test_every_model_has_a_golden_test() {
    let path = "litsea/tests/golden.rs";
    let tests = bundled::read(path);
    let missing: Vec<String> = bundled::models()
        .iter()
        .map(|model| format!("segmenter(Language::{:?}, \"{}\")", model.language, model.name))
        .filter(|call| !tests.contains(call.as_str()))
        .collect();
    assert_complete(path, &missing);
}

#[test]
fn test_the_android_example_has_every_language() {
    let sample_path =
        "litsea-android/example/src/main/kotlin/io/github/mosuka/litsea/example/Sample.kt";
    let test_path = "litsea-android/example-test/src/main/java/io/github/mosuka/litsea/example/test/DemoTest.java";
    let samples = bundled::read(sample_path);
    let test = bundled::read(test_path);
    let mut missing_samples = Vec::new();
    let mut missing_tests = Vec::new();
    for model in bundled::models().iter().filter(|m| m.pos) {
        let language = format!("Language.{},", model.language.to_string().to_uppercase());
        // The name of the language in the app is the string that follows.
        let label = samples.split_once(&language).and_then(|(_, rest)| rest.split('"').nth(1));
        match label {
            Some(label) if samples.contains(&format!("\"{}\"", model.name)) => {
                // The app starts with the first language, so its test does
                // not choose it.
                let choice = format!("choose(\"{label}\")");
                if model.language != Language::ALL[0] && !test.contains(&choice) {
                    missing_tests.push(choice);
                }
            }
            _ => missing_samples.push(format!("{language} with {}", model.name)),
        }
    }
    assert_complete(sample_path, &missing_samples);
    assert_complete(test_path, &missing_tests);
}

#[test]
fn test_the_npm_package_has_every_language_as_a_keyword() {
    let path = "litsea-nodejs/package.json";
    let package = bundled::read(path);
    let missing: Vec<String> = Language::ALL
        .iter()
        .map(|language| format!("\"{}\"", language.to_string().replace('_', "-")))
        .filter(|keyword| !package.contains(keyword.as_str()))
        .collect();
    assert_complete(path, &missing);
}

#[test]
fn test_the_documentation_has_every_language() {
    for path in [
        "docs/src/language-support/overview.md",
        "docs/ja/src/language-support/overview.md",
    ] {
        let page = bundled::read(path);
        let missing: Vec<String> = Language::ALL
            .iter()
            .map(|language| {
                let spec = language.spec();
                // The three `SY` templates are not in the table of templates.
                let templates =
                    spec.templates.templates().count() + 3 * usize::from(spec.templates.sy);
                format!(
                    "| `Language::{language:?}` | `{}`, `{}` | {templates} |",
                    spec.name, spec.code
                )
            })
            .filter(|row| !page.contains(row.as_str()))
            .collect();
        assert_complete(path, &missing);
    }
}

#[test]
fn test_the_documentation_has_the_character_types_of_every_language() {
    for path in [
        "docs/src/language-support/overview.md",
        "docs/ja/src/language-support/overview.md",
        "docs/src/algorithm/character-type-classification.md",
        "docs/ja/src/algorithm/character-type-classification.md",
    ] {
        let page = bundled::read(path);
        let missing: Vec<String> = Language::ALL
            .iter()
            .map(|language| format!("| `{language}` | {}", language.spec().type_codes.len()))
            // The rest of the cell can say which types they are.
            .filter(|row| {
                !page.lines().any(|line| {
                    line.strip_prefix(row.as_str())
                        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
                })
            })
            .collect();
        assert_complete(path, &missing);
    }
}

/// Whether a line of a model is the weight of a feature that reads previous
/// boundary decisions. A model trained with `--tag-free` has none.
///
/// # Arguments
/// * `line` - A line of the model file.
///
/// # Returns
/// `true` for the `UP*`, `BP*`, `UQ*`, `BQ*` and `TQ*` features.
fn is_tag_dependent(line: &str) -> bool {
    ["UP", "BP", "UQ", "BQ", "TQ"].iter().any(|group| {
        line.strip_prefix(group)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    })
}

#[test]
fn test_the_documentation_has_the_properties_of_every_language() {
    // The other pages link to this table instead of naming the languages. The
    // properties come from the settings and from the bundled models: a space
    // is a word of the lexicon only if the training corpus kept the spaces.
    for (path, yes, no) in [
        ("docs/src/language-support/overview.md", "Yes", "No"),
        ("docs/ja/src/language-support/overview.md", "はい", "いいえ"),
    ] {
        let page = bundled::read(path);
        let missing: Vec<String> = Language::ALL
            .iter()
            .map(|language| {
                let spec = language.spec();
                let segmentation = bundled::read(&format!("models/{language}.model"));
                let two_stage = bundled::read(&format!("models/{language}_pos.model"));
                let cells = [
                    spec.templates.wc,
                    spec.templates.tw,
                    spec.templates.qw,
                    spec.templates.sy,
                    spec.user_words_at_unit_boundaries,
                    two_stage.lines().any(|line| line.starts_with(" \t")),
                    !segmentation.lines().any(is_tag_dependent),
                ]
                .map(|cell| if cell { yes } else { no });
                format!("| `{language}` | {} |", cells.join(" | "))
            })
            .filter(|row| !page.lines().any(|line| line == row))
            .collect();
        assert_complete(path, &missing);
    }
}

#[test]
fn test_the_documentation_has_every_model() {
    for path in ["docs/src/pre-trained-models.md", "docs/ja/src/pre-trained-models.md"] {
        // By line: a checkout on Windows can have CRLF line endings.
        let page = bundled::read(path);
        let missing: Vec<String> = bundled::models()
            .iter()
            .map(|model| format!("### {}", model.name))
            .filter(|heading| !page.lines().any(|line| line == heading))
            .collect();
        assert_complete(path, &missing);
    }
}
