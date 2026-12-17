//! Write or check the generated configuration reference.

use std::path::{Path, PathBuf};

use openfnv_settings::Settings;

/// Runs the `config-doc` command.
pub(crate) fn run(mode: Option<&str>) -> std::process::ExitCode {
    let result = match mode {
        None => write(),
        Some("--check") => check(),
        Some(mode) => Err(format!("unknown config-doc option '{mode}'")),
    };

    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");

            std::process::ExitCode::FAILURE
        }
    }
}

/// Writes the generated reference.
fn write() -> Result<(), String> {
    let path = path();
    std::fs::write(&path, Settings::markdown())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    println!("wrote {}", path.display());

    Ok(())
}

/// Fails when the generated reference differs from the schema.
pub(crate) fn check() -> Result<(), String> {
    let path = path();
    let expected = Settings::markdown();
    let found = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    if found == expected {
        return Ok(());
    }

    Err(format!(
        "{} is stale; run: cargo run -p xtask -- config-doc",
        path.display()
    ))
}

/// Returns the generated reference path.
fn path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .join("docs/configuration.md")
}
