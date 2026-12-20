#![deny(unsafe_code)]

//! The Bevy host for the walking session.
//!
//! The host owns the window, input and schedules. The session owns the fixed
//! step, so a headless test and the app run the same order.

mod collision_service;
mod console;
mod debug;
mod furniture_markers;
mod in_game;
mod input;
mod menu;
mod opening;
mod pending;
mod plugin;
mod save;
mod save_catalog;
mod screenshot;
mod session_settings;
mod storage;
mod ui;

#[cfg(test)]
mod tests;

pub use in_game::{
    InGameControl, InGameControlKind, InGameOption, InGamePage, InGameSetting, InGameSettings,
};
pub use input::{look_rotation, map_input};
pub use openfnv_render::{GameAssets, OpenFnvRenderPlugin, SessionHost};
pub use pending::PendingWorld;
pub use plugin::OpenFnvSessionPlugin;
pub use storage::DataDirectory;
pub use ui::toast::Toasts;
