//! Console script primitive command tests.

use bevy::prelude::App;
use openfnv_core::FormId;
use openfnv_data::{Global, GlobalKind, RecordKind};

use super::console_settings::assert_lines;
use super::{app_with_session, flat_cell};
use crate::SessionHost;
use openfnv_game::Session;

/// Builds an app with seeded typed globals in the session world.
fn app_with_globals() -> App {
    let (mut world, cell_id) = flat_cell();

    for (raw, name, kind, value) in [
        (0x810, "sShort", GlobalKind::Short, -12.9),
        (0x811, "lLong", GlobalKind::Long, 1234.7),
        (0x812, "fFloat", GlobalKind::Float, 2.5),
        (0x813, "xOther", GlobalKind::Other, 9.0),
    ] {
        let form = world
            .add_form(FormId::from_raw(raw), RecordKind::Global, 0)
            .expect("global form");
        world
            .set_global(
                form,
                Global {
                    editor_id: Some(name.to_string()),
                    kind,
                    value,
                },
            )
            .expect("global data");
    }

    app_with_session(Session::new(world, cell_id, 2).expect("session"))
}

#[test]
fn console_show_prints_floats_with_four_decimals() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines("Show 12.5", &mut host, None, true, &["Value = 12.5000"]);
    assert_lines("TST -2.25", &mut host, None, true, &["Value = -2.2500"]);
    assert_lines("Show", &mut host, None, false, &["Usage: Show <Float>"]);
    assert_lines(
        "Show nope",
        &mut host,
        None,
        false,
        &["Invalid numeric value."],
    );
}

#[test]
fn console_show_vars_lists_globals_in_insertion_order() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    let expected = [
        "--- Global Variables -----------------------------",
        "GameHour = 10.0000",
        "GameDaysPassed = 0.0000",
        "sShort = -12",
        "lLong = 1234",
        "fFloat = 2.5000",
    ];

    assert_lines("ShowVars", &mut host, None, true, &expected);
    assert_lines("player->sv", &mut host, None, true, &expected);
}

#[test]
fn console_show_vars_keeps_order_when_a_global_changes() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();
    let session = host.session.as_mut().expect("session");

    session.with_world_mut(|world| {
        let form = world
            .global_form_by_editor_id("sShort")
            .and_then(|id| world.form(id))
            .expect("sShort form");
        world
            .set_global(
                form,
                Global {
                    editor_id: Some("sShort".to_string()),
                    kind: GlobalKind::Short,
                    value: -13.7,
                },
            )
            .expect("update");
    });

    let expected = [
        "--- Global Variables -----------------------------",
        "GameHour = 10.0000",
        "GameDaysPassed = 0.0000",
        "sShort = -13",
        "lLong = 1234",
        "fFloat = 2.5000",
    ];

    assert_lines("sv", &mut host, None, true, &expected);
}

#[test]
fn console_toggle_scripts_flips_session_script_processing() {
    let mut app = app_with_globals();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines(
        "tscr",
        &mut host,
        None,
        true,
        &["Script processing disabled."],
    );
    assert!(
        !host
            .session
            .as_ref()
            .expect("session")
            .script_processing_enabled()
    );

    assert_lines(
        "ToggleScripts",
        &mut host,
        None,
        true,
        &["Script processing enabled."],
    );
    assert!(
        host.session
            .as_ref()
            .expect("session")
            .script_processing_enabled()
    );
}
