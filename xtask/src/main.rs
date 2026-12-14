#![deny(unsafe_code)]

//! Repository checks for source size, nesting, duplication, spacing, safety and
//! generated docs.

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::spanned::Spanned;

mod config_doc;
mod docs;
mod shadows;
mod spacing;

/// Maximum non-blank lines in one source file.
const MAX_FILE_LINES: usize = 400;

/// Maximum lines in one function.
const MAX_FUNCTION_LINES: usize = 60;

/// Maximum brace nesting inside one function.
const MAX_NESTING: usize = 4;

/// Token window treated as a duplicate.
const DUPLICATE_RUN: usize = 40;

/// Identifier tokens a duplicate window must contain.
const MIN_IDENTIFIERS: usize = 8;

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

/// Runs the source and generated-documentation checks.
fn check() -> std::process::ExitCode {
    let mut check = Check {
        shadows: shadows::Scanner::new(),
        ..Check::default()
    };

    for root in ["apps", "crates", "xtask"] {
        check.walk(Path::new(root));
    }

    let shadows = std::mem::take(&mut check.shadows);

    for failure in shadows.finish() {
        check.fail(&failure.path, failure.line, failure.message);
    }

    if !check.failures.is_empty() {
        for failure in &check.failures {
            eprintln!("{failure}");
        }

        return std::process::ExitCode::FAILURE;
    }

    if let Err(error) = config_doc::check() {
        eprintln!("{error}");
        return std::process::ExitCode::FAILURE;
    }

    println!("xtask check: ok");
    std::process::ExitCode::SUCCESS
}

/// Accumulated failures and duplicate windows for one repository scan.
#[derive(Default)]
struct Check {
    /// Formatted `path:line: message` entries.
    failures: Vec<String>,

    /// Token windows seen so far, keyed by their hash.
    windows: HashMap<u64, Vec<Window>>,

    /// Hashes of duplicate runs already reported.
    reported: HashSet<u64>,

    /// Shadow mapping tables and generated-value branches.
    shadows: shadows::Scanner,
}

/// One token window recorded for duplicate detection.
struct Window {
    /// File that contains the window.
    path: PathBuf,

    /// Line where the window starts.
    line: usize,

    /// Flattened token text.
    tokens: Vec<String>,
}

/// One flattened token with its source line.
struct FlatToken {
    /// Flattened spelling used when hashing duplicate token windows.
    text: String,

    /// Line where the token starts.
    line: usize,

    /// Whether the token is an identifier.
    ident: bool,
}

