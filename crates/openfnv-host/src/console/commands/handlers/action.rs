//! State-changing console handlers backed by session settings and saves.

use openfnv_core::{FormId, GameTime};

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use super::super::save;
use super::super::types::{ActorValueName, GlobalName};
use crate::{DataDirectory, SessionHost};

/// Sets the session clock from a `set gamehour to <value>` statement.
pub(crate) fn run_set(global: GlobalName, value: f64, host: &mut SessionHost) -> CommandResult {
    let hours = value as f32;

    if !hours.is_finite() {
        return CommandResult::error("Invalid numeric value.");
    }

    match global {
        GlobalName::GameHour => {
            if let Some(session) = host.session.as_mut() {
                session.set_game_hour(GameTime::from_hours(hours));
            }

            CommandResult::done()
        }
    }
}

/// Toggles free-flight collision.
fn toggle_collision(
    _invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    if let Some(session) = host.session.as_mut() {
        let next = !session.is_flying();
        session.set_flying(next);
    }

    CommandResult::done()
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "ToggleCollision",
        toggle_collision,
    )
}

/// Sets a player actor value.
fn set_actor_value(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    if invocation.owner != Some(PLAYER_REFERENCE) {
        return CommandResult::error(unsupported_reference(invocation.owner));
    }

    let Some(attribute) = invocation.actor_value(0) else {
        return CommandResult::failed(invocation.usage());
    };
    let Some(amount) = invocation.number(1) else {
        return CommandResult::failed(invocation.usage());
    };
    let amount = amount as f32;

    if !amount.is_finite() || amount <= 0.0 {
        return CommandResult::error("Invalid numeric value.");
    }

    match attribute {
        ActorValueName::SpeedMult => {
            if let Some(session) = host.session.as_mut() {
                session.set_speed_multiplier(amount);
            }

            CommandResult::done()
        }
    }
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "SetActorValue",
        set_actor_value,
    )
}

/// Weather state change selected by the `ForceWeather` or `SetWeather` entry.
#[derive(Clone, Copy)]
enum WeatherChange {
    /// Force a weather immediately, optionally pinning the override.
    Force,

    /// Select the next weather without an immediate transition.
    Set,
}

/// Applies a weather command from its first weather argument and optional flag.
fn change_weather(
    invocation: Invocation,
    host: &mut SessionHost,
    change: WeatherChange,
) -> CommandResult {
    let form = match weather_target(&invocation, host) {
        Ok(form) => form,
        Err(lines) => return CommandResult::failed(lines),
    };
    let Some(session) = host.session.as_mut() else {
        return CommandResult::done();
    };
    let flag = invocation.number(1).is_some_and(|value| value != 0.0);

    match change {
        WeatherChange::Force => {
            let _ = session.force_weather(form, flag);
        }
        WeatherChange::Set => {
            let _ = session.set_weather(form, flag);
        }
    }

    CommandResult::done()
}

/// Forces a loaded weather form immediately, optionally pinning the override.
fn force_weather(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    change_weather(invocation, host, WeatherChange::Force)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "ForceWeather",
        force_weather,
    )
}

/// Selects the next weather form without an immediate transition.
fn set_weather(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    change_weather(invocation, host, WeatherChange::Set)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("SetWeather", set_weather)
}

/// Releases a pinned weather override.
fn release_weather_override(
    _invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    let Some(session) = host.session.as_mut() else {
        return CommandResult::done();
    };

    let _ = session.release_weather_override();

    CommandResult::done()
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new(
        "ReleaseWeatherOverride",
        release_weather_override,
    )
}

/// Saves the session to an OpenFNV save file.
fn save_game(
    invocation: Invocation,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> CommandResult {
    save::run_save(invocation.text(0), host, data)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("SaveGame", save_game)
}

/// Loads the session from an OpenFNV save file.
fn load_game(
    invocation: Invocation,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> CommandResult {
    save::run_load(host, invocation.text(0), data)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("LoadGame", load_game)
}

/// Formats an error for commands that only implement the player reference.
fn unsupported_reference(owner: Option<FormId>) -> String {
    match owner {
        Some(form) => format!("Unsupported reference: {:08X}", form.raw()),
        None => "Unsupported reference.".to_string(),
    }
}

/// Resolves the first invocation argument to a loaded weather form.
fn weather_target(invocation: &Invocation, host: &SessionHost) -> Result<FormId, Vec<String>> {
    let Some(query) = invocation.text(0) else {
        return Err(invocation.usage());
    };
    let Some(session) = host.session.as_ref() else {
        return Err(Vec::new());
    };
    let Some(form) = resolve_weather(session, query) else {
        return Err(vec![format!("Weather not found: {query}")]);
    };

    Ok(form)
}

/// Resolves a weather form by hexadecimal FormID or editor ID.
fn resolve_weather(session: &openfnv_game::Session, query: &str) -> Option<FormId> {
    let hex = query
        .strip_prefix("0x")
        .or_else(|| query.strip_prefix("0X"))
        .unwrap_or(query);
    let world = session.world();

    if let Ok(raw) = u32::from_str_radix(hex, 16) {
        let id = FormId::from_raw(raw);

        if world
            .form(id)
            .and_then(|form| world.weather_data(form))
            .is_some()
        {
            return Some(id);
        }
    }

    world.forms().find_map(|(handle, form)| {
        world
            .weather_data(handle)
            .and_then(|weather| weather.editor_id.as_deref())
            .is_some_and(|name| name.eq_ignore_ascii_case(query))
            .then_some(form.id())
    })
}
