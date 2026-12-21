//! Rust source scanning for command definitions and parallel paths.

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use syn::Item;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::Scan;
use super::parse::{CommandAttribute, has_obscript_derive, has_test_attribute, item_attrs};

/// One local definition record used for unimplemented-impl validation.
struct LocalDefinition {
    /// Struct type that owns the definition.
    type_name: String,

    /// Canonical command name.
    name: String,

    /// Source line of the command attribute.
    line: usize,

    /// Whether the command is declared as not implemented.
    unimplemented: bool,
}

/// Relative source path of one scanned Rust file.
struct ScannedFile {
    /// Relative path of the scanned file.
    path: String,
}

impl ScannedFile {
    /// Wraps the relative source path being scanned.
    fn new(path: String) -> Self {
        Self { path }
    }

    /// Returns the relative path used in scan failures.
    fn path(&self) -> &str {
        &self.path
    }

    /// Formats one failure anchored at the given source line.
    fn failure(&self, line: usize, message: impl fmt::Display) -> String {
        format!("{}:{line}: {message}", self.path)
    }
}

/// Per-file AST visitor.
struct FileVisitor<'a> {
    /// Relative path of the scanned file.
    file: ScannedFile,

    /// Shared scan result.
    scan: &'a mut Scan,

    /// Runnable command implementations found in this file.
    runnable_impls: HashSet<String>,

    /// Definitions with their local struct names for impl validation.
    local_definitions: Vec<LocalDefinition>,
}

/// Scans one source file and accumulates definitions and parallel-path failures.
pub(super) fn scan_file(path: &str, source: &str, scan: &mut Scan) {
    let Ok(file) = syn::parse_file(source) else {
        scan.failures
            .push(format!("{path}:1: could not parse Rust source"));

        return;
    };

    if is_test_support(path) {
        return;
    }

    let mut visitor = FileVisitor {
        file: ScannedFile::new(path.to_string()),
        scan,
        runnable_impls: HashSet::new(),
        local_definitions: Vec::new(),
    };

    visitor.visit_file(&file);
    visitor.check_unimplemented_impls();
}

/// Returns whether one path belongs to test support.
fn is_test_support(path: &str) -> bool {
    path.split('/').any(|part| part == "tests")
        || path.ends_with("_test.rs")
        || path.ends_with("_tests.rs")
}

impl FileVisitor<'_> {
    /// Rejects a runnable trait implementation for an unimplemented definition.
    fn check_unimplemented_impls(&mut self) {
        for definition in &self.local_definitions {
            if definition.unimplemented && self.runnable_impls.contains(&definition.type_name) {
                self.scan.failures.push(self.file.failure(
                    definition.line,
                    format!(
                        "unimplemented command {} has a runnable ExecuteCommand implementation",
                        definition.name
                    ),
                ));
            }
        }
    }

    /// Returns whether a path is the forbidden parallel handler registration type.
    fn is_handler_registration(path: &syn::Path) -> bool {
        path.segments
            .iter()
            .any(|segment| segment.ident == "HandlerRegistration")
    }

    /// Records a parallel handler registration path failure.
    fn handler_failure(&mut self, line: usize) {
        self.scan.failures.push(self.file.failure(
            line,
            "parallel HandlerRegistration path is forbidden; define the command through #[derive(ObscriptCommand)]",
        ));
    }

    /// Records a forbidden macro call when its path matches a parallel path.
    fn check_macro(&mut self, mac: &syn::Macro) {
        let segments: Vec<String> = mac
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        let line = mac.span().start().line;

        if segments.last().is_some_and(|name| name == "handler") {
            self.scan.failures.push(self.file.failure(
                line,
                "parallel command handler macro is forbidden; define the command through #[derive(ObscriptCommand)]",
            ));
        }

        if segments.len() >= 2
            && segments[segments.len() - 2] == "inventory"
            && segments.last().is_some_and(|name| name == "submit")
        {
            self.scan.failures.push(self.file.failure(
                line,
                "direct inventory registration is forbidden; let the command definition macro register the command",
            ));
        }
    }

    /// Collects one command definition from a derive struct.
    fn visit_definition(&mut self, structure: &syn::ItemStruct) {
        let Some(command_attr) = structure
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("command"))
        else {
            self.scan.failures.push(self.file.failure(
                structure.span().start().line,
                format!(
                    "command struct {} has no #[command(...)] attribute",
                    structure.ident
                ),
            ));

            return;
        };

        let parsed = match CommandAttribute::parse(&structure.attrs) {
            Ok(parsed) => parsed,
            Err(message) => {
                self.scan
                    .failures
                    .push(self.file.failure(command_attr.span().start().line, message));

                return;
            }
        };
        let line = command_attr.span().start().line;
        let definition = parsed.into_definition(self.file.path().to_owned(), line);

        self.local_definitions.push(LocalDefinition {
            type_name: structure.ident.to_string(),
            name: definition.metadata.specification.name.clone(),
            line,
            unimplemented: definition.metadata.classification.lifecycle.unimplemented,
        });
        self.scan.definitions.push(definition);
    }

    /// Records one runnable command implementation trait owner.
    fn record_impl(&mut self, implementation: &syn::ItemImpl) {
        let Some((path, _)) = &implementation.trait_ else {
            return;
        };
        let Some(segment) = path.segments.last() else {
            return;
        };

        if matches!(
            segment.ident.to_string().as_str(),
            "ExecuteCommand" | "ExecuteConsoleCommand"
        ) && let Some(name) = crate::boundaries::self_type_name(&implementation.self_ty)
        {
            self.runnable_impls.insert(name);
        }
    }
}

impl<'ast> Visit<'ast> for FileVisitor<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if has_test_attribute(item_attrs(item)) {
            return;
        }

        syn::visit::visit_item(self, item);
    }

    fn visit_item_struct(&mut self, structure: &'ast syn::ItemStruct) {
        if has_obscript_derive(&structure.attrs) {
            self.visit_definition(structure);
        }

        syn::visit::visit_item_struct(self, structure);
    }

    fn visit_item_impl(&mut self, implementation: &'ast syn::ItemImpl) {
        self.record_impl(implementation);
        syn::visit::visit_item_impl(self, implementation);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if Self::is_handler_registration(path) {
            self.handler_failure(path.span().start().line);
        }

        syn::visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.check_macro(mac);
        syn::visit::visit_macro(self, mac);
    }
}

impl Scan {
    /// Walks the repository roots and collects every production command definition.
    pub(super) fn tree(root: &Path, roots: &[PathBuf]) -> Self {
        let mut scan = Self::default();

        for relative_root in roots {
            walk(root, relative_root, &mut scan);
        }

        scan
    }
}

/// Walks one root directory collecting source scans.
fn walk(root: &Path, relative: &Path, scan: &mut Scan) {
    let dir = root.join(relative);
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let relative_path = path.strip_prefix(root).unwrap_or(&path);
        let display = relative_path.to_string_lossy().replace('\\', "/");

        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) != Some("target")
                && !display.split('/').any(|part| part == "tests")
            {
                walk(root, relative_path, scan);
            }
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs")
            && let Ok(source) = fs::read_to_string(&path)
        {
            scan_file(&display, &source, scan);
        }
    }
}
