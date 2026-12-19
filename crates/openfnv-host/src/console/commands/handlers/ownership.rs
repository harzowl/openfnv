//! Console reference and cell ownership handlers.

use openfnv_core::FormId;
use openfnv_world::World;

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use super::ConsoleContext;
use super::actor::{form_arg, script_failure};

/// Player base form used when an owner argument is omitted.
const PLAYER_BASE: FormId = FormId::from_raw(0x0000_0007);

/// Unwraps a parsed value or returns the handler failure.
macro_rules! required {
    ($outcome:expr) => {
        match $outcome {
            Ok(value) => value,
            Err(failure) => return failure,
        }
    };
}

/// Resolves an optional owner argument, defaulting to the player base form.
fn owner_argument(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    index: usize,
) -> Result<FormId, CommandResult> {
    match invocation.text(index) {
        None => Ok(PLAYER_BASE),
        Some(query) if query.eq_ignore_ascii_case("player") => Ok(PLAYER_BASE),
        Some(_) => form_arg(context, invocation, index),
    }
}

/// Resolves the calling reference and its optional owner argument.
fn target_and_owner(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    owner_index: usize,
) -> Result<(FormId, FormId), CommandResult> {
    let target = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let owner = owner_argument(context, invocation, owner_index)?;

    Ok((target, owner))
}

/// Resolves a required cell argument and its optional owner argument.
fn cell_and_owner(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, FormId), CommandResult> {
    let cell = form_arg(context, invocation, 0)?;
    let owner = owner_argument(context, invocation, 1)?;

    Ok((cell, owner))
}

/// Runs one ownership-world edit and maps failures to console results.
fn edit_world(
    context: &mut ConsoleContext<'_>,
    edit: impl FnOnce(
        &mut dyn openfnv_obscript::WorldEditHost,
    ) -> Result<(), openfnv_obscript::ScriptError>,
) -> CommandResult {
    let Some(session) = context.host.session.as_mut() else {
        return CommandResult::done();
    };

    match session.edit_world(edit) {
        Some(Ok(())) => CommandResult::done(),
        Some(Err(error)) => script_failure(error),
        None => CommandResult::done(),
    }
}

/// Runs one read-only world query when a session is loaded.
fn world_query<T>(context: &ConsoleContext<'_>, query: impl FnOnce(&World) -> T) -> Option<T> {
    let session = context.host.session.as_ref()?;

    Some(session.with_world(query))
}

/// Prints one ownership flag result line.
fn flag_result(label: &str, value: bool) -> CommandResult {
    CommandResult::ok(vec![format!("{label} = {}", i64::from(value))])
}

/// Returns whether the calling reference is owned by an actor or faction.
fn is_owner(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let (target, owner) = required!(target_and_owner(&context, &invocation, 0));
    let Some(current) = world_query(&context, |world| {
        (target == PLAYER_REFERENCE || world.has_reference(target))
            .then(|| world.reference_owner(target))
    }) else {
        return CommandResult::done();
    };
    let Some(current) = current else {
        return CommandResult::error("Unknown reference.");
    };

    flag_result("IsOwner", current == Some(owner))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("IsOwner", is_owner)
}

/// Sets the calling reference's runtime owner override.
fn set_ownership(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let (target, owner) = required!(target_and_owner(&context, &invocation, 0));

    edit_world(&mut context, |host| host.set_reference_owner(target, owner))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("SetOwnership", set_ownership)
}

/// Clears the calling reference's ownership.
fn clear_ownership(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let target = invocation.owner.unwrap_or(PLAYER_REFERENCE);

    edit_world(&mut context, |host| host.clear_reference_owner(target))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "ClearOwnership",
        clear_ownership,
    )
}

/// Locks the calling reference at an optional level.
fn lock_reference(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let target = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let level = invocation.number(0).unwrap_or(0.0) as i32;
    let as_owner = invocation.number(1).is_some_and(|value| value > 0.0);

    edit_world(&mut context, |host| {
        host.lock_reference(target, level, as_owner)
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("Lock", lock_reference)
}

/// Unlocks the calling reference.
fn unlock_reference(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let target = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let as_owner = invocation.number(0).is_some_and(|value| value > 0.0);

    edit_world(&mut context, |host| host.unlock_reference(target, as_owner))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("UnLock", unlock_reference)
}

/// Returns whether a cell is owned by an actor or faction.
fn is_cell_owner(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let (cell, owner) = required!(cell_and_owner(&context, &invocation));
    let Some(current) = world_query(&context, |world| {
        world
            .cell_by_id(cell)
            .map(|handle| world.cell_owner(handle))
    }) else {
        return CommandResult::done();
    };
    let Some(current) = current else {
        return CommandResult::error("Unknown reference.");
    };

    flag_result("IsCellOwner", current == Some(owner))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("IsCellOwner", is_cell_owner)
}

/// Sets a cell's runtime owner override.
fn set_cell_ownership(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let (cell, owner) = required!(cell_and_owner(&context, &invocation));

    edit_world(&mut context, |host| host.set_cell_owner(cell, owner))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "SetCellOwnership",
        set_cell_ownership,
    )
}

/// Returns whether the calling actor is in a cell that it owns.
fn is_in_my_owned_cell(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let target = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let Some(session) = context.host.session.as_ref() else {
        return CommandResult::done();
    };
    let Some(value) = session.actor_is_in_my_owned_cell(target) else {
        return CommandResult::done();
    };

    flag_result("IsInMyOwnedCell", value)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "IsInMyOwnedCell",
        is_in_my_owned_cell,
    )
}
