//! Internal declaration consistency checks without an external table.

use std::collections::HashMap;
use std::path::Path;

use super::Definition;

/// Verifies declared commands for duplicates and metadata consistency.
pub(super) fn validate_definitions(definitions: &[Definition]) -> Vec<String> {
    let mut failures = Vec::new();

    check_unique_codes(definitions, &mut failures);
    check_unique_names(definitions, &mut failures);
    check_unique_aliases(definitions, &mut failures);

    for definition in definitions {
        check_metadata(definition, &mut failures);
    }

    failures
}

/// Rejects duplicate opcodes within one scope.
fn check_unique_codes(definitions: &[Definition], failures: &mut Vec<String>) {
    let mut seen: HashMap<(&str, u16), &Definition> = HashMap::new();

    for definition in definitions {
        let key = (definition.scope, definition.opcode);

        if let Some(first) = seen.get(&key) {
            failures.push(format!(
                "{}:{}: duplicate {} opcode {} for {} (first at {}:{})",
                definition.path,
                definition.line,
                definition.scope,
                definition.opcode,
                definition.name,
                first.path,
                first.line
            ));
        } else {
            seen.insert(key, definition);
        }
    }
}

/// Rejects conflicting canonical names while allowing retail non-runnable duplicates.
fn check_unique_names(definitions: &[Definition], failures: &mut Vec<String>) {
    let mut seen: HashMap<(&str, String), &Definition> = HashMap::new();

    for definition in definitions {
        let key = (definition.scope, definition.name.to_ascii_lowercase());

        if let Some(first) = seen.get(&key)
            && !retail_duplicate_allowed(first, definition)
        {
            failures.push(format!(
                "{}:{}: duplicate command definition {} (first at {}:{})",
                definition.path, definition.line, definition.name, first.path, first.line
            ));

            continue;
        }

        seen.entry(key).or_insert(definition);
    }
}

/// Rejects conflicting aliases while allowing retail non-runnable duplicates.
fn check_unique_aliases(definitions: &[Definition], failures: &mut Vec<String>) {
    let mut names: HashMap<(&str, String), &Definition> = HashMap::new();
    let mut aliases: HashMap<(&str, String), &Definition> = HashMap::new();

    for definition in definitions {
        let name_key = (definition.scope, definition.name.to_ascii_lowercase());

        names.entry(name_key).or_insert(definition);

        if definition.alias.is_empty() {
            continue;
        }

        let key = (definition.scope, definition.alias.to_ascii_lowercase());

        if let Some(named) = names.get(&key)
            && named.name != definition.name
            && !retail_duplicate_allowed(named, definition)
        {
            failures.push(format!(
                "{}:{}: duplicate command alias {} for {} (command name at {}:{})",
                definition.path,
                definition.line,
                definition.alias,
                definition.name,
                named.path,
                named.line
            ));

            continue;
        }

        if let Some(first) = aliases.get(&key)
            && first.name != definition.name
            && !retail_duplicate_allowed(first, definition)
        {
            failures.push(format!(
                "{}:{}: duplicate command alias {} for {} (first at {}:{})",
                definition.path,
                definition.line,
                definition.alias,
                definition.name,
                first.path,
                first.line
            ));

            continue;
        }

        aliases.entry(key).or_insert(definition);
    }
}

/// Returns whether duplicate retail rows are both non-runnable at distinct opcodes.
fn retail_duplicate_allowed(first: &Definition, second: &Definition) -> bool {
    first.unimplemented && second.unimplemented && first.opcode != second.opcode
}

/// Checks metadata, status, blocker, description and audit consistency.
fn check_metadata(definition: &Definition, failures: &mut Vec<String>) {
    if !definition.documentation.starts_with("https://") {
        failures.push(format!(
            "{}:{}: command {} needs an https documentation URL",
            definition.path, definition.line, definition.name
        ));
    }

    if definition.has_parameters && definition.status == "implemented" {
        failures.push(format!(
            "{}:{}: command {} declares fallback parameters on an implemented entry",
            definition.path, definition.line, definition.name
        ));
    }

    check_status_metadata(definition, failures);
    check_description(definition, failures);
    check_audit(definition, failures);
}

/// Validates status, scope, blocker and audit path shape consistency.
fn check_status_metadata(definition: &Definition, failures: &mut Vec<String>) {
    let valid = match definition.status {
        "parser" => {
            definition.scope == "parser"
                && definition.unimplemented
                && definition.blocker.is_none()
                && definition.parameters.is_empty()
        }
        "blocked" => {
            definition.scope != "parser"
                && definition.unimplemented
                && definition.blocker.as_deref().is_some_and(known_blocker)
        }
        "implemented" => {
            definition.scope != "parser"
                && !definition.unimplemented
                && definition.blocker.is_none()
        }
        "unused" => {
            definition.scope != "parser" && definition.unimplemented && definition.blocker.is_none()
        }
        _ => false,
    };

    if !valid {
        failures.push(format!(
            "{}:{}: command {} has inconsistent status, scope or blocker metadata",
            definition.path, definition.line, definition.name
        ));
    }
}

/// Returns whether a blocker identifier names a tracked prerequisite subsystem.
fn known_blocker(value: &str) -> bool {
    matches!(
        value,
        "inventory"
            | "quests"
            | "combat"
            | "ai"
            | "ui"
            | "renderer"
            | "audio"
            | "physics"
            | "world"
            | "settings"
            | "script"
            | "attachments"
            | "ownership"
            | "crime"
            | "progression"
            | "leveled_actors"
    )
}

/// Requires descriptions for console and implemented declarations.
fn check_description(definition: &Definition, failures: &mut Vec<String>) {
    let needs_description = definition.scope == "console" || definition.status == "implemented";

    if needs_description && definition.description.trim().is_empty() {
        failures.push(format!(
            "{}:{}: command {} needs a description",
            definition.path, definition.line, definition.name
        ));
    }
}

/// Validates owner and test audit path presence by status.
fn check_audit(definition: &Definition, failures: &mut Vec<String>) {
    if definition.status == "implemented" {
        let paths: Vec<&str> = definition.audit.split(';').collect();

        if paths.len() != 2 || paths.iter().any(|path| path.is_empty()) {
            failures.push(format!(
                "{}:{}: implemented command {} needs owner and test audit paths",
                definition.path, definition.line, definition.name
            ));
        }

        return;
    }

    if !definition.audit.is_empty() {
        failures.push(format!(
            "{}:{}: non-runnable command {} cannot declare audit paths",
            definition.path, definition.line, definition.name
        ));
    }
}

/// Verifies that every implemented audit path points at an existing file.
pub(super) fn check_audit_paths(root: &Path, definitions: &[Definition]) -> Vec<String> {
    let mut failures = Vec::new();

    for definition in definitions {
        if definition.status != "implemented" {
            continue;
        }

        for path in definition.audit.split(';') {
            if !root.join("crates").join(path).is_file() {
                failures.push(format!(
                    "{}:{}: command {} audit path {} does not exist",
                    definition.path, definition.line, definition.name, path
                ));
            }
        }
    }

    failures
}
