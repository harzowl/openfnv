//! Command table audit and runtime registration tests.

/// Asserts that every owner and test path in one metadata row exists.
fn assert_owner_paths(root: &std::path::Path, owner: &str) {
    for path in owner.split(';') {
        assert!(root.join(path).is_file(), "missing owner path {path}");
    }
}

#[test]
fn command_table_audit_is_complete() {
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
    assert!(implemented > 0 && blocked > 0 && unused > 0 && parser == 16);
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
fn registered_script_commands_are_implemented_table_entries() {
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
