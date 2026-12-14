//! Parse the settings schema.

use syn::meta::ParseNestedMeta;
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprLit, Field as SynField, Fields, GenericArgument, Ident,
    Lit, LitStr, Meta, PathArguments, Token, Type,
};

/// A parsed settings struct.
pub(crate) struct Schema {
    /// Struct name.
    pub(crate) name: Ident,

    /// Environment prefix for root settings.
    pub(crate) prefix: Option<String>,

    /// Config file name for root settings.
    pub(crate) file: Option<String>,

    /// Fields in declaration order.
    pub(crate) fields: Vec<Field>,
}

/// One schema field.
pub(crate) struct Field {
    /// Field name.
    pub(crate) ident: Ident,

    /// Doc comment lines.
    pub(crate) docs: Vec<String>,

    /// Generated short option.
    pub(crate) short: Option<char>,

    /// Whether this field is needed before the full config is loaded.
    pub(crate) bootstrap: bool,

    /// Field role.
    pub(crate) kind: FieldKind,
}

impl Field {
    /// Returns whether this leaf uses a value enum.
    pub(crate) fn value_enum(&self) -> bool {
        matches!(&self.kind, FieldKind::Leaf { value_enum, .. } if *value_enum)
    }

    /// Returns the bare-switch value, when the flag has one.
    pub(crate) fn implicit(&self) -> Option<&Expr> {
        match &self.kind {
            FieldKind::Leaf { implicit, .. } => implicit.as_deref(),
            FieldKind::Section { .. } => None,
        }
    }
}

/// Leaf or section.
pub(crate) enum FieldKind {
    /// A nested settings struct.
    Section {
        /// Nested type name.
        section: Ident,
    },

    /// A scalar setting.
    Leaf {
        /// Whether the settings field is `Option<T>`.
        optional: bool,

        /// Inner type used by clap and serde.
        inner: Box<Type>,

        /// Whether the type implements `ValueEnum`.
        value_enum: bool,

        /// Value used when the switch is present without a value.
        implicit: Option<Box<Expr>>,

        /// Whether a value is required after merging.
        required: bool,

        /// Default expression.
        default: Box<DefaultValue>,
    },
}

/// How a leaf gets its fallback value.
#[derive(Clone, Default)]
pub(crate) enum DefaultValue {
    /// No default.
    #[default]
    None,

    /// `Default::default()`.
    Default,

    /// Explicit expression.
    Expr {
        /// Expression that produces the fallback value.
        value: Box<Expr>,
    },
}

/// Parses the derive input.
pub(crate) fn parse(input: DeriveInput) -> syn::Result<Schema> {
    let name = input.ident;
    let Data::Struct(data) = input.data else {
        return Err(syn::Error::new_spanned(name, "settings must be a struct"));
    };
    let Fields::Named(fields) = data.fields else {
        return Err(syn::Error::new_spanned(
            name,
            "settings must have named fields",
        ));
    };
    let mut schema = Schema {
        name,
        prefix: None,
        file: None,
        fields: Vec::new(),
    };

    for attr in &input.attrs {
        if attr.path().is_ident("config") {
            attr.parse_nested_meta(|meta| parse_root_attr(&meta, &mut schema))?;
        }
    }

    for field in fields.named {
        schema.fields.push(parse_field(field)?);
    }

    if schema.prefix.is_some() && schema.file.is_none() {
        return Err(syn::Error::new_spanned(
            schema.name,
            "root settings need #[config(file = \"...\")]",
        ));
    }

    Ok(schema)
}

/// Parses one root attribute.
fn parse_root_attr(meta: &ParseNestedMeta<'_>, schema: &mut Schema) -> syn::Result<()> {
    if meta.path.is_ident("prefix") {
        schema.prefix = Some(meta.value()?.parse::<LitStr>()?.value());
        return Ok(());
    }

    if meta.path.is_ident("file") {
        schema.file = Some(meta.value()?.parse::<LitStr>()?.value());
        return Ok(());
    }

    Err(meta.error("expected prefix or file"))
}

