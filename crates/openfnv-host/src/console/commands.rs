//! Console commands that replace the removed debug controls.

use std::path::{Path, PathBuf};

use openfnv_core::{FormId, GameTime, Radians};
use openfnv_data::Rotation;
use openfnv_save::{EXTENSION, list_saves, next_save_number, scrubbed_name};

use crate::{DataDirectory, SessionHost};

/// Runs one console line and returns printed output lines.
pub(crate) fn execute_line(
    line: &str,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> Vec<String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let Some((command, rest)) = tokens.split_first() else {
        return Vec::new();
    };
    let command = command.to_ascii_lowercase();

    match command.as_str() {
        "set" => command_set(rest, host),
        "setav" | "player.setav" => command_setav(rest, host),
        "tcl" => command_tcl(host),
        "fw" | "forceweather" => command_weather(rest, host),
        "save" => command_save(rest, host, data),
        "load" => command_load(host, rest, data),
        "player.getpos" | "getpos" => command_getpos(rest, host),
        "player.getangle" | "getangle" => command_getangle(rest, host),
        "help" => command_help(),
        _ => vec![format!("Script command \"{}\" not found.", tokens[0])],
    }
}

/// Parses a finite numeric console argument or returns the standard error.
fn parse_number(token: Option<&&str>) -> std::result::Result<f32, String> {
    let Some(token) = token else {
        return Err("Invalid numeric value.".to_string());
    };
    let value = token
        .parse::<f32>()
        .map_err(|_| "Invalid numeric value.".to_string())?;

    if !value.is_finite() {
        return Err("Invalid numeric value.".to_string());
    }

    Ok(value)
}

/// Runs `set <global> to <value>` for the supported session globals.
fn command_set(tokens: &[&str], host: &mut SessionHost) -> Vec<String> {
    let Some(name) = tokens.first() else {
        return vec!["Usage: set <global> to <value>".to_string()];
    };

    if !tokens
        .get(1)
        .is_some_and(|word| word.eq_ignore_ascii_case("to"))
    {
        return vec!["Usage: set <global> to <value>".to_string()];
    }

    let value = match parse_number(tokens.get(2)) {
        Ok(value) => value,
        Err(error) => return vec![error],
    };

    if name.eq_ignore_ascii_case("gamehour") {
        if let Some(session) = host.session.as_mut() {
            session.set_game_hour(GameTime::from_hours(value));
        }

        return Vec::new();
    }

    vec![format!("Unknown global: {name}")]
}

/// Runs `setav speedmult <value>` for the player's ground speed.
fn command_setav(tokens: &[&str], host: &mut SessionHost) -> Vec<String> {
    let Some(attribute) = tokens.first() else {
        return vec!["Usage: setav speedmult <value>".to_string()];
    };

    if !attribute.eq_ignore_ascii_case("speedmult") {
        return vec![format!("Unknown actor value: {attribute}")];
    }

    let value = match parse_number(tokens.get(1)) {
        Ok(value) if value > 0.0 => value,
        Ok(_) => return vec!["Invalid numeric value.".to_string()],
        Err(error) => return vec![error],
    };

    if let Some(session) = host.session.as_mut() {
        session.set_speed_multiplier(value);
    }

    Vec::new()
}

/// Runs `tcl`, toggling free-flight collision.
fn command_tcl(host: &mut SessionHost) -> Vec<String> {
    if let Some(session) = host.session.as_mut() {
        let next = !session.is_flying();
        session.set_flying(next);
    }

    Vec::new()
}

/// Forces one weather form by FormID or editor ID.
fn command_weather(tokens: &[&str], host: &mut SessionHost) -> Vec<String> {
    let Some(query) = tokens.first() else {
        return vec!["Usage: fw <weather formid>".to_string()];
    };
    let Some(session) = host.session.as_mut() else {
        return Vec::new();
    };
    let Some(form) = resolve_weather(session, query) else {
        return vec![format!("Weather not found: {query}")];
    };
    let _ = session.force_weather(form, true);

    Vec::new()
}

/// Resolves a weather form by hexadecimal FormID or editor ID.
fn resolve_weather(session: &openfnv_game::Session, query: &str) -> Option<FormId> {
    let hex = query
        .strip_prefix("0x")
        .or_else(|| query.strip_prefix("0X"))
        .unwrap_or(query);

    if let Ok(raw) = u32::from_str_radix(hex, 16) {
        let id = FormId::from_raw(raw);

        if session
            .world()
            .form(id)
            .and_then(|form| session.world().weather_data(form))
            .is_some()
        {
            return Some(id);
        }
    }

    session.world().forms().find_map(|(handle, form)| {
        session
            .world()
            .weather_data(handle)
            .and_then(|weather| weather.editor_id.as_deref())
            .is_some_and(|name| name.eq_ignore_ascii_case(query))
            .then_some(form.id())
    })
}

