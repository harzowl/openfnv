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

fn boundary_messages(path: &str, source: &str) -> Vec<String> {
    let file: syn::File = syn::parse_str(source).expect("parse");

    boundaries::failures(&file, std::path::Path::new(path), false)
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

#[test]
fn boundary_rules_reject_public_implementation_constants() {
    let messages = boundary_messages(
        "crates/openfnv-core/src/lib.rs",
        "pub const DEFAULT_QUEUE: usize = 4;\npub struct Thing; impl Thing { pub const MAX_ITEMS: usize = 8; }\n",
    );

    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(
        messages
            .iter()
            .any(|message| message.contains("DEFAULT_QUEUE"))
    );
    assert!(messages.iter().any(|message| message.contains("MAX_ITEMS")));
}

#[test]
fn boundary_rules_allow_contract_constants_and_typed_identities() {
    let contract = boundary_messages(
        "crates/openfnv-save/src/codec.rs",
        "pub const VERSION: u32 = 2;\n",
    );
    let identity = boundary_messages(
        "crates/openfnv-core/src/units.rs",
        "pub struct Seconds; impl Seconds { pub const ZERO: Self = Self; }\n",
    );
    let signature = boundary_messages(
        "crates/openfnv-formats-esm/src/record/signature.rs",
        "pub struct Signature; impl Signature { pub const TES4: Self = Self; }\n",
    );

    assert!(contract.is_empty(), "{contract:?}");
    assert!(identity.is_empty(), "{identity:?}");
    assert!(signature.is_empty(), "{signature:?}");
}

#[test]
fn boundary_rules_reject_public_service_constructors_without_builders() {
    let messages = boundary_messages(
        "crates/example/src/lib.rs",
        "pub struct JobQueue; impl JobQueue { pub fn new(response_capacity: usize) {} }\n#[bon::bon] impl JobQueue { #[builder] pub fn operator() {} }\n",
    );

    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("JobQueue::new"), "{}", messages[0]);
}

#[test]
fn boundary_rules_require_substantive_allowlist_reasons() {
    assert!(
        boundaries::allowlist_failures().is_empty(),
        "{:?}",
        boundaries::allowlist_failures()
    );
    assert!(boundaries::reason_is_substantive(
        "Fallout ESM LAND format: 33x33 height-field grid shared by parsers, terrain meshes and collision."
    ));
    assert!(!boundaries::reason_is_substantive("needed"));
    assert!(!boundaries::reason_is_substantive(""));
}
