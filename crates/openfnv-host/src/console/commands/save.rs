//! OpenFNV save and load handlers for the console commands.

use std::path::{Path, PathBuf};

use openfnv_save::{SaveDocument, SaveEntry, next_save_number, scrubbed_name};

use super::CommandResult;
use crate::{DataDirectory, SessionHost};

/// Writes a new numbered save or a named save into the save directory.
pub(super) fn run_save(
    name: Option<&str>,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> CommandResult {
    let Some(data) = data else {
        return toast(CommandResult::error("Save failed."), "Save failed.");
    };

    if host.session.is_none() {
        return CommandResult::done();
    }

    let directory = data.saves_directory();
    let entries = match SaveEntry::list(&directory) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(%error, "could not list saves");

            return toast(CommandResult::error("Save failed."), "Save failed.");
        }
    };
    let number = next_save_number(&entries);
    let document = match crate::save::build_document(host, number) {
        Ok(document) => document,
        Err(()) => return toast(CommandResult::error("Save failed."), "Save failed."),
    };
    let path = match name {
        Some(name) => named_save_path(&directory, name),
        None => directory.join(document.header.file_name()),
    };

    if crate::save::write_document(&path, &document).is_err() {
        return toast(CommandResult::error("Save failed."), "Save failed.");
    }

    toast(CommandResult::done(), crate::save::saved_toast(&path))
}

/// Builds one named save path inside the save directory.
fn named_save_path(directory: &Path, name: &str) -> PathBuf {
    let extension = SaveDocument::file_extension();
    let suffix = format!(".{extension}");
    let lower = name.to_ascii_lowercase();
    let stem = if lower.ends_with(&suffix) {
        name.strip_suffix(&suffix).unwrap_or(name)
    } else {
        name
    };

    directory.join(format!("{}.{extension}", scrubbed_name(stem)))
}

/// Loads a named save or the newest save.
pub(super) fn run_load(
    host: &mut SessionHost,
    name: Option<&str>,
    data: Option<&DataDirectory>,
) -> CommandResult {
    let Some(data) = data else {
        return toast(CommandResult::error("Load failed."), "Load failed.");
    };
    let directory = data.saves_directory();
    let path = match resolve_load_path(&directory, name) {
        Ok(path) => path,
        Err(error) => return toast(CommandResult::error(error), "Load failed."),
    };

    if host.session.is_none() {
        return CommandResult::done();
    }

    if crate::save::load_save(host, &path).is_err() {
        return toast(CommandResult::error("Load failed."), "Load failed.");
    }

    toast(CommandResult::done(), crate::save::loaded_toast(&path))
}

/// Resolves a named save path or the newest readable save.
fn resolve_load_path(directory: &Path, name: Option<&str>) -> Result<PathBuf, String> {
    let Some(name) = name else {
        return SaveEntry::list(directory)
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
    let extension = SaveDocument::file_extension();
    let wanted = name.to_ascii_lowercase();
    let suffix = format!(".{extension}");
    let wanted_file = if wanted.ends_with(&suffix) {
        wanted
    } else {
        format!("{wanted}.{extension}")
    };

    SaveEntry::list(directory)
        .ok()?
        .into_iter()
        .find_map(|entry| {
            let filename = entry.path.file_name()?.to_str()?.to_ascii_lowercase();

            (filename == wanted_file).then_some(entry.path)
        })
}

/// Attaches one toast message to a console outcome.
fn toast(
    mut outcome: openfnv_obscript::ConsoleOutcome,
    message: impl Into<String>,
) -> openfnv_obscript::ConsoleOutcome {
    outcome.toast = Some(message.into());

    outcome
}
