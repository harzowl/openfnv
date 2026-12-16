//! Reject shadow mapping tables and literal branches over generated values.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use quote::ToTokens;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ImplItemFn, ItemFn, ItemMod, Lit, Pat};

/// One shadow failure ready for the main source checker.
pub(crate) struct Failure {
    /// Source file where the shadow appears.
    pub(crate) path: PathBuf,

    /// Line of the mapping table or literal branch.
    pub(crate) line: usize,

    /// Human-readable rule violation.
    pub(crate) message: String,
}

/// One literal branch use waiting for all generated spellings to be known.
struct LiteralUse {
    /// Source file that contains the branch.
    path: PathBuf,

    /// Line where the literal appears.
    line: usize,

    /// String literal being tested or matched.
    value: String,
}

/// One previously seen mapping table.
struct Table {
    /// Source file that contains the table.
    path: PathBuf,

    /// Line where the table starts.
    line: usize,
}

/// Accumulates mapping tables and literal branches across the workspace.
#[derive(Default)]
pub(crate) struct Scanner {
    /// Spellings generated from value enums that production code must not restate.
    spellings: HashSet<&'static str>,

    /// Literal mapping tables already seen, keyed by their sorted keys.
    tables: HashMap<Vec<String>, Table>,

    /// Literal branches held until every file has been scanned.
    uses: Vec<LiteralUse>,

    /// Failures collected while scanning files.
    failures: Vec<Failure>,
}

impl Scanner {
    /// Builds a scanner seeded with the generated value-enum spellings.
    pub(crate) fn new() -> Self {
        let spellings = openfnv_settings::Settings::SECTIONS
            .iter()
            .flat_map(|section| section.fields)
            .flat_map(|field| field.values)
            .map(|value| value.name)
            .collect();

        Self {
            spellings,
            ..Self::default()
        }
    }

    /// Scans one non-test source file.
    pub(crate) fn file(&mut self, path: &Path, file: &syn::File) {
        let mut checker = FileChecker {
            path,
            scanner: self,
        };
        checker.visit_file(file);
    }

    /// Resolves literal branches once every file has contributed spellings.
    pub(crate) fn finish(mut self) -> Vec<Failure> {
        for literal in self.uses {
            if self.spellings.contains(literal.value.as_str()) {
                self.failures.push(Failure {
                    path: literal.path,
                    line: literal.line,
                    message: format!(
                        "branches on generated value spelling {:?}; use the enum's metadata, Display or FromStr (No shadow tables)",
                        literal.value
                    ),
                });
            }
        }

        self.failures
    }

    /// Records a literal mapping table and flags a second copy of its key set.
    fn table(&mut self, path: &Path, line: usize, keys: &[String]) {
        let table = Table {
            path: path.to_path_buf(),
            line,
        };

        if let Some(existing) = self.tables.get(keys) {
            self.failures.push(Failure {
                path: path.to_path_buf(),
                line,
                message: format!(
                    "duplicate mapping table over [{}]; also at {}:{} (No shadow tables)",
                    keys.join(", "),
                    existing.path.display(),
                    existing.line
                ),
            });
            return;
        }

        self.tables.insert(keys.to_vec(), table);
    }
}

/// Walks one file and feeds the shared scanner.
struct FileChecker<'a> {
    /// Current source path.
    path: &'a Path,

    /// Workspace-wide accumulator.
    scanner: &'a mut Scanner,
}

impl FileChecker<'_> {
    /// Records one literal branch if it is a string, plus any mapping table keys.
    fn record_pattern(&mut self, pat: &Pat, keys: &mut BTreeSet<String>) {
        let mut literals = Vec::new();
        collect_pattern_literals(pat, &mut literals);

        for (line, key, string) in literals {
            keys.insert(key);

            if let Some(value) = string {
                self.scanner.uses.push(LiteralUse {
                    path: self.path.to_path_buf(),
                    line,
                    value,
                });
            }
        }
    }

    /// Records a string literal on one side of an equality comparison.
    fn record_expr(&mut self, expr: &Expr) {
        let literal = match expr {
            Expr::Lit(lit) => Some(&lit.lit),
            Expr::Group(group) => return self.record_expr(&group.expr),
            Expr::Paren(paren) => return self.record_expr(&paren.expr),
            _ => None,
        };

        if let Some(Lit::Str(text)) = literal {
            self.scanner.uses.push(LiteralUse {
                path: self.path.to_path_buf(),
                line: text.span().start().line,
                value: text.value(),
            });
        }
    }
}

impl<'ast> Visit<'ast> for FileChecker<'_> {
    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        let mut keys = BTreeSet::new();

        for arm in &node.arms {
            self.record_pattern(&arm.pat, &mut keys);
        }

        if keys.len() >= 2 {
            let keys = keys.into_iter().collect::<Vec<_>>();
            self.scanner
                .table(self.path, node.match_token.span.start().line, &keys);
        }

        visit::visit_expr_match(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        if matches!(node.op, syn::BinOp::Eq(_) | syn::BinOp::Ne(_)) {
            self.record_expr(&node.left);
            self.record_expr(&node.right);
        }

        visit::visit_expr_binary(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if !is_test(&node.attrs) {
            visit::visit_item_mod(self, node);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if !is_test(&node.attrs) {
            visit::visit_item_fn(self, node);
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        if !is_test(&node.attrs) {
            visit::visit_impl_item_fn(self, node);
        }
    }
}

/// Collects string pattern keys and their source lines.
fn collect_pattern_literals(pat: &Pat, out: &mut Vec<(usize, String, Option<String>)>) {
    match pat {
        Pat::Lit(lit) => {
            let Lit::Str(text) = &lit.lit else {
                return;
            };
            let key = lit.lit.to_token_stream().to_string();
            out.push((text.span().start().line, key, Some(text.value())));
        }
        Pat::Or(or) => {
            for case in &or.cases {
                collect_pattern_literals(case, out);
            }
        }
        Pat::Paren(paren) => collect_pattern_literals(&paren.pat, out),
        Pat::Reference(reference) => collect_pattern_literals(&reference.pat, out),
        _ => {}
    }
}

/// Returns whether attributes mark a test-only item.
fn is_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg") && attr.to_token_stream().to_string().contains("test"))
    })
}

#[cfg(test)]
mod tests;