/// Parses one named field.
fn parse_field(field: SynField) -> syn::Result<Field> {
    let ident = field
        .ident
        .clone()
        .ok_or_else(|| syn::Error::new_spanned(&field, "field needs a name"))?;
    let docs = docs_for(&field.attrs, &ident, "settings field")?;
    let mut config = parse_field_config(&field, &ident)?;
    apply_bootstrap_default(&mut config);

    let short = derive_short(&ident, config.short)?;
    let kind = field_kind(&field.ty, &ident, &config)?;
    validate_kind(&field, &config, &kind)?;

    Ok(Field {
        ident,
        docs,
        short,
        bootstrap: config.bootstrap,
        kind,
    })
}

/// Parses the field's `#[config(...)]` attributes.
fn parse_field_config(field: &SynField, ident: &Ident) -> syn::Result<FieldConfig> {
    let mut config = FieldConfig::default();

    for attr in &field.attrs {
        if attr.path().is_ident("config") {
            attr.parse_nested_meta(|meta| parse_field_attr(&meta, &mut config, ident))?;
        }
    }

    Ok(config)
}

/// Gives the data directory its platform default.
fn apply_bootstrap_default(config: &mut FieldConfig) {
    if config.bootstrap && matches!(config.default, DefaultValue::None) {
        config.default = DefaultValue::Expr {
            value: Box::new(syn::parse_quote!(::openfnv_config::default_data_dir())),
        };
    }
}

/// Derives and validates the optional short option.
fn derive_short(ident: &Ident, configured: Option<Option<char>>) -> syn::Result<Option<char>> {
    if matches!(ident.to_string().as_str(), "config" | "set" | "help") {
        return Err(syn::Error::new_spanned(
            ident,
            "this name is reserved by the generated command line",
        ));
    }

    let short = configured.map(|explicit| {
        explicit.unwrap_or_else(|| {
            ident
                .to_string()
                .chars()
                .next()
                .expect("field name is not empty")
        })
    });

    if matches!(short, Some('c' | 'h')) {
        return Err(syn::Error::new_spanned(
            ident,
            "'c' and 'h' are reserved for --config and --help",
        ));
    }

    Ok(short)
}

/// Builds the field kind from its role and type.
fn field_kind(ty: &Type, ident: &Ident, config: &FieldConfig) -> syn::Result<FieldKind> {
    if config.section {
        return Ok(FieldKind::Section {
            section: type_ident(ty, ident)?,
        });
    }

    let (optional, inner) = option_inner(ty);

    Ok(FieldKind::Leaf {
        optional,
        inner: Box::new(inner),
        value_enum: config.value_enum,
        implicit: config.implicit.clone().map(Box::new),
        required: config.required,
        default: Box::new(config.default.clone()),
    })
}

/// Validates bootstrap and fallback requirements.
fn validate_kind(field: &SynField, config: &FieldConfig, kind: &FieldKind) -> syn::Result<()> {
    if !matches!(kind, FieldKind::Leaf { .. }) && config.bootstrap {
        return Err(syn::Error::new_spanned(
            field,
            "bootstrap is only valid on a leaf",
        ));
    }

    if let FieldKind::Leaf {
        optional: false,
        required: false,
        default,
        ..
    } = kind
        && matches!(**default, DefaultValue::None)
    {
        return Err(syn::Error::new_spanned(
            field,
            "add #[config(required)] or #[config(default)] to a non-optional setting",
        ));
    }

    Ok(())
}

/// Temporary field attributes.
#[derive(Default)]
struct FieldConfig {
    /// Nested settings.
    section: bool,

    /// Short option.
    short: Option<Option<char>>,

    /// Bootstrap before the file.
    bootstrap: bool,

    /// Enum values.
    value_enum: bool,

