//! Game-setting and original INI-name console handlers.

use openfnv_render::RenderSettings;
use openfnv_settings::LegacySettingChange;
use openfnv_world::GameSettingChange;

use super::super::CommandResult;
use super::super::parser::Invocation;
use super::ConsoleContext;

/// Returns the two required text arguments for a setting assignment command.
fn pair_arguments(invocation: &Invocation) -> Option<(&str, &str)> {
    Some((invocation.text(0)?, invocation.text(1)?))
}

/// Runs one command action with the live settings view.
fn with_settings(
    invocation: Invocation,
    context: ConsoleContext<'_>,
    action: impl FnOnce(&Invocation, &mut RenderSettings) -> CommandResult,
) -> CommandResult {
    let Some(settings) = context.settings else {
        return CommandResult::error("Settings unavailable.");
    };

    action(&invocation, settings)
}

/// Sets one loaded game setting from console text.
fn set_game_setting(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let Some((name, text)) = pair_arguments(&invocation) else {
        return CommandResult::failed(invocation.usage());
    };
    let Some(session) = context.host.session.as_mut() else {
        return CommandResult::done();
    };
    let change = session.with_world_mut(|world| world.assign_game_setting(name, text));

    match change {
        GameSettingChange::Updated { editor_id, value } => CommandResult::ok(vec![format!(
            "GameSetting {editor_id} >> {}",
            value.display_text()
        )]),
        GameSettingChange::NotFound => {
            CommandResult::failed(vec![format!("GameSetting {name} >> NOT FOUND")])
        }
        GameSettingChange::Unsupported => {
            CommandResult::error(format!("Unsupported game setting: {name}"))
        }
    }
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "SetGameSetting",
        set_game_setting,
    )
}

/// Assigns one original INI setting name on the session settings view.
fn set_ini_setting(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    with_settings(invocation, context, |invocation, settings| {
        let Some((name, text)) = pair_arguments(invocation) else {
            return CommandResult::failed(invocation.usage());
        };

        match settings.settings_mut().set_legacy_value(name, text) {
            LegacySettingChange::Updated { value } => CommandResult::ok(vec![format!(
                "INISetting {name} >> {}",
                value.display_text()
            )])
            .with_settings_change(),
            LegacySettingChange::NotFound => {
                CommandResult::failed(vec![format!("INISetting {name} >> NOT FOUND")])
            }
            LegacySettingChange::Unsupported => {
                CommandResult::error(format!("Invalid setting value for {name}."))
            }
        }
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "SetINISetting",
        set_ini_setting,
    )
}

/// Prints one original INI setting value from the session settings view.
fn get_ini_setting(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    with_settings(invocation, context, |invocation, settings| {
        let Some(name) = invocation.text(0) else {
            return CommandResult::failed(invocation.usage());
        };

        match settings.settings().legacy_value(name) {
            Some(value) => CommandResult::ok(vec![format!(
                "INISetting {name} >> {}",
                value.display_text()
            )]),
            None => CommandResult::failed(vec![format!("INISetting {name} >> NOT FOUND")]),
        }
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "GetINISetting",
        get_ini_setting,
    )
}

/// Restores the live settings view from the loaded or last-saved snapshot.
fn refresh_ini(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    with_settings(invocation, context, |_, settings| {
        settings.refresh_settings();

        CommandResult::done().with_settings_change()
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("RefreshINI", refresh_ini)
}

/// Snapshots the live settings view without writing retail INI files.
fn save_ini_files(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    with_settings(invocation, context, |_, settings| {
        settings.save_settings();

        CommandResult::done().with_settings_change()
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("SaveIniFiles", save_ini_files)
}
