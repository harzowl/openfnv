#![deny(unsafe_code)]

//! Identity and storage shared by the engine.
//!
//! The core owns runtime identity, generational handles and the ordered arenas
//! that back the game state. It has no Bevy, format or middleware dependency.

mod arena;
mod form_id;

pub use arena::{Arena, Handle};
pub use form_id::{FormId, ObjectId, PluginId, ResolvedFormId};
