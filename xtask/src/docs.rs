//! Checks that every item rustdoc can show has a documentation comment.

use proc_macro2::Span;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Attribute, ImplItemConst, ImplItemFn, ImplItemType, ItemConst, ItemEnum, ItemFn, ItemImpl,
    ItemMod, ItemStatic, ItemStruct, ItemTrait, ItemType, ItemUnion, TraitItemConst, TraitItemFn,
    TraitItemType,
};

/// Returns the line and description of each item without documentation.
pub(crate) fn failures(file: &syn::File) -> Vec<(usize, String)> {
    let mut checker = Checker {
        failures: Vec::new(),
    };

    checker.visit_file(file);
    checker.failures
}

/// Walks the syntax tree and records items that lack a `///` comment.
struct Checker {
    /// Line and description of each missing comment.
    failures: Vec<(usize, String)>,
}

impl Checker {
    /// Records a missing comment for one named item.
    fn require(&mut self, attrs: &[Attribute], span: Span, kind: &str) {
        if !has_docs(attrs) {
            self.failures
                .push((span.start().line, format!("{kind} has no documentation")));
        }
    }
}

impl<'ast> Visit<'ast> for Checker {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if node.sig.ident != "main" && !has_test(&node.attrs) {
            self.require(&node.attrs, node.sig.ident.span(), "function");
        }
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        self.require(&node.attrs, node.ident.span(), "struct");
        visit::visit_item_struct(self, node);
    }

    fn visit_item_union(&mut self, node: &'ast ItemUnion) {
        self.require(&node.attrs, node.ident.span(), "union");
        visit::visit_item_union(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        self.require(&node.attrs, node.ident.span(), "enum");
        visit::visit_item_enum(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        self.require(&node.attrs, node.ident.span(), "constant");
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        self.require(&node.attrs, node.ident.span(), "static");
    }

    fn visit_item_type(&mut self, node: &'ast ItemType) {
        self.require(&node.attrs, node.ident.span(), "type alias");
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        self.require(&node.attrs, node.ident.span(), "trait");
        visit::visit_item_trait(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        if is_cfg_test(&node.attrs) {
            return;
        }

        if node.content.is_some() {
            self.require(&node.attrs, node.ident.span(), "module");
        }

        visit::visit_item_mod(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        if node.trait_.is_none() {
            visit::visit_item_impl(self, node);
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        self.require(&node.attrs, node.sig.ident.span(), "method");
    }

    fn visit_impl_item_const(&mut self, node: &'ast ImplItemConst) {
        self.require(&node.attrs, node.ident.span(), "associated constant");
    }

    fn visit_impl_item_type(&mut self, node: &'ast ImplItemType) {
        self.require(&node.attrs, node.ident.span(), "associated type");
    }

    fn visit_trait_item_fn(&mut self, node: &'ast TraitItemFn) {
        self.require(&node.attrs, node.sig.ident.span(), "trait method");
    }

    fn visit_trait_item_const(&mut self, node: &'ast TraitItemConst) {
        self.require(&node.attrs, node.ident.span(), "trait constant");
    }

    fn visit_trait_item_type(&mut self, node: &'ast TraitItemType) {
        self.require(&node.attrs, node.ident.span(), "trait type");
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        let span = node
            .ident
            .as_ref()
            .map_or_else(|| node.span(), |ident| ident.span());
        self.require(&node.attrs, span, "field");
    }

    fn visit_variant(&mut self, node: &'ast syn::Variant) {
        self.require(&node.attrs, node.ident.span(), "variant");
        visit::visit_variant(self, node);
    }
}

/// Returns whether the item carries any documentation attribute.
fn has_docs(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("doc"))
}

/// Returns whether the function is a test.
fn has_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("test"))
}

/// Returns whether the item is compiled only for tests.
fn is_cfg_test(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg") && attr.meta.to_token_stream().to_string().contains("test")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_an_undocumented_private_function() {
        let file = syn::parse_file("fn helper() {}").expect("parse");

        assert_eq!(failures(&file).len(), 1);
    }

    #[test]
    fn accepts_a_documented_function() {
        let file = syn::parse_file("/// Helper.\nfn helper() {}").expect("parse");

        assert!(failures(&file).is_empty());
    }

    #[test]
    fn skips_test_functions() {
        let file = syn::parse_file("#[test]\nfn helper() {}").expect("parse");

        assert!(failures(&file).is_empty());
    }

    #[test]
    fn skips_cfg_test_modules() {
        let file = syn::parse_file("#[cfg(test)]\nmod tests { fn helper() {} }").expect("parse");

        assert!(failures(&file).is_empty());
    }

    #[test]
    fn flags_an_undocumented_field_and_variant() {
        let file =
            syn::parse_file("struct Sample { value: u32 }\nenum Kind { One }").expect("parse");

        assert_eq!(failures(&file).len(), 4);
    }
}
