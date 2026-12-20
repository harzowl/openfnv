//! Command table audit and runtime registration tests.

/// Asserts that every owner and test path in one metadata row exists.
fn assert_owner_paths(root: &std::path::Path, owner: &str) {
    for path in owner.split(';') {
        assert!(root.join(path).is_file(), "missing owner path {path}");
    }
}

#[test]
fn command_declaration_registry_audit_is_complete() {
    use crate::{CommandScope, CommandStatus};

    let table = crate::command_table();
    let mut implemented = 0usize;
    let mut blocked = 0usize;
    let mut unused = 0usize;
    let mut parser = 0usize;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");

    for command in table.commands() {
        assert!(command.documentation.starts_with("https://"));

        match command.status {
            CommandStatus::Implemented => {
                implemented += 1;
                assert_eq!(command.blocker, None);
                assert!(!command.owner.is_empty());
                assert_owner_paths(&root, &command.owner);
            }
            CommandStatus::Blocked => {
                blocked += 1;

                let blocker = command.blocker.expect("blocked command prerequisite");
                assert!(blocker.issue() > 400);
                assert!(!blocker.label().is_empty());
                assert!(blocker.issue_url().ends_with(&blocker.issue().to_string()));
                assert_ne!(command.scope, CommandScope::Parser);
            }
            CommandStatus::Unused => {
                unused += 1;
                assert_eq!(command.blocker, None);
            }
            CommandStatus::Parser => {
                parser += 1;
                assert_eq!(command.scope, CommandScope::Parser);
                assert_eq!(command.blocker, None);
            }
        }
    }

    let total = implemented + blocked + unused + parser;

    assert_eq!(total, table.commands().len());
    assert_eq!(implemented, 284);
    assert_eq!(blocked, 493);
    assert_eq!(unused, 68);
    assert_eq!(parser, 16);
    assert_eq!(total, 861);
    assert_eq!(table.console_commands().count(), 205);
    assert_eq!(table.script_commands().count(), 640);
    assert_eq!(table.parser_keywords().count(), 16);
}

#[test]
fn console_and_implemented_commands_have_descriptions() {
    use crate::{CommandScope, CommandStatus};

    let table = crate::command_table();

    for command in table.commands() {
        if command.scope == CommandScope::Console || command.status == CommandStatus::Implemented {
            assert!(
                !command.description.trim().is_empty(),
                "missing description for {}",
                command.name
            );
        }
    }
}

#[test]
fn registered_script_commands_are_implemented_declarations() {
    use crate::CommandStatus;

    let table = crate::command_table();
    let names = crate::registered_script_commands();
    let mut unique = names.clone();

    unique.sort_unstable();
    unique.dedup();

    assert_eq!(unique.len(), names.len());

    for name in names {
        let entry = table.find_script(name).expect("registered script command");
        assert_eq!(entry.name, name);
        assert_eq!(entry.status, CommandStatus::Implemented);
        assert_eq!(entry.blocker, None);
    }
}

#[test]
fn command_registry_is_unique_and_complete() {
    crate::vm::command::validate_registry().expect("command registry");
}

#[test]
fn derived_commands_expose_argument_schema() {
    use crate::{CommandArgument, CommandParameterKind};

    let arguments =
        crate::script_command_arguments("PlaceAtMeHealthPercent").expect("derived argument schema");

    assert_eq!(
        arguments,
        [
            CommandArgument {
                name: "Base",
                kind: CommandParameterKind::Reference,
                optional: false,
            },
            CommandArgument {
                name: "HealthPercent",
                kind: CommandParameterKind::Float,
                optional: false,
            },
            CommandArgument {
                name: "SpawnCount",
                kind: CommandParameterKind::Integer,
                optional: true,
            },
            CommandArgument {
                name: "Offset",
                kind: CommandParameterKind::Integer,
                optional: true,
            },
            CommandArgument {
                name: "Orientation",
                kind: CommandParameterKind::Integer,
                optional: true,
            },
        ]
    );

    let set = crate::script_command_arguments("SetActorValue").expect("set schema");
    assert_eq!(set[0].kind, CommandParameterKind::ActorValue);
    assert_eq!(set[0].name, "Value");
    assert_eq!(set[1].name, "Amount");
    assert_eq!(set[1].kind, CommandParameterKind::Integer);
}

#[test]
fn unimplemented_script_declarations_are_non_runnable() {
    let definition = crate::command_definition("SkipAnim").expect("unimplemented declaration");

    assert!(definition.unimplemented);
    assert_eq!(definition.scope, crate::CommandScope::Script);
    assert!(!crate::registered_script_commands().contains(&"SkipAnim"));
}

#[test]
fn command_table_lookup_is_case_insensitive_and_alias_aware() {
    let table = crate::command_table();

    let setav = table.find_script("setav").expect("script alias lookup");
    assert_eq!(setav.name, "SetActorValue");
    assert_eq!(setav.alias, "SetAV");
    assert!(setav.requires_reference);
    assert_eq!(setav.status, crate::CommandStatus::Implemented);

    let tcl = table.find_console("TCL").expect("console alias lookup");
    assert_eq!(tcl.name, "ToggleCollision");
    assert_eq!(
        tcl.help_line(),
        "ToggleCollision (TCL) -> Toggle collision (no clipping)."
    );
    assert_eq!(
        table.find("FORCEWEATHER").map(|entry| entry.name.as_str()),
        Some("ForceWeather")
    );
    assert_eq!(
        table.find_parser("scn").map(|entry| entry.name.as_str()),
        Some("ScriptName")
    );
    assert_eq!(
        table.find_parser(".").map(|entry| entry.name.as_str()),
        Some(".")
    );
}

