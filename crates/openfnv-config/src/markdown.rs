//! Render the generated end-user reference.

use std::fmt::Write as _;

use crate::{FieldMeta, SectionMeta};

/// Renders the end-user reference from the schema.
///
/// The output uses headings and bullets rather than tables so long
/// descriptions stay readable. Field docs are inserted verbatim, including
/// their code fences and examples.
#[must_use]
pub fn render_markdown(title: &str, prefix: &str, file: &str, sections: &[SectionMeta]) -> String {
    let mut out = String::new();
    let app_dir = title.to_lowercase();
    let _ = writeln!(
        out,
        "<!-- Generated from the {title} settings schema. Do not edit. -->"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "# {title} configuration");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "{title} reads engine settings from `{file}` in the platform config directory.\nThe default is `<config-dir>/{app_dir}/{file}`; a missing default file is ignored.\nGame settings are separate and remain the retail INI files."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## Precedence");
    let _ = writeln!(out);
    let _ = writeln!(out, "1. Dedicated command-line option.");
    let _ = writeln!(out, "2. `--set section.field=value`.");
    let _ = writeln!(out, "3. `{prefix}*` environment variable.");
    let _ = writeln!(out, "4. `[section] field = ...` in `{file}`.");
    let _ = writeln!(out, "5. Built-in default.");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "A dedicated option and `--set` for the same field are rejected together."
    );

    for section in sections {
        let _ = writeln!(out);
        let _ = writeln!(out, "## {}", title_case(section.key));
        let _ = writeln!(out);
        let _ = writeln!(out, "{}", section.docs.trim());

        for field in section.fields {
            render_field(&mut out, section.key, field, prefix);
        }
    }

    out
}

/// Renders the heading, source bullets, docs and possible values for one field.
fn render_field(out: &mut String, section: &str, field: &FieldMeta, prefix: &str) {
    let path = format!("{section}.{}", field.key);
    let _ = writeln!(out);
    let _ = writeln!(out, "### {}", heading(field, &path));
    let _ = writeln!(out);

    if let Some(env) = field.env {
        let _ = writeln!(out, "- Environment: `{prefix}{env}`");
    }

    if field.config {
        let _ = writeln!(out, "- TOML: `{path}`");
        let _ = writeln!(out, "- Override: `--set {path}=<VALUE>`");
    }

    if field.required {
        let _ = writeln!(out, "- Required");
    }

    if let Some(default) = field.default {
        let _ = writeln!(out, "- Default: {default}");
    }

    let _ = writeln!(out);
    let _ = writeln!(out, "{}", field.docs.trim());

    if !field.values.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(out, "Possible values:");

        let _ = writeln!(out);

        for value in field.values {
            let _ = writeln!(out, "- `{}` — {}", value.name, value.help);
        }
    }
}

/// Returns the heading for a field, using the flag when it has one.
fn heading(field: &FieldMeta, path: &str) -> String {
    field.long.map_or_else(
        || format!("`{path}`"),
        |long| {
            let value = field.key.to_uppercase().replace('-', "_");

            if field.implicit {
                format!("`--{long} [<{value}>]`")
            } else {
                format!("`--{long} <{value}>`")
            }
        },
    )
}

/// Converts `scene_build_budget` to `Scene Build Budget`.
fn title_case(key: &str) -> String {
    let mut out = String::new();

    for (index, word) in key.split('_').enumerate() {
        if index > 0 {
            out.push(' ');
        }

        let mut chars = word.chars();

        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());

            for rest in chars {
                out.extend(rest.to_lowercase());
            }
        }
    }

    out
}
