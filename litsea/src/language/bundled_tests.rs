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
    let path = "litsea-android/example/src/main/kotlin/io/github/mosuka/litsea/example/Sample.kt";
    let samples = bundled::read(path);
    let missing: Vec<String> = bundled::models()
        .iter()
        .filter(|model| model.pos)
        .map(|model| format!("\"{}\"", model.name))
        .filter(|entry| !samples.contains(entry.as_str()))
        .collect();
    assert_complete(path, &missing);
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
                // The `SY` templates, three and the four wide ones, `WD1`,
                // `KW1` and `KW2` are not in the table of templates.
                let templates = spec.templates.templates().count()
                    + 3 * usize::from(spec.templates.sy)
                    + 4 * usize::from(spec.templates.sy_wide)
                    + usize::from(spec.templates.wd)
                    + 2 * usize::from(spec.templates.kw);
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
    // properties come from the settings and from the bundled models.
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
                let cells = [
                    spec.templates.wc,
                    spec.templates.tw,
                    spec.templates.qw,
                    spec.templates.sy,
                    spec.templates.wd,
                    spec.templates.kw,
                    spec.user_words_at_unit_boundaries,
                    spec.separate_spaces,
                    spec.capitals_inside_words,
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
fn test_the_bundled_models_are_trained_on_text_with_spaces() {
    // A space is a word of the lexicon only if the corpus kept the spaces of the
    // text. Without them, words such as `Microsoft` are cut (issue #594).
    let missing: Vec<String> = Language::ALL
        .iter()
        .map(|language| format!("models/{language}_pos.model"))
        .filter(|path| !bundled::read(path).lines().any(|line| line.starts_with(" \t")))
        .collect();
    assert_complete("the corpora with spaces", &missing);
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

/// Reads the commands of a section of a page.
///
/// # Arguments
/// * `page` - The text of the page.
/// * `heading` - The heading of the section, with its `##`.
///
/// # Returns
/// The lines of each `sh` block of the section.
fn commands<'a>(page: &'a str, heading: &str) -> Vec<Vec<&'a str>> {
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    let (mut in_section, mut in_block) = (false, false);
    for line in page.lines() {
        if in_block {
            in_block = line != "```";
            if let (true, Some(block)) = (in_block, blocks.last_mut()) {
                block.push(line);
            }
        } else if line.starts_with("## ") {
            in_section = line == heading;
        } else if in_section && line == "```sh" {
            in_block = true;
            blocks.push(Vec::new());
        }
    }
    blocks
}

/// Reads the options of `litsea train` from the table of "Training Procedure".
///
/// # Arguments
/// * `page` - The text of the page with the table.
/// * `link` - What the row of the language links to.
///
/// # Returns
/// The options of the segmentation model and of the POS model.
fn train_options<'a>(page: &'a str, link: &str) -> Option<[&'a str; 2]> {
    let row = page.lines().find(|line| line.starts_with("| ") && line.contains(link))?;
    let cells: Vec<&str> = row.split('|').map(|cell| cell.trim().trim_matches('`')).collect();
    (cells.len() == 5).then(|| [cells[2], cells[3]])
}

#[test]
fn test_every_language_has_the_commands_of_its_models() {
    // The commands of a page are for copying and running, and the bundled
    // models are what they make (issue #524). The test reads them; it does
    // not run them.
    let tables =
        ["docs/src/pre-trained-models.md", "docs/ja/src/pre-trained-models.md"].map(bundled::read);
    let mut wrong: Vec<String> = Vec::new();
    for language in Language::ALL {
        let page = format!("language-support/{}.md", language.to_string().replace('_', "-"));
        let [english, japanese] =
            ["docs/src", "docs/ja/src"].map(|root| bundled::read(&format!("{root}/{page}")));
        let blocks = commands(&english, "## Build the Models");
        if blocks.len() != 5 {
            wrong.push(format!("{page}: {} blocks of commands, not 5", blocks.len()));
            continue;
        }
        if commands(&japanese, "## モデルを作る") != blocks {
            wrong.push(format!("{page}: other commands in Japanese"));
        }
        // A shell can take a comment for a command, and nothing is to be
        // filled in.
        for line in blocks.iter().flatten() {
            let placeholder = |word: &str| word.starts_with('<') && word.ends_with('>');
            if line.starts_with('#') || line.split_whitespace().any(placeholder) {
                wrong.push(format!("{page}: not a command to run as it is: {line}"));
            }
        }
        let options = train_options(&tables[0], &format!("({page}#build-the-models)"));
        if options.is_none()
            || options != train_options(&tables[1], &format!("({page}#モデルを作る)"))
        {
            wrong.push(format!("{page}: other options in the two tables of pre-trained-models.md"));
        }
        let trained: Vec<&str> = blocks[3]
            .iter()
            .zip(["", "_pos"])
            .filter_map(|(line, suffix)| {
                let options = line.strip_prefix(&format!("litsea train -l {language} "))?;
                let files = options.find(" data/")?;
                if !options.ends_with(&format!(" data/{language}/{language}{suffix}.model")) {
                    return None;
                }
                let options = &options[..files];
                if suffix.is_empty() { Some(options) } else { options.strip_prefix("--pos ") }
            })
            .collect();
        if options.is_none_or(|options| trained != options) || blocks[3].len() != 2 {
            wrong.push(format!("{page}: the training is not that of the table: {trained:?}"));
        }
    }
    assert_complete("the documentation of the languages", &wrong);
}
