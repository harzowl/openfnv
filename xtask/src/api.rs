//! Public API naming, field-shape and unit rules.

use syn::spanned::Spanned;

/// One API rule violation with its source line.
pub(crate) struct Violation {
    /// Line where the violation starts.
    pub(crate) line: usize,

    /// Human-readable reason.
    pub(crate) message: String,
}

/// Checks every item for array fields, generic names, role usage and units.
pub(crate) fn failures(file: &syn::File, test_support: bool) -> Vec<Violation> {
    let mut violations = Vec::new();
    visit_items(&file.items, test_support, &mut violations);
    violations
}

/// Walks module items in source order.
fn visit_items(items: &[syn::Item], test_support: bool, violations: &mut Vec<Violation>) {
    for item in items {
        visit_item(item, test_support, violations);
    }
}

/// Checks one item and descends into inline modules and methods.
fn visit_item(item: &syn::Item, test_support: bool, violations: &mut Vec<Violation>) {
    match item {
        syn::Item::Mod(module) => {
            if let Some((_, items)) = &module.content {
                visit_items(items, test_support, violations);
            }
        }
        syn::Item::Struct(item) => check_struct(item, test_support, violations),
        syn::Item::Enum(item) => check_enum(item, test_support, violations),
        syn::Item::Type(item) => check_type_name(&item.ident, item.span(), violations),
        syn::Item::Fn(item) => check_fn(&item.sig, &item.vis, test_support, violations),
        syn::Item::Impl(item) => check_impl_items(&item.items, test_support, violations),
        syn::Item::Trait(item) => check_trait_items(&item.items, test_support, violations),
        _ => {}
    }
}

/// Checks the methods of one impl block.
fn check_impl_items(items: &[syn::ImplItem], test_support: bool, violations: &mut Vec<Violation>) {
    for entry in items {
        if let syn::ImplItem::Fn(method) = entry {
            check_fn(&method.sig, &method.vis, test_support, violations);
        }
    }
}

/// Checks the methods of one trait declaration.
fn check_trait_items(
    items: &[syn::TraitItem],
    test_support: bool,
    violations: &mut Vec<Violation>,
) {
    let public = syn::Visibility::Public(syn::token::Pub::default());

    for entry in items {
        if let syn::TraitItem::Fn(method) = entry {
            check_fn(&method.sig, &public, test_support, violations);
        }
    }
}

/// Checks one struct declaration.
fn check_struct(item: &syn::ItemStruct, test_support: bool, violations: &mut Vec<Violation>) {
    check_type_name(&item.ident, item.span(), violations);
    check_color_layout(item, violations);

    for field in &item.fields {
        check_field(
            &field.vis,
            &field.ident,
            &field.ty,
            field.span(),
            &item.ident,
            test_support,
            violations,
        );
    }
}

/// Rejects duplicate red/green/blue(/alpha) layouts outside the shared color types.
fn check_color_layout(item: &syn::ItemStruct, violations: &mut Vec<Violation>) {
    let names: Vec<String> = item
        .fields
        .iter()
        .filter_map(|field| field.ident.as_ref().map(ToString::to_string))
        .collect();
    let rgb = names == ["red", "green", "blue"];
    let rgba = names == ["red", "green", "blue", "alpha"];
    let canonical = matches!(item.ident.to_string().as_str(), "Rgb" | "Rgba" | "ByteRgba");

    if (rgb || rgba) && !canonical {
        violations.push(Violation {
            line: item.ident.span().start().line,
            message: format!(
                "{} duplicates a shared color layout; use Rgb, Rgba or ByteRgba",
                item.ident
            ),
        });
    }
}

/// Checks one enum declaration and its variant fields.
fn check_enum(item: &syn::ItemEnum, test_support: bool, violations: &mut Vec<Violation>) {
    check_type_name(&item.ident, item.span(), violations);

    for variant in &item.variants {
        check_variant(variant, test_support, violations);
    }
}

/// Checks one enum variant and its public fields.
fn check_variant(variant: &syn::Variant, test_support: bool, violations: &mut Vec<Violation>) {
    if matches!(&variant.fields, syn::Fields::Unnamed(_)) {
        violations.push(Violation {
            line: variant.span().start().line,
            message: format!("{} has unnamed fields", variant.ident),
        });
    }

    for field in &variant.fields {
        check_field(
            &syn::Visibility::Public(syn::token::Pub::default()),
            &field.ident,
            &field.ty,
            field.span(),
            &variant.ident,
            test_support,
            violations,
        );
    }
}

/// Rejects generic component names and context-prefixed copies of role types.
fn check_type_name(ident: &syn::Ident, span: proc_macro2::Span, violations: &mut Vec<Violation>) {
    let name = ident.to_string();
    let generic = matches!(
        name.as_str(),
        "Vector2" | "Vector3" | "Vector4" | "Matrix3" | "Matrix4" | "Vec2" | "Vec3" | "Vec4"
    );

    if generic {
        violations.push(Violation {
            line: span.start().line,
            message: format!("{name} is a generic component type; name the value for its role"),
        });
    }

    if copies_role_name(&name) {
        violations.push(Violation {
            line: span.start().line,
            message: format!("{name} copies a geometry role type; reuse the role type"),
        });
    }
}

/// Returns whether a type name adds context around a shared geometry role.
fn copies_role_name(name: &str) -> bool {
    if matches!(name, "PlanarDirection" | "BodyOffset") {
        return false;
    }

    [
        "Position",
        "Offset",
        "Direction",
        "Velocity",
        "Acceleration",
        "Extents",
    ]
    .iter()
    .any(|role| *role != name && (name.starts_with(role) || name.ends_with(role)))
}

