//! Command-line interface for litsea.
//!
//! - `train` trains a model from a corpus;
//! - `segment` segments sentences from standard input with a model;
//! - `evaluate` measures a model against a gold corpus;
//! - `model` shows what a model file holds, and prunes it.

mod evaluate;
mod input;
mod model;
mod output;
mod segment;
mod train;

use std::error::Error;

use clap::{Parser, Subcommand};

use litsea::version;

/// Subcommands for litsea CLI.
#[derive(Debug, Subcommand)]
enum Commands {
    /// Train a model from a corpus
    Train(train::TrainArgs),
    /// Segment a sentence
    Segment(segment::SegmentArgs),
    /// Evaluate a model against a held-out gold corpus
    Evaluate(evaluate::EvaluateArgs),
    /// Show what a model file holds, or prune it
    Model(model::ModelArgs),
}

/// Arguments for the litsea command.
#[derive(Debug, Parser)]
#[command(
    name = "litsea",
    author,
    about = "A morphological analysis command line interface",
    version = version(),
    propagate_version = true,
)]
struct CommandArgs {
    #[command(subcommand)]
    command: Commands,
}

/// Parses the command-line arguments and dispatches to the selected
/// subcommand.
///
/// # Returns
/// Returns a Result carrying the outcome of the executed subcommand.
async fn run() -> Result<(), Box<dyn Error>> {
    let args = CommandArgs::parse();

    match args.command {
        Commands::Train(args) => train::train(args).await,
        Commands::Segment(args) => segment::segment(args).await,
        Commands::Evaluate(args) => evaluate::evaluate(args).await,
        Commands::Model(args) => model::model(args).await,
    }
}

/// Entry point: runs the CLI and exits with status 1 after printing the
/// error message if a subcommand fails.
#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
