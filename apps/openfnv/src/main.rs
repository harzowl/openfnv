#![deny(unsafe_code)]

//! Command-line entry point for the game.

mod bootstrap;
mod cli;
mod commands;
mod config;
mod input;
mod logging;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match try_main() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("openfnv: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn try_main() -> anyhow::Result<ExitCode> {
    logging::install_panic_hook();

    let cli = cli::Cli::parse();
    let _guard = logging::init()?;

    match cli.command.unwrap_or(cli::Command::Run) {
        cli::Command::Doctor => commands::doctor(cli.data_dir),
        cli::Command::Run => commands::run(cli.data_dir),
    }
}
