//! Session player movement, camera, character and physics concerns.

pub(crate) mod access;
pub(crate) mod character;
pub(crate) mod fly;
mod physics;

pub(crate) use access::player_rotation;
pub use access::{MouseMotion, mouse_look};
pub(crate) use character::{actor_character_config, character_config, walk_speed_for};