/// Checks one named field's visibility, type and spelling.
fn check_field(
    visibility: &syn::Visibility,
    ident: &Option<syn::Ident>,
    ty: &syn::Type,
    span: proc_macro2::Span,
    owner: &syn::Ident,
    test_support: bool,
    violations: &mut Vec<Violation>,
) {
    let Some(ident) = ident else {
        return;
    };
    let name = ident.to_string();

    if name.bytes().any(|byte| byte.is_ascii_digit()) {
        violations.push(Violation {
            line: span.start().line,
            message: format!("{name} uses a numbered field name; use a clear name"),
        });
    }

    let exposed = !matches!(visibility, syn::Visibility::Inherited);

    if !test_support && exposed && type_has_array(ty) {
        violations.push(Violation {
            line: span.start().line,
            message: format!("{owner}::{name} exposes a fixed-size array; use named fields"),
        });
    }

    if !test_support && role_mismatch(&name, ty) {
        violations.push(Violation {
            line: span.start().line,
            message: format!("{owner}::{name} uses Position for a non-position role"),
        });
    }
}

/// Checks public function unit parameters and Position role usage.
fn check_fn(
    signature: &syn::Signature,
    visibility: &syn::Visibility,
    test_support: bool,
    violations: &mut Vec<Violation>,
) {
    if test_support || !matches!(visibility, syn::Visibility::Public(_)) {
        return;
    }

    for input in &signature.inputs {
        if let syn::FnArg::Typed(parameter) = input {
            check_parameter(parameter, violations);
        }
    }
}

/// Checks one function parameter for bare unit scalars and role mismatches.
fn check_parameter(parameter: &syn::PatType, violations: &mut Vec<Violation>) {
    let syn::Pat::Ident(ident) = parameter.pat.as_ref() else {
        return;
    };
    let name = ident.ident.to_string();
    let line = parameter.span().start().line;
    let scalar = type_mentions(&parameter.ty, "f32") || type_mentions(&parameter.ty, "f64");

    if scalar
        && let Some(unit) = required_unit(&name)
        && !type_mentions(&parameter.ty, unit)
    {
        violations.push(Violation {
            line,
            message: format!("{name} must take {unit}, not a bare scalar"),
        });
    }

    if role_mismatch(&name, &parameter.ty) {
        violations.push(Violation {
            line,
            message: format!("{name} uses Position for a non-position role"),
        });
    }
}

/// Returns the unit wrapper required by a public parameter name.
fn required_unit(name: &str) -> Option<&'static str> {
    match name {
        "seconds" | "delta" | "duration" | "delay" | "time" | "dt" | "quantum" | "step_base" => {
            Some("Seconds")
        }
        "hour" => Some("GameTime"),
        "radius" | "max_distance" | "jump_height" => Some("GameUnits"),
        "move_speed" | "speed" => Some("GameUnitsPerSecond"),
        "pitch" | "roll" | "yaw" | "angle" => Some("Radians"),
        _ if name.ends_with("_degrees") => Some("Degrees"),
        _ if name.ends_with("_radians") => Some("Radians"),
        _ if name.ends_with("_seconds") || name.ends_with("_duration") => Some("Seconds"),
        _ if name.ends_with("_hour") => Some("GameTime"),
        _ if name.ends_with("_distance")
            || name.ends_with("_height")
            || name.ends_with("_radius")
            || name.ends_with("_length") =>
        {
            Some("GameUnits")
        }
        _ if name.ends_with("_speed") => Some("GameUnitsPerSecond"),
        _ => None,
    }
}

/// Returns whether a field or parameter name describes a non-position role.
fn role_mismatch(name: &str, ty: &syn::Type) -> bool {
    if !type_mentions(ty, "Position") {
        return false;
    }

    let words = name.to_ascii_lowercase();
    [
        "velocity",
        "gravity",
        "direction",
        "normal",
        "tangent",
        "bitangent",
        "axis",
        "half_extents",
        "dimensions",
        "extents",
    ]
    .iter()
    .any(|role| words.contains(role))
}

/// Returns whether a type mentions the named wrapper anywhere in its shape.
fn type_mentions(ty: &syn::Type, expected: &str) -> bool {
    type_contains(ty, &|inner| {
        let syn::Type::Path(path) = inner else {
            return false;
        };

        path.path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == expected)
    })
}

/// Returns whether a type contains a fixed-size array anywhere in its shape.
fn type_has_array(ty: &syn::Type) -> bool {
    type_contains(ty, &|inner| matches!(inner, syn::Type::Array(_)))
}

/// Walks a type and tests each nested type node.
fn type_contains(ty: &syn::Type, predicate: &impl Fn(&syn::Type) -> bool) -> bool {
    if predicate(ty) {
        return true;
    }

    match ty {
        syn::Type::Reference(reference) => type_contains(&reference.elem, predicate),
        syn::Type::Paren(paren) => type_contains(&paren.elem, predicate),
        syn::Type::Group(group) => type_contains(&group.elem, predicate),
        syn::Type::Path(path) => path.path.segments.iter().any(|segment| {
            let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
                return false;
            };

            arguments.args.iter().any(|argument| match argument {
                syn::GenericArgument::Type(inner) => type_contains(inner, predicate),
                _ => false,
            })
        }),
        syn::Type::Tuple(tuple) => tuple
            .elems
            .iter()
            .any(|inner| type_contains(inner, predicate)),
        _ => false,
    }
}
