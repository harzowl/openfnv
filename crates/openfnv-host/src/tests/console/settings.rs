//! Console game-setting and INI command tests.

use super::super::*;
use crate::console::ConsoleState;
use crate::console::commands::execute_line_result;
use openfnv_render::RenderSettings;
use openfnv_settings::{Antialiasing, Settings};

/// Runs one console line and compares its status and emitted lines.
pub(super) fn assert_lines(
    line: &str,
    host: &mut SessionHost,
    settings: Option<&mut RenderSettings>,
    success: bool,
    expected: &[&str],
) {
    let result = execute_line_result(line, host, None, settings);

    assert_eq!(result.success, success, "{result:?}");

    let lines: Vec<&str> = result.lines.iter().map(String::as_str).collect();
    assert_eq!(lines, expected, "{result:?}");
}

/// Seeds typed game settings into one session world.
fn seed_game_settings(session: &mut Session) {
    session.with_world_mut(|world| {
        for (raw, name, data) in [
            (0x810, "fTestSpeed", 2.5f32.to_le_bytes().to_vec()),
            (0x811, "iTestCount", 7i32.to_le_bytes().to_vec()),
            (0x812, "bTestFlag", vec![0u8]),
            (0x813, "sTestText", b"before\0".to_vec()),
        ] {
            let form = world
                .add_form(FormId::from_raw(raw), RecordKind::GameSetting, 0)
                .expect("setting form");
            world
                .set_game_setting(
                    form,
                    openfnv_data::GameSetting {
                        editor_id: Some(name.to_string()),
                        data,
                    },
                )
                .expect("setting data");
        }
    });
}

