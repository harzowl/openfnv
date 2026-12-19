//! Canonical command-definition checks.

mod parse;
mod scan;
mod table;

use std::path::{Path, PathBuf};

/// Relative path of the retail command metadata table.
pub(super) const COMMAND_TABLE: &str = "crates/openfnv-obscript/data/commands.tsv";

/// First gameplay function opcode in the retail script command space.
pub(super) const FIRST_FUNCTION: u16 = 4096;

/// One command definition found in production Rust source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Definition {
    /// Canonical command name.
    pub(crate) name: String,

    /// Retail table scope: `console` or `script`.
    pub(crate) scope: &'static str,

    /// Expected retail opcode.
    pub(crate) opcode: u16,

    /// Whether the definition explicitly requires an owning reference.
    pub(crate) owner: bool,

    /// Whether the definition is declared as not implemented yet.
    pub(crate) unimplemented: bool,

    /// Source path relative to the workspace root.
    pub(crate) path: String,

    /// Source line of the command attribute.
    pub(crate) line: usize,
}

/// One source scan result across a directory tree.
#[derive(Debug, Default)]
pub(crate) struct Scan {
    /// Declarative command definitions found in production source.
    pub(crate) definitions: Vec<Definition>,

    /// Parallel registration or definition-path failures.
    pub(crate) failures: Vec<String>,
}

/// Scans one source file and accumulates definitions and parallel-path failures.
#[cfg(test)]
pub(crate) fn scan_file(path: &str, source: &str, scan: &mut Scan) {
    scan::scan_file(path, source, scan);
}

/// Walks the repository roots and collects every production command definition.
pub(crate) fn scan_tree(root: &Path, roots: &[PathBuf]) -> Scan {
    scan::scan_tree(root, roots)
}

/// Verifies definitions against the retail table and rejects duplicates.
pub(crate) fn check_against_table(definitions: &[Definition], table_text: &str) -> Vec<String> {
    table::check_against_table(definitions, table_text)
}

/// Runs all repository-level command definition checks.
pub(crate) fn check(root: &Path, roots: &[PathBuf]) -> Vec<String> {
    let mut scan = scan_tree(root, roots);
    let table_text = match std::fs::read_to_string(root.join(COMMAND_TABLE)) {
        Ok(text) => text,
        Err(error) => {
            scan.failures
                .push(format!("{COMMAND_TABLE}: cannot read ({error})"));

            return scan.failures;
        }
    };

    scan.failures
        .extend(check_against_table(&scan.definitions, &table_text));
    scan.failures.sort();
    scan.failures.dedup();

    scan.failures
}
