//! The `corpus augment` command: sentences that a treebank does not have.

use std::error::Error;
use std::path::PathBuf;
use std::str::FromStr;

use clap::Args;

use litsea::{CorpusFormat, Language};

use super::abbreviations::{self, Group};
use super::mend::{self, Mend};
use super::punctuation;
use super::random::Random;
use super::typeset::{self, Style};
use super::{Line, lines, parse_fraction, read_spaced, write};

/// What `augment` does for a language, with the amounts that the bundled
/// models are trained with.
#[derive(Debug)]
struct Recipe {
    /// Mends every sentence of a treebank that does not have them as its
    /// source had them, or leaves it out.
    mend: Option<Mend>,
    /// The share of the sentences whose punctuation is attached to the words.
    punctuation: Option<f64>,
    /// The share of the sentences rewritten in a typeset style, and the
    /// styles.
    typeset: Option<(f64, &'static [Style])>,
    /// How many sentences are added for each abbreviation, and the
    /// abbreviations.
    abbreviations: (u32, &'static [Group]),
}

/// Returns what `augment` does for a language, or `None` if it has nothing
/// to do.
fn recipe(language: Language) -> Option<Recipe> {
    let mut mend: Option<Mend> = None;
    let (punctuation, typeset, abbreviations) = match language {
        Language::English => (None, None, (10, abbreviations::ENGLISH)),
        Language::French => (None, Some((0.5, typeset::FRENCH)), (10, abbreviations::FRENCH)),
        Language::Spanish => (None, Some((0.5, typeset::SPANISH)), (10, abbreviations::SPANISH)),
        Language::Portuguese => (None, None, (10, abbreviations::PORTUGUESE)),
        // With 10 of each, a model cut the period of `о.` in 10 of 49 places of
        // the Russian Wikipedia, and with 20 in none (issue #467).
        Language::Russian => (None, Some((0.5, typeset::RUSSIAN)), (20, abbreviations::RUSSIAN)),
        Language::German => {
            mend = Some(mend::german);
            // With 10 of each, the means over the abbreviations in the German
            // Wikipedia varied more between seeds than with 20 (issue #439).
            (None, Some((0.5, typeset::GERMAN)), (20, abbreviations::GERMAN))
        }
        Language::Vietnamese => (Some(0.25), None, (10, abbreviations::VIETNAMESE)),
        _ => return None,
    };
    Some(Recipe {
        mend,
        punctuation,
        typeset,
        abbreviations,
    })
}

/// The names of the languages with a recipe that `has` holds for.
fn languages(has: impl Fn(&Recipe) -> bool) -> String {
    let languages = Language::ALL
        .iter()
        .filter(|language| recipe(**language).is_some_and(|r| has(&r)));
    languages.map(Language::to_string).collect::<Vec<_>>().join(", ")
}

/// Parses a language that has a recipe.
fn parse_language(text: &str) -> Result<Language, String> {
    let language = Language::from_str(text).map_err(|e| e.to_string())?;
    match recipe(language) {
        Some(_) => Ok(language),
        None => Err(format!(
            "there is nothing to add for {language}, only for {}",
            languages(|_| true)
        )),
    }
}

/// Arguments for the corpus augment command.
#[derive(Debug, Args)]
#[command(
    about = "Rewrite and add sentences, for what a treebank does not show",
    long_about = "Rewrite and add sentences, for what a treebank does not show.\n\n\
        - The text of the source: without the spaces around the hyphens, and without the \
        sentences that the treebank has cut in two (German).\n\
        - Typeset text: apostrophes, quotation marks, dashes and no-break spaces, in some of the \
        sentences (French, Spanish, Russian, German).\n\
        - Punctuation next to the words, in some of the sentences of a treebank that has spaces \
        around it (Vietnamese).\n\
        - Titles, initials and other abbreviations with a period, in sentences made from those of \
        the corpus (all of the languages).\n\n\
        Without options, the amounts are those of the bundled models. The corpus must be separated \
        by tabs, as `litsea corpus convert` writes it."
)]
pub(super) struct AugmentArgs {
    /// Language of the corpus
    #[arg(short, long, value_parser = parse_language,
        help = format!("Language of the corpus: {}", languages(|_| true)))]
    language: Language,

    /// Do not mend the text: for text other than that of UD German-GSD,
    /// where a hyphen with spaces is a dash (German)
    #[arg(long)]
    no_mend: bool,

    /// Share of the sentences to rewrite as typeset text, in 0.0..=1.0
    /// [default: 0.5]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    typeset: Option<f64>,

    /// Rewrite them all in this style, instead of each in a random one:
    /// curly, nbsp, nnbsp or tight for French; curly, angle or thin for
    /// Spanish; angle, nbsp, straight, curly or low for Russian; low, nbsp,
    /// angle, straight or swiss for German
    #[arg(long)]
    style: Option<String>,

    /// Share of the sentences to attach the punctuation in, in 0.0..=1.0
    /// [default: 0.25]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    punctuation: Option<f64>,

    /// Sentences to add for each abbreviation; as many more show the end of
    /// a sentence after a word like it, if the corpus has one
    /// [default: 10, and 20 for Russian and German]
    #[arg(long, value_name = "N")]
    abbreviations: Option<u32>,

    /// Seed of the random choices: the same seed gives the same corpus
    #[arg(long, value_name = "N", default_value_t = 0)]
    seed: u64,

    /// The corpus
    #[arg(value_name = "CORPUS")]
    corpus_file: PathBuf,

    /// Where to write the new corpus
    #[arg(value_name = "OUTPUT")]
    output_file: PathBuf,
}