/// Creates a temporary save app with seeded game settings and runs an action.
fn with_seeded_host(action: impl FnOnce(&mut SessionHost)) {
    let (mut app, _directory, _data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();
    seed_game_settings(host.session.as_mut().expect("session"));
    action(&mut host);
}

/// Creates a temporary save app with one loaded settings baseline and runs an action.
fn with_initial_settings(delay: f32, action: impl FnOnce(&mut SessionHost, &mut RenderSettings)) {
    let (mut app, _directory, _data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();
    let mut loaded = Settings::default();
    loaded.gameplay.quest_script_delay = delay;

    let mut settings = RenderSettings::new(loaded);
    action(&mut host, &mut settings);
}

#[test]
fn console_game_setting_commands_assign_typed_values() {
    with_seeded_host(|host| {
        assert_lines(
            "SetGS fTestSpeed 4.25",
            host,
            None,
            true,
            &["GameSetting fTestSpeed >> 4.25"],
        );
        assert_lines(
            "setgs itestcount 9",
            host,
            None,
            true,
            &["GameSetting iTestCount >> 9"],
        );
        assert_lines(
            "SetGameSetting sTestText updated",
            host,
            None,
            true,
            &["GameSetting sTestText >> updated"],
        );
        assert_lines(
            "SetGS bTestFlag 1",
            host,
            None,
            true,
            &["GameSetting bTestFlag >> 1"],
        );

        let session = host.session.as_ref().expect("session");
        session.with_world(|world| {
            assert_eq!(world.game_setting_float("fTestSpeed"), Some(4.25));
            assert_eq!(world.game_setting_int("iTestCount"), Some(9));
            assert_eq!(
                world.game_setting_value("sTestText"),
                Some(openfnv_data::GameSettingValue::String {
                    value: "updated".to_string()
                })
            );
        });
    });
}

#[test]
fn console_game_setting_commands_report_missing_names() {
    with_seeded_host(|host| {
        assert_lines(
            "SetGS fMissing 1",
            host,
            None,
            false,
            &["GameSetting fMissing >> NOT FOUND"],
        );
    });
}

#[test]
fn console_ini_commands_read_and_write_scalar_values() {
    with_initial_settings(8.0, |host, settings| {
        assert_lines(
            "GetINI \"fQuestScriptDelayTime:MAIN\"",
            host,
            Some(&mut *settings),
            true,
            &["INISetting fQuestScriptDelayTime:MAIN >> 8.00"],
        );
        assert_lines(
            "SetINI \"fQuestScriptDelayTime:MAIN\" 6.5",
            host,
            Some(&mut *settings),
            true,
            &["INISetting fQuestScriptDelayTime:MAIN >> 6.50"],
        );
        assert!((settings.settings().gameplay.quest_script_delay - 6.5).abs() < f32::EPSILON);
        assert_lines(
            "SetINI \"bPrecipitation:Weather\" 0",
            host,
            Some(&mut *settings),
            true,
            &["INISetting bPrecipitation:Weather >> 0"],
        );
        assert!(!settings.settings().graphics.effects.precipitation);
        assert_lines(
            "SetINI iMultiSample:Display 4",
            host,
            Some(&mut *settings),
            true,
            &["INISetting iMultiSample:Display >> 4"],
        );
        assert_eq!(
            settings.settings().graphics.antialiasing,
            Antialiasing::MsaaFour
        );
        assert_lines(
            "GetINI uGridsToLoad:General",
            host,
            Some(&mut *settings),
            true,
            &["INISetting uGridsToLoad:General >> 5"],
        );
    });
}

#[test]
fn console_ini_commands_report_missing_values_and_view() {
    with_initial_settings(5.0, |host, settings| {
        assert_lines(
            "GetINI fMissing:MAIN",
            host,
            Some(&mut *settings),
            false,
            &["INISetting fMissing:MAIN >> NOT FOUND"],
        );
        assert_lines(
            "SetINI fMissing:MAIN 1",
            host,
            Some(&mut *settings),
            false,
            &["INISetting fMissing:MAIN >> NOT FOUND"],
        );
        assert_lines(
            "GetINI bPrecipitation:Weather",
            host,
            None,
            false,
            &["Settings unavailable."],
        );
    });
}

#[test]
fn console_refresh_and_save_ini_snapshot_the_settings_view() {
    with_initial_settings(8.0, |host, settings| {
        assert_lines(
            "SetINI fQuestScriptDelayTime:MAIN 6.5",
            host,
            Some(&mut *settings),
            true,
            &["INISetting fQuestScriptDelayTime:MAIN >> 6.50"],
        );
        assert_lines("RefreshINI", host, Some(&mut *settings), true, &[]);
        assert!((settings.settings().gameplay.quest_script_delay - 8.0).abs() < f32::EPSILON);
        assert_lines(
            "SetINI fQuestScriptDelayTime:MAIN 9",
            host,
            Some(&mut *settings),
            true,
            &["INISetting fQuestScriptDelayTime:MAIN >> 9.00"],
        );
        assert_lines("SaveIniFiles", host, Some(&mut *settings), true, &[]);
        assert_lines(
            "SetINI fQuestScriptDelayTime:MAIN 15",
            host,
            Some(&mut *settings),
            true,
            &["INISetting fQuestScriptDelayTime:MAIN >> 15.00"],
        );
        assert_lines("RefreshINI", host, Some(&mut *settings), true, &[]);
        assert!((settings.settings().gameplay.quest_script_delay - 9.0).abs() < f32::EPSILON);
    });
}

/// Submits one console line in an app that already has the console open.
fn submit_line(app: &mut App, line: &str) {
    if !app.world().resource::<ConsoleState>().is_open() {
        press_key(app, KeyCode::Backquote);
    }

    super::send_text(app, line);
    press_key(app, KeyCode::Enter);
}

/// Returns whether the console output contains one exact line.
fn has_line(app: &App, expected: &str) -> bool {
    app.world()
        .resource::<ConsoleState>()
        .lines()
        .iter()
        .any(|line| line == expected)
}

/// Returns the live render settings resource.
fn live_settings(app: &App) -> &RenderSettings {
    app.world().resource::<RenderSettings>()
}

/// Returns the active session cell radius.
fn session_radius(app: &App) -> i32 {
    app.world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session")
        .cell_radius()
}

#[test]
fn console_set_ini_updates_settings_and_session() {
    let mut app = linked_app();

    submit_line(&mut app, "SetINI fQuestScriptDelayTime:MAIN 7");

    let delay = live_settings(&app).settings().gameplay.quest_script_delay;
    assert!((delay - 7.0).abs() < f32::EPSILON);
    assert!(has_line(
        &app,
        "INISetting fQuestScriptDelayTime:MAIN >> 7.00"
    ));

    submit_line(&mut app, "SetINI uGridsToLoad:General 7");
    advance(&mut app, 1.0 / 60.0);
    assert_eq!(
        live_settings(&app)
            .settings()
            .graphics
            .effects
            .grids_to_load,
        7
    );
    assert_eq!(session_radius(&app), 3);
}

#[test]
fn console_get_ini_and_refresh_restore_the_live_settings() {
    let mut app = linked_app();

    submit_line(&mut app, "SetINI uGridsToLoad:General 7");
    advance(&mut app, 1.0 / 60.0);
    submit_line(&mut app, "GetINI uGridsToLoad:General");
    assert!(has_line(&app, "INISetting uGridsToLoad:General >> 7"));

    submit_line(&mut app, "RefreshINI");
    advance(&mut app, 1.0 / 60.0);
    assert_eq!(
        live_settings(&app)
            .settings()
            .graphics
            .effects
            .grids_to_load,
        5
    );
    assert_eq!(session_radius(&app), 2);
}

#[test]
fn console_set_clock_is_not_overwritten_by_settings_apply() {
    let mut app = linked_app();

    submit_line(&mut app, "set gamehour to 18.5");
    advance(&mut app, 1.0 / 60.0);

    let hour = app
        .world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session")
        .game_hour()
        .hours();
    assert!((hour - 18.5).abs() < 1e-4);
}
