//! `F5` switches between monitor-refresh vsync and unlocked presentation.

use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow};

use super::DebugToggles;

/// Toggles the window's present mode and records it for the overlay.
pub(super) fn toggle_vsync(
    keys: Res<ButtonInput<KeyCode>>,
    mut toggles: ResMut<DebugToggles>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !keys.just_pressed(KeyCode::F5) {
        return;
    }

    toggles.vsync = !toggles.vsync;

    if let Ok(mut window) = window.single_mut() {
        window.present_mode = present_mode(toggles.vsync);
    }
}

/// Maps the vsync toggle to Bevy's present mode.
fn present_mode(vsync: bool) -> PresentMode {
    if vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vsync_selects_the_present_mode() {
        assert_eq!(present_mode(true), PresentMode::AutoVsync);
        assert_eq!(present_mode(false), PresentMode::AutoNoVsync);
    }

    #[test]
    fn vsync_is_on_by_default() {
        assert!(DebugToggles::default().vsync);
    }
}
