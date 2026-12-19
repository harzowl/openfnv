//! Console actor command handlers and shared argument resolution.

#[macro_use]
mod macros;

mod death;
mod faction_flags;
mod factions;
mod identity;
mod social;
mod values;

use openfnv_core::FormId;
use openfnv_data::{ActorValue, RecordKind};
use openfnv_world::World;

use super::super::{
    CommandResult,
    parser::{Invocation, PLAYER_REFERENCE},
};
use super::ConsoleContext;

/// Formats a floating-point query result with two decimal places.
fn float_line(label: &str, value: f64) -> Vec<String> {
    vec![format!("{label} = {value:.2}")]
}

/// Formats an integer query result.
fn integer_line(label: &str, value: impl Into<i64>) -> Vec<String> {
    vec![format!("{label} = {}", value.into())]
}

/// Formats a boolean query result as one or zero.
fn flag_line(label: &str, value: bool) -> Vec<String> {
    integer_line(label, i64::from(value))
}

/// Extracts one required actor-value argument.
fn actor_value_arg(invocation: &Invocation, index: usize) -> Result<ActorValue, CommandResult> {
    invocation
        .actor_value(index)
        .ok_or_else(|| CommandResult::failed(invocation.usage()))
}

/// Extracts one required numeric argument.
fn number_arg(invocation: &Invocation, index: usize) -> Result<f64, CommandResult> {
    invocation
        .number(index)
        .ok_or_else(|| CommandResult::failed(invocation.usage()))
}

/// Extracts one required integer argument from numeric or text storage.
fn integer_arg(invocation: &Invocation, index: usize) -> Result<i32, CommandResult> {
    let value = invocation
        .number(index)
        .or_else(|| {
            invocation
                .text(index)
                .and_then(|token| token.parse::<f64>().ok())
        })
        .filter(|value| value.is_finite())
        .ok_or_else(|| CommandResult::failed(invocation.usage()))?;

    Ok(value as i32)
}

/// Extracts one required text argument.
fn text_arg(invocation: &Invocation, index: usize) -> Result<&str, CommandResult> {
    invocation
        .text(index)
        .ok_or_else(|| CommandResult::failed(invocation.usage()))
}

/// Resolves the invocation owner or rejects a command without one.
fn owner_arg(invocation: &Invocation) -> Result<FormId, CommandResult> {
    invocation
        .owner
        .ok_or_else(|| CommandResult::error("Unsupported reference."))
}

/// Uses the invocation owner when present and the player otherwise.
fn owner_or_player(invocation: &Invocation) -> FormId {
    invocation.owner.unwrap_or(PLAYER_REFERENCE)
}

/// Resolves one required form argument from the active session.
pub(super) fn form_arg(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    index: usize,
) -> Result<FormId, CommandResult> {
    let session = context
        .host
        .session
        .as_ref()
        .ok_or_else(CommandResult::done)?;
    let query = text_arg(invocation, index)?;

    resolve_reference(session, query)
        .ok_or_else(|| CommandResult::error(format!("Unknown reference: {query}")))
}

/// Resolves one form argument and the invocation's owner or player.
fn owner_form(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, FormId), CommandResult> {
    let form = form_arg(context, invocation, 0)?;

    Ok((owner_or_player(invocation), form))
}

/// Resolves a required owner and one form argument.
fn owned_form(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, FormId), CommandResult> {
    let owner = owner_arg(invocation)?;
    let form = form_arg(context, invocation, 0)?;

    Ok((owner, form))
}

/// Resolves two required form arguments in argument order.
fn form_pair(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, FormId), CommandResult> {
    let first = form_arg(context, invocation, 0)?;
    let second = form_arg(context, invocation, 1)?;

    Ok((first, second))
}

/// Parses one actor value and the following numeric amount.
fn actor_value_amount(invocation: &Invocation) -> Result<(ActorValue, f64), CommandResult> {
    let value = actor_value_arg(invocation, 0)?;
    let amount = number_arg(invocation, 1)?;

    Ok((value, amount))
}

