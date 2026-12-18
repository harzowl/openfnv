//! Console cell-travel and reference-selection handlers.

use openfnv_core::FormId;

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use super::ConsoleContext;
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