impl Check {
    /// Walks a directory and checks every Rust source file under it.
    fn walk(&mut self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                if path.file_name().and_then(|name| name.to_str()) != Some("target") {
                    self.walk(&path);
                }
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                self.file(&path);
            }
        }
    }

    /// Runs every per-file check: size, safety, docs, spacing, shapes and duplicates.
    fn file(&mut self, path: &Path) {
        let Ok(text) = fs::read_to_string(path) else {
            return;
        };

        let lines = text.lines().filter(|line| !line.trim().is_empty()).count();

        if lines > MAX_FILE_LINES {
            self.fail(
                path,
                1,
                format!("{lines} non-blank lines, limit {MAX_FILE_LINES}"),
            );
        }

        if is_crate_root(path) && !text.contains("#![deny(unsafe_code)]") {
            self.fail(path, 1, "crate root is missing #![deny(unsafe_code)]");
        }

        if contains_clippy_suppression(&text) {
            self.fail(
                path,
                1,
                "clippy allows and expects are forbidden; fix the code",
            );
        }

        let Ok(parsed) = syn::parse_file(&text) else {
            self.fail(path, 1, "could not parse Rust source");
            return;
        };

        if contains_unsafe(parsed.to_token_stream()) {
            self.unsafe_justified(path, &text);
        }

        if !is_test_support(path) {
            for (line, message) in docs::failures(&parsed) {
                self.fail(path, line, message);
            }
        }

        self.block_spacing(path, &parsed);
        self.items(path, &parsed.items);
        self.duplicates(path, &text);

        if !is_test_support(path) {
            self.shadows.file(path, &parsed);
        }

        for (line, message) in spacing::failures(&text) {
            self.fail(path, line, message);
        }
    }

    /// Requires blank lines around a statement-level `match` block.
    fn block_spacing(&mut self, path: &Path, file: &syn::File) {
        for (line, message) in spacing::statement_failures(file) {
            self.fail(path, line, message);
        }
    }

    /// Requires a justification for every file that uses `unsafe`.
    fn unsafe_justified(&mut self, path: &Path, text: &str) {
        if !text.contains("#[allow(unsafe_code)]") {
            self.fail(path, 1, "unsafe needs #[allow(unsafe_code)] on the item");
        }

        if !text.contains("// SAFETY:") {
            self.fail(path, 1, "unsafe needs a // SAFETY: comment");
        }
    }

    /// Checks the shape rules for the items in one module.
    fn items(&mut self, path: &Path, items: &[syn::Item]) {
        for item in items {
            match item {
                syn::Item::Fn(function) => self.function(path, function),
                syn::Item::Mod(module) => {
                    if let Some((_, items)) = &module.content {
                        self.items(path, items);
                    }
                }
                syn::Item::Struct(item) => self.struct_fields(path, item),
                syn::Item::Enum(item) => self.enum_fields(path, item),
                _ => {}
            }
        }
    }

    /// Checks function length and brace nesting.
    fn function(&mut self, path: &Path, function: &syn::ItemFn) {
        let span = function.span();
        let line = span.start().line;
        let lines = span.end().line.saturating_sub(line) + 1;

        if lines > MAX_FUNCTION_LINES {
            self.fail(
                path,
                line,
                format!("function {} is {lines} lines", function.sig.ident),
            );
        }

        let nesting = max_brace_depth(function.to_token_stream());

        if nesting > MAX_NESTING {
            self.fail(
                path,
                line,
                format!("function {} nests {nesting} braces", function.sig.ident),
            );
        }
    }

    /// Rejects unnamed struct fields.
    fn struct_fields(&mut self, path: &Path, item: &syn::ItemStruct) {
        if matches!(&item.fields, syn::Fields::Unnamed(_)) {
            self.fail(
                path,
                item.span().start().line,
                format!("{} has unnamed fields", item.ident),
            );
        }
    }

    /// Rejects unnamed enum variant fields.
    fn enum_fields(&mut self, path: &Path, item: &syn::ItemEnum) {
        for variant in &item.variants {
            if matches!(&variant.fields, syn::Fields::Unnamed(_)) {
                self.fail(
                    path,
                    variant.span().start().line,
                    format!("{} has unnamed fields", variant.ident),
                );
            }
        }
    }

    /// Reports repeated token windows inside and across files.
    fn duplicates(&mut self, path: &Path, text: &str) {
        let Ok(stream) = text.parse::<TokenStream>() else {
            return;
        };

        let mut tokens = Vec::new();
        flatten(stream, &mut tokens);

        if tokens.len() < DUPLICATE_RUN {
            return;
        }

        for window in tokens.windows(DUPLICATE_RUN) {
            let identifiers = window.iter().filter(|token| token.ident).count();

            if identifiers < MIN_IDENTIFIERS {
                continue;
            }

            let values = window.iter().map(|token| token.text.clone()).collect();
            self.record(path, window[0].line, values);
        }
    }

    /// Records one token window and reports it when the same run already exists.
    fn record(&mut self, path: &Path, line: usize, tokens: Vec<String>) {
        let mut hasher = DefaultHasher::new();

        for token in &tokens {
            token.hash(&mut hasher);
        }

        let hash = hasher.finish();

        if self.reported.contains(&hash) {
            return;
        }

        if let Some(existing) = self.windows.get(&hash) {
            for window in existing {
                if window.tokens != tokens {
                    continue;
                }

                self.reported.insert(hash);
                self.fail(
                    path,
                    line,
                    format!(
                        "duplicate {DUPLICATE_RUN}-token run also at {}:{}",
                        window.path.display(),
                        window.line
                    ),
                );
                return;
            }
        }

        let window = Window {
            path: path.to_path_buf(),
            line,
            tokens,
        };
        self.windows.entry(hash).or_default().push(window);
    }

    /// Records one failure for a file and line.
    fn fail(&mut self, path: &Path, line: usize, message: impl Into<String>) {
        self.failures
            .push(format!("{}:{line}: {}", path.display(), message.into()));
    }
}

