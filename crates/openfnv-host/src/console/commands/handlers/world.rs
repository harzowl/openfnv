//! Console cell-travel and reference-selection handlers.

use openfnv_core::FormId;

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use super::ConsoleContext;
use super::actor::resolve_reference as resolve_form;
use super::{resolve_form_query, usage_error};

/// Resolves a console reference query by FormID, editor ID or player name.
fn resolve_reference(session: &openfnv_game::Session, query: &str) -> Option<FormId> {
    if query.eq_ignore_ascii_case("player") {
        return Some(PLAYER_REFERENCE);
    }

    resolve_form_query(
        session,
        query,
        |world, id| world.has_reference(id),
        |world, name| world.reference_by_editor_id(name),
    )
}

/// Resolves a worldspace query to its loaded FormID.
fn resolve_worldspace(session: &openfnv_game::Session, query: &str) -> Option<FormId> {
    let is_worldspace = |world: &openfnv_world::World, form: FormId| {
        world
            .form(form)
            .and_then(|handle| world.form_data(handle))
            .is_some_and(|value| value.kind() == openfnv_data::RecordKind::Worldspace)
    };
    let by_editor_id =
        |world: &openfnv_world::World, value: &str| world.worldspace_form_by_name(value);

    resolve_form_query(session, query, is_worldspace, by_editor_id)
}

/// Runs one cell-travel closure when the session is loaded.
fn run_travel(
    context: &mut ConsoleContext<'_>,
    travel: impl FnOnce(&mut openfnv_game::Session) -> bool,
) -> CommandResult {
    let Some(session) = context.host.session.as_mut() else {
        return CommandResult::done();
    };

    travel_result(travel(session))
}

/// Converts a travel result into a console outcome with optional closing.
fn travel_result(moved: bool) -> CommandResult {
    if moved {
        CommandResult::done().with_close_console()
    } else {
        CommandResult::done()
    }
}

/// Selects a loaded reference as the console target.
fn pick_ref_by_id(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let Some(query) = invocation.text(0) else {
        return usage_error(&invocation);
    };
    let Some(session) = context.host.session.as_ref() else {
        return CommandResult::done();
    };

    if let Some(form) = resolve_reference(session, query) {
        context.host.set_selected_reference(Some(form));
    }

    CommandResult::done()
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "PickRefByID",
        pick_ref_by_id,
    )
}

/// Resolves one required form argument for a world console command.
fn form_argument(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    index: usize,
) -> Result<FormId, CommandResult> {
    let query = invocation
        .text(index)
        .ok_or_else(|| CommandResult::failed(invocation.usage()))?;
    let session = context
        .host
        .session
        .as_ref()
        .ok_or_else(CommandResult::done)?;

    resolve_form(session, query)
        .ok_or_else(|| CommandResult::error(format!("Unknown reference: {query}")))
}

/// Spawns references at the calling reference and prints the last FormID.
fn place_at_me(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    spawn_at_me(invocation, context, None)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("PlaceAtMe", place_at_me)
}

/// Spawns references at a health percentage and prints the last FormID.
fn place_at_me_health_percent(
    invocation: Invocation,
    context: ConsoleContext<'_>,
) -> CommandResult {
    let Some(percent) = invocation.number(1) else {
        return CommandResult::failed(invocation.usage());
    };

    spawn_at_me(invocation, context, Some(percent as f32))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "PlaceAtMeHealthPercent",
        place_at_me_health_percent,
    )
}

/// Runs one spawn command with arguments starting at its count index.
fn spawn_at_me(
    invocation: Invocation,
    context: ConsoleContext<'_>,
    health: Option<f32>,
) -> CommandResult {
    let base = match form_argument(&context, &invocation, 0) {
        Ok(base) => base,
        Err(result) => return result,
    };
    let first = if health.is_some() { 2 } else { 1 };
    let count = invocation.number(first).unwrap_or(1.0) as i32;
    let distance = invocation.number(first + 1).unwrap_or(0.0) as i32;
    let direction = invocation.number(first + 2).unwrap_or(0.0) as i32;
    let owner = invocation.owner.unwrap_or(PLAYER_REFERENCE);
    let Some(session) = context.host.session.as_mut() else {
        return CommandResult::done();
    };
    let result = session
        .edit_world(|host| host.spawn_at_me(owner, base, count, distance, direction, health));

    match result {
        Some(Ok(form)) => CommandResult::ok(vec![format!("Reference = {:08X}", form.raw())]),
        Some(Err(error)) => match error {
            openfnv_obscript::ScriptError::MissingReference
            | openfnv_obscript::ScriptError::MissingOwner => {
                CommandResult::error("Unknown reference.")
            }
            openfnv_obscript::ScriptError::BadArguments => {
                CommandResult::error("Invalid arguments.")
            }
            _ => CommandResult::error("World command failed."),
        },
        None => CommandResult::done(),
    }
}

/// Deletes the selected or explicit console reference.
fn delete_reference(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    let Some(owner) = invocation.owner else {
        return CommandResult::done();
    };

    if owner == PLAYER_REFERENCE {
        return CommandResult::done();
    }

    let deleted = context
        .host
        .session
        .as_mut()
        .is_some_and(|session| session.with_world_mut(|world| world.delete_reference(owner)));

    if deleted && context.host.selected_reference() == Some(owner) {
        context.host.set_selected_reference(None);
    }

    CommandResult::done()
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "DeleteReference",
        delete_reference,
    )
}

/// Centers the player on a cell or worldspace by name.
fn center_on_cell(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let Some(name) = invocation.text(0) else {
        return usage_error(&invocation);
    };

    run_travel(&mut context, |session| session.center_on_cell(name))
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("CenterOnCell", center_on_cell)
}

/// Centers the player on exterior grid coordinates.
fn center_on_exterior(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let (Some(x), Some(y)) = (invocation.number(0), invocation.number(1)) else {
        return usage_error(&invocation);
    };

    run_travel(&mut context, |session| {
        session.center_on_exterior(x as i32, y as i32)
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "CenterOnExterior",
        center_on_exterior,
    )
}

/// Centers the player on exterior grid coordinates in a named worldspace.
fn center_on_world(invocation: Invocation, mut context: ConsoleContext<'_>) -> CommandResult {
    let (Some(name), Some(x), Some(y)) = (
        invocation.text(0),
        invocation.number(1),
        invocation.number(2),
    ) else {
        return usage_error(&invocation);
    };
    let worldspace = context
        .host
        .session
        .as_ref()
        .and_then(|session| resolve_worldspace(session, name));
    let Some(worldspace) = worldspace else {
        return CommandResult::done();
    };

    run_travel(&mut context, |session| {
        session.center_on_world(worldspace, x as i32, y as i32)
    })
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("CenterOnWorld", center_on_world)
}
