#![deny(unsafe_code)]

//! The playable session: world, physics, character and the fixed step.
//!
//! The host supplies input and a frame delta. The session owns the step order
//! so a headless test and the Bevy app run the same loop.

mod error;
mod session;

#[cfg(test)]
mod tests;

pub use error::{Result, SessionError};
pub use openfnv_obscript::ActiveActivator;
pub use session::add_window_terrain;
pub use session::{
    DEFAULT_GAME_HOUR, DEFAULT_TIME_SCALE, Input, LOOK_LIMIT, MOUSE_SENSITIVITY, Pose, Session,
};