#[test]
fn command_table_keeps_parser_scope_separate_and_duplicates_deterministic() {
    let table = crate::command_table();

    assert!(table.find("Begin").is_none());
    assert_eq!(
        table.find_parser("Begin").map(|entry| entry.opcode),
        Some(16)
    );
    assert_eq!(
        table
            .find_console("ShowScenegraph")
            .map(|entry| entry.opcode),
        Some(273)
    );
    assert_eq!(
        table
            .find_console("OutputMemStats")
            .map(|entry| entry.opcode),
        Some(350)
    );
    assert_eq!(
        table.find_script("srm").map(|entry| entry.name.as_str()),
        Some("ShowRepairMenu")
    );

    let definition = crate::command_definition("Begin").expect("parser declaration");
    assert_eq!(definition.scope, crate::CommandScope::Parser);
    assert_eq!(definition.status, crate::CommandStatus::Parser);
    assert!(definition.unimplemented);
}

#[test]
fn blocked_declarations_expose_fallback_parameters() {
    let table = crate::command_table();
    let table_entry = table
        .find_script("PlayGroup")
        .expect("blocked script command");
    let definition = crate::command_definition("PlayGroup").expect("blocked declaration");

    assert_eq!(definition.status, crate::CommandStatus::Blocked);
    assert_eq!(definition.blocker, Some(crate::CommandBlocker::Renderer));
    assert!(definition.unimplemented);
    assert!(crate::command_arguments("PlayGroup").is_none());
    assert_eq!(table_entry.parameters.len(), 2);
    assert_eq!(
        table_entry.parameters[0].kind,
        crate::CommandParameterKind::Other { type_id: 10 }
    );
    assert_eq!(table_entry.parameters[0].label, "Animation Group");
    assert_eq!(
        table_entry.parameters[1].kind,
        crate::CommandParameterKind::Integer
    );
    assert_eq!(table_entry.syntax(), "PlayGroup <Animation Group> <Flags>");
    assert_eq!(
        table
            .find_console("ToggleCollisionGeometry")
            .map(|entry| entry.alias.as_str()),
        Some("TCG")
    );
}

#[test]
fn command_table_rows_follow_scope_and_opcode_order() {
    use crate::CommandScope;

    let table = crate::command_table();

    assert_eq!(
        table
            .commands()
            .first()
            .map(|entry| (entry.scope, entry.opcode)),
        Some((CommandScope::Console, 256))
    );
    assert_eq!(
        table
            .commands()
            .last()
            .map(|entry| (entry.scope, entry.opcode)),
        Some((CommandScope::Parser, 31))
    );

    for pair in table.commands().windows(2) {
        let left = (scope_rank(pair[0].scope), pair[0].opcode);
        let right = (scope_rank(pair[1].scope), pair[1].opcode);

        assert!(left < right, "out-of-order entries");
    }
}

fn scope_rank(scope: crate::CommandScope) -> u8 {
    match scope {
        crate::CommandScope::Console => 0,
        crate::CommandScope::Script => 1,
        crate::CommandScope::Parser => 2,
    }
}

use openfnv_core::FormId;

use super::mock::MockHost;
use super::{call_command, command_fixture};
use crate::vm::bytecode::FIRST_FUNCTION;
use openfnv_test_support::script::{arguments as params, ref_arg};

#[test]
fn opening_commands_decode_message_sex_and_sayto_shapes() {
    let (form, script, locals, mut host) = command_fixture();

    let message = params(&[ref_arg(1)]);
    call_command(
        FIRST_FUNCTION + 0x059,
        None,
        &message,
        &script,
        &locals,
        &mut host,
    )
    .expect("ShowMessage");

    let sex = params(&[vec![0, 0], vec![b'n', 1, 0, 0, 0]]);
    call_command(
        FIRST_FUNCTION + 0x1e7,
        Some(form),
        &sex,
        &script,
        &locals,
        &mut host,
    )
    .expect("SexChange");

    let say = [2u16.to_le_bytes().to_vec(), ref_arg(1), ref_arg(1)].concat();
    call_command(
        FIRST_FUNCTION + 0x034,
        Some(form),
        &say,
        &script,
        &locals,
        &mut host,
    )
    .expect("SayTo");

    let _ = FormId::from_raw(0);
    let _ = MockHost::default();
}

#[test]
fn player_control_commands_apply_retail_default_arguments() {
    let (_, script, locals, mut host) = command_fixture();

    call_command(
        FIRST_FUNCTION + 0x061,
        None,
        &params(&[]),
        &script,
        &locals,
        &mut host,
    )
    .expect("DisablePlayerControls defaults");
    assert!(host.controls.movement);
    assert!(host.controls.pipboy);
    assert!(host.controls.fighting);
    assert!(!host.controls.pov);
    assert!(!host.controls.looking);
    assert!(!host.controls.rollover);
    assert!(!host.controls.sneaking);

    host.controls = openfnv_obscript::DisabledControls {
        movement: true,
        pipboy: true,
        fighting: true,
        pov: true,
        looking: true,
        rollover: true,
        sneaking: true,
    };
    call_command(
        FIRST_FUNCTION + 0x060,
        None,
        &params(&[]),
        &script,
        &locals,
        &mut host,
    )
    .expect("EnablePlayerControls defaults");
    assert_eq!(host.controls, openfnv_obscript::DisabledControls::default());
}
