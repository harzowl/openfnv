//! Typed console command definitions and execution.

use std::path::{Path, PathBuf};

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand};
use openfnv_core::{FormId, GameTime, Radians};
use openfnv_data::Rotation;
use openfnv_save::{EXTENSION, list_saves, next_save_number, scrubbed_name};

use crate::{DataDirectory, SessionHost};

/// Parses one whitespace-split console line into a typed subcommand.
#[derive(Debug, Parser)]
#[command(
    name = "console",
    no_binary_name = true,
    disable_help_flag = true,
    disable_help_subcommand = true,
    disable_version_flag = true
)]
struct ConsoleLine {
    /// Subcommand selected by the first console token.
    #[command(subcommand)]
    command: ConsoleCommand,
}

/// Console commands backed by this skeleton.
#[derive(Debug, Subcommand)]
enum ConsoleCommand {
    /// Set a supported global value.
    #[command(name = "set", about = "set gamehour to <hour>")]
    Set {
        /// Global name compared case-insensitively with supported globals.
        global: String,

        /// Literal `to` separator.
        to: String,

        /// New numeric value.
        value: f32,
    },

    /// Set a supported actor value.
    #[command(
        name = "setav",
        visible_alias = "player.setav",
        about = "setav speedmult <value>"
    )]
    SetAv {
        /// Actor value name.
        attribute: String,

        /// New numeric value.
        value: f32,
    },

    /// Toggle free-flight collision.
    #[command(name = "tcl", about = "tcl")]
    Tcl,

    /// Force a loaded weather form.
    #[command(
        name = "fw",
        visible_alias = "forceweather",
        about = "fw <weather formid|editor id>"
    )]
    Fw {
        /// Weather form or editor ID query.
        query: String,
    },

    /// Save the session.
    #[command(name = "save", about = "save [name]")]
    Save {
        /// Optional save name.
        name: Option<String>,
    },

    /// Load a save.
    #[command(name = "load", about = "load [name]")]
    Load {
        /// Optional save name.
        name: Option<String>,
    },

    /// Print player position.
    #[command(
        name = "player.getpos",
        visible_alias = "getpos",
        about = "player.getpos [x|y|z]"
    )]
    GetPos {
        /// Optional `x`, `y` or `z` selector; other values print usage.
        axis: Option<String>,
    },

    /// Print player rotation.
    #[command(
        name = "player.getangle",
        visible_alias = "getangle",
        about = "player.getangle [x|y|z]"
    )]
    GetAngle {
        /// Optional `x`, `y` or `z` selector; other values print usage.
        axis: Option<String>,
    },

    /// Print the command help lines.
    #[command(name = "help", about = "help")]
    Help,
}

impl ConsoleCommand {
    /// Runs one parsed command against the session.
    fn run(self, host: &mut SessionHost, data: Option<&DataDirectory>) -> Vec<String> {
        match self {
            Self::Set { global, to, value } => run_set(&global, &to, value, host),
            Self::SetAv { attribute, value } => run_setav(&attribute, value, host),
            Self::Tcl => run_tcl(host),
            Self::Fw { query } => run_weather(&query, host),
            Self::Save { name } => run_save(name.as_deref(), host, data),
            Self::Load { name } => run_load(host, name.as_deref(), data),
            Self::GetPos { axis } => run_getpos(axis.as_deref(), host),
            Self::GetAngle { axis } => run_getangle(axis.as_deref(), host),
            Self::Help => command_help(),
        }
    }
}

/// Runs one console line and returns printed output lines.
pub(crate) fn execute_line(
    line: &str,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> Vec<String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    if tokens.is_empty() {
        return Vec::new();
    }

    match ConsoleLine::try_parse_from(&tokens) {
        Ok(parsed) => parsed.command.run(host, data),
        Err(error) if error.kind() == ErrorKind::InvalidSubcommand => {
            vec![format!("Script command \"{}\" not found.", tokens[0])]
        }
        Err(error) => vec![error.to_string()],
    }
}

/// Rejects NaN and infinities so console values cannot poison session state.
fn finite_number(value: f32) -> std::result::Result<f32, String> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err("Invalid numeric value.".to_string())
    }
}

/// Runs `set <global> to <value>` for supported session globals.
fn run_set(global: &str, to: &str, value: f32, host: &mut SessionHost) -> Vec<String> {
    if !to.eq_ignore_ascii_case("to") {
        return vec!["Usage: set <global> to <value>".to_string()];
    }

    let value = match finite_number(value) {
        Ok(value) => value,
        Err(error) => return vec![error],
    };

    if global.eq_ignore_ascii_case("gamehour") {
        if let Some(session) = host.session.as_mut() {
            session.set_game_hour(GameTime::from_hours(value));
        }

        return Vec::new();
    }

    vec![format!("Unknown global: {global}")]
}

/// Runs `setav speedmult <value>` for player ground speed.
fn run_setav(attribute: &str, value: f32, host: &mut SessionHost) -> Vec<String> {
    if !attribute.eq_ignore_ascii_case("speedmult") {
        return vec![format!("Unknown actor value: {attribute}")];
    }

    let value = match finite_number(value) {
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
fn run_tcl(host: &mut SessionHost) -> Vec<String> {
    if let Some(session) = host.session.as_mut() {
        let next = !session.is_flying();
        session.set_flying(next);
    }

    Vec::new()
}

/// Runs `fw <weather>`.
fn run_weather(query: &str, host: &mut SessionHost) -> Vec<String> {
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

/// Writes a new numbered save or a named save into the save directory.
fn run_save(
    name: Option<&str>,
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
    let path = match name {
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
fn run_load(
    host: &mut SessionHost,
    name: Option<&str>,
    data: Option<&DataDirectory>,
) -> Vec<String> {
    let Some(data) = data else {
        return vec!["Load failed.".to_string()];
    };
    let directory = data.saves_directory();
    let path = match resolve_load_path(&directory, name) {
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

/// Prints player position for an optional axis.
fn run_getpos(axis: Option<&str>, host: &mut SessionHost) -> Vec<String> {
    let Some((position, _)) = pose_axes(host) else {
        return Vec::new();
    };

    print_axis("player.getpos", axis, position)
}

/// Prints player angle for an optional axis.
fn run_getangle(axis: Option<&str>, host: &mut SessionHost) -> Vec<String> {
    let Some((_, angles)) = pose_axes(host) else {
        return Vec::new();
    };

    print_axis("player.getangle", axis, angles)
}

/// Prints one requested axis or all axes.
fn print_axis(command: &str, axis: Option<&str>, values: [f32; 3]) -> Vec<String> {
    let Some(axis) = axis else {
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

/// Lists command descriptions from the clap command definition.
fn command_help() -> Vec<String> {
    ConsoleLine::command()
        .get_subcommands()
        .filter_map(|command| command.get_about().map(ToString::to_string))
        .collect()
}
