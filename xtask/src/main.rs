#![deny(unsafe_code)]

//! OpenFNV-specific repository checks and generated configuration reference.

use std::fs;
use std::path::{Path, PathBuf};

use repo_kit_checks::Config;
use repo_kit_checks::xtask::{Project, run};

mod api;
mod boundaries;
mod commands;
mod config_doc;

/// Entry point for the xtask binary.
fn main() -> std::process::ExitCode {
    run(OpenfnvProject)
}

/// OpenFNV-specific configuration, checks and generated-reference commands.
struct OpenfnvProject;

impl Project for OpenfnvProject {
    fn configure(&self, config: &mut Config) {
        let mut generated_spellings: Vec<String> = openfnv_settings::Settings::SECTIONS
            .iter()
            .flat_map(|section| section.fields)
            .flat_map(|field| field.documentation.values)
            .map(|value| value.name.to_string())
            .collect();
        generated_spellings.extend(
            openfnv_formats_nif::BlockKind::NAMES
                .iter()
                .map(|name| (*name).to_string()),
        );

        config.generated_spellings = generated_spellings;
    }

    fn check(&self, root: &Path) -> Vec<String> {
        let mut failures = local_api_failures();
        failures.extend(commands::check(root, &roots()));

        if let Err(error) = config_doc::check() {
            failures.push(error);
        }

        failures
    }

    fn command(&mut self, name: &str, args: &[String]) -> Option<Result<(), String>> {
        match name {
            "config-doc" => Some(config_doc::run(args.first().map(String::as_str))),
            _ => None,
        }
    }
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

    let api_violations = api::ApiVisitor::collect(&parsed, test_support).into_violations();
    let boundary_violations =
        boundaries::BoundaryVisitor::collect(&parsed, test_support).into_violations();

    for violation in api_violations.into_iter().chain(boundary_violations) {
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
