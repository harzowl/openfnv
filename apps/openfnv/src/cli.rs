use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Command-line arguments.
#[derive(Debug, Parser)]
#[command(version, about = "Run Fallout: New Vegas from your own game data")]
pub struct Cli {
    /// Game data directory. Overrides OPENFNV_DATA_DIR and openfnv.toml.
    #[arg(long, global = true, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

/// A top-level command.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check the resolved data directory without starting the engine.
    Doctor,

    /// Start the engine.
    Run,
}
