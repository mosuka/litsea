//! The `model` command: what a model file holds, and pruning.

use std::error::Error;
use std::path::PathBuf;

use clap::{Args, Subcommand};

use litsea::{Model, ModelKind, Upos};

use crate::output::print_text;

/// Arguments for the model command.
#[derive(Debug, Args)]
#[command(about = "Show what a model file holds, or prune it")]
pub(crate) struct ModelArgs {
    #[command(subcommand)]
    command: ModelCommands,
}

/// Subcommands of the model command.
//
// The arguments of each have its help. A doc comment here would replace it.
#[derive(Debug, Subcommand)]
enum ModelCommands {
    Info(InfoArgs),
    Prune(PruneArgs),
}

/// Arguments for the model info command.
#[derive(Debug, Args)]
#[command(about = "Show what a model file holds")]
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
        This needs no corpus. `litsea train --prune` keeps the same features, but trains again \
        with these alone, and the model can then be much smaller at the same quality. Score the \
        pruned model with `litsea evaluate`."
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
    let model = Model::load(&args.model_uri).await?;
    let mut lines =
        vec![format!("Language: {}", model.language()), format!("Kind: {}", model.kind())];
    match model.kind() {
        ModelKind::Segmentation => {
            lines.extend([
                format!("Features: {}", model.num_features()),
                format!("Tag-free: {}", yes_no(model.is_tag_free())),
                format!("Bias: {}", model.bias()),
            ]);
            // Only a language whose features look words up has them (issue #442).
            if model.num_known_words() > 0 {
                lines.push(format!("Known words: {}", model.num_known_words()));
            }
        }
        ModelKind::Pos => {
            let tags: Vec<String> = model.tags().iter().map(Upos::to_string).collect();
            lines.extend([
                format!("Stage 1 features: {}", model.num_features()),
                format!("Stage 2 features: {}", model.num_tagger_features()),
                format!("Tags: {}", tags.join(" ")),
                format!("Lexicon entries: {}", model.num_words()),
            ]);
            lines.extend(model.dominance().map(|dominance| format!("Dominance: {dominance}")));
        }
    }
    print_text(&(lines.join("\n") + "\n"))?;
    Ok(())
}

/// Prunes a segmentation model.
async fn prune(args: PruneArgs) -> Result<(), Box<dyn Error>> {
    Model::check_destination(&args.output_file)?;
    let model = Model::load(&args.model_uri).await?;
    let pruned = model.pruned(args.features as usize)?;
    pruned.save(&args.output_file)?;
    eprintln!("Features: {} of {}", pruned.num_features(), model.num_features());
    Ok(())
}
