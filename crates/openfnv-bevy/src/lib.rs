#![deny(unsafe_code)]

//! The Bevy host for the walking session.
//!
//! The host owns the window, input and schedules. The session owns the fixed
//! step, so a headless test and the app run the same order.

mod input;
mod plugin;
mod render;
mod scene_assets;
mod session;

#[cfg(test)]
mod tests;

pub use input::{look_rotation, map_input};
pub use plugin::OpenFnvSessionPlugin;
pub use render::{GameAssets, OpenFnvRenderPlugin};
pub use session::SessionHost;
