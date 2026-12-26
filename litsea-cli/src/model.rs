//! The `model` command: what a model file holds, and pruning.

use std::error::Error;
use std::path::PathBuf;

use clap::{Args, Subcommand};

use litsea::{AdaBoost, ModelKind, TwoStageLearner, model_io};

use crate::output::{check_model_file, print_text, write_model_file};

/// Arguments for the model command.
#[derive(Debug, Args)]
#[command(about = "Show what a model file holds, or prune it")]
pub(crate) struct ModelArgs {
    #[command(subcommand)]
    command: ModelCommands,
}

/// Subcommands of the model command.
#[derive(Debug, Subcommand)]
enum ModelCommands {
    /// Show what a model file holds
    Info(InfoArgs),
    /// Keep only the features with the largest weights
    Prune(PruneArgs),
}

/// Arguments for the model info command.
#[derive(Debug, Args)]
struct InfoArgs {
    /// Model URI: a plain path, file:// path, or http(s):// URL
    #[arg(value_name = "MODEL")]
    model_uri: String,
}

/// Arguments for the model prune command.
#[derive(Debug, Args)]
#[command(
    about = "Keep only the features with the largest weights",
    long_about = "Keep only the features of a segmentation model with the largest weights.\n\n\
        Gives the same model as training with --prune. Score the pruned model with \
        `litsea evaluate`: the quality falls slowly at first, and then fast."
)]
struct PruneArgs {
    /// How many features to keep
    #[arg(short = 'n', long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    features: u32,

    /// Model URI: a plain path, file:// path, or http(s):// URL
    #[arg(value_name = "MODEL")]
    model_uri: String,

    /// Where to write the pruned model
    #[arg(value_name = "OUTPUT")]
    output_file: PathBuf,
}

/// A model of either kind.
enum LoadedModel {
    Segmentation(AdaBoost),
    Pos(TwoStageLearner),
}

/// Loads a model of either kind.
///
/// # Arguments
/// * `uri` - The path or URL of the model.
///
/// # Returns
/// The model.
///
/// # Errors
/// Returns an error if the model cannot be read or is malformed.
async fn load(uri: &str) -> Result<LoadedModel, Box<dyn Error>> {
    let bytes = model_io::read_model_bytes(uri).await?;
    let first_line = bytes.split(|&b| b == b'\n').next().unwrap_or_default();
    // A line that is not UTF-8 starts no two-stage model; the loader of the
    // other kind then says what is wrong.
    Ok(match ModelKind::detect(&String::from_utf8_lossy(first_line)) {
        ModelKind::TwoStage => {
            let mut model = TwoStageLearner::new();
            model.load_model_from_reader(bytes.as_slice())?;
            LoadedModel::Pos(model)
        }
        _ => {
            let mut model = AdaBoost::default();
            model.load_model_from_reader(bytes.as_slice())?;
            LoadedModel::Segmentation(model)
        }
    })
}

/// Runs a subcommand of the model command.
///
/// # Arguments
/// * `args` - The arguments for the model command [`ModelArgs`].
///
/// # Returns
/// Returns a Result indicating success or failure.
pub(crate) async fn model(args: ModelArgs) -> Result<(), Box<dyn Error>> {
    match args.command {
        ModelCommands::Info(args) => info(args).await,
        ModelCommands::Prune(args) => prune(args).await,
    }
}

/// Prints what a model holds to standard output.
async fn info(args: InfoArgs) -> Result<(), Box<dyn Error>> {
    let yes_no = |yes| if yes { "yes" } else { "no" };
    let lines = match load(&args.model_uri).await? {
        LoadedModel::Segmentation(model) => vec![
            "Kind: segmentation".to_string(),
            format!("Features: {}", model.num_features()),
            format!("Tag-free: {}", yes_no(model.is_tag_free())),
            format!("Bias: {}", model.bias()),
        ],
        LoadedModel::Pos(model) => vec![
            "Kind: pos".to_string(),
            format!("Stage 1 features: {}", model.stage1().num_features()),
            format!("Stage 2 features: {}", model.stage2().num_features()),
            format!("Tags: {}", model.stage2().classes().join(" ")),
            format!("Lexicon entries: {}", model.lexicon_len()),
            format!("Dominance: {}", model.dominance()),
        ],
    };
    print_text(&(lines.join("\n") + "\n"))?;
    Ok(())
}

/// Prunes a segmentation model.
async fn prune(args: PruneArgs) -> Result<(), Box<dyn Error>> {
    check_model_file(&args.output_file)?;
    let LoadedModel::Segmentation(model) = load(&args.model_uri).await? else {
        return Err(format!(
            "{} is a POS model; only a segmentation model can be pruned",
            args.model_uri
        )
        .into());
    };
    let pruned = model.pruned(args.features as usize);
    let mut text = Vec::new();
    pruned.save_model_to_writer(&mut text)?;
    write_model_file(&args.output_file, &text)?;
    eprintln!("Features: {} of {}", pruned.num_features(), model.num_features());
    Ok(())
}
