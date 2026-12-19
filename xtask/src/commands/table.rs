//! Retail table comparison for command definitions.

use std::collections::HashMap;

use super::{COMMAND_TABLE, Definition};

/// One row parsed from the retail command metadata table.
struct TableRow {
    /// Retail table scope: `console` or `script`.
    scope: &'static str,

    /// Retail opcode.
    opcode: u16,

    /// Canonical command name.
    name: String,

    /// Whether the command requires an owning reference.
    requires_reference: bool,

    /// Audit status string from the table.
    status: String,
}

/// Verifies definitions against the retail table and rejects duplicates.
pub(super) fn check_against_table(definitions: &[Definition], table_text: &str) -> Vec<String> {
    let table = parse_table(table_text);
    let by_name = table_by_name(&table);
    let mut failures = duplicate_failures(definitions);

    for definition in definitions {
        check_definition(definition, &by_name, &mut failures);
    }

    check_implemented_coverage(&table, definitions, &mut failures);

    failures
}

/// Indexes table rows by canonical name.
fn table_by_name(table: &[TableRow]) -> HashMap<&str, &TableRow> {
    table.iter().map(|row| (row.name.as_str(), row)).collect()
}

/// Finds command names defined more than once.
fn duplicate_failures(definitions: &[Definition]) -> Vec<String> {
    let mut seen: HashMap<&str, &Definition> = HashMap::new();
    let mut failures = Vec::new();

    for definition in definitions {
        if let Some(first) = seen.get(definition.name.as_str()) {
            failures.push(format!(
                "{}:{}: duplicate command definition {} (first at {}:{})",
                definition.path, definition.line, definition.name, first.path, first.line
            ));
        } else {
            seen.insert(definition.name.as_str(), definition);
        }
    }

    failures
}

/// Checks one definition against its table row.
fn check_definition(
    definition: &Definition,
    table: &HashMap<&str, &TableRow>,
    failures: &mut Vec<String>,
) {
    let Some(row) = table.get(definition.name.as_str()) else {
        failures.push(format!(
            "{}:{}: command {} is not in the retail table",
            definition.path, definition.line, definition.name
        ));

        return;
    };

    check_identity(definition, row, failures);
    check_owner(definition, row, failures);
    check_implemented_state(definition, row, failures);
}

/// Checks scope, opcode and table name identity.
fn check_identity(definition: &Definition, row: &TableRow, failures: &mut Vec<String>) {
    if row.scope != definition.scope {
        failures.push(format!(
            "{}:{}: command {} scope {} does not match retail table {}",
            definition.path, definition.line, definition.name, definition.scope, row.scope
        ));
    }

    if row.opcode != definition.opcode {
        failures.push(format!(
            "{}:{}: command {} opcode {} does not match retail table {}",
            definition.path, definition.line, definition.name, definition.opcode, row.opcode
        ));
    }
}

/// Checks owner requirement against the table row.
fn check_owner(definition: &Definition, row: &TableRow, failures: &mut Vec<String>) {
    if row.requires_reference != definition.owner {
        failures.push(format!(
            "{}:{}: command {} owner requirement {} does not match retail table {}",
            definition.path,
            definition.line,
            definition.name,
            definition.owner,
            row.requires_reference
        ));
    }
}

/// Rejects an unimplemented declaration for an implemented table row.
fn check_implemented_state(definition: &Definition, row: &TableRow, failures: &mut Vec<String>) {
    if definition.unimplemented && row.status == "implemented" {
        failures.push(format!(
            "{}:{}: command {} is unimplemented but the retail table marks it implemented",
            definition.path, definition.line, definition.name
        ));
    }
}

/// Requires every implemented table row to have a runnable definition.
fn check_implemented_coverage(
    table: &[TableRow],
    definitions: &[Definition],
    failures: &mut Vec<String>,
) {
    for row in table {
        let covered = definitions
            .iter()
            .any(|definition| definition.name == row.name && !definition.unimplemented);

        if row.status == "implemented" && !covered {
            failures.push(format!(
                "{COMMAND_TABLE}: implemented command {} has no canonical command definition",
                row.name
            ));
        }
    }
}

/// Parses the retail metadata rows needed for command-definition checks.
fn parse_table(text: &str) -> Vec<TableRow> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(parse_row)
        .collect()
}

/// Parses one tab-separated metadata row.
fn parse_row(line: &str) -> Option<TableRow> {
    let fields: Vec<&str> = line.split('\t').collect();

    if fields.len() < 10 {
        return None;
    }

    let scope = match fields[0] {
        "C" => "console",
        "S" => "script",
        _ => return None,
    };
    let opcode = fields[1].parse::<u16>().ok()?;

    Some(TableRow {
        scope,
        opcode,
        name: unescape(fields[2]),
        requires_reference: fields[5] == "1",
        status: fields[7].to_string(),
    })
}

/// Unescapes the small metadata escape set used by command names.
fn unescape(value: &str) -> String {
    value
        .replace("\\t", "\t")
        .replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\\\", "\\")
}
