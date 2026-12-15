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
        "{title} reads its settings from `{file}` in the platform config directory.\nThe default is `<config-dir>/{app_dir}/{file}`; a missing default file is ignored.\nOpenFNV does not read or write the retail game INI files."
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

        if let Some(page) = section.in_game {
            let _ = writeln!(out);
            let _ = writeln!(out, "In-game page: `{page}`.");
        }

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

    if let Some(ini_field) = field.ini_field {
        let _ = writeln!(out, "- Original INI: `{ini_field}`");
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

    if !field.conflicts.is_empty() {
        let names = field
            .conflicts
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "- Conflicts: {names}");
    }

    render_in_game_meta(out, field);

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

/// Renders in-game control, range, format and override bullets.
fn render_in_game_meta(out: &mut String, field: &FieldMeta) {
    if let Some(ui) = field.ui {
        let _ = writeln!(out, "- In-game control: `{}`", ui.as_str());
    }

    if let Some(range) = field.range {
        let _ = writeln!(
            out,
            "- In-game range: {} to {} (step {})",
            range.min, range.max, range.step
        );
    }

    if let Some(format) = field.format {
        let _ = writeln!(out, "- In-game format: `{}`", format.as_str());
    }

    match field.in_game {
        Some(crate::InGameOverride::Hide) => {
            let _ = writeln!(out, "- In-game: hidden");
        }
        Some(crate::InGameOverride::Page { page }) => {
            let _ = writeln!(out, "- In-game page: `{page}`");
        }
        None => {}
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
#[must_use]
pub fn title_case(key: &str) -> String {
    let mut out = String::new();

    for (index, word) in key.split(['_', '-']).enumerate() {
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