/// Test support and `tests/` files are exempt from the doc-comment checker.
fn is_test_support(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == "tests")
        || matches!(
            path.file_name().and_then(|name| name.to_str()),
            Some("synthetic.rs" | "tests.rs")
        )
}

/// Returns whether the file is a crate root (`src/lib.rs` or `src/main.rs`).
fn is_crate_root(path: &Path) -> bool {
    let is_root_file = matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some("lib.rs" | "main.rs")
    );
    let in_src = path
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == "src");

    is_root_file && in_src
}

/// Wrapper that keeps the `ident` count used by the duplicate filter.
fn flat(text: String, line: usize, ident: bool) -> FlatToken {
    FlatToken { text, line, ident }
}

/// Flattens a token stream, keeping group delimiters and source lines.
fn flatten(stream: TokenStream, out: &mut Vec<FlatToken>) {
    for token in stream {
        let line = token.span().start().line;

        match token {
            TokenTree::Group(group) => {
                let text = format!("{:?}", group.delimiter());
                out.push(flat(text, line, false));
                flatten(group.stream(), out);
                out.push(flat("end".to_string(), line, false));
            }
            TokenTree::Ident(ident) => out.push(flat(ident.to_string(), line, true)),
            TokenTree::Punct(punct) => out.push(flat(punct.as_char().to_string(), line, false)),
            TokenTree::Literal(literal) => out.push(flat(literal.to_string(), line, false)),
        }
    }
}

/// Returns whether the source contains a clippy allow or expect attribute.
fn contains_clippy_suppression(text: &str) -> bool {
    let allow = concat!("allow(clippy", "::");
    let expect = concat!("expect(clippy", "::");

    text.contains(allow) || text.contains(expect)
}

/// Returns whether the token stream contains the `unsafe` keyword.
fn contains_unsafe(stream: TokenStream) -> bool {
    stream.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident == "unsafe",
        TokenTree::Group(group) => contains_unsafe(group.stream()),
        _ => false,
    })
}

/// Returns the deepest brace nesting in a token stream.
fn max_brace_depth(stream: TokenStream) -> usize {
    let mut max = 0;

    for token in stream {
        if let TokenTree::Group(group) = token {
            let extra = usize::from(group.delimiter() == Delimiter::Brace);
            max = max.max(extra + max_brace_depth(group.stream()));
        }
    }

    max
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spacing_failures(text: &str) -> Vec<(usize, &'static str)> {
        spacing::failures(text)
    }

    #[test]
    fn doc_comment_spacing_flags_a_new_top_level_item() {
        let text = "const FIRST: u32 = 1;\n/// Second.\nconst SECOND: u32 = 2;\n";

        assert_eq!(spacing_failures(text).len(), 1);
    }

    #[test]
    fn doc_comment_spacing_flags_a_struct_field() {
        let text = "struct Sample {\n    first: u32,\n    /// Second.\n    second: u32,\n}\n";

        assert_eq!(spacing_failures(text).len(), 1);
    }

    #[test]
    fn doc_comment_spacing_flags_an_enum_variant() {
        let text = "enum Sample {\n    First,\n    /// Second.\n    Second,\n}\n";

        assert_eq!(spacing_failures(text).len(), 1);
    }

    #[test]
    fn doc_comment_spacing_flags_a_field_attribute() {
        let text = "struct Sample {\n    first: u32,\n    #[serde(default)]\n    second: u32,\n}\n";

        assert_eq!(spacing_failures(text).len(), 1);
    }

    #[test]
    fn ordinary_comment_after_a_statement_needs_a_blank_line() {
        let text = "fn sample() {\n    one();\n    // Explain.\n    two();\n}\n";

        assert_eq!(spacing_failures(text).len(), 1);
    }

    #[test]
    fn doc_comment_spacing_allows_groups_attributes_and_openers() {
        let text = "const FIRST: u32 = 1;\n\n/// Second.\nconst SECOND: u32 = 2;\n\n#[derive(Debug)]\n/// Third.\nstruct Third;\n\nstruct Sample {\n    /// First.\n    first: u32,\n\n    #[serde(default)]\n    /// Second.\n    second: u32,\n\n    #[serde(default)]\n    #[serde(rename = \"third\")]\n    third: u32,\n}\n";

        assert!(spacing_failures(text).is_empty());
    }
}
