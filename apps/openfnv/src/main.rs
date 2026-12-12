#![deny(unsafe_code)]

//! Command-line entry point for the game.

mod archive;
mod bench;
mod bootstrap;
mod cli;
mod commands;
mod config;
mod gpu;
mod input;
mod language;
mod logging;
mod output;
mod save;
mod settings;
mod startup;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match try_main() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("OpenFNV: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn try_main() -> anyhow::Result<ExitCode> {
    logging::install_panic_hook();

    let cli = cli::Cli::parse();
    let command = cli.command.unwrap_or(cli::Command::Run);
    let config = config::resolve(cli.data_dir, cli.game_data_dir, cli.config)?;
    let trace = cli.trace && matches!(&command, cli::Command::Run);
    let quiet = !matches!(&command, cli::Command::Run);
    let _guards = logging::init(&config.data_dir, trace, quiet)?;

    match command {
        cli::Command::Doctor { full } => commands::doctor(config, full),
        cli::Command::Settings { command } => commands::settings(config, command),
        cli::Command::DataAudit => commands::data_audit(config),
        cli::Command::Asset { command } => commands::asset(config, command),
        cli::Command::Cache { command } => commands::cache(config, command),
        cli::Command::Run => commands::run(config, cli.bench_route),
    }
}
