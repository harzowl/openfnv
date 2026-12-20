#![deny(unsafe_code)]

//! OpenFNV-specific repository checks and generated configuration reference.

use std::fs;
use std::path::{Path, PathBuf};

use repo_kit_checks::Config;

mod api;
mod boundaries;
mod commands;
mod config_doc;

/// Entry point for the xtask binary.
fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        None | Some("check") => check(),
        Some("config-doc") => config_doc::run(args.get(1).map(String::as_str)),
        Some(command) => {
            eprintln!("unknown command '{command}'");

            std::process::ExitCode::FAILURE
        }
    }
}

/// Runs the shared checks, OpenFNV API rules and generated-documentation check.
fn check() -> std::process::ExitCode {
    let mut failures = shared_failures();
    failures.extend(local_api_failures());
    failures.extend(commands::check(Path::new("."), &roots()));

    if let Err(error) = config_doc::check() {
        failures.push(error);
    }

    if failures.is_empty() {
        println!("xtask check: ok");

        return std::process::ExitCode::SUCCESS;
    }

    for failure in &failures {
        eprintln!("{failure}");
    }

    std::process::ExitCode::FAILURE
}

/// Runs the shared `repo-kit` Rust checks with OpenFNV roots and spellings.
fn shared_failures() -> Vec<String> {
    let generated_spellings = openfnv_settings::Settings::SECTIONS
        .iter()
        .flat_map(|section| section.fields)
        .flat_map(|field| field.values)
        .map(|value| value.name.to_string())
        .collect();

    let config = Config {
        roots: roots(),
        // TODO(#465): remove the repeated-value baseline after rollout cleanup.
        check_repeated_values: false,
        // TODO(#554): remove the data-defined/schema check baseline after cleanup.
        check_matches_guards: false,
        check_layout_tables: false,
        generated_spellings,
        scalability_exempt_prefixes: vec![
            PathBuf::from("crates/openfnv-test-support"),
            PathBuf::from("xtask"),
        ],
        ..Config::default()
    };

    repo_kit_checks::check(&config)
}

/// Returns the OpenFNV source roots scanned by xtask.
fn roots() -> Vec<PathBuf> {
    ["apps", "crates", "xtask"]
        .into_iter()
        .map(PathBuf::from)
        .collect()
}

/// Runs the OpenFNV-only public API role, color and unit checks.
fn local_api_failures() -> Vec<String> {
    let mut failures = Vec::new();

    for root in roots() {
        walk(&root, &mut failures);
    }

    failures
}

/// Walks one directory and collects API failures from every Rust source file.
fn walk(dir: &Path, failures: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) != Some("target") {
                walk(&path, failures);
            }
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            check_file(&path, failures);
        }
    }
}

/// Parses one file and appends its OpenFNV API failures.
fn check_file(path: &Path, failures: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let Ok(parsed) = syn::parse_file(&text) else {
        failures.push(format!("{}:1: could not parse Rust source", path.display()));

        return;
    };

    let test_support = is_test_support(path);

    for violation in api::failures(&parsed, test_support)
        .into_iter()
        .chain(boundaries::failures(&parsed, test_support))
    {
        failures.push(format!(
            "{}:{}: {}",
            path.display(),
            violation.line,
            violation.message
        ));
    }
}

/// Files under a `tests/` directory are test support and exempt from role checks.
fn is_test_support(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == "tests")
}

#[cfg(test)]
mod tests;
