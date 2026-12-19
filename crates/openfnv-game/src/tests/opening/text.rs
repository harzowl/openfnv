//! Opening message entity expansion tests.

use openfnv_core::FormId;
use openfnv_data::{GameSetting, RecordKind};
use openfnv_world::World;

use crate::session::opening_text::resolve_message_text;

#[test]
fn expands_control_entities_and_normalizes_line_endings() {
    let mut world = World::new();
    let form = world
        .add_form(FormId::from_raw(0x800), RecordKind::GameSetting, 0)
        .expect("setting form");
    world
        .set_game_setting(
            form,
            GameSetting {
                editor_id: Some("sKBSpace".to_string()),
                data: b"Space\0".to_vec(),
            },
        )
        .expect("string setting");

    let text = "Use &-sUActnForward;&-sUActnSldleft;&-sUActnBack;&-sUActnSldright; to move.\r\n\
                To jump, &sUActnJump;. Press &sKBF; or &sKBSpace;.";

    assert_eq!(
        resolve_message_text(&world, text),
        "Use WASD to move.\nTo jump, Space. Press F or Space."
    );
}

#[test]
fn keeps_unknown_entities_and_plain_text() {
    let world = World::new();

    assert_eq!(
        resolve_message_text(&world, "A &unknownKey; and 5 < 6 & more"),
        "A &unknownKey; and 5 < 6 & more"
    );
}
