//! OpenFNV-specific boundary rules for public constants and service builders.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::api::Violation;

/// Minimum words a public-constant allowlist reason must contain.
const MIN_REASON_WORDS: usize = 5;

/// Minimum characters a public-constant allowlist reason must contain.
const MIN_REASON_CHARS: usize = 30;

/// One public constant allowed to stay at module scope with its contract reason.
struct AllowedPublicConstant {
    /// Repository-relative source path of the declaration.
    path: &'static str,

    /// Public constant identifier.
    name: &'static str,

    /// Why this identifier is an immutable format or domain contract.
    reason: &'static str,
}

/// Public format or domain constants allowed to stay at module scope.
const ALLOWED_PUBLIC_CONSTANTS: &[AllowedPublicConstant] = &[
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "GRID_SIDE",
        reason: "Fallout ESM LAND format: 33x33 height-field grid shared by parsers, terrain meshes and collision.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "SAMPLE_COUNT",
        reason: "Fallout ESM LAND format: derived 1089-sample height-field count fixed by the VHGT wire layout.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "QUADRANT_SIDE",
        reason: "Fallout ESM LAND format: 17x17 texture quadrant grid fixed by the landscape record wire layout.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "QUADRANT_SAMPLE_COUNT",
        reason: "Fallout ESM LAND format: derived 289-sample quadrant count used to decode VTXT texture weights.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "SAMPLE_SPACING",
        reason: "Fallout ESM LAND format: 128 game-unit terrain sample spacing fixed by the landscape wire layout.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-data/src/records/landscape/mod.rs",
        name: "CELL_SIZE",
        reason: "Fallout ESM worldspace layout: 4096 game-unit cell size shared by grids, coordinates and streaming windows.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-save/src/codec.rs",
        name: "VERSION",
        reason: "OpenFNV save wire format: public format version written into every .ofsave header and checked by readers.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-save/src/naming.rs",
        name: "EXTENSION",
        reason: "OpenFNV save file format: public filename extension used to discover, name and validate .ofsave files.",
    },
    AllowedPublicConstant {
        path: "crates/openfnv-formats-esm/src/plugin/discovery.rs",
        name: "BASE_PLUGIN_NAME",
        reason: "Fallout ESM plugin identity: retail base-game master filename used by discovery, load order and archive mounting.",
    },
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
    ALLOWED_PUBLIC_CONSTANTS.iter().any(|entry| {
        entry.path == path && entry.name == name && reason_is_substantive(entry.reason)
    })
}

/// Checks that every allowlist entry states a substantive contract reason.
pub(crate) fn allowlist_failures() -> Vec<String> {
    ALLOWED_PUBLIC_CONSTANTS
        .iter()
        .filter(|entry| !reason_is_substantive(entry.reason))
        .map(|entry| {
            format!(
                "{}::{}: public constant allowlist entry needs a substantive reason naming its immutable contract and consumers",
                entry.path, entry.name
            )
        })
        .collect()
}

/// Returns whether an allowlist reason names a concrete contract rather than a placeholder.
pub(crate) fn reason_is_substantive(reason: &str) -> bool {
    let words = reason
        .split_whitespace()
        .filter(|word| {
            word.chars()
                .any(|character| character.is_ascii_alphabetic())
        })
        .count();

    reason.trim().len() >= MIN_REASON_CHARS && words >= MIN_REASON_WORDS
}

/// Returns whether an associated public constant is an allowed identity.
fn associated_constant_allowed(owner: Option<&str>, name: &str) -> bool {
    owner == Some(SIGNATURE_TYPE) || ALLOWED_ASSOCIATED_CONSTANTS.contains(&name)
}

/// Returns whether visibility exposes an item outside its module.
fn public(visibility: &syn::Visibility) -> bool {
    matches!(visibility, syn::Visibility::Public(_))
}