/// Rewrites sentences of a corpus and adds others.
///
/// # Arguments
/// * `args` - The arguments for the corpus augment command [`AugmentArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(super) fn augment(args: AugmentArgs) -> Result<(), Box<dyn Error>> {
    let recipe = recipe(args.language).ok_or("the language has no recipe")?;
    let only_for = |option: &str, languages: String| {
        format!("--{option} is for {languages}, not for {}", args.language)
    };
    if args.no_mend && recipe.mend.is_none() {
        return Err(only_for("no-mend", languages(|r| r.mend.is_some())).into());
    }
    if args.punctuation.is_some() && recipe.punctuation.is_none() {
        return Err(only_for("punctuation", languages(|r| r.punctuation.is_some())).into());
    }
    if (args.typeset.is_some() || args.style.is_some()) && recipe.typeset.is_none() {
        let option = if args.typeset.is_some() { "typeset" } else { "style" };
        return Err(only_for(option, languages(|r| r.typeset.is_some())).into());
    }
    let typeset = match recipe.typeset {
        Some((share, styles)) => {
            Some((args.typeset.unwrap_or(share), select(styles, args.style.as_deref())?))
        }
        None => None,
    };

    let corpus = read_spaced(&args.corpus_file)?;
    let mut lines = lines(&corpus);
    let num_sentences = lines.len();
    eprintln!("Sentences: {num_sentences}");
    if let Some(mend) = recipe.mend.filter(|_| !args.no_mend) {
        lines = lines.into_iter().filter_map(mend).collect();
        eprintln!("Left out: {}", num_sentences - lines.len());
    }
    if let Some((share, styles)) = typeset {
        let rewritten = rewrite(&mut lines, share, args.seed, "typeset", |line, random| {
            (random.choice(&styles).rewrite)(line)
        });
        eprintln!("Typeset: {rewritten}");
    }
    if let Some(share) = args.punctuation.or(recipe.punctuation) {
        let rewritten = rewrite(&mut lines, share, args.seed, "punctuation", |line, _| {
            punctuation::attach(line)
        });
        eprintln!("Punctuation attached: {rewritten}");
    }
    let (copies, abbreviations) = recipe.abbreviations;
    let copies = args.abbreviations.unwrap_or(copies);
    if copies > 0 {
        let added = abbreviations::additions(
            &lines,
            abbreviations,
            copies as usize,
            corpus.is_tagged(),
            &mut Random::new(args.seed, "abbreviations"),
        )
        .map_err(|message| {
            format!(
                "cannot add abbreviations to corpus {}: {message}; `--abbreviations 0` adds none",
                args.corpus_file.display()
            )
        })?;
        eprintln!("Added: {}", added.len());
        lines = abbreviations::spread(lines, added, &mut Random::new(args.seed, "places"));
    }
    write(&args.output_file, &lines, CorpusFormat::Tsv)
}

/// Returns the styles to choose from: the one of the given name, or those
/// that are mixed.
fn select(styles: &'static [Style], name: Option<&str>) -> Result<Vec<&'static Style>, String> {
    let Some(name) = name else {
        return Ok(styles.iter().filter(|style| style.mixed).collect());
    };
    match styles.iter().find(|style| style.name == name) {
        Some(style) => Ok(vec![style]),
        None => {
            let names: Vec<&str> = styles.iter().map(|style| style.name).collect();
            Err(format!("unknown style '{name}' (expected one of {})", names.join(", ")))
        }
    }
}

/// Rewrites a share of the lines, chosen at random.
///
/// # Returns
/// How many of the lines have changed. One that has nothing to rewrite stays
/// as it is.
fn rewrite<'a>(
    lines: &mut [Line<'a>],
    share: f64,
    seed: u64,
    step: &str,
    rewrite: impl Fn(&Line<'a>, &mut Random) -> Line<'a>,
) -> usize {
    let mut random = Random::new(seed, step);
    let mut changed = 0;
    for line in lines {
        if random.chance(share) {
            let new = rewrite(line, &mut random);
            changed += usize::from(new != *line);
            *line = new;
        }
    }
    changed
}
