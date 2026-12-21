//! OpenFNV-specific boundary rules for public constants and service builders.

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::api::Violation;

/// Associated constant names that identify immutable type-owned values.
const TYPED_IDENTITY_CONSTANTS: &[&str] = &["ZERO", "IDENTITY", "ALL", "SECTIONS", "VALUES"];

/// Owner type whose associated constants are ESM wire signatures.
const SIGNATURE_TYPE: &str = "Signature";

/// Type-name suffixes treated as bounded services or caches.
const BOUNDED_SERVICE_SUFFIXES: &[&str] =
    &["Service", "Worker", "Queue", "Scanner", "Catalog", "Cache"];

impl BoundaryVisitor {
    /// Collects public constant and service-constructor violations from one file.
    pub(crate) fn collect(file: &syn::File, test_support: bool) -> Self {
        let mut visitor = Self {
            owner: None,
            violations: Vec::new(),
        };

        if !test_support {
            visitor.visit_file(file);
        }

        visitor
    }

    /// Returns the collected violations.
    pub(crate) fn into_violations(self) -> Vec<Violation> {
        self.violations
    }
}

/// Syntax visitor carrying the current impl owner.
pub(crate) struct BoundaryVisitor {
    /// Current impl's owner type name, saved across nested impls.
    owner: Option<String>,

    /// Violations found during traversal.
    violations: Vec<Violation>,
}

impl BoundaryVisitor {
    /// Rejects one free public constant.
    fn check_public_const(
        &mut self,
        visibility: &syn::Visibility,
        ident: &syn::Ident,
        line: usize,
    ) {
        if !public(visibility) {
            return;
        }

        self.violations.push(Violation {
            line,
            message: format!(
                "free public constant `{ident}`; keep it private or expose owner behavior"
            ),
        });
    }

    /// Checks one associated public constant against typed identities.
    fn check_associated_const(
        &mut self,
        visibility: &syn::Visibility,
        ident: &syn::Ident,
        line: usize,
    ) {
        if !public(visibility) || typed_identity(self.owner.as_deref(), &ident.to_string()) {
            return;
        }

        self.violations.push(Violation {
            line,
            message: format!(
                "public implementation constant `{ident}`; keep it private or expose owner behavior"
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
pub(crate) fn self_type_name(ty: &syn::Type) -> Option<String> {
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

/// Returns whether an associated constant is a type-owned immutable identity.
fn typed_identity(owner: Option<&str>, name: &str) -> bool {
    owner == Some(SIGNATURE_TYPE) || TYPED_IDENTITY_CONSTANTS.contains(&name)
}

/// Returns whether visibility exposes an item outside its module.
fn public(visibility: &syn::Visibility) -> bool {
    matches!(visibility, syn::Visibility::Public(_))
}
