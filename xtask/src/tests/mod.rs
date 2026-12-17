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
