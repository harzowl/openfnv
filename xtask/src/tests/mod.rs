use super::*;

fn api_messages(source: &str) -> Vec<String> {
    let file: syn::File = syn::parse_str(source).expect("parse");

    api::ApiVisitor::collect(&file, false)
        .into_violations()
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

#[test]
fn api_rules_reject_role_copies_and_bare_unit_parameters() {
    let messages = api_messages(
        "pub struct NodePosition { pub x: f32 }\npub struct WeatherColor { red: u8, green: u8, blue: u8, alpha: u8 }\npub struct Bad { velocity: Position }\npub fn wait(delay: f32) {}\npub fn at(hour: f32) {}\npub fn drive(move_speed: f32) {}\n",
    );

    assert!(
        messages
            .iter()
            .any(|message| message.contains("copies a geometry role"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("must take Seconds"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("must take GameTime"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("must take GameUnitsPerSecond"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("uses Position for a non-position role"))
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("duplicates a shared color layout"))
    );
}

fn boundary_messages(source: &str) -> Vec<String> {
    let file: syn::File = syn::parse_str(source).expect("parse");

    boundaries::BoundaryVisitor::collect(&file, false)
        .into_violations()
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

#[test]
fn boundary_rules_reject_free_public_constants() {
    let messages = boundary_messages(
        "pub const VERSION: u32 = 2;\npub struct Thing; impl Thing { pub const MAX_ITEMS: usize = 8; }\n",
    );

    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages.iter().any(|message| message.contains("VERSION")));
    assert!(messages.iter().any(|message| message.contains("MAX_ITEMS")));
}

#[test]
fn boundary_rules_allow_type_owned_identities() {
    let identities = boundary_messages(
        "pub struct Seconds; impl Seconds { pub const ZERO: Self = Self; }\npub struct Signature; impl Signature { pub const TES4: Self = Self; }\npub struct Settings; impl Settings { pub const SECTIONS: &'static [()] = &[]; }\n",
    );

    assert!(identities.is_empty(), "{identities:?}");
}

#[test]
fn boundary_rules_reject_public_service_constructors_without_builders() {
    let messages = boundary_messages(
        "pub struct JobQueue; impl JobQueue { pub fn new(response_capacity: usize) {} }\n#[bon::bon] impl JobQueue { #[builder] pub fn operator() {} }\n",
    );

    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("JobQueue::new"), "{}", messages[0]);
}

fn definition_source(attributes: &str, name: &str) -> String {
    format!("#[derive(Debug, ObscriptCommand)]\n#[command({attributes})]\nstruct {name} {{}}\n")
}

fn show_definition() -> String {
    definition_source(
        "console, opcode = 256, name = \"Show\", description = \"Show a value.\", docs = \"https://example.test/Show\", audit = \"owner;test\"",
        "Show",
    )
}

fn blocked_definition(
    opcode: u16,
    name: &str,
    alias: &str,
    description: &str,
    documentation: &str,
    blocker: &str,
) -> String {
    definition_source(
        &format!(
            "console, opcode = {opcode}, name = \"{name}\", alias = \"{alias}\", description = \"{description}\", docs = \"{documentation}\", unimplemented, blocked = {blocker}"
        ),
        name,
    )
}

fn scan_source(source: &str) -> commands::Scan {
    let mut scan = commands::Scan::default();

    commands::scan_file("crates/example/src/lib.rs", source, &mut scan);

    scan
}

#[test]
fn command_check_rejects_parallel_registration_paths() {
    for (source, expected) in [
        (
            "fn register() { HandlerRegistration::new(\"Show\", show); }",
            "parallel HandlerRegistration",
        ),
        (
            "handler!(show, \"Show\", |invocation, context| {});",
            "parallel command handler macro",
        ),
        (
            "inventory::submit! { crate::Registration::new() }",
            "direct inventory registration",
        ),
    ] {
        let scan = scan_source(source);

        assert!(
            scan.failures
                .iter()
                .any(|failure| failure.contains(expected)),
            "{source:?} -> {:?}",
            scan.failures
        );
    }
}

#[test]
fn command_check_accepts_canonical_definitions() {
    let scan = scan_source(&show_definition());

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
    assert_eq!(scan.definitions.len(), 1);
    assert_eq!(scan.definitions[0].metadata.specification.name, "Show");
    assert_eq!(scan.definitions[0].metadata.specification.scope, "console");
    assert_eq!(scan.definitions[0].metadata.specification.opcode, 256);
    assert_eq!(scan.definitions[0].metadata.specification.alias, "");
    assert_eq!(
        scan.definitions[0].metadata.classification.status.as_str(),
        "implemented"
    );
    assert!(commands::validate_definitions(&scan.definitions).is_empty());
}

fn validation_failures(source: &str) -> Vec<String> {
    let scan = scan_source(source);

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);

    commands::validate_definitions(&scan.definitions)
}

fn assert_failure(failures: &[String], needle: &str) {
    assert!(
        failures.iter().any(|failure| failure.contains(needle)),
        "missing {needle:?} in {failures:?}"
    );
}

#[test]
fn command_check_rejects_duplicate_and_inconsistent_definitions() {
    let duplicate = format!(
        "{}{}",
        show_definition(),
        show_definition().replace("opcode = 256", "opcode = 257")
    );
    let failures = validation_failures(&duplicate);

    assert_failure(&failures, "duplicate command definition Show");

    let duplicate_code = format!(
        "{}{}",
        show_definition(),
        show_definition().replace("name = \"Show\"", "name = \"ShowTwo\"")
    );
    let failures = validation_failures(&duplicate_code);

    assert_failure(&failures, "duplicate console opcode 256");
}

#[test]
fn command_check_rejects_metadata_and_status_mismatches() {
    let malformed = definition_source(
        "console, opcode = 256, name = \"Show\", description = \"\", docs = \"http://example.test/Show\", audit = \"owner\", unimplemented, unused",
        "Show",
    );
    let failures = validation_failures(&malformed);

    assert_failure(&failures, "needs an https documentation URL");
    assert_failure(&failures, "needs a description");
    assert_failure(&failures, "cannot declare audit paths");

    let contradictory = scan_source(&definition_source(
        "console, opcode = 256, name = \"Show\", docs = \"https://example.test/Show\", blocked = renderer, unused",
        "Show",
    ));

    assert!(
        contradictory
            .failures
            .iter()
            .any(|failure| failure.contains("blocked and unused commands must be unimplemented")),
        "{:?}",
        contradictory.failures
    );
}

/// Asserts that a scanned toggle declaration keeps its blocked metadata.
fn assert_blocked_toggle_declaration(scan: &commands::Scan) {
    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
    assert!(
        scan.definitions[0]
            .metadata
            .classification
            .lifecycle
            .unimplemented
    );
    assert_eq!(
        scan.definitions[0].metadata.classification.status.as_str(),
        "blocked"
    );
    assert_eq!(
        scan.definitions[0]
            .metadata
            .classification
            .lifecycle
            .blocker
            .as_deref(),
        Some("renderer")
    );
    assert_eq!(
        scan.definitions[0]
            .metadata
            .classification
            .lifecycle
            .parameters
            .len(),
        1
    );
    assert!(commands::validate_definitions(&scan.definitions).is_empty());
}

#[test]
fn command_check_rejects_unimplemented_declarations_with_runnable_impl() {
    let blocked = definition_source(
        "console, opcode = 263, name = \"ToggleCollisionGeometry\", description = \"Show collision geometry.\", docs = \"https://example.test/TCG\", unimplemented, blocked = renderer, parameters = [(0, 0, \"String\")]",
        "ToggleCollisionGeometry",
    );
    let scan = scan_source(&blocked);

    assert_blocked_toggle_declaration(&scan);

    let runnable = scan_source(&format!(
        "{blocked}impl ExecuteConsoleCommand for ToggleCollisionGeometry {{}}\n"
    ));

    assert!(
        runnable.failures.iter().any(|failure| failure
            .contains("unimplemented command ToggleCollisionGeometry has a runnable")),
        "{:?}",
        runnable.failures
    );
}

#[test]
fn command_check_allows_retail_duplicate_names_and_aliases() {
    let definitions = [
        blocked_definition(
            273,
            "ShowScenegraph",
            "SSG",
            "Scene graph.",
            "https://example.test/SSG",
            "renderer",
        ),
        blocked_definition(
            274,
            "ShowScenegraph",
            "SFSG",
            "Scene graph focused.",
            "https://example.test/SFSG",
            "renderer",
        ),
        blocked_definition(
            275,
            "ShowRepairMenu",
            "srm",
            "Show repair menu.",
            "https://example.test/SRM",
            "ui",
        ),
        blocked_definition(
            276,
            "ShowRouletteMenu",
            "srm",
            "Show roulette menu.",
            "https://example.test/SRoulette",
            "ui",
        ),
    ]
    .concat();

    assert!(validation_failures(&definitions).is_empty());
}

#[test]
fn command_check_rejects_runnable_alias_collisions() {
    let duplicate_source = show_definition()
        .replace("opcode = 256", "opcode = 257")
        .replace("name = \"Show\"", "name = \"ShowOther\", alias = \"Show\"");
    let failures = validation_failures(&format!("{}{duplicate_source}", show_definition()));

    assert_failure(&failures, "duplicate command alias Show");
}

#[test]
fn command_check_rejects_fallback_parameters_on_implemented_commands() {
    let source = show_definition().replace(
        "audit = \"owner;test\"",
        "audit = \"owner;test\", parameters = [(0, 0, \"Value\")]",
    );
    let failures = validation_failures(&source);

    assert_failure(
        &failures,
        "declares fallback parameters on an implemented entry",
    );
}

#[test]
fn command_check_rejects_missing_documentation_and_audit_paths() {
    let source = definition_source(
        "console, opcode = 256, name = \"Show\", description = \"Show a value.\"",
        "Show",
    );
    let failures = validation_failures(&source);

    assert_failure(&failures, "needs an https documentation URL");
    assert_failure(&failures, "needs owner and test audit paths");
}

#[test]
fn command_check_ignores_test_only_sources() {
    let scan = scan_source(
        "#[cfg(test)]\nmod tests {\n    fn fixture() { handler!(show, \"Show\", |_, _| {}); }\n}\n",
    );

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
}
