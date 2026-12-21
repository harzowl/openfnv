//! Canonical command-definition checks.

mod parse;
mod scan;
mod validate;

use std::path::{Path, PathBuf};

/// First gameplay function opcode in the retail script command space.
pub(super) const FIRST_FUNCTION: u16 = 4096;

/// One fallback parameter descriptor recovered from source attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParameterDescriptor {
    /// Retail parameter type code.
    pub(crate) code: u16,

    /// Whether callers can leave this argument out.
    pub(crate) may_omit: bool,

    /// Caption shown for the argument.
    pub(crate) caption: String,
}

/// Identity and registration fields parsed from one command declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandSpecification {
    /// Canonical command identifier.
    pub(crate) name: String,

    /// Command scope: `console`, `script` or `parser`.
    pub(crate) scope: &'static str,

    /// Retail opcode value.
    pub(crate) opcode: u16,

    /// Short alias accepted by the console.
    pub(crate) alias: String,

    /// Help text shown for the command.
    pub(crate) description: String,

    /// Public documentation URL.
    pub(crate) documentation: String,
}

/// Lifecycle, ownership and fallback metadata collected from one declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CommandLifecycle {
    /// Blocking subsystem identifier when classification is `blocked`.
    pub(crate) blocker: Option<String>,

    /// Semicolon-separated owning and test file paths.
    pub(crate) audit: String,

    /// Whether callers must attach an owning reference.
    pub(crate) owner: bool,

    /// Whether the declaration is intentionally non-runnable.
    pub(crate) unimplemented: bool,

    /// Whether the declaration is classified as unused rather than blocked.
    pub(crate) unused: bool,

    /// Fallback descriptors used for non-runnable declarations.
    pub(crate) parameters: Vec<ParameterDescriptor>,

    /// Whether a fallback `parameters` attribute was present.
    pub(crate) has_parameters: bool,
}

/// Resolved classification label for one command declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CommandStatus {
    /// Classification: `implemented`, `blocked`, `unused` or `parser`.
    pub(crate) label: &'static str,
}

impl CommandStatus {
    /// Returns the classification label used by validation and tests.
    pub(crate) const fn as_str(&self) -> &'static str {
        self.label
    }
}

/// Lifecycle classification and fallback metadata for one command declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandClassification {
    /// Classification: `implemented`, `blocked`, `unused` or `parser`.
    pub(crate) status: CommandStatus,

    /// Ownership, blocking and fallback metadata collected with the declaration.
    pub(crate) lifecycle: CommandLifecycle,
}

/// Parsed command metadata shared by attribute parsing and scanned definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandMetadata {
    /// Canonical identity and registration fields.
    pub(crate) specification: CommandSpecification,

    /// Lifecycle classification and fallback metadata.
    pub(crate) classification: CommandClassification,
}

/// Relative source file and line that declare one command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceLocation {
    /// Relative path of the declaring source file.
    pub(crate) path: String,

    /// Source line where the declaration attribute starts.
    pub(crate) line: usize,
}

impl SourceLocation {
    /// Records one declaration path and source line.
    pub(crate) fn new(path: String, line: usize) -> Self {
        Self { path, line }
    }
}

/// One parsed command declaration located in repository source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Definition {
    /// Metadata parsed from the command declaration.
    pub(crate) metadata: CommandMetadata,

    /// Source file and line containing the declaration.
    pub(crate) location: SourceLocation,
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

/// Validates declarations internally for duplicates and consistency.
pub(crate) fn validate_definitions(definitions: &[Definition]) -> Vec<String> {
    validate::validate_definitions(definitions)
}

/// Runs all repository-level command definition checks.
pub(crate) fn check(root: &Path, roots: &[PathBuf]) -> Vec<String> {
    let mut scan = Scan::tree(root, roots);

    scan.failures
        .extend(validate_definitions(&scan.definitions));
    scan.failures
        .extend(validate::check_audit_paths(root, &scan.definitions));
    scan.failures.sort();
    scan.failures.dedup();

    scan.failures
}
