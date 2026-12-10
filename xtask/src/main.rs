#![deny(unsafe_code)]

//! Repository checks that are cheaper to run here than to explain.

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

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
    let mut check = Check::default();

    for root in ["apps", "crates", "xtask"] {
        check.walk(Path::new(root));
    }

    if check.failures.is_empty() {
        println!("xtask check: ok");
        return std::process::ExitCode::SUCCESS;
    }

    for failure in &check.failures {
        eprintln!("{failure}");
    }

    std::process::ExitCode::FAILURE
}

#[derive(Default)]
struct Check {
    failures: Vec<String>,
    windows: HashMap<u64, Vec<Window>>,
    reported: HashSet<u64>,
}

struct Window {
    path: PathBuf,
    line: usize,
    tokens: Vec<String>,
}

struct FlatToken {
    text: String,
    line: usize,
    ident: bool,
}

impl Check {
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

        self.block_spacing(path, &parsed);
        self.items(path, &parsed.items);
        self.duplicates(path, &text);
        self.doc_comment_spacing(path, &text);
    }

    /// Requires blank lines around a statement-level `match` block.
    fn block_spacing(&mut self, path: &Path, file: &syn::File) {
        let mut visitor = StatementSpacing {
            failures: Vec::new(),
        };
        visitor.visit_file(file);

        for (line, message) in visitor.failures {
            self.fail(path, line, message);
        }
    }

    /// Requires a blank line before a doc comment or attribute that starts a
    /// new item or field, so it cannot read as part of the previous one.
    fn doc_comment_spacing(&mut self, path: &Path, text: &str) {
        let lines: Vec<&str> = text.lines().collect();

        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();

            if !trimmed.starts_with("///") && !trimmed.starts_with("#[") {
                continue;
            }

            let Some(previous) = index.checked_sub(1).and_then(|i| lines.get(i)) else {
                continue;
            };

            let opened_here = previous.trim_end().ends_with('{')
                || previous.trim_end().ends_with('(')
                || previous.trim_end().ends_with('[');
            let same_block = previous.trim().is_empty()
                || previous.trim_start().starts_with("///")
                || previous.trim_start().starts_with("//!")
                || previous.trim_start().starts_with("#[")
                || previous.trim_start().starts_with("#![")
                || opened_here;

            if !same_block {
                self.fail(
                    path,
                    index + 1,
                    "put a blank line before this doc comment or attribute",
                );
            }
        }
    }

    fn unsafe_justified(&mut self, path: &Path, text: &str) {
        if !text.contains("#[allow(unsafe_code)]") {
            self.fail(path, 1, "unsafe needs #[allow(unsafe_code)] on the item");
        }

        if !text.contains("// SAFETY:") {
            self.fail(path, 1, "unsafe needs a // SAFETY: comment");
        }
    }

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

    fn struct_fields(&mut self, path: &Path, item: &syn::ItemStruct) {
        if matches!(&item.fields, syn::Fields::Unnamed(_)) {
            self.fail(
                path,
                item.span().start().line,
                format!("{} has unnamed fields", item.ident),
            );
        }
    }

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

    fn fail(&mut self, path: &Path, line: usize, message: impl Into<String>) {
        self.failures
            .push(format!("{}:{line}: {}", path.display(), message.into()));
    }
}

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

fn flat(text: String, line: usize, ident: bool) -> FlatToken {
    FlatToken { text, line, ident }
}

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

struct StatementSpacing {
    failures: Vec<(usize, String)>,
}

impl<'ast> Visit<'ast> for StatementSpacing {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        for pair in block.stmts.windows(2) {
            let [previous, next] = pair else {
                continue;
            };
            let previous_end = previous.span().end().line;
            let next_start = next.span().start().line;
            let no_blank = next_start < previous_end + 2;

            if !no_blank {
                continue;
            }

            if is_block_statement(next) {
                self.failures
                    .push((next_start, "put a blank line before this block".to_string()));
            } else if is_block_statement(previous) {
                self.failures.push((
                    previous_end + 1,
                    "put a blank line after this block".to_string(),
                ));
            } else if matches!(next, syn::Stmt::Local(_))
                && !matches!(previous, syn::Stmt::Local(_))
            {
                self.failures.push((
                    next_start,
                    "put a blank line before this let statement".to_string(),
                ));
            }
        }

        visit::visit_block(self, block);
    }
}

fn is_block_statement(statement: &syn::Stmt) -> bool {
    matches!(
        statement,
        syn::Stmt::Expr(
            syn::Expr::Match(_)
                | syn::Expr::If(_)
                | syn::Expr::ForLoop(_)
                | syn::Expr::While(_)
                | syn::Expr::Loop(_)
                | syn::Expr::Block(_),
            _,
        )
    )
}

fn contains_clippy_suppression(text: &str) -> bool {
    let allow = concat!("allow(clippy", "::");
    let expect = concat!("expect(clippy", "::");

    text.contains(allow) || text.contains(expect)
}

fn contains_unsafe(stream: TokenStream) -> bool {
    stream.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident == "unsafe",
        TokenTree::Group(group) => contains_unsafe(group.stream()),
        _ => false,
    })
}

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

    fn spacing_failures(text: &str) -> Vec<String> {
        let mut check = Check::default();
        check.doc_comment_spacing(Path::new("sample.rs"), text);

        check.failures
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
    fn doc_comment_spacing_allows_groups_attributes_and_openers() {
        let text = "const FIRST: u32 = 1;\n\n/// Second.\nconst SECOND: u32 = 2;\n\n#[derive(Debug)]\n/// Third.\nstruct Third;\n\nstruct Sample {\n    /// First.\n    first: u32,\n\n    #[serde(default)]\n    /// Second.\n    second: u32,\n\n    #[serde(default)]\n    #[serde(rename = \"third\")]\n    third: u32,\n}\n";

        assert!(spacing_failures(text).is_empty());
    }
}
