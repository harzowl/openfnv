//! OpenFNV-specific boundary rules for public constants and service builders.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::api::Violation;

/// Public format or domain constants allowed to stay at module scope.
const ALLOWED_PUBLIC_CONSTANTS: &[(&str, &str)] = &[
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "GRID_SIDE",
    ),
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "SAMPLE_COUNT",
    ),
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "QUADRANT_SIDE",
    ),
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "QUADRANT_SAMPLE_COUNT",
    ),
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "SAMPLE_SPACING",
    ),
    (
        "crates/openfnv-data/src/records/landscape/mod.rs",
        "CELL_SIZE",
    ),
    ("crates/openfnv-save/src/codec.rs", "VERSION"),
    ("crates/openfnv-save/src/naming.rs", "EXTENSION"),
    (
        "crates/openfnv-formats-esm/src/plugin/discovery.rs",
        "BASE_PLUGIN_NAME",
    ),
];

/// Associated constant names that identify typed value identities.
const ALLOWED_ASSOCIATED_CONSTANTS: &[&str] = &["ZERO", "IDENTITY", "ALL", "SECTIONS", "VALUES"];

/// Owner type whose associated constants are ESM wire signatures.
const SIGNATURE_TYPE: &str = "Signature";

/// Type-name suffixes treated as bounded services or caches.
const BOUNDED_SERVICE_SUFFIXES: &[&str] =
    &["Service", "Worker", "Queue", "Scanner", "Catalog", "Cache"];

/// Checks every item for implementation constants and raw service constructors.
pub(crate) fn failures(file: &syn::File, path: &Path, test_support: bool) -> Vec<Violation> {
    if test_support {
        return Vec::new();
    }

    let mut visitor = BoundaryVisitor {
        path: path.to_string_lossy().replace('\\', "/"),
        owner: None,
        violations: Vec::new(),
    };

    visitor.visit_file(file);

    visitor.violations
}

/// Syntax visitor carrying the current file path and impl owner.
struct BoundaryVisitor {
    /// Forward-slash source path used for the contract allowlist.
    path: String,

    /// Current impl's owner type name, saved across nested impls.
    owner: Option<String>,

    /// Violations found during traversal.
    violations: Vec<Violation>,
}

impl BoundaryVisitor {
    /// Checks one module-level public constant.
    fn check_public_const(
        &mut self,
        visibility: &syn::Visibility,
        ident: &syn::Ident,
        line: usize,
    ) {
        if !public(visibility) || public_constant_allowed(&self.path, &ident.to_string()) {
            return;
        }

        self.violations.push(Violation {
            line,
            message: format!(
                "public implementation constant `{ident}`; keep it private or expose behavior, a policy or metrics"
            ),
        });
    }

    /// Checks one associated public constant.
    fn check_associated_const(
        &mut self,
        visibility: &syn::Visibility,
        ident: &syn::Ident,
        line: usize,
    ) {
        if !public(visibility)
            || associated_constant_allowed(self.owner.as_deref(), &ident.to_string())
        {
            return;
        }

        self.violations.push(Violation {
            line,
            message: format!(
                "public implementation constant `{ident}`; keep it private or expose behavior, a policy or metrics"
            ),
        });
    }

    /// Checks one associated function for a raw public service constructor.
    fn check_service_constructor(&mut self, method: &syn::ImplItemFn) {
        let Some(owner) = self.owner.as_deref() else {
            return;
        };

        if !public(&method.vis)
            || method.sig.ident != "new"
            || !is_bounded_service(owner)
            || has_builder_attribute(&method.attrs)
        {
            return;
        }

        self.violations.push(Violation {
            line: method.span().start().line,
            message: format!(
                "{owner}::new exposes a raw constructor; use a bon builder with an owned policy"
            ),
        });
    }
}

impl<'ast> Visit<'ast> for BoundaryVisitor {
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.check_public_const(&item.vis, &item.ident, item.span().start().line);
        syn::visit::visit_item_const(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let previous = self.owner.take();
        self.owner = self_type_name(&item.self_ty);
        syn::visit::visit_item_impl(self, item);
        self.owner = previous;
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.check_associated_const(&item.vis, &item.ident, item.span().start().line);
        syn::visit::visit_impl_item_const(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.check_service_constructor(item);
        syn::visit::visit_impl_item_fn(self, item);
    }
}

/// Returns the last path segment of an impl's owner type.
fn self_type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };

    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

/// Returns whether a type name names a bounded service or cache.
fn is_bounded_service(name: &str) -> bool {
    BOUNDED_SERVICE_SUFFIXES
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

/// Returns whether an item or method carries a bon builder attribute.
fn has_builder_attribute(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute
            .path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "builder")
    })
}

/// Returns whether a module-level public constant is an allowed contract.
fn public_constant_allowed(path: &str, name: &str) -> bool {
    ALLOWED_PUBLIC_CONSTANTS
        .iter()
        .any(|(allowed_path, allowed_name)| *allowed_path == path && *allowed_name == name)
}

/// Returns whether an associated public constant is an allowed identity.
fn associated_constant_allowed(owner: Option<&str>, name: &str) -> bool {
    owner == Some(SIGNATURE_TYPE) || ALLOWED_ASSOCIATED_CONSTANTS.contains(&name)
}

/// Returns whether visibility exposes an item outside its module.
fn public(visibility: &syn::Visibility) -> bool {
    matches!(visibility, syn::Visibility::Public(_))
}
