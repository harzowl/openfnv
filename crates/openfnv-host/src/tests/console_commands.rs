//! Console command parsing, metadata, help and dispatch tests.

use super::*;
use crate::console::commands::execute_line;

#[test]
fn console_commands_replace_the_debug_controls() {
    let (mut app, _directory, data) = save_app();
    let saves = data.saves_directory();
    let data_clone = data.clone();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(execute_line("set gamehour to 18.5", &mut host, None).is_empty());

    let session = host.session.as_ref().expect("session");
    assert!((session.game_hour().hours() - 18.5).abs() < 1e-4);

    assert!(execute_line("setav speedmult 200", &mut host, None).is_empty());
    assert!((host.session.as_ref().expect("session").move_speed() - 616.0).abs() < 0.01);

    assert!(execute_line("tcl", &mut host, None).is_empty());
    assert!(host.session.as_ref().expect("session").is_flying());
    assert!(execute_line("tcl", &mut host, None).is_empty());
    assert!(!host.session.as_ref().expect("session").is_flying());

    let position = execute_line("player.getpos x", &mut host, None);
    assert_eq!(position.len(), 1);
    assert!(position[0].starts_with("x = "), "{position:?}");

    let angle = execute_line("player.getangle z", &mut host, None);
    assert!(angle[0].starts_with("z = "), "{angle:?}");

    let unknown = execute_line("nonesuch", &mut host, None);
    assert_eq!(unknown, ["Script command \"nonesuch\" not found."]);

    assert!(execute_line("save quicktest", &mut host, Some(&data_clone)).is_empty());
    assert!(saves.join("quicktest.ofsave").is_file());

    assert!(execute_line("set gamehour to 3", &mut host, None).is_empty());
    assert!(execute_line("load quicktest", &mut host, Some(&data_clone)).is_empty());
    assert!((host.session.as_ref().expect("session").game_hour().hours() - 18.5).abs() < 1e-4);
}

