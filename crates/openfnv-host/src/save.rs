//! Shared host save and load operations and debug quicksave hotkeys.

use std::path::{Path, PathBuf};

use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use openfnv_save::{Header, SaveDocument};

use crate::save_catalog::SaveCatalog;
use crate::ui::toast::Toasts;
use crate::{DataDirectory, SessionHost};

/// File name of the debug quicksave under the saves directory.
const QUICKSAVE_FILE: &str = "quicksave.ofsave";

/// Returns the debug quicksave path under the data directory.
fn quicksave_path(data: &DataDirectory) -> PathBuf {
    data.saves_directory().join(QUICKSAVE_FILE)
}

/// Returns the file name shown in a save or load toast.
fn display_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("save")
        .to_string()
}

/// Formats the toast shown after a successful save.
pub(crate) fn saved_toast(path: &Path) -> String {
    format!("Game saved: {}", display_name(path))
}

/// Formats the toast shown after a successful load.
pub(crate) fn loaded_toast(path: &Path) -> String {
    format!("Game loaded: {}", display_name(path))
}

/// Builds one save document for a numbered slot.
pub(crate) fn build_document(host: &SessionHost, number: u32) -> Result<SaveDocument, ()> {
    let Some(session) = host.session.as_ref() else {
        return Err(());
    };

    session.save_document(number).map_err(|error| {
        tracing::warn!(%error, "could not build save");
    })
}

/// Writes one save document and returns its header.
pub(crate) fn write_document(path: &Path, document: &SaveDocument) -> Result<Header, ()> {
    openfnv_save::write_document(path, document).map_err(|error| {
        tracing::warn!(%error, "save failed");
    })?;
    tracing::info!(save = document.header.save_number, "game saved");

    Ok(document.header.clone())
}

/// Loads one save file into the session.
pub(crate) fn load_save(host: &mut SessionHost, path: &Path) -> Result<(), ()> {
    let Some(session) = host.session.as_mut() else {
        return Err(());
    };

    session.load(path).map_err(|error| {
        tracing::warn!(%error, "load failed");
    })?;
    tracing::info!(path = ?path.file_name(), "game loaded");

    Ok(())
}

/// Number kept by an existing save slot, or the next free slot.
pub(crate) fn slot_number(directory: &Path, path: &Path) -> u32 {
    let entries = openfnv_save::SaveEntry::list(directory).unwrap_or_default();

    entries
        .iter()
        .find(|entry| entry.path == path)
        .and_then(|entry| entry.header.as_ref())
        .map_or_else(
            || openfnv_save::next_save_number(&entries),
            |header| header.save_number,
        )
}

/// Saves the running session to the debug quicksave slot.
fn quick_save(
    host: &SessionHost,
    data: &DataDirectory,
    catalog: Option<&mut SaveCatalog>,
    toasts: &mut Toasts,
) {
    let directory = data.saves_directory();
    let path = directory.join(QUICKSAVE_FILE);
    let number = slot_number(&directory, &path);
    let document = match build_document(host, number) {
        Ok(document) => document,
        Err(()) => {
            toasts.push("Save failed.");

            return;
        }
    };

    match write_document(&path, &document) {
        Ok(header) => {
            if let Some(catalog) = catalog {
                catalog.record_saved(&directory, path.clone(), header);
            }

            toasts.push(saved_toast(&path));
        }
        Err(()) => toasts.push("Save failed."),
    }
}

/// Loads the debug quicksave slot into the session.
fn quick_load(host: &mut SessionHost, data: &DataDirectory, toasts: &mut Toasts) {
    let path = quicksave_path(data);

    if !path.is_file() {
        tracing::warn!(path = %path.display(), "quick load skipped: quicksave not found");
        toasts.push("Load failed: no quicksave.");

        return;
    }

    match load_save(host, &path) {
        Ok(()) => toasts.push(loaded_toast(&path)),
        Err(()) => toasts.push("Load failed."),
    }
}

/// Restores F5 quicksave and F9 quickload with toast feedback.
pub(crate) fn quick_save_on_f5_f9(
    keys: Res<ButtonInput<KeyCode>>,
    mut host: ResMut<SessionHost>,
    data: Option<Res<DataDirectory>>,
    mut catalog: Option<ResMut<SaveCatalog>>,
    mut toasts: ResMut<Toasts>,
) {
    let save = keys.just_pressed(KeyCode::F5);
    let load = keys.just_pressed(KeyCode::F9);

    if !save && !load {
        return;
    }

    let Some(data) = data.as_deref() else {
        toasts.push(if save { "Save failed." } else { "Load failed." });

        return;
    };

    if save {
        quick_save(&host, data, catalog.as_deref_mut(), &mut toasts);
    } else {
        quick_load(&mut host, data, &mut toasts);
    }
}
