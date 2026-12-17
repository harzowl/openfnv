//! OpenFNV save and load handlers for the console commands.

use std::path::{Path, PathBuf};

use openfnv_save::{SaveDocument, list_saves, next_save_number, scrubbed_name};

use super::CommandResult;
use crate::{DataDirectory, SessionHost};

/// Writes a new numbered save or a named save into the save directory.
pub(super) fn run_save(
    name: Option<&str>,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> CommandResult {
    let Some(data) = data else {
        return CommandResult::error("Save failed.");
    };
    let Some(session) = host.session.as_ref() else {
        return CommandResult::done();
    };
    let directory = data.saves_directory();
    let entries = match list_saves(&directory) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(%error, "could not list saves");

            return CommandResult::error("Save failed.");
        }
    };
    let number = next_save_number(&entries);
    let document = match session.save_document(number) {
        Ok(document) => document,
        Err(error) => {
            tracing::warn!(%error, "could not build save");

            return CommandResult::error("Save failed.");
        }
    };
    let path = match name {
        Some(name) => named_save_path(&directory, name),
        None => directory.join(openfnv_save::file_name(&document.header)),
    };

    if let Err(error) = openfnv_save::write_document(&path, &document) {
        tracing::warn!(%error, "save failed");

        return CommandResult::error("Save failed.");
    }

    tracing::info!(save = number, "game saved");

    CommandResult::done()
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
        return CommandResult::error("Load failed.");
    };
    let directory = data.saves_directory();
    let path = match resolve_load_path(&directory, name) {
        Ok(path) => path,
        Err(error) => return CommandResult::error(error),
    };
    let Some(session) = host.session.as_mut() else {
        return CommandResult::done();
    };

    if let Err(error) = session.load(&path) {
        tracing::warn!(%error, "load failed");

        return CommandResult::error("Load failed.");
    }

    tracing::info!(path = ?path.file_name(), "game loaded");

    CommandResult::done()
}

/// Resolves a named save path or the newest readable save.
fn resolve_load_path(directory: &Path, name: Option<&str>) -> Result<PathBuf, String> {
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
    let extension = SaveDocument::file_extension();
    let wanted = name.to_ascii_lowercase();
    let suffix = format!(".{extension}");
    let wanted_file = if wanted.ends_with(&suffix) {
        wanted
    } else {
        format!("{wanted}.{extension}")
    };

    list_saves(directory).ok()?.into_iter().find_map(|entry| {
        let filename = entry.path.file_name()?.to_str()?.to_ascii_lowercase();

        (filename == wanted_file).then_some(entry.path)
    })
}
