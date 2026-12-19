//! Compiled ObScript and quest records.

pub(crate) mod dialogue;
pub(crate) mod message;
pub(crate) mod quest;
mod record;

pub use record::{Script, ScriptHeader, ScriptReference, ScriptVariable};
