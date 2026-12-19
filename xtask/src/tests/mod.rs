use super::*;

fn api_messages(source: &str) -> Vec<String> {
    let file: syn::File = syn::parse_str(source).expect("parse");

    api::failures(&file, false)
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

    boundaries::failures(&file, false)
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

const COMMAND_TABLE_FIXTURE: &str = "C\t256\tShow\t\tShow a value\t0\thttps://example.test/Show\timplemented\t\towner\t0\t0\tFloat\nC\t263\tToggleCollisionGeometry\t\tShow collision geometry\t0\thttps://example.test/TCG\tblocked\trenderer\t\nS\t4117\tSkipAnim\t\t\t1\thttps://example.test/SkipAnim\tblocked\trenderer\t\n";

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
    let scan = scan_source(
        "#[derive(Debug, ObscriptCommand)]\n#[command(console, opcode = 256, name = \"Show\")]\nstruct Show { #[arg(number)] value: f64 }\n",
    );

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
    assert_eq!(scan.definitions.len(), 1);
    assert_eq!(scan.definitions[0].name, "Show");
    assert_eq!(scan.definitions[0].scope, "console");
    assert_eq!(scan.definitions[0].opcode, 256);
    assert!(commands::check_against_table(&scan.definitions, COMMAND_TABLE_FIXTURE).is_empty());
}

#[test]
fn command_check_rejects_duplicate_and_missing_definitions() {
    let duplicate = scan_source(
        "#[derive(Debug, ObscriptCommand)]\n#[command(console, opcode = 256, name = \"Show\")]\nstruct ShowOne { #[arg(number)] value: f64 }\n#[derive(Debug, ObscriptCommand)]\n#[command(console, opcode = 256, name = \"Show\")]\nstruct ShowTwo { #[arg(number)] value: f64 }\n",
    );
    let failures = commands::check_against_table(&duplicate.definitions, COMMAND_TABLE_FIXTURE);

    assert!(
        failures
            .iter()
            .any(|failure| failure.contains("duplicate command definition Show")),
        "{failures:?}"
    );

    let missing = commands::check_against_table(&[], COMMAND_TABLE_FIXTURE);

    assert!(
        missing.iter().any(|failure| failure
            .contains("implemented command Show has no canonical command definition")),
        "{missing:?}"
    );
}

#[test]
fn command_check_allows_unimplemented_declarations_without_runnable_impl() {
    let table = "C\t263\tToggleCollisionGeometry\t\tShow collision geometry\t0\thttps://example.test/TCG\tblocked\trenderer\t\n";
    let scan = scan_source(
        "#[derive(Debug, ObscriptCommand)]\n#[command(console, opcode = 263, name = \"ToggleCollisionGeometry\", unimplemented)]\nstruct ToggleCollisionGeometry {}\n",
    );

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
    assert!(scan.definitions[0].unimplemented);
    assert!(commands::check_against_table(&scan.definitions, table).is_empty());

    let runnable = scan_source(
        "#[derive(Debug, ObscriptCommand)]\n#[command(console, opcode = 263, name = \"ToggleCollisionGeometry\", unimplemented)]\nstruct ToggleCollisionGeometry {}\nimpl ExecuteConsoleCommand for ToggleCollisionGeometry {}\n",
    );

    assert!(
        runnable.failures.iter().any(|failure| failure
            .contains("unimplemented command ToggleCollisionGeometry has a runnable")),
        "{:?}",
        runnable.failures
    );
}

#[test]
fn command_check_ignores_test_only_sources() {
    let scan = scan_source(
        "#[cfg(test)]\nmod tests {\n    fn fixture() { handler!(show, \"Show\", |_, _| {}); }\n}\n",
    );

    assert!(scan.failures.is_empty(), "{:?}", scan.failures);
}