/// Parses a required actor value argument.
fn required_actor_value(invocation: &Invocation) -> Result<ActorValue, CommandResult> {
    actor_value_arg(invocation, 0)
}

/// Resolves a required owner, one form argument and a numeric argument.
fn owned_form_number(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    index: usize,
) -> Result<(FormId, FormId, f64), CommandResult> {
    let (owner, form) = owned_form(context, invocation)?;
    let value = number_arg(invocation, index)?;

    Ok((owner, form, value))
}

/// Resolves two form arguments and a following numeric argument.
fn form_pair_number(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
    index: usize,
) -> Result<(FormId, FormId, f64), CommandResult> {
    let (first, second) = form_pair(context, invocation)?;
    let value = number_arg(invocation, index)?;

    Ok((first, second, value))
}

/// Resolves two forms and optional trailing friend flags at indices two and three.
fn form_pair_flags(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, FormId, i32, i32), CommandResult> {
    let (first, second) = form_pair(context, invocation)?;
    let left = invocation.number(2).unwrap_or(0.0) as i32;
    let right = invocation.number(3).unwrap_or(0.0) as i32;

    Ok((first, second, left, right))
}

/// Uses the invocation owner or player and reads a required boolean-like flag.
fn owner_flag(invocation: &Invocation) -> (FormId, bool) {
    let owner = owner_or_player(invocation);
    let value = invocation.number(0).unwrap_or(0.0) != 0.0;

    (owner, value)
}

/// Resolves a faction form and required boolean-like numeric flag.
fn faction_flag(
    context: &ConsoleContext<'_>,
    invocation: &Invocation,
) -> Result<(FormId, bool), CommandResult> {
    let (_, faction) = owner_form(context, invocation)?;
    let flag = number_arg(invocation, 1)? != 0.0;

    Ok((faction, flag))
}

/// Resolves a FormID, player name, editor ID or display name to a loaded form.
pub(super) fn resolve_reference(session: &openfnv_game::Session, query: &str) -> Option<FormId> {
    if query.eq_ignore_ascii_case("player") {
        return Some(PLAYER_REFERENCE);
    }

    session.with_world(|world| resolve_in_world(world, query))
}

/// Resolves one query against a read-locked world.
fn resolve_in_world(world: &World, query: &str) -> Option<FormId> {
    if let Some(id) = parse_hex_form(query)
        && world.form(id).is_some()
    {
        return Some(id);
    }

    if let Some(id) = world.reference_by_editor_id(query) {
        return Some(id);
    }

    if let Some(handle) = world.cell_by_editor_id(query)
        && let Some(cell) = world.cell(handle)
        && let Some(form) = world.form_data(cell.form())
    {
        return Some(form.id());
    }

    for (handle, form) in world.forms() {
        if form_matches(world, handle, query) {
            return Some(form.id());
        }
    }

    None
}

/// Parses `0x`-prefixed or bare hexadecimal FormIDs.
fn parse_hex_form(query: &str) -> Option<FormId> {
    let digits = query
        .strip_prefix("0x")
        .or_else(|| query.strip_prefix("0X"))
        .unwrap_or(query);

    if digits.is_empty()
        || !digits
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return None;
    }

    u32::from_str_radix(digits, 16).ok().map(FormId::from_raw)
}

/// Returns whether a name equals either of a form's display strings.
fn name_matches(left: Option<&str>, right: Option<&str>, query: &str) -> bool {
    [left, right]
        .into_iter()
        .flatten()
        .any(|value| value.eq_ignore_ascii_case(query))
}

