//! Console command parsing, metadata, help and dispatch tests.

use super::super::*;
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
fn console_metadata_comes_from_declarations() {
    let table = openfnv_obscript::CommandTable::global();

    let setav = table.find("SetAV").expect("SetActorValue entry");
    assert_eq!(setav.name, "SetActorValue");
    assert_eq!(setav.opcode, 0x100f);
    assert!(setav.requires_reference);
    assert_eq!(setav.syntax(), "SetActorValue <Value> <Amount>");

    let weather = table.find("fw").expect("ForceWeather entry");
    assert_eq!(weather.name, "ForceWeather");
    assert!(!weather.requires_reference);

    let help = table.find_console("help").expect("Help entry");
    assert_eq!(help.syntax(), "Help [<Query>] [<Page>]");
}

#[test]
fn console_parser_uses_declaration_metadata_aliases_and_reference_prefixes() {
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

    let blocked_usage = execute_line("PlayGroup", &mut host, None);
    assert_eq!(
        blocked_usage,
        ["Usage: PlayGroup <Animation Group> <Flags>"]
    );

    let unimplemented = execute_line("PlayGroup Test 1", &mut host, None);
    assert_eq!(unimplemented, ["Command \"PlayGroup\" is not implemented."]);

    let blocked_console = execute_line("ShowQuestVars test", &mut host, None);
    assert_eq!(
        blocked_console,
        ["Command \"ShowQuestVars\" is not implemented."]
    );

    let save_usage = execute_line("save", &mut host, Some(&data));
    assert_eq!(save_usage, ["Usage: SaveGame <Name> [<Index>]"]);
}

#[test]
fn console_help_uses_declaration_entries_and_filters() {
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
    use openfnv_obscript::{CommandStatus, CommandTable};

    let table = CommandTable::global();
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
fn console_weather_commands_use_declaration_aliases_and_session_weather() {
    let (mut world, cell_id) = flat_cell();
    let weather_handle = world
        .add_form(FormId::from_raw(0x120), RecordKind::Weather, 0)
        .expect("weather form");
    let weather = openfnv_data::Weather {
        identity: openfnv_data::WeatherIdentity {
            editor_id: Some("TestRain".to_string()),
            ..openfnv_data::WeatherIdentity::default()
        },
        ..Default::default()
    };
    world
        .set_weather(weather_handle, weather)
        .expect("weather data");

    let session = crate::tests::session_for(world, cell_id, 2);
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

fn definition_matches_entry(
    definition: &openfnv_obscript::CommandDefinition,
    entry: &openfnv_obscript::CommandInfo,
) -> Vec<String> {
    use openfnv_obscript::CommandStatus;

    let name = &definition.name;
    let mut failures = definition_identity_failures(definition, entry);
    let expected_status = CommandStatus::Implemented;
    let expected_parameters = if definition.ownership.unimplemented {
        definition.schema.parameters.len()
    } else {
        definition.schema.arguments.len()
    };

    if entry.requires_reference != definition.ownership.owner {
        failures.push(format!("{name}: owner flag differs from declaration"));
    }

    if entry.blocker != definition.blocker {
        failures.push(format!("{name}: blocker differs from declaration"));
    }

    if (entry.status == expected_status) != !definition.ownership.unimplemented {
        failures.push(format!(
            "{name}: implemented status differs from declaration"
        ));
    }

    if entry.parameters.len() != expected_parameters {
        failures.push(format!(
            "{name}: {} parameters != declaration {expected_parameters}",
            entry.parameters.len()
        ));
    }

    failures
}

fn definition_identity_failures(
    definition: &openfnv_obscript::CommandDefinition,
    entry: &openfnv_obscript::CommandInfo,
) -> Vec<String> {
    let name = &definition.name;
    let mut failures = Vec::new();

    if entry.name != *name {
        failures.push(format!("{name}: canonical table name is {}", entry.name));
    }

    if entry.alias != definition.alias {
        failures.push(format!("{name}: alias differs from declaration"));
    }

    if entry.description != definition.description {
        failures.push(format!("{name}: description differs from declaration"));
    }

    if entry.documentation != definition.documentation {
        failures.push(format!("{name}: documentation differs from declaration"));
    }

    failures
}

#[test]
fn declarative_command_registry_matches_declarations() {
    use openfnv_obscript::{CommandScope, CommandStatus, CommandTable};
    use std::collections::HashMap;

    let table = CommandTable::global();
    let definitions = table.definitions().to_vec();
    let mut scopes: HashMap<CommandScope, usize> = HashMap::new();
    let mut statuses: HashMap<CommandStatus, usize> = HashMap::new();

    assert_eq!(definitions.len(), 861);
    assert_eq!(table.commands().len(), definitions.len());

    for definition in &definitions {
        *scopes.entry(definition.scope).or_default() += 1;
        *statuses.entry(definition.status).or_default() += 1;

        let Some(entry) = table
            .commands()
            .iter()
            .find(|entry| entry.scope == definition.scope && entry.opcode == definition.opcode)
        else {
            panic!(
                "{}: no registry entry at opcode {}",
                definition.name, definition.opcode
            );
        };

        let failures = definition_matches_entry(definition, entry);

        assert!(failures.is_empty(), "{failures:#?}");
    }

    assert_eq!(scopes.get(&CommandScope::Console), Some(&205));
    assert_eq!(scopes.get(&CommandScope::Script), Some(&640));
    assert_eq!(scopes.get(&CommandScope::Parser), Some(&16));
    assert_eq!(statuses.get(&CommandStatus::Implemented), Some(&284));
    assert_eq!(statuses.get(&CommandStatus::Blocked), Some(&493));
    assert_eq!(statuses.get(&CommandStatus::Unused), Some(&68));
    assert_eq!(statuses.get(&CommandStatus::Parser), Some(&16));
    assert!(
        table
            .commands()
            .windows(2)
            .all(|pair| command_order(&pair[0]) < command_order(&pair[1])),
        "registry is not deterministically ordered"
    );
}

fn command_order(entry: &openfnv_obscript::CommandInfo) -> (u8, u16) {
    let rank = match entry.scope {
        openfnv_obscript::CommandScope::Console => 0,
        openfnv_obscript::CommandScope::Script => 1,
        openfnv_obscript::CommandScope::Parser => 2,
    };

    (rank, entry.opcode)
}

#[test]
fn unimplemented_declarations_are_known_but_non_runnable() {
    use openfnv_obscript::{
        CommandDefinition, registered_console_commands, registered_script_commands,
    };

    for name in ["ToggleCollisionGeometry", "SkipAnim"] {
        let definition = CommandDefinition::find(name).expect("unimplemented declaration");
        assert!(
            definition.ownership.unimplemented,
            "{name} should be unimplemented"
        );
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
