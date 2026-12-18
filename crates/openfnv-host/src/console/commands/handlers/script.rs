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

/// Prints reference and item script locals, or the global-variable listing.
fn show_vars(invocation: Invocation, ctx: ConsoleContext<'_>) -> CommandResult {
    let Some(game) = ctx.host.session.as_mut() else {
        return CommandResult::done();
    };
    let owner = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let locals = game.show_vars(owner);

    if locals.has_scripts() {
        return CommandResult::ok(locals.lines());
    }

    let globals: Vec<(FormId, Option<String>, GlobalKind, f32)> = game.with_world(|world| {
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
        let value = game.global_override(form).unwrap_or(value);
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
fn inventory_lines(session: &mut openfnv_game::Session, owner: FormId) -> Vec<String> {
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
            lines.extend(item_lines(world, stack));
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

    if let Some(name) = world.item_by_form(base).and_then(item_label) {
        return name;
    }

    reference
        .and_then(|reference| preferred_name(None, reference.data().editor_id.as_deref()))
        .unwrap_or_else(|| "Unknown".to_string())
}

/// Returns a preferred display name between a form's name and editor ID.
fn preferred_name(name: Option<&str>, editor_id: Option<&str>) -> Option<String> {
    nonempty(name)
        .or_else(|| nonempty(editor_id))
        .map(str::to_owned)
}

/// Returns an item's display name or editor ID when present.
fn item_label(item: &Item) -> Option<String> {
    preferred_name(item.name.as_deref(), item.editor_id.as_deref())
}

/// Returns the first non-empty string.
fn nonempty(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

/// Formats one inventory stack and its supplemental biped model list lines.
fn item_lines(world: &World, stack: &InventoryStack) -> Vec<String> {
    let Some(item) = world.item_by_form(stack.item) else {
        return Vec::new();
    };
    let mut lines = vec![item_line(item, stack)];

    if let Some(list) = item.biped_model_list {
        append_biped_model_lines(world, list, &mut lines);
    }

    lines
}

/// Formats one item stack line from its loaded item record.
fn item_line(item: &Item, stack: &InventoryStack) -> String {
    let name = nonempty(item.name.as_deref())
        .or_else(|| nonempty(item.editor_id.as_deref()))
        .unwrap_or("Unknown");
    let raw = stack.item.raw();
    let worn = if stack.equipped { " - Worn" } else { "" };

    match item.kind {
        ItemKind::Weapon | ItemKind::Armor => {
            let suffix = if item.kind == ItemKind::Weapon && item.non_playable {
                " [CANNOT EQUIP]"
            } else {
                ""
            };

            conditioned_line(item, name, raw, stack, worn, suffix)
        }
        _ => format!("{} - {name} ({raw:08X}){worn}", stack.count),
    }
}

/// Appends a `BIPL` form list line and each child form line.
fn append_biped_model_lines(world: &World, form: FormId, lines: &mut Vec<String>) {
    let Some(list) = world.form_list_by_form(form) else {
        return;
    };
    let name = nonempty(list.editor_id.as_deref()).unwrap_or("Unknown");
    lines.push(format!("  {name} ({:08X})", form.raw()));

    for child in &list.forms {
        lines.push(format!(
            "    {} ({:08X})",
            form_name(world, *child),
            child.raw()
        ));
    }
}

/// Returns a display name for one form in a biped model list.
fn form_name(world: &World, form: FormId) -> String {
    let named = world
        .item_by_form(form)
        .and_then(item_label)
        .or_else(|| {
            let addon = world.armor_addon_by_form(form)?;

            preferred_name(addon.name.as_deref(), addon.editor_id.as_deref())
        })
        .or_else(|| {
            let list = world.form_list_by_form(form)?;

            preferred_name(None, list.editor_id.as_deref())
        })
        .or_else(|| {
            let actor = world.actor_base_by_form(form)?;

            preferred_name(actor.name.as_deref(), actor.editor_id.as_deref())
        })
        .or_else(|| {
            let static_data = world
                .form(form)
                .and_then(|handle| world.static_data(handle))?;

            preferred_name(None, static_data.editor_id.as_deref())
        });

    named.unwrap_or_else(|| "Unknown".to_string())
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
    if let Some(session) = context.host.session.as_mut() {
        let owner = invocation.owner.unwrap_or(PLAYER_REFERENCE);

        CommandResult::ok(inventory_lines(session, owner))
    } else {
        CommandResult::done()
    }
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("ShowInventory", show_inventory)
}
