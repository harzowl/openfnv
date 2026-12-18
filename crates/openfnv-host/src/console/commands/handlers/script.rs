//! Console handlers for script primitive debugging commands.

use openfnv_core::FormId;
use openfnv_data::GlobalKind;

use super::super::CommandResult;
use super::super::parser::Invocation;
use super::ConsoleContext;

/// Header printed before the global-variable fallback listing.
const GLOBAL_HEADER: &str = "--- Global Variables -----------------------------";

/// Prints one numeric value with four decimal places.
fn show(invocation: Invocation, _context: ConsoleContext<'_>) -> CommandResult {
    let Some(value) = invocation.number(0) else {
        return CommandResult::failed(invocation.usage());
    };

    CommandResult::ok(vec![format!("Value = {:.4}", f64::from(value as f32))])
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("Show", show)
}

/// Prints script variables or the loaded global-variable listing.
fn show_vars(_invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let Some(session) = context.host.session.as_ref() else {
        return CommandResult::done();
    };

    // TODO(#469): print reference script locals before falling back to globals.
    // TODO(#412): print container item script locals before falling back to globals.
    let globals: Vec<(FormId, Option<String>, GlobalKind, f32)> = session.with_world(|world| {
        world
            .global_records()
            .filter_map(|(handle, global)| {
                let form = world.form_data(handle)?.id();

                Some((form, global.editor_id.clone(), global.kind, global.value))
            })
            .collect()
    });
    let mut lines = Vec::new();

    if !globals.is_empty() {
        lines.push(GLOBAL_HEADER.to_string());
    }

    for (form, name, kind, value) in globals {
        let value = session.global_override(form).unwrap_or(value);
        let Some(text) = kind.display_text(value) else {
            continue;
        };

        lines.push(format!("{} = {text}", name.as_deref().unwrap_or_default()));
    }

    CommandResult::ok(lines)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("ShowVars", show_vars)
}

/// Toggles quest script processing and prints its new state.
fn toggle_scripts(_invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    match context.host.session.as_mut() {
        Some(session) => toggle_processing(session),
        None => CommandResult::done(),
    }
}

/// Flips script processing on one session and echoes the new state.
fn toggle_processing(session: &mut openfnv_game::Session) -> CommandResult {
    let enabled = session.toggle_script_processing();
    let state = if enabled { "enabled." } else { "disabled." };

    CommandResult::ok(vec![format!("Script processing {state}")])
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("ToggleScripts", toggle_scripts)
}
