//! Console handlers for script primitive debugging commands.

use openfnv_core::FormId;
use openfnv_data::{GlobalKind, Item, ItemKind};
use openfnv_obscript::InventoryStack;
use openfnv_world::World;

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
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

    // TODO(#469): print reference and container item script locals before globals.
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

/// Formats all inventory lines for one target into console output.
fn inventory_lines(session: &openfnv_game::Session, owner: FormId) -> Vec<String> {
    let stacks = session.inventory(owner);

    if stacks.is_empty() {
        return Vec::new();
    }

    session.with_world(|world| {
        let name = holder_name(world, owner);
        let mut lines = vec![format!(
            "{name} ({:08X}) has {} items:",
            owner.raw(),
            stacks.len()
        )];

        for stack in &stacks {
            if let Some(line) = item_line(world, stack) {
                lines.push(line);
            }
        }

        lines
    })
}

/// Returns the display name for an inventory holder.
fn holder_name(world: &World, owner: FormId) -> String {
    if owner == PLAYER_REFERENCE {
        return "Player".to_string();
    }

    let Some(handle) = world.form(owner) else {
        return "Unknown".to_string();
    };
    let reference = world
        .reference_by_form(handle)
        .and_then(|handle| world.reference(handle));
    let base = reference.map_or(owner, |reference| reference.data().base);

    if let Some(item) = world.item_by_form(base) {
        if let Some(name) = nonempty(item.name.as_deref()) {
            return name.to_string();
        }

        if let Some(id) = nonempty(item.editor_id.as_deref()) {
            return id.to_string();
        }
    }

    reference
        .and_then(|reference| nonempty(reference.data().editor_id.as_deref()))
        .map_or_else(|| "Unknown".to_string(), str::to_owned)
}

/// Returns the first non-empty string.
fn nonempty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

/// Formats one inventory stack, or `None` when its item form is missing.
fn item_line(world: &World, stack: &InventoryStack) -> Option<String> {
    let item = world.item_by_form(stack.item)?;
    let name = nonempty(item.name.as_deref())
        .or_else(|| nonempty(item.editor_id.as_deref()))
        .unwrap_or("Unknown");
    let raw = stack.item.raw();
    let worn = if stack.equipped { " - Worn" } else { "" };

    let line = match item.kind {
        ItemKind::Weapon | ItemKind::Armor => {
            let suffix = if item.kind == ItemKind::Weapon && item.non_playable {
                " [CANNOT EQUIP]"
            } else {
                ""
            };

            conditioned_line(item, name, raw, stack, worn, suffix)
        }
        _ => format!("{} - {name} ({raw:08X}){worn}", stack.count),
    };

    Some(line)
}

/// Formats a weapon or armor line with condition and trailing flags.
fn conditioned_line(
    item: &Item,
    name: &str,
    raw: u32,
    stack: &InventoryStack,
    worn: &str,
    suffix: &str,
) -> String {
    let (current, percent) = condition_pair(item, stack);

    format!(
        "{} - {name} ({raw:08X}) ({current:.0},{percent:.2}%){worn}{suffix}",
        stack.count
    )
}

/// Returns current health and condition percentage for an item stack.
fn condition_pair(item: &Item, stack: &InventoryStack) -> (f64, f64) {
    let condition = f64::from(stack.condition.max(0.0));

    (f64::from(item.health) * condition, condition * 100.0)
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

/// Prints the inventory of the target reference.
fn show_inventory(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    if let Some(session) = context.host.session.as_ref() {
        let owner = invocation.owner.unwrap_or(PLAYER_REFERENCE);

        CommandResult::ok(inventory_lines(session, owner))
    } else {
        CommandResult::done()
    }
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("ShowInventory", show_inventory)
}