#[test]
fn console_command_names_are_case_insensitive() {
    let (mut app, _directory, _data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(execute_line("SET GAMEHOUR TO 6", &mut host, None).is_empty());

    let hour = host.session.as_ref().expect("session").game_hour().hours();
    assert!((hour - 6.0).abs() < 1e-4);

    assert!(execute_line("TCL", &mut host, None).is_empty());
    assert!(host.session.as_ref().expect("session").is_flying());

    let position = execute_line("PLAYER.GETPOS x", &mut host, None);
    assert!(position[0].starts_with("x = "), "{position:?}");

    let unknown = execute_line("NoSuch", &mut host, None);
    assert_eq!(unknown, ["Script command \"NoSuch\" not found."]);
}

#[test]
fn console_metadata_comes_from_retail_command_table() {
    let table = openfnv_obscript::command_table();

    assert_eq!(table.console_commands().count(), 205);
    assert_eq!(table.script_commands().count(), 640);
    assert_eq!(table.parser_keywords().count(), 16);

    let setav = table.find("SetAV").expect("SetActorValue entry");
    assert_eq!(setav.name, "SetActorValue");
    assert_eq!(setav.opcode, 0x100f);
    assert!(setav.requires_reference);
    assert_eq!(setav.syntax(), "SetActorValue <Actor Value> <Amount>");

    let weather = table.find("fw").expect("ForceWeather entry");
    assert_eq!(weather.name, "ForceWeather");
    assert!(!weather.requires_reference);

    let help = table.find_console("help").expect("Help entry");
    assert_eq!(help.syntax(), "Help [<String>] [<Integer>]");
}

#[test]
fn console_parser_uses_table_metadata_aliases_and_reference_prefixes() {
    let (mut app, _directory, data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(execute_line("player.SetAV speedmult, 150", &mut host, None).is_empty());
    assert!((host.session.as_ref().expect("session").move_speed() - 462.0).abs() < 0.01);

    let weather = execute_line("FW NoSuchWeather", &mut host, None);
    assert_eq!(weather, ["Weather not found: NoSuchWeather"]);

    let usage = execute_line("player.GetPos", &mut host, None);
    assert_eq!(usage, ["Usage: GetPos <Axis>"]);

    let unknown_ref = execute_line("deadbeef.getpos x", &mut host, None);
    assert_eq!(unknown_ref, ["Unknown reference: deadbeef"]);

    let unimplemented = execute_line("PlayGroup Test 1", &mut host, None);
    assert_eq!(unimplemented, ["Command \"PlayGroup\" is not implemented."]);

    let save_usage = execute_line("save", &mut host, Some(&data));
    assert_eq!(save_usage, ["Usage: SaveGame <Name> [<Index>]"]);
}

#[test]
fn console_help_uses_retail_table_entries_and_filters() {
    let (mut app, _directory, _data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    let lines = execute_line("help", &mut host, None);
    assert_eq!(
        lines.first().map(String::as_str),
        Some("----CONSOLE COMMANDS--------------------")
    );
    assert!(
        lines
            .iter()
            .any(|line| line == "ToggleCollision (TCL) -> Toggle collision (no clipping).")
    );
    assert!(lines.iter().any(|line| {
        line == "SetActorValue (SetAV) -> Set an actor value. [player.setav luck, 75]"
    }));
    assert!(
        lines
            .iter()
            .any(|line| line == "----SCRIPT FUNCTIONS--------------------")
    );

    let filtered = execute_line("help ForceWeather", &mut host, None);
    assert!(filtered.iter().any(|line| {
        line == "ForceWeather (fw) -> Forces the active weather to the specified type, without transition."
    }));
    assert!(
        !filtered
            .iter()
            .any(|line| line.starts_with("ToggleCollision (TCL)"))
    );
    assert!(
        filtered
            .iter()
            .any(|line| line == "----GAME SETTINGS--------------------")
    );
}

#[test]
fn console_handlers_match_command_table_entries() {
    use openfnv_obscript::{CommandStatus, command_table};

    let table = command_table();
    let handlers = openfnv_obscript::registered_console_commands();
    let script_commands = openfnv_obscript::registered_script_commands();
    let mut unique = handlers.clone();

    unique.sort_unstable();
    unique.dedup();

    assert_eq!(unique.len(), handlers.len());

    for name in handlers.iter().chain(script_commands.iter()) {
        let entry = table.find(name).expect("registered command");

        assert_eq!(entry.name, *name);
        assert_eq!(entry.status, CommandStatus::Implemented);
    }

    for entry in table.commands() {
        match entry.status {
            CommandStatus::Implemented => {
                assert!(
                    handlers.contains(&entry.name.as_str())
                        || script_commands.contains(&entry.name.as_str()),
                    "implemented command {} has no registration",
                    entry.name
                );
            }
            CommandStatus::Blocked => assert!(entry.blocker.is_some()),
            CommandStatus::Unused | CommandStatus::Parser => assert!(entry.blocker.is_none()),
        }
    }
}

#[test]
fn console_weather_commands_use_table_aliases_and_session_weather() {
    let (mut world, cell_id) = flat_cell();
    let weather_handle = world
        .add_form(FormId::from_raw(0x120), RecordKind::Weather, 0)
        .expect("weather form");
    let weather = openfnv_data::Weather {
        editor_id: Some("TestRain".to_string()),
        ..Default::default()
    };
    world
        .set_weather(weather_handle, weather)
        .expect("weather data");

    let session = Session::new(world, cell_id, 2).expect("session");
    let mut app = app_with_session(session);
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(execute_line("fw TestRain", &mut host, None).is_empty());
    assert_eq!(
        host.session
            .as_ref()
            .expect("session")
            .weather_frame()
            .current,
        Some(weather_handle)
    );

    assert!(execute_line("rwo", &mut host, None).is_empty());
    assert!(execute_line("SW TestRain 1", &mut host, None).is_empty());
    assert_eq!(
        execute_line("sw Missing", &mut host, None),
        ["Weather not found: Missing"]
    );
    assert!(execute_line("sw TestRain 2", &mut host, None).is_empty());
    assert!(execute_line("setweather TestRain 0", &mut host, None).is_empty());
    assert!(execute_line("releaseWeatheroverride", &mut host, None).is_empty());
}

#[test]
fn console_commands_report_success_and_failure_status() {
    let (mut app, _directory, data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(crate::console::commands::execute_line_result("help", &mut host, None, None).success);
    assert!(
        !crate::console::commands::execute_line_result("nonesuch", &mut host, None, None).success
    );
    assert!(crate::console::commands::execute_line_result("tgm", &mut host, None, None).success);
    assert!(
        !crate::console::commands::execute_line_result("fw Missing", &mut host, None, None).success
    );
    assert!(
        !crate::console::commands::execute_line_result("player.GetPos", &mut host, None, None)
            .success
    );
    assert!(
        crate::console::commands::execute_line_result(
            "save quicktest",
            &mut host,
            Some(&data),
            None
        )
        .success
    );
}

fn definition_mismatches(
    definition: &openfnv_obscript::CommandDefinition,
    entry: &openfnv_obscript::CommandInfo,
) -> Vec<String> {
    use openfnv_obscript::CommandStatus;

    let name = &definition.name;
    let mut failures = Vec::new();

    if entry.name != *name {
        failures.push(format!("{name}: canonical table name is {}", entry.name));
    }

    if entry.scope != definition.scope {
        failures.push(format!("{name}: scope or console table mismatch"));
    }

    if entry.opcode != definition.opcode {
        failures.push(format!(
            "{name}: opcode {} != table {}",
            definition.opcode, entry.opcode
        ));
    }

    if entry.requires_reference != definition.owner {
        failures.push(format!("{name}: owner flag differs from retail table"));
    }

    if definition.unimplemented && entry.status == CommandStatus::Implemented {
        failures.push(format!(
            "{name}: unimplemented declaration for implemented row"
        ));
    }

    failures
}

fn argument_mismatches(
    definition: &openfnv_obscript::CommandDefinition,
    entry: &openfnv_obscript::CommandInfo,
) -> Vec<String> {
    if entry.parameters.len() != definition.arguments.len() {
        return vec![format!(
            "{}: {} arguments != table {}",
            definition.name,
            definition.arguments.len(),
            entry.parameters.len()
        )];
    }

    definition
        .arguments
        .iter()
        .zip(&entry.parameters)
        .enumerate()
        .filter(|(_, (derived, table))| derived.optional != table.optional)
        .map(|(index, (derived, table))| {
            format!(
                "{} argument {index} {}: optional {} != table {}",
                definition.name, derived.name, derived.optional, table.optional
            )
        })
        .collect()
}

fn coverage_mismatches(
    definitions: &[openfnv_obscript::CommandDefinition],
    table: &openfnv_obscript::CommandTable,
) -> Vec<String> {
    table
        .commands()
        .iter()
        .filter(|entry| entry.status == openfnv_obscript::CommandStatus::Implemented)
        .filter(|entry| {
            !definitions
                .iter()
                .any(|definition| definition.name == entry.name && !definition.unimplemented)
        })
        .map(|entry| format!("{}: implemented row has no runnable definition", entry.name))
        .collect()
}

#[test]
fn declarative_command_definitions_cover_retail_implemented_rows() {
    use openfnv_obscript::{command_definitions, command_table};
    use std::collections::HashSet;

    let table = command_table();
    let definitions = command_definitions();
    let mut names = HashSet::new();
    let mut mismatches = Vec::new();

    for definition in &definitions {
        if !names.insert(definition.name) {
            mismatches.push(format!("{}: duplicate definition", definition.name));
        }

        let Some(entry) = table.find(definition.name) else {
            mismatches.push(format!("{}: not in retail table", definition.name));
            continue;
        };

        mismatches.extend(definition_mismatches(definition, entry));
        mismatches.extend(argument_mismatches(definition, entry));
    }

    mismatches.extend(coverage_mismatches(&definitions, table));
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

#[test]
fn unimplemented_declarations_are_known_but_non_runnable() {
    use openfnv_obscript::{
        command_definition, registered_console_commands, registered_script_commands,
    };

    for name in ["ToggleCollisionGeometry", "SkipAnim"] {
        let definition = command_definition(name).expect("unimplemented declaration");
        assert!(definition.unimplemented, "{name} should be unimplemented");
        assert!(!registered_console_commands().contains(&name), "{name}");
        assert!(!registered_script_commands().contains(&name), "{name}");
    }

    let (mut app, _directory, _data) = save_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_eq!(
        execute_line("ToggleCollisionGeometry", &mut host, None),
        ["Command \"ToggleCollisionGeometry\" is not implemented."]
    );
    assert_eq!(
        execute_line("SkipAnim", &mut host, None),
        ["Command \"SkipAnim\" is not implemented."]
    );
}
