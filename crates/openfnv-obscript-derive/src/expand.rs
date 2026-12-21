//! Generates command impls and automatic inventory registrations.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use crate::model::{ArgKind, Command, CommandScope, ConsoleResultKind, Field};

impl Command {
    /// Expands one parsed command into an implementation and registration.
    pub(crate) fn expand(self) -> syn::Result<TokenStream> {
        match self.scope {
            CommandScope::Script => expand_script(self),
            CommandScope::Console => expand_console(self),
            CommandScope::Parser => expand_parser(self),
        }
    }
}

/// Expands one script-table command definition.
fn expand_script(command: Command) -> syn::Result<TokenStream> {
    let generated = command_impl(&command)?;
    let kind = quote!(::openfnv_obscript::__command_support::CommandRegistration);
    let registration = inventory_registration(&command, kind);

    Ok(quote! {
        #generated
        #registration
    })
}

/// Expands one console-only command definition.
fn expand_console(command: Command) -> syn::Result<TokenStream> {
    let generated = console_command_impl(&command)?;
    let kind = quote!(::openfnv_obscript::__command_support::ConsoleCommandRegistration);
    let registration = inventory_registration(&command, kind);

    Ok(quote! {
        #generated
        #registration
    })
}

/// Type name and script opcode of one command declaration.
struct CommandCode<'a> {
    /// Rust struct receiving the generated implementation.
    name: &'a Ident,

    /// Script opcode assigned to the declaration.
    opcode: u16,
}

/// Returns one command's type name and script opcode.
fn command_identity(command: &Command) -> CommandCode<'_> {
    CommandCode {
        name: &command.identity.name,
        opcode: command.identity.opcode,
    }
}

/// Expands one parser-keyword declaration.
fn expand_parser(command: Command) -> syn::Result<TokenStream> {
    let CommandCode { name, opcode } = command_identity(&command);
    let metadata = command.metadata_impl();

    Ok(quote! {
        #metadata

        impl ::openfnv_obscript::__command_support::ParserCommand for #name {
            const OPCODE: u16 = #opcode;
        }

        inventory::submit! {
            ::openfnv_obscript::__command_support::ParserCommandRegistration::unimplemented::<#name>()
        }
    })
}

/// Builds the inventory registration for one command definition.
fn inventory_registration(command: &Command, kind: TokenStream) -> TokenStream {
    let name = &command.identity.name;
    let constructor = if command.flags.unimplemented {
        quote!(unimplemented::<#name>())
    } else {
        quote!(new::<#name>())
    };

    quote! {
        inventory::submit! {
            #kind::#constructor
        }
    }
}

/// Generates the script command implementation with decoded field bindings.
fn command_impl(command: &Command) -> syn::Result<TokenStream> {
    let name = &command.identity.name;
    let index = command.identity.index;
    let metadata = command.metadata_impl();
    let decode = decode_body(command)?;
    let console_decode = decode_console_body(command)?;
    let console_display = console_display_body(command)?;

    Ok(quote! {
        #metadata

        impl ::openfnv_obscript::__command_support::ObscriptCommand for #name {
            const INDEX: u16 = #index;

            fn decode(
                params: &[u8],
                script: &::openfnv_obscript::Script,
                locals: &::openfnv_obscript::__command_support::Locals,
                host: &mut dyn ::openfnv_obscript::ScriptHost,
            ) -> Result<Self, ::openfnv_obscript::ScriptError> #decode

            fn decode_console(
                args: &[::openfnv_obscript::__command_support::ConsoleArgument],
            ) -> Result<Self, ::openfnv_obscript::ScriptError> #console_decode

            fn console_display(
                &self,
            ) -> ::openfnv_obscript::__command_support::ConsoleDisplay {
                #console_display
            }
        }
    })
}

/// Generates the console command implementation with decoded field bindings.
fn console_command_impl(command: &Command) -> syn::Result<TokenStream> {
    let CommandCode { name, opcode } = command_identity(command);
    let metadata = command.metadata_impl();
    let console_decode = decode_console_body(command)?;

    Ok(quote! {
        #metadata

        impl ::openfnv_obscript::__command_support::ConsoleCommand for #name {
            const OPCODE: u16 = #opcode;

            fn decode_console(
                args: &[::openfnv_obscript::__command_support::ConsoleArgument],
            ) -> Result<Self, ::openfnv_obscript::ScriptError> #console_decode
        }
    })
}

/// Returns the sole composite argument field, when the declaration uses one.
fn composite_field(command: &Command) -> Option<&Field> {
    command
        .fields
        .iter()
        .find(|field| field.kind == ArgKind::Composite)
}