/// Writes a new numbered save or a named save into the save directory.
fn command_save(
    tokens: &[&str],
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> Vec<String> {
    let Some(data) = data else {
        return vec!["Save failed.".to_string()];
    };
    let Some(session) = host.session.as_ref() else {
        return Vec::new();
    };
    let directory = data.saves_directory();
    let entries = match list_saves(&directory) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(%error, "could not list saves");

            return vec!["Save failed.".to_string()];
        }
    };
    let number = next_save_number(&entries);
    let document = match session.save_document(number) {
        Ok(document) => document,
        Err(error) => {
            tracing::warn!(%error, "could not build save");

            return vec!["Save failed.".to_string()];
        }
    };
    let path = match tokens.first() {
        Some(name) => named_save_path(&directory, name),
        None => directory.join(openfnv_save::file_name(&document.header)),
    };

    if let Err(error) = openfnv_save::write_document(&path, &document) {
        tracing::warn!(%error, "save failed");

        return vec!["Save failed.".to_string()];
    }

    tracing::info!(save = number, "game saved");
    Vec::new()
}

/// Builds one named save path inside the save directory.
fn named_save_path(directory: &Path, name: &str) -> PathBuf {
    let suffix = format!(".{EXTENSION}");
    let lower = name.to_ascii_lowercase();

    let stem = if lower.ends_with(&suffix) {
        &name[..name.len() - suffix.len()]
    } else {
        name
    };

    directory.join(format!("{}.{EXTENSION}", scrubbed_name(stem)))
}

/// Loads a named save or the newest save.
fn command_load(
    host: &mut SessionHost,
    tokens: &[&str],
    data: Option<&DataDirectory>,
) -> Vec<String> {
    let Some(data) = data else {
        return vec!["Load failed.".to_string()];
    };
    let directory = data.saves_directory();
    let path = match resolve_load_path(&directory, tokens.first().copied()) {
        Ok(path) => path,
        Err(error) => return vec![error],
    };
    let Some(session) = host.session.as_mut() else {
        return Vec::new();
    };

    if let Err(error) = session.load(&path) {
        tracing::warn!(%error, "load failed");

        return vec!["Load failed.".to_string()];
    }

    tracing::info!(path = ?path.file_name(), "game loaded");
    Vec::new()
}

/// Resolves a named save path or the newest readable save.
fn resolve_load_path(directory: &Path, name: Option<&str>) -> std::result::Result<PathBuf, String> {
    let Some(name) = name else {
        return list_saves(directory)
            .ok()
            .and_then(|entries| entries.into_iter().find(|entry| entry.header.is_some()))
            .map(|entry| entry.path)
            .ok_or_else(|| "[NO SAVES FOUND]".to_string());
    };
    let direct = named_save_path(directory, name);

    if direct.is_file() {
        return Ok(direct);
    }

    find_save(directory, name).ok_or_else(|| format!("Save not found: {name}"))
}

/// Finds a save by file name or stem, ignoring case.
fn find_save(directory: &Path, name: &str) -> Option<PathBuf> {
    let wanted = name.to_ascii_lowercase();
    let suffix = format!(".{EXTENSION}");
    let wanted_file = if wanted.ends_with(&suffix) {
        wanted
    } else {
        format!("{wanted}.{EXTENSION}")
    };

    list_saves(directory).ok()?.into_iter().find_map(|entry| {
        let filename = entry.path.file_name()?.to_str()?.to_ascii_lowercase();

        (filename == wanted_file).then_some(entry.path)
    })
}

/// Returns the player's reference feet position and reference angle degrees.
fn pose_axes(host: &SessionHost) -> Option<([f32; 3], [f32; 3])> {
    let pose = host.pose()?;
    let position = pose.transform.position;
    let feet = [position.x, position.y, position.z - pose.center_height];
    let reference = Rotation::new(
        Radians::new(-pose.transform.rotation.pitch),
        Radians::ZERO,
        Radians::new(-pose.transform.rotation.yaw),
    );
    let angles = [
        reference.pitch.to_degrees(),
        reference.roll.to_degrees(),
        reference.yaw.to_degrees(),
    ];

    Some((feet, angles))
}

/// Prints one player position axis or all three in reference feet space.
fn command_getpos(tokens: &[&str], host: &mut SessionHost) -> Vec<String> {
    let Some((position, _)) = pose_axes(host) else {
        return Vec::new();
    };

    print_axis("player.getpos", tokens, position)
}

/// Prints one player angle axis in reference degrees.
fn command_getangle(tokens: &[&str], host: &mut SessionHost) -> Vec<String> {
    let Some((_, angles)) = pose_axes(host) else {
        return Vec::new();
    };

    print_axis("player.getangle", tokens, angles)
}

/// Prints one requested axis or all axes.
fn print_axis(command: &str, tokens: &[&str], values: [f32; 3]) -> Vec<String> {
    let Some(axis) = tokens.first() else {
        return vec![format!(
            "{command}: x {:.2}, y {:.2}, z {:.2}",
            values[0], values[1], values[2]
        )];
    };
    let index = match axis.to_ascii_lowercase().as_str() {
        "x" => 0,
        "y" => 1,
        "z" => 2,
        _ => return vec![format!("Usage: {command} x|y|z")],
    };

    vec![format!("{axis} = {:.2}", values[index])]
}

/// Lists the console commands backed by this skeleton.
fn command_help() -> Vec<String> {
    vec![
        "help".to_string(),
        "set gamehour to <hour>".to_string(),
        "setav speedmult <value>".to_string(),
        "tcl".to_string(),
        "fw <weather formid|editor id>".to_string(),
        "save [name]".to_string(),
        "load [name]".to_string(),
        "player.getpos [x|y|z]".to_string(),
        "player.getangle [x|y|z]".to_string(),
    ]
}
