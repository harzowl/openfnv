use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Command-line arguments.
#[derive(Debug, Parser)]
#[command(
    name = "OpenFNV",
    bin_name = "OpenFNV",
    version,
    about = "Run Fallout: New Vegas from your own game data"
)]
pub struct Cli {
    /// OpenFNV data directory for logs, traces, and screenshots.
    #[arg(long, global = true, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// Fallout: New Vegas game data directory.
    #[arg(long, global = true, value_name = "DIR")]
    pub game_data_dir: Option<PathBuf>,

    /// OpenFNV settings file.
    #[arg(long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Write a Trace Event Format report under the data directory.
    #[arg(long, global = true)]
    pub trace: bool,

    /// Run a scripted camera route from a JSON file, then exit.
    #[arg(long, global = true, value_name = "FILE")]
    pub bench_route: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

/// A top-level command.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check the resolved data and game-data directories without starting the engine.
    Doctor {
        /// Include settings, archive and language details.
        #[arg(long)]
        full: bool,
    },

    /// Inspect or check OpenFNV settings.
    Settings {
        /// Settings subcommand.
        #[command(subcommand)]
        command: SettingsCommand,
    },

    /// Audit retail plugins, archives, records and settings sources.
    DataAudit,

    /// Inspect decoded game assets.
    Asset {
        /// Asset subcommand.
        #[command(subcommand)]
        command: AssetCommand,
    },

    /// Inspect or clear the generated terrain LOD cache.
    Cache {
        /// Cache subcommand.
        #[command(subcommand)]
        command: CacheCommand,
    },

    /// Start the engine.
    Run,
}

/// Settings subcommands.
#[derive(Debug, Subcommand)]
pub enum SettingsCommand {
    /// Print the resolved settings and unknown-key warnings.
    Check,
}

/// Cache subcommands.
#[derive(Debug, Subcommand)]
pub enum CacheCommand {
    /// Report the generated terrain cache size.
    Size,

    /// Delete the generated terrain cache.
    Clear,
}

/// Asset subcommands.
#[derive(Debug, Subcommand)]
pub enum AssetCommand {
    /// Decode a sampled NIF, DDS and collision set.
    Inspect {
        /// Use the built-in sample selection.
        #[arg(long)]
        sample: bool,
    },
}