/// Generates the script bytecode decoder body.
fn decode_body(command: &Command) -> syn::Result<TokenStream> {
    if let Some(field) = composite_field(command) {
        return Ok(decode_composite_body(field));
    }

    let name = &command.identity.name;
    let required = u16::try_from(
        command
            .fields
            .iter()
            .take_while(|field| !field.optional)
            .count(),
    )
    .map_err(|_| syn::Error::new(name.span(), "too many required arguments"))?;
    let total = u16::try_from(command.fields.len())
        .map_err(|_| syn::Error::new(name.span(), "too many arguments"))?;
    let mut bindings = Vec::new();
    let mut field_names = Vec::new();

    for field in &command.fields {
        let ident = &field.ident;
        let ty = &field.ty;
        let expression = decode_expression(field);
        bindings.push(quote! { let #ident = <#ty>::from(#expression); });
        field_names.push(ident);
    }

    Ok(quote! {
        {
            let mut args = ::openfnv_obscript::__command_support::ArgumentReader::builder().params(params).required(#required).total(#total).build()?;
            #(#bindings)*
            args.finish()?;

            Ok(Self { #(#field_names),* })
        }
    })
}

/// Generates the packed decoder body for one composite record field.
fn decode_composite_body(field: &Field) -> TokenStream {
    let method = Ident::new("decode", proc_macro2::Span::call_site());

    composite_decode(field, &method, quote!(params, script, locals, host))
}

/// Generates the console decoder body for one composite record field.
fn decode_composite_console_body(field: &Field) -> TokenStream {
    let method = Ident::new("decode_console", proc_macro2::Span::call_site());

    composite_decode(field, &method, quote!(args))
}

/// Wraps one composite method call in a decoder block storing the field.
fn composite_decode(field: &Field, method: &Ident, args: TokenStream) -> TokenStream {
    let ident = &field.ident;
    let ty = &field.ty;

    quote! {
        {
            let record = <#ty as ::openfnv_obscript::__command_support::CompositeCommandArgs>::#method(#args)?;

            Ok(Self { #ident: record })
        }
    }
}

/// Generates the console argument decoder body.
fn decode_console_body(command: &Command) -> syn::Result<TokenStream> {
    if let Some(field) = composite_field(command) {
        return Ok(decode_composite_console_body(field));
    }

    let required = command
        .fields
        .iter()
        .take_while(|field| !field.optional)
        .count();
    let total = command.fields.len();
    let mut bindings = Vec::new();
    let mut field_names = Vec::new();

    for (index, field) in command.fields.iter().enumerate() {
        let ident = &field.ident;
        let ty = &field.ty;
        let expression = decode_console_expression(field, index);
        bindings.push(quote! { let #ident = <#ty>::from(#expression); });
        field_names.push(ident);
    }

    let check_count = quote! {
        if args.len() < #required || args.len() > #total {
            return Err(::openfnv_obscript::ScriptError::BadArguments);
        }
    };

    Ok(quote! {
        {
            #check_count
            #(#bindings)*

            Ok(Self { #(#field_names),* })
        }
    })
}

/// Generates one console argument decoding expression.
fn decode_console_expression(field: &Field, index: usize) -> TokenStream {
    let position = syn::Index::from(index);
    let value = decode_kind_expression(field.kind, position.clone());

    if !field.optional {
        return value;
    }

    let default = field
        .default
        .as_ref()
        .expect("optional fields were validated to have a default");

    quote!(if args.len() > #position { #value } else { #default })
}

/// Builds the match expression decoding one console argument kind.
fn decode_kind_expression(kind: ArgKind, position: syn::Index) -> TokenStream {
    match kind {
        ArgKind::Reference | ArgKind::Weather => console_match(
            position,
            quote!(Reference { reference }),
            quote!(*reference),
        ),
        ArgKind::String => console_match(position, quote!(Text { value }), quote!(value.clone())),
        ArgKind::Number => console_match(position, quote!(Number { value }), quote!(*value)),
        ArgKind::Integer | ArgKind::Short => {
            console_match(position, quote!(Number { value }), quote!(*value as i32))
        }
        ArgKind::Axis => console_match(position, quote!(Axis { axis }), quote!(*axis)),
        ArgKind::ActorValue => {
            console_match(position, quote!(ActorValue { value }), quote!(*value))
        }
        ArgKind::Composite => unreachable!("composite fields are expanded before console decoding"),
    }
}

/// Builds one console argument match arm with the standard bad-argument fallback.
fn console_match(
    position: syn::Index,
    pattern: TokenStream,
    extraction: TokenStream,
) -> TokenStream {
    quote! {
        match args.get(#position) {
            Some(::openfnv_obscript::__command_support::ConsoleArgument::#pattern) => #extraction,
            _ => return Err(::openfnv_obscript::ScriptError::BadArguments),
        }
    }
}

/// Generates the default console result formatting method.
fn console_display_body(command: &Command) -> syn::Result<TokenStream> {
    match command.console_result {
        ConsoleResultKind::Silent => Ok(unit_display("Silent")),
        ConsoleResultKind::Reference => Ok(unit_display("Reference")),
        ConsoleResultKind::Flag => Ok(static_display(command, "Flag")),
        ConsoleResultKind::Integer => Ok(static_display(command, "Integer")),
        ConsoleResultKind::Float => Ok(static_display(command, "Float")),
        ConsoleResultKind::Mode => Ok(static_display(command, "Mode")),
        ConsoleResultKind::ActorValue => actor_value_display(command),
        ConsoleResultKind::Axis => axis_display(command),
    }
}

/// Emits a console display variant whose optional label is a static string.
fn static_display(command: &Command, variant: &str) -> TokenStream {
    let variant = syn::Ident::new(variant, proc_macro2::Span::call_site());
    let label = command
        .console_label
        .as_ref()
        .unwrap_or(&command.identity.command_name);

    quote! {
        ::openfnv_obscript::__command_support::ConsoleDisplay::#variant {
            label: #label.to_string(),
        }
    }
}

/// Emits the unit display variant with no label field.
fn unit_display(variant: &str) -> TokenStream {
    let variant = syn::Ident::new(variant, proc_macro2::Span::call_site());

    quote!(::openfnv_obscript::__command_support::ConsoleDisplay::#variant)
}

/// Emits the actor-value labeled display variant.
fn actor_value_display(command: &Command) -> syn::Result<TokenStream> {
    float_display(
        command,
        ArgKind::ActorValue,
        "actor_value",
        |ident| quote!(self.#ident.label().to_string()),
    )
}

/// Emits the axis labeled display variant.
fn axis_display(command: &Command) -> syn::Result<TokenStream> {
    float_display(command, ArgKind::Axis, "axis", |ident| {
        quote!(match self.#ident {
            b'X' | b'x' => "x".to_string(),
            b'Y' | b'y' => "y".to_string(),
            b'Z' | b'z' => "z".to_string(),
            _ => String::new(),
        })
    })
}

/// Emits a float display variant whose label expression reads one field.
fn float_display(
    command: &Command,
    kind: ArgKind,
    name: &str,
    label: impl FnOnce(&Ident) -> TokenStream,
) -> syn::Result<TokenStream> {
    let ident = field_ident(command, kind, name)?;
    let variant = syn::Ident::new("Float", proc_macro2::Span::call_site());
    let label = label(ident);

    Ok(quote! {
        ::openfnv_obscript::__command_support::ConsoleDisplay::#variant {
            label: #label,
        }
    })
}

/// Finds the field owning one required argument kind.
fn field_ident<'a>(command: &'a Command, kind: ArgKind, name: &str) -> syn::Result<&'a Ident> {
    command
        .fields
        .iter()
        .find(|field| field.kind == kind)
        .map(|field| &field.ident)
        .ok_or_else(|| {
            syn::Error::new(
                command.identity.name.span(),
                format!("console_result = {name} needs a {name} field"),
            )
        })
}

/// Emits the reader call for one script field, including optional default handling.
fn decode_expression(field: &Field) -> TokenStream {
    let value = match field.kind {
        ArgKind::Axis => quote!(args.next_axis()?),
        ArgKind::Reference | ArgKind::Weather => quote!(args.next_reference(script, locals)?),
        ArgKind::String => quote!(args.next_string()?),
        ArgKind::Number => quote!(args.next_number(script, locals, host)?),
        ArgKind::Integer => quote!(args.next_integer(script, locals, host)?),
        ArgKind::ActorValue => quote!(args.next_actor_value()?),
        ArgKind::Short => quote!(i32::from(args.next_short()?)),
        ArgKind::Composite => unreachable!("composite fields are expanded before scalar decoding"),
    };

    if !field.optional {
        return value;
    }

    let default = field
        .default
        .as_ref()
        .expect("optional fields were validated to have a default");

    quote!(if args.has_next() { #value } else { #default })
}
