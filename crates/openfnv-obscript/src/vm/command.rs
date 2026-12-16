//! Command argument decoding and execution for the implemented ObScript subset.

mod args;

use args::{
    AxisTarget, counted, ensure_empty, parse_axis, parse_move_args, parse_number_arg,
    parse_number_operand, parse_optional_int, parse_reference_arg, parse_reference_operand,
};
use openfnv_core::FormId;
use openfnv_data::Script;

use super::bytecode::{
    FIRST_FUNCTION, FUNCTION_DISABLE, FUNCTION_ENABLE, FUNCTION_FORCE_WEATHER, FUNCTION_GET_ANGLE,
    FUNCTION_GET_CURRENT_WEATHER_PERCENT, FUNCTION_GET_DISABLED, FUNCTION_GET_DISTANCE,
    FUNCTION_GET_IS_CURRENT_WEATHER, FUNCTION_GET_POS, FUNCTION_GET_SCALE,
    FUNCTION_GET_SECONDS_PASSED, FUNCTION_GET_SELF, FUNCTION_IS_IN_INTERIOR, FUNCTION_IS_RAINING,
    FUNCTION_IS_SNOWING, FUNCTION_MOVE_TO, FUNCTION_RELEASE_WEATHER_OVERRIDE, FUNCTION_SET_ANGLE,
    FUNCTION_SET_POS, FUNCTION_SET_QUEST_DELAY, FUNCTION_SET_SCALE, FUNCTION_SET_WEATHER,
};
use super::locals::Locals;
use super::reference;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Executes one command call and returns its numeric result.
pub(crate) fn call_function(
    code: u16,
    owner: Option<FormId>,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let index = code
        .checked_sub(FIRST_FUNCTION)
        .ok_or(ScriptError::UnsupportedCommand { code })?;

    if let Some(result) = call_reference_function(index, owner, params, script, locals, host) {
        return result;
    }

    match index {
        FUNCTION_GET_SECONDS_PASSED => Ok(host.seconds_passed()),
        FUNCTION_IS_RAINING => Ok(flag(host.is_raining())),
        FUNCTION_IS_SNOWING => Ok(flag(host.is_snowing())),
        FUNCTION_GET_CURRENT_WEATHER_PERCENT => Ok(f64::from(host.weather_percent())),
        FUNCTION_GET_IS_CURRENT_WEATHER => {
            let weather = parse_reference_arg(params, script, locals)?;

            Ok(flag(host.current_weather() == Some(weather)))
        }
        FUNCTION_SET_QUEST_DELAY => set_quest_delay(params, script, locals, host),
        FUNCTION_SET_WEATHER => set_weather(params, script, locals, host),
        FUNCTION_FORCE_WEATHER => force_weather(params, script, locals, host),
        FUNCTION_RELEASE_WEATHER_OVERRIDE => host.release_weather_override().map(|()| 0.0),
        _ => Err(ScriptError::UnsupportedCommand { code }),
    }
}

/// Returns whether a game function index takes an owning reference.
fn is_reference_command(index: u16) -> bool {
    matches!(
        index,
        FUNCTION_GET_DISTANCE
            | FUNCTION_GET_SELF
            | FUNCTION_GET_POS
            | FUNCTION_SET_POS
            | FUNCTION_GET_ANGLE
            | FUNCTION_SET_ANGLE
            | FUNCTION_GET_SCALE
            | FUNCTION_SET_SCALE
            | FUNCTION_ENABLE
            | FUNCTION_DISABLE
            | FUNCTION_GET_DISABLED
            | FUNCTION_MOVE_TO
            | FUNCTION_IS_IN_INTERIOR
    )
}

