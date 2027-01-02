//! The `corpus augment` command: sentences that a treebank does not have.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::Args;

use litsea::{CorpusFormat, Language, Upos};

use super::abbreviations::{self, Group};
use super::attached::{self, Additions};
use super::czech;
use super::diacritics::{self, Letters};
use super::dotted;
use super::italian;
use super::mend::{self, Mend};
use super::numbers::{self, Forms};
use super::open_ends;
use super::other_scripts;
use super::polish;
use super::punctuation;
use super::random::Random;
use super::short_names;
use super::typeset::{self, Style};
use super::{Line, lines, parse_fraction, read_spaced, read_unspaced, write};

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
    /// The share of the integers that are written in other forms, such as with
    /// decimals or as a range, and the forms.
    numbers: Option<(f64, &'static Forms)>,
    /// How many sentences are added for each abbreviation, and the
    /// abbreviations.
    abbreviations: Option<(u32, &'static [Group])>,
    /// How many sentences are added for each kind of attached word, and what
    /// makes them.
    attached: Option<(u32, Additions)>,
    /// How many sentences are added that end with a short name, and the tags of
    /// the words that count as names.
    short_names: Option<(u32, &'static [Upos])>,
    /// The share of the sentences that are added again without diacritics, and
    /// the letters that have them.
    diacritics: Option<(f64, &'static Letters)>,
    /// How many sentences are added with a word of another script, the tag of the
    /// word, and the mark between syllables that half of these words get. The
    /// languages that have this are written without spaces between the words.
    other_scripts: Option<(u32, Upos, Option<char>)>,
    /// How many sentences are added without the full stop at their end, and the
    /// full stop. The languages that have this are written without spaces
    /// between the words.
    open_ends: Option<(u32, &'static str)>,
    /// How many sentences are added with an abbreviation that has a period after
    /// each letter.
    dotted: Option<u32>,
}

/// Returns what `augment` does for a language, or `None` if it has nothing
/// to do.
fn recipe(language: Language) -> Option<Recipe> {
    let mut mend: Option<Mend> = None;
    let mut numbers: Option<(f64, &'static Forms)> = None;
    let mut attached: Option<(u32, Additions)> = None;
    let mut short_names: Option<(u32, &'static [Upos])> = None;
    let mut diacritics: Option<(f64, &'static Letters)> = None;
    let mut other_scripts: Option<(u32, Upos, Option<char>)> = None;
    let mut open_ends: Option<(u32, &'static str)> = None;
    let mut dotted: Option<u32> = None;
    let (punctuation, typeset, abbreviations) = match language {
        // With 600 short names instead of 300, models of eight seeds cut more
        // of the ends after a name in the Spanish, Portuguese and Indonesian
        // Wikipedia. In the English one, they cut hardly more of them, and
        // initials before a name lost their period more often (issue #536).
        Language::English => {
            short_names = Some((300, &[Upos::PROPN]));
            (None, None, Some((10, abbreviations::ENGLISH)))
        }
        Language::French => (None, Some((0.5, typeset::FRENCH)), Some((10, abbreviations::FRENCH))),
        Language::Spanish => {
            short_names = Some((600, &[Upos::PROPN]));
            (None, Some((0.5, typeset::SPANISH)), Some((10, abbreviations::SPANISH)))
        }
        Language::Portuguese => {
            short_names = Some((600, &[Upos::PROPN]));
            (None, None, Some((10, abbreviations::PORTUGUESE)))
        }
        // With 10 of each, a model cut the period of `о.` in 10 of 49 places of
        // the Russian Wikipedia, and with 20 in none (issue #467).
        Language::Russian => {
            (None, Some((0.5, typeset::RUSSIAN)), Some((20, abbreviations::RUSSIAN)))
        }
        Language::German => {
            mend = Some(mend::german);
            // Before, models left the period at more of these ends than those of
            // the other languages, and with 1,200 they cut it at more of them
            // than with 600 (issue #536).
            short_names = Some((1200, &[Upos::PROPN, Upos::NOUN]));
            // With 10 of each, the means over the abbreviations in the German
            // Wikipedia varied more between seeds than with 20 (issue #439).
            (None, Some((0.5, typeset::GERMAN)), Some((20, abbreviations::GERMAN)))
        }
        Language::Vietnamese => (Some(0.25), None, Some((10, abbreviations::VIETNAMESE))),
        Language::Indonesian => {
            mend = Some(mend::indonesian);
            // On held-out sentences, no number changed the scores by more than
            // the noise. On the first chapters of a novel, 60 brought the
            // attached words that a model cuts off from 85.8% to 90.0%.
            attached = Some((60, attached::indonesian));
            short_names = Some((600, &[Upos::PROPN]));
            (None, Some((0.5, typeset::INDONESIAN)), Some((10, abbreviations::INDONESIAN)))
        }
        // The abbreviations of Hebrew have a quotation mark or an apostrophe
        // inside, and no period.
        Language::Hebrew => {
            mend = Some(mend::hebrew);
            numbers = Some((0.25, &numbers::HEBREW));
            (None, None, None)
        }
        // With a share of 0.25, a model cut 16% of the decimals in the Turkish
        // Wikipedia in two, and with 0.5 7%. With 10 of each abbreviation, it
        // cut the period off 22% of the ordinals before a capital letter, and
        // with 20 off 6% (issue #476).
        Language::Turkish => {
            numbers = Some((0.5, &numbers::TURKISH));
            (None, None, Some((20, abbreviations::TURKISH)))
        }
        // With half of the sentences again without diacritics, the Tagged Word
        // F1 on such text was 0.3 points lower than with all of them. With 60
        // of each kind of attached word, a segmentation model cut `Și-a` in as
        // few as 67% of its places in the Romanian Wikipedia, and with 200 in
        // 99%, whatever the seed. With 20 of each abbreviation, the models of
        // two seeds of seven cut the period of `sec. V` (5th century) in every
        // place there, and with 40 those of none (issue #466).
        Language::Romanian => {
            attached = Some((200, attached::romanian));
            diacritics = Some((1.0, diacritics::ROMANIAN));
            (None, None, Some((40, abbreviations::ROMANIAN)))
        }
        // The amounts of the abbreviations and of the typeset text made no
        // difference between 5 and 20, and between 0.25 and 0.75. With 60 of each
        // kind of word with a mark, models left 9% of the closing brackets
        // after a letter in the Dutch Wikipedia on the letter, with 200 4%, and
        // with 600 2% (issue #432).
        Language::Dutch => {
            attached = Some((600, attached::dutch));
            (None, Some((0.5, typeset::DUTCH)), Some((10, abbreviations::DUTCH)))
        }
        Language::Czech => {
            mend = Some(czech::restore);
            attached = Some((40, czech::additions));
            diacritics = Some((1.0, diacritics::CZECH));
            (None, Some((0.5, typeset::CZECH)), None)
        }
        // On held-out sentences, half as much or twice as much of one kind changed
        // the mean scores of ten POS models by 0.14 points at most. At the end of
        // a paragraph of the Italian Wikipedia, they kept the period of `ecc.`,
        // `a.C.` and the like in 86% of 173 places with 10 of each abbreviation,
        // and in 96% with 20 or 40. With 40 of the attached words, they cut 99
        // words per million that have no pronoun, and with 20 they cut 68 (issue
        // #446).
        Language::Italian => {
            numbers = Some((0.4, &numbers::ITALIAN));
            attached = Some((20, italian::additions));
            short_names = Some((300, &[Upos::PROPN]));
            (None, Some((0.6, typeset::ITALIAN)), Some((20, abbreviations::ITALIAN)))
        }
        // With 1,000 instead of 400 words of each kind with a hyphen, the
        // segmentation models cut no fewer words wrongly in the Polish Wikipedia
        // (issue #464).
        Language::Polish => {
            numbers = Some((0.4, &numbers::POLISH));
            attached = Some((4, polish::additions));
            diacritics = Some((1.0, diacritics::POLISH));
            (None, Some((0.1, typeset::POLISH)), None)
        }
        // With 100 sentences, models of nine orders of the corpus kept the last
        // word whole, and the means of their scores on held-out sentences did not
        // change by more than the noise (issue #591).
        Language::Japanese => {
            open_ends = Some((100, "。"));
            (None, None, None)
        }
        // Without them, segmentation models of nine orders of the corpus joined
        // `是` to a name before it, and cut a name with an initial right in 92% of
        // the places on average, with 100 in 96%, and with 200 in 98.5%, and in 95%
        // or more with every order (issue #594). In Cantonese sentences, POS models
        // of nine orders cut 0.6% of the words in Latin letters on average and up to
        // 1.3%, most of them after `呢`, which has none after it in the corpus; with
        // 200, up to 0.1%. The scores on held-out documents did not fall. Both
        // corpora tag words in Latin letters `X`.
        Language::Chinese | Language::Cantonese => {
            other_scripts = Some((200, Upos::X, None));
            (None, None, None)
        }
        // With 100 sentences, models of eight seeds kept nearly every word of other
        // scripts whole, and the means of their scores on held-out sentences did
        // not change by more than the noise (issue #591).
        Language::Thai | Language::ClassicalChinese => {
            other_scripts = Some((100, Upos::PROPN, None));
            (None, None, None)
        }
        Language::ClassicalTibetan => {
            other_scripts = Some((100, Upos::PROPN, Some('\u{0F0B}')));
            (None, None, None)
        }
        // Without them, segmentation models of nine orders of the corpus kept the last
        // period of `U.S.` and seven others in 84% of the places on average, and in as
        // few as 58%, and with 50 in 99.9%, and in 99% or more with every order. They cut
        // the period after `FIFA` and other names at the end of a line in all places, as
        // before, and the means of their scores on held-out sentences did not change by
        // more than the noise (issue #598).
        Language::Lao => {
            dotted = Some(50);
            (None, None, None)
        }
        _ => return None,
    };
    Some(Recipe {
        mend,
        punctuation,
        typeset,
        numbers,
        abbreviations,
        attached,
        short_names,
        diacritics,
        other_scripts,
        open_ends,
        dotted,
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
        - The text of the source: without the spaces around the hyphens (German, Indonesian), and \
        without the sentences that the treebank has cut in two (German); numbers and units for the \
        wildcards of the treebank (Czech).\n\
        - Ranges of numbers: three words each, as the treebank has most of them (Hebrew).\n\
        - Typeset text: apostrophes, quotation marks, dashes, percent signs and no-break spaces, \
        in some of the sentences (French, Spanish, Russian, German, Indonesian, Dutch, Czech, \
        Italian, Polish), and an apostrophe for the accent of a last letter (Italian).\n\
        - Numbers with decimals or with a mark before the thousands, and ranges, in place of some \
        of the integers (Hebrew, Turkish, Italian, Polish), times (Turkish, Italian, Polish), \
        fractions (Italian), percentages (Turkish) and dates (Turkish, Polish).\n\
        - Punctuation next to the words, in some of the sentences of a treebank that has spaces \
        around it (Vietnamese).\n\
        - Titles, initials and other abbreviations with a period, in sentences made from those of \
        the corpus (English, French, Spanish, Portuguese, Russian, German, Vietnamese, \
        Indonesian, Turkish, Romanian, Dutch, Italian).\n\
        - Words attached to others, and more that the treebank does not have, in sentences made from \
        those of the corpus: pronouns \
        and particles (Indonesian), the article of ordinals in digits, the pronoun that a \
        sentence starts with, the three periods or the unit at its end, and `e-mail`, which is one \
        word (Romanian); the period after a unit or a short name, and the comma after a capital letter \
        (Dutch); abbreviations, titles, initials, units, ranges, scores and words in quotation \
        marks (Czech); pronouns after a verb, words that look like a verb with a pronoun, \
        amounts, scores, compounds with a hyphen, and a Roman numeral or a letter at the end \
        (Italian); verbs with an ending and words that look like one, names and compounds with a \
        hyphen, units with a small digit, years of an era, words of other scripts and lines in \
        capital letters (Polish).\n\
        - Names of two or three letters at the end of a sentence, whose period would otherwise be taken \
        for that of an abbreviation (English, Spanish, Portuguese, German, Indonesian, Italian).\n\
        - The sentences again without diacritics, as they are often typed (Romanian, Czech, \
        Polish).\n\
        - Words of other scripts, in sentences made from those of the corpus (Chinese, Cantonese, \
        Thai, Classical Chinese, Classical Tibetan).\n\
        - Sentences without the full stop at their end, as titles and messages are (Japanese).\n\
        - Abbreviations with a period after each letter, as `U.S.`, in sentences made from those of \
        the corpus (Lao).\n\n\
        Without options, the amounts are those of the bundled models. The corpus must be separated \
        by tabs, as `litsea corpus convert` writes it."
)]
pub(super) struct AugmentArgs {
    /// Language of the corpus
    #[arg(short, long, value_parser = parse_language,
        help = format!("Language of the corpus: {}", languages(|_| true)))]
    language: Language,

    /// Do not mend the text: for text other than that of UD German-GSD and
    /// UD Indonesian-GSD, where a hyphen with spaces is a dash, and that of UD
    /// Czech-CAC, where `#` and `*` stand for numbers and units, and to keep
    /// the ranges of numbers as they are (German, Indonesian, Hebrew, Czech)
    #[arg(long)]
    no_mend: bool,

    /// Share of the sentences to rewrite as typeset text, in 0.0..=1.0
    /// [default: 0.5, 0.6 for Italian, and 0.1 for Polish]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    typeset: Option<f64>,

    /// Rewrite them all in this style, instead of each in a random one:
    /// curly, nbsp, nnbsp or tight for French; curly, angle or thin for
    /// Spanish; angle, nbsp, straight, curly or low for Russian; low, nbsp,
    /// angle, straight or swiss for German; percent for Indonesian; curly,
    /// single, low or comma for Dutch; low, nbsp, angle, single or curly for
    /// Czech; curly, angle or accents for Italian; nbsp for Polish
    #[arg(long)]
    style: Option<String>,

    /// Share of the integers to write in another form, such as with decimals or
    /// as a range, in 0.0..=1.0 (Hebrew, Turkish, Italian, Polish) [default:
    /// 0.25, 0.5 for Turkish, and 0.4 for Italian and Polish]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    numbers: Option<f64>,

    /// Share of the sentences to attach the punctuation in, in 0.0..=1.0
    /// [default: 0.25]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    punctuation: Option<f64>,

    /// Sentences to add for each abbreviation; as many more show the end of
    /// a sentence after a word like it, if the corpus has one
    /// [default: 10, 20 for Russian, German, Turkish and Italian, and 40
    /// for Romanian]
    #[arg(long, value_name = "N")]
    abbreviations: Option<u32>,

    /// Sentences to add for each kind of attached word, such as the `ku` of
    /// `rumahku` (Indonesian), the `-a` of `3-a` (Romanian), the period of
    /// `300 m.` (Dutch) and each abbreviation (Czech). For Italian, there are 99
    /// times as many in all, and a third as many for each word that only looks
    /// like a verb with a pronoun. For Polish, this is the number for each word
    /// that an ending is attached to (`żebyś`), half as many have each verb in
    /// the past tense with each ending, twice as many each noun that looks
    /// like one, 8 times as many each verb in the present tense that does, and
    /// 12 to 100 times as many a hyphen, a unit, an era, letters of another
    /// script or capital letters. The corpus must have tags [default: 60, 200 for Romanian, 600 for Dutch, 40 for Czech, 20
    /// for Italian, and 4 for Polish]
    #[arg(long, value_name = "N")]
    attached_words: Option<u32>,

    /// Sentences to add that end with a name of two or three letters (`World
    /// Cup.`) [default: 600, 300 for English and Italian, and 1200 for German]
    #[arg(long, value_name = "N")]
    short_names: Option<u32>,

    /// Share of the sentences to add again without their diacritics, in
    /// 0.0..=1.0 (Romanian, Czech, Polish) [default: 1]
    #[arg(long, value_name = "SHARE", value_parser = parse_fraction)]
    without_diacritics: Option<f64>,

    /// Sentences to add with a word of another script (Chinese, Cantonese, Thai,
    /// Classical Chinese, Classical Tibetan). The corpus must have tags [default:
    /// 100, and 200 for Chinese and Cantonese]
    #[arg(long, value_name = "N")]
    other_scripts: Option<u32>,

    /// Sentences to add without the full stop at their end (Japanese)
    /// [default: 100]
    #[arg(long, value_name = "N")]
    open_ends: Option<u32>,

    /// Sentences to add with an abbreviation that has a period after each letter
    /// (`U.S.`), in the place of one in capital letters (Lao) [default: 50]
    #[arg(long, value_name = "N")]
    dotted_abbreviations: Option<u32>,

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
    if args.numbers.is_some() && recipe.numbers.is_none() {
        return Err(only_for("numbers", languages(|r| r.numbers.is_some())).into());
    }
    if args.abbreviations.is_some() && recipe.abbreviations.is_none() {
        return Err(only_for("abbreviations", languages(|r| r.abbreviations.is_some())).into());
    }
    if (args.typeset.is_some() || args.style.is_some()) && recipe.typeset.is_none() {
        let option = if args.typeset.is_some() { "typeset" } else { "style" };
        return Err(only_for(option, languages(|r| r.typeset.is_some())).into());
    }
    if args.attached_words.is_some() && recipe.attached.is_none() {
        return Err(only_for("attached-words", languages(|r| r.attached.is_some())).into());
    }
    if args.short_names.is_some() && recipe.short_names.is_none() {
        return Err(only_for("short-names", languages(|r| r.short_names.is_some())).into());
    }
    if args.without_diacritics.is_some() && recipe.diacritics.is_none() {
        let languages = languages(|r| r.diacritics.is_some());
        return Err(only_for("without-diacritics", languages).into());
    }
    if args.other_scripts.is_some() && recipe.other_scripts.is_none() {
        return Err(only_for("other-scripts", languages(|r| r.other_scripts.is_some())).into());
    }
    if args.open_ends.is_some() && recipe.open_ends.is_none() {
        return Err(only_for("open-ends", languages(|r| r.open_ends.is_some())).into());
    }
    if args.dotted_abbreviations.is_some() && recipe.dotted.is_none() {
        return Err(only_for("dotted-abbreviations", languages(|r| r.dotted.is_some())).into());
    }
    let typeset = match recipe.typeset {
        Some((share, styles)) => {
            Some((args.typeset.unwrap_or(share), select(styles, args.style.as_deref())?))
        }
        None => None,
    };

    let corpus = if recipe.other_scripts.is_some() || recipe.open_ends.is_some() {
        read_unspaced(&args.corpus_file)?
    } else {
        read_spaced(&args.corpus_file)?
    };
    let mut lines = lines(&corpus);
    let num_sentences = lines.len();
    eprintln!("Sentences: {num_sentences}");
    if let Some(mend) = recipe.mend.filter(|_| !args.no_mend) {
        let mut random = Random::new(args.seed, "mend");
        lines = lines.into_iter().filter_map(|line| mend(line, &mut random)).collect();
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
    let mut added = Vec::new();
    let mut attached = Vec::new();
    let mut ends = Vec::new();
    if let Some((copies, abbreviations)) = recipe.abbreviations {
        let copies = args.abbreviations.unwrap_or(copies);
        if copies > 0 {
            added = abbreviations::additions(
                &lines,
                abbreviations,
                copies as usize,
                corpus.is_tagged(),
                &mut Random::new(args.seed, "abbreviations"),
            )
            .map_err(|message| cannot_add("abbreviations", &args.corpus_file, &message))?;
            eprintln!("Added: {}", added.len());
        }
    }
    if let Some((copies, additions)) = recipe.attached {
        let copies = args.attached_words.unwrap_or(copies);
        if copies > 0 {
            if !corpus.is_tagged() {
                return Err(cannot_add("attached words", &args.corpus_file, NO_TAGS).into());
            }
            let random = &mut Random::new(args.seed, "attached words");
            attached = additions(&lines, copies as usize, random)
                .map_err(|message| cannot_add("attached words", &args.corpus_file, &message))?;
            eprintln!("Added with attached words: {}", attached.len());
        }
    }
    if let Some((copies, tags)) = recipe.short_names {
        let copies = args.short_names.unwrap_or(copies);
        if copies > 0 {
            ends = short_names::additions(
                &lines,
                copies as usize,
                tags,
                recipe.abbreviations.map_or(&[], |(_, abbreviations)| abbreviations),
                corpus.is_tagged(),
                &mut Random::new(args.seed, "short names"),
            )
            .map_err(|message| cannot_add("short names", &args.corpus_file, &message))?;
            eprintln!("Added with short names: {}", ends.len());
        }
    }
    // After the abbreviations, which some of the integers follow, and before the
    // copies without diacritics, which have the new numbers too.
    if let Some((share, forms)) = recipe.numbers {
        let share = args.numbers.unwrap_or(share);
        let rewritten = rewrite(&mut lines, 1.0, args.seed, "numbers", |line, random| {
            numbers::vary(line, forms, share, random)
        });
        eprintln!("With other numbers: {rewritten}");
    }
    if let Some((share, letters)) = recipe.diacritics {
        let share = args.without_diacritics.unwrap_or(share);
        let mut random = Random::new(args.seed, "diacritics");
        let chosen = lines.iter().chain(&attached).filter(|_| random.chance(share));
        let copies: Vec<Line> =
            chosen.filter_map(|line| diacritics::strip(line, letters)).collect();
        eprintln!("Added without diacritics: {}", copies.len());
        added.extend(copies);
    }
    added.extend(attached);
    added.extend(ends);
    if let Some((copies, tag, mark)) = recipe.other_scripts {
        let copies = args.other_scripts.unwrap_or(copies);
        if copies > 0 {
            if !corpus.is_tagged() {
                return Err(cannot_add("other scripts", &args.corpus_file, NO_TAGS).into());
            }
            let random = &mut Random::new(args.seed, "other scripts");
            let new = other_scripts::additions(&lines, copies as usize, tag, mark, random)
                .map_err(|message| cannot_add("other scripts", &args.corpus_file, &message))?;
            eprintln!("Added with other scripts: {}", new.len());
            added.extend(new);
        }
    }
    if let Some((copies, stop)) = recipe.open_ends {
        let copies = args.open_ends.unwrap_or(copies);
        if copies > 0 {
            let random = &mut Random::new(args.seed, "open ends");
            let new = open_ends::additions(&lines, copies as usize, stop, random)
                .map_err(|message| cannot_add("open ends", &args.corpus_file, &message))?;
            eprintln!("Added with open ends: {}", new.len());
            added.extend(new);
        }
    }
    if let Some(copies) = recipe.dotted {
        let copies = args.dotted_abbreviations.unwrap_or(copies);
        if copies > 0 {
            let random = &mut Random::new(args.seed, "dotted abbreviations");
            let new = dotted::additions(&lines, copies as usize, random).map_err(|message| {
                cannot_add("dotted abbreviations", &args.corpus_file, &message)
            })?;
            eprintln!("Added with dotted abbreviations: {}", new.len());
            added.extend(new);
        }
    }
    if !added.is_empty() {
        lines = abbreviations::spread(lines, added, &mut Random::new(args.seed, "places"));
    }
    write(&args.output_file, &lines, CorpusFormat::Tsv)
}

/// What a corpus lacks that has no tags, for [`cannot_add`].
const NO_TAGS: &str = "it has no tags, which tell where they stand";

/// Returns the message for a corpus that lacks what the sentences to add are
/// made of.
///
/// # Arguments
/// * `what` - What the sentences are for. With a hyphen for its space it is the
///   name of the option.
/// * `corpus` - The corpus.
/// * `message` - What it lacks.
fn cannot_add(what: &str, corpus: &Path, message: &str) -> String {
    format!(
        "cannot add {what} to corpus {}: {message}; `--{} 0` adds none",
        corpus.display(),
        what.replace(' ', "-")
    )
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
