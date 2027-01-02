//! What the tests and the benchmarks share about the bundled models: the
//! files in `models/`, and an example sentence and a benchmark corpus for
//! each language.
//!
//! Included with `#[path]` by the unit tests of `litsea` and
//! `litsea-binding-core`, the tests of `litsea-cli` and the benchmarks of
//! `litsea`. The module that includes this one has `Language` in scope.

// Each of them uses a part of it.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use super::Language;

/// A model in `models/`.
pub struct BundledModel {
    /// The language, which the file name gives.
    pub language: Language,
    /// The file name: `<language>.model`, or `<language>_pos.model` for a
    /// two-stage model.
    pub name: String,
    /// Whether it is a two-stage model, which tags.
    pub pos: bool,
}

impl BundledModel {
    /// The path of the file.
    pub fn path(&self) -> PathBuf {
        root().join("models").join(&self.name)
    }
}

/// The root of the repository: every crate is one directory below it.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Reads a text file of the repository.
///
/// # Arguments
/// * `path` - The path from the root of the repository.
///
/// # Returns
/// The text.
///
/// # Panics
/// Panics if the file cannot be read.
pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The models in `models/`, in the order of [`Language::ALL`], each
/// segmentation model before the two-stage model of its language.
///
/// # Panics
/// Panics if a `*.model` file is not named after a language, or if there is
/// no segmentation model or no two-stage model.
pub fn models() -> Vec<BundledModel> {
    let mut models = Vec::new();
    let mut unknown = Vec::new();
    for entry in fs::read_dir(root().join("models")).expect("models/ can be read") {
        let name = entry.expect("an entry of models/").file_name().into_string().unwrap();
        let Some(stem) = name.strip_suffix(".model") else {
            continue;
        };
        let (language_name, pos) = match stem.strip_suffix("_pos") {
            Some(language_name) => (language_name, true),
            None => (stem, false),
        };
        // By the full name: a file named after a code, such as `ja.model`, is
        // not a bundled model either.
        match Language::ALL.iter().find(|language| language.to_string() == language_name) {
            Some(&language) => models.push(BundledModel {
                language,
                name,
                pos,
            }),
            None => unknown.push(name),
        }
    }
    assert!(
        unknown.is_empty(),
        "files of models/ that no language is named after: {unknown:?}"
    );
    assert!(
        models.iter().any(|m| m.pos) && models.iter().any(|m| !m.pos),
        "models are missing"
    );
    models.sort_by_key(|m| (Language::ALL.iter().position(|l| *l == m.language), m.pos));
    models
}

/// An example sentence of a language: the one its segmentation model has in
/// `litsea-wasm/tests/fixtures.tsv`.
///
/// # Arguments
/// * `language` - The language.
///
/// # Returns
/// The sentence.
///
/// # Panics
/// Panics if the fixtures have none.
pub fn sentence(language: Language) -> String {
    let model = format!("{language}.model");
    read("litsea-wasm/tests/fixtures.tsv")
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        // The columns: language, model, mode, user words, sentence, output.
        .find(|row| row[1] == model && row[3] == "-")
        .map(|row| row[4].to_string())
        .unwrap_or_else(|| {
            panic!("no sentence for {language}: add one to litsea-wasm/tests/generate_fixtures.sh")
        })
}

/// The benchmark corpus of a language, a file in `resources/`.
///
/// # Arguments
/// * `language` - The language.
///
/// # Returns
/// The file name.
///
/// # Panics
/// Panics if the language has none.
pub fn corpus(language: Language) -> &'static str {
    match language.to_string().as_str() {
        "japanese" => "wagahaiwa_nekodearu.txt",
        "chinese" => "rulin_waishi.txt",
        "korean" => "mujeong.txt",
        "english" => "pride_and_prejudice.txt",
        "thai" => "phraratchaphongsawadan.txt",
        "classical_chinese" => "shiji.txt",
        "vietnamese" => "viet_nam_phong_tuc.txt",
        "cantonese" => "zukwaa_kingtaam.txt",
        "lao" => "kotmai_aya.txt",
        "french" => "madame_bovary.txt",
        "classical_tibetan" => "jatakanidana.txt",
        "spanish" => "los_pazos_de_ulloa.txt",
        "portuguese" => "dom_casmurro.txt",
        "russian" => "step_istoriya_odnoy_poezdki.txt",
        "german" => "der_prozess.txt",
        "persian" => "masalek_al_mohsenin.txt",
        "indonesian" => "azab_dan_sengsara.txt",
        "hebrew" => "tel_aviv.txt",
        "turkish" => "kutuk.txt",
        "romanian" => "moara_cu_noroc.txt",
        "dutch" => "een_nagelaten_bekentenis.txt",
        "czech" => "tovarna_na_absolutno.txt",
        "italian" => "le_avventure_di_pinocchio.txt",
        "hindi" => "chandrakanta_santati.txt",
        "arabic" => "al_ajniha_al_mutakassira.txt",
        "afrikaans" => "kampstories.txt",
        "marathi" => "sphut_goshti.txt",
        "polish" => "nad_niemnem.txt",
        _ => panic!("no benchmark corpus for {language}: add it to {}", file!()),
    }
}

/// The text of the benchmark corpus of a language.
///
/// # Arguments
/// * `language` - The language.
///
/// # Returns
/// The text.
pub fn corpus_text(language: Language) -> String {
    read(&format!("resources/{}", corpus(language)))
}
