//! TEMPORARY debug tool: save the window to a PNG with `F12`.
//!
//! See issues #120 and #118 for removal or replacement.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::OpenFnvDataDirectory;

/// Screenshot directory under the user's home when no OpenFNV data directory is set.
const FALLBACK_SCREENSHOT_DIRECTORY: &str = "Pictures/OpenFNV-screenshots";

/// Saves the current window when `F12` is pressed.
pub(super) fn screenshot_on_f12(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    data: Option<Res<OpenFnvDataDirectory>>,
    mut index: Local<u32>,
) {
    if !keys.just_pressed(KeyCode::F12) {
        return;
    }

    let path = screenshot_path(
        &screenshot_directory(data.as_deref()),
        unix_timestamp(),
        *index,
    );
    *index = index.saturating_add(1);

    if let Some(directory) = path.parent()
        && let Err(error) = std::fs::create_dir_all(directory)
    {
        error!(directory = %directory.display(), %error, "could not create screenshot directory");

        return;
    }

    info!(path = %path.display(), "saving screenshot");
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path));
}

/// Returns the screenshot directory from the OpenFNV data directory or home.
fn screenshot_directory(data: Option<&OpenFnvDataDirectory>) -> PathBuf {
    data.map_or_else(
        || screenshot_home().join(FALLBACK_SCREENSHOT_DIRECTORY),
        |data| data.path.join("screenshots"),
    )
}

/// Returns the user's home directory, with a relative fallback.
fn screenshot_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

/// Returns the current Unix time in seconds.
fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

/// Builds a unique screenshot path under `directory`.
fn screenshot_path(directory: &Path, timestamp: u64, index: u32) -> PathBuf {
    directory.join(format!("OpenFNV-{timestamp}-{index}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_path_uses_the_data_directory() {
        let path = screenshot_path(Path::new("/data/OpenFNV/screenshots"), 123, 4);

        assert_eq!(
            path,
            Path::new("/data/OpenFNV/screenshots/OpenFNV-123-4.png")
        );
    }
}