/// Tests one loaded form against a query using kind-specific naming fields.
fn form_matches(world: &World, handle: openfnv_world::FormHandle, query: &str) -> bool {
    let Some(form) = world.form_data(handle) else {
        return false;
    };

    match form.kind() {
        RecordKind::ActorBase => world.actor_base_by_form(form.id()).is_some_and(|actor| {
            name_matches(actor.editor_id.as_deref(), actor.name.as_deref(), query)
        }),
        RecordKind::Faction => world.faction_by_form(form.id()).is_some_and(|faction| {
            name_matches(faction.editor_id.as_deref(), faction.name.as_deref(), query)
        }),
        RecordKind::Race => world.race_by_form(form.id()).is_some_and(|race| {
            name_matches(race.editor_id.as_deref(), race.name.as_deref(), query)
        }),
        RecordKind::Class => world.class_by_form(form.id()).is_some_and(|class| {
            name_matches(class.editor_id.as_deref(), class.name.as_deref(), query)
        }),
        RecordKind::Perk => world.perk_by_form(form.id()).is_some_and(|perk| {
            name_matches(perk.editor_id.as_deref(), perk.name.as_deref(), query)
        }),
        RecordKind::VoiceType => world
            .voice_type_by_form(form.id())
            .is_some_and(|voice| name_matches(voice.editor_id.as_deref(), None, query)),
        RecordKind::Item => world.item_by_form(form.id()).is_some_and(|item| {
            name_matches(item.editor_id.as_deref(), item.name.as_deref(), query)
        }),
        _ => false,
    }
}

/// Converts one script error into a console failure result.
pub(super) fn script_failure(error: openfnv_obscript::ScriptError) -> CommandResult {
    let message = match error {
        openfnv_obscript::ScriptError::MissingReference
        | openfnv_obscript::ScriptError::MissingOwner => "Unknown reference.",
        openfnv_obscript::ScriptError::BadArguments => "Invalid arguments.",
        _ => "Actor command failed.",
    };

    CommandResult::error(message)
}

/// Runs one actor host operation and converts failures into console errors.
fn run_host<T>(
    context: &mut ConsoleContext<'_>,
    run: impl FnOnce(&mut dyn openfnv_obscript::ActorHost) -> Result<T, openfnv_obscript::ScriptError>,
) -> Result<T, CommandResult> {
    let Some(session) = context.host.session.as_mut() else {
        return Err(CommandResult::done());
    };

    let result = session
        .edit_actors(run)
        .unwrap_or(Err(openfnv_obscript::ScriptError::MissingReference));

    result.map_err(script_failure)
}

/// Runs a unit-returning actor edit and returns a silent success or error.
fn run_unit(
    context: &mut ConsoleContext<'_>,
    run: impl FnOnce(&mut dyn openfnv_obscript::ActorHost) -> Result<(), openfnv_obscript::ScriptError>,
) -> CommandResult {
    match run_host(context, run) {
        Ok(()) => done(),
        Err(result) => result,
    }
}

/// Runs a floating-point actor query and formats its labeled output.
fn query_float(
    context: &mut ConsoleContext<'_>,
    label: &str,
    run: impl FnOnce(&mut dyn openfnv_obscript::ActorHost) -> Result<f32, openfnv_obscript::ScriptError>,
) -> CommandResult {
    match run_host(context, run) {
        Ok(value) => CommandResult::ok(float_line(label, f64::from(value))),
        Err(result) => result,
    }
}

/// Runs an integer actor query and formats its labeled output.
fn query_integer(
    context: &mut ConsoleContext<'_>,
    label: &str,
    run: impl FnOnce(&mut dyn openfnv_obscript::ActorHost) -> Result<i32, openfnv_obscript::ScriptError>,
) -> CommandResult {
    match run_host(context, run) {
        Ok(value) => CommandResult::ok(integer_line(label, i64::from(value))),
        Err(result) => result,
    }
}

/// Runs a boolean actor query and formats its labeled output.
fn query_flag(
    context: &mut ConsoleContext<'_>,
    label: &str,
    run: impl FnOnce(
        &mut dyn openfnv_obscript::ActorHost,
    ) -> Result<bool, openfnv_obscript::ScriptError>,
) -> CommandResult {
    match run_host(context, run) {
        Ok(value) => CommandResult::ok(flag_line(label, value)),
        Err(result) => result,
    }
}

/// Returns a successful silent result for state changes.
fn done() -> CommandResult {
    CommandResult::done()
}
