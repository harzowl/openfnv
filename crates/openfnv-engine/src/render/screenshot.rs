//! TEMPORARY debug tool: save the window to a PNG with `F12`.
//!
//! See issues #120 and #118 for removal or replacement.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

/// Screenshot directory under the user's home.
const SCREENSHOT_DIRECTORY: &str = "Pictures/openfnv-screenshots";

/// Saves the current window when `F12` is pressed.
pub(super) fn screenshot_on_f12(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut index: Local<u32>,
) {
    if !keys.just_pressed(KeyCode::F12) {
        return;
    }

    let path = screenshot_path(&screenshot_home(), unix_timestamp(), *index);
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

/// Builds a unique screenshot path under `home`.
fn screenshot_path(home: &Path, timestamp: u64, index: u32) -> PathBuf {
    home.join(SCREENSHOT_DIRECTORY)
        .join(format!("openfnv-{timestamp}-{index}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_path_uses_the_home_directory() {
        let path = screenshot_path(Path::new("/home/user"), 123, 4);

        assert_eq!(
            path,
            Path::new("/home/user/Pictures/openfnv-screenshots/openfnv-123-4.png")
        );
    }
}
