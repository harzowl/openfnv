//! Stage-55 opening autosave writer.

use bevy::prelude::*;

use crate::DataDirectory;
use crate::SessionHost;
use crate::save::{slot_number, write_document};
use crate::save_catalog::SaveCatalog;
use crate::ui::toast::Toasts;

/// Writes the stage-55 autosave when a script requests one.
pub(crate) fn autosave_on_request(
    data: Option<Res<DataDirectory>>,
    mut host: ResMut<SessionHost>,
    mut catalog: Option<ResMut<SaveCatalog>>,
    mut toasts: ResMut<Toasts>,
) {
    let Some(session) = host.session.as_mut() else {
        return;
    };
    let _ = session.take_script_actions();

    if !session.take_autosave_request() {
        return;
    }

    let Some(data) = data.as_deref() else {
        toasts.push("Autosave failed.");

        return;
    };
    let directory = data.saves_directory();
    let path = directory.join("autosave.ofsave");
    let number = slot_number(&directory, &path);
    let Ok(document) = session
        .save_document(number)
        .map_err(|error| tracing::warn!(%error, "could not build autosave"))
    else {
        toasts.push("Autosave failed.");

        return;
    };

    match write_document(&path, &document) {
        Ok(header) => {
            if let Some(catalog) = catalog.as_deref_mut() {
                catalog.record_saved(&directory, path.clone(), header);
            }

            toasts.push("Autosave complete.");
        }
        Err(()) => toasts.push("Autosave failed."),
    }
}