    /// Bare-switch value.
    implicit: Option<Expr>,

    /// Required after merge.
    required: bool,

    /// Default expression.
    default: DefaultValue,
}

/// Parses one field attribute.
fn parse_field_attr(
    meta: &ParseNestedMeta<'_>,
    config: &mut FieldConfig,
    ident: &Ident,
) -> syn::Result<()> {
    if meta.path.is_ident("section") {
        config.section = true;
        return Ok(());
    }

    if meta.path.is_ident("bootstrap") {
        config.bootstrap = true;
        return Ok(());
    }

    if meta.path.is_ident("required") {
        config.required = true;
        return Ok(());
    }

    if meta.path.is_ident("value_enum") {
        config.value_enum = true;
        return Ok(());
    }

    if meta.path.is_ident("short") {
        config.short = Some(if meta.input.is_empty() || meta.input.peek(Token![,]) {
            None
        } else {
            Some(meta.value()?.parse::<syn::LitChar>()?.value())
        });
        return Ok(());
    }

    if meta.path.is_ident("implicit") {
        config.implicit = Some(meta.value()?.parse()?);
        return Ok(());
    }

    if meta.path.is_ident("default") {
        config.default = if meta.input.is_empty() || meta.input.peek(Token![,]) {
            DefaultValue::Default
        } else {
            DefaultValue::Expr {
                value: Box::new(meta.value()?.parse()?),
            }
        };
        return Ok(());
    }

    Err(meta.error(format!("unknown attribute for field '{ident}'")))
}

/// Extracts and validates doc comments.
pub(crate) fn docs_for(attrs: &[Attribute], ident: &Ident, what: &str) -> syn::Result<Vec<String>> {
    let mut lines = Vec::new();

    for attr in attrs {
        if attr.path().is_ident("doc")
            && let Meta::NameValue(value) = &attr.meta
            && let Expr::Lit(ExprLit {
                lit: Lit::Str(text),
                ..
            }) = &value.value
        {
            lines.push(text.value().trim().to_string());
        }
    }

    let joined = lines.join(" ");
    let normalized = joined.trim_end_matches('.').trim().to_lowercase();
    let field_name = ident.to_string().replace('_', " ").to_lowercase();

    if normalized.is_empty() || normalized == field_name {
        return Err(syn::Error::new_spanned(
            ident,
            format!("{what} needs a description that explains what it controls"),
        ));
    }

    if joined.chars().count() < 12 {
        return Err(syn::Error::new_spanned(
            ident,
            format!("{what} description is too short"),
        ));
    }

    Ok(lines)
}

/// Returns the type name for a section field.
fn type_ident(ty: &Type, ident: &Ident) -> syn::Result<Ident> {
    let Type::Path(path) = ty else {
        return Err(syn::Error::new_spanned(ty, "section needs a struct type"));
    };
    let Some(segment) = path.path.segments.last() else {
        return Err(syn::Error::new_spanned(ty, "section needs a struct type"));
    };

    if !matches!(segment.arguments, PathArguments::None) {
        return Err(syn::Error::new_spanned(ty, "section cannot be generic"));
    }

    if segment.ident == *ident {
        return Err(syn::Error::new_spanned(ty, "section cannot contain itself"));
    }

    Ok(segment.ident.clone())
}

/// Splits `Option<T>` into `(true, T)`.
fn option_inner(ty: &Type) -> (bool, Type) {
    let Type::Path(path) = ty else {
        return (false, ty.clone());
    };
    let Some(segment) = path.path.segments.last() else {
        return (false, ty.clone());
    };

    if segment.ident != "Option" {
        return (false, ty.clone());
    }

    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return (false, ty.clone());
    };
    let mut types = arguments.args.iter().filter_map(|argument| match argument {
        GenericArgument::Type(ty) => Some(ty.clone()),
        _ => None,
    });

    let Some(inner) = types.next() else {
        return (false, ty.clone());
    };

    (true, inner)
}
