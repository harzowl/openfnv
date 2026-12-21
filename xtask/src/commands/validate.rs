//! Internal declaration consistency checks without an external table.

use std::collections::HashMap;
use std::path::Path;

use super::Definition;

#[path = "../../../crates/openfnv-obscript-derive/src/blockers.rs"]
mod blockers;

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
        let key = (
            definition.metadata.specification.scope,
            definition.metadata.specification.opcode,
        );

        if let Some(first) = seen.get(&key) {
            failures.push(format!(
                "{}:{}: duplicate {} opcode {} for {} (first at {}:{})",
                definition.location.path,
                definition.location.line,
                definition.metadata.specification.scope,
                definition.metadata.specification.opcode,
                definition.metadata.specification.name,
                first.location.path,
                first.location.line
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
        let key = (
            definition.metadata.specification.scope,
            definition.metadata.specification.name.to_ascii_lowercase(),
        );

        if let Some(first) = seen.get(&key)
            && !retail_duplicate_allowed(first, definition)
        {
            failures.push(format!(
                "{}:{}: duplicate command definition {} (first at {}:{})",
                definition.location.path,
                definition.location.line,
                definition.metadata.specification.name,
                first.location.path,
                first.location.line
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
        let spec = &definition.metadata.specification;
        let name_key = (spec.scope, spec.name.to_ascii_lowercase());

        names.entry(name_key).or_insert(definition);

        if spec.alias.is_empty() {
            continue;
        }

        let key = (spec.scope, spec.alias.to_ascii_lowercase());

        if let Some(named) = names.get(&key)
            && named.metadata.specification.name != spec.name
            && !retail_duplicate_allowed(named, definition)
        {
            failures.push(alias_conflict_message(definition, named, "command name"));

            continue;
        }

        if let Some(first) = aliases.get(&key)
            && first.metadata.specification.name != spec.name
            && !retail_duplicate_allowed(first, definition)
        {
            failures.push(alias_conflict_message(definition, first, "first"));

            continue;
        }

        aliases.entry(key).or_insert(definition);
    }
}

/// Formats one duplicate alias failure against its conflicting definition.
fn alias_conflict_message(
    definition: &Definition,
    first: &Definition,
    location_label: &str,
) -> String {
    let spec = &definition.metadata.specification;

    format!(
        "{}:{}: duplicate command alias {} for {} ({location_label} at {}:{})",
        definition.location.path,
        definition.location.line,
        spec.alias,
        spec.name,
        first.location.path,
        first.location.line
    )
}

/// Returns whether duplicate retail rows are both non-runnable at distinct opcodes.
fn retail_duplicate_allowed(first: &Definition, second: &Definition) -> bool {
    first.metadata.classification.lifecycle.unimplemented
        && second.metadata.classification.lifecycle.unimplemented
        && first.metadata.specification.opcode != second.metadata.specification.opcode
}

/// Checks metadata, status, blocker, description and audit consistency.
fn check_metadata(definition: &Definition, failures: &mut Vec<String>) {
    if !definition
        .metadata
        .specification
        .documentation
        .starts_with("https://")
    {
        failures.push(format!(
            "{}:{}: command {} needs an https documentation URL",
            definition.location.path,
            definition.location.line,
            definition.metadata.specification.name
        ));
    }

    if definition.metadata.classification.lifecycle.has_parameters
        && definition.metadata.classification.status.as_str() == "implemented"
    {
        failures.push(format!(
            "{}:{}: command {} declares fallback parameters on an implemented entry",
            definition.location.path,
            definition.location.line,
            definition.metadata.specification.name
        ));
    }

    check_status_metadata(definition, failures);
    check_description(definition, failures);
    check_audit(definition, failures);
}

/// Validates status, scope, blocker and audit path shape consistency.
fn check_status_metadata(definition: &Definition, failures: &mut Vec<String>) {
    let spec = &definition.metadata.specification;
    let classification = &definition.metadata.classification;
    let lifecycle = &classification.lifecycle;
    let parser = spec.scope == "parser";
    let known_blocker = lifecycle
        .blocker
        .as_deref()
        .is_some_and(blockers::is_known_blocker);
    let valid = match classification.status.as_str() {
        "parser" => {
            parser
                && lifecycle.unimplemented
                && lifecycle.blocker.is_none()
                && lifecycle.parameters.is_empty()
        }
        "blocked" => !parser && lifecycle.unimplemented && known_blocker,
        "implemented" => !parser && !lifecycle.unimplemented && lifecycle.blocker.is_none(),
        "unused" => !parser && lifecycle.unimplemented && lifecycle.blocker.is_none(),
        _ => false,
    };

    if !valid {
        failures.push(format!(
            "{}:{}: command {} has inconsistent status, scope or blocker metadata",
            definition.location.path, definition.location.line, spec.name
        ));
    }
}

/// Requires descriptions for console and implemented declarations.
fn check_description(definition: &Definition, failures: &mut Vec<String>) {
    let needs_description = definition.metadata.specification.scope == "console"
        || definition.metadata.classification.status.as_str() == "implemented";

    if needs_description
        && definition
            .metadata
            .specification
            .description
            .trim()
            .is_empty()
    {
        failures.push(format!(
            "{}:{}: command {} needs a description",
            definition.location.path,
            definition.location.line,
            definition.metadata.specification.name
        ));
    }
}

/// Validates owner and test audit path presence by status.
fn check_audit(definition: &Definition, failures: &mut Vec<String>) {
    if definition.metadata.classification.status.as_str() == "implemented" {
        let paths: Vec<&str> = definition
            .metadata
            .classification
            .lifecycle
            .audit
            .split(';')
            .collect();

        if paths.len() != 2 || paths.iter().any(|path| path.is_empty()) {
            failures.push(format!(
                "{}:{}: implemented command {} needs owner and test audit paths",
                definition.location.path,
                definition.location.line,
                definition.metadata.specification.name
            ));
        }

        return;
    }

    if !definition
        .metadata
        .classification
        .lifecycle
        .audit
        .is_empty()
    {
        failures.push(format!(
            "{}:{}: non-runnable command {} cannot declare audit paths",
            definition.location.path,
            definition.location.line,
            definition.metadata.specification.name
        ));
    }
}

/// Verifies that every implemented audit path points at an existing file.
pub(super) fn check_audit_paths(root: &Path, definitions: &[Definition]) -> Vec<String> {
    let mut failures = Vec::new();

    for definition in definitions {
        if definition.metadata.classification.status.as_str() != "implemented" {
            continue;
        }

        for path in definition
            .metadata
            .classification
            .lifecycle
            .audit
            .split(';')
        {
            if !root.join("crates").join(path).is_file() {
                failures.push(format!(
                    "{}:{}: command {} audit path {} does not exist",
                    definition.location.path,
                    definition.location.line,
                    definition.metadata.specification.name,
                    path
                ));
            }
        }
    }

    failures
}