/// Executes commands whose parameter includes an owning reference.
fn call_reference_function(
    index: u16,
    owner: Option<FormId>,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Option<Result<f64, ScriptError>> {
    if !is_reference_command(index) {
        return None;
    }

    let owner = match owner {
        Some(owner) => owner,
        None => return Some(Err(ScriptError::MissingOwner)),
    };

    Some(dispatch_reference_command(
        index, owner, params, script, locals, host,
    ))
}

/// Executes owner-reference transform, query and action commands.
fn dispatch_reference_command(
    index: u16,
    owner: FormId,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    match index {
        FUNCTION_GET_DISTANCE => get_distance(owner, params, script, locals, host),
        FUNCTION_GET_SELF => Ok(reference::encode_form(owner)),
        FUNCTION_GET_POS => axis_command(owner, params, |form| {
            let position = host.reference_position(form)?;

            Ok([
                f64::from(position[0]),
                f64::from(position[1]),
                f64::from(position[2]),
            ])
        }),
        FUNCTION_SET_POS => set_axis(owner, params, script, locals, host, AxisTarget::Position),
        FUNCTION_GET_ANGLE => axis_command(owner, params, |form| host.reference_angles(form)),
        FUNCTION_SET_ANGLE => set_axis(owner, params, script, locals, host, AxisTarget::Angle),
        FUNCTION_GET_SCALE => host.reference_scale(owner).map(f64::from),
        FUNCTION_SET_SCALE => parse_number_arg(params, script, locals, host).and_then(|value| {
            host.set_reference_scale(owner, value as f32)?;

            Ok(0.0)
        }),
        FUNCTION_ENABLE => set_enabled(Some(owner), true, params, script, locals, host),
        FUNCTION_DISABLE => set_enabled(Some(owner), false, params, script, locals, host),
        FUNCTION_GET_DISABLED => get_disabled(owner, host),
        FUNCTION_MOVE_TO => move_to(host, owner, params, script, locals),
        FUNCTION_IS_IN_INTERIOR => host.is_in_interior(owner).map(flag),
        _ => Err(ScriptError::UnsupportedCommand {
            code: FIRST_FUNCTION + index,
        }),
    }
}

/// Returns the owning reference or reports a missing owner error.
fn require_owner(owner: Option<FormId>) -> Result<FormId, ScriptError> {
    owner.ok_or(ScriptError::MissingOwner)
}

/// Converts a condition boolean into a script double.
fn flag(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

/// Executes one axis-parameter command with a reference reader.
fn axis_command(
    owner: FormId,
    params: &[u8],
    read: impl FnOnce(FormId) -> Result<[f64; 3], ScriptError>,
) -> Result<f64, ScriptError> {
    let axis = parse_axis(params)?;
    let values = read(owner)?;

    Ok(axis_value(axis, values))
}

/// Picks one axis component, leaving unknown axes at zero.
fn axis_value(axis: u8, values: [f64; 3]) -> f64 {
    match axis {
        b'X' => values[0],
        b'Y' => values[1],
        b'Z' => values[2],
        _ => 0.0,
    }
}

/// Executes `GetDistance` from the owner to another reference.
fn get_distance(
    owner: FormId,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let target = parse_reference_arg(params, script, locals)?;
    let left = host.reference_position(owner)?;
    let right = host.reference_position(target)?;
    let delta = [
        f64::from(left[0] - right[0]),
        f64::from(left[1] - right[1]),
        f64::from(left[2] - right[2]),
    ];

    Ok((delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt())
}

/// Executes `SetPos` or `SetAngle` for one axis.
fn set_axis(
    owner: FormId,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    target: AxisTarget,
) -> Result<f64, ScriptError> {
    let mut cursor = counted(params, 2)?;
    let axis = cursor.u8()?;
    let value = parse_number_operand(&mut cursor, script, locals, host)? as f32;

    ensure_empty(&cursor)?;

    match target {
        AxisTarget::Position => host.set_reference_position(owner, axis, value)?,
        AxisTarget::Angle => host.set_reference_angle(owner, axis, value)?,
    }

    Ok(0.0)
}

/// Executes `Enable` or `Disable` with its optional fade argument.
fn set_enabled(
    owner: Option<FormId>,
    enabled: bool,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let owner = require_owner(owner)?;
    let fade = parse_optional_int(params, script, locals, host)? != 0;

    host.set_reference_enabled(owner, enabled, fade)?;

    Ok(0.0)
}

/// Executes `GetDisabled` for one reference.
fn get_disabled(owner: FormId, host: &mut dyn ScriptHost) -> Result<f64, ScriptError> {
    Ok(flag(host.reference_disabled(owner)?))
}

/// Executes `MoveTo` with optional X, Y and Z offsets.
fn move_to(
    host: &mut dyn ScriptHost,
    owner: FormId,
    params: &[u8],
    script: &Script,
    locals: &Locals,
) -> Result<f64, ScriptError> {
    let args = parse_move_args(params, script, locals, host)?;

    host.move_reference(owner, args.target, args.offset)?;

    Ok(0.0)
}

/// Reads a quest reference and one numeric argument.
fn reference_and_number(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<(FormId, f64), ScriptError> {
    let mut cursor = counted(params, 2)?;
    let form = parse_reference_operand(&mut cursor, script, locals)?;
    let value = parse_number_operand(&mut cursor, script, locals, host)?;

    ensure_empty(&cursor)?;

    Ok((form, value))
}

/// Executes `SetQuestDelay quest delay`.
fn set_quest_delay(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let (quest, delay) = reference_and_number(params, script, locals, host)?;

    host.set_quest_delay(quest, delay as f32)?;

    Ok(0.0)
}

/// Executes `SetWeather weather flag`.
fn set_weather(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let (weather, flag) = reference_and_number(params, script, locals, host)?;

    host.set_weather(weather, flag != 0.0)?;

    Ok(0.0)
}

/// Executes `ForceWeather weather`.
fn force_weather(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let weather = parse_reference_arg(params, script, locals)?;

    host.force_weather(weather, false)?;

    Ok(0.0)
}
