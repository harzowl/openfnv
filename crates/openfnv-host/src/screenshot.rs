//! F12 screenshot capture into the OpenFNV data directory.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::DataDirectory;
use crate::ui::toast::Toasts;

/// Saves the primary window to `<data-dir>/screenshots` when `F12` is pressed.
pub(crate) fn screenshot_on_f12(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    data: Option<Res<DataDirectory>>,
    mut toasts: ResMut<Toasts>,
    mut index: Local<u32>,
) {
    if !keys.just_pressed(KeyCode::F12) {
        return;
    }

    let Some(data) = data else {
        tracing::warn!("F12 screenshot skipped: data directory is not configured");

        return;
    };
    let path = screenshot_path(&data.screenshot_directory(), unix_timestamp(), *index);
    *index = index.saturating_add(1);

    if let Some(directory) = path.parent()
        && let Err(error) = std::fs::create_dir_all(directory)
    {
        tracing::warn!(
            directory = %directory.display(),
            %error,
            "could not create screenshot directory"
        );

        return;
    }

    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("screenshot.png")
        .to_string();

    tracing::info!(path = %path.display(), "saving screenshot");
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
    toasts.push(format!("Screenshot saved: {filename}"));
}

/// Returns the current Unix time in seconds.
fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

/// Builds a unique screenshot path under `directory`.
pub(crate) fn screenshot_path(directory: &Path, timestamp: u64, index: u32) -> PathBuf {
    directory.join(format!("OpenFNV-{timestamp}-{index}.png"))
}
