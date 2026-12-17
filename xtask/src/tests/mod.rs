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
