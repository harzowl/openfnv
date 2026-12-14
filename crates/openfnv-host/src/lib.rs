#![deny(unsafe_code)]

//! The Bevy host for the walking session.
//!
//! The host owns the window, input and schedules. The session owns the fixed
//! step, so a headless test and the app run the same order.

mod collision_service;
mod debug;
mod debug_panel;
mod input;
mod plugin;
mod screenshot;
mod toast;

#[cfg(test)]
mod tests;

pub use input::{look_rotation, map_input};
pub use openfnv_render::{GameAssets, OpenFnvRenderPlugin, SessionHost};
pub use plugin::OpenFnvSessionPlugin;
pub use screenshot::DataDirectory;
pub use toast::Toasts;
